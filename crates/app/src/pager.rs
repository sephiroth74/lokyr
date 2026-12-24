//! A list longer than the screen, shown a screen at a time in the terminal
//! that runs a command, as `more` shows a file: at each screen's end a line
//! tells how far it is, and waits for a key.

use std::io::{self, Write};

/// The keys of whoever reads the list.
pub(crate) trait Keys {
    /// The next byte typed, waited for; none at the input's end.
    fn next(&mut self) -> Option<u8>;

    /// The next byte of those typed already; none of none.
    fn waiting(&mut self) -> Option<u8>;
}

impl Keys for lokyr_pty::Keys {
    fn next(&mut self) -> Option<u8> {
        Iterator::next(self)
    }

    fn waiting(&mut self) -> Option<u8> {
        self.waiting()
    }
}

/// How a list goes on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Go {
    /// Its next part shows.
    On,
    /// It ends here, as a key asked.
    Stop,
    /// It ends here, as ⌃C interrupted it.
    Interrupted,
}

/// What a key asks at a screen's end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Asked {
    /// Another screen.
    Screen,
    /// One more part.
    One,
    /// All the rest.
    All,
    /// The end.
    End(Go),
}

/// The pauses of a list, of the keys `K`.
pub(crate) struct Pager<K, S> {
    keys: K,
    /// The terminal's columns and rows, as they are now.
    size: S,
    /// The rows that the screen still has room for, over the line that
    /// waits; none once all the rest was asked.
    left: Option<u16>,
    /// Whether a part has shown.
    begun: bool,
}

impl<K: Keys, S: Fn() -> (u16, u16)> Pager<K, S> {
    pub(crate) fn new(keys: K, size: S) -> Self {
        let left = Some(size().1.saturating_sub(1));
        Self {
            keys,
            size,
            left,
            begun: false,
        }
    }

    /// Makes room for the list's next part, of `rows` rows, the cursor at a
    /// row's start: waits for a key where the screen has none for it whole,
    /// on a line of `out` that tells how many parts of `all` have `shown`,
    /// and which goes with the key. A part taller than the screen shows
    /// anyway.
    pub(crate) fn turn(
        &mut self,
        rows: u16,
        (shown, all): (usize, usize),
        out: &mut dyn Write,
    ) -> io::Result<Go> {
        let Some(left) = self.left else {
            // A key ends all the rest too, however long.
            while let Some(byte) = self.keys.waiting() {
                if let Some(Asked::End(end)) = self.asked(byte) {
                    return Ok(end);
                }
            }
            return Ok(Go::On);
        };
        if left >= rows || !self.begun {
            self.begun = true;
            self.left = Some(left.saturating_sub(rows));
            return Ok(Go::On);
        }
        let line = format!(
            "{shown} of {all}  Space: next screen, Return: one more, a: all the rest, q: stop"
        );
        // Of a row, which leaves its last column free, as text that fills
        // it moves some terminals to the next.
        let columns = usize::from((self.size)().0).saturating_sub(1);
        let line: String = line.chars().take(columns).collect();
        write!(out, "\x1b[7m{line}\x1b[m")?;
        out.flush()?;
        let asked = loop {
            let Some(byte) = self.keys.next() else {
                break Asked::End(Go::Stop);
            };
            if let Some(asked) = self.asked(byte) {
                break asked;
            }
        };
        write!(out, "\r\x1b[K")?;
        self.left = match asked {
            Asked::Screen => Some((self.size)().1.saturating_sub(1).saturating_sub(rows)),
            Asked::One => Some(0),
            Asked::All => None,
            Asked::End(end) => return Ok(end),
        };
        Ok(Go::On)
    }

    /// What the key that begins with `byte` asks; nothing of any other.
    fn asked(&mut self, byte: u8) -> Option<Asked> {
        match byte {
            b' ' => Some(Asked::Screen),
            b'\r' | b'\n' => Some(Asked::One),
            b'a' | b'A' => Some(Asked::All),
            // ⌃D, the input's end, as its key gives it.
            b'q' | b'Q' | 0x04 => Some(Asked::End(Go::Stop)),
            lokyr_pty::INTERRUPT => Some(Asked::End(Go::Interrupted)),
            0x1b => self.sequence(),
            _ => None,
        }
    }

