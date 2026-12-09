//! Keyboard session manager for a tmux popup: switch, create, rename and
//! kill sessions without leaving the list.
//!
//! Usage: tmux-sessions CLIENT SESSION_ID [START_DIRECTORY [FOCUS_ID]]

mod app;

use std::io::{self, Write};
use std::process::{Command, ExitCode};

use crossterm::event::{self, Event, KeyEventKind};
use crossterm::{cursor, queue, terminal};

use app::{Action, App, LIST_FORMAT, Mode, POPUP_WIDTH, Session, popup_height};
use tmux_ui::{self as ui, Highlight, Span};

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
    /// Height the popup was opened at, from `popup_height`.
    height: u16,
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
            return false;
        }
        self.resize()
    }

    /// tmux cannot resize an open popup, so when the session count calls for
    /// another height, close this popup and open a new one in a single tmux
    /// call; the new picker starts on the same selection. Closing the popup
    /// ends this process, so a successful call means the picker is done.
    fn resize(&mut self) -> bool {
        let height = popup_height(self.app.sessions.len());
        if height == self.height {
            return false;
        }
        let Ok(exe) = std::env::current_exe() else {
            return false;
        };
        let exe = exe.to_string_lossy().into_owned();
        let (width, height) = (POPUP_WIDTH.to_string(), height.to_string());
        let focus = self.app.selected_session().map_or("", |s| s.id.as_str()).to_owned();
        let args = [
            "display-popup", "-C", "-c", &self.client, ";",
            "display-popup", "-c", &self.client, "-B", "-E", "-w", &width, "-h", &height,
            &exe, &self.client, &self.app.current, &self.directory, &focus,
        ];
        tmux(&args).is_ok()
    }

    fn draw(&self, out: &mut impl Write) -> io::Result<()> {
        let app = &self.app;
        let area = match ui::frame(out, "Sessions")? {
            Some(area) if area.height >= 3 && area.width >= 8 => area,
            _ => return out.flush(),
        };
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
            Mode::Normal => (
                ui::hints(&[("↵", "switch"), ("n", "new"), ("r", "rename"), ("x", "kill"), ("q", "close")]),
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

    fn choose(&mut self, out: &mut impl Write) -> io::Result<()> {
        loop {
            self.draw(out)?;
            match event::read()? {
                Event::Key(key) if key.kind != KeyEventKind::Release => {
                    let action = self.app.handle_key(key);
                    if self.run(action) {
                        return Ok(());
                    }
                }
                _ => {}
            }
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    let (Some(client), Some(current)) = (args.get(1), args.get(2)) else {
        eprintln!("usage: tmux-sessions CLIENT SESSION_ID [START_DIRECTORY [FOCUS_ID]]");
        return ExitCode::from(2);
    };
    let mut manager = Manager {
        app: App::new(current.clone()),
        client: client.clone(),
        directory: args.get(3).cloned().unwrap_or_default(),
        height: 0,
    };
    let focus = args.get(4).filter(|id| !id.is_empty()).unwrap_or(current);
    if let Err(e) = manager.reload(Some(focus)) {
        eprintln!("tmux-sessions: {e}");
        return ExitCode::FAILURE;
    }
    manager.height = popup_height(manager.app.sessions.len());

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
