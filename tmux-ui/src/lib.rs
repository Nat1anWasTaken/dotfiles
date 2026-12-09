//! Shared look for the tmux popup pickers: one palette and the few drawing
//! primitives they need (padded rows, key hints, truncation by display width).
//!
//! The pickers run in borderless tmux popups and draw their own border with
//! `frame`, inset so the panel colour shows around it. `dot_tmux.conf` repeats
//! `PANEL`, `BORDER`, `SURFACE`, `TEXT` and `ACCENT` as hex for popup, menu
//! and prompt styles; change both together.

use std::io::{self, Write};

use crossterm::style::{Attribute, Color, Print, SetAttribute, SetBackgroundColor, SetForegroundColor};
use crossterm::{cursor, queue};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

const fn rgb(hex: u32) -> Color {
    Color::Rgb { r: (hex >> 16) as u8, g: (hex >> 8) as u8, b: hex as u8 }
}

/// Popup background (set by tmux `popup-style`; drawn only where rows need it).
pub const PANEL: Color = rgb(0x161b22);
/// Popup and menu borders.
pub const BORDER: Color = rgb(0x323c4b);
/// Highlighted row.
pub const SURFACE: Color = rgb(0x222b37);
/// Primary text.
pub const TEXT: Color = rgb(0xd8dee9);
/// Secondary text: counts, hint labels.
pub const MUTED: Color = rgb(0x8590a0);
/// Tertiary text: unselected shortcut digits.
pub const FAINT: Color = rgb(0x4d5766);
/// Selection bar, shortcut keys, prompt labels.
pub const ACCENT: Color = rgb(0x5cb8ff);
/// "This is the current one."
pub const GREEN: Color = rgb(0x6fcf97);
/// Attention without danger: search hits, window activity.
pub const WARN: Color = rgb(0xe3b341);
/// Destructive confirmation and errors.
pub const DANGER: Color = rgb(0xef6461);
/// Highlighted row while a destructive action awaits confirmation.
pub const DANGER_SURFACE: Color = rgb(0x3b2026);

// Used only in `dot_tmux.conf`: the status bar while waiting for a prefix
// command (#1a2e24, a green-tinted PANEL), pane borders (#2a323e), the
// selection in copy mode and tree mode (#284566) and search hits (#3a3220).

/// Panel columns left and right of the drawn border.
pub const MARGIN_X: u16 = 2;
/// Panel rows above and below the drawn border.
pub const MARGIN_Y: u16 = 1;

/// The region inside the drawn border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

/// Clears the popup, draws a rounded border inset by the margins with
/// `title` on its top edge, and returns the area inside it. Returns `None`
/// when the popup is too small to hold a border and one row.
pub fn frame(out: &mut impl Write, title: &str) -> io::Result<Option<Area>> {
    let (columns, rows) = crossterm::terminal::size().unwrap_or((80, 24));
    queue!(
        out,
        SetAttribute(Attribute::Reset),
        crossterm::terminal::Clear(crossterm::terminal::ClearType::All)
    )?;
    let (left, top) = (MARGIN_X, MARGIN_Y);
    let Some(outer_width) = columns.checked_sub(2 * MARGIN_X).filter(|&w| w >= 6) else {
        return Ok(None);
    };
    let Some(outer_height) = rows.checked_sub(2 * MARGIN_Y).filter(|&h| h >= 3) else {
        return Ok(None);
    };
    let inner = usize::from(outer_width - 2);
    let label = truncate(title, inner.saturating_sub(4));
    let label_width = if label.is_empty() { 0 } else { width(&label) + 2 };
    queue!(
        out,
        SetForegroundColor(BORDER),
        cursor::MoveTo(left, top),
        Print("╭─"),
    )?;
    if label_width > 0 {
        queue!(
            out,
            SetForegroundColor(ACCENT),
            SetAttribute(Attribute::Bold),
            Print(format!(" {label} ")),
            SetAttribute(Attribute::NormalIntensity),
            SetForegroundColor(BORDER),
        )?;
    }
    queue!(out, Print("─".repeat(inner - 1 - label_width)), Print("╮"))?;
    for y in top + 1..top + outer_height - 1 {
        queue!(
            out,
            cursor::MoveTo(left, y),
            Print("│"),
            cursor::MoveTo(left + outer_width - 1, y),
            Print("│"),
        )?;
    }
    queue!(
        out,
        cursor::MoveTo(left, top + outer_height - 1),
        Print(format!("╰{}╯", "─".repeat(inner))),
        SetAttribute(Attribute::Reset),
    )?;
    Ok(Some(Area { x: left + 1, y: top + 1, width: outer_width - 2, height: outer_height - 2 }))
}

/// Column where row text starts within an area (after the selection bar).
pub const TEXT_COLUMN: u16 = 1;

/// A run of text in one style.
#[derive(Clone, Debug, PartialEq)]
pub struct Span {
    pub text: String,
    pub fg: Color,
    pub bold: bool,
}

impl Span {
    pub fn new(text: impl Into<String>, fg: Color) -> Self {
        Span { text: text.into(), fg, bold: false }
    }

