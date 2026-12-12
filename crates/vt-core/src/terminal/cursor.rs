//! Moving the cursor, and the tab stops.
//!
//! The relative moves stop at the margins when they start within them, and
//! at the edges of the screen otherwise; the absolute ones count from the
//! top left of the screen, or of the margins in origin mode, and stay
//! within them. All of them end the cluster being printed, and leave no
//! wrap pending.

use super::{Cursor, MOST_STICKY_ROWS, Margins, Terminal};
use crate::page::RowFlag;

impl Terminal {
    /// CUU: up `n` rows.
    pub(super) fn cursor_up(&mut self, n: u16) {
        let Cursor { x, y, .. } = self.cursor();
        let top = if y >= self.margins.top {
            self.margins.top
        } else {
            0
        };
        self.move_to(x, y.saturating_sub(n).max(top));
    }

    /// CUD: down `n` rows.
    pub(super) fn cursor_down(&mut self, n: u16) {
        let Cursor { x, y, .. } = self.cursor();
        let bottom = if y <= self.margins.bottom {
            self.margins.bottom
        } else {
            self.rows - 1
        };
        self.move_to(x, y.saturating_add(n).min(bottom));
    }

    /// CUF: right `n` columns.
    pub(super) fn cursor_forward(&mut self, n: u16) {
        let Cursor { x, y, .. } = self.cursor();
        let right = if x <= self.margins.right {
            self.margins.right
        } else {
            self.cols - 1
        };
        self.move_to(x.saturating_add(n).min(right), y);
    }

    /// CUB, and BS: left `n` columns.
    ///
    /// With reverse wraparound and autowrap on, a move past the left margin
    /// goes on from the right margin of the row above, as long as that row
    /// wraps into this one, as far as the top margin. With the extended
    /// reverse wraparound, it goes on whether the row above wraps or not,
    /// and from the top margin to the bottom one. A pending wrap takes one
    /// of the moves, as in xterm.
    pub(super) fn cursor_back(&mut self, n: u16) {
        let Cursor {
            mut x,
            mut y,
            pending_wrap,
        } = self.cursor();
        let left = if x >= self.margins.left {
            self.margins.left
        } else {
            0
        };
        let extended = self.reverse_wrap_extended;
        if !((self.reverse_wrap || extended) && self.autowrap) {
            self.move_to(x.saturating_sub(n).max(left), y);
            return;
        }
        let mut count = if pending_wrap { n - 1 } else { n };
        let margins = self.margins;
        loop {
            let step = count.min(x - left);
            x -= step;
            count -= step;
            if count == 0 {
                break;
            }
            if extended && left == margins.left && (margins.top..=margins.bottom).contains(&y) {
                // Within the margins, the rest of the moves goes round them,
                // a turn at a time, to one place.
                (x, y) = self.round_the_margins(y, count);
                break;
            }
            if y <= margins.top {
                break;
            }
            // The row above wraps into this one only when this one is its
            // continuation too: rows that edits moved can keep the flag. The
            // extended mode goes up whatever the rows are.
            if !extended {
                let rows = &self.screen().rows;
                let (above, row_above) = rows.screen_row(y - 1);
                let (page, row) = rows.screen_row(y);
                if !(above.row(row_above).has(RowFlag::SoftWrapped)
                    && page.row(row).has(RowFlag::Continuation))
                {
                    break;
                }
            }
            (x, y) = (margins.right, y - 1);
            count -= 1;
        }
        self.move_to(x, y);
    }

    /// Where `count` moves left from the left margin of row `y`, within the
    /// margins, go with the extended reverse wraparound: each from a row's
    /// left margin to the right margin of the row above, and from the top
    /// margin to the bottom one, round the margins, so that whole turns go
    /// to the same place.
    fn round_the_margins(&self, y: u16, count: u16) -> (u16, u16) {
        let margins = self.margins;
        let width = u32::from(margins.right - margins.left) + 1;
        let turn = width * (u32::from(margins.bottom - margins.top) + 1);
        let from = u32::from(y - margins.top) * width;
        let to = (from + turn - u32::from(count) % turn) % turn;
        // Within the margins, which a u16 holds.
        (
            margins.left + (to % width) as u16,
            margins.top + (to / width) as u16,
        )
    }

    /// Notes the cursor's row as the command that runs has the keys send
    /// it the application's sequences, the cursor keys' (DECCKM) or the
    /// keypad's (DECKPAM, DECNKM), as a program that reads its keys one by
    /// one does, a pager, an editor or a shell's line editor: what it
    /// prints since starts there, until it gives them back.
    pub(super) fn note_taking_keys(&mut self) {
        if self.command_running && !self.alternate_active && self.keys_taken_at.is_none() {
            self.keys_taken_at = Some(self.screen_top() + i64::from(self.screen().cursor.y));
        }
    }

    /// Notes that the program gave the keys back, as both the cursor keys'
    /// and the keypad's modes are the normal ones again.
    pub(super) fn note_keys_given_back(&mut self) {
        if !self.input.cursor_keys_application && !self.input.keypad_application {
            self.keys_taken_at = None;
        }
    }

    /// Whether the program that runs has the keys send it the application's
    /// sequences since a row that is now among the screen's rows that a
    /// sticky header of its block's prompt covers, or above them: `less -X`
    /// prints its page line after line, as a build prints its lines, and
    /// its first lines are what a header would cover; a shell's line editor
    /// takes them at its prompt's row, as a nested shell's after `ssh`,
    /// and gives them back as its command runs, its prompt short of the
    /// screen's top. A build takes no keys.
    pub(super) fn keys_taken_at_top(&self) -> bool {
        self.keys_taken_at
            .is_some_and(|row| row < self.screen_top() + i64::from(MOST_STICKY_ROWS))
    }

