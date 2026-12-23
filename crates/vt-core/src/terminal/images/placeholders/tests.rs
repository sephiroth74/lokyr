//! The images that the text shows: which cells of which image, whatever
//! moves the text, and what takes them away.

use super::*;
use crate::terminal::{MOST_PLACEMENTS, Options, Snapshot, Source};
use crate::unicode::{IMAGE_PLACEHOLDER, Normalization, Tables};

/// A terminal of `cols` by 6 cells of 10 by 20 pixels, of `options`.
fn terminal(cols: u16, options: Options) -> Terminal {
    let mut terminal = Terminal::new(cols, 6, options);
    terminal.set_cell_size(10, 20);
    terminal
}

/// A terminal of 20 by 6 cells that keeps the image 42, of 40 by 40 pixels,
/// of a virtual placement of 4 columns and 3 rows.
fn made() -> Terminal {
    let mut terminal = terminal(20, Options::default());
    keep(&mut terminal, 42);
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,c=4,r=3"), "OK");
    terminal
}

/// Keeps the image `id`, of 40 by 40 pixels.
fn keep(terminal: &mut Terminal, id: u32) {
    let pixels = "AAAA".repeat(40 * 40);
    let command = format!("a=t,f=24,s=40,v=40,i={id};{pixels}");
    assert_eq!(run(terminal, &command), "OK");
}

/// What the terminal replies to the graphics command `command`, whole.
fn reply(terminal: &mut Terminal, command: &str) -> String {
    terminal.feed(format!("\x1b_G{command}\x1b\\").as_bytes());
    String::from_utf8(terminal.take_replies()).unwrap()
}

/// What the terminal replies to the graphics command `command`, past its
/// keys.
fn run(terminal: &mut Terminal, command: &str) -> String {
    let reply = reply(terminal, command);
    let reply = reply.split_once(';').map_or("", |(_, told)| told);
    reply.trim_end_matches("\x1b\\").to_owned()
}

/// The diacritic of `number`.
fn mark(number: u16) -> char {
    let at = BEFORE.partition_point(|&before| before <= number) - 1;
    char::from_u32(DIACRITICS[at].0 + u32::from(number - BEFORE[at])).unwrap()
}

/// A placeholder of the diacritics of `numbers`.
fn cell(numbers: &[u16]) -> String {
    let marks = numbers.iter().map(|&number| mark(number));
    std::iter::once(IMAGE_PLACEHOLDER).chain(marks).collect()
}

/// The placeholders of `columns` and `rows` of an image, each of its row
/// and its column, a line a row, from the first column.
fn cells(columns: u16, rows: u16) -> String {
    let row = |row| (0..columns).map(|column| cell(&[row, column])).collect();
    let rows: Vec<String> = (0..rows).map(row).collect();
    rows.join("\r\n")
}

/// The snapshot of `terminal`'s view.
fn snapshot(terminal: &mut Terminal) -> Snapshot {
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    snapshot
}

/// The rectangles of cells that show images: each one's image, its column,
/// its row, its columns and its rows, and the column and the row of the
/// image's cells that it starts from, none of an image of its own.
type Shown = (u32, u16, i32, u16, u16, Option<(u16, u16)>);

fn shown(terminal: &mut Terminal) -> Vec<Shown> {
    snapshot(terminal)
        .images()
        .iter()
        .map(|placed| {
            let from = placed.part.map(|part| (part.column, part.row));
            let (columns, rows) = (placed.columns, placed.rows);
            (
                placed.image.id,
                placed.column,
                placed.row,
                columns,
                rows,
                from,
            )
        })
        .collect()
}

#[test]
fn the_diacritics_count_from_the_first() {
    let all = DIACRITICS.iter().flat_map(|&(first, last)| first..=last);
    let numbers: Vec<_> = all.map(|c| number_of(char::from_u32(c).unwrap())).collect();
    assert_eq!(numbers.len(), 297);
    let counted = (0..297).map(Some);
    assert!(numbers.into_iter().eq(counted));
    // Those of the protocol's examples, and the last of its list.
    assert_eq!(number_of('\u{305}'), Some(0));
    assert_eq!(number_of('\u{30D}'), Some(1));
    assert_eq!(number_of('\u{30E}'), Some(2));
    assert_eq!(number_of('\u{1D244}'), Some(296));
    // Marks that compose, that come between two of the list, or past it.
    for other in ['\u{300}', '\u{304}', '\u{306}', '\u{59A}', '\u{1D245}', 'a'] {
        assert_eq!(number_of(other), None, "{other:?}");
    }
    assert_eq!(
        (mark(0), mark(1), mark(296)),
        ('\u{305}', '\u{30D}', '\u{1D244}')
    );
}

