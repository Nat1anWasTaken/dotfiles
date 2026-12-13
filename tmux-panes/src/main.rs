//! Pane overlay for tmux, in place of `display-panes`: a borderless popup
//! laid exactly over the window redraws every pane where it is, dimmed,
//! with a big number and a card naming the pane (`work:1.2`, `%14`, its
//! command and directory), so it can be read off and handed to an agent.
//!
//! Usage: tmux-panes WINDOW_ID [PANE ...]
//!
//! `dot_tmux.conf` opens it with `run-shell -C`, so no shell starts, and
//! passes each pane as one line of `list-panes` output: the first frame is
//! drawn from those with no tmux call, and one call then captures the
//! panes' text to show dimmed behind. Any key closes it; a digit
//! also selects the pane with that number, as `display-panes` does. The
//! panes are read again once a second while it is open.

mod overlay;

use std::io::{self, Write};
use std::process::{Command, ExitCode};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use crossterm::style::{Attribute, Color, Print, SetAttribute, SetForegroundColor};
use crossterm::{cursor, queue, terminal};

use overlay::{DIGIT_ROWS, Entry, Fit};
use tmux_ui::{self as ui, Area, Highlight, PANE_FORMAT, Span};

/// How often the panes are captured again while the overlay is open.
const REFRESH: Duration = Duration::from_secs(1);

/// Printed between pane captures to split them apart again.
const CAPTURE_END: &str = "\u{1e}tmux-panes\u{1e}";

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

#[derive(PartialEq)]
struct Snapshot {
    window: (usize, usize),
    entries: Vec<Entry>,
    /// One capture per entry.
    captures: Vec<Vec<String>>,
}

/// `capture-pane` for each of `ids`, each followed by a `CAPTURE_END` line.
fn capture_args(ids: &[String]) -> Vec<&str> {
    let mut args = Vec::with_capacity(ids.len() * 10);
    for id in ids {
        args.extend(["capture-pane", "-e", "-p", "-t", id, ";"]);
        args.extend(["display-message", "-p", CAPTURE_END, ";"]);
    }
    args
}

/// Splits chained command output at `CAPTURE_END` lines.
fn sections(out: &str) -> Vec<Vec<String>> {
    let mut sections = vec![Vec::new()];
    for line in out.lines() {
        if line == CAPTURE_END {
            sections.push(Vec::new());
        } else if let Some(last) = sections.last_mut() {
            last.push(line.to_owned());
        }
    }
    sections
}

/// Lists the window's panes and captures `known` in the same tmux call;
/// only when the panes are not the ones expected does it take a second
/// call to capture them.
fn snapshot(window: &str, known: &[String]) -> Option<Snapshot> {
    let format = format!("{PANE_FORMAT}{}", overlay::ENTRY_FORMAT);
    let mut args = vec!["list-panes", "-t", window, "-F", &format, ";", "display-message", "-p", CAPTURE_END, ";"];
    args.extend(capture_args(known));
    args.pop();
    let mut found = sections(&tmux(&args).ok()?).into_iter();
    let (size, entries) = overlay::parse(&found.next()?.join("\n"))?;
    let ids: Vec<String> = entries.iter().map(|e| e.id.clone()).collect();
    let mut captures: Vec<Vec<String>> = if ids == known {
        found.collect()
    } else {
        let mut args = capture_args(&ids);
        args.pop();
        sections(&tmux(&args).unwrap_or_default())
    };
    captures.truncate(entries.len());
    Some(Snapshot { window: size, entries, captures })
}

/// `line` as plain text in `color`, for the dimmed pane contents.
fn dim(line: &str, color: Color) -> String {
    let Color::Rgb { r, g, b } = color else { return ui::plain(line) };
    format!("\x1b[38;2;{r};{g};{b}m{}", ui::plain(line))
}

/// Blanks `area` so the dimmed pane text behind does not touch what is
/// drawn there.
fn clear(out: &mut impl Write, area: Area) -> io::Result<()> {
    let blank = " ".repeat(usize::from(area.width));
    queue!(out, SetAttribute(Attribute::Reset))?;
    for y in area.y..area.y + area.height {
        queue!(out, cursor::MoveTo(area.x, y), Print(&blank))?;
    }
    Ok(())
}

