//! The ends of the lines that line feeds end, which a terminal notes while
//! an embedder asks, as a pane's triggers match each line of output as it
//! ends. A line ends as LF, VT, FF, IND or NEL leaves its last row, never
//! as the text wraps on.
//!
//! While it notes them, the terminal keeps the text of the cursor's line
//! as printing writes it, a byte a cell, of a line that starts on a row
//! that the whole screen's scroll left blank, as output that streams at
//! the screen's bottom does, and that printable ASCII alone writes, of carriage returns,
//! backspaces and tabs within it, and of the pen's changes: such a line's
//! end is noted of its text, which the embedder matches with no read of
//! the cells. Any other line, as one that a cursor's move, an erase or a
//! character beyond ASCII touched, is noted of a pin of its last row's
//! first cell, which keeps its row as the screen scrolls it, a scroll
//! region too, or a clear moves it, and goes with it as the row goes,
//! for the embedder to read of its cells.

use super::Terminal;
use super::selection::CellPin;

/// The most ends of rows, of the lines that printing did not write whole,
/// that the terminal keeps noted between two takes, past which the next go
/// unnoted: each holds a pin of the rows, which a flood of them would take.
pub const MOST_LINE_ENDS: usize = 4096;

/// The most ends of lines of their texts that the terminal keeps noted
/// between two takes, past which the next go unnoted: a slice of output of
/// 64 KiB, of a line feed a byte at most, notes them all.
pub const MOST_TEXT_ENDS: usize = 65_536;

/// The most bytes of the texts of the lines' ends that the terminal keeps
/// noted between two takes, past which the next go unnoted.
pub const MOST_TEXT_BYTES: usize = 1 << 20;

/// The most cells of a line's text that the terminal keeps, as an
/// embedder's matches of a line look at its first 4096 characters.
pub const MOST_LINE_TEXT: usize = 4096;

/// A line's end, as [`Terminal::take_line_ends`] gives it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineEnd {
    /// A line whose text printing wrote whole, a byte a cell, its rows
    /// wrapping at the screen's width: its text, of the take's texts, its
    /// first row's number of its screen's rows' epoch, and that width.
    Text {
        /// Where its text is in [`LineEnds::text`].
        text: std::ops::Range<usize>,
        /// Whether it is of the alternate screen.
        alternate: bool,
        /// The epoch of its first row's number.
        epoch: u64,
        /// Its first row's number.
        first: i64,
        /// The screen's width, at which its rows wrap.
        cols: u16,
    },
    /// A line to read of its cells: its screen, the alternate one or not,
    /// and the index of its last row in that screen's list, as the rows
    /// are at the take.
    Row {
        /// Whether it is of the alternate screen.
        alternate: bool,
        /// The index of its last row.
        index: usize,
    },
}

/// The ends of the lines noted since the last take, in their order, and
/// the texts of those noted of their text, one after the other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LineEnds {
    /// The ends.
    pub ends: Vec<LineEnd>,
    /// The texts of the ends of [`LineEnd::Text`].
    pub text: Vec<u8>,
}

/// An end that the terminal noted.
#[derive(Debug)]
pub(super) enum Noted {
    /// Of the line's text, in the noted texts.
    Text {
        text: std::ops::Range<usize>,
        alternate: bool,
        epoch: u64,
        first: i64,
        cols: u16,
    },
    /// Of a pin of the line's last row.
    Row(CellPin),
}

/// The text of the cursor's line as printing writes it: its bytes, a byte
/// a cell from its first row's first column; how many rows it took so far;
/// and whether it holds the line whole.
#[derive(Debug, Default)]
pub(super) struct LineText {
    bytes: Vec<u8>,
    rows: u32,
    holds: bool,
}

impl Terminal {
    unstable! {
    /// Notes the ends of the lines that line feeds end from now, if `on`,
    /// which [`Terminal::take_line_ends`] gives; or notes no more, the
    /// notes kept let go. RIS keeps it.
    pub fn set_noting_line_ends(&mut self, on: bool) {
        if !on {
            for noted in std::mem::take(&mut self.line_ends) {
                if let Noted::Row(pin) = noted {
                    self.unpin_cell(&pin);
                }
            }
            self.line_ends_text = Vec::new();
            self.line_end_rows = 0;
            self.line_text = LineText::default();
        }
        self.noting_line_ends = on;
    }
    }

    unstable! {
    /// Whether it notes the ends of the lines.
    pub fn notes_line_ends(&self) -> bool {
        self.noting_line_ends
    }
    }

