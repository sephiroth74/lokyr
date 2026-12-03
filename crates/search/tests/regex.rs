//! Regex search over a terminal's rows, and searches that another thread
//! cancels.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use lokyr_search::{Cancelled, Case, Direction, Match, Query};
use lokyr_vt_core::page::{PageList, PinId, Position, Scrollback};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{Options, Terminal};

fn printed(cols: u16, rows: u16, text: &str) -> Terminal {
    let mut terminal = Terminal::new(cols, rows, Options::default());
    Parser::new().advance(&mut terminal, text.as_bytes());
    terminal
}

fn at(terminal: &Terminal, y: u16, col: u16) -> Position {
    let (page, row) = terminal.screen_rows().screen_row_id(y);
    Position { page, row, col }
}

fn place(list: &PageList, pin: PinId) -> (u16, u16) {
    let (col, y) = list.pin_on_screen(pin).expect("on the screen");
    (y, col)
}

fn find(list: &mut PageList, query: &Query, from: Position, direction: Direction) -> Option<Match> {
    lokyr_search::find(list, query, from, direction, &AtomicBool::new(false)).unwrap()
}

/// Where `query` matches, from row and column `from`, as two cells of the
/// screen.
fn search(
    terminal: &mut Terminal,
    query: &Query,
    from: (u16, u16),
    direction: Direction,
) -> Option<((u16, u16), (u16, u16))> {
    let from = at(terminal, from.0, from.1);
    let rows = terminal.screen_rows_mut();
    let found = find(rows, query, from, direction)?;
    let places = (place(rows, found.start), place(rows, found.end));
    found.release(rows);
    Some(places)
}

fn regex(pattern: &str) -> Query {
    Query::regex(pattern, Case::Sensitive).unwrap()
}

#[test]
fn a_regex_matches_across_wrapped_rows() {
    let mut terminal = printed(10, 3, "0123456789abcdef");
    let query = regex("8[0-9a-f]+c");
    assert_eq!(
        search(&mut terminal, &query, (0, 0), Direction::Forward),
        Some(((0, 8), (1, 2)))
    );
    assert_eq!(
        search(&mut terminal, &query, (2, 0), Direction::Backward),
        Some(((0, 8), (1, 2)))
    );
    assert_eq!(
        search(&mut terminal, &query, (0, 9), Direction::Forward),
        None
    );
}

#[test]
fn matches_do_not_overlap_either_way() {
    let mut terminal = printed(10, 2, "aaa");
    let query = regex("aa");
    assert_eq!(
        search(&mut terminal, &query, (1, 0), Direction::Backward),
        Some(((0, 0), (0, 1)))
    );
    assert_eq!(
        search(&mut terminal, &query, (0, 1), Direction::Forward),
        None
    );
    // A run is one match, whichever of its cells the search starts from.
    let mut terminal = printed(20, 2, "id 12345 axxxb");
    let digits = regex("[0-9]+");
    assert_eq!(
        search(&mut terminal, &digits, (0, 0), Direction::Forward),
        Some(((0, 3), (0, 7)))
    );
    assert_eq!(
        search(&mut terminal, &digits, (0, 4), Direction::Forward),
        None
    );
    assert_eq!(
        search(&mut terminal, &digits, (1, 0), Direction::Backward),
        Some(((0, 3), (0, 7)))
    );
    assert_eq!(
        search(&mut terminal, &regex("x*"), (0, 11), Direction::Backward),
        Some(((0, 10), (0, 12)))
    );
}

#[test]
fn an_insensitive_regex_folds_unicode() {
    let mut terminal = printed(20, 2, "Un ÉTÉ chaud");
    let unicode = Query::regex("été", Case::Insensitive).unwrap();
    assert_eq!(
        search(&mut terminal, &unicode, (0, 0), Direction::Forward),
        Some(((0, 3), (0, 5)))
    );
    // A literal folds ASCII only.
    let literal = Query::literal("été", Case::Insensitive).unwrap();
    assert_eq!(
        search(&mut terminal, &literal, (0, 0), Direction::Forward),
        None
    );
    // A pattern with capitals still sees the text as it is.
    let capitals = regex("[A-Z]+ ");
    assert_eq!(
        search(&mut terminal, &capitals, (0, 1), Direction::Forward),
        None
    );
    assert_eq!(
        search(&mut terminal, &regex("U[a-z]"), (0, 0), Direction::Forward),
        Some(((0, 0), (0, 1)))
    );
}

