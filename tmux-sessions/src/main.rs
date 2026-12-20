//! Keyboard session manager for a tmux popup: switch, create, rename and
//! kill sessions without leaving the list, with a live preview of the
//! selected session's current window, scaled down with its panes.
//!
//! Usage: tmux-sessions CLIENT SESSION_ID [START_DIRECTORY [FOCUS_ID]]
//!    or: tmux-sessions --open CLIENT CLIENT_WIDTH CLIENT_HEIGHT WINDOW_WIDTH
//!        WINDOW_HEIGHT SESSION_ID [START_DIRECTORY]
//!
//! The second form sizes a popup to fit the list and the scaled window and
//! opens the first form in it.
//!
//! With `tmux-name` installed beside it, `a` asks Apple's on-device model
//! for a name for the selected session and opens the rename prompt with it.
//!
//! Queries are few and batched: one tmux call for the session list on open
//! and after each change; two to preview a newly selected session (its
//! panes, then their contents); one for each refresh, once a second.

mod app;

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::{Command, ExitCode};
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, Instant};

use crossterm::event::{self, Event, KeyEventKind};
use crossterm::{cursor, queue, terminal};

use app::{Action, App, LIST_FORMAT, LIST_WIDTH, Mode, PREVIEW_CHROME, Session, popup_size};
use tmux_ui::{self as ui, Area, Highlight, PANE_FORMAT, Pane, Span};

/// How often the preview is captured again while the picker sits idle.
const REFRESH: Duration = Duration::from_secs(1);

/// How often to check for `tmux-name`'s answer while waiting on it.
const NAMING_POLL: Duration = Duration::from_millis(50);

/// Scrollback lines `tmux-name` reads besides the recap and prompts it
/// finds further up; agent sessions are named mostly from those.
const NAMING_SCROLLBACK: &str = "20";

/// Pane geometry, then the pane ID and the window title (last, since a
/// window name may hold a tab).
const PREVIEW_FORMAT: &str = "\t#{pane_id}\t#{window_index}: #{window_name}";

/// Printed between pane captures to split them apart again.
const CAPTURE_END: &str = "\u{1e}tmux-sessions\u{1e}";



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

struct Manager {
    app: App,
    client: String,
    directory: String,
    preview: Option<Preview>,
    /// `tmux-name` beside this binary, when installed.
    namer: Option<PathBuf>,
    /// `tmux-name` answers, sent from its thread with the session ID.
    named: (Sender<(String, Result<String, String>)>, Receiver<(String, Result<String, String>)>),
}

/// `tmux-name` installed next to this binary, as `.chezmoiexternal.toml`
/// puts both in `~/.tmux/bin`.
fn find_namer() -> Option<PathBuf> {
    let path = std::env::current_exe().ok()?.with_file_name("tmux-name");
    path.is_file().then_some(path)
}

/// Runs `tmux-name` for session `id` and turns its exit status into a name
/// or a footer message.
fn suggest(namer: &PathBuf, id: &str) -> Result<String, String> {
    let output = Command::new(namer)
        .args(["--scrollback", NAMING_SCROLLBACK, id])
        .output()
        .map_err(|e| format!("tmux-name: {e}"))?;
    let stderr = String::from_utf8_lossy(&output.stderr);
    let reason = stderr.trim().trim_start_matches("tmux-name: ").to_owned();
    match output.status.code() {
        Some(0) => {
            let name = String::from_utf8_lossy(&output.stdout).trim().to_owned();
            if name.is_empty() { Err("No name suggested".into()) } else { Ok(name) }
        }
        Some(3) => Err("Nothing to name it after yet".into()),
        _ if reason.is_empty() => Err("tmux-name failed".into()),
        _ => Err(reason),
    }
}

/// The selected session's current window as last captured.
#[derive(PartialEq)]
struct Preview {
    session: String,
    title: String,
    window: (usize, usize),
    panes: Vec<Pane>,
    /// One capture per pane, in `panes` order.
    captures: Vec<Vec<String>>,
    /// Pane IDs, so a refresh can capture in the same call as the listing.
    ids: Vec<String>,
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

/// `capture-pane` for each of `ids`, each followed by a `CAPTURE_END` line.
fn capture_args(ids: &[String]) -> Vec<&str> {
    let mut args = Vec::with_capacity(ids.len() * 10);
    for id in ids {
        args.extend(["capture-pane", "-e", "-p", "-t", id, ";"]);
        args.extend(["display-message", "-p", CAPTURE_END, ";"]);
    }
    args
}

impl Manager {
    /// The only query the picker makes: once on open and after each change.
    fn reload(&mut self, focus: Option<&str>) -> Result<(), String> {
        let out = tmux(&["list-sessions", "-F", LIST_FORMAT])?;
        let sessions = out.lines().filter_map(Session::parse).collect();
        self.app.set_sessions(sessions, focus);
        Ok(())
    }