    pub fn bold(text: impl Into<String>, fg: Color) -> Self {
        Span { text: text.into(), fg, bold: true }
    }
}

/// Terminal columns `text` occupies.
pub fn width(text: &str) -> usize {
    UnicodeWidthStr::width(text)
}

/// Cuts `text` to at most `max` columns, ending in `…` when it was cut.
pub fn truncate(text: &str, max: usize) -> String {
    if width(text) <= max {
        return text.to_owned();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w + 1 > max {
            break;
        }
        out.push(c);
        used += w;
    }
    if max > 0 {
        out.push('…');
    }
    out
}

/// Pads `text` with spaces to exactly `columns` (after truncating).
pub fn fit(text: &str, columns: usize) -> String {
    let text = truncate(text, columns);
    let pad = columns.saturating_sub(width(&text));
    format!("{text}{}", " ".repeat(pad))
}

/// `key label` pairs for a footer, keys in the accent colour.
pub fn hints(pairs: &[(&str, &str)]) -> Vec<Span> {
    let mut spans = Vec::with_capacity(pairs.len() * 2);
    for (i, (key, label)) in pairs.iter().enumerate() {
        let gap = if i == 0 { "" } else { "   " };
        spans.push(Span::bold(format!("{gap}{key}"), ACCENT));
        spans.push(Span::new(format!(" {label}"), MUTED));
    }
    spans
}

/// How a list row is highlighted.
#[derive(Clone, Copy, PartialEq)]
pub enum Highlight {
    None,
    Selected,
    Danger,
}

/// Draws row `y` of `area` across its full width: a one-column selection
/// bar, then `left`, then `right` aligned to the right edge. Text past the
/// edge is cut.
pub fn row(
    out: &mut impl Write,
    area: Area,
    y: u16,
    highlight: Highlight,
    left: &[Span],
    right: &[Span],
) -> io::Result<()> {
    let columns = usize::from(area.width);
    let (bar, bg) = match highlight {
        Highlight::None => (None, None),
        Highlight::Selected => (Some(ACCENT), Some(SURFACE)),
        Highlight::Danger => (Some(DANGER), Some(DANGER_SURFACE)),
    };
    queue!(out, cursor::MoveTo(area.x, area.y + y))?;
    if let Some(bg) = bg {
        queue!(out, SetBackgroundColor(bg))?;
    }
    match bar {
        Some(color) => queue!(out, SetForegroundColor(color), Print("▌"))?,
        None => queue!(out, Print(" "))?,
    }
    // One column for the bar, one of padding at each side.
    let inner = columns.saturating_sub(3);
    let right_width: usize = right.iter().map(|s| width(&s.text)).sum();
    let right_width = if right_width + 2 <= inner { right_width } else { 0 };
    let left_room = inner - right_width - usize::from(right_width > 0);
    let used = spans(out, left, left_room)?;
    queue!(out, Print(" ".repeat(inner - right_width - used + 1)))?;
    if right_width > 0 {
        spans(out, right, right_width)?;
    }
    queue!(out, Print(" "), SetAttribute(Attribute::Reset))
}

/// Prints spans within `room` columns and returns the columns used.
fn spans(out: &mut impl Write, spans: &[Span], room: usize) -> io::Result<usize> {
    let mut used = 0;
    for span in spans {
        let text = truncate(&span.text, room - used);
        if text.is_empty() {
            break;
        }
        let attribute = if span.bold { Attribute::Bold } else { Attribute::NormalIntensity };
        queue!(out, SetForegroundColor(span.fg), SetAttribute(attribute), Print(&text))?;
        used += width(&text);
        if used >= room {
            break;
        }
    }
    Ok(used)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_counts_wide_characters() {
        assert_eq!(truncate("main", 8), "main");
        assert_eq!(truncate("session", 5), "sess…");
        assert_eq!(truncate("開發環境", 5), "開發…");
        assert_eq!(fit("開發", 6), "開發  ");
    }

    #[test]
    fn row_fills_exact_width() {
        for columns in [3u16, 10, 40] {
            let mut out = Vec::new();
            let left = [Span::new("a long session name here", TEXT)];
            let right = [Span::new("3 win", MUTED)];
            let area = Area { x: 0, y: 0, width: columns, height: 1 };
            row(&mut out, area, 0, Highlight::Selected, &left, &right).unwrap();
            let text = String::from_utf8(out).unwrap();
            let visible: String = strip_escapes(&text);
            assert_eq!(width(&visible), usize::from(columns), "{visible:?}");
        }
    }

    #[test]
    fn text_starts_at_text_column() {
        let mut out = Vec::new();
        let area = Area { x: 0, y: 0, width: 20, height: 1 };
        row(&mut out, area, 0, Highlight::None, &[Span::new("abc", TEXT)], &[]).unwrap();
        let visible = strip_escapes(&String::from_utf8(out).unwrap());
        assert_eq!(visible.find('a'), Some(usize::from(TEXT_COLUMN)));
    }

    fn strip_escapes(text: &str) -> String {
        let mut out = String::new();
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if c == '\x1b' {
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        break;
                    }
                }
            } else {
                out.push(c);
            }
        }
        out
    }
}
