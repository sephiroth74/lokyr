//! Where a suggestion goes in the grid, and what it leaves alone.

use lokyr_render_core::{AtlasRegion, CursorShape, Texture};
use lokyr_text_core::{FaceMetrics, FontConfig};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{Options, Terminal};

use super::super::{AtlasGlyph, CellText, CursorLook, cells};
use super::*;

const OPACITY: f32 = 0.5;

fn snapshot(columns: u16, rows: u16, text: &str) -> Snapshot {
    let mut terminal = Terminal::new(columns, rows, Options::default());
    Parser::new().advance(&mut terminal, text.as_bytes());
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    snapshot
}

fn cell() -> CellMetrics {
    CellMetrics::new(
        &FaceMetrics {
            ascent: 12.0,
            descent: 3.0,
            advance: 8.0,
            ..FaceMetrics::default()
        },
        &FontConfig::default(),
    )
}

/// A glyph that tells its cell's first character by its place in the atlas.
fn glyph(shown: &CellText<'_>) -> Option<AtlasGlyph> {
    Some(AtlasGlyph {
        region: AtlasRegion {
            texture: Texture::Coverage,
            x: shown.text.chars().next()? as u32,
            y: 0,
            width: 6,
            height: 10,
        },
        left: 1,
        top: 10,
        smoothed: true,
    })
}

/// The grid of a screen that `text` drew, of a block cursor, with `rest`
/// suggested after it, its key of `key` cells: the grid, and where the
/// suggestion drew.
fn suggested(
    (columns, rows): (u16, u16),
    text: &str,
    rest: &str,
    key: u16,
) -> (CellBatch, Option<Suggested>) {
    let shown = snapshot(columns, rows, text);
    let cursor = CursorLook {
        shape: CursorShape::Block,
        thickness: 1,
        length: 1.0,
    };
    let mut batch = cells(&shown, &cell(), 0, 0, None, Some(cursor), &mut glyph);
    let drew = suggest(
        &mut batch,
        &shown,
        &cell(),
        rest,
        (OPACITY, key),
        &mut glyph,
    );
    (batch, drew)
}

/// The rows of `batch` as text, a blank for each cell of no glyph, without
/// the blanks that end them.
fn rows(batch: &CellBatch) -> Vec<String> {
    let mut rows = vec![vec![' '; usize::from(batch.columns)]; usize::from(batch.rows)];
    for glyph in &batch.glyphs {
        rows[usize::from(glyph.row)][usize::from(glyph.column)] =
            char::from_u32(glyph.region.x).unwrap();
    }
    rows.into_iter()
        .map(|row| row.into_iter().collect::<String>().trim_end().to_owned())
        .collect()
}

#[test]
fn a_suggestion_goes_on_after_the_cursor_faint_and_the_key_after_it() {
    let (batch, drew) = suggested((24, 2), "$ git st", "atus --short", 2);
    assert_eq!(rows(&batch), ["$ git status --short", ""]);
    let drew = drew.unwrap();
    assert_eq!((drew.end, drew.cut), ((20, 0), false));
    assert_eq!(drew.key, Some((21, 0)));
    // Faint, as faint text is, the typed text as it was, and what the block
    // cursor covers in the background's color.
    let shown = snapshot(24, 2, "$ git st");
    let (foreground, background) = defaults(&shown);
    let color = |column: u16| {
        let found = batch.glyphs.iter().find(|glyph| glyph.column == column);
        found.unwrap().color
    };
    assert_eq!(color(7), foreground);
    assert_eq!(color(8), background.with_alpha(1.0));
    assert_eq!(color(9), faint(foreground, background, OPACITY));
    // One cell short, the key has no room, and the text keeps its own.
    let (batch, drew) = suggested((22, 2), "$ git st", "atus --short", 2);
    assert_eq!(rows(&batch)[0], "$ git status --short");
    assert_eq!(drew.unwrap().key, None);
    // Nothing but blanks shows nothing.
    assert_eq!(suggested((24, 2), "$ git", "  ", 2).1, None);
    assert_eq!(suggested((24, 2), "$ git", "", 2).1, None);
}

