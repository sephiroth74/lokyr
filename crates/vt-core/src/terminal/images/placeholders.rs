//! The images that text shows, as kitty's graphics protocol has them
//! (`U=1`,
//! <https://sw.kovidgoyal.net/kitty/graphics-protocol/#unicode-placeholders>):
//! a virtual placement tells an image's size in cells and shows nothing by
//! itself; a cell that holds the character U+10EEEE shows a cell of it,
//! which the character's diacritics tell, of the image that its colors
//! name. A program such as tmux or vim, which knows of no image, moves and
//! erases them with its text.
//!
//! A virtual placement has no place, nor a screen: both show it, where
//! their text does. The cells are looked for as they are shown, in the
//! view's rows alone, and by a terminal that keeps virtual placements
//! alone: without them, a snapshot costs one comparison.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::{Anchor, MOST_ROWS, Part, Placed, Placement, Placing, Terminal};
use crate::page::{Cell, Color, Rgb, Style, StyleId};
use crate::terminal::snapshot::Line;

/// The diacritics that tell a row, a column, or an id's highest byte, by
/// their first and their last, in their order, each the number of those
/// before it: the marks of Unicode 6.0 above their character, of no
/// decomposition, that compose with none.
const DIACRITICS: [(u32, u32); 86] = [
    (0x0305, 0x0305),
    (0x030D, 0x030E),
    (0x0310, 0x0310),
    (0x0312, 0x0312),
    (0x033D, 0x033F),
    (0x0346, 0x0346),
    (0x034A, 0x034C),
    (0x0350, 0x0352),
    (0x0357, 0x0357),
    (0x035B, 0x035B),
    (0x0363, 0x036F),
    (0x0483, 0x0487),
    (0x0592, 0x0595),
    (0x0597, 0x0599),
    (0x059C, 0x05A1),
    (0x05A8, 0x05A9),
    (0x05AB, 0x05AC),
    (0x05AF, 0x05AF),
    (0x05C4, 0x05C4),
    (0x0610, 0x0617),
    (0x0657, 0x065B),
    (0x065D, 0x065E),
    (0x06D6, 0x06DC),
    (0x06DF, 0x06E2),
    (0x06E4, 0x06E4),
    (0x06E7, 0x06E8),
    (0x06EB, 0x06EC),
    (0x0730, 0x0730),
    (0x0732, 0x0733),
    (0x0735, 0x0736),
    (0x073A, 0x073A),
    (0x073D, 0x073D),
    (0x073F, 0x0741),
    (0x0743, 0x0743),
    (0x0745, 0x0745),
    (0x0747, 0x0747),
    (0x0749, 0x074A),
    (0x07EB, 0x07F1),
    (0x07F3, 0x07F3),
    (0x0816, 0x0819),
    (0x081B, 0x0823),
    (0x0825, 0x0827),
    (0x0829, 0x082D),
    (0x0951, 0x0951),
    (0x0953, 0x0954),
    (0x0F82, 0x0F83),
    (0x0F86, 0x0F87),
    (0x135D, 0x135F),
    (0x17DD, 0x17DD),
    (0x193A, 0x193A),
    (0x1A17, 0x1A17),
    (0x1A75, 0x1A7C),
    (0x1B6B, 0x1B6B),
    (0x1B6D, 0x1B73),
    (0x1CD0, 0x1CD2),
    (0x1CDA, 0x1CDB),
    (0x1CE0, 0x1CE0),
    (0x1DC0, 0x1DC1),
    (0x1DC3, 0x1DC9),
    (0x1DCB, 0x1DCC),
    (0x1DD1, 0x1DE6),
    (0x1DFE, 0x1DFE),
    (0x20D0, 0x20D1),
    (0x20D4, 0x20D7),
    (0x20DB, 0x20DC),
    (0x20E1, 0x20E1),
    (0x20E7, 0x20E7),
    (0x20E9, 0x20E9),
    (0x20F0, 0x20F0),
    (0x2CEF, 0x2CF1),
    (0x2DE0, 0x2DFF),
    (0xA66F, 0xA66F),
    (0xA67C, 0xA67D),
    (0xA6F0, 0xA6F1),
    (0xA8E0, 0xA8F1),
    (0xAAB0, 0xAAB0),
    (0xAAB2, 0xAAB3),
    (0xAAB7, 0xAAB8),
    (0xAABE, 0xAABF),
    (0xAAC1, 0xAAC1),
    (0xFE20, 0xFE26),
    (0x1_0A0F, 0x1_0A0F),
    (0x1_0A38, 0x1_0A38),
    (0x1_D185, 0x1_D189),
    (0x1_D1AA, 0x1_D1AD),
    (0x1_D242, 0x1_D244),
];

/// How many diacritics come before each of [`DIACRITICS`].
const BEFORE: [u16; DIACRITICS.len()] = {
    let mut before = [0; DIACRITICS.len()];
    let mut at = 1;
    while at < DIACRITICS.len() {
        let (first, last) = DIACRITICS[at - 1];
        before[at] = before[at - 1] + (last - first + 1) as u16;
        at += 1;
    }
    before
};

