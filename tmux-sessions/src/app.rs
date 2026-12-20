//! Session list state and key handling, kept free of terminal and tmux I/O.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Format for `list-sessions`; `Session::parse` reads one line of it.
pub const LIST_FORMAT: &str = "#{session_id}\t#{session_windows}\t#{session_attached}\t#{session_name}";

/// Outer width of the session list, border included: room for the hints.
pub const LIST_WIDTH: u16 = 40;

/// Columns of the preview box that are not the scaled window: its border
/// and one column of padding each side.
pub const PREVIEW_CHROME: (u16, u16) = (4, 2);

/// The largest share of the client the popup may cover.
const MAX_SHARE: (u16, u16) = (90, 85);

/// Popup size for a `client`-sized terminal previewing a `window`-sized
/// window: the list beside the window scaled down as far as needed to fit,
/// with no empty space around it. Never shorter than 12 rows.
pub fn popup_size(client: (u16, u16), window: (usize, usize)) -> (u16, u16) {
    let (mx, my) = (2 * tmux_ui::MARGIN_X, 2 * tmux_ui::MARGIN_Y);
    let max_w = client.0 * MAX_SHARE.0 / 100;
    let max_h = client.1 * MAX_SHARE.1 / 100;
    let room_w = max_w.saturating_sub(mx + LIST_WIDTH + PREVIEW_CHROME.0);
    let room_h = max_h.saturating_sub(my + PREVIEW_CHROME.1);
    let (columns, rows) = tmux_ui::fit_aspect(window, usize::from(room_w), usize::from(room_h));
    let width = mx + LIST_WIDTH + PREVIEW_CHROME.0 + columns as u16;
    let height = (my + PREVIEW_CHROME.1 + rows as u16).max(12).min(client.1);
    (width.min(client.0), height)
}

#[derive(Clone, Debug, PartialEq)]
pub struct Session {
    pub id: String,
    pub name: String,
    pub windows: u32,
    pub attached: bool,
}