#[test]
fn placeholders_show_an_image_as_one_rectangle() {
    let mut terminal = made();
    assert_eq!(shown(&mut terminal), []);
    terminal.feed(b"\x1b[2;3H\x1b[38;5;42m");
    for row in 0..3 {
        let line: String = (0..4).map(|column| cell(&[row, column])).collect();
        terminal.feed(format!("\x1b[{};3H{line}", row + 2).as_bytes());
    }
    let snapshot = snapshot(&mut terminal);
    let [placed] = snapshot.images() else {
        panic!("{:?}", snapshot.images());
    };
    assert_eq!((placed.image.id, placed.source), (42, None));
    assert_eq!((placed.column, placed.row), (2, 1));
    assert_eq!((placed.columns, placed.rows), (4, 3));
    // Over the cells' background and under a text that there is none of.
    assert_eq!((placed.z, placed.fit), (-1, true));
    let part = Part {
        column: 0,
        row: 0,
        columns: 4,
        rows: 3,
    };
    assert_eq!(placed.part, Some(part));
}

#[test]
fn a_placeholder_goes_on_from_the_one_before_it() {
    let row = |text: &str| {
        let mut terminal = made();
        terminal.feed(format!("\x1b[38;5;42m{text}").as_bytes());
        shown(&mut terminal)
    };
    let bare = cell(&[]);
    // Of no diacritics, of the row alone, and of all three.
    let whole = [(42, 0, 0, 4, 1, Some((0, 2)))];
    let first = cell(&[2]);
    assert_eq!(row(&format!("{first}{bare}{bare}{bare}")), whole);
    assert_eq!(row(&first.repeat(4)), whole);
    let (second, third) = (cell(&[2, 1]), cell(&[2, 2, 0]));
    assert_eq!(row(&format!("{first}{second}{third}{bare}")), whole);
    // From a column on.
    let from = cell(&[1, 2]);
    assert_eq!(
        row(&format!("{from}{bare}")),
        [(42, 0, 0, 2, 1, Some((2, 1)))]
    );
    // The first, of none, is the image's first.
    assert_eq!(row(&bare), [(42, 0, 0, 1, 1, Some((0, 0)))]);
    // Another row, or a column that is not the next, starts anew.
    let other = cell(&[1]);
    let two = [
        (42, 0, 0, 1, 1, Some((0, 2))),
        (42, 1, 0, 1, 1, Some((0, 1))),
    ];
    assert_eq!(row(&format!("{first}{other}")), two);
    let skipped = [
        (42, 0, 0, 1, 1, Some((0, 2))),
        (42, 1, 0, 1, 1, Some((2, 2))),
    ];
    assert_eq!(row(&format!("{first}{}", cell(&[2, 2]))), skipped);
    // A cell between them, or other colors, leaves nothing to go on from.
    let apart = |column| {
        [
            (42, 0, 0, 1, 1, Some((0, 2))),
            (42, column, 0, 1, 1, Some((0, 0))),
        ]
    };
    assert_eq!(row(&format!("{first} {bare}")), apart(2));
    // A mark out of the list tells nothing, in its place.
    let odd = format!("{IMAGE_PLACEHOLDER}\u{300}{}", mark(2));
    assert_eq!(row(&odd), [(42, 0, 0, 1, 1, Some((2, 0)))]);
}

#[test]
fn colors_and_a_third_diacritic_name_the_image() {
    let mut terminal = terminal(20, Options::default());
    let ids = [7, 0x0001_0203, 42 + (2 << 24), 0xff00_002a];
    for id in ids {
        keep(&mut terminal, id);
        assert_eq!(run(&mut terminal, &format!("a=p,U=1,i={id},c=1,r=1")), "OK");
    }
    let texts = [
        // A palette's entry, of the short colors too, and 24 bits.
        ("\x1b[37m", cell(&[0, 0]), Some(7)),
        ("\x1b[38;5;7m", cell(&[0, 0, 0]), Some(7)),
        ("\x1b[38:2:1:2:3m", cell(&[0, 0]), Some(0x0001_0203)),
        // The highest byte, of its diacritic, or none kept of it.
        ("\x1b[38;5;42m", cell(&[0, 0, 2]), Some(ids[2])),
        ("\x1b[38;5;42m", cell(&[0, 0, 255]), Some(ids[3])),
        ("\x1b[38;5;42m", cell(&[0, 0]), None),
        ("\x1b[38;5;42m", cell(&[0, 0, 258]), None),
        ("\x1b[38;2;0;0;42m", cell(&[0, 0, 2]), Some(ids[2])),
        // No color names no image, nor does the background's.
        ("\x1b[39m", cell(&[0, 0]), None),
        ("\x1b[39;48;5;7m", cell(&[0, 0]), None),
        ("\x1b[38;5;8m", cell(&[0, 0]), None),
    ];
    for (color, text, image) in texts {
        terminal.feed(format!("\x1b[m\x1b[H\x1b[K{color}{text}").as_bytes());
        let found: Vec<_> = shown(&mut terminal).iter().map(|shown| shown.0).collect();
        assert_eq!(found, Vec::from_iter(image), "{color:?} {text:?}");
    }
    // The byte goes on from the cell before, and another starts anew.
    for id in [ids[2], ids[3]] {
        let place = format!("a=p,U=1,i={id},c=9,r=1");
        assert_eq!(run(&mut terminal, &place), "OK");
    }
    let run_of = format!("{}{}{}", cell(&[0, 0, 2]), cell(&[]), cell(&[0, 2]));
    terminal.feed(format!("\x1b[H\x1b[38;5;42m{run_of}{}", cell(&[0, 3, 255])).as_bytes());
    let images = [
        (ids[2], 0, 0, 3, 1, Some((0, 0))),
        (ids[3], 3, 0, 1, 1, Some((3, 0))),
    ];
    assert_eq!(shown(&mut terminal), images);
}

