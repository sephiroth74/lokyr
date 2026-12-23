//! The placements that text and erases carve, sixel's: a cell that text or
//! an erase takes no longer shows the image under it, as each of DEC's
//! terminals drew sixels and text into one picture, so that a program wipes
//! an image by writing over it. The placement goes, and the rest of it
//! stays as the placements of its pieces: the rows above the cells and
//! below them, and the cells left and right of them on their rows.
//!
//! The screen's rows that such a placement covers carry
//! [`RowFlag::Images`], which moves with them, so that a write to another
//! row looks at no placement; without such placements, a write costs one
//! comparison.

use std::ops::Range;

use super::{Anchor, Placement, Source, Terminal};
use crate::page::RowFlag;

/// A piece of a placement: its column and its row's number, its columns
/// and its rows.
type Piece = (u16, i64, u16, u16);

impl Terminal {
    /// Carves the cells of `columns` of the screen's row `y` out of the
    /// placements that text and erases carve.
    #[inline]
    pub(in crate::terminal) fn carve(&mut self, y: u16, columns: Range<u16>) {
        if self.images.carving != 0 {
            self.carve_rows(y..y + 1, columns);
        }
    }

    /// Carves the cells of `columns` of the screen's `rows` out of the
    /// placements that text and erases carve, as far as the rows that such
    /// a placement covers go.
    #[inline(never)]
    pub(in crate::terminal) fn carve_rows(&mut self, rows: Range<u16>, columns: Range<u16>) {
        if self.images.carving == 0 || columns.is_empty() {
            return;
        }
        let screen = &self.screen().rows;
        let flagged = |&y: &u16| {
            let (page, row) = screen.screen_row(y);
            page.row(row).has(RowFlag::Images)
        };
        let Some(first) = rows.clone().find(flagged) else {
            return;
        };
        let last = rows.rev().find(flagged).unwrap_or(first);
        let top = self.screen_top();
        let numbers = top + i64::from(first)..top + i64::from(last) + 1;
        self.carve_numbered(numbers, columns, None);
    }

    /// Carves the cells of `columns` of the rows numbered `rows` out of the
    /// active screen's placements that text and erases carve, but the one
    /// at `spare` of the placements.
    pub(in crate::terminal) fn carve_numbered(
        &mut self,
        rows: Range<i64>,
        columns: Range<u16>,
        spare: Option<usize>,
    ) {
        let alternate = self.alternate_active;
        // The placements that the cells cut, by their places, the first
        // first, each with its column and its row's number.
        let cut: Vec<(usize, u16, i64)> = {
            let list = &self.screen().rows;
            let index = list.row_indexes();
            self.images
                .placements
                .iter()
                .enumerate()
                .filter(|&(at, placement)| {
                    let pin = placement.pin().filter(|_| placement.carves);
                    pin.is_some_and(|pin| pin.is_alternate() == alternate) && spare != Some(at)
                })
                .filter_map(|(at, placement)| {
                    let (column, row) = self.pinned_cell_by(placement.pin()?, &index)?;
                    let across = row < rows.end && rows.start < row + i64::from(placement.rows);
                    let along = column < columns.end
                        && columns.start < column.saturating_add(placement.columns);
                    (across && along).then_some((at, column, row))
                })
                .collect()
        };
        // From the last, so that the places before it hold; each piece
        // takes its placement's place, in the order that they are drawn.
        for (at, column, row) in cut.into_iter().rev() {
            let placement = self.images.placements.remove(at);
            let pieces = pieces(
                (column, row, placement.columns, placement.rows),
                &rows,
                &columns,
            );
            let whole = placement
                .source
                .unwrap_or_else(|| self.whole(placement.image));
            let mut place = at;
            for piece in pieces {
                let Some(pin) = self.pin_cell((piece.0, piece.1)) else {
                    continue;
                };
                let source = source_of(
                    whole,
                    (column, row, placement.columns, placement.rows),
                    piece,
                );
                let id = self.images.next_placement();
                self.images.insert_placement(
                    place,
                    Placement {
                        id,
                        image: placement.image,
                        number: None,
                        anchor: Anchor::Cell(pin),
                        columns: piece.2,
                        rows: piece.3,
                        z: placement.z,
                        fit: placement.fit,
                        source: Some(source),
                        carves: true,
                    },
                );
                place += 1;
            }
            self.images.removed_placement(&placement);
            if let Some(pin) = placement.pin() {
                self.unpin_cell(pin);
            }
            self.drop_unplaced(placement.image);
        }
        self.keep_placements(super::MOST_PLACEMENTS);
        debug_assert_eq!(
            self.images.carving,
            self.images
                .placements
                .iter()
                .filter(|placement| placement.carves)
                .count(),
            "the carving placements counted"
        );
    }

    /// Marks the screen's rows that the placement at `at` of the placements
    /// covers, as rows that a write looks at the placements of.
    pub(in crate::terminal) fn flag_rows_under(&mut self, at: usize) {
        let Some(placement) = self.images.placements.get(at) else {
            return;
        };
        let rows = placement.rows;
        let Some((_, row)) = placement.pin().and_then(|pin| self.pinned_cell(pin)) else {
            return;
        };
        self.flag_rows(row, rows);
    }

