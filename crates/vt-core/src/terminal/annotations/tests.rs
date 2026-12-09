//! Annotations: made of cells or of the selection, shown as the view
//! moves, kept through a reflow and the scrollback, gone with their rows
//! or with their text, and kept by an archive that its reading gives back.

use super::*;
use crate::page::Scrollback;
use crate::parser::Parser;
use crate::terminal::{Options, Scroll, SelectionShape, SelectionUnit, Snapshot, WORD_SEPARATORS};

fn feed(terminal: &mut Terminal, text: &str) {
    Parser::new().advance(terminal, text.as_bytes());
}

fn fed(cols: u16, rows: u16, text: &str) -> Terminal {
    let mut terminal = Terminal::new(cols, rows, Options::default());
    feed(&mut terminal, text);
    terminal
}

/// The annotations' spans of a snapshot updated now, as `(id, row, first,
/// last)`.
fn shown(terminal: &mut Terminal) -> Vec<(u64, u16, u16, u16)> {
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    snapshot
        .annotations()
        .iter()
        .map(|span| (span.id, span.row, span.first, span.last))
        .collect()
}

/// `terminal`'s archive read back as one, by a terminal of `cols` columns
/// and `rows` rows.
fn restored(terminal: &Terminal, cols: u16, rows: u16) -> Terminal {
    let mut back = Terminal::new(cols, rows, Options::default());
    back.set_reading_archive(true);
    Parser::new().advance(&mut back, &terminal.archive(usize::MAX));
    back.end_reading_archive();
    back
}

/// The note and the text of each annotation that `terminal` keeps, oldest
/// first.
fn kept(terminal: &Terminal) -> Vec<(String, String)> {
    terminal
        .annotations
        .iter()
        .map(|annotation| (annotation.note.to_string(), annotation.text.to_string()))
        .collect()
}

#[test]
fn an_annotation_keeps_its_text_as_output_scrolls_it_and_the_view_moves() {
    let mut terminal = fed(20, 3, "find the error here\r\nnext");
    let pins = terminal.screen_rows().pins();
    // `error`, on the row numbered 0.
    let id = terminal.annotate((9, 0), (13, 0), "the build's").unwrap();
    assert_eq!(shown(&mut terminal), [(id, 0, 9, 13)]);
    assert_eq!(terminal.note(id), Some("the build's"));
    assert_eq!(terminal.annotated_text(id), Some("error"));
    assert_eq!(terminal.annotation_at((9, 0)), Some(id));
    assert_eq!(terminal.annotation_at((13, 0)), Some(id));
    assert_eq!(terminal.annotation_at((14, 0)), None);
    assert_eq!(terminal.annotation_at((9, 1)), None);
    // Two rows of output: the view shows it no more, and keeps it.
    feed(&mut terminal, "\r\na\r\nb\r\nc");
    assert_eq!(shown(&mut terminal), []);
    assert_eq!(terminal.annotations(), [id]);
    // The view up shows it at its row.
    terminal.scroll_viewport(Scroll::Up(2));
    assert_eq!(shown(&mut terminal), [(id, 0, 9, 13)]);
    terminal.scroll_viewport(Scroll::Bottom);
    // Its note edited, then taken away, of its pins.
    assert!(terminal.set_note(id, "a\tfault\n "));
    assert_eq!(terminal.note(id), Some("a fault"));
    assert!(terminal.unannotate(id));
    assert!(!terminal.unannotate(id));
    assert!(!terminal.set_note(id, "gone"));
    assert_eq!(terminal.screen_rows().pins(), pins);
    assert!(terminal.annotations().is_empty());
}

