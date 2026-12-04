//! Triggers' matches in a terminal's logical lines.

use lokyr_search::{Case, MOST_CHARS, TriggerMatch, Triggers};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{Options, Terminal};

fn printed(cols: u16, rows: u16, text: &str) -> Terminal {
    let mut terminal = Terminal::new(cols, rows, Options::default());
    Parser::new().advance(&mut terminal, text.as_bytes());
    terminal
}

fn triggers(patterns: &[(&str, Case)]) -> Triggers {
    Triggers::new(patterns).unwrap()
}

/// The matches of `triggers` in the lines of `terminal` whose first row is
/// in `rows`, of the screen's rows, each of its trigger, its cells and its
/// groups.
fn matches(
    terminal: &Terminal,
    triggers: &Triggers,
    rows: std::ops::Range<usize>,
    most: usize,
) -> Vec<TriggerMatch> {
    lokyr_search::match_lines(terminal.screen_rows(), rows, triggers, most)
}

#[test]
fn a_line_s_matches_are_each_trigger_s_with_its_cells_and_groups() {
    let terminal = printed(40, 4, "error: one\r\nok\r\nwarning: two error\r\n");
    let triggers = triggers(&[
        (r"error", Case::Sensitive),
        (r"(warn)ing: (\w+)", Case::Sensitive),
    ]);
    let found = matches(&terminal, &triggers, 0..3, 100);
    assert_eq!(
        found,
        [
            TriggerMatch {
                trigger: 0,
                start: (0, 0),
                end: (0, 4),
                groups: vec![],
                line: "error: one".to_owned(),
                text: "error".to_owned(),
            },
            TriggerMatch {
                trigger: 0,
                start: (2, 13),
                end: (2, 17),
                groups: vec![],
                line: "warning: two error".to_owned(),
                text: "error".to_owned(),
            },
            TriggerMatch {
                trigger: 1,
                start: (2, 0),
                end: (2, 11),
                groups: vec![Some("warn".to_owned()), Some("two".to_owned())],
                line: "warning: two error".to_owned(),
                text: "warning: two".to_owned(),
            },
        ]
    );
}

#[test]
fn a_wrapped_line_matches_as_one_across_its_rows() {
    let terminal = printed(10, 4, "0123456789abcdef\r\n");
    let triggers = triggers(&[("8[0-9a-f]+c", Case::Sensitive)]);
    let found = matches(&terminal, &triggers, 0..2, 100);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].start, found[0].end), ((0, 8), (1, 2)));
}

#[test]
fn a_line_that_starts_before_the_rows_is_left_out() {
    let terminal = printed(10, 4, "0123456789abcdef\r\nabc\r\n");
    let triggers = triggers(&[("[a-f]+", Case::Sensitive)]);
    // From the wrapped line's second row: its line was matched already.
    let found = matches(&terminal, &triggers, 1..3, 100);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].start, (2, 0));
}

#[test]
fn each_trigger_takes_its_own_case() {
    let terminal = printed(40, 3, "Error and error\r\n");
    let triggers = triggers(&[("error", Case::Sensitive), ("ERROR", Case::Insensitive)]);
    let found: Vec<(usize, (usize, u16))> = matches(&terminal, &triggers, 0..1, 100)
        .into_iter()
        .map(|found| (found.trigger, found.start))
        .collect();
    assert_eq!(found, [(0, (0, 10)), (1, (0, 0)), (1, (0, 10))]);
}

#[test]
fn a_long_line_is_matched_of_its_first_characters_alone() {
    let cols = 80u16;
    let mut text = "x".repeat(MOST_CHARS - 3);
    text.push_str("END");
    text.push_str("after");
    text.push_str("\r\n");
    let rows = u16::try_from(text.len() / usize::from(cols) + 3).unwrap();
    let terminal = printed(cols, rows, &text);
    let line_rows = text.len() / usize::from(cols) + 1;
    let triggers = triggers(&[("END", Case::Sensitive), ("after", Case::Sensitive)]);
    let found = matches(&terminal, &triggers, 0..line_rows, 100);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].trigger, 0);
}