    /// Runs `action` and reports whether the picker should close.
    fn run(&mut self, action: Action) -> bool {
        let result = match action {
            Action::None => return false,
            Action::Quit => return true,
            Action::Switch(id) => match tmux(&["switch-client", "-c", &self.client, "-t", &id]) {
                Ok(_) => return true,
                Err(e) => Err(e),
            },
            Action::New => {
                let name = self.app.free_number().to_string();
                let mut args = vec!["new-session", "-d", "-P", "-F", "#{session_id}", "-s", &name];
                if !self.directory.is_empty() {
                    args.extend(["-c", &self.directory]);
                }
                tmux(&args).and_then(|id| self.reload(Some(id.trim())))
            }
            Action::Suggest(id) => {
                let Some(namer) = self.namer.clone() else { return false };
                let sender = self.named.0.clone();
                std::thread::spawn(move || {
                    let result = suggest(&namer, &id);
                    let _ = sender.send((id, result));
                });
                return false;
            }
            Action::Rename(id, name) => {
                tmux(&["rename-session", "-t", &id, &name]).and_then(|_| self.reload(None))
            }
            Action::Kill(id) => {
                let fallback = self.app.fallback_for(&id).map(|s| s.id.clone());
                // Killing the shown session would detach the client, so move
                // it first; one tmux call runs both commands in order.
                let mut args = Vec::new();
                if id == self.app.current {
                    match &fallback {
                        Some(other) => {
                            args.extend(["switch-client", "-c", &self.client, "-t", other, ";"]);
                        }
                        None => {
                            let _ = tmux(&["kill-session", "-t", &id]);
                            return true;
                        }
                    }
                }
                args.extend(["kill-session", "-t", &id]);
                let result = tmux(&args);
                if result.is_ok() && id == self.app.current {
                    self.app.current = fallback.clone().unwrap_or_default();
                }
                result.and_then(|_| self.reload(fallback.as_deref()))
            }
        };
        if let Err(e) = result {
            self.app.message = e;
        }
        self.preview = None;
        false
    }

    /// Captures the selected session's current window in two tmux calls
    /// (its panes, then their contents); does nothing when the cached
    /// capture is of that session unless `force`. Returns whether the
    /// preview changed.
    fn capture(&mut self, force: bool) -> bool {
        let Some(id) = self.app.selected_session().map(|s| s.id.clone()) else {
            return self.preview.take().is_some();
        };
        if !force && self.preview.as_ref().is_some_and(|p| p.session == id) {
            return false;
        }
        let cached = self.preview.as_ref().filter(|p| p.session == id).map(|p| p.ids.as_slice());
        let preview = Self::fetch(&id, cached.unwrap_or_default());
        let changed = self.preview != preview;
        self.preview = preview;
        changed
    }

    /// Reads the window's panes and their contents. With the pane IDs of
    /// the last capture of this session (a refresh), one tmux call lists
    /// and captures together; only when the panes changed, or on the first
    /// look at a session, does it take a second call.
    fn fetch(id: &str, known: &[String]) -> Option<Preview> {
        let format = format!("{PANE_FORMAT}{PREVIEW_FORMAT}");
        let mut args = vec!["list-panes", "-t", id, "-F", &format, ";", "display-message", "-p", CAPTURE_END, ";"];
        args.extend(capture_args(known));
        args.pop();
        let mut found = sections(&tmux(&args).ok()?).into_iter();
        let listing = found.next()?;

        let mut window = (0, 0);
        let mut title = String::new();
        let mut panes = Vec::new();
        let mut ids = Vec::new();
        for line in &listing {
            let (size, pane, rest) = ui::parse_pane(line)?;
            let (pane_id, name) = rest.split_once('\t')?;
            (window, title) = (size, name.to_owned());
            panes.push(pane);
            ids.push(pane_id.to_owned());
        }
        let mut captures: Vec<Vec<String>> = if ids == known {
            found.collect()
        } else {
            let mut args = capture_args(&ids);
            args.pop();
            sections(&tmux(&args).unwrap_or_default())
        };
        captures.truncate(panes.len());
        Some(Preview { session: id.to_owned(), title, window, panes, captures, ids })
    }

