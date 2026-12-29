//! The prompt that a resize cleared for the shell to draw it again, which
//! the screen goes on showing until the shell draws: a prompt that takes
//! long to draw, as one that asks git for a large repository's state, would
//! otherwise be gone from the screen meanwhile, at each step of a live
//! resize.
//!
//! The shell finds the rows cleared all the same: what shows is gone while
//! the terminal parses its output, and comes back after it while the shell
//! drew nothing there, as one that sets modes first, long before its prompt.

use super::{Semantic, Terminal};
use crate::page::{Cell, Page};

/// The rows of a prompt that a resize cleared, as the shell drew them.
#[derive(Debug)]
pub(super) struct ClearedPrompt {
    /// The rows, of the width that they were drawn at, from the prompt's
    /// first to the last that held anything.
    rows: Page,
    /// The screen's row of the first of them: a negative one is above the
    /// screen, in the scrollback.
    start: i32,
    /// How far the cursor is below it, as a resize begins.
    cursor: i32,
}

impl Terminal {
    /// The first row of the screen that the prompt that a resize cleared
    /// takes, while the shell has not drawn it again.
    pub(super) fn cleared_prompt_start(&self) -> Option<u16> {
        // On the screen, whose rows are a u16, or above it.
        (self.cleared_prompt.as_ref()).map(|prompt| prompt.start.max(0) as u16)
    }

    /// Keeps the screen's rows from `start`, the prompt that a resize is
    /// about to clear, for [`Terminal::show_cleared_prompt`]; unless it
    /// keeps some already, of a resize before, which the shell has not
    /// answered yet: those are whole, where the screen's are cut.
    pub(super) fn keep_prompt(&mut self, start: u16) {
        if self.cleared_prompt.is_none()
            && let Some(rows) = self.screen().rows.copy_of_rows(start)
        {
            self.cleared_prompt = Some(ClearedPrompt {
                rows,
                start: i32::from(start),
                cursor: 0,
            });
        }
        let y = i32::from(self.cursor().y);
        if let Some(prompt) = &mut self.cleared_prompt {
            prompt.cursor = y - prompt.start;
        }
    }

    /// Shows the prompt that a resize cleared, once the screen has its new
    /// size, where it was against the cursor: its rows as they were, cut at
    /// the new width rather than wrapped, so that the cursor's row stays
    /// the one that the shell goes up from.
    pub(super) fn show_cleared_prompt(&mut self) {
        let y = i32::from(self.cursor().y);
        if let Some(mut prompt) = self.cleared_prompt.take() {
            prompt.start = y - prompt.cursor;
            self.draw_cleared_prompt(&prompt);
            self.cleared_prompt = Some(prompt);
        }
    }

    /// Puts the rows of `prompt` on the screen, those that it has room for.
    fn draw_cleared_prompt(&mut self, prompt: &ClearedPrompt) {
        let screen = 0..i32::from(self.rows);
        for row in 0..prompt.rows.len() {
            let y = prompt.start + i32::from(row);
            if screen.contains(&y) {
                let rows = &mut self.screen_mut().rows;
                rows.show_row(y as u16, &prompt.rows, row);
            }
        }
    }

    /// Notes that the embedder moved the prompt `rows` rows up, with the
    /// cursor.
    pub(super) fn moved_prompt_up(&mut self, rows: u16) {
        if let Some(prompt) = &mut self.cleared_prompt {
            prompt.start -= i32::from(rows);
        }
    }

    /// Takes the cleared prompt off the screen, as output comes: its rows
    /// are empty, as the resize left them, for the shell to draw.
    #[cold]
    pub(super) fn hide_cleared_prompt(&mut self) {
        let Some(start) = self.cleared_prompt_start() else {
            return;
        };
        for y in start..self.rows {
            let width = self.cols;
            let (page, row) = self.screen_mut().rows.screen_row_mut(y);
            page.erase(row, 0..width, Cell::EMPTY, false);
        }
    }

    /// Shows the cleared prompt again after output that drew nothing in its
    /// place; or forgets it, as the shell drew it, or went elsewhere: above
    /// it, as one that clears the screen first, to another row by a scroll,
    /// to a command's output or to the alternate screen.
    #[cold]
    pub(super) fn settle_cleared_prompt(&mut self) {
        let Some(prompt) = self.cleared_prompt.take() else {
            return;
        };
        let start = prompt.start.max(0) as u16;
        // The resize started the count of the screen's scrolls anew, any of
        // which takes the cursor's row elsewhere.
        let waits = !self.alternate_active
            && self.zone != Semantic::Output
            && i32::from(self.cursor().y) >= prompt.start
            && self.primary.rows.scrolled() == 0
            && self.primary.rows.are_empty_from(start);
        if waits {
            self.draw_cleared_prompt(&prompt);
            self.cleared_prompt = Some(prompt);
        }
    }
}