#[test]
fn an_underline_color_names_the_placement() {
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,p=5,c=2,r=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,p=300,c=9,r=2"), "OK");
    let mut part = |color: &str| {
        terminal.feed(format!("\x1b[H\x1b[m\x1b[38;5;42m{color}{}", cell(&[])).as_bytes());
        let snapshot = snapshot(&mut terminal);
        let part = snapshot.images().first()?.part?;
        Some((part.columns, part.rows))
    };
    // None names the one of no number, whichever came first.
    assert_eq!(part(""), Some((4, 3)));
    assert_eq!(part("\x1b[58;5;5m"), Some((2, 1)));
    assert_eq!(part("\x1b[58;2;0;1;44m"), Some((9, 2)));
    assert_eq!(part("\x1b[58;5;6m"), None);
    // Cells of two placements are no run.
    terminal.feed(b"\x1b[H\x1b[m\x1b[38;5;42;58;5;5m");
    let bare = cell(&[]);
    terminal.feed(format!("{bare}\x1b[59m{bare}").as_bytes());
    assert_eq!(shown(&mut terminal).len(), 2);
    // Of none without a number, the lowest.
    assert_eq!(run(&mut terminal, "a=d,d=i,i=42"), "");
    for number in [9, 5] {
        let place = format!("a=p,U=1,i=42,p={number},c={number},r=1");
        assert_eq!(run(&mut terminal, &place), "OK");
    }
    let snapshot = snapshot(&mut terminal);
    let columns = snapshot
        .images()
        .iter()
        .map(|placed| placed.part.unwrap().columns);
    assert_eq!(columns.collect::<Vec<_>>(), [5, 5]);
}

#[test]
fn text_without_a_virtual_placement_shows_nothing() {
    let mut terminal = terminal(20, Options::default());
    terminal.feed(b"\x1b[38;5;42m");
    terminal.feed(cells(2, 2).as_bytes());
    assert_eq!(shown(&mut terminal), []);
    // An image alone, then one with a placement that is not virtual.
    keep(&mut terminal, 42);
    assert_eq!(shown(&mut terminal), []);
    assert_eq!(run(&mut terminal, "a=p,i=42,C=1"), "OK");
    let own = (42, 2, 1, 4, 2, None);
    assert_eq!(shown(&mut terminal), [own]);
    // The placement may come after its text.
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,c=2,r=2"), "OK");
    assert_eq!(
        shown(&mut terminal),
        [(42, 0, 0, 2, 2, Some((0, 0))), (42, 2, 1, 4, 2, None)]
    );
    // One transmitted and displayed at once, of the image of its id anew.
    let pixels = "AAAA";
    let command = format!("a=T,U=1,f=24,s=1,v=1,i=42,c=1,r=1;{pixels}");
    assert_eq!(run(&mut terminal, &command), "OK");
    // Of the cells, those of the placement's one alone.
    assert_eq!(shown(&mut terminal), [(42, 0, 0, 1, 1, Some((0, 0)))]);
}

#[test]
fn text_over_an_image_and_a_part_of_it_show_the_rest_in_its_place() {
    let mut terminal = made();
    terminal.feed(b"\x1b[38;5;42m");
    terminal.feed(cells(4, 3).as_bytes());
    // Two cells of text in the middle row.
    terminal.feed(b"\x1b[2;2Hab");
    let pieces = [
        (42, 0, 0, 4, 1, Some((0, 0))),
        (42, 0, 1, 1, 1, Some((0, 1))),
        (42, 3, 1, 1, 1, Some((3, 1))),
        (42, 0, 2, 4, 1, Some((0, 2))),
    ];
    assert_eq!(shown(&mut terminal), pieces);
    // The window of a program over the image's last columns and rows, and
    // cells past the image's.
    terminal.feed(b"\x1b[H\x1b[J");
    let line = |row| cell(&[row, 2]) + &cell(&[]).repeat(5);
    let past = cell(&[0, 4]) + &cell(&[]);
    terminal.feed(format!("{}\r\n{}\r\n{}\r\n{past}", line(1), line(2), line(3)).as_bytes());
    assert_eq!(shown(&mut terminal), [(42, 0, 0, 2, 2, Some((2, 1)))]);
    // Two images side by side, and the same one twice, one under the
    // other, are rectangles of their own.
    keep(&mut terminal, 43);
    assert_eq!(run(&mut terminal, "a=p,U=1,i=43,c=1,r=2"), "OK");
    terminal.feed(b"\x1b[H\x1b[J");
    for row in [0, 1, 0, 1] {
        let (left, right) = (cell(&[row]) + &cell(&[]), cell(&[row]));
        terminal.feed(format!("\x1b[38;5;42m{left}\x1b[38;5;43m{right}\r\n").as_bytes());
    }
    let beside = [
        (42, 0, 0, 2, 2, Some((0, 0))),
        (43, 2, 0, 1, 2, Some((0, 0))),
        (42, 0, 2, 2, 2, Some((0, 0))),
        (43, 2, 2, 1, 2, Some((0, 0))),
    ];
    assert_eq!(shown(&mut terminal), beside);
    // The rows of two images of one size are no image's.
    assert_eq!(run(&mut terminal, "a=p,U=1,i=43,c=4,r=3"), "OK");
    terminal.feed(format!("\x1b[H\x1b[J\x1b[38;5;42m{}\r\n", cell(&[0])).as_bytes());
    terminal.feed(format!("\x1b[38;5;43m{}", cell(&[1])).as_bytes());
    let two = [
        (42, 0, 0, 1, 1, Some((0, 0))),
        (43, 0, 1, 1, 1, Some((0, 1))),
    ];
    assert_eq!(shown(&mut terminal), two);
}