impl Session {
    /// The name comes last so a tab inside it cannot shift the other fields.
    pub fn parse(line: &str) -> Option<Self> {
        let mut fields = line.splitn(4, '\t');
        let id = fields.next()?.to_owned();
        let windows = fields.next()?.parse().ok()?;
        let attached = fields.next()? != "0";
        let name = fields.next()?.to_owned();
        Some(Session { id, name, windows, attached })
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Mode {
    Normal,
    /// Typing a new name for the selected session.
    Rename { text: String },
    /// Waiting for `tmux-name` to suggest a name for session `id`; the
    /// answer opens `Rename` with it filled in.
    Naming { id: String },
    ConfirmKill,
}

/// Work for the caller to do in tmux; every variant except `Quit` and
/// `Switch` leaves the picker open and reloads the list afterwards.
#[derive(Debug, PartialEq)]
pub enum Action {
    None,
    Quit,
    Switch(String),
    /// A session named with `App::free_number`.
    New,
    Rename(String, String),
    /// Ask `tmux-name` for a name for this session, then call
    /// `App::named` with the answer.
    Suggest(String),
    Kill(String),
}

pub struct App {
    pub sessions: Vec<Session>,
    pub selected: usize,
    /// ID of the session the client is showing.
    pub current: String,
    pub mode: Mode,
    pub message: String,
    /// Whether `tmux-name` is installed, so `a` can suggest names.
    pub can_suggest: bool,
}

impl App {
    pub fn new(current: String) -> Self {
        App {
            sessions: Vec::new(),
            selected: 0,
            current,
            mode: Mode::Normal,
            message: String::new(),
            can_suggest: false,
        }
    }

    /// Replaces the list, keeping the selection on `focus` (a session ID)
    /// when given, else on the same session, else at the same row.
    pub fn set_sessions(&mut self, sessions: Vec<Session>, focus: Option<&str>) {
        let keep = focus
            .map(str::to_owned)
            .or_else(|| self.selected_session().map(|s| s.id.clone()));
        self.sessions = sessions;
        self.selected = keep
            .and_then(|id| self.sessions.iter().position(|s| s.id == id))
            .unwrap_or(self.selected)
            .min(self.sessions.len().saturating_sub(1));
    }

    /// The lowest number no session is named, so a freed `0` is reused
    /// (tmux itself keeps counting up from its last session ID).
    pub fn free_number(&self) -> u32 {
        (0..)
            .find(|n: &u32| !self.sessions.iter().any(|s| s.name == n.to_string()))
            .unwrap_or(0)
    }

    pub fn selected_session(&self) -> Option<&Session> {
        self.sessions.get(self.selected)
    }

    /// The session the client should move to if `id` is killed.
    pub fn fallback_for(&self, id: &str) -> Option<&Session> {
        let index = self.sessions.iter().position(|s| s.id == id)?;
        self.sessions
            .get(index + 1)
            .or_else(|| index.checked_sub(1).and_then(|i| self.sessions.get(i)))
    }

    /// Takes `tmux-name`'s answer for session `id`: a name opens the rename
    /// prompt with it, an error shows in the footer. Ignored unless the
    /// picker is still waiting on that session.
    pub fn named(&mut self, id: &str, result: Result<String, String>) {
        if !matches!(&self.mode, Mode::Naming { id: waiting } if waiting == id) {
            return;
        }
        match result {
            Ok(text) => self.mode = Mode::Rename { text },
            Err(e) => {
                self.mode = Mode::Normal;
                self.message = e;
            }
        }
    }

    pub fn handle_key(&mut self, key: KeyEvent) -> Action {
        let ctrl = key.modifiers.contains(KeyModifiers::CONTROL);
        if ctrl && key.code == KeyCode::Char('c') {
            return Action::Quit;
        }
        self.message.clear();
        match &mut self.mode {
            Mode::Normal => self.normal_key(key.code),
            Mode::Naming { .. } => {
                if key.code == KeyCode::Esc {
                    self.mode = Mode::Normal;
                }
                Action::None
            }
            Mode::ConfirmKill => {
                self.mode = Mode::Normal;
                match (key.code, self.selected_session()) {
                    (KeyCode::Char('y' | 'x'), Some(s)) => Action::Kill(s.id.clone()),
                    _ => Action::None,
                }
            }
            Mode::Rename { text } => {
                match key.code {
                    KeyCode::Char('u') if ctrl => text.clear(),
                    KeyCode::Char('w') if ctrl => {
                        let trimmed = text.trim_end_matches(' ').len();
                        let cut = text[..trimmed].rfind(' ').map_or(0, |i| i + 1);
                        text.truncate(cut);
                    }
                    KeyCode::Char(c) if !ctrl => text.push(c),
                    KeyCode::Backspace => {
                        text.pop();
                    }
                    KeyCode::Esc => self.mode = Mode::Normal,
                    KeyCode::Enter => {
                        let name = text.trim().to_owned();
                        self.mode = Mode::Normal;
                        return match self.selected_session() {
                            Some(s) if !name.is_empty() && name != s.name => {
                                Action::Rename(s.id.clone(), name)
                            }
                            _ => Action::None,
                        };
                    }
                    _ => {}
                }
                Action::None
            }
        }
    }

    fn normal_key(&mut self, code: KeyCode) -> Action {
        let count = self.sessions.len();
        match code {
            KeyCode::Esc | KeyCode::Char('q') => return Action::Quit,
            KeyCode::Char('j') | KeyCode::Down if count > 0 => {
                self.selected = (self.selected + 1) % count;
            }
            KeyCode::Char('k') | KeyCode::Up if count > 0 => {
                self.selected = (self.selected + count - 1) % count;
            }
            KeyCode::Char('g') | KeyCode::Home => self.selected = 0,
            KeyCode::Char('G') | KeyCode::End => self.selected = count.saturating_sub(1),
            KeyCode::Char(c @ '1'..='9') => {
                if let Some(s) = self.sessions.get(c as usize - '1' as usize) {
                    return Action::Switch(s.id.clone());
                }
            }
            KeyCode::Enter => {
                if let Some(s) = self.selected_session() {
                    return Action::Switch(s.id.clone());
                }
            }
            KeyCode::Char('n') => return Action::New,
            KeyCode::Char('r') => {
                if let Some(s) = self.selected_session() {
                    let text = s.name.clone();
                    self.mode = Mode::Rename { text };
                }
            }
            KeyCode::Char('a') if self.can_suggest => {
                if let Some(s) = self.selected_session() {
                    let id = s.id.clone();
                    self.mode = Mode::Naming { id: id.clone() };
                    return Action::Suggest(id);
                }
            }
            KeyCode::Char('x') if count > 0 => self.mode = Mode::ConfirmKill,
            _ => {}
        }
        Action::None
    }
}