/// The number that the diacritic `c` tells, none of another character.
fn number_of(c: char) -> Option<u16> {
    let c = u32::from(c);
    let at = DIACRITICS.partition_point(|&(_, last)| last < c);
    let first = DIACRITICS.get(at)?.0;
    // Within a range, of fewer than a `u16` holds.
    (c >= first).then(|| BEFORE[at] + (c - first) as u16)
}

/// The number that `color` tells: a palette's entry or 24 bits, 0 of the
/// default.
fn color_number(color: Color) -> u32 {
    match color {
        Color::Default => 0,
        Color::Palette(entry) => u32::from(entry),
        Color::Rgb(Rgb { r, g, b }) => u32::from_be_bytes([0, r, g, b]),
    }
}

/// The cells of a row, side by side, that show the cells of one row of an
/// image's virtual placement, side by side too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Run {
    /// The first cell's column, and how many they are.
    column: u16,
    columns: u16,
    /// The image's id.
    image: u32,
    /// The virtual placement's number, 0 of any.
    number: u32,
    /// The column and the row of the first cell in the placement.
    from: (u16, u16),
}

/// The runs of the row of `cells`, from the left, of the style that `style`
/// gives for its id and the codepoints that `marks` gives after the first
/// of the cluster at a column.
///
/// A cell that lacks some of its diacritics goes on from the placeholder
/// right before it of the same colors: its row, the column after its, its
/// id's highest byte.
fn runs<'a>(
    cells: &[Cell],
    style: impl Fn(StyleId) -> Style,
    marks: impl Fn(u16) -> &'a [char],
) -> Vec<Run> {
    let mut runs: Vec<Run> = Vec::new();
    // The colors of the last style looked up, as cells side by side share
    // it.
    let mut colors = (StyleId::DEFAULT, (0, 0));
    for (x, cell) in cells.iter().enumerate() {
        if !cell.is_image_placeholder() {
            continue;
        }
        // A row has at most `u16::MAX` cells.
        let x = x as u16;
        if colors.0 != cell.style() {
            let style = style(cell.style());
            let numbers = (color_number(style.fg), color_number(style.underline_color));
            colors = (cell.style(), numbers);
        }
        let (low, number) = colors.1;
        let mut told = marks(x).iter().map(|&mark| number_of(mark));
        let mut next = || told.next().flatten();
        // An id's highest byte, of the numbers of one.
        let (row, column, high) = (next(), next(), next().filter(|&high| high <= 0xff));
        if let Some(run) = runs.last_mut()
            && run.column + run.columns == x
            && run.image & 0xff_ffff == low
            && run.number == number
            && row.is_none_or(|row| row == run.from.1)
            && column.is_none_or(|column| {
                u32::from(column) == u32::from(run.from.0) + u32::from(run.columns)
            })
            && high.is_none_or(|high| u32::from(high) == run.image >> 24)
        {
            run.columns += 1;
            continue;
        }
        runs.push(Run {
            column: x,
            columns: 1,
            image: low | u32::from(high.unwrap_or(0)) << 24,
            number,
            from: (column.unwrap_or(0), row.unwrap_or(0)),
        });
    }
    runs
}

/// The top left cell of the text that shows each virtual placement, by the
/// placement's id: the least of its cells' columns and the least of their
/// rows, as the protocol tells it, whichever cells they are.
#[derive(Debug, Default)]
pub(super) struct Tops(BTreeMap<u64, (i64, i64)>);

impl Tops {
    /// The top left cell of the virtual placement `id`, none of one that no
    /// text shows.
    pub(super) fn of(&self, id: u64) -> Option<(i64, i64)> {
        self.0.get(&id).copied()
    }

    /// Takes a cell of the virtual placement `id`, of a row not above those
    /// of the cells before it.
    fn add(&mut self, id: u64, (column, row): (u16, i64)) {
        let column = i64::from(column);
        let top = self.0.entry(id).or_insert((column, row));
        top.0 = top.0.min(column);
    }
}

/// The virtual placements of a list, by their image and their number, 0 of
/// none, for the cells to find.
struct Virtuals(Vec<(u32, u32, usize)>);

impl Virtuals {
    fn of(placements: &[Placement]) -> Self {
        let mut virtuals: Vec<_> = placements
            .iter()
            .enumerate()
            .filter(|(_, placement)| matches!(placement.anchor, Anchor::Virtual))
            .map(|(at, placement)| (placement.image, placement.number.unwrap_or(0), at))
            .collect();
        virtuals.sort_unstable();
        Self(virtuals)
    }