#[test]
fn whole_words_are_a_filter_on_the_matches() {
    let mut terminal = printed(30, 2, "cat concat cat_x cat.");
    for query in [
        Query::literal("cat", Case::Sensitive)
            .unwrap()
            .whole_word(true),
        regex("c.t").whole_word(true),
    ] {
        assert_eq!(
            search(&mut terminal, &query, (0, 0), Direction::Forward),
            Some(((0, 0), (0, 2)))
        );
        assert_eq!(
            search(&mut terminal, &query, (0, 1), Direction::Forward),
            Some(((0, 17), (0, 19)))
        );
        assert_eq!(
            search(&mut terminal, &query, (1, 0), Direction::Backward),
            Some(((0, 17), (0, 19)))
        );
        assert_eq!(
            search(&mut terminal, &query, (0, 17), Direction::Backward),
            Some(((0, 0), (0, 2)))
        );
    }
    let any = Query::literal("cat", Case::Sensitive).unwrap();
    assert_eq!(
        search(&mut terminal, &any, (0, 1), Direction::Forward),
        Some(((0, 7), (0, 9)))
    );
    // Backward too, a whole word can start inside a match that is not one.
    let mut terminal = printed(10, 2, "ba a a");
    let query = Query::literal("a a", Case::Sensitive)
        .unwrap()
        .whole_word(true);
    assert_eq!(
        search(&mut terminal, &query, (1, 0), Direction::Backward),
        Some(((0, 3), (0, 5)))
    );
    // A whole word can start inside a match that is not one.
    let mut terminal = printed(10, 2, "ba a a");
    let query = Query::literal("a a", Case::Sensitive)
        .unwrap()
        .whole_word(true);
    assert_eq!(
        search(&mut terminal, &query, (0, 0), Direction::Forward),
        Some(((0, 3), (0, 5)))
    );
    // Words in other scripts.
    let mut terminal = printed(30, 2, "été étés");
    let query = Query::literal("été", Case::Sensitive)
        .unwrap()
        .whole_word(true);
    assert_eq!(
        search(&mut terminal, &query, (0, 1), Direction::Forward),
        None
    );
}

#[test]
fn a_match_starts_at_a_cell_and_ends_with_one() {
    // "Résumé", decomposed: each e shares its cell with its accent.
    let mut terminal = printed(20, 2, "Re\u{301}sume\u{301} ok");
    let word = |text: &str| {
        Query::literal(text, Case::Sensitive)
            .unwrap()
            .whole_word(true)
    };
    for query in [
        word("sume"),
        word("sum"),
        regex(r"\bsume\b"),
        regex("\u{301}"),
    ] {
        assert_eq!(
            search(&mut terminal, &query, (0, 0), Direction::Forward),
            None,
            "{query:?}"
        );
    }
    assert_eq!(
        search(
            &mut terminal,
            &word("Re\u{301}sume\u{301}"),
            (0, 0),
            Direction::Forward
        ),
        Some(((0, 0), (0, 5)))
    );
    // A match that starts inside a cluster does not count, nor one that
    // ends inside it, either way, even when nothing else takes its place.
    let mut terminal = printed(10, 2, "e\u{301}x");
    for pattern in ["\u{301}x", "e", "e|\u{301}x"] {
        let query = regex(pattern);
        assert_eq!(
            search(&mut terminal, &query, (0, 0), Direction::Forward),
            None,
            "{pattern:?}"
        );
        assert_eq!(
            search(&mut terminal, &query, (1, 0), Direction::Backward),
            None,
            "{pattern:?}"
        );
    }
}

#[test]
fn a_long_line_takes_time_in_proportion_to_its_length() {
    // Lines of 64 000 cells, on screens that hold them.
    let timed = |terminal: &mut Terminal, query: &Query, from, direction| {
        let started = Instant::now();
        assert_eq!(search(terminal, query, from, direction), None);
        started.elapsed()
    };
    // An empty match at every cell, which does not count: backward goes
    // through the line once, rather than from its start again after each.
    let mut letters = printed(80, 801, &"b".repeat(64_000));
    let empty = timed(&mut letters, &regex("x*"), (800, 0), Direction::Backward);
    // A match at every cell, none of them a whole word: whole word reads
    // the cells next to each, rather than the whole line's text.
    let mut wide = printed(160, 801, &"\u{4e2d}".repeat(64_000));
    let word = Query::literal("\u{4e2d}", Case::Sensitive)
        .unwrap()
        .whole_word(true);
    let forward = timed(&mut wide, &word, (0, 0), Direction::Forward);
    let backward = timed(&mut wide, &word, (800, 0), Direction::Backward);
    for took in [empty, forward, backward] {
        assert!(
            took < Duration::from_secs(2),
            "{empty:?}, {forward:?}, {backward:?}"
        );
    }
}

