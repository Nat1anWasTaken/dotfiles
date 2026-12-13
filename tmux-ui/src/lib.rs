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

/// The active pane in layout previews; also the copy-mode selection in
/// `dot_tmux.conf`.
pub const SELECTION: Color = rgb(0x284566);

// Used only in `dot_tmux.conf`: the status bar while waiting for a prefix
// command (#1a2e24, a green-tinted PANEL), pane borders (#2a323e) and
// search hits (#3a3220).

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
    queue!(
        out,
        SetAttribute(Attribute::Reset),
        crossterm::terminal::Clear(crossterm::terminal::ClearType::All)
    )?;
    match screen() {
        Some(outer) => frame_in(out, outer, title),
        None => Ok(None),
    }
}

/// The popup minus its margins: where `frame` draws its border.
pub fn screen() -> Option<Area> {
    let (columns, rows) = crossterm::terminal::size().unwrap_or((80, 24));
    Some(Area {
        x: MARGIN_X,
        y: MARGIN_Y,
        width: columns.checked_sub(2 * MARGIN_X)?,
        height: rows.checked_sub(2 * MARGIN_Y)?,
    })
}

/// Draws a rounded border around `outer` with `title` on its top edge and
/// returns the area inside it, or `None` when `outer` cannot hold a border
/// and one row. Does not clear first.
pub fn frame_in(out: &mut impl Write, outer: Area, title: &str) -> io::Result<Option<Area>> {
    let Area { x: left, y: top, width: outer_width, height: outer_height } = outer;
    if outer_width < 6 || outer_height < 3 {
        return Ok(None);
    }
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

/// Cuts one line of `capture-pane -e` output to `columns`, keeping its
/// colours (SGR sequences) and dropping every other escape and control
/// character; tabs become spaces. Returns the text and the columns it fills.
pub fn clip_ansi(line: &str, columns: usize) -> (String, usize) {
    let mut out = String::with_capacity(line.len());
    let mut used = 0;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\x1b' => match chars.next() {
                // CSI: parameters, then one final byte; only SGR is kept.
                Some('[') => {
                    let mut sequence = String::from("\x1b[");
                    for c in chars.by_ref() {
                        sequence.push(c);
                        if ('@'..='~').contains(&c) {
                            break;
                        }
                    }
                    if sequence.ends_with('m') {
                        out.push_str(&sequence);
                    }
                }
                // OSC (hyperlinks, titles): up to BEL or ST.
                Some(']') => {
                    while let Some(c) = chars.next() {
                        if c == '\x07' || (c == '\x1b' && chars.next_if_eq(&'\\').is_some()) {
                            break;
                        }
                    }
                }
                _ => {}
            },
            '\t' => {
                let spaces = (8 - used % 8).min(columns - used);
                out.extend(std::iter::repeat_n(' ', spaces));
                used += spaces;
            }
            c if c.is_control() => {}
            c => {
                let w = c.width().unwrap_or(0);
                if used + w > columns {
                    break;
                }
                out.push(c);
                used += w;
            }
        }
        if used >= columns {
            // Keep a trailing colour reset out of the way: the caller resets.
            break;
        }
    }
    (out, used)
}