    /// Notes that the command that runs drew at the screen's top, as its
    /// program, of a move of its own, put the cursor into the primary
    /// screen's rows that a sticky header of its block's prompt covers:
    /// rows of an earlier block's, as a `clear` comes to, or its own once
    /// its prompt's row left the screen, as a pager comes to. Its own rows
    /// right under its prompt, while the prompt shows, as a progress of a
    /// few lines on a screen just cleared, are not a top that a header
    /// would cover.
    ///
    /// Every cursor move of a program's comes here: most come of no
    /// running command, or of one that drew there already, which three
    /// flags tell before the cursor's row is read.
    #[inline]
    pub(super) fn note_drawing_at_top(&mut self) {
        if self.command_running && !self.drew_at_top && !self.alternate_active {
            self.note_running_command_s_move();
        }
    }

    /// The rest of [`Self::note_drawing_at_top`], of a running command on
    /// the primary screen that has not drawn at its top yet.
    #[inline(never)]
    fn note_running_command_s_move(&mut self) {
        let y = self.screen().cursor.y;
        if y >= MOST_STICKY_ROWS {
            return;
        }
        let top = self.screen_top();
        let running = self.commands.last;
        let own_under_its_prompt = self.command_at(top + i64::from(y)).is_some_and(|command| {
            command.id == running && command.prompt.is_some_and(|(_, row)| row >= top)
        });
        if !own_under_its_prompt {
            self.drew_at_top = true;
        }
    }

    /// CUP and HVP: to row `row` and column `col`, both from 0.
    pub(super) fn goto(&mut self, row: u16, col: u16) {
        let (top, bottom, left, right) = self.bounds();
        self.move_to(
            left.saturating_add(col).min(right),
            top.saturating_add(row).min(bottom),
        );
    }

    /// CHA and HPA: to column `col`, from 0, in the same row.
    pub(super) fn goto_column(&mut self, col: u16) {
        let (_, _, left, right) = self.bounds();
        let y = self.cursor().y;
        self.move_to(left.saturating_add(col).min(right), y);
    }

    /// VPA: to row `row`, from 0, in the same column.
    pub(super) fn goto_row(&mut self, row: u16) {
        let (top, bottom, _, _) = self.bounds();
        let x = self.cursor().x;
        self.move_to(x, top.saturating_add(row).min(bottom));
    }

    /// The top, bottom, left and right that absolute positions count from
    /// and stay within: the margins in origin mode, the screen otherwise.
    fn bounds(&self) -> (u16, u16, u16, u16) {
        if self.origin {
            let margins = self.margins;
            (margins.top, margins.bottom, margins.left, margins.right)
        } else {
            (0, self.rows - 1, 0, self.cols - 1)
        }
    }

    /// Puts the cursor at column `x` of row `y`, which are on the screen.
    fn move_to(&mut self, x: u16, y: u16) {
        self.moved();
        self.screen_mut().cursor = Cursor {
            x,
            y,
            pending_wrap: false,
        };
    }

    /// DECSTBM: makes rows `top` to `bottom`, from 1, the top and bottom
    /// margins; 0 for `bottom` is the last row. A region of fewer than two
    /// rows is ignored. The cursor goes home.
    pub(super) fn set_top_bottom_margins(&mut self, top: u16, bottom: u16) {
        let top = top.max(1) - 1;
        let bottom = match bottom {
            0 => self.rows,
            bottom => bottom.min(self.rows),
        } - 1;
        if top >= bottom {
            return;
        }
        self.set_margins(Margins {
            top,
            bottom,
            ..self.margins
        });
        self.goto(0, 0);
    }

    /// DECSLRM: makes columns `left` to `right`, from 1, the left and right
    /// margins; 0 for `right` is the last column. Margins of fewer than two
    /// columns are ignored. The cursor goes home.
    pub(super) fn set_left_right_margins(&mut self, left: u16, right: u16) {
        let left = left.max(1) - 1;
        let right = match right {
            0 => self.cols,
            right => right.min(self.cols),
        } - 1;
        if left >= right {
            return;
        }
        self.set_margins(Margins {
            left,
            right,
            ..self.margins
        });
        self.goto(0, 0);
    }

    /// CHT: forward `n` tab stops.
    pub(super) fn tab_forward(&mut self, n: u16) {
        for _ in 0..n {
            let x = self.cursor().x;
            self.horizontal_tab();
            if self.cursor().x == x {
                break;
            }
        }
    }

    /// CBT: back `n` tab stops, or, when none is left, to the first
    /// column; as in xterm, the left margin does not stop it, but in origin
    /// mode from within the margins.
    pub(super) fn tab_back(&mut self, n: u16) {
        let Cursor { mut x, y, .. } = self.cursor();
        let first = if self.origin && self.margins.has_column(x) {
            self.margins.left
        } else {
            0
        };
        for _ in 0..n {
            if x <= first {
                break;
            }
            x = (first..x)
                .rev()
                .find(|&column| self.tab_stops[usize::from(column)])
                .unwrap_or(first);
        }
        self.move_to(x, y);
    }

    /// TBC: clears the tab stop at the cursor with 0, and every tab stop
    /// with 3. Other values do nothing.
    pub(super) fn clear_tab_stops(&mut self, which: u16) {
        match which {
            0 => {
                let x = self.cursor().x;
                self.tab_stops[usize::from(x)] = false;
            }
            3 => self.tab_stops.fill(false),
            _ => {}
        }
    }
}