#[test]
fn an_image_moves_with_its_text() {
    let mut terminal = made();
    terminal.feed(b"one\r\n\x1b[38;5;42m");
    terminal.feed(cells(4, 3).as_bytes());
    let whole = |row| [(42, 0, row, 4, 3, Some((0, 0)))];
    assert_eq!(shown(&mut terminal), whole(1));
    // Up, in part into the scrollback, of the part in the view.
    terminal.feed(b"\x1b[6;1H\n\n");
    assert_eq!(shown(&mut terminal), [(42, 0, 0, 4, 2, Some((0, 1)))]);
    terminal.scroll_viewport(crate::terminal::Scroll::Up(2));
    assert_eq!(shown(&mut terminal), whole(1));
    // The row past the view's last, of a view scrolled a share of a row.
    terminal.feed(b"\r\n\n\n\n");
    terminal.scroll_viewport(crate::terminal::Scroll::Bottom);
    terminal.feed(b"\x1b[6;1H\x1b[38;5;42m");
    terminal.feed(cell(&[1, 1]).as_bytes());
    assert_eq!(shown(&mut terminal), [(42, 0, 5, 1, 1, Some((1, 1)))]);
    terminal.scroll_viewport_by(0.5);
    assert_eq!(shown(&mut terminal), [(42, 0, 6, 1, 1, Some((1, 1)))]);
    // A line inserted above it, and cells before it, of the program's own.
    let mut terminal = made();
    terminal.feed(b"\x1b[38;5;42m");
    terminal.feed(cells(4, 3).as_bytes());
    terminal.feed(b"\x1b[H\x1b[L");
    assert_eq!(shown(&mut terminal), whole(1));
    terminal.feed(b"\x1b[2;1H\x1b[3@\x1b[3;1H\x1b[3@\x1b[4;1H\x1b[3@");
    assert_eq!(shown(&mut terminal), [(42, 3, 1, 4, 3, Some((0, 0)))]);
    // A narrower screen wraps its rows, each cell still of its place.
    terminal.resize(5, 6);
    let wrapped = [
        (42, 3, 0, 2, 1, Some((0, 0))),
        (42, 0, 1, 2, 1, Some((2, 0))),
        (42, 3, 2, 2, 1, Some((0, 1))),
        (42, 0, 3, 2, 1, Some((2, 1))),
        (42, 3, 4, 2, 1, Some((0, 2))),
        (42, 0, 5, 2, 1, Some((2, 2))),
    ];
    assert_eq!(shown(&mut terminal), wrapped);
    terminal.resize(20, 6);
    assert_eq!(shown(&mut terminal), [(42, 3, 1, 4, 3, Some((0, 0)))]);
}

#[test]
fn either_screen_shows_a_virtual_placement_that_outlives_its_text() {
    let mut terminal = terminal(20, Options::default());
    terminal.feed(b"\x1b[?1049h");
    keep(&mut terminal, 42);
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,c=4,r=3"), "OK");
    let text = format!("\x1b[H\x1b[38;5;42m{}", cells(4, 3));
    let whole = [(42, 0, 0, 4, 3, Some((0, 0)))];
    terminal.feed(text.as_bytes());
    assert_eq!(shown(&mut terminal), whole);
    // Erased, and drawn again.
    terminal.feed(b"\x1b[2J");
    assert_eq!(shown(&mut terminal), []);
    terminal.feed(text.as_bytes());
    assert_eq!(shown(&mut terminal), whole);
    // A program that goes and comes back, as a multiplexer attached again.
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(shown(&mut terminal), []);
    terminal.feed(b"\x1b[?1049h");
    terminal.feed(text.as_bytes());
    assert_eq!(shown(&mut terminal), whole);
    terminal.feed(b"\x1b[?1049l\x1b[H");
    terminal.feed(text.as_bytes());
    assert_eq!(shown(&mut terminal), whole);
    // The one of a number, whichever screen asks, and relative to it.
    for screen in ["\x1b[?1049h", "\x1b[?1049l", "\x1b[?1049h"] {
        terminal.feed(screen.as_bytes());
        assert_eq!(run(&mut terminal, "a=p,U=1,i=42,p=1,c=4,r=3"), "OK");
        assert_eq!(terminal.images_placed(), 2);
        let child = "a=p,i=42,p=2,P=42,Q=1";
        assert_eq!(run(&mut terminal, child), "OK");
        assert_eq!(run(&mut terminal, "a=d,d=i,i=42,p=2"), "");
    }
    // Its image goes, its placement with it.
    keep(&mut terminal, 42);
    assert_eq!(shown(&mut terminal), []);
    assert_eq!((terminal.images_placed(), terminal.images.virtuals), (0, 0));
}

