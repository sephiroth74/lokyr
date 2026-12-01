//! The ends of the lines that line feeds end, which a terminal notes while
//! an embedder asks, as a pane's triggers match each line of output as it
//! ends. A line ends as LF, VT, FF, IND or NEL leaves its last row, never
//! as the text wraps on: the terminal pins that row's first cell, so that
//! the note keeps its row as the screen scrolls it, a scroll region too,
//! or a clear moves it, and goes with it as the row goes.

use super::Terminal;

/// The most ends that the terminal keeps noted between two takes, past
/// which the next go unnoted, as a slice of output of a line of a byte
/// each would note tens of thousands.
pub const MOST_LINE_ENDS: usize = 4096;

impl Terminal {
    /// Notes the ends of the lines that line feeds end from now, if `on`,
    /// which [`Terminal::take_line_ends`] gives; or notes no more, the
    /// notes kept let go. RIS keeps it.
    pub fn set_noting_line_ends(&mut self, on: bool) {
        if !on {
            for pin in std::mem::take(&mut self.line_ends) {
                self.unpin_cell(&pin);
            }
        }
        self.noting_line_ends = on;
    }

    /// Whether it notes the ends of the lines.
    pub fn notes_line_ends(&self) -> bool {
        self.noting_line_ends
    }

    /// Notes that the line of the cursor's row ends there, as a line feed
    /// leaves it, while an embedder asks.
    pub(super) fn note_line_end(&mut self) {
        if !self.noting_line_ends || self.line_ends.len() >= MOST_LINE_ENDS {
            return;
        }
        let rows = &self.screen().rows;
        let index = rows.scrollback_rows() + usize::from(self.cursor().y);
        if let Some(pin) = self.pin_cell((0, self.row_number(index))) {
            self.line_ends.push(pin);
        }
    }

    /// The ends of the lines noted since the last take, in their order,
    /// each of its screen, the alternate one or not, and of the index of
    /// the line's last row in that screen's list, as the rows are now;
    /// none of a row that went. It notes on.
    pub fn take_line_ends(&mut self) -> Vec<(bool, usize)> {
        let pins = std::mem::take(&mut self.line_ends);
        let ends = pins
            .iter()
            .filter_map(|pin| self.pin_index_of(pin))
            .collect();
        for pin in &pins {
            self.unpin_cell(pin);
        }
        ends
    }
}

#[cfg(test)]
mod tests {
    use crate::page::Scrollback;
    use crate::parser::Parser;
    use crate::terminal::{Options, Terminal};

    fn feed(terminal: &mut Terminal, text: &str) {
        Parser::new().advance(terminal, text.as_bytes());
    }

    /// The texts of the rows of the ends taken now, of the active screen.
    fn ended(terminal: &mut Terminal) -> Vec<(bool, String)> {
        let ends = terminal.take_line_ends();
        ends.into_iter()
            .map(|(alternate, index)| {
                let row = terminal.row_number(index);
                let text = terminal
                    .read_rows(row, 1)
                    .into_iter()
                    .next()
                    .map_or_default(|row| row.text);
                (alternate, text)
            })
            .collect()
    }

    #[test]
    fn a_line_feed_notes_its_line_s_last_row_and_a_wrap_does_not() {
        let mut terminal = Terminal::new(10, 5, Options::default());
        feed(&mut terminal, "before\r\n");
        // Not noting: nothing.
        assert!(terminal.take_line_ends().is_empty());
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, "one\r\n0123456789abc\r\n\x1bDtwo\x1bEthree");
        let ends = ended(&mut terminal);
        // The wrapped line's last row, not its first; IND of an empty
        // line, NEL; the line not ended yet, none.
        assert_eq!(
            ends,
            [
                (false, "one".to_owned()),
                (false, "abc".to_owned()),
                (false, String::new()),
                (false, "two".to_owned()),
            ]
        );
        assert!(terminal.take_line_ends().is_empty());
        // Off: noted no more, and the notes go.
        feed(&mut terminal, "\r\n");
        terminal.set_noting_line_ends(false);
        assert!(terminal.take_line_ends().is_empty());
    }

    #[test]
    fn a_noted_row_keeps_its_place_through_a_scroll_region_and_a_clear() {
        let mut terminal = Terminal::new(10, 6, Options::default());
        terminal.set_noting_line_ends(true);
        // A region of rows 1 to 4, its lines ended at its bottom, which
        // scroll up within it; a row that leaves it goes with its note.
        feed(&mut terminal, "\x1b[1;4r\x1b[4;1Ha\r\nb\r\nc\r\n");
        let ends = ended(&mut terminal);
        let texts: Vec<&str> = ends.iter().map(|(_, text)| text.as_str()).collect();
        assert_eq!(texts, ["a", "b", "c"]);
        // A line ended before the prompt goes to the top with it.
        let mut terminal = Terminal::new(10, 6, Options::default());
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, "x\r\ny\r\nz\r\n$ ");
        let _ = terminal.take_line_ends();
        terminal.clear_to_prompt();
        feed(&mut terminal, "ls\r\nafter\r\n");
        let texts: Vec<String> = ended(&mut terminal)
            .into_iter()
            .map(|(_, text)| text)
            .collect();
        assert_eq!(texts, ["$ ls", "after"]);
    }

    #[test]
    fn the_alternate_screen_s_ends_tell_their_screen_and_a_reset_keeps_noting() {
        let mut terminal = Terminal::new(10, 5, Options::default());
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, "main\r\n\x1b[?1049halt\r\n");
        let ends = terminal.take_line_ends();
        let screens: Vec<bool> = ends.iter().map(|&(alternate, _)| alternate).collect();
        assert_eq!(screens, [false, true]);
        feed(&mut terminal, "\x1b[?1049l\x1bc");
        assert!(terminal.notes_line_ends());
        feed(&mut terminal, "again\r\n");
        assert_eq!(terminal.take_line_ends().len(), 1);
    }

    #[test]
    fn a_burst_notes_its_first_ends_alone() {
        let mut terminal = Terminal::new(
            10,
            5,
            Options {
                scrollback: Scrollback::default(),
                ..Options::default()
            },
        );
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, &"y\n".repeat(super::MOST_LINE_ENDS + 10));
        assert_eq!(terminal.take_line_ends().len(), super::MOST_LINE_ENDS);
    }
}
