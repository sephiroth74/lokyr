//! The C0 controls.

use super::{Cursor, Margins, Shift, Terminal};

impl Terminal {
    /// Executes a C0 control. Every one ends the cluster being printed;
    /// those that a terminal has no use for, such as NUL, do nothing else.
    pub(super) fn control(&mut self, byte: u8) {
        self.moved();
        match byte {
            0x07 => self.bells += 1,
            0x08 => self.backspace(),
            0x09 => self.horizontal_tab(),
            // LF, VT and FF all feed a line.
            0x0A..=0x0C => self.line_feed(),
            0x0D => self.carriage_return(),
            0x0E => self.charsets.lock(Shift::G1),
            0x0F => self.charsets.lock(Shift::G0),
            _ => {}
        }
    }

    /// BS: one column to the left, as CUB 1 moves; from the left margin,
    /// which a reverse wrap may take to the row above, the line's text is
    /// read of its cells.
    fn backspace(&mut self) {
        if self.cursor().x <= self.margins.left {
            self.leave_line_text();
        }
        self.cursor_back(1);
    }

    /// HT: to the next tab stop, or to the right margin from within the
    /// margins and to the last column from right of them. At a pending
    /// wrap, with autowrap, mode 41 wraps first.
    pub(super) fn horizontal_tab(&mut self) {
        self.moved();
        if self.tab_wraps && self.autowrap && self.cursor().pending_wrap {
            self.wrap();
        }
        let x = self.cursor().x;
        let last = if x <= self.margins.right {
            self.margins.right
        } else {
            self.cols - 1
        };
        let next = (x + 1..last)
            .find(|&column| self.tab_stops[usize::from(column)])
            .unwrap_or(last);
        // A tab that cannot move leaves a pending wrap pending, as xterm's
        // does, so that the next character wraps.
        if next > x {
            let cursor = &mut self.screen_mut().cursor;
            cursor.x = next;
            cursor.pending_wrap = false;
        }
    }

    /// CR then LF, the end of a line, as [`Terminal::control`] of each
    /// executes them.
    pub(super) fn carriage_return_line_feed(&mut self) {
        self.carriage_return();
        self.line_feed();
    }

    /// LF: one row down, scrolling the scroll region up at its bottom
    /// margin. The column stays, unless LNM makes it a new line.
    fn line_feed(&mut self) {
        self.moved();
        // The shell's note of its token holds for the prompt that follows
        // it alone, which a line feed ends, but of a row that holds
        // nothing, as a prompt's handler prints a blank line between the
        // note and the prompt.
        if self.own_prompt_due {
            let (page, row) = self.screen().rows.screen_row(self.cursor().y);
            self.own_prompt_due = page.extent(row) == 0;
        }
        self.index_ending_line();
        if self.input.newline {
            self.carriage_return();
        }
    }

    /// One row down as a line's end, of LF, IND and NEL, as
    /// [`Terminal::index`] goes: while the terminal notes the lines' ends,
    /// the line's end noted and the next line's text begun, apart, so that
    /// a terminal that notes none, of no trigger, takes one test of it.
    #[inline]
    pub(super) fn index_ending_line(&mut self) {
        if self.noting_line_ends {
            self.index_noting_line();
        } else {
            self.index();
        }
    }

    /// [`Terminal::index_ending_line`] while the terminal notes the lines'
    /// ends.
    #[inline(never)]
    fn index_noting_line(&mut self) {
        self.note_line_end();
        let fresh = self.index_fresh();
        self.begin_line_text(fresh);
    }

    /// [`Terminal::index`], and whether the cursor came to a row that the
    /// scroll of the whole screen's margins left blank: a line feed's and a
    /// wrap's line text goes on there, as the caller carries it, and none
    /// other's. A region's scroll answers false, though one from the
    /// screen's first row moves its rows' numbers with them as the whole
    /// screen's does, so that its lines' ends are noted a row each. While
    /// the terminal notes the lines' ends.
    pub(super) fn index_fresh(&mut self) -> bool {
        self.leave_line_text();
        let scrolls = self.index_moves_on() && self.cursor().y == self.margins.bottom;
        self.index();
        scrolls && self.margins == Margins::screen(self.cols, self.rows)
    }

    /// One row down, scrolling the scroll region up at its bottom margin,
    /// without ending the cluster being printed, as wrapping needs. At the
    /// bottom margin but outside the left and right ones, the cursor stays;
    /// below the region, the last row stops it.
    pub(super) fn index(&mut self) {
        self.screen_mut().cursor.pending_wrap = false;
        if !self.index_moves_on() {
            return;
        }
        if self.cursor().y == self.margins.bottom {
            self.scroll_region_up(1);
        } else {
            self.screen_mut().cursor.y += 1;
        }
    }

    /// Whether [`Terminal::index`] takes the cursor on to another row, down
    /// or by scrolling the region, rather than leaving it where it is.
    pub(super) fn index_moves_on(&self) -> bool {
        let Cursor { x, y, .. } = self.cursor();
        if y == self.margins.bottom {
            self.margins.has_column(x)
        } else {
            y + 1 < self.rows
        }
    }

    /// CR: to the left margin, or to the first column from left of it
    /// outside origin mode.
    pub(super) fn carriage_return(&mut self) {
        self.moved();
        let (left, origin) = (self.margins.left, self.origin);
        let cursor = &mut self.screen_mut().cursor;
        cursor.x = if origin || cursor.x >= left { left } else { 0 };
        cursor.pending_wrap = false;
    }
}