#[test]
fn every_match_of_a_long_line_comes_in_one_pass() {
    // One logical line of 64 000 cells, 21 333 matches: found one at a time,
    // each search went through the line again, in seconds.
    let mut terminal = printed(80, 801, &"ab ".repeat(21_333));
    let query = Query::literal("ab", Case::Sensitive).unwrap();
    let started = Instant::now();
    let found = all_starts(&mut terminal, &query, 0..801);
    let took = started.elapsed();
    assert_eq!(found.len(), 21_333);
    assert!(took < Duration::from_secs(2), "{took:?}");
    assert_eq!(terminal.screen_rows().pins(), 0);
}

#[test]
fn a_pass_pins_as_many_matches_as_it_is_asked_and_counts_them_all() {
    let mut terminal = printed(80, 801, &"ab ".repeat(21_333));
    let query = Query::literal("ab", Case::Sensitive).unwrap();
    let rows = terminal.screen_rows_mut();
    let found = lokyr_search::find_all(rows, &query, 0..801, 10, &AtomicBool::new(false)).unwrap();
    assert_eq!(found.count, 21_333);
    assert_eq!(found.pinned.len(), 10);
    assert_eq!(rows.pins(), 20, "a start and an end each");
    let first = rows.pin_position(found.pinned[0].start).unwrap();
    assert_eq!(
        (rows.row_index(first.page, first.row), first.col),
        (Some(0), 0)
    );
    for hit in found.pinned {
        hit.release(rows);
    }
    assert_eq!(rows.pins(), 0);
}

#[test]
fn a_limit_pins_the_first_matches_of_any_range() {
    // Lines of 17 cells, each across two rows of 10.
    let mut terminal = printed(10, 12, &"ab ab ab ab ab ab\r\n".repeat(6));
    let query = Query::literal("ab", Case::Sensitive).unwrap();
    let rows = terminal.screen_rows_mut();
    let cancel = AtomicBool::new(false);
    // Where the start of each match is: its row's index and its column.
    let starts = |rows: &PageList, matches: &[Match]| -> Vec<(Option<usize>, u16)> {
        matches
            .iter()
            .map(|found| {
                let start = rows.pin_position(found.start).unwrap();
                (rows.row_index(start.page, start.row), start.col)
            })
            .collect()
    };
    // From the first row, and from a row that goes on the line before it.
    for range in [0..12, 1..12, 3..8] {
        let all = lokyr_search::find_all(rows, &query, range.clone(), usize::MAX, &cancel).unwrap();
        let every = starts(rows, &all.pinned);
        assert_eq!(all.count, every.len());
        for limit in [0, 1, 3, all.count, all.count + 5] {
            let some = lokyr_search::find_all(rows, &query, range.clone(), limit, &cancel).unwrap();
            assert_eq!(some.count, all.count, "{range:?}, {limit}");
            assert_eq!(
                starts(rows, &some.pinned),
                every[..limit.min(all.count)],
                "{range:?}, {limit}"
            );
            for found in some.pinned {
                found.release(rows);
            }
        }
        for found in all.pinned {
            found.release(rows);
        }
    }
    assert_eq!(rows.pins(), 0);
}

#[test]
fn a_cancelled_pass_stops() {
    let mut terminal = printed(10, 2, "abc");
    let rows = terminal.screen_rows_mut();
    let query = regex("b");
    assert_eq!(
        lokyr_search::find_all(rows, &query, 0..2, usize::MAX, &AtomicBool::new(true)),
        Err(Cancelled)
    );
    assert_eq!(
        lokyr_search::find_all(rows, &query, 1..1, usize::MAX, &AtomicBool::new(false)),
        Ok(lokyr_search::Matches {
            pinned: Vec::new(),
            count: 0
        })
    );
}