#[test]
fn a_line_of_no_match_gives_none_and_the_matches_stop_at_their_bound() {
    let terminal = printed(40, 3, "nothing here\r\naaaa\r\n");
    let triggers = triggers(&[("z", Case::Sensitive)]);
    assert!(matches(&terminal, &triggers, 0..2, 100).is_empty());
    let triggers = self::triggers(&[("a", Case::Sensitive)]);
    assert_eq!(matches(&terminal, &triggers, 0..2, 3).len(), 3);
    assert!(matches(&terminal, &triggers, 0..2, 0).is_empty());
}

#[test]
fn a_match_of_part_of_a_wide_character_does_not_count() {
    // An empty match, and a match inside a cell, count not; a wide
    // character's match ends at its first half.
    let terminal = printed(20, 3, "a漢b\r\n");
    let triggers = triggers(&[("x*", Case::Sensitive), ("漢", Case::Sensitive)]);
    let found = matches(&terminal, &triggers, 0..1, 100);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        (found[0].trigger, found[0].start, found[0].end),
        (1, (0, 1), (0, 1))
    );
}

#[test]
fn a_pattern_that_does_not_compile_is_told_by_its_index() {
    let Err((at, error)) = Triggers::new(&[("ok", Case::Sensitive), ("(", Case::Sensitive)]) else {
        panic!("a pattern of an open group compiles");
    };
    assert_eq!(at, 1);
    assert!(error.to_string().contains("does not compile"), "{error}");
}

#[test]
fn a_line_s_text_gives_the_matches_that_its_cells_give() {
    // A wrapped line of 10 columns, and its cells' matches alike.
    let text = "0123456789abcdef error: x  ";
    let terminal = printed(10, 5, &format!("{text}\r\n"));
    let triggers = triggers(&[("9abc", Case::Sensitive), (r"error: (\w)", Case::Sensitive)]);
    let of_cells = matches(&terminal, &triggers, 0..3, 100);
    let of_text = lokyr_search::match_text(text.as_bytes(), 10, &triggers, 100);
    assert_eq!(of_text, of_cells);
    assert_eq!(of_text.len(), 2);
    // Of no match, and of none asked, none.
    assert!(lokyr_search::match_text(b"nothing", 10, &triggers, 100).is_empty());
    assert!(lokyr_search::match_text(text.as_bytes(), 10, &triggers, 0).is_empty());
}

#[test]
fn a_line_whose_first_row_left_the_scrollback_has_no_start() {
    // A scrollback of no bytes keeps the screen's pages alone, fewer rows
    // than a line of 2 000 rows of 200 columns.
    let options = Options {
        scrollback: lokyr_vt_core::page::Scrollback {
            limit: 0,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(200, 10, options);
    let long = "x".repeat(200 * 2000);
    Parser::new().advance(&mut terminal, format!("{long}\r\nafter\r\n").as_bytes());
    let rows = terminal.screen_rows();
    let total = rows.total_rows();
    assert!(total < 2000 && total > 20, "{total}");
    // Its last row, above `after` and the cursor's, walked back to the
    // list's first, a row of its middle.
    let after = total - 2;
    assert_eq!(lokyr_search::trigger_line_start(rows, after - 1), None);
    // The next line's, found.
    assert_eq!(lokyr_search::trigger_line_start(rows, after), Some(after));
}

#[test]
fn a_line_past_the_matched_rows_is_walked_back_no_further_and_read_of_its_first_rows() {
    // A line of 300 000 characters over 7 500 rows of 40 columns, then one
    // of its own.
    let long = "x".repeat(300_000);
    let terminal = printed(40, 7600, &format!("{long} error\r\nerror after\r\n"));
    let rows = terminal.screen_rows();
    let cols = 40;
    let most = (MOST_CHARS / cols + 1) * 64;
    // Its last row's start, past 64 times the rows that the matched cells
    // take: none, of a walk of those rows alone.
    let last = 300_006 / cols;
    assert_eq!(lokyr_search::trigger_line_start(rows, last), None);
    // A row within them, and the next line's, found.
    assert_eq!(lokyr_search::trigger_line_start(rows, most - 1), Some(0));
    assert_eq!(
        lokyr_search::trigger_line_start(rows, last + 1),
        Some(last + 1)
    );
    // Its matches of its first cells, and the next line's after it, of the
    // rows' numbers past the whole line.
    let triggers = triggers(&[(r"error", Case::Sensitive)]);
    let found = matches(&terminal, &triggers, 0..last + 2, 100);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].start, (last + 1, 0));
}