    /// Notes that the line of the cursor's row ends there, as a line feed
    /// leaves it, while an embedder asks: of its text, if the terminal
    /// holds it whole, or else of a pin of its last row.
    pub(super) fn note_line_end(&mut self) {
        // The alternate screen's lines are a full-screen program's, which
        // draws them as it likes, a pager's page or an editor's moves of
        // the cursor: the triggers take the shell's output alone.
        if !self.noting_line_ends || self.alternate_active {
            return;
        }
        let rows = &self.screen().rows;
        let (index, epoch) = (
            rows.scrollback_rows() + usize::from(self.cursor().y),
            rows.epoch(),
        );
        if self.line_text.holds {
            // A line longer than the list keeps, whose first row left it,
            // is noted of none: of the row that the list starts at, its
            // matches would land in its middle.
            let back = (self.line_text.rows.max(1) - 1) as usize;
            let Some(first) = index.checked_sub(back) else {
                return;
            };
            let bytes = &self.line_text.bytes;
            let len = bytes
                .iter()
                .rposition(|&byte| byte != b' ')
                .map_or(0, |at| at + 1);
            let start = self.line_ends_text.len();
            if self.line_ends.len() - self.line_end_rows >= MOST_TEXT_ENDS
                || start + len > MOST_TEXT_BYTES
            {
                return;
            }
            self.line_ends_text.extend_from_slice(&bytes[..len]);
            self.line_ends.push(Noted::Text {
                text: start..start + len,
                alternate: self.alternate_active,
                epoch,
                first: self.row_number(first),
                cols: self.cols,
            });
        } else if self.line_end_rows < MOST_LINE_ENDS
            && !wraps_on(rows, index)
            && let Some(pin) = self.pin_cell((0, self.row_number(index)))
        {
            // A row that wraps into the next one ends no line: its line
            // goes on there, as a line feed in the middle of a long line
            // that the cursor came back to leaves it.
            self.line_ends.push(Noted::Row(pin));
            self.line_end_rows += 1;
        }
    }

    unstable! {
    /// The ends of the lines noted since the last take, in their order, and
    /// their texts; a row that went is none. It notes on.
    pub fn take_line_ends(&mut self) -> LineEnds {
        let noted = std::mem::take(&mut self.line_ends);
        let text = std::mem::take(&mut self.line_ends_text);
        self.line_end_rows = 0;
        let mut ends = Vec::with_capacity(noted.len());
        for noted in noted {
            match noted {
                Noted::Text {
                    text,
                    alternate,
                    epoch,
                    first,
                    cols,
                } => ends.push(LineEnd::Text {
                    text,
                    alternate,
                    epoch,
                    first,
                    cols,
                }),
                Noted::Row(pin) => {
                    if let Some((alternate, index)) = self.pin_index_of(&pin) {
                        ends.push(LineEnd::Row { alternate, index });
                    }
                    self.unpin_cell(&pin);
                }
            }
        }
        LineEnds { ends, text }
    }
    }

    /// Lets go of the cursor's line's text, as something other than the
    /// printing of ASCII moved the cursor or changed the cells: its end is
    /// noted of its last row, to read.
    #[inline]
    pub(super) fn leave_line_text(&mut self) {
        self.line_text.holds = false;
    }

    /// Whether the terminal holds the cursor's line's text whole.
    #[inline]
    pub(super) fn holds_line_text(&self) -> bool {
        self.line_text.holds
    }

    /// Starts the text of the line that the cursor's row starts, after a
    /// line feed: whole of a row that a scroll left blank, `fresh`, while
    /// the terminal notes the lines' ends.
    pub(super) fn begin_line_text(&mut self, fresh: bool) {
        let text = &mut self.line_text;
        text.bytes.clear();
        text.rows = 1;
        text.holds = self.noting_line_ends && fresh;
    }

    /// Goes on with the line's text on the next row, as the text wraps
    /// into a row that a scroll left blank.
    pub(super) fn go_on_line_text(&mut self) {
        self.line_text.rows = self.line_text.rows.saturating_add(1);
        self.line_text.holds = true;
    }

    /// Writes `text`, printable ASCII that printing wrote at column `x` of
    /// the cursor's row, into the line's text, if the terminal holds it, of
    /// its first [`MOST_LINE_TEXT`] cells; one of margins left or right
    /// lets it go.
    #[inline]
    pub(super) fn write_line_text(&mut self, x: u16, text: &[u8]) {
        if self.line_text.holds {
            self.write_held_line_text(x, text);
        }
    }

    /// [`Terminal::write_line_text`] while the terminal holds the line's
    /// text, which it holds while it notes the lines' ends alone.
    #[inline(never)]
    fn write_held_line_text(&mut self, x: u16, text: &[u8]) {
        if self.margins.left != 0 || self.margins.right != self.cols - 1 {
            self.line_text.holds = false;
            return;
        }
        let line = &mut self.line_text;
        let at = (line.rows - 1) as usize * usize::from(self.cols) + usize::from(x);
        let end = (at + text.len()).min(MOST_LINE_TEXT);
        if at >= end {
            return;
        }
        if line.bytes.len() < end {
            line.bytes.resize(end, b' ');
        }
        line.bytes[at..end].copy_from_slice(&text[..end - at]);
    }
}