/// The visible text of a captured line, without any escapes.
pub fn plain(line: &str) -> String {
    let (text, _) = clip_ansi(line, usize::MAX);
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            // Only SGR survives `clip_ansi`, and it ends in `m`.
            for c in chars.by_ref() {
                if c == 'm' {
                    break;
                }
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Prints `lines` of captured pane output into `area`, each cut to its
/// width and padded so nothing from an earlier frame shows through.
pub fn pane_text(out: &mut impl Write, area: Area, lines: &[String]) -> io::Result<()> {
    let columns = usize::from(area.width);
    for (y, line) in lines.iter().take(usize::from(area.height)).enumerate() {
        let (text, used) = clip_ansi(line, columns);
        queue!(
            out,
            cursor::MoveTo(area.x, area.y + y as u16),
            Print(text),
            SetAttribute(Attribute::Reset),
            Print(" ".repeat(columns - used)),
        )?;
    }
    Ok(())
}

/// Sends one whole frame drawn by `render` to `out` in a single write,
/// wrapped in a synchronized update. Drawing straight to stdout lets the
/// frame leave in pieces, and tmux can show a cleared popup in between.
pub fn present(
    out: &mut impl Write,
    render: impl FnOnce(&mut Vec<u8>) -> io::Result<()>,
) -> io::Result<()> {
    let mut frame = Vec::with_capacity(32 * 1024);
    queue!(frame, crossterm::terminal::BeginSynchronizedUpdate)?;
    render(&mut frame)?;
    queue!(frame, crossterm::terminal::EndSynchronizedUpdate)?;
    out.write_all(&frame)?;
    out.flush()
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
        let gap = if i == 0 { "" } else { "  " };
        spans.push(Span::bold(format!("{gap}{key}"), ACCENT));
        spans.push(Span::new(format!(" {label}"), MUTED));
    }
    spans
}

/// Format for `list-panes`, read by `parse_pane`. Callers may append more
/// tab-separated fields; `parse_pane` returns them untouched.
pub const PANE_FORMAT: &str =
    "#{window_width}\t#{window_height}\t#{pane_left}\t#{pane_top}\t#{pane_width}\t#{pane_height}\t#{pane_active}";

/// A pane's cells in its window.
#[derive(Clone, Debug, PartialEq)]
pub struct Pane {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
    pub active: bool,
}

/// One line of `PANE_FORMAT` output: the window size, the pane, and any
/// fields after the format's own.
pub fn parse_pane(line: &str) -> Option<((usize, usize), Pane, &str)> {
    let mut fields = line.splitn(8, '\t');
    let mut next = || fields.next()?.parse::<usize>().ok();
    let window = (next()?, next()?);
    let (left, top, width, height) = (next()?, next()?, next()?, next()?);
    let active = next()? == 1;
    let rest = fields.next().unwrap_or("");
    Some((window, Pane { left, top, width, height, active }, rest))
}

/// Window size and panes from `PANE_FORMAT` output.
pub fn parse_panes(out: &str) -> Option<((usize, usize), Vec<Pane>)> {
    let mut size = None;
    let mut panes = Vec::new();
    for line in out.lines() {
        let (window, pane, _) = parse_pane(line)?;
        size = Some(window);
        panes.push(pane);
    }
    Some((size?, panes))
}

/// The largest `columns` x `rows` box with the window's proportions, so a
/// preview is the window scaled down rather than stretched.
pub fn fit_aspect(window: (usize, usize), columns: usize, rows: usize) -> (usize, usize) {
    let (width, height) = (window.0.max(1), window.1.max(1));
    if width * rows <= height * columns {
        ((width * rows + height / 2) / height, rows)
    } else {
        (columns, (height * columns + width / 2) / width)
    }
}

/// Where each pane lands when its window is scaled onto a `columns` x
/// `rows` grid: column and row ranges, leaving one-cell gaps that stand in
/// for pane borders.
pub fn scale_panes(
    window: (usize, usize),
    panes: &[Pane],
    columns: usize,
    rows: usize,
) -> Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    // A pane owns its cells plus the border after it, so scale on
    // `size + 1` and give the last scaled cell back to the gap.
    let span = |start: usize, len: usize, total: usize, cells: usize| {
        let from = (start * (cells + 1) / (total + 1)).min(cells);
        let to = ((start + len + 1) * (cells + 1) / (total + 1)).saturating_sub(1);
        from..to.max(from + 1).min(cells)
    };
    panes
        .iter()
        .map(|p| (span(p.left, p.width, window.0, columns), span(p.top, p.height, window.1, rows)))
        .collect()
}

/// `scale_panes` as a grid: each cell holds the index of the pane covering
/// it, or `None` for a gap.
pub fn diagram(
    window: (usize, usize),
    panes: &[Pane],
    columns: usize,
    rows: usize,
) -> Vec<Vec<Option<usize>>> {
    let mut grid = vec![vec![None; columns]; rows];
    for (i, (xs, ys)) in scale_panes(window, panes, columns, rows).into_iter().enumerate() {
        for row in &mut grid[ys] {
            for cell in &mut row[xs.clone()] {
                *cell = Some(i);
            }
        }
    }
    grid
}

/// The box-drawing character for gap cell (`x`, `y`), joined towards the
/// neighbouring gap cells.
pub fn border_glyph(grid: &[Vec<Option<usize>>], x: usize, y: usize) -> char {
    let gap = |x: Option<usize>, y: Option<usize>| match (x, y) {
        (Some(x), Some(y)) => grid.get(y).and_then(|r| r.get(x)).is_some_and(Option::is_none),
        _ => false,
    };
    let up = gap(Some(x), y.checked_sub(1));
    let down = gap(Some(x), Some(y + 1));
    let left = gap(x.checked_sub(1), Some(y));
    let right = gap(Some(x + 1), Some(y));
    match (up || down, left || right) {
        (true, false) | (false, false) => '│',
        (false, true) => '─',
        (true, true) => match (up, down, left, right) {
            (true, true, true, true) => '┼',
            (true, true, false, true) => '├',
            (true, true, true, false) => '┤',
            (false, true, true, true) => '┬',
            (true, false, true, true) => '┴',
            (false, true, false, true) => '┌',
            (false, true, true, false) => '┐',
            (true, false, false, true) => '└',
            _ => '┘',
        },
    }
}

/// The rows of a pane capture worth showing in `rows` rows: trailing blank
/// lines dropped, then the last `rows` of what is left, so a shell prompt
/// at the bottom of a tall pane stays visible.
pub fn visible_tail(lines: &[String], rows: usize) -> &[String] {
    let end = lines.iter().rposition(|l| !plain(l).trim().is_empty()).map_or(0, |i| i + 1);
    &lines[end.saturating_sub(rows)..end]
}