#[test]
fn a_virtual_placement_is_of_the_size_asked_and_leaves_the_cursor() {
    let size = |keys: &str| {
        let mut terminal = terminal(20, Options::default());
        keep(&mut terminal, 42);
        terminal.feed(b"\x1b[3;5H");
        assert_eq!(run(&mut terminal, &format!("a=p,U=1,i=42,{keys}")), "OK");
        assert_eq!((terminal.cursor().x, terminal.cursor().y), (4, 2));
        terminal.feed(format!("\x1b[38;5;42m{}", cell(&[])).as_bytes());
        let snapshot = snapshot(&mut terminal);
        let placed = snapshot.images()[0].clone();
        let part = placed.part.unwrap();
        ((part.columns, part.rows), placed.source)
    };
    // The image's own, a side's and the proportions' of the other, and
    // sizes past the screen's, which no text shows whole.
    assert_eq!(size("C=0"), ((4, 2), None));
    assert_eq!(size("c=8"), ((8, 4), None));
    assert_eq!(size("r=1"), ((2, 1), None));
    assert_eq!(size("c=200,r=90"), ((200, 90), None));
    assert_eq!(size("c=100"), ((100, 50), None));
    let source = Source {
        x: 10,
        y: 0,
        width: 20,
        height: 40,
    };
    assert_eq!(size("x=10,w=20"), ((2, 2), Some(source)));
}

#[test]
fn a_virtual_placement_takes_the_place_of_its_number() {
    let mut terminal = made();
    terminal.feed(format!("\x1b[38;5;42m{}", cell(&[])).as_bytes());
    let part = |terminal: &mut Terminal| snapshot(terminal).images()[0].part;
    // One of no number, of its image's.
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,c=8,r=5"), "OK");
    assert_eq!(terminal.images_placed(), 1);
    assert_eq!(part(&mut terminal).unwrap().columns, 8);
    // One of a number, of the screen's placement of it, and back.
    assert_eq!(run(&mut terminal, "a=d,d=i,i=42"), "");
    assert_eq!(run(&mut terminal, "a=p,i=42,p=3,C=1"), "OK");
    assert_eq!(shown(&mut terminal), [(42, 1, 0, 4, 2, None)]);
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,p=3,c=2,r=1"), "OK");
    assert_eq!(shown(&mut terminal), [(42, 0, 0, 1, 1, Some((0, 0)))]);
    assert_eq!(run(&mut terminal, "a=p,i=42,p=3,C=1"), "OK");
    assert_eq!(shown(&mut terminal), [(42, 1, 0, 4, 2, None)]);
    assert_eq!((terminal.images_placed(), terminal.images.virtuals), (1, 0));
}

#[test]
fn a_virtual_placement_that_cannot_be_tells_why() {
    let mut terminal = made();
    let relative = "a=p,U=1,i=42,p=2,P=42";
    let told = "EINVAL:a virtual placement is relative to none";
    assert_eq!(run(&mut terminal, relative), told);
    assert_eq!(run(&mut terminal, "a=p,U=1,i=9"), "ENOENT:no such image");
    let empty = "EINVAL:the image does not place there";
    assert_eq!(run(&mut terminal, "a=p,U=1,i=42,x=40"), empty);
    assert_eq!(terminal.images_placed(), 1);
    // Of another value of the key, it is a placement like any.
    assert_eq!(run(&mut terminal, "a=p,U=0,i=42,C=1"), "OK");
    assert_eq!(shown(&mut terminal), [(42, 0, 0, 4, 2, None)]);
}