    /// What the key of an escape sequence asks, its bytes typed together:
    /// the down arrow one more part, Page Down another screen, and Escape,
    /// alone, the end.
    fn sequence(&mut self) -> Option<Asked> {
        let kind = match self.keys.waiting() {
            None => return Some(Asked::End(Go::Stop)),
            Some(kind @ (b'[' | b'O')) => kind,
            // A key with Option.
            Some(_) => return None,
        };
        let mut body = vec![kind];
        while let Some(byte) = self.keys.waiting() {
            body.push(byte);
            if (0x40..=0x7e).contains(&byte) {
                break;
            }
        }
        match &body[..] {
            b"[B" | b"OB" => Some(Asked::One),
            b"[6~" => Some(Asked::Screen),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::VecDeque;

    use lokyr_vt_core::parser::Parser;
    use lokyr_vt_core::terminal::{Options, Terminal};

    use super::*;

    /// Keys typed one after another, each of its bytes: `next` takes the
    /// next key's first, and `waiting` what is left of the one it took, or
    /// of a key typed `ahead`.
    #[derive(Default)]
    struct Typed {
        keys: VecDeque<&'static [u8]>,
        ahead: VecDeque<u8>,
    }

    impl Keys for &mut Typed {
        fn next(&mut self) -> Option<u8> {
            assert!(self.ahead.is_empty(), "{:?} not read", self.ahead);
            self.ahead.extend(self.keys.pop_front()?);
            self.ahead.pop_front()
        }

        fn waiting(&mut self) -> Option<u8> {
            self.ahead.pop_front()
        }
    }

    /// A terminal of 41 columns and 6 rows.
    const SIZE: (u16, u16) = (41, 6);

    /// What a list of `count` parts, each of two rows, shows with `keys`:
    /// the terminal's rows as each part, and the end, found them, and how
    /// the list went.
    fn list(count: usize, keys: &[&'static [u8]]) -> (Vec<Vec<String>>, Go) {
        let mut typed = Typed {
            keys: keys.iter().copied().collect(),
            ..Typed::default()
        };
        let mut pager = Pager::new(&mut typed, || SIZE);
        let mut terminal = Terminal::new(SIZE.0, SIZE.1, Options::default());
        let mut parser = Parser::new();
        let mut screens = Vec::new();
        let mut go = Go::On;
        for part in 0..count {
            let mut out = Vec::new();
            go = pager.turn(2, (part, count), &mut out).unwrap();
            // The line that waits, before the key takes it away.
            let text = String::from_utf8(out).unwrap();
            if let Some(line) = text.strip_suffix("\r\x1b[K") {
                parser.advance(&mut terminal, line.as_bytes());
                screens.push(rows(&terminal));
                parser.advance(&mut terminal, b"\r\x1b[K");
            } else {
                assert_eq!(text, "");
            }
            if go != Go::On {
                break;
            }
            let part = format!("part {part}\r\n  text\r\n");
            parser.advance(&mut terminal, part.as_bytes());
        }
        screens.push(rows(&terminal));
        assert!(typed.keys.is_empty() && typed.ahead.is_empty());
        (screens, go)
    }

    fn rows(terminal: &Terminal) -> Vec<String> {
        (0..SIZE.1)
            .map(|y| terminal.row_text(y).trim_end().to_owned())
            .collect()
    }

    #[test]
    fn a_list_stops_at_each_screen_s_end_until_a_key() {
        // Two parts a screen: a row is left, too few for a third, and the
        // line that waits comes right under them.
        let (screens, go) = list(5, &[b" ", b" "]);
        assert_eq!(go, Go::On);
        assert_eq!(screens.len(), 3);
        assert_eq!(
            screens[0],
            [
                "part 0",
                "  text",
                "part 1",
                "  text",
                "2 of 5  Space: next screen, Return: one",
                ""
            ]
        );
        // The next screen begins on its row, and takes as many.
        assert_eq!(
            screens[1],
            [
                "  text",
                "part 2",
                "  text",
                "part 3",
                "  text",
                "4 of 5  Space: next screen, Return: one"
            ]
        );
        assert_eq!(
            screens[2],
            ["  text", "part 3", "  text", "part 4", "  text", ""]
        );
    }

    #[test]
    fn a_list_goes_on_by_a_part_by_a_screen_or_to_its_end() {
        let pauses = |keys: &[&'static [u8]]| {
            let (screens, go) = list(9, keys);
            assert_eq!(go, Go::On);
            screens.len() - 1
        };
        // Of four and a half screens: a pause before the third part, and
        // then after two parts, after one, or none.
        assert_eq!(pauses(&[b" ", b" ", b" ", b" "]), 4);
        assert_eq!(pauses(&[b"\x1b[6~", b"\x1b[6~", b" ", b" "]), 4);
        assert_eq!(
            pauses(&[b"\r", b"\n", b"\x1b[B", b"\x1bOB", b"\r", b"\r", b"\r"]),
            7
        );
        assert_eq!(pauses(&[b"\r", b" ", b" ", b" "]), 4);
        assert_eq!(pauses(&[b"a"]), 1);
        assert_eq!(pauses(&[b" ", b"A"]), 2);
        // Keys of nothing here are waited past, those of a sequence whole.
        let others: [&[u8]; 6] = [b"x", b"\x1b[A", b"\x1b[1;5B", b"\x1bOP", b"\x1bq", b"a"];
        assert_eq!(pauses(&others), 1);
    }

    #[test]
    fn a_list_ends_where_a_key_ends_it() {
        for (key, end) in [
            (&b"q"[..], Go::Stop),
            (b"Q", Go::Stop),
            (b"\x04", Go::Stop),
            (b"\x1b", Go::Stop),
            (b"\x03", Go::Interrupted),
        ] {
            let (screens, go) = list(9, &[b" ", key]);
            assert_eq!(go, end, "{key:?}");
            // The line that waited is gone, and the cursor's row is free.
            assert_eq!(
                screens.last().unwrap(),
                &["  text", "part 2", "  text", "part 3", "  text", ""]
            );
        }
        // So does the input's end.
        assert_eq!(list(9, &[]).1, Go::Stop);
        assert_eq!(list(2, &[]).1, Go::On);
    }

    #[test]
    fn a_key_ends_all_the_rest_too() {
        for (ahead, end) in [
            (&b""[..], Go::On),
            (b" \r\x1b[Bax", Go::On),
            (b"xq", Go::Stop),
            (b"\x1b[Bq", Go::Stop),
            (b"\x04", Go::Stop),
            (b"\x03", Go::Interrupted),
            (b"\x1b", Go::Stop),
        ] {
            let mut typed = Typed {
                ahead: ahead.iter().copied().collect(),
                ..Typed::default()
            };
            let mut pager = Pager::new(&mut typed, || SIZE);
            pager.left = None;
            let mut out = Vec::new();
            assert_eq!(pager.turn(2, (3, 9), &mut out).unwrap(), end, "{ahead:?}");
            assert!(out.is_empty());
            assert!(typed.ahead.is_empty(), "{ahead:?}");
        }
    }

    #[test]
    fn a_part_taller_than_the_screen_shows_and_the_window_s_new_size_counts() {
        let mut typed = Typed {
            keys: [&b" "[..], b" "].into(),
            ..Typed::default()
        };
        let rows = std::cell::Cell::new(3);
        let mut pager = Pager::new(&mut typed, || (20, rows.get()));
        let mut paused = |rows| {
            let mut out = Vec::new();
            assert_eq!(pager.turn(rows, (0, 9), &mut out).unwrap(), Go::On);
            !out.is_empty()
        };
        assert!(!paused(5));
        assert!(paused(5));
        // A window made larger takes more at the next screen.
        rows.set(11);
        assert!(paused(5));
        assert!(!paused(5));
    }
}