/// The pane's number, a green dot when it is the current pane, and its
/// target: the start of a session manager row.
fn lead(entry: &Entry, number: &str) -> Vec<Span> {
    let (mark, mark_color) = if entry.pane.active { ("● ", ui::GREEN) } else { ("  ", ui::MUTED) };
    vec![
        Span::bold(format!("{number} "), key_color(entry)),
        Span::new(mark, mark_color),
        Span::bold(entry.target.clone(), ui::TEXT),
    ]
}

/// Shortcut digits as the session manager colours them: the current pane
/// like the selected row, the others faint.
fn key_color(entry: &Entry) -> Color {
    if entry.pane.active { ui::ACCENT } else { ui::FAINT }
}

/// The card for `entry`, centred in its pane: the target on its top edge,
/// the big number inside above the fields, on a cleared island as wide as
/// the popups' own margins.
fn draw_entry(out: &mut impl Write, area: Area, entry: &Entry, home: &str) -> io::Result<()> {
    let (columns, rows) = (usize::from(area.width), usize::from(area.height));
    let number = entry.index.to_string();
    let fields = overlay::fields(entry, home);
    let fit = overlay::fit(columns, rows);
    let x_for = |w: usize| area.x + ((columns - w) / 2) as u16;

    if fit == Fit::Line {
        let line = Area { y: area.y + ((rows - 1) / 2) as u16, height: 1, ..area };
        let right = [Span::new(entry.id.clone(), ui::MUTED)];
        return ui::row(out, line, 0, Highlight::None, &lead(entry, &number), &right);
    }

    let digits = overlay::big(entry.index);
    let digit_width = ui::width(&digits[0]);
    // The current pane's title carries the session manager's green dot;
    // without the big number inside, the title leads with it.
    let dot = if entry.pane.active { "● " } else { "" };
    let lead = if fit == Fit::Full { String::new() } else { format!("{number} › ") };
    let title = format!("{lead}{dot}{}", entry.target);
    let values = fields.iter().map(|(_, v)| ui::width(v)).max().unwrap_or(0);
    let card_width = overlay::card_width(ui::width(&title), values, digit_width, columns);
    let height = if fit == Fit::Full { overlay::FULL_ROWS } else { overlay::CARD_ROWS };
    let outer = Area {
        x: x_for(card_width),
        y: area.y + ((rows - height) / 2) as u16,
        width: card_width as u16,
        height: height as u16,
    };

    // The popups' own margin around the card, kept inside the pane.
    let left = outer.x.saturating_sub(ui::MARGIN_X).max(area.x);
    let right = (outer.x + outer.width + ui::MARGIN_X).min(area.x + area.width);
    let up = outer.y.saturating_sub(ui::MARGIN_Y).max(area.y);
    let down = (outer.y + outer.height + ui::MARGIN_Y).min(area.y + area.height);
    clear(out, Area { x: left, y: up, width: right - left, height: down - up })?;

    let Some(inner) = ui::frame_in(out, outer, &title)? else {
        return Ok(());
    };
    if entry.pane.active {
        // `frame_in` prints the title in one colour; the dot is green.
        let at = outer.x + 3 + ui::width(&lead) as u16;
        queue!(out, cursor::MoveTo(at, outer.y), SetForegroundColor(ui::GREEN), Print("●"), SetAttribute(Attribute::Reset))?;
    }
    let mut first_field = 0;
    if fit == Fit::Full {
        let x = inner.x + (inner.width - digit_width as u16) / 2;
        queue!(out, SetForegroundColor(key_color(entry)))?;
        for (i, line) in digits.iter().enumerate() {
            queue!(out, cursor::MoveTo(x, inner.y + 1 + i as u16), Print(line))?;
        }
        queue!(out, SetAttribute(Attribute::Reset))?;
        first_field = (1 + DIGIT_ROWS + 1) as u16;
    }
    let value_width = card_width - overlay::ROW_CHROME;
    for (i, (label, value)) in fields.iter().enumerate() {
        let left = [
            Span::new(format!("{}  ", ui::fit(label, overlay::LABEL_WIDTH)), ui::MUTED),
            Span::new(overlay::truncate_left(value, value_width), ui::TEXT),
        ];
        ui::row(out, inner, first_field + i as u16, Highlight::None, &left, &[])?;
    }
    Ok(())
}