    /// Marks the active screen's rows that its carving placements cover
    /// anew, as a resize's reflow writes the rows anew, unmarked, and a
    /// taller screen takes back rows of the scrollback, which no mark took.
    pub(in crate::terminal) fn flag_carving_rows(&mut self) {
        if self.images.carving == 0 {
            return;
        }
        let alternate = self.alternate_active;
        let spans: Vec<(i64, u16)> = {
            let list = &self.screen().rows;
            let index = list.row_indexes();
            self.images
                .placements
                .iter()
                .filter(|placement| placement.carves)
                .filter_map(|placement| {
                    let pin = placement
                        .pin()
                        .filter(|pin| pin.is_alternate() == alternate)?;
                    let (_, row) = self.pinned_cell_by(pin, &index)?;
                    Some((row, placement.rows))
                })
                .collect()
        };
        for (row, rows) in spans {
            self.flag_rows(row, rows);
        }
    }

    /// Marks the screen's rows of the `rows` rows from the one numbered
    /// `row`.
    fn flag_rows(&mut self, row: i64, rows: u16) {
        let top = self.screen_top();
        let screen = i64::from(self.rows);
        let (first, end) = (
            (row - top).max(0),
            (row - top + i64::from(rows)).min(screen),
        );
        for y in first..end {
            // Within the screen, so within a u16.
            let (page, row) = self.screen_mut().rows.screen_row_mut(y as u16);
            page.row_mut(row).set(RowFlag::Images, true);
        }
    }
}

/// The pieces of a placement of `column`, the row numbered `row`, `width`
/// columns and `height` rows that are left once the cells of `rows` and
/// `columns`, which cut it, are carved: above them, below them, and left
/// and right of them on their rows.
fn pieces(
    (column, row, width, height): Piece,
    rows: &Range<i64>,
    columns: &Range<u16>,
) -> Vec<Piece> {
    let (bottom, right) = (row + i64::from(height), column.saturating_add(width));
    let (top_cut, bottom_cut) = (rows.start.max(row), rows.end.min(bottom));
    let (left_cut, right_cut) = (columns.start.max(column), columns.end.min(right));
    // Fewer rows than the placement's, which a u16 holds.
    let tall = |from: i64, to: i64| (to - from) as u16;
    let mut pieces = Vec::new();
    if top_cut > row {
        pieces.push((column, row, width, tall(row, top_cut)));
    }
    if left_cut > column {
        pieces.push((
            column,
            top_cut,
            left_cut - column,
            tall(top_cut, bottom_cut),
        ));
    }
    if right_cut < right {
        pieces.push((
            right_cut,
            top_cut,
            right - right_cut,
            tall(top_cut, bottom_cut),
        ));
    }
    if bottom_cut < bottom {
        pieces.push((column, bottom_cut, width, tall(bottom_cut, bottom)));
    }
    pieces
}

/// The pixels of `whole`, which a placement of `cells` shows, that its
/// `piece` shows, as the placement spreads them over its cells.
fn source_of(whole: Source, cells: Piece, piece: Piece) -> Source {
    let (column, row, width, height) = cells;
    let along = |from: u64, to: u64, cells: u64, pixels: u32| {
        let pixels = u64::from(pixels);
        // Within the whole's pixels, which a u32 holds.
        ((pixels * from / cells) as u32, (pixels * to / cells) as u32)
    };
    let (left, right) = along(
        u64::from(piece.0 - column),
        u64::from(piece.0 - column + piece.2),
        u64::from(width.max(1)),
        whole.width,
    );
    // The piece's rows are within the placement's.
    let from = (piece.1 - row) as u64;
    let (top, bottom) = along(
        from,
        from + u64::from(piece.3),
        u64::from(height.max(1)),
        whole.height,
    );
    Source {
        x: whole.x + left,
        y: whole.y + top,
        width: right - left,
        height: bottom - top,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cut_leaves_the_pieces_around_it() {
        // A cut in the middle: above, left, right and below.
        assert_eq!(
            pieces((2, 10, 6, 5), &(12..13), &(4..6)),
            vec![(2, 10, 6, 2), (2, 12, 2, 1), (6, 12, 2, 1), (2, 13, 6, 2)]
        );
        // A cut of whole rows, at the top and across.
        assert_eq!(
            pieces((2, 10, 6, 5), &(10..11), &(0..80)),
            vec![(2, 11, 6, 4)]
        );
        assert_eq!(pieces((2, 10, 6, 5), &(0..99), &(0..80)), vec![]);
        // A cut wider than the placement, of its last row.
        assert_eq!(
            pieces((2, 10, 6, 5), &(14..15), &(1..9)),
            vec![(2, 10, 6, 4)]
        );
        // A cut of its first column.
        assert_eq!(
            pieces((2, 10, 6, 1), &(10..11), &(2..3)),
            vec![(3, 10, 5, 1)]
        );
    }

    #[test]
    fn a_piece_shows_the_pixels_of_its_cells() {
        let whole = Source {
            x: 0,
            y: 0,
            width: 48,
            height: 80,
        };
        let cells = (2, 10, 6, 5);
        assert_eq!(
            source_of(whole, cells, (6, 12, 2, 1)),
            Source {
                x: 32,
                y: 32,
                width: 16,
                height: 16,
            }
        );
        // Of a placement that shows part of its image.
        let part = Source {
            x: 8,
            y: 16,
            width: 48,
            height: 80,
        };
        assert_eq!(
            source_of(part, cells, (2, 13, 6, 2)),
            Source {
                x: 8,
                y: 64,
                width: 48,
                height: 32,
            }
        );
    }
}
