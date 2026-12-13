//! The control mode's bytes cut into its lines, each of its end taken
//! away: a line feed, and a carriage return before it, as a terminal's
//! line discipline writes one.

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
    pub fn push(&mut self, mut bytes: &[u8], mut each: impl FnMut(Line<'_>)) {
        while let Some(end) = bytes.iter().position(|&byte| byte == b'\n') {
            let (line, rest) = bytes.split_at(end);
            bytes = &rest[1..];
            if self.overlong {
                self.overlong = false;
                self.partial.clear();
                each(Line::Overlong);
            } else if self.partial.is_empty() {
                if line.len() > Self::MOST {
                    each(Line::Overlong);
                } else {
                    each(Line::Whole(trimmed(line)));
                }
            } else {
                self.partial.extend_from_slice(line);
                if self.partial.len() > Self::MOST {
                    each(Line::Overlong);
                } else {
                    each(Line::Whole(trimmed(&self.partial)));
                }
                self.partial.clear();
            }
        }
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
}

/// `line` of a carriage return at its end taken away.
fn trimmed(line: &[u8]) -> &[u8] {
    line.strip_suffix(b"\r").unwrap_or(line)
}

#[cfg(test)]
mod tests {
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
    fn a_line_cut_across_reads_comes_whole() {
        assert_eq!(
            lines_of(&[b"%out", b"put %0 a", b"b\r", b"\n%e", b"xit\r\n"]),
            [Some(b"%output %0 ab".to_vec()), Some(b"%exit".to_vec())]
        );
    }

    #[test]
    fn a_line_waits_for_its_end() {
        let mut lines = Lines::new();
        let mut count = 0;
        lines.push(b"%exit", |_| count += 1);
        assert_eq!((count, lines.waiting()), (0, 5));
    }

    #[test]
    fn only_one_carriage_return_goes() {
        assert_eq!(lines_of(&[b"a\r\r\n"]), [Some(b"a\r".to_vec())]);
        assert_eq!(lines_of(&[b"\r\n\n"]), [Some(Vec::new()), Some(Vec::new())]);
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