#[test]
fn an_annotation_across_lines_follows_a_reflow_at_any_width() {
    // `abcdefghij` and `klmn`, one line wrapped, then `second` on a line
    // of its own.
    let mut terminal = fed(10, 6, "abcdefghijklmn\r\nsecond");
    let id = terminal.annotate((8, 0), (2, 2), "both").unwrap();
    assert_eq!(
        shown(&mut terminal),
        [(id, 0, 8, 9), (id, 1, 0, 3), (id, 2, 0, 2)]
    );
    // Each line's row that does not wrap shows it to its text's end.
    // Wider, the first line is one row; narrower, three: it keeps its
    // text, of its line's end.
    terminal.resize(20, 6);
    assert_eq!(shown(&mut terminal), [(id, 0, 8, 13), (id, 1, 0, 2)]);
    terminal.resize(6, 6);
    assert_eq!(terminal.annotations(), [id]);
    assert!(!shown(&mut terminal).is_empty());
    terminal.resize(10, 6);
    assert_eq!(
        shown(&mut terminal),
        [(id, 0, 8, 9), (id, 1, 0, 3), (id, 2, 0, 2)]
    );
}

#[test]
fn an_annotation_leaves_blank_ends_out_and_holds_cells_of_no_other() {
    let mut terminal = fed(20, 4, "  two words  \r\nmore");
    // The blank cells at either end are left out.
    let id = terminal.annotate((0, 0), (15, 0), "").unwrap();
    assert_eq!(shown(&mut terminal), [(id, 0, 2, 10)]);
    // Cells that it holds one of, or all blank, or out of order: none.
    assert_eq!(terminal.annotate((10, 0), (3, 1), "over"), None);
    assert_eq!(terminal.annotate((12, 0), (15, 0), "blank"), None);
    assert_eq!(terminal.annotate((3, 1), (0, 1), "back"), None);
    assert_eq!(terminal.annotate((0, 1), (25, 1), "past"), None);
    assert_eq!(terminal.annotate((0, 9), (1, 9), "below"), None);
    // Beside it, one.
    assert!(terminal.annotate((0, 1), (3, 1), "more").is_some());
    // Of the alternate screen, none, and none shows there.
    feed(&mut terminal, "\x1b[?1049hpager");
    assert_eq!(terminal.annotate((0, 0), (4, 0), "page"), None);
    assert_eq!(terminal.annotation_at((2, 0)), None);
    assert_eq!(shown(&mut terminal), []);
    feed(&mut terminal, "\x1b[?1049l");
    assert_eq!(shown(&mut terminal).len(), 2);
    // Over free text of the primary screen too, while the alternate shows.
    let mut terminal = fed(20, 4, "plain text");
    feed(&mut terminal, "\x1b[?1049hpager");
    assert_eq!(terminal.annotate((0, 0), (4, 0), "page"), None);
    feed(&mut terminal, "\x1b[?1049l");
    assert!(terminal.annotations().is_empty());
    // A blank line within it shows nothing of it.
    let mut terminal = fed(20, 4, "abc\r\n\r\ndef");
    let id = terminal.annotate((1, 0), (1, 2), "across").unwrap();
    assert_eq!(shown(&mut terminal), [(id, 0, 1, 2), (id, 2, 0, 1)]);
}