fn draw(out: &mut impl Write, snapshot: &Snapshot, home: &str) -> io::Result<()> {
    queue!(out, SetAttribute(Attribute::Reset), terminal::Clear(terminal::ClearType::All))?;
    let (width, height) = terminal::size().unwrap_or((80, 24));
    let area = Area { x: 0, y: 0, width, height };
    let panes: Vec<_> = snapshot.entries.iter().map(|e| e.pane.clone()).collect();
    let dimmed: Vec<Vec<String>> =
        snapshot.captures.iter().map(|c| c.iter().map(|l| dim(l, ui::FAINT)).collect()).collect();
    ui::window_preview(out, area, snapshot.window, &panes, &dimmed)?;

    // The same placement `window_preview` uses: one to one when the popup
    // is the window's size, as `dot_tmux.conf` makes it.
    let (columns, rows) = ui::fit_aspect(snapshot.window, usize::from(width), usize::from(height));
    let x0 = (width - columns as u16) / 2;
    let y0 = (height - rows as u16) / 2;
    for (entry, (xs, ys)) in snapshot.entries.iter().zip(ui::scale_panes(snapshot.window, &panes, columns, rows)) {
        let pane = Area { x: x0 + xs.start as u16, y: y0 + ys.start as u16, width: xs.len() as u16, height: ys.len() as u16 };
        draw_entry(out, pane, entry, home)?;
    }
    Ok(())
}

/// Shows the overlay until a key is pressed; returns the pane to select
/// when that key was one of the pane numbers. `first`, read from the
/// arguments, is drawn before any tmux call; the dimmed pane text follows
/// from the first capture.
fn show(out: &mut impl Write, window: &str, first: Option<Snapshot>) -> io::Result<Option<String>> {
    let home = std::env::var("HOME").unwrap_or_default();
    let mut known: Vec<String> = first.iter().flat_map(|s| s.entries.iter().map(|e| e.id.clone())).collect();
    if let Some(first) = &first {
        ui::present(out, |frame| draw(frame, first, &home))?;
    }
    let mut shown = first;
    let mut wait = Duration::ZERO;
    loop {
        if !event::poll(wait)? {
            wait = REFRESH;
            let Some(snapshot) = snapshot(window, &known) else {
                return Ok(None);
            };
            if shown.as_ref() != Some(&snapshot) {
                ui::present(out, |frame| draw(frame, &snapshot, &home))?;
                known = snapshot.entries.iter().map(|e| e.id.clone()).collect();
                shown = Some(snapshot);
            }
            continue;
        }
        match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                let chosen = match key.code {
                    KeyCode::Char(c @ '0'..='9') => shown.as_ref().and_then(|s| {
                        let n = c.to_digit(10)?;
                        s.entries.iter().find(|e| e.index == n).map(|e| e.id.clone())
                    }),
                    _ => None,
                };
                return Ok(chosen);
            }
            Event::Resize(..) => {
                if let Some(s) = &shown {
                    ui::present(out, |frame| draw(frame, s, &home))?;
                }
            }
            _ => {}
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let Some(window) = args.get(1) else {
        eprintln!("usage: tmux-panes WINDOW_ID [PANE ...]");
        return ExitCode::from(2);
    };
    // Each further argument is one pane as `PANE_FORMAT` and
    // `overlay::ENTRY_FORMAT` print it, so the first frame needs no tmux call.
    let first = overlay::parse(&args[2..].join("\n"))
        .map(|(window, entries)| Snapshot { window, captures: vec![Vec::new(); entries.len()], entries });
    let mut out = io::stdout();
    let result = terminal::enable_raw_mode()
        .and_then(|()| queue!(out, cursor::Hide))
        .and_then(|()| show(&mut out, window, first));
    let _ = terminal::disable_raw_mode();
    match result {
        // Selecting the pane is left running as the popup closes, so the
        // overlay goes the moment the key is pressed.
        Ok(Some(pane)) => {
            let _ = Command::new("tmux").args(["select-pane", "-t", &pane]).spawn();
            ExitCode::SUCCESS
        }
        Ok(None) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tmux-panes: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