#[test]
fn unicode_word_boundaries_work_on_text_that_is_not_ascii() {
    let mut terminal = printed(20, 2, "un étés été chaud");
    let query = regex(r"\bété\b");
    assert_eq!(
        search(&mut terminal, &query, (0, 0), Direction::Forward),
        Some(((0, 8), (0, 10)))
    );
}

#[test]
fn empty_matches_do_not_count_and_anchors_hold_to_the_line() {
    let mut terminal = printed(10, 3, "aaxx\r\nxxabc\r\nabc");
    assert_eq!(
        search(&mut terminal, &regex("x*"), (0, 0), Direction::Forward),
        Some(((0, 2), (0, 3)))
    );
    assert_eq!(
        search(&mut terminal, &regex("^abc"), (0, 0), Direction::Forward),
        Some(((2, 0), (2, 2)))
    );
    assert_eq!(
        search(&mut terminal, &regex("x$"), (0, 0), Direction::Forward),
        Some(((0, 3), (0, 3)))
    );
    // Searching from the middle of a line does not make it its start.
    assert_eq!(
        search(&mut terminal, &regex("^abc"), (1, 2), Direction::Forward),
        Some(((2, 0), (2, 2)))
    );
}

#[test]
fn a_pattern_that_does_not_compile_is_an_error() {
    let error = Query::regex("(unclosed", Case::Sensitive).unwrap_err();
    assert!(error.to_string().contains("does not compile"), "{error}");
}

