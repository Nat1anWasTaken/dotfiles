//! What the overlay shows, kept free of terminal and tmux I/O: the panes
//! read from `list-panes`, the card drawn on each, and the big digits.

use tmux_ui::{self as ui, Pane};

/// Fields after `tmux_ui::PANE_FORMAT`, read by `parse`. The path comes
/// last so a tab in it cannot shift the fields before it.
pub const ENTRY_FORMAT: &str = "\t#{window_zoomed_flag}\t#{pane_id}\t#{pane_index}\t#{window_index}\t#{pane_current_command}\t#{session_name}\t#{pane_current_path}";

/// One pane and the names it can be reached by.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub pane: Pane,
    /// `%14`: stable for the pane's whole life.
    pub id: String,
    /// The number tmux's own `display-panes` shows; a digit key selects it.
    pub index: u32,
    /// `work:1.2`: session, window and pane, as `-t` takes it.
    pub target: String,
    pub command: String,
    pub path: String,
}

/// The window's size and the panes it shows. A zoomed window shows only
/// its active pane; the others keep stale geometry, so they are left out.
pub fn parse(out: &str) -> Option<((usize, usize), Vec<Entry>)> {
    let mut size = None;
    let mut entries = Vec::new();
    for line in out.lines() {
        let (window, pane, rest) = ui::parse_pane(line)?;
        let mut fields = rest.splitn(7, '\t');
        let zoomed = fields.next()? == "1";
        let id = fields.next()?.to_owned();
        let index = fields.next()?.parse().ok()?;
        let window_index = fields.next()?;
        let command = fields.next()?.to_owned();
        let session = fields.next()?;
        let path = fields.next().unwrap_or("").to_owned();
        size = Some(window);
        if zoomed && !pane.active {
            continue;
        }
        let target = format!("{session}:{window_index}.{index}");
        entries.push(Entry { pane, id, index, target, command, path });
    }
    Some((size?, entries))
}

/// `path` with the home directory written as `~`.
pub fn tilde(path: &str, home: &str) -> String {
    match path.strip_prefix(home) {
        Some(rest) if !home.is_empty() && (rest.is_empty() || rest.starts_with('/')) => format!("~{rest}"),
        _ => path.to_owned(),
    }
}

/// Rows of the big digit font.
pub const DIGIT_ROWS: usize = 5;

const DIGITS: [[&str; DIGIT_ROWS]; 10] = [
    ["▄▀▀▀▄", "█   █", "█   █", "█   █", "▀▄▄▄▀"],
    [" ▄█  ", "  █  ", "  █  ", "  █  ", " ▄█▄ "],
    ["▄▀▀▀▄", "    █", "  ▄▀ ", "▄▀   ", "█▄▄▄▄"],
    ["▄▀▀▀▄", "    █", "  ▀▀▄", "    █", "▀▄▄▄▀"],
    ["   █ ", "  ▄█ ", "▄▀ █ ", "▀▀▀█▀", "   █ "],
    ["█▀▀▀▀", "█▄▄▄ ", "    █", "    █", "▀▄▄▄▀"],
    [" ▄▀▀ ", "█    ", "█▀▀▀▄", "█   █", "▀▄▄▄▀"],
    ["▀▀▀▀█", "   ▄▀", "  █  ", " █   ", " █   "],
    ["▄▀▀▀▄", "█   █", "▄▀▀▀▄", "█   █", "▀▄▄▄▀"],
    ["▄▀▀▀▄", "█   █", "▀▄▄▄█", "    █", " ▄▄▀ "],
];

/// `n` in the big font, digits one column apart.
pub fn big(n: u32) -> [String; DIGIT_ROWS] {
    let digits: Vec<usize> = n.to_string().bytes().map(|b| usize::from(b - b'0')).collect();
    std::array::from_fn(|row| {
        digits.iter().map(|&d| DIGITS[d][row]).collect::<Vec<_>>().join(" ")
    })
}

/// The card's labelled rows, in order.
pub fn fields(entry: &Entry, home: &str) -> [(&'static str, String); 3] {
    [("id", entry.id.clone()), ("cmd", entry.command.clone()), ("path", tilde(&entry.path, home))]
}

/// Columns of the widest label.
pub const LABEL_WIDTH: usize = 4;

/// Columns of a card row that are not its value: the border, the space
/// `tmux_ui::row` keeps for its bar and padding, the label and two columns
/// between it and the value.
pub const ROW_CHROME: usize = 2 + 3 + LABEL_WIDTH + 2;

/// Rows of a card: the titled top border, the fields, the bottom border.
pub const CARD_ROWS: usize = 5;

/// Rows of a card with the big number inside: a blank row, the digits and
/// another blank row above the fields.
pub const FULL_ROWS: usize = CARD_ROWS + 1 + DIGIT_ROWS + 1;

/// The narrowest card worth drawing; a narrower pane gets one line.
pub const MIN_CARD_COLUMNS: usize = ROW_CHROME + 8;

/// The widest card: longer values are shortened rather than letting the
/// card run to the pane's edges.
pub const MAX_CARD_COLUMNS: usize = 56;

/// Columns kept clear between a card and its pane's edges: the margin the
/// popups keep around their frames.
pub const CARD_MARGIN: usize = ui::MARGIN_X as usize;

/// Outer width of a card holding `values` under a `title` that many
/// columns wide: room for both within `MAX_CARD_COLUMNS` and the pane's
/// margins, with a width that centres the big digit inside exactly.
pub fn card_width(title: usize, values: usize, digit_width: usize, columns: usize) -> usize {
    let room = columns.saturating_sub(2 * CARD_MARGIN).min(MAX_CARD_COLUMNS);
    let mut width = (ROW_CHROME + values).max(title + 6).min(room);
    if width % 2 != digit_width % 2 {
        width = if width < room { width + 1 } else { width - 1 };
    }
    width
}

/// `text` cut to `max` columns from the left, so a long path keeps the
/// directories nearest the pane: `…/src/app`.
pub fn truncate_left(text: &str, max: usize) -> String {
    if ui::width(text) <= max {
        return text.to_owned();
    }
    let mut tail: Vec<char> = Vec::new();
    let mut used = 1;
    for c in text.chars().rev() {
        let w = ui::width(c.encode_utf8(&mut [0; 4]));
        if used + w > max {
            break;
        }
        tail.push(c);
        used += w;
    }
    let tail: String = tail.into_iter().rev().collect();
    if max == 0 { String::new() } else { format!("…{tail}") }
}

/// How much of the overlay a `columns` x `rows` pane has room for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Fit {
    /// One card: the big digit inside, above the fields.
    Full,
    /// The card alone, its title led by the pane number.
    Card,
    /// One line shaped like a session manager row: number, target, ID.
    Line,
}

pub fn fit(columns: usize, rows: usize) -> Fit {
    if columns < MIN_CARD_COLUMNS + 2 * CARD_MARGIN || rows < CARD_ROWS {
        Fit::Line
    } else if rows >= FULL_ROWS {
        Fit::Full
    } else {
        Fit::Card
    }
}
