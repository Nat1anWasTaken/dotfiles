use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::app::{Action, App, Mode, Session, popup_height};

fn session(id: &str, name: &str) -> Session {
    Session { id: id.into(), name: name.into(), windows: 1, attached: false }
}

fn app() -> App {
    let mut app = App::new("$1".into());
    app.set_sessions(
        vec![session("$0", "dev"), session("$1", "main"), session("$2", "notes")],
        Some("$1"),
    );
    app
}

fn press(app: &mut App, code: KeyCode) -> Action {
    app.handle_key(KeyEvent::new(code, KeyModifiers::NONE))
}

fn ctrl(app: &mut App, c: char) -> Action {
    app.handle_key(KeyEvent::new(KeyCode::Char(c), KeyModifiers::CONTROL))
}

fn type_text(app: &mut App, text: &str) {
    for c in text.chars() {
        press(app, KeyCode::Char(c));
    }
}

#[test]
fn parse_keeps_tabs_in_names() {
    let s = Session::parse("$3\t4\t1\tmy\tname").unwrap();
    assert_eq!(s, Session { id: "$3".into(), name: "my\tname".into(), windows: 4, attached: true });
    assert_eq!(Session::parse("$3\tx\t0\tname"), None);
}

#[test]
fn opens_on_current_session_and_wraps() {
    let mut app = app();
    assert_eq!(app.selected, 1);
    press(&mut app, KeyCode::Char('j'));
    press(&mut app, KeyCode::Char('j'));
    assert_eq!(app.selected, 0);
    press(&mut app, KeyCode::Up);
    assert_eq!(app.selected, 2);
}

#[test]
fn enter_and_digits_switch() {
    let mut app = app();
    assert_eq!(press(&mut app, KeyCode::Enter), Action::Switch("$1".into()));
    assert_eq!(press(&mut app, KeyCode::Char('3')), Action::Switch("$2".into()));
    assert_eq!(press(&mut app, KeyCode::Char('9')), Action::None);
}

#[test]
fn rename_prefills_and_submits_trimmed_name() {
    let mut app = app();
    press(&mut app, KeyCode::Char('r'));
    assert!(matches!(&app.mode, Mode::Rename { text } if text == "main"));
    ctrl(&mut app, 'u');
    type_text(&mut app, " work ");
    assert_eq!(press(&mut app, KeyCode::Enter), Action::Rename("$1".into(), "work".into()));
    assert_eq!(app.mode, Mode::Normal);
}

#[test]
fn rename_to_same_or_empty_does_nothing() {
    let mut app = app();
    press(&mut app, KeyCode::Char('r'));
    assert_eq!(press(&mut app, KeyCode::Enter), Action::None);
    press(&mut app, KeyCode::Char('r'));
    ctrl(&mut app, 'u');
    assert_eq!(press(&mut app, KeyCode::Enter), Action::None);
}

#[test]
fn new_creates_without_prompting() {
    let mut app = app();
    assert_eq!(press(&mut app, KeyCode::Char('n')), Action::New);
    assert_eq!(app.mode, Mode::Normal);
}

#[test]
fn letters_are_text_while_typing() {
    let mut app = app();
    press(&mut app, KeyCode::Char('r'));
    ctrl(&mut app, 'u');
    type_text(&mut app, "qxjnr");
    press(&mut app, KeyCode::Backspace);
    assert_eq!(press(&mut app, KeyCode::Enter), Action::Rename("$1".into(), "qxjn".into()));
}

#[test]
fn ctrl_w_deletes_last_word() {
    let mut app = app();
    press(&mut app, KeyCode::Char('r'));
    ctrl(&mut app, 'u');
    type_text(&mut app, "api server  ");
    ctrl(&mut app, 'w');
    assert!(matches!(&app.mode, Mode::Rename { text } if text == "api "));
}

#[test]
fn escape_cancels_prompt_without_quitting() {
    let mut app = app();
    press(&mut app, KeyCode::Char('r'));
    assert_eq!(press(&mut app, KeyCode::Esc), Action::None);
    assert_eq!(app.mode, Mode::Normal);
    assert_eq!(press(&mut app, KeyCode::Esc), Action::Quit);
}

#[test]
fn kill_needs_confirmation() {
    let mut app = app();
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(press(&mut app, KeyCode::Char('n')), Action::None);
    press(&mut app, KeyCode::Char('x'));
    assert_eq!(press(&mut app, KeyCode::Char('y')), Action::Kill("$1".into()));
}

#[test]
fn ctrl_c_quits_from_any_mode() {
    let mut app = app();
    press(&mut app, KeyCode::Char('r'));
    assert_eq!(ctrl(&mut app, 'c'), Action::Quit);
}

#[test]
fn fallback_prefers_next_then_previous() {
    let app = app();
    assert_eq!(app.fallback_for("$1").unwrap().id, "$2");
    assert_eq!(app.fallback_for("$2").unwrap().id, "$1");
    let mut lone = App::new("$0".into());
    lone.set_sessions(vec![session("$0", "dev")], None);
    assert_eq!(lone.fallback_for("$0"), None);
}

#[test]
fn reload_keeps_selection_or_row() {
    let mut app = app();
    press(&mut app, KeyCode::Char('j'));
    app.set_sessions(vec![session("$2", "notes"), session("$0", "dev")], None);
    assert_eq!(app.selected, 0);
    app.set_sessions(vec![session("$0", "dev")], None);
    assert_eq!(app.selected, 0);
    app.set_sessions(vec![session("$0", "dev"), session("$5", "new")], Some("$5"));
    assert_eq!(app.selected, 1);
}

#[test]
fn popup_height_grows_between_bounds() {
    assert_eq!(popup_height(0), 12);
    assert_eq!(popup_height(6), 12);
    assert_eq!(popup_height(7), 13);
    assert_eq!(popup_height(20), 26);
    assert_eq!(popup_height(500), 26);
}

#[test]
fn free_number_fills_the_lowest_gap() {
    let mut app = App::new("$0".into());
    assert_eq!(app.free_number(), 0);
    app.set_sessions(vec![session("$1", "1"), session("$2", "work"), session("$3", "3")], None);
    assert_eq!(app.free_number(), 0);
    app.set_sessions(vec![session("$0", "0"), session("$1", "1"), session("$3", "3")], None);
    assert_eq!(app.free_number(), 2);
    app.set_sessions(vec![session("$0", "00"), session("$1", "0")], None);
    assert_eq!(app.free_number(), 1);
}
