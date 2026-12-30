//! Inserting and deleting: cells within the cursor's row, columns and rows
//! within the scroll region, which scrolling moves as well.
//!
//! What comes in is erased as the erases leave it, with the pen's
//! background color. Each of these ends the cluster being printed.

use std::ops::Range;

use super::{Cursor, Margins, RegionScroll, Terminal};
use crate::page::Cell;

/// The most rows outside a scroll region that the alternate screen moves
/// back after it scrolls whole: with more, as vtebench's top region of 23
/// rows of 40, the region's own rotation is the faster, as 120 by 40 cells
/// measure it: 1 row outside, the whole screen's way 25% faster; 8, 4 to
/// 9% faster; 17, the region's 43% faster.
const FEW_OUTSIDE: u16 = 8;

impl Terminal {
    /// ICH: inserts `n` erased cells at the cursor; the cells from there
    /// move right, and those that pass the right margin are dropped.
    /// Outside the left and right margins, it does nothing.
    pub(super) fn insert_characters(&mut self, n: u16) {
        let Cursor { x, y, .. } = self.editing();
        if self.margins.has_column(x) {
            self.insert_cells(x, y, n);
        }
    }

    /// DCH: deletes `n` cells at the cursor; the cells after them move left,
    /// and erased cells come in before the right margin. Outside the left
    /// and right margins, it does nothing.
    pub(super) fn delete_characters(&mut self, n: u16) {
        let Cursor { x, y, .. } = self.editing();
        if self.margins.has_column(x) {
            self.delete_cells(x, y, n);
        }
    }

    /// DECIC: inserts `n` erased columns at the cursor's, in the rows of the
    /// scroll region, as ICH inserts cells in each. Outside the scroll
    /// region, it does nothing.
    pub(super) fn insert_columns(&mut self, n: u16) {
        if self.row_in_region().is_some() {
            self.insert_columns_at(self.cursor().x, n);
        }
    }

    /// DECDC: deletes `n` columns at the cursor's, in the rows of the scroll
    /// region, as DCH deletes cells in each. Outside the scroll region, it
    /// does nothing.
    pub(super) fn delete_columns(&mut self, n: u16) {
        if self.row_in_region().is_some() {
            self.delete_columns_at(self.cursor().x, n);
        }
    }

    /// DECBI: moves the cursor a column left. At the left margin, within the
    /// top and bottom ones, the scroll region's columns move right instead,
    /// as DECIC there, and the cursor stays; left of the margin, the cursor
    /// moves as far as the screen's left edge, where DECBI is ignored.
    pub(super) fn back_index(&mut self) {
        let Cursor { x, y, .. } = self.editing();
        let margins = self.margins;
        if x == margins.left {
            if (margins.top..=margins.bottom).contains(&y) {
                self.insert_columns_at(x, 1);
            }
        } else if x > 0 {
            self.screen_mut().cursor.x = x - 1;
        }
    }

    /// DECFI: moves the cursor a column right. At the right margin, within
    /// the top and bottom ones, the scroll region's columns move left
    /// instead, as DECDC at the left margin, and the cursor stays; right of
    /// the margin, the cursor moves as far as the screen's right edge, where
    /// DECFI is ignored.
    pub(super) fn forward_index(&mut self) {
        let Cursor { x, y, .. } = self.editing();
        let margins = self.margins;
        if x == margins.right {
            if (margins.top..=margins.bottom).contains(&y) {
                self.delete_columns_at(margins.left, 1);
            }
        } else if x + 1 < self.cols {
            self.screen_mut().cursor.x = x + 1;
        }
    }

    /// Inserts `n` erased columns at column `x`, within the left and right
    /// margins, in the rows of the scroll region.
    fn insert_columns_at(&mut self, x: u16, n: u16) {
        for y in self.margins.top..=self.margins.bottom {
            self.insert_cells(x, y, n);
        }
    }

    /// Deletes `n` columns at column `x`, within the left and right margins,
    /// in the rows of the scroll region.
    fn delete_columns_at(&mut self, x: u16, n: u16) {
        for y in self.margins.top..=self.margins.bottom {
            self.delete_cells(x, y, n);
        }
    }

    /// Inserts `n` erased cells at column `x` of row `y`, within the left
    /// and right margins. Where a shell's line editor inserts them at the
    /// input's first cell, the input starts at them.
    fn insert_cells(&mut self, x: u16, y: u16, n: u16) {
        let (blank, end) = (self.blank(), self.margins.right + 1);
        let of_input = self.input_starts_in(x..x + 1, y);
        let rows = &mut self.screen_mut().rows;
        rows.insert_blanks(y, x, n, end);
        let (page, row) = rows.screen_row_mut(y);
        page.erase(row, x..x.saturating_add(n).min(end), blank, false);
        if of_input {
            self.start_input_at(x, y);
        }
    }