#[test]
fn another_thread_cancels_a_running_search() {
    // A long scrollback without a match, searched again and again until
    // the flag stops a search.
    let options = Options {
        scrollback: Scrollback {
            limit: 64 << 20,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(120, 24, options);
    let line = format!("{}\r\n", "lorem ipsum dolor sit amet ".repeat(4));
    Parser::new().advance(&mut terminal, line.repeat(20_000).as_bytes());
    let query = Query::regex("[0-9]{3}x", Case::Sensitive).unwrap();
    // How long a whole search takes, in this build.
    let whole = {
        let from = at(&terminal, 23, 0);
        let started = Instant::now();
        let rows = terminal.screen_rows_mut();
        let found = lokyr_search::find(
            rows,
            &query,
            from,
            Direction::Backward,
            &AtomicBool::new(false),
        );
        assert_eq!(found, Ok(None));
        started.elapsed()
    };
    let cancel = Arc::new(AtomicBool::new(false));
    let searcher = {
        let cancel = Arc::clone(&cancel);
        std::thread::spawn(move || {
            loop {
                let from = at(&terminal, 23, 0);
                let rows = terminal.screen_rows_mut();
                match lokyr_search::find(rows, &query, from, Direction::Backward, &cancel) {
                    Ok(None) => {}
                    Ok(Some(_)) => panic!("nothing to find"),
                    Err(Cancelled) => return Instant::now(),
                }
            }
        })
    };
    // Halfway through a search, as likely as not.
    std::thread::sleep(whole / 2);
    let asked = Instant::now();
    cancel.store(true, Ordering::Relaxed);
    let stopped = searcher.join().unwrap();
    // A search that did not stop would have gone on to its end.
    let took = stopped.duration_since(asked);
    assert!(
        took < whole / 4,
        "stopped {took:?} after the flag; a search takes {whole:?}"
    );
    assert_eq!(Cancelled.to_string(), "the search was cancelled");
}

/// The first cell of every match, going forward from each match's next
/// cell.
fn starts(terminal: &mut Terminal, query: &Query, cols: u16) -> Vec<Position> {
    let mut from = {
        let (page, row) = terminal.screen_rows().row_at(0).unwrap();
        Position { page, row, col: 0 }
    };
    let mut found = Vec::new();
    while let Some(hit) = find(terminal.screen_rows_mut(), query, from, Direction::Forward) {
        let rows = terminal.screen_rows_mut();
        let start = rows.pin_position(hit.start).unwrap();
        hit.release(rows);
        found.push(start);
        from = if start.col + 1 < cols {
            Position {
                col: start.col + 1,
                ..start
            }
        } else {
            let index = rows.row_index(start.page, start.row).unwrap() + 1;
            match rows.row_at(index) {
                Some((page, row)) => Position { page, row, col: 0 },
                None => break,
            }
        };
    }
    found
}

/// The first cell of every match, going backward from each match's start,
/// from the last row, which is empty, in the order of the rows.
fn starts_backward(terminal: &mut Terminal, query: &Query) -> Vec<Position> {
    let rows = terminal.screen_rows();
    let (page, row) = rows.row_at(rows.total_rows() - 1).unwrap();
    let mut from = Position { page, row, col: 0 };
    let mut found = Vec::new();
    while let Some(hit) = find(terminal.screen_rows_mut(), query, from, Direction::Backward) {
        let rows = terminal.screen_rows_mut();
        from = rows.pin_position(hit.start).unwrap();
        hit.release(rows);
        found.push(from);
    }
    found.reverse();
    found
}

/// The first cell of every match that starts in the rows `rows`, found in
/// one pass.
fn all_starts(
    terminal: &mut Terminal,
    query: &Query,
    rows: std::ops::Range<usize>,
) -> Vec<Position> {
    let list = terminal.screen_rows_mut();
    let found =
        lokyr_search::find_all(list, query, rows, usize::MAX, &AtomicBool::new(false)).unwrap();
    assert_eq!(found.count, found.pinned.len());
    found
        .pinned
        .into_iter()
        .map(|hit| {
            let start = list.pin_position(hit.start).unwrap();
            hit.release(list);
            start
        })
        .collect()
}

/// `text` as a regex that matches it, for text of letters, spaces, `_`
/// and `.`.
fn escaped(text: &str) -> String {
    text.replace('.', "\\.")
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(256))]

    /// Forward from each match's next cell and backward from each match's
    /// first, literal text and a regex of it find the same matches, with
    /// wide characters, clusters, either case and whole words.
    #[test]
    fn either_way_and_either_kind_find_the_same_matches(
        lines in proptest::collection::vec("[aAb _.\u{4e2d}\u{e9}\u{301}]{0,12}", 1..10),
        needle in "[aAb_.\u{4e2d}\u{e9}\u{301}]{1,3}",
        cols in 3_u16..12,
        insensitive in proptest::bool::ANY,
        whole_word in proptest::bool::ANY,
    ) {
        let mut text = String::new();
        for line in &lines {
            text.push_str(line);
            text.push_str("\r\n");
        }
        let mut terminal = printed(cols, 4, &text);
        let case = if insensitive { Case::Insensitive } else { Case::Sensitive };
        let literal = Query::literal(&needle, case).unwrap().whole_word(whole_word);
        let regex = Query::regex(&escaped(&needle), case).unwrap().whole_word(whole_word);
        let forward = starts(&mut terminal, &literal, cols);
        proptest::prop_assert_eq!(&starts_backward(&mut terminal, &literal), &forward);
        proptest::prop_assert_eq!(&starts(&mut terminal, &regex, cols), &forward);
        proptest::prop_assert_eq!(&starts_backward(&mut terminal, &regex), &forward);
        // In one pass, over every row, or over two ranges that meet.
        let total = terminal.screen_rows().total_rows();
        for query in [&literal, &regex] {
            proptest::prop_assert_eq!(&all_starts(&mut terminal, query, 0..total + 3), &forward);
            let split = total / 2;
            let mut halves = all_starts(&mut terminal, query, 0..split);
            halves.extend(all_starts(&mut terminal, query, split..total));
            proptest::prop_assert_eq!(&halves, &forward);
        }
        proptest::prop_assert_eq!(terminal.screen_rows().pins(), 0);
    }

    /// A regex of plain letters finds what the same literal finds, whole
    /// words or not, either way.
    #[test]
    fn a_regex_of_letters_finds_what_the_literal_finds(
        lines in proptest::collection::vec("[ab .]{0,30}", 1..16),
        needle in "[ab]{1,3}",
        cols in 3_u16..12,
        whole_word in proptest::bool::ANY,
    ) {
        let mut text = String::new();
        for line in &lines {
            text.push_str(line);
            text.push_str("\r\n");
        }
        let mut terminal = printed(cols, 4, &text);
        let literal = Query::literal(&needle, Case::Sensitive).unwrap().whole_word(whole_word);
        let regex = Query::regex(&needle, Case::Sensitive).unwrap().whole_word(whole_word);
        let by_literal = starts(&mut terminal, &literal, cols);
        let by_regex = starts(&mut terminal, &regex, cols);
        proptest::prop_assert_eq!(&by_literal, &by_regex);
        proptest::prop_assert_eq!(&starts_backward(&mut terminal, &literal), &by_literal);
        proptest::prop_assert_eq!(&starts_backward(&mut terminal, &regex), &by_literal);
        proptest::prop_assert_eq!(terminal.screen_rows().pins(), 0);
    }
}