#[test]
fn an_annotation_of_too_many_rows_or_past_the_most_kept_is_none() {
    let options = Options {
        scrollback: Scrollback {
            limit: 1 << 20,
            ..Scrollback::default()
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(10, 4, options);
    for _ in 0..MOST_ANNOTATED_ROWS + 10 {
        feed(&mut terminal, "line\r\n");
    }
    let first = terminal.row_number(0);
    let rows = i64::try_from(MOST_ANNOTATED_ROWS).unwrap();
    assert_eq!(
        terminal.annotate((0, first), (3, first + rows), "all"),
        None
    );
    assert!(
        terminal
            .annotate((0, first), (3, first + rows - 1), "most")
            .is_some()
    );
    let mut terminal = fed(10, 3, "abc");
    for at in 0..MOST_ANNOTATIONS {
        let row = i64::try_from(at).unwrap();
        feed(&mut terminal, "\r\nx");
        assert!(terminal.annotate((0, row + 1), (0, row + 1), "x").is_some());
    }
    assert_eq!(terminal.annotate((0, 0), (2, 0), "more"), None);
    // A note past the most kept is cut.
    let mut terminal = fed(10, 3, "abc");
    let long = "n".repeat(MOST_NOTE + 10);
    let id = terminal.annotate((0, 0), (2, 0), &long).unwrap();
    assert_eq!(
        terminal.note(id).map(|note| note.chars().count()),
        Some(MOST_NOTE)
    );
}

#[test]
fn an_annotation_goes_as_a_program_writes_over_it_or_its_rows_leave() {
    let options = Options {
        scrollback: Scrollback {
            limit: 0,
            ..Scrollback::default()
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(20, 3, options);
    feed(&mut terminal, "an error here");
    let id = terminal.annotate((3, 0), (7, 0), "note").unwrap();
    // Written over in place, as a program that repaints its rows: it goes.
    feed(&mut terminal, "\x1b[1;1Ha different line");
    assert_eq!(shown(&mut terminal), []);
    assert!(terminal.annotations().is_empty());
    assert_eq!(terminal.note(id), None);
    // The same text written again keeps it.
    let id = terminal.annotate((0, 0), (0, 0), "a").unwrap();
    feed(&mut terminal, "\x1b[1;1Ha");
    assert_eq!(shown(&mut terminal), [(id, 0, 0, 0)]);
    // The scrollback's limit takes its row, and it goes.
    let mut lines = 0;
    while !terminal.annotations().is_empty() {
        feed(&mut terminal, "\r\nmore");
        let _ = shown(&mut terminal);
        lines += 1;
        assert!(lines < 100_000, "the scrollback keeps every row");
    }
    // Gone whole, of its pins, not only out of the list that it tells.
    assert!(terminal.annotations.is_empty());
}

#[test]
fn an_annotation_goes_as_output_writes_over_its_text_and_scrolls_it_off_at_once() {
    let seq: String = (1..=50).map(|n| format!("{n}\r\n")).collect();
    // Two bursts of one write each, which write over the annotated text and
    // scroll it into the scrollback before the next snapshot: the screen
    // cleared, as `clear` does, then lines; and the cursor moved onto its
    // row, a line written there, then lines. Of a snapshot between the
    // annotation and the burst, and of none, as a hidden pane shows none.
    let bursts = [
        format!("\x1b[H\x1b[J{seq}"),
        format!("\x1b[2;1Hother text\x1b[4;1H{seq}"),
    ];
    for (at, looked) in (0..bursts.len()).flat_map(|at| [(at, true), (at, false)]) {
        let mut terminal = fed(20, 4, "$ make\r\nan error here\r\n");
        let id = terminal.annotate((3, 1), (7, 1), "note").unwrap();
        if looked {
            assert_eq!(shown(&mut terminal).len(), 1);
        }
        feed(&mut terminal, &bursts[at]);
        let case = format!("burst {at}, looked {looked}");
        // Neither listed nor archived before a snapshot looks…
        assert_eq!(terminal.annotations(), [], "{case}");
        assert_eq!(kept(&restored(&terminal, 20, 4)), [], "{case}");
        // …and gone as one does.
        let _ = shown(&mut terminal);
        assert_eq!(terminal.note(id), None, "{case}");
        assert!(terminal.annotations.is_empty(), "{case}");
    }
    // Output that scrolls the annotated text off as it is keeps it,
    // whatever the snapshots.
    for looked in [true, false] {
        let mut terminal = fed(20, 4, "$ make\r\nan error here\r\n");
        let id = terminal.annotate((3, 1), (7, 1), "note").unwrap();
        if looked {
            let _ = shown(&mut terminal);
        }
        feed(&mut terminal, &seq);
        assert_eq!(terminal.annotations(), [id], "{looked}");
        let note = [("note".to_owned(), "error".to_owned())];
        assert_eq!(kept(&restored(&terminal, 20, 4)), note, "{looked}");
        let _ = shown(&mut terminal);
        assert_eq!(terminal.annotations(), [id], "{looked}");
        // Of a resize too, which lays the rows out anew.
        terminal.resize(15, 5);
        let _ = shown(&mut terminal);
        assert_eq!(terminal.annotations(), [id], "{looked}");
    }
}

#[test]
fn an_annotation_takes_the_wide_characters_at_its_ends_whole() {
    // `漢` at columns 2 and 3, `字` at 4 and 5.
    let mut terminal = fed(10, 4, "x 漢字 y\r\nab漢\r\ncd");
    // Of either half at either end, both halves.
    for (from, to) in [(2, 4), (3, 5), (2, 5), (3, 4)] {
        let id = terminal.annotate((from, 0), (to, 0), "wide").unwrap();
        assert_eq!(shown(&mut terminal), [(id, 0, 2, 5)], "{from} {to}");
        assert_eq!(terminal.annotated_text(id), Some("漢字"));
        assert_eq!(terminal.annotation_at((5, 0)), Some(id));
        assert!(terminal.unannotate(id));
    }
    // A line's row that ends of a wide character shows it whole.
    let id = terminal.annotate((0, 1), (1, 2), "across").unwrap();
    assert_eq!(shown(&mut terminal), [(id, 1, 0, 3), (id, 2, 0, 1)]);
    // An archive gives them back as they were.
    let wide = terminal.annotate((2, 0), (4, 0), "wide").unwrap();
    let mut back = restored(&terminal, 10, 4);
    // Of ids that the reading numbers anew, in the archive's order.
    let cells = |terminal: &mut Terminal| {
        let mut cells: Vec<(u16, u16, u16)> = shown(terminal)
            .into_iter()
            .map(|(_, row, first, last)| (row, first, last))
            .collect();
        cells.sort_unstable();
        cells
    };
    assert_eq!(cells(&mut back), [(0, 2, 5), (1, 0, 3), (2, 0, 1)]);
    assert_eq!(cells(&mut back), cells(&mut terminal));
    let mut notes = kept(&back);
    notes.sort();
    let mut before = kept(&terminal);
    before.sort();
    assert_eq!(notes, before);
    assert!(terminal.unannotate(wide));
}

#[test]
fn the_selection_s_cells_are_annotated_a_rectangle_s_too() {
    let mut terminal = fed(20, 4, "one two three\r\nfour five");
    terminal.select(
        (4, 0),
        (4, 0),
        SelectionShape::Cells,
        SelectionUnit::Word,
        WORD_SEPARATORS,
    );
    assert!(terminal.selection_annotatable());
    let id = terminal.annotate_selection("the second").unwrap();
    assert_eq!(shown(&mut terminal), [(id, 0, 4, 6)]);
    // The same selection, over it, takes none.
    assert!(!terminal.selection_annotatable());
    assert_eq!(terminal.annotate_selection("again"), None);
    // A rectangle's, from its first cell to its last in reading order,
    // the first row's to its text's end.
    terminal.select(
        (12, 1),
        (8, 0),
        SelectionShape::Rectangle,
        SelectionUnit::Cell,
        WORD_SEPARATORS,
    );
    let rectangle = terminal.annotate_selection("square").unwrap();
    assert_eq!(
        shown(&mut terminal),
        [(id, 0, 4, 6), (rectangle, 0, 8, 12), (rectangle, 1, 0, 8)]
    );
    // Of no selection, none.
    terminal.clear_selection();
    assert!(!terminal.selection_annotatable());
    assert_eq!(terminal.annotate_selection("none"), None);
}

#[test]
fn an_archive_keeps_the_annotations_which_its_reading_gives_back() {
    // A line that wraps, of a wide character, and a line of its own.
    let mut terminal = fed(10, 6, "abcdefgh漢ijk\r\nsecond xy\r\n");
    let wide = terminal.annotate((6, 0), (1, 1), "of; 漢 and %").unwrap();
    let second = terminal.annotate((0, 2), (5, 2), "").unwrap();
    // Of no note, none in the archive.
    assert!(terminal.annotate((7, 2), (8, 2), "").is_some());
    assert!(terminal.set_note(second, "the second"));
    assert_eq!(terminal.note(wide), Some("of; 漢 and %"));
    let before = kept(&terminal);
    assert_eq!(before[0].1, "gh漢ij");
    assert_eq!(before[1].1, "second");
    // At the same width and at others, each as it was: the first line one
    // row at 30, three at 7.
    for (cols, spans) in [(10, 3), (30, 2), (7, 3)] {
        let mut back = restored(&terminal, cols, 6);
        assert_eq!(kept(&back), before[..2], "{cols}");
        assert!(back.archived_starts.is_empty());
        assert_eq!(shown(&mut back).len(), spans, "{cols}");
    }
    // Read as output, not as an archive: none.
    let mut plain = Terminal::new(10, 6, Options::default());
    Parser::new().advance(&mut plain, &terminal.archive(usize::MAX));
    assert!(plain.annotations().is_empty());
    // An end of no start, and a start of no end, give nothing; the start's
    // pin goes as the reading ends.
    let mut back = Terminal::new(10, 6, Options::default());
    back.set_reading_archive(true);
    let pins = back.screen_rows().pins();
    feed(
        &mut back,
        "ab\x1b]777;lokyr-note-end;4\x1b\\cd\x1b]777;lokyr-note-start;5;x\x1b\\",
    );
    assert_eq!(back.screen_rows().pins(), pins + 1);
    back.end_reading_archive();
    assert_eq!(back.screen_rows().pins(), pins);
    assert!(back.annotations().is_empty());
}

#[test]
fn an_archive_read_in_slices_keeps_an_annotation_whose_marks_two_slices_hold() {
    let mut terminal = fed(20, 4, "one two\r\nthree\r\n");
    terminal.annotate((4, 0), (4, 1), "across").unwrap();
    let archive = terminal.archive(usize::MAX);
    let before = kept(&terminal);
    // Every cut of the archive into two slices, each read with the reading
    // on, then off between them, as a replay reads a slice under its lock.
    for cut in 1..archive.len() {
        let mut back = Terminal::new(20, 4, Options::default());
        let mut parser = Parser::new();
        let pins = back.screen_rows().pins();
        for part in [&archive[..cut], &archive[cut..]] {
            back.set_reading_archive(true);
            parser.advance(&mut back, part);
            back.set_reading_archive(false);
        }
        back.end_reading_archive();
        assert_eq!(kept(&back), before, "{cut}");
        assert!(back.archived_starts.is_empty(), "{cut}");
        assert_eq!(back.screen_rows().pins(), pins + 2, "{cut}");
    }
}

#[test]
fn a_reset_takes_the_annotations_away_and_numbers_the_next_after_them() {
    let mut terminal = fed(20, 4, "one two\r\n");
    let first = terminal.annotate((0, 0), (2, 0), "one").unwrap();
    assert_eq!(terminal.annotations(), [first]);
    // RIS: the screen and its annotations go; the next one's id is new,
    // so that an embedder that held the old one finds nothing of it.
    feed(&mut terminal, "\x1bcone two\r\n");
    assert_eq!(terminal.annotations(), []);
    assert_eq!(terminal.note(first), None);
    let next = terminal.annotate((0, 0), (2, 0), "again").unwrap();
    assert_ne!(next, first);
    assert_eq!(terminal.note(first), None);
    assert_eq!(shown(&mut terminal), [(next, 0, 0, 2)]);
}
