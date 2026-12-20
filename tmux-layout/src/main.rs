//! Keyboard layout picker with cached geometry and native tmux previews:
//! each layout is applied to the window as it is selected, and the popup
//! draws the resulting panes to scale beside the list.
//!
//! Usage: tmux-layout WINDOW_ID [CURRENT_LAYOUT]

mod layout;

use std::io::{self, Write};
use std::process::{Command, ExitCode};

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::style::{Attribute, Print, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::{cursor, queue, terminal};

use layout::{LAYOUTS, column_layout};
use tmux_ui::{self as ui, Area, Highlight, PANE_FORMAT, Pane, Span, diagram, parse_panes};

/// Columns of the layout list; the preview takes the rest of the row.
const LIST_WIDTH: u16 = 24;

fn tmux(args: &[&str]) -> Result<String, String> {
    let output = Command::new("tmux")
        .args(args)
        .output()
        .map_err(|e| e.to_string())?;
    if output.status.success() {
        Ok(String::from_utf8_lossy(&output.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&output.stderr).trim().to_owned())
    }
}

struct Picker {
    window: String,
    initial: usize,
    /// `None` marks a layout that does not fit the window.
    targets: Vec<Option<String>>,
    original: String,
    error: String,
    /// Window size and panes after the last layout applied.
    geometry: Option<((usize, usize), Vec<Pane>)>,
}

impl Picker {
    /// One snapshot supplies both geometry and pane IDs. Only opening or
    /// resizing the popup needs this query; navigation uses cached targets.
    fn load_targets(&mut self) -> Result<(), String> {
        let out = tmux(&[
            "list-panes",
            "-t",
            &self.window,
            "-F",
            "#{window_width}\t#{window_height}\t#{pane_id}\t#{window_layout}",
        ])?;
        let rows: Vec<Vec<&str>> = out.lines().map(|row| row.split('\t').collect()).collect();
        let first = rows
            .first()
            .filter(|r| r.len() == 4)
            .ok_or("unexpected tmux output")?;
        let width = first[0].parse().map_err(|_| "bad window width")?;
        let height = first[1].parse().map_err(|_| "bad window height")?;
        let panes: Vec<String> = rows
            .iter()
            .map(|r| r[2].trim_start_matches('%').to_owned())
            .collect();
        self.targets = LAYOUTS
            .iter()
            .map(|&(_, name)| match name {
                "tiled-left" | "tiled-right" => {
                    column_layout(width, height, &panes, name == "tiled-left")
                }
                _ => Some(name.to_owned()),
            })
            .collect();
        self.original = first[3].to_owned();
        Ok(())
    }

    fn apply(&mut self, index: usize, commit: bool) -> bool {
        let Some(target) = &self.targets[index] else {
            self.error = "Window too small for this layout".to_owned();
            return false;
        };
        let mut args = vec!["select-layout", "-t", &self.window, target];
        if !commit {
            // Read the result back in the same call for the preview.
            args.extend([";", "list-panes", "-t", &self.window, "-F", PANE_FORMAT]);
        }
        if commit {
            args.extend([
                ";",
                "set-option",
                "-w",
                "-t",
                &self.window,
                "@cycle-layout",
                LAYOUTS[index].1,
            ]);
        }
        let result = tmux(&args);
        self.error = result.as_ref().err().cloned().unwrap_or_default();
        if let Ok(out) = &result
            && !commit
        {
            self.geometry = parse_panes(out);
        }
        result.is_ok()
    }

    fn restore(&self) {
        let _ = tmux(&["select-layout", "-t", &self.window, &self.original]);
    }

    fn draw(&self, out: &mut impl Write, selected: usize) -> io::Result<()> {
        let area = match ui::frame(out, "Pane layout")? {
            Some(area) if area.width >= 8 => area,
            _ => return out.flush(),
        };
        let height = area.height;
        for (i, (label, _)) in LAYOUTS.iter().enumerate() {
            if i as u16 + 2 > height {
                break;
            }
            let is_selected = i == selected;
            let fits = self.targets.get(i).is_some_and(Option::is_some);
            let key_color = if is_selected { ui::ACCENT } else { ui::FAINT };
            let label_color = if fits { ui::TEXT } else { ui::FAINT };
            let (mark, mark_color) = if i == self.initial { ("●", ui::GREEN) } else { (" ", ui::GREEN) };
            let left = [
                Span::bold(format!("{} ", i + 1), key_color),
                Span::new(format!("{mark} "), mark_color),
                Span { text: (*label).to_owned(), fg: label_color, bold: is_selected },
            ];
            let highlight = if is_selected { Highlight::Selected } else { Highlight::None };
            ui::row(out, Area { width: LIST_WIDTH.min(area.width), ..area }, i as u16, highlight, &left, &[])?;
        }
        if area.width > LIST_WIDTH + 8 && height > 4 {
            let preview = Area {
                x: area.x + LIST_WIDTH + 1,
                y: area.y,
                width: area.width - LIST_WIDTH - 2,
                height: height - 2,
            };
            self.draw_preview(out, preview)?;
        }
        let footer = if self.error.is_empty() {
            ui::hints(&[("↵", "apply"), ("1-5", "pick"), ("esc", "revert")])
        } else {
            vec![Span::new(self.error.clone(), ui::DANGER)]
        };
        ui::row(out, area, height - 1, Highlight::None, &footer, &[])?;
        out.flush()
    }

    /// The window's panes after the last layout applied, scaled to `area`,
    /// the active one highlighted and each numbered at its centre.
    fn draw_preview(&self, out: &mut impl Write, area: Area) -> io::Result<()> {
        let Some((window, panes)) = &self.geometry else {
            return Ok(());
        };
        let (columns, rows) = (usize::from(area.width), usize::from(area.height));
        let grid = diagram(*window, panes, columns, rows);
        // Label positions: the middle of each pane's scaled box.
        let mut labels = Vec::with_capacity(panes.len());
        for i in 0..panes.len() {
            let cells = grid.iter().enumerate().flat_map(|(y, row)| {
                row.iter().enumerate().filter(move |(_, c)| **c == Some(i)).map(move |(x, _)| (x, y))
            });
            let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
            for (x, y) in cells {
                (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            }
            let text = (i + 1).to_string();
            let fits = x0 != usize::MAX && x1 + 1 - x0 >= text.len();
            labels.push(fits.then(|| ((x0 + x1 + 1 - text.len()) / 2, (y0 + y1) / 2, text)));
        }
        for (y, row) in grid.iter().enumerate() {
            queue!(out, cursor::MoveTo(area.x, area.y + y as u16))?;
            // Colours are sent only when they change: a cell-by-cell
            // diagram would otherwise be most of the frame's bytes.
            let mut pen = None;
            let mut x = 0;
            while x < columns {
                let cell = row[x].map(|i| panes[i].active);
                if pen != Some(cell) {
                    pen = Some(cell);
                    match cell {
                        None => queue!(out, SetAttribute(Attribute::Reset))?,
                        Some(true) => queue!(out, SetBackgroundColor(ui::SELECTION), SetForegroundColor(ui::TEXT))?,
                        Some(false) => queue!(out, SetBackgroundColor(ui::SURFACE), SetForegroundColor(ui::MUTED))?,
                    }
                }
                let Some(i) = row[x] else {
                    queue!(out, Print(" "))?;
                    x += 1;
                    continue;
                };
                match &labels[i] {
                    Some((lx, ly, text)) if *lx == x && *ly == y => {
                        queue!(out, SetAttribute(Attribute::Bold), Print(text), SetAttribute(Attribute::NormalIntensity))?;
                        x += text.len();
                    }
                    _ => {
                        queue!(out, Print(" "))?;
                        x += 1;
                    }
                }
            }
            queue!(out, SetAttribute(Attribute::Reset))?;
        }
        Ok(())
    }

    /// Runs the picker loop and reports whether a layout was committed.
    fn choose(&mut self, out: &mut impl Write) -> io::Result<bool> {
        let count = LAYOUTS.len();
        let mut selected = self.initial;
        self.apply(selected, false);
        loop {
            ui::present(out, |frame| self.draw(frame, selected))?;
            let previous = selected;
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
                    KeyCode::Char(' ' | 'j') | KeyCode::Down => selected = (selected + 1) % count,
                    KeyCode::Char('k') | KeyCode::Up => selected = (selected + count - 1) % count,
                    KeyCode::Enter => {
                        if self.apply(selected, true) {
                            return Ok(true);
                        }
                    }
                    KeyCode::Char(c @ '1'..='5') => {
                        if self.apply(c as usize - '1' as usize, true) {
                            return Ok(true);
                        }
                    }
                    KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                        return Ok(false);
                    }
                    KeyCode::Esc | KeyCode::Char('q') => return Ok(false),
                    _ => {}
                },
                Event::Resize(..)
                    if self.load_targets().is_ok() => {
                        self.apply(selected, false);
                    }
                _ => {}
            }
            if selected != previous && !self.apply(selected, false) {
                selected = previous;
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(window) = args.get(1) else {
        eprintln!("usage: tmux-layout WINDOW_ID [CURRENT_LAYOUT]");
        return ExitCode::from(2);
    };
    let current = args.get(2).map(String::as_str).unwrap_or("");
    let mut picker = Picker {
        window: window.clone(),
        initial: LAYOUTS
            .iter()
            .position(|&(_, name)| name == current)
            .unwrap_or(0),
        targets: Vec::new(),
        original: String::new(),
        error: String::new(),
        geometry: None,
    };
    if let Err(e) = picker.load_targets() {
        eprintln!("tmux-layout: {e}");
        return ExitCode::FAILURE;
    }

    let mut out = io::stdout();
    let committed = terminal::enable_raw_mode()
        .and_then(|()| queue!(out, cursor::Hide))
        .and_then(|()| picker.choose(&mut out));
    let _ = queue!(out, terminal::Clear(terminal::ClearType::All), cursor::Show);
    let _ = out.flush();
    let _ = terminal::disable_raw_mode();
    match committed {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => {
            picker.restore();
            ExitCode::SUCCESS
        }
        Err(e) => {
            picker.restore();
            eprintln!("tmux-layout: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