    fn draw(&self, out: &mut impl Write) -> io::Result<()> {
        let app = &self.app;
        queue!(
            out,
            crossterm::style::SetAttribute(crossterm::style::Attribute::Reset),
            terminal::Clear(terminal::ClearType::All)
        )?;
        let Some(screen) = ui::screen() else {
            return out.flush();
        };
        let list = LIST_WIDTH.min(screen.width);
        let list_box = Area { width: list, ..screen };
        let area = match ui::frame_in(out, list_box, "Sessions")? {
            Some(area) if area.height >= 3 && area.width >= 8 => area,
            _ => return out.flush(),
        };
        let preview_box = Area { x: screen.x + list, width: screen.width - list, ..screen };
        let preview_box = self.hug(preview_box);
        self.draw_preview(out, preview_box)?;
        let (columns, height) = (area.width, area.height);

        // Sessions fill the rows above a blank spacer and the footer.
        let rows = usize::from(height - 2);
        let offset = app.selected.saturating_sub(rows - 1);
        let name_width = app.sessions.iter().map(|s| ui::width(&s.name)).max().unwrap_or(0);
        for (row, (i, s)) in app.sessions.iter().enumerate().skip(offset).take(rows).enumerate() {
            let selected = i == app.selected;
            let highlight = match (&app.mode, selected) {
                (_, false) => Highlight::None,
                (Mode::ConfirmKill, true) => Highlight::Danger,
                (Mode::Naming { .. }, true) => Highlight::Selected,
                _ => Highlight::Selected,
            };
            let key = if i < 9 { char::from(b'1' + i as u8) } else { ' ' };
            let key_color = if selected { ui::ACCENT } else { ui::FAINT };
            let (mark, mark_color) = if s.id == app.current {
                ("●", ui::GREEN)
            } else if s.attached {
                ("●", ui::MUTED)
            } else {
                (" ", ui::MUTED)
            };
            let name = Span { text: ui::fit(&s.name, name_width), fg: ui::TEXT, bold: selected };
            let left = [
                Span::bold(format!("{key} "), key_color),
                Span::new(format!("{mark} "), mark_color),
                name,
            ];
            let windows = if s.windows == 1 { "1 window".to_owned() } else { format!("{} windows", s.windows) };
            let right = [Span::new(windows, ui::MUTED)];
            ui::row(out, area, row as u16, highlight, &left, &right)?;
        }

        let footer = height - 1;
        let selected_name = app.selected_session().map_or("", |s| s.name.as_str());
        let (spans, cursor_at) = match &app.mode {
            _ if !app.message.is_empty() => (vec![Span::new(app.message.clone(), ui::DANGER)], None),
            Mode::Normal => {
                let rename = if app.can_suggest { "r/a" } else { "r" };
                (ui::hints(&[("↵", "switch"), ("n", "new"), (rename, "rename"), ("x", "kill")]), None)
            }
            Mode::Naming { .. } => (
                vec![
                    Span::new("Naming ", ui::ACCENT),
                    Span::bold(selected_name, ui::TEXT),
                    Span::new("…   ", ui::ACCENT),
                    Span::bold("esc", ui::ACCENT),
                    Span::new(" cancel", ui::MUTED),
                ],
                None,
            ),
            Mode::ConfirmKill => (
                vec![
                    Span::new("Kill ", ui::DANGER),
                    Span::bold(selected_name, ui::DANGER),
                    Span::new("?   ", ui::DANGER),
                    Span::bold("y", ui::DANGER),
                    Span::new(" kill   ", ui::MUTED),
                    Span::bold("any key", ui::ACCENT),
                    Span::new(" cancel", ui::MUTED),
                ],
                None,
            ),
            Mode::Rename { text } => {
                let label = "Rename › ";
                let at = usize::from(ui::TEXT_COLUMN) + ui::width(label) + ui::width(text);
                (vec![Span::bold(label, ui::ACCENT), Span::new(text.clone(), ui::TEXT)], Some(at))
            }
        };
        ui::row(out, area, footer, Highlight::None, &spans, &[])?;
        match cursor_at {
            Some(at) => {
                let column = at.min(usize::from(columns) - 1) as u16;
                queue!(out, cursor::MoveTo(area.x + column, area.y + footer), cursor::Show)?;
            }
            None => queue!(out, cursor::Hide)?,
        }
        out.flush()
    }

    /// Shrinks the preview box to the scaled window inside it, so a window
    /// shaped unlike the one the popup was sized for leaves its spare room
    /// outside the border rather than inside.
    fn hug(&self, outer: Area) -> Area {
        let Some(preview) = &self.preview else {
            return outer;
        };
        let room = (outer.width.saturating_sub(PREVIEW_CHROME.0), outer.height.saturating_sub(PREVIEW_CHROME.1));
        let (columns, rows) = ui::fit_aspect(preview.window, usize::from(room.0), usize::from(room.1));
        Area {
            width: (columns as u16 + PREVIEW_CHROME.0).min(outer.width),
            height: (rows as u16 + PREVIEW_CHROME.1).min(outer.height),
            ..outer
        }
    }