    /// Deletes `n` cells at column `x` of row `y`, within the left and
    /// right margins. Where they hold the first of the input that a shell's
    /// line editor edits, the input starts at what follows them.
    fn delete_cells(&mut self, x: u16, y: u16, n: u16) {
        let (blank, end) = (self.blank(), self.margins.right + 1);
        let n = n.min(end - x);
        let of_input = self.input_starts_in(x..x + n, y);
        let rows = &mut self.screen_mut().rows;
        rows.delete_cells(y, x, n, end);
        let (page, row) = rows.screen_row_mut(y);
        page.erase(row, end - n..end, blank, false);
        if of_input {
            self.start_input_at(x, y);
        }
    }

    /// IL: inserts `n` erased rows at the cursor's row, which move down
    /// with the rows below them, as far as the bottom margin, between the
    /// left and right margins. The cursor goes to the left margin. Outside
    /// the scroll region, it does nothing.
    pub(super) fn insert_lines(&mut self, n: u16) {
        let Some(y) = self.row_in_region() else {
            return;
        };
        self.shift_rows_down(y, self.margins.bottom, n);
        self.move_to_left_margin();
    }

    /// DL: deletes `n` rows from the cursor's row: the rows below them move
    /// up, and erased rows come in above the bottom margin, between the
    /// left and right margins. The cursor goes to the left margin. Outside
    /// the scroll region, it does nothing. From the screen's first row, it
    /// scrolls the region, so that on the primary screen the rows deleted
    /// go into the scrollback, as xterm's do.
    pub(super) fn delete_lines(&mut self, n: u16) {
        let Some(y) = self.row_in_region() else {
            return;
        };
        if y == 0 {
            self.scroll_region_up(n);
        } else {
            self.shift_rows_up(y, self.margins.bottom, n);
        }
        self.move_to_left_margin();
    }

    /// SU: scrolls the scroll region up `n` rows.
    pub(super) fn scroll_up(&mut self, n: u16) {
        self.moved();
        self.scroll_region_up(n);
    }

    /// SD: scrolls the scroll region down `n` rows.
    pub(super) fn scroll_down(&mut self, n: u16) {
        self.moved();
        self.scroll_region_down(n);
    }

    /// Scrolls the scroll region up `n` rows. When the region is the whole
    /// screen, or on the primary screen whole rows from the first, the rows
    /// that leave it go into the scrollback.
    pub(super) fn scroll_region_up(&mut self, n: u16) {
        debug_assert_eq!(self.region_scroll, self.region_scroll_now());
        let (top, bottom) = (self.margins.top, self.margins.bottom);
        match self.region_scroll {
            RegionScroll::Screen => {
                let n = n.min(self.rows);
                for _ in 0..n {
                    self.screen_mut().rows.scroll_up();
                }
                self.fill_new_rows(self.rows - n..self.rows);
            }
            RegionScroll::Below if n == 1 => {
                let below = self.rows - 1 - bottom;
                self.screen_mut().rows.scroll_up_above(below);
                self.fill_new_rows(bottom..bottom + 1);
            }
            scroll @ (RegionScroll::Below | RegionScroll::Outside | RegionScroll::Rotate) => {
                // The whole screen scrolls, and the rows outside the region
                // move back: below a region from the first row, its rows go
                // into the scrollback; the alternate screen shows none, so
                // it scrolls so a region of fewer rows outside, but past a
                // few of them, the region's own rotation is the faster,
                // when one page holds it, which no whole scroll moves.
                let n = n.min(bottom - top + 1);
                let rows = &mut self.screen_mut().rows;
                if scroll != RegionScroll::Rotate || !rows.rotate_rows_up_in_page(top, bottom, n) {
                    rows.scroll_rows_up(top, bottom, n);
                }
                self.fill_new_rows(bottom + 1 - n..bottom + 1);
            }
            RegionScroll::Shift => self.shift_rows_up(top, bottom, n),
        }
    }

    /// Sets the margins, and how their region scrolls.
    pub(super) fn set_margins(&mut self, margins: Margins) {
        self.margins = margins;
        self.region_scroll = self.region_scroll_now();
    }

    /// How the region scrolls, of the margins, the size and the screen in
    /// use as they are, which [`Terminal::scroll_region_up`] reads as the
    /// terminal keeps it.
    pub(super) fn region_scroll_now(&self) -> RegionScroll {
        let Margins { top, bottom, .. } = self.margins;
        let full_width = self.margins.is_full_width(self.cols);
        let (inside, outside) = (bottom - top + 1, self.rows - (bottom - top + 1));
        if outside == 0 && full_width {
            RegionScroll::Screen
        } else if !self.alternate_active && full_width && top == 0 {
            // The primary screen keeps the rows that leave a region from its
            // first row in the scrollback, whatever the rows below, as xterm
            // does, so that the output of a program of a status line or a
            // progress bar at the bottom can be scrolled back to.
            RegionScroll::Below
        } else if self.alternate_active && full_width && outside < inside {
            if outside <= FEW_OUTSIDE && top == 0 {
                RegionScroll::Below
            } else if outside <= FEW_OUTSIDE {
                RegionScroll::Outside
            } else {
                RegionScroll::Rotate
            }
        } else {
            RegionScroll::Shift
        }
    }