#[test]
fn a_long_suggestion_wraps_onto_the_blank_rows_after_the_cursor_s() {
    let (batch, drew) = suggested((10, 4), "$ echo ", "one two three", 0);
    assert_eq!(rows(&batch), ["$ echo one", " two three", "", ""]);
    let drew = drew.unwrap();
    assert_eq!((drew.end, drew.cut, drew.key), ((10, 1), false, None));
    // A wide character that the row has one cell for goes to the next.
    let (batch, drew) = suggested((10, 4), "$ echo ab", "日x", 0);
    let places: Vec<(u16, u16)> = batch
        .glyphs
        .iter()
        .rev()
        .take(2)
        .map(|glyph| (glyph.column, glyph.row))
        .collect();
    assert_eq!(places, [(2, 1), (0, 1)]);
    assert_eq!(drew.unwrap().end, (3, 1));
}

#[test]
fn a_suggestion_ends_with_an_ellipsis_at_the_last_row_and_before_a_right_prompt() {
    // At the last row, its end cut, and its key's cells kept where the row
    // has room for text too.
    let (batch, drew) = suggested((20, 1), "$ ls ", "one two three four five", 0);
    assert_eq!(rows(&batch), ["$ ls one two three …"]);
    assert!(drew.unwrap().cut);
    let (batch, drew) = suggested((20, 1), "$ ls ", "one two three four five", 3);
    assert_eq!(rows(&batch), ["$ ls one two th…"]);
    let drew = drew.unwrap();
    assert_eq!((drew.end, drew.key), ((16, 0), Some((17, 0))));
    let (batch, drew) = suggested((16, 1), "$ ls ", "one two three four five", 3);
    assert_eq!(rows(&batch), ["$ ls one two th…"]);
    assert_eq!(drew.unwrap().key, None);
    // Before a right prompt, a blank between them, never on the next row.
    let prompt = "$ ls \x1b7\x1b[1;17H9:41\x1b8";
    let (batch, drew) = suggested((20, 3), prompt, "one two three four", 0);
    assert_eq!(rows(&batch), ["$ ls one two t… 9:41", "", ""]);
    assert!(drew.unwrap().cut);
    // One that fits there shows whole, its key only where it does too.
    let (batch, drew) = suggested((20, 3), prompt, "one two", 2);
    assert_eq!(rows(&batch), ["$ ls one two    9:41", "", ""]);
    assert_eq!(drew.unwrap().key, Some((13, 0)));
    assert_eq!(
        suggested((20, 3), prompt, "one two", 3).1.unwrap().key,
        None
    );
    // A right prompt of blanks on a color, too.
    let colored = "$ ls \x1b7\x1b[1;17H\x1b[41m    \x1b[0m\x1b8";
    let (batch, _) = suggested((20, 3), colored, "one two three four", 0);
    assert_eq!(rows(&batch), ["$ ls one two t…", "", ""]);
}

#[test]
fn a_suggestion_draws_over_no_text_of_the_rows_after_it() {
    let below = "$ ls \x1b7\r\nleft over\x1b8";
    let (batch, drew) = suggested((10, 3), below, "one two", 0);
    assert_eq!(rows(&batch), ["$ ls one …", "left over", ""]);
    assert!(drew.unwrap().cut);
    // Nor where the cursor's own cell holds some.
    assert_eq!(suggested((10, 2), "$ ls\x1b[D", "one", 0).1, None);
    // The last cell of the screen has room for the ellipsis alone.
    let (batch, drew) = suggested((6, 1), "$ lsa", "bcd", 0);
    assert_eq!(rows(&batch), ["$ lsa…"]);
    assert_eq!(drew.unwrap().end, (6, 0));
}