/// Draws a window scaled down into `area` with its proportions kept and
/// centred: each pane shows the end of its capture cut to its scaled box,
/// with borders between them, the ones touching the active pane in the
/// accent colour. `captures` holds one capture per pane.
pub fn window_preview(
    out: &mut impl Write,
    area: Area,
    window: (usize, usize),
    panes: &[Pane],
    captures: &[Vec<String>],
) -> io::Result<()> {
    let (columns, rows) = fit_aspect(window, usize::from(area.width), usize::from(area.height));
    if columns == 0 || rows == 0 {
        return Ok(());
    }
    let x0 = area.x + (area.width - columns as u16) / 2;
    let y0 = area.y + (area.height - rows as u16) / 2;
    let boxes = scale_panes(window, panes, columns, rows);
    let grid = diagram(window, panes, columns, rows);
    for (i, (xs, ys)) in boxes.iter().enumerate() {
        let lines = captures.get(i).map_or(&[][..], |c| visible_tail(c, ys.len()));
        let mut lines = lines.to_vec();
        lines.resize(ys.len(), String::new());
        let text = Area { x: x0 + xs.start as u16, y: y0 + ys.start as u16, width: xs.len() as u16, height: ys.len() as u16 };
        pane_text(out, text, &lines)?;
    }
    let active = panes.iter().position(|p| p.active);
    for (y, row) in grid.iter().enumerate() {
        for (x, cell) in row.iter().enumerate() {
            if cell.is_some() {
                continue;
            }
            let near = |dx: isize, dy: isize| {
                let (nx, ny) = (x as isize + dx, y as isize + dy);
                (nx >= 0 && ny >= 0)
                    .then(|| grid.get(ny as usize).and_then(|r| r.get(nx as usize)).copied().flatten())
                    .flatten()
            };
            let touches_active = active.is_some()
                && [(-1, 0), (1, 0), (0, -1), (0, 1), (-1, -1), (1, -1), (-1, 1), (1, 1)]
                    .iter()
                    .any(|&(dx, dy)| near(dx, dy) == active);
            let color = if touches_active && panes.len() > 1 { ACCENT } else { BORDER };
            queue!(
                out,
                cursor::MoveTo(x0 + x as u16, y0 + y as u16),
                SetForegroundColor(color),
                Print(border_glyph(&grid, x, y)),
            )?;
        }
    }
    queue!(out, SetAttribute(Attribute::Reset))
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

    #[test]
    fn clip_ansi_keeps_colours_and_counts_columns() {
        let line = "\x1b[31mred\x1b[0m\ttab\x1b]8;;http://x\x1b\\link\x1b]8;;\x1b\\ 開發";
        let (text, used) = clip_ansi(line, 80);
        assert_eq!(text, "\x1b[31mred\x1b[0m     tablink 開發");
        assert_eq!(used, 20);
        let (text, used) = clip_ansi(line, 4);
        assert_eq!((plain(&text).as_str(), used), ("red ", 4));
        assert_eq!(plain(line), "red     tablink 開發");
        // A wide character that would straddle the edge is left out.
        assert_eq!(clip_ansi("ab開", 3), ("ab".to_owned(), 2));
    }

    #[test]
    fn diagram_scales_panes_with_gaps() {
        let out = "101\t20\t0\t0\t50\t20\t1\n101\t20\t51\t0\t50\t9\t0\n101\t20\t51\t10\t50\t10\t0\n";
        let (window, panes) = parse_panes(out).unwrap();
        assert_eq!(window, (101, 20));
        assert_eq!(panes[0], Pane { left: 0, top: 0, width: 50, height: 20, active: true });
        let grid = diagram(window, &panes, 21, 7);
        let text: Vec<String> = grid
            .iter()
            .enumerate()
            .map(|(y, row)| {
                row.iter()
                    .enumerate()
                    .map(|(x, c)| c.map_or_else(|| border_glyph(&grid, x, y), |i| char::from(b'1' + i as u8)))
                    .collect()
            })
            .collect();
        assert_eq!(
            text,
            [
                "1111111111│2222222222",
                "1111111111│2222222222",
                "1111111111├──────────",
                "1111111111│3333333333",
                "1111111111│3333333333",
                "1111111111│3333333333",
                "1111111111│3333333333",
            ]
        );
    }

    #[test]
    fn parse_pane_returns_extra_fields() {
        let (window, pane, rest) = parse_pane("80\t24\t0\t0\t80\t24\t1\t%3\t0: a\tb").unwrap();
        assert_eq!((window, pane.active, rest), ((80, 24), true, "%3\t0: a\tb"));
    }

    #[test]
    fn fit_aspect_keeps_proportions() {
        assert_eq!(fit_aspect((200, 50), 100, 40), (100, 25));
        assert_eq!(fit_aspect((100, 50), 100, 20), (40, 20));
        assert_eq!(fit_aspect((80, 24), 80, 24), (80, 24));
    }

    #[test]
    fn preview_shows_last_rows_above_trailing_blanks() {
        let lines: Vec<String> = ["a", "b", "\x1b[0m$ ls", "", "\x1b[0m  "].map(String::from).to_vec();
        assert_eq!(visible_tail(&lines, 2), &lines[1..3]);
        assert_eq!(visible_tail(&lines, 10), &lines[..3]);
        assert!(visible_tail(&lines[3..], 5).is_empty());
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
