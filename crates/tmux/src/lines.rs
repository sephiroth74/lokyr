//! The control mode's bytes cut into its lines, each of its end taken
//! away: a line feed, and the carriage returns before it, as a terminal's
//! line discipline writes one before each line feed, a second where the
//! bytes passed through a second terminal's. tmux writes no carriage
//! return of its own at a line's end: a pane's output escapes it, and a
//! captured row holds none.

use std::ops::ControlFlow;

/// The bytes that come from tmux, as they come, cut into lines.
#[derive(Debug, Default)]
pub struct Lines {
    /// The start of a line whose end has not come yet.
    partial: Vec<u8>,
    /// Whether the line under way went past [`Lines::MOST`], so that the
    /// rest of it is dropped until its end.
    overlong: bool,
}

/// A line of the control mode, or the end of one that was too long.
#[derive(Debug, PartialEq, Eq)]
pub enum Line<'a> {
    /// A whole line, of its end taken away.
    Whole(&'a [u8]),
    /// The end of a line longer than [`Lines::MOST`], which was dropped.
    Overlong,
}

impl Lines {
    /// The longest line kept: tmux writes a pane's output in lines of a
    /// read of its pane each, far shorter.
    pub const MOST: usize = 4 * 1024 * 1024;

    /// No line under way.
    pub fn new() -> Self {
        Self::default()
    }

    /// Cuts `bytes`, after those that came before, into lines, giving each
    /// whole one to `each`; the start of the last, if its end has not come,
    /// waits for the next bytes.
    pub fn push(&mut self, bytes: &[u8], mut each: impl FnMut(Line<'_>)) {
        self.push_until(bytes, |line| {
            each(line);
            ControlFlow::Continue(())
        });
    }

    /// Cuts `bytes` into lines as [`Lines::push`] does, until `each` breaks
    /// at a line: how many bytes it took, up to that line's end, the bytes
    /// after it left as they are; all of them of no break.
    pub fn push_until(
        &mut self,
        bytes: &[u8],
        mut each: impl FnMut(Line<'_>) -> ControlFlow<()>,
    ) -> usize {
        let mut rest = bytes;
        while let Some(end) = rest.iter().position(|&byte| byte == b'\n') {
            let (line, after) = rest.split_at(end);
            rest = &after[1..];
            let flow = if self.overlong {
                self.overlong = false;
                self.partial.clear();
                each(Line::Overlong)
            } else if self.partial.is_empty() {
                if line.len() > Self::MOST {
                    each(Line::Overlong)
                } else {
                    each(Line::Whole(trimmed(line)))
                }
            } else {
                self.partial.extend_from_slice(line);
                let flow = if self.partial.len() > Self::MOST {
                    each(Line::Overlong)
                } else {
                    each(Line::Whole(trimmed(&self.partial)))
                };
                self.partial.clear();
                flow
            };
            if flow.is_break() {
                return bytes.len() - rest.len();
            }
        }
        self.keep(rest);
        bytes.len()
    }

    /// Keeps `bytes`, a line's start, for its end to come.
    fn keep(&mut self, bytes: &[u8]) {
        if self.overlong || bytes.is_empty() {
            return;
        }
        if self.partial.len() + bytes.len() > Self::MOST {
            self.overlong = true;
            self.partial = Vec::new();
        } else {
            self.partial.extend_from_slice(bytes);
        }
    }

    /// The bytes of a line whose end has not come yet.
    pub fn waiting(&self) -> usize {
        self.partial.len()
    }

    /// Takes the bytes of a line whose end has not come yet, none of one
    /// too long to keep.
    pub fn take_partial(&mut self) -> Vec<u8> {
        self.overlong = false;
        std::mem::take(&mut self.partial)
    }
}

/// `line` of the carriage returns at its end taken away.
fn trimmed(line: &[u8]) -> &[u8] {
    let end = line
        .iter()
        .rposition(|&byte| byte != b'\r')
        .map_or(0, |last| last + 1);
    &line[..end]
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use super::*;

    fn lines_of(chunks: &[&[u8]]) -> Vec<Option<Vec<u8>>> {
        let mut lines = Lines::new();
        let mut found = Vec::new();
        for chunk in chunks {
            lines.push(chunk, |line| {
                found.push(match line {
                    Line::Whole(line) => Some(line.to_vec()),
                    Line::Overlong => None,
                });
            });
        }
        found
    }

    #[test]
    fn lines_end_at_a_line_feed_of_a_carriage_return_or_none() {
        assert_eq!(
            lines_of(&[b"%sessions-changed\r\n%exit\n"]),
            [Some(b"%sessions-changed".to_vec()), Some(b"%exit".to_vec())]
        );
    }

    #[test]
    fn a_second_terminal_s_carriage_return_is_taken_away_too() {
        assert_eq!(
            lines_of(&[b"%exit\r\r\n\r\n"]),
            [Some(b"%exit".to_vec()), Some(Vec::new())]
        );
    }

    #[test]
    fn a_line_cut_across_reads_comes_whole() {
        assert_eq!(
            lines_of(&[b"%out", b"put %0 a", b"b\r", b"\n%e", b"xit\r\n"]),
            [Some(b"%output %0 ab".to_vec()), Some(b"%exit".to_vec())]
        );
    }

    #[test]
    fn a_break_takes_the_bytes_up_to_its_line_s_end() {
        let mut lines = Lines::new();
        let mut found = Vec::new();
        let taken = lines.push_until(b"%begin 1 2 1\r\n%exit\r\n\x1b\\$ ", |line| {
            found.push(format!("{line:?}"));
            if line == Line::Whole(b"%exit") {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        });
        assert_eq!(taken, 21);
        assert_eq!(found.len(), 2);
        assert_eq!(lines.waiting(), 0, "nothing after the break is kept");
        // A line cut across reads breaks at the read of its end.
        let mut lines = Lines::new();
        let stop = |line: Line<'_>| {
            if line == Line::Whole(b"%exit") {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        };
        assert_eq!(lines.push_until(b"%ex", stop), 3);
        assert_eq!(lines.push_until(b"it\r\nmore", stop), 4);
    }

    #[test]
    fn a_line_s_start_is_taken_back() {
        let mut lines = Lines::new();
        lines.push(b"%output %1 a\r\n$ ", |_| {});
        assert_eq!(lines.take_partial(), b"$ ");
        assert_eq!(lines.waiting(), 0);
    }

    #[test]
    fn a_line_waits_for_its_end() {
        let mut lines = Lines::new();
        let mut count = 0;
        lines.push(b"%exit", |_| count += 1);
        assert_eq!((count, lines.waiting()), (0, 5));
    }

    #[test]
    fn an_overlong_line_is_dropped_and_the_next_one_kept() {
        let long = vec![b'x'; Lines::MOST + 1];
        assert_eq!(
            lines_of(&[&long, b"\n%exit\n"]),
            [None, Some(b"%exit".to_vec())]
        );
        assert_eq!(
            lines_of(&[&long[..10], &long, b"\n%exit\n"]),
            [None, Some(b"%exit".to_vec())]
        );
        let mut whole = long.clone();
        whole.extend_from_slice(b"\n%exit\n");
        assert_eq!(lines_of(&[&whole]), [None, Some(b"%exit".to_vec())]);
        assert_eq!(
            lines_of(&[&long[..Lines::MOST], b"\n"]),
            [Some(long[..Lines::MOST].to_vec())]
        );
    }
}
