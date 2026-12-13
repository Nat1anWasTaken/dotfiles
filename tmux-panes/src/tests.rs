use crate::overlay::{self, Fit, big, fields, fit, parse, tilde};

const LISTING: &str = "\
179\t48\t0\t0\t89\t48\t1\t0\t%3\t1\t2\tnvim\twork\t/Users/me/src/app
179\t48\t90\t0\t89\t48\t0\t0\t%7\t2\t2\tfish\twork\t/tmp/a\tb
";

#[test]
fn parse_names_each_pane() {
    let (window, entries) = parse(LISTING).unwrap();
    assert_eq!(window, (179, 48));
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].target, "work:2.1");
    assert_eq!((entries[0].id.as_str(), entries[0].index), ("%3", 1));
    assert!(entries[0].pane.active);
    assert_eq!(entries[1].target, "work:2.2");
    assert_eq!(entries[1].command, "fish");
    // A tab in the path stays in the path.
    assert_eq!(entries[1].path, "/tmp/a\tb");
}

#[test]
fn zoomed_window_shows_only_its_active_pane() {
    let zoomed = LISTING.replace("\t0\t%", "\t1\t%");
    let (_, entries) = parse(&zoomed).unwrap();
    assert_eq!(entries.iter().map(|e| e.id.as_str()).collect::<Vec<_>>(), ["%3"]);
}

#[test]
fn home_becomes_tilde() {
    assert_eq!(tilde("/Users/me/src", "/Users/me"), "~/src");
    assert_eq!(tilde("/Users/me", "/Users/me"), "~");
    assert_eq!(tilde("/Users/meg", "/Users/me"), "/Users/meg");
    assert_eq!(tilde("/tmp", ""), "/tmp");
}

#[test]
fn big_digits_line_up() {
    for n in [0, 7, 10, 42] {
        let rows = big(n);
        let width = tmux_ui::width(&rows[0]);
        assert!(rows.iter().all(|r| tmux_ui::width(r) == width), "{n}: {rows:?}");
    }
    assert_eq!(tmux_ui::width(&big(12)[0]), 11);
}

#[test]
fn card_rows_are_labelled() {
    let (_, entries) = parse(LISTING).unwrap();
    let rows = fields(&entries[0], "/Users/me");
    assert_eq!(rows.clone().map(|(label, _)| label), ["id", "cmd", "path"]);
    assert_eq!(rows.clone().map(|(_, value)| value), ["%3", "nvim", "~/src/app"].map(String::from));
    assert!(rows.iter().all(|(label, _)| label.len() <= overlay::LABEL_WIDTH));
}

#[test]
fn pane_size_picks_how_much_to_show() {
    assert_eq!(fit(40, overlay::FULL_ROWS), Fit::Full);
    assert_eq!(fit(40, overlay::FULL_ROWS - 1), Fit::Card);
    assert_eq!(fit(40, 5), Fit::Card);
    assert_eq!(fit(40, 4), Fit::Line);
    assert_eq!(fit(overlay::MIN_CARD_COLUMNS + 3, 40), Fit::Line);
}

#[test]
fn card_shares_the_digits_centre() {
    use crate::overlay::{ROW_CHROME, card_width};
    // Wide enough for the longest value, odd like a one-digit number.
    for values in [10, 11] {
        let width = card_width(8, values, 5, 80);
        assert!(width >= ROW_CHROME + values && width <= ROW_CHROME + values + 1);
        assert_eq!(width % 2, 1);
    }
    // A long title widens it.
    assert_eq!(card_width(30, 3, 5, 80), 37);
    assert_eq!(card_width(30, 3, 11, 80), 37);
    // Kept off the pane's edges and below the cap, still odd.
    assert_eq!(card_width(8, 60, 5, 30), 25);
    assert_eq!(card_width(8, 200, 5, 200), 55);
}

#[test]
fn long_paths_keep_their_tail() {
    use crate::overlay::truncate_left;
    assert_eq!(truncate_left("~/src/app", 20), "~/src/app");
    assert_eq!(truncate_left("/private/tmp/scratchpad/app", 12), "…atchpad/app");
    assert_eq!(truncate_left("/a/開發/app", 9), "…開發/app");
}