    /// Scrolls the scroll region down `n` rows.
    pub(super) fn scroll_region_down(&mut self, n: u16) {
        self.shift_rows_down(self.margins.top, self.margins.bottom, n);
    }

    /// REP: prints the last character printed `n` more times. Printable
    /// ASCII goes as a run of text does, a stretch of a row at a time.
    pub(super) fn repeat(&mut self, n: u16) {
        let Some(c) = self.last_printed else {
            return;
        };
        if (' '..='~').contains(&c) {
            let run = [c as u8; 256];
            let mut left = usize::from(n);
            while left > 0 {
                let part = left.min(run.len());
                self.print_ascii_run(&run[..part]);
                left -= part;
            }
        } else {
            for _ in 0..n {
                self.print_translated(c);
            }
        }
    }

    /// Moves the rows from `top` to `bottom` down `n` rows, between the
    /// left and right margins: those that pass `bottom` are dropped, and
    /// erased rows come in at `top`.
    fn shift_rows_down(&mut self, top: u16, bottom: u16, n: u16) {
        let n = n.min(bottom - top + 1);
        if self.margins.is_full_width(self.cols) {
            self.screen_mut().rows.shift_rows_down(top, bottom, n);
            self.fill_new_rows(top..top + n);
        } else {
            for y in (top..bottom + 1 - n).rev() {
                self.move_within_margins(y, y + n);
            }
            for y in top..top + n {
                self.blank_within_margins(y);
            }
        }
    }

    /// Moves the rows from `top` to `bottom` up `n` rows, between the left
    /// and right margins: those that pass `top` are dropped, and erased
    /// rows come in at `bottom`.
    fn shift_rows_up(&mut self, top: u16, bottom: u16, n: u16) {
        let n = n.min(bottom - top + 1);
        if self.margins.is_full_width(self.cols) {
            self.screen_mut().rows.shift_rows_up(top, bottom, n);
            self.fill_new_rows(bottom + 1 - n..bottom + 1);
        } else {
            for y in top + n..=bottom {
                self.move_within_margins(y, y - n);
            }
            for y in bottom + 1 - n..=bottom {
                self.blank_within_margins(y);
            }
        }
    }

    /// Gives the rows of `rows`, which came in new and empty, the
    /// background color of erased cells, if there is one.
    fn fill_new_rows(&mut self, rows: Range<u16>) {
        if self.blank() != Cell::EMPTY {
            for y in rows {
                self.blank_row(y);
            }
        }
    }

    /// Moves row `from` into row `to`: whole, with its metadata, when the
    /// margins span the screen, or the cells between them only.
    fn move_within_margins(&mut self, from: u16, to: u16) {
        let (full, columns) = (
            self.margins.is_full_width(self.cols),
            self.margins.columns(),
        );
        let rows = &mut self.screen_mut().rows;
        if full {
            rows.move_row(from, to);
        } else {
            rows.move_cells(from, to, columns);
        }
    }

    /// Erases row `y` as a new row, when the margins span the screen, or
    /// the cells between them only.
    fn blank_within_margins(&mut self, y: u16) {
        if self.margins.is_full_width(self.cols) {
            self.blank_row(y);
        } else {
            let (blank, columns) = (self.blank(), self.margins.columns());
            let (page, row) = self.screen_mut().rows.screen_row_mut(y);
            page.erase(row, columns, blank, false);
        }
    }

    /// Makes row `y` a new row, erased: no cells but erased ones, and no
    /// wrap.
    fn blank_row(&mut self, y: u16) {
        let (blank, cols) = (self.blank(), self.cols);
        let (page, row) = self.screen_mut().rows.screen_row_mut(y);
        page.clear_row(row);
        if blank != Cell::EMPTY {
            page.erase(row, 0..cols, blank, false);
        }
    }

    /// Ends the cluster and the pending wrap before editing the cursor's
    /// row, and returns the cursor.
    fn editing(&mut self) -> Cursor {
        self.moved();
        self.screen_mut().cursor.pending_wrap = false;
        self.cursor()
    }

    /// The cursor's row, if the cursor is within the scroll region, after
    /// ending the cluster and the pending wrap.
    fn row_in_region(&mut self) -> Option<u16> {
        let Cursor { x, y, .. } = self.editing();
        let margins = self.margins;
        ((margins.top..=margins.bottom).contains(&y) && margins.has_column(x)).then_some(y)
    }

    /// Puts the cursor at the left margin of its row.
    fn move_to_left_margin(&mut self) {
        let left = self.margins.left;
        self.screen_mut().cursor.x = left;
    }
}