#[test]
fn an_image_relative_to_one_that_the_text_shows_follows_the_text() {
    let mut terminal = made();
    for id in [1, 2] {
        keep(&mut terminal, id);
    }
    assert_eq!(run(&mut terminal, "a=p,i=1,P=42,H=2,V=1"), "OK");
    assert_eq!(run(&mut terminal, "a=p,i=2,P=1,H=-3"), "OK");
    // Nothing while no text shows it.
    assert_eq!(shown(&mut terminal), []);
    let draw = |terminal: &mut Terminal, row: u16, column: u16| {
        terminal.feed(b"\x1b[2J");
        let text = format!("\x1b[{row};{column}H\x1b[38;5;42m{}", cell(&[1, 1]));
        terminal.feed(text.as_bytes());
    };
    draw(&mut terminal, 2, 4);
    let of = |shown: Vec<Shown>| -> Vec<(u32, u16, i32)> {
        shown.iter().map(|it| (it.0, it.1, it.2)).collect()
    };
    let placed = [(42, 3, 1), (1, 5, 2), (2, 2, 2)];
    assert_eq!(of(shown(&mut terminal)), placed);
    draw(&mut terminal, 1, 2);
    assert_eq!(of(shown(&mut terminal)), [(42, 1, 0), (1, 3, 1), (2, 0, 1)]);
    // The least column and the least row of the cells that show it, of any.
    terminal.feed(b"\x1b[2J\x1b[4;2H");
    terminal.feed(cell(&[0, 3]).as_bytes());
    terminal.feed(format!("\x1b[3;6H{}", cell(&[2, 0])).as_bytes());
    let children = of(shown(&mut terminal)).split_off(2);
    assert_eq!(children, [(1, 3, 3), (2, 0, 3)]);
    // On the other screen too, and back.
    terminal.feed(b"\x1b[?1049h");
    assert_eq!(shown(&mut terminal), []);
    draw(&mut terminal, 2, 4);
    assert_eq!(of(shown(&mut terminal)), placed);
    terminal.feed(b"\x1b[?1049l");
    assert_eq!(of(shown(&mut terminal)).split_off(2), children);
    // It goes with the placement, not with its text, however it goes.
    for erase in ["\x1b[2J", "\x1b[?2J", "\x1b[3J"] {
        draw(&mut terminal, 1, 2);
        terminal.feed(erase.as_bytes());
        assert_eq!(terminal.images_placed(), 3, "{erase:?}");
    }
    assert_eq!(run(&mut terminal, "a=d,d=i,i=42"), "");
    assert_eq!(terminal.images_placed(), 0);
}

#[test]
fn deletions_by_place_spare_what_the_text_shows() {
    let mut terminal = made();
    keep(&mut terminal, 1);
    // Rows above the screen, which the text's places are past.
    terminal.feed(b"\n\n\n\n\n\n\n\n\x1b[H");
    terminal.feed(b"\x1b[38;5;42m");
    terminal.feed(cells(4, 3).as_bytes());
    let place = "a=p,i=1,P=42,H=1,c=1,r=1,z=5";
    for keys in [
        "d=a",
        "d=c",
        "d=p,x=2,y=1",
        "d=q,x=2,y=1,z=5",
        "d=x,x=2",
        "d=y,y=1",
        "d=z,z=5",
    ] {
        assert_eq!(run(&mut terminal, place), "OK");
        assert_eq!(shown(&mut terminal).len(), 2);
        // The cursor on the child's cell.
        terminal.feed(b"\x1b[1;2H");
        // The child goes, as it has a place, and the text's image stays.
        assert_eq!(run(&mut terminal, &format!("a=d,{keys}")), "", "{keys}");
        assert_eq!(terminal.images_placed(), 1, "{keys}");
        assert_eq!(shown(&mut terminal).len(), 1, "{keys}");
    }
    // The child of a placement that no text shows has none either.
    assert_eq!(run(&mut terminal, place), "OK");
    terminal.feed(b"\x1b[2J");
    for keys in ["d=a", "d=p,x=2,y=1", "d=z,z=5", "d=z,z=0"] {
        assert_eq!(run(&mut terminal, &format!("a=d,{keys}")), "");
        assert_eq!(terminal.images_placed(), 2, "{keys}");
    }
    // Neither by another z, nor by a cell of another place.
    terminal.feed(b"\x1b[H\x1b[38;5;42m");
    terminal.feed(cells(4, 3).as_bytes());
    for keys in ["d=q,x=2,y=1,z=4", "d=q,x=3,y=1,z=5", "d=p,x=3,y=1"] {
        assert_eq!(run(&mut terminal, &format!("a=d,{keys}")), "");
        assert_eq!(terminal.images_placed(), 2, "{keys}");
    }
}