/// Whether the row at `index` of `rows` wraps into the next one, its line
/// going on there.
fn wraps_on(rows: &crate::page::PageList, index: usize) -> bool {
    use crate::page::RowFlag;
    let mut from = rows.rows_from(index);
    match (from.next(), from.next()) {
        (Some(row), Some(next)) => {
            row.metadata().has(RowFlag::SoftWrapped) && next.metadata().has(RowFlag::Continuation)
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::{LineEnd, MOST_LINE_ENDS};
    use crate::parser::Parser;
    use crate::terminal::{Options, Terminal};

    fn feed(terminal: &mut Terminal, text: &str) {
        Parser::new().advance(terminal, text.as_bytes());
    }

    /// The text of the line of the rows numbered from `first`, `rows` of
    /// them, read of the cells, its wrapped rows joined.
    fn read(terminal: &Terminal, first: i64, rows: usize) -> String {
        let read = terminal.read_rows(first, rows);
        let text: String = read.iter().map(|row| row.text.as_str()).collect();
        text.trim_end_matches(' ').to_owned()
    }

    /// The ends taken now, each of whether it is of its text, and of its
    /// line's text: its own, or its last row's read of the cells; and that
    /// each text is the cells' as they read now.
    fn ended(terminal: &mut Terminal) -> Vec<(bool, String)> {
        let taken = terminal.take_line_ends();
        taken
            .ends
            .iter()
            .map(|end| match end {
                LineEnd::Text {
                    text, first, cols, ..
                } => {
                    let text = String::from_utf8(taken.text[text.clone()].to_vec()).unwrap();
                    let rows = text.len().div_ceil(usize::from(*cols)).max(1);
                    assert_eq!(text, read(terminal, *first, rows), "the cells of {text:?}");
                    (true, text)
                }
                LineEnd::Row { index, .. } => {
                    let row = terminal.row_number(*index);
                    (false, read(terminal, row, 1))
                }
            })
            .collect()
    }

    /// A terminal of 10 by 3, its screen full, noting the lines' ends: the
    /// lines that the next line feeds end start on rows that a scroll left
    /// blank.
    fn streaming() -> Terminal {
        let mut terminal = Terminal::new(10, 3, Options::default());
        feed(&mut terminal, "1\r\n2\r\n3\r\n");
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, "\r\n");
        let _ = terminal.take_line_ends();
        terminal
    }

    #[test]
    fn a_line_streamed_at_the_bottom_is_noted_of_its_text() {
        let mut terminal = streaming();
        // Colors, a carriage return over it, a backspace, a tab, and a line
        // that wraps into a row that a scroll left blank.
        feed(
            &mut terminal,
            "\x1b[31mred\x1b[0m done\r\nabcdef\rXY\r\nab\x08c\r\na\tb\r\n0123456789abc\r\n",
        );
        assert_eq!(
            ended(&mut terminal),
            [
                (true, "red done".to_owned()),
                (true, "XYcdef".to_owned()),
                (true, "ac".to_owned()),
                (true, "a       b".to_owned()),
                (true, "0123456789abc".to_owned()),
            ]
        );
    }

    #[test]
    fn a_line_that_another_change_touched_is_noted_of_its_row() {
        let mut terminal = streaming();
        // A cursor's move, an erase, a character beyond ASCII, insert mode:
        // each line read of its cells.
        feed(
            &mut terminal,
            "ab\x1b[1Gz\r\nabc\x1b[K\r\ncafé\r\n\x1b[4hins\x1b[4l\r\nplain\r\n",
        );
        assert_eq!(
            ended(&mut terminal),
            [
                (false, "zb".to_owned()),
                (false, "abc".to_owned()),
                (false, "café".to_owned()),
                (false, "ins".to_owned()),
                (true, "plain".to_owned()),
            ]
        );
        // A line that starts on a row of the screen, not one that a scroll
        // left blank, as after a clear, is read too.
        feed(&mut terminal, "\x1b[H\x1b[2Jfirst\r\nsecond\r\n");
        let ends = ended(&mut terminal);
        assert!(ends.iter().all(|(text, _)| !text), "{ends:?}");
    }

    #[test]
    fn a_line_feed_notes_its_line_and_a_wrap_does_not() {
        let mut terminal = Terminal::new(10, 5, Options::default());
        feed(&mut terminal, "before\r\n");
        // Not noting: nothing.
        assert!(terminal.take_line_ends().ends.is_empty());
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, "one\r\n0123456789abc\r\n\x1bDtwo\x1bEthree");
        let texts: Vec<String> = ended(&mut terminal)
            .into_iter()
            .map(|(_, text)| text)
            .collect();
        // The wrapped line's last row; IND of an empty line, NEL; the line
        // not ended yet, none.
        assert_eq!(texts, ["one", "abc", "", "two"]);
        assert!(terminal.take_line_ends().ends.is_empty());
        // Off: noted no more, and the notes go.
        feed(&mut terminal, "\r\n");
        terminal.set_noting_line_ends(false);
        assert!(terminal.take_line_ends().ends.is_empty());
    }

    #[test]
    fn a_line_feed_in_the_middle_of_a_wrapped_line_ends_none() {
        let mut terminal = Terminal::new(10, 5, Options::default());
        // A line over three rows, then the cursor back at the top and line
        // feeds down through it: its first two rows wrap on, and end no
        // line; its last does, of its row.
        feed(&mut terminal, "0123456789abcdefghijKLM");
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, "\x1b[H\n\n\n");
        let ended = ended(&mut terminal);
        assert_eq!(ended, [(false, "KLM".to_owned())]);
    }

    #[test]
    fn a_noted_row_keeps_its_place_through_a_scroll_region_and_a_clear() {
        let mut terminal = Terminal::new(10, 6, Options::default());
        terminal.set_noting_line_ends(true);
        // A region of rows 1 to 4, its lines ended at its bottom, which
        // scroll up within it; a row that leaves it goes with its note.
        feed(&mut terminal, "\x1b[1;4r\x1b[4;1Ha\r\nb\r\nc\r\n");
        let texts: Vec<String> = ended(&mut terminal)
            .into_iter()
            .map(|(_, text)| text)
            .collect();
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
    fn the_alternate_screen_s_lines_are_not_noted_and_a_reset_keeps_noting() {
        let mut terminal = Terminal::new(10, 5, Options::default());
        terminal.set_noting_line_ends(true);
        // A full-screen program's lines, of the alternate screen: none.
        feed(&mut terminal, "main\r\n\x1b[?1049halt\r\npage\r\n");
        let screens: Vec<bool> = terminal
            .take_line_ends()
            .ends
            .iter()
            .map(|end| match end {
                LineEnd::Text { alternate, .. } | LineEnd::Row { alternate, .. } => *alternate,
            })
            .collect();
        assert_eq!(screens, [false]);
        feed(&mut terminal, "\x1b[?1049l\x1bc");
        assert!(terminal.notes_line_ends());
        feed(&mut terminal, "again\r\n");
        assert_eq!(terminal.take_line_ends().ends.len(), 1);
    }

    #[test]
    fn a_line_longer_than_the_scrollback_is_noted_of_none() {
        // A scrollback of no bytes keeps the screen's pages alone, fewer
        // rows than a streamed line of 2 000 rows of 200 columns.
        let options = Options {
            scrollback: crate::page::Scrollback {
                limit: 0,
                budget: None,
            },
            ..Options::default()
        };
        let mut terminal = Terminal::new(200, 3, options);
        feed(&mut terminal, "1\r\n2\r\n3\r\n");
        terminal.set_noting_line_ends(true);
        feed(&mut terminal, "\r\n");
        let _ = terminal.take_line_ends();
        feed(&mut terminal, &format!("{}\r\n", "x".repeat(200 * 2000)));
        let total = terminal.screen_rows().total_rows();
        assert!(total < 2000, "{total}");
        assert!(terminal.take_line_ends().ends.is_empty());
        // The next line, noted of its text.
        feed(&mut terminal, "after\r\n");
        assert_eq!(ended(&mut terminal), [(true, "after".to_owned())]);
    }

    #[test]
    fn a_burst_notes_its_lines_of_texts_all_and_its_rows_first_ends_alone() {
        // A slice of output of short lines, as `seq`'s, 8 192 of 8 bytes:
        // each noted of its text.
        let mut terminal = streaming();
        let lines = 8192;
        feed(
            &mut terminal,
            &"1234567\n".repeat(lines).replace('\n', "\r\n"),
        );
        let taken = terminal.take_line_ends();
        assert_eq!(taken.ends.len(), lines);
        assert!(
            taken
                .ends
                .iter()
                .all(|end| matches!(end, LineEnd::Text { .. }))
        );
        assert_eq!(taken.text.len(), lines * 7);
        // Lines that a cursor's move touched, of their rows: the first
        // ends alone, as each holds a pin.
        feed(&mut terminal, &"y\x1b[1D\r\n".repeat(MOST_LINE_ENDS + 10));
        let taken = terminal.take_line_ends();
        assert_eq!(taken.ends.len(), MOST_LINE_ENDS);
        assert!(
            taken
                .ends
                .iter()
                .all(|end| matches!(end, LineEnd::Row { .. }))
        );
    }
}