    fn draw_preview(&self, out: &mut impl Write, outer: Area) -> io::Result<()> {
        let (Some(preview), Some(session)) = (&self.preview, self.app.selected_session()) else {
            return Ok(());
        };
        let title = format!("{} › {}", session.name, preview.title);
        let Some(area) = ui::frame_in(out, outer, &title)? else {
            return Ok(());
        };
        // One column of padding each side, like the list rows.
        let inner = Area { x: area.x + 1, width: area.width.saturating_sub(2), ..area };
        ui::window_preview(out, inner, preview.window, &preview.panes, &preview.captures)
    }

    fn choose(&mut self, out: &mut impl Write) -> io::Result<()> {
        let mut dirty = true;
        let mut captured = Instant::now();
        loop {
            while let Ok((id, result)) = self.named.1.try_recv() {
                self.app.named(&id, result);
                dirty = true;
            }
            dirty |= self.capture(false);
            if dirty {
                ui::present(out, |frame| self.draw(frame))?;
                dirty = false;
            }
            // Poll briefly while a name is on its way, but still capture
            // the preview only once per REFRESH.
            let naming = matches!(self.app.mode, Mode::Naming { .. });
            let wait = if naming { NAMING_POLL } else { REFRESH.saturating_sub(captured.elapsed()) };
            if !event::poll(wait)? {
                if captured.elapsed() >= REFRESH {
                    dirty = self.capture(true);
                    captured = Instant::now();
                }
                continue;
            }
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    let action = self.app.handle_key(key);
                    if self.run(action) {
                        return Ok(());
                    }
                    dirty = true;
                }
                Event::Resize(..) => dirty = true,
                _ => {}
            }
        }
    }
}

/// `--open CLIENT CLIENT_WIDTH CLIENT_HEIGHT WINDOW_WIDTH WINDOW_HEIGHT
/// SESSION_ID [START_DIRECTORY]`, run from `run-shell -b`: opens the
/// picker in a popup sized by `popup_size`.
fn open(args: &[String]) -> ExitCode {
    let number = |i: usize| args.get(i).and_then(|a| a.parse::<u16>().ok());
    let (Some(client), Some(cw), Some(ch), Some(ww), Some(wh), Some(session)) =
        (args.get(2), number(3), number(4), number(5), number(6), args.get(7))
    else {
        eprintln!("usage: tmux-sessions --open CLIENT CLIENT_WIDTH CLIENT_HEIGHT WINDOW_WIDTH WINDOW_HEIGHT SESSION_ID [START_DIRECTORY]");
        return ExitCode::from(2);
    };
    let (width, height) = popup_size((cw, ch), (usize::from(ww), usize::from(wh)));
    let Ok(exe) = std::env::current_exe() else {
        return ExitCode::FAILURE;
    };
    let exe = exe.to_string_lossy();
    let (width, height) = (width.to_string(), height.to_string());
    let directory = args.get(8).map_or("", String::as_str);
    let popup = [
        "display-popup", "-c", client, "-B", "-E", "-w", &width, "-h", &height,
        &exe, client, session, directory,
    ];
    match tmux(&popup) {
        Ok(_) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tmux-sessions: {e}");
            ExitCode::FAILURE
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).is_some_and(|a| a == "--open") {
        return open(&args);
    }
    let (Some(client), Some(current)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: tmux-sessions CLIENT SESSION_ID [START_DIRECTORY [FOCUS_ID]]");
        return ExitCode::from(2);
    };
    let namer = find_namer();
    let mut app = App::new(current.clone());
    app.can_suggest = namer.is_some();
    let mut manager = Manager {
        app,
        client: client.clone(),
        directory: args.get(3).cloned().unwrap_or_default(),
        preview: None,
        namer,
        named: mpsc::channel(),
    };
    let focus = args.get(4).filter(|id| !id.is_empty()).unwrap_or(current);
    if let Err(e) = manager.reload(Some(focus)) {
        eprintln!("tmux-sessions: {e}");
        return ExitCode::FAILURE;
    }

    let mut out = io::stdout();
    let result = terminal::enable_raw_mode()
        .and_then(|()| queue!(out, cursor::Hide))
        .and_then(|()| manager.choose(&mut out));
    let _ = queue!(out, terminal::Clear(terminal::ClearType::All), cursor::Show);
    let _ = out.flush();
    let _ = terminal::disable_raw_mode();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("tmux-sessions: {e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests;