#[test]
fn deletions_by_name_take_what_the_text_shows() {
    let made = || {
        let mut terminal = made();
        let pixel = "a=t,f=24,s=1,v=1,I=9;AAAA";
        let told = reply(&mut terminal, pixel);
        let id = told.split(['=', ',']).nth(1).unwrap().to_owned();
        for number in [1, 2] {
            let place = format!("a=p,U=1,I=9,p={number},c=1,r=1");
            assert_eq!(run(&mut terminal, &place), "OK");
        }
        // One of no placement.
        keep(&mut terminal, 41);
        assert_eq!(terminal.images.virtuals, 3);
        (terminal, id.parse::<u32>().unwrap())
    };
    // The placements left, and whether the images 42 and the numbered one
    // stay.
    let (_, id) = made();
    let past = id - 1;
    let table = [
        ("d=i,i=42".to_owned(), 2, (true, true)),
        ("d=I,i=42".to_owned(), 2, (false, true)),
        ("d=n,I=9".to_owned(), 1, (true, true)),
        ("d=N,I=9".to_owned(), 1, (true, false)),
        ("d=n,I=9,p=2".to_owned(), 2, (true, true)),
        ("d=N,I=9,p=2".to_owned(), 2, (true, true)),
        (format!("d=i,i={id},p=1"), 2, (true, true)),
        ("d=r,x=1,y=42".to_owned(), 2, (true, true)),
        ("d=R,x=1,y=42".to_owned(), 2, (false, true)),
        (format!("d=R,x=42,y={id}"), 0, (false, false)),
        (format!("d=R,x=43,y={past}"), 3, (true, true)),
        // Of no end, and of one before its start, nothing.
        ("d=R,x=1".to_owned(), 3, (true, true)),
        ("d=R,x=43,y=42".to_owned(), 3, (true, true)),
    ];
    for (keys, left, kept) in table {
        let (mut terminal, id) = made();
        _ = run(&mut terminal, &format!("a=d,{keys}"));
        assert_eq!(terminal.images_placed(), left, "{keys}");
        let keeps = (terminal.keeps_image(42), terminal.keeps_image(id));
        assert_eq!(keeps, kept, "{keys}");
        let ranged = matches!(&keys[..], "d=R,x=1,y=42");
        assert_eq!(terminal.keeps_image(41), !ranged, "{keys}");
    }
}

#[test]
fn a_virtual_placement_counts_among_the_most() {
    let mut terminal = made();
    keep(&mut terminal, 1);
    for number in 1..=MOST_PLACEMENTS {
        let place = format!("a=p,U=1,i=1,p={number},c=1,r=1");
        assert_eq!(run(&mut terminal, &place), "OK");
    }
    // The oldest went, and its image, of a program that numbers it, stays.
    assert_eq!(terminal.images_placed(), MOST_PLACEMENTS);
    assert_eq!(terminal.images.virtuals, MOST_PLACEMENTS);
    terminal.feed(format!("\x1b[38;5;42m{}", cell(&[])).as_bytes());
    assert_eq!(shown(&mut terminal), []);
    assert!(terminal.keeps_image(42));
    // One that goes with its last placement, which makes the room, does
    // not place.
    let mut terminal = made();
    assert_eq!(run(&mut terminal, "a=d,d=I,i=42"), "");
    keep(&mut terminal, 1);
    let header = "iVBORw0KGgoAAAANSUhEUgAAAAoAAAAKCAYAAAA=";
    terminal.feed(format!("\x1b]1337;File=inline=1;doNotMoveCursor=1:{header}\x07").as_bytes());
    let [_, own] = terminal.kept_images().0[..] else {
        panic!("{:?}", terminal.kept_images());
    };
    for number in 1..MOST_PLACEMENTS {
        run(&mut terminal, &format!("a=p,U=1,i=1,p={number},c=1,r=1"));
    }
    let place = format!("a=p,U=1,i={own}");
    assert_eq!(run(&mut terminal, &place), "ENOENT:no such image");
    assert_eq!(terminal.images_placed(), MOST_PLACEMENTS - 1);
}

#[test]
fn a_command_wrapped_for_the_terminal_around_tmux_is_taken_as_its_own() {
    // As tmux's control mode passes a pane's output on, each escape of the
    // command doubled: the first ends the string that wraps it, wherever
    // the output is cut.
    let command = "a=T,q=2,f=32,s=1,v=1,i=7,U=1,c=2,r=1;/wAA/w==";
    let wrapped = format!("\x1bPtmux;\x1b\x1b_G{command}\x1b\x1b\\\x1b\\");
    let text = format!("a{wrapped}\x1b[38;5;7m{}\x1b[0mb", cell(&[]).repeat(2));
    let bytes = text.as_bytes();
    for cut in 0..bytes.len() {
        let mut terminal = terminal(20, Options::default());
        terminal.feed(&bytes[..cut]);
        terminal.feed(&bytes[cut..]);
        let image = [(7, 1, 0, 2, 1, Some((0, 0)))];
        assert_eq!(shown(&mut terminal), image, "{cut}");
        assert_eq!(terminal.row_text(0).chars().count(), 4, "{cut}");
    }
}

#[test]
fn a_placeholder_takes_one_cell_whatever_the_widths() {
    let mut options = Options::default();
    options.widths.ambiguous_wide = true;
    for tables in [Tables::Current, Tables::Unicode8] {
        options.widths.tables = tables;
        for normalization in [
            Normalization::Nfc,
            Normalization::Nfd,
            Normalization::HfsPlus,
        ] {
            options.normalization = normalization;
            let mut terminal = terminal(20, options.clone());
            keep(&mut terminal, 42);
            assert_eq!(run(&mut terminal, "a=p,U=1,i=42,c=9,r=297"), "OK");
            // Another character of its width takes two.
            terminal.feed("\u{e000}\x1b[38;5;42m".as_bytes());
            assert_eq!(terminal.cursor().x, 2);
            for row in [0, 14, 100, 296] {
                let text = format!("\x1b[1;3H{}{}", cell(&[row, 1]), cell(&[row, 2, 0]));
                terminal.feed(text.as_bytes());
                assert_eq!(terminal.cursor().x, 4);
                assert_eq!(shown(&mut terminal), [(42, 2, 0, 2, 1, Some((1, row)))]);
            }
        }
    }
}