    /// The virtual placement of `placements` that `run` shows, and how many
    /// of its cells show it, from the first, as those past it show nothing:
    /// of its number, or, of a run that tells none, its image's of the
    /// lowest, one of no number first.
    fn shown<'a>(&self, placements: &'a [Placement], run: &Run) -> Option<(&'a Placement, u16)> {
        let from = (run.image, run.number, 0);
        let &(image, number, at) = self.0.get(self.0.partition_point(|&it| it < from))?;
        if image != run.image || (run.number != 0 && number != run.number) {
            return None;
        }
        let placement = &placements[at];
        let (column, row) = run.from;
        (column < placement.columns && row < placement.rows)
            .then(|| (placement, run.columns.min(placement.columns - column)))
    }
}

impl Terminal {
    /// Makes a virtual placement of the kept image `id`, of the size in
    /// cells that `placing` asks, which the text shows; the cursor stays.
    /// It takes the place of its image's placement of its number, or of its
    /// image's virtual one of no number, whose children it keeps. The
    /// protocol's error of an image that does not place.
    pub(in crate::terminal) fn place_virtual(
        &mut self,
        id: u32,
        placing: Placing,
    ) -> Result<(), &'static str> {
        // The text shows as much of it as it has room for.
        let shape = self
            .sized(id, &placing, (MOST_ROWS, MOST_ROWS))
            .ok_or("EINVAL:the image does not place there")?;
        let old = if placing.number.is_some() {
            self.numbered_placement(id, placing.number)
        } else {
            self.images.placements.iter().position(|placement| {
                placement.image == id
                    && placement.number.is_none()
                    && matches!(placement.anchor, Anchor::Virtual)
            })
        };
        let own = self.make_room(old);
        // The oldest that went to make room may have been the last that
        // kept the image.
        if !self.keeps_image(id) {
            return Err("ENOENT:no such image");
        }
        self.add_placed(id, &placing, shape, Anchor::Virtual, own, false);
        Ok(())
    }

    /// The images that the text of `lines`, the view's rows, shows, each as
    /// few rectangles of cells as it takes, in the text's order, and the
    /// top left cell of each virtual placement's.
    pub(super) fn text_images(&self, lines: &[Line]) -> (Vec<Placed>, Tops) {
        let mut tops = Tops::default();
        let mut placed: Vec<Placed> = Vec::new();
        if self.images.virtuals == 0 {
            return (placed, tops);
        }
        let placements = &self.images.placements;
        let virtuals = Virtuals::of(placements);
        // Those whose last row is the one before, by their places, from the
        // left.
        let mut above: Vec<usize> = Vec::new();
        for (y, line) in lines.iter().enumerate() {
            let mut here = Vec::new();
            // A placeholder names its image by its color.
            let runs = if line.is_plain() {
                Vec::new()
            } else {
                runs(line.cells(), |id| line.style(id), |x| line.grapheme(x))
            };
            for run in runs {
                let Some((placement, columns)) = virtuals.shown(placements, &run) else {
                    continue;
                };
                let Some(image) = self.images.kept.get(&placement.image) else {
                    continue;
                };
                tops.add(placement.id, (run.column, y as i64));
                let part = Part {
                    column: run.from.0,
                    row: run.from.1,
                    columns: placement.columns,
                    rows: placement.rows,
                };
                // The rectangle right above goes on with the next row of
                // the same cells.
                let over = above
                    .binary_search_by_key(&run.column, |&at| placed[at].column)
                    .ok()
                    .map(|found| above[found])
                    .filter(|&at| {
                        let over = &placed[at];
                        Arc::ptr_eq(&over.image, &image.image)
                            && over.columns == columns
                            && over.source == placement.source
                            && over.part.is_some_and(|it| {
                                Part {
                                    row: it.row + over.rows,
                                    ..it
                                } == part
                            })
                    });
                if let Some(at) = over {
                    placed[at].rows += 1;
                    here.push(at);
                    continue;
                }
                here.push(placed.len());
                placed.push(Placed {
                    image: Arc::clone(&image.image),
                    column: run.column,
                    // Fewer rows than an `i32` holds.
                    row: y as i32,
                    columns,
                    rows: 1,
                    // Over the cells' background, as the protocol asks.
                    z: -1,
                    fit: true,
                    source: placement.source,
                    part: Some(part),
                });
            }
            above = here;
        }
        (placed, tops)
    }

    /// The top left cell of the text that shows each virtual placement on
    /// the active screen, by its rows' numbers: nothing, and no cost, of no
    /// placement that is relative to another.
    pub(super) fn screen_tops(&self) -> Tops {
        let mut tops = Tops::default();
        if self.images.virtuals == 0 || self.images.relative == 0 {
            return tops;
        }
        let placements = &self.images.placements;
        let virtuals = Virtuals::of(placements);
        let first = self.screen_top();
        for y in 0..self.rows {
            let (page, row) = self.screen().rows.screen_row(y);
            let style = |id| *page.styles().get(id);
            for run in runs(page.cells(row), style, |x| page.grapheme(row, x)) {
                if let Some((placement, _)) = virtuals.shown(placements, &run) {
                    tops.add(placement.id, (run.column, first + i64::from(y)));
                }
            }
        }
        tops
    }
}

#[cfg(test)]
mod tests;