#[test]
fn an_insensitive_regex_sees_the_text_as_it_is() {
    // A group that asks for case again matches the text's own.
    let mut terminal = printed(10, 2, "Un un");
    let query = Query::regex("(?-i:U)N", Case::Insensitive).unwrap();
    assert_eq!(
        search(&mut terminal, &query, (0, 0), Direction::Forward),
        Some(((0, 0), (0, 1)))
    );
    assert_eq!(
        search(&mut terminal, &query, (0, 1), Direction::Forward),
        None
    );
}

#[test]
fn a_search_stops_inside_a_long_line() {
    // One logical line of 64 000 letters, on a screen that holds it: `a+`
    // matches from each of them, but none of its matches is a whole word,
    // as a letter follows each, so the search tries every one, either way,
    // which takes minutes.
    let mut terminal = printed(80, 801, &format!("{}b", "a".repeat(63_999)));
    let query = regex("a+").whole_word(true);
    let searches = [
        (query.clone(), (0, 0), Direction::Forward),
        (query, (800, 0), Direction::Backward),
    ];
    for (query, from, direction) in searches {
        let from = at(&terminal, from.0, from.1);
        let cancel = Arc::new(AtomicBool::new(false));
        let flag = {
            let cancel = Arc::clone(&cancel);
            std::thread::spawn(move || {
                std::thread::sleep(Duration::from_millis(100));
                cancel.store(true, Ordering::Relaxed);
                Instant::now()
            })
        };
        let rows = terminal.screen_rows_mut();
        let found = lokyr_search::find(rows, &query, from, direction, &cancel);
        let stopped = Instant::now();
        let asked = flag.join().unwrap();
        assert_eq!(found, Err(Cancelled), "{direction:?}");
        let took = stopped.duration_since(asked);
        assert!(
            took < Duration::from_secs(2),
            "{direction:?}: stopped {took:?} after the flag"
        );
    }
}

#[test]
fn a_cancelled_search_stops_either_way() {
    let mut terminal = printed(10, 2, "abc");
    let from = at(&terminal, 0, 0);
    let query = regex("b");
    let cancelled = AtomicBool::new(true);
    for direction in [Direction::Forward, Direction::Backward] {
        let rows = terminal.screen_rows_mut();
        assert_eq!(
            lokyr_search::find(rows, &query, from, direction, &cancelled),
            Err(Cancelled)
        );
    }
}

#[test]
fn a_smart_case_counts_a_regex_s_capital_letters_alone_not_its_escapes() {
    // Escapes of classes, of a capital letter, and a class's name: either
    // case matches.
    for pattern in [
        r"error:\s+\S+",
        r"\d+\D",
        r"\w+\W\w+",
        r"\P{Greek}rror",
        r"\p{Lu}rror",
        r"(?:e|x)rror\b",
    ] {
        assert_eq!(Case::smart(pattern, true), Case::Insensitive, "{pattern}");
    }
    let case = Case::smart(r"error:\s+\S+", true);
    for text in ["error: lost", "Error: lost", "ERROR: lost"] {
        let mut terminal = printed(20, 2, text);
        let query = Query::regex(r"error:\s+\S+", case).unwrap();
        assert_eq!(
            search(&mut terminal, &query, (0, 0), Direction::Forward),
            Some(((0, 0), (0, 10))),
            "{text}"
        );
    }
    // A capital letter of its own, a class's too, or written as an escape
    // of its code: only that case matches.
    for pattern in ["Error", r"[A-Z]rror", r"\x45rror", r"(?:E|x)rror"] {
        assert_eq!(Case::smart(pattern, true), Case::Sensitive, "{pattern}");
    }
    let mut terminal = printed(20, 2, "error: lost");
    let query = Query::regex("Error", Case::smart("Error", true)).unwrap();
    assert_eq!(
        search(&mut terminal, &query, (0, 0), Direction::Forward),
        None
    );
    // Text, of no escapes: any capital letter.
    assert_eq!(Case::smart(r"\S", false), Case::Sensitive);
    assert_eq!(Case::smart("error", false), Case::Insensitive);
    // A regex that does not parse, of its letters.
    assert_eq!(Case::smart("E(", true), Case::Sensitive);
    assert_eq!(Case::smart("e(", true), Case::Insensitive);
}