#[test]
fn the_copied_text_of_an_image_is_spaces() {
    let mut terminal = made();
    terminal.feed(b"a\x1b[38;5;42m");
    let line = cell(&[0]) + &cell(&[]).repeat(3);
    terminal.feed(format!("{line}b\r\n{line}").as_bytes());
    terminal.select_all();
    assert_eq!(terminal.selection_text().as_deref(), Some("a    b\n"));
}

#[test]
fn a_program_asks_what_the_terminal_takes() {
    let mut terminal = made();
    let mut asked = |keys: &str| {
        let told = reply(&mut terminal, &format!("a=q,i=31,{keys}"));
        let told = told.strip_prefix("\x1b_Gi=31").unwrap();
        told.strip_suffix(";OK\x1b\\").unwrap().to_owned()
    };
    // The protocol's examples.
    assert_eq!(asked("e=T,U=1,C=1"), ",e=T,C=1,U=1");
    assert_eq!(asked("e=f,r=1,X=1"), ",e=f,X=1,r=1");
    // The keys taken, but of their defaults, of values out of range, and
    // of other actions'.
    assert_eq!(asked("e=t,f=32,t=d,o=z,s=0,v=9,U=1"), ",e=t,o=z,v=9");
    assert_eq!(asked("e=t,f=100,o=x"), ",e=t,f=100");
    assert_eq!(asked("e=t,f=24,t=f"), ",e=t,f=24");
    assert_eq!(asked("e=t,f=8"), ",e=t");
    assert_eq!(
        asked("e=p,P=1,Q=2,H=-3,V=0,z=-1,X=2,Y=2"),
        ",e=p,H=-3,P=1,Q=2,z=-1"
    );
    assert_eq!(asked("e=p,c=2,r=x,x=1,U=2,p=007"), ",e=p,c=2,p=7,x=1");
    assert_eq!(asked("e=d,d=R,x=1,y=2,c=3"), ",e=d,d=R,x=1,y=2");
    assert_eq!(asked("e=d,d=e"), ",e=d");
    assert_eq!(asked("e=q,v=1"), ",e=q,v=1");
    // An animation's: a frame's, a composition's and a control's.
    assert_eq!(
        asked("e=f,c=1,x=1,y=2,s=1,v=1,X=2,Y=255,z=-3,r=2,w=1,C=1"),
        ",e=f,Y=255,c=1,r=2,s=1,v=1,x=1,y=2,z=-3"
    );
    assert_eq!(asked("e=f,t=d,o=z,S=2,O=1,z=0"), ",e=f,O=1,S=2,o=z");
    assert_eq!(
        asked("e=c,r=1,c=2,x=1,y=1,X=1,Y=1,w=3,h=3,C=1,z=1,s=2"),
        ",e=c,C=1,X=1,Y=1,c=2,h=3,r=1,w=3,x=1,y=1"
    );
    assert_eq!(
        asked("e=a,s=3,v=1,r=1,z=4,c=2,x=1"),
        ",e=a,c=2,r=1,s=3,v=1,z=4"
    );
    assert_eq!(asked("e=a,s=4,v=0"), ",e=a");
    assert_eq!(asked("e=d,d=f"), ",e=d,d=f");
    assert_eq!(asked("e=d,d=F"), ",e=d,d=F");
    // The key's last value, and an action of no letter.
    assert_eq!(asked("e=T,C=1,C=0"), ",e=T");
    assert_eq!(asked("e=Tp,C=1"), "");
    // Its payload, whatever it is, is no image, and a transmission under
    // way goes on.
    assert_eq!(run(&mut terminal, "a=t,f=24,s=1,v=1,i=8,m=1;AAAA"), "");
    assert_eq!(run(&mut terminal, "a=q,i=31,e=T;%%"), "OK");
    assert_eq!(run(&mut terminal, "m=0;"), "OK");
    assert!(terminal.keeps_image(8));
    // Quiet, and of no id, nothing.
    assert_eq!(reply(&mut terminal, "a=q,i=31,e=T,q=1"), "");
    assert_eq!(reply(&mut terminal, "a=q,e=T"), "");
    // Files, of an embedder that reads them, and nothing of no memory.
    let mut options = Options {
        image_files: true,
        ..Options::default()
    };
    let mut files = super::super::Terminal::new(20, 6, options.clone());
    let told = reply(&mut files, "a=q,i=1,e=t,t=f");
    assert_eq!(told, "\x1b_Gi=1,e=t,t=f;OK\x1b\\");
    options.image_memory = 0;
    let mut none = super::super::Terminal::new(20, 6, options);
    let told = reply(&mut none, "a=q,i=1,e=t,t=f");
    assert_eq!(told, "\x1b_Gi=1;OK\x1b\\");
}
