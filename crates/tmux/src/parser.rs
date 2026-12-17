//! The control mode's lines read in order: a command's reply between its
//! `%begin` and its `%end` or `%error`, of the same time, number and flags,
//! every line between them the reply's own, whatever it starts with; and
//! the notifications outside them.

use crate::id::long_number;
use crate::notification::{Malformed, Notification};

/// The words of a reply's `%begin`, `%end` and `%error`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Guard {
    /// The server's time, in seconds since 1970.
    pub time: u64,
    /// The command's number on the server.
    pub number: u64,
    /// 1 of a command that the client sent; 0 of one that it did not, as
    /// the command that started the client.
    pub flags: u64,
}

impl Guard {
    /// Whether the client sent the command.
    pub fn sent(self) -> bool {
        self.flags & 1 == 1
    }
}

/// A command's reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    /// Its guard.
    pub guard: Guard,
    /// Whether it ended in `%error`.
    pub failed: bool,
    /// Its lines, as they came.
    pub lines: Vec<Vec<u8>>,
    /// Whether lines past [`Parser::MOST_REPLY`] were dropped.
    pub cut: bool,
}

/// What a line of the control mode tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A command's whole reply.
    Reply(Reply),
    /// A notification.
    Notification(Notification),
    /// A notification's line that is not of its kind.
    Malformed {
        /// The line.
        line: Vec<u8>,
        /// Why.
        why: Malformed,
    },
    /// A line outside a reply that is not a notification, or a line too
    /// long to keep, empty.
    Stray(Vec<u8>),
}

/// The control mode's lines, read in order.
#[derive(Debug, Default)]
pub struct Parser {
    /// The reply under way.
    open: Option<Open>,
}

#[derive(Debug)]
struct Open {
    guard: Guard,
    lines: Vec<Vec<u8>>,
    bytes: usize,
    cut: bool,
}

impl Parser {
    /// The most bytes of a reply's lines, beyond which they are dropped, as
    /// of a history of hundreds of thousands of rows: each line counts its
    /// bytes and [`Parser::LINE_COST`], so that empty lines are bounded too.
    pub const MOST_REPLY: usize = 64 * 1024 * 1024;

    /// What a line kept costs beyond its bytes: its vector's own and the
    /// least that an allocation of its bytes takes.
    pub const LINE_COST: usize = 2 * std::mem::size_of::<Vec<u8>>();

    /// No reply under way.
    pub fn new() -> Self {
        Self::default()
    }

    /// What `line` tells, of its end taken away, after those before it; a
    /// reply's lines tell nothing until its end.
    pub fn line(&mut self, line: &[u8]) -> Option<Event> {
        if let Some(open) = &mut self.open {
            let end = guard_of(line, b"%end ")
                .map(|guard| (guard, false))
                .or_else(|| guard_of(line, b"%error ").map(|guard| (guard, true)));
            if let Some((guard, failed)) = end.filter(|(guard, _)| *guard == open.guard) {
                let open = self.open.take()?;
                return Some(Event::Reply(Reply {
                    guard,
                    failed,
                    lines: open.lines,
                    cut: open.cut,
                }));
            }
            let cost = line.len() + Self::LINE_COST;
            if open.cut || open.bytes + cost > Self::MOST_REPLY {
                open.cut = true;
            } else {
                open.bytes += cost;
                open.lines.push(line.to_vec());
            }
            return None;
        }
        if let Some(guard) = guard_of(line, b"%begin ") {
            self.open = Some(Open {
                guard,
                lines: Vec::new(),
                bytes: 0,
                cut: false,
            });
            return None;
        }
        if line.first() == Some(&b'%') {
            return Some(match Notification::parse(line) {
                Ok(notification) => Event::Notification(notification),
                Err(why) => Event::Malformed {
                    line: line.to_vec(),
                    why,
                },
            });
        }
        Some(Event::Stray(line.to_vec()))
    }

    /// A line too long to keep: a reply's marks it cut, else a stray line.
    pub fn overlong(&mut self) -> Option<Event> {
        match &mut self.open {
            Some(open) => {
                open.cut = true;
                None
            }
            None => Some(Event::Stray(Vec::new())),
        }
    }

    /// Whether a reply is under way.
    pub fn in_reply(&self) -> bool {
        self.open.is_some()
    }
}

/// The guard of a line of `mark` and three numbers.
fn guard_of(line: &[u8], mark: &[u8]) -> Option<Guard> {
    let words = line.strip_prefix(mark)?;
    let mut words = words.split(|&byte| byte == b' ');
    let time = long_number(words.next()?)?;
    let number = long_number(words.next()?)?;
    let flags = long_number(words.next()?)?;
    if words.next().is_some() {
        return None;
    }
    Some(Guard {
        time,
        number,
        flags,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::PaneId;

    fn events(lines: &[&str]) -> Vec<Event> {
        let mut parser = Parser::new();
        lines
            .iter()
            .filter_map(|line| parser.line(line.as_bytes()))
            .collect()
    }

    fn reply(time: u64, number: u64, flags: u64, failed: bool, lines: &[&str]) -> Event {
        Event::Reply(Reply {
            guard: Guard {
                time,
                number,
                flags,
            },
            failed,
            lines: lines.iter().map(|line| line.as_bytes().to_vec()).collect(),
            cut: false,
        })
    }

    #[test]
    fn a_reply_holds_its_lines_whatever_they_start_with() {
        assert_eq!(
            events(&[
                "%begin 1797164277 328 1",
                "%1 30x30",
                "%begin x",
                "%end 1797164277 328 1"
            ]),
            [reply(1797164277, 328, 1, false, &["%1 30x30", "%begin x"])]
        );
    }

    #[test]
    fn an_error_ends_a_reply_as_failed() {
        assert_eq!(
            events(&[
                "%begin 1797164277 329 1",
                "parse error: unknown command: not-a-command",
                "%error 1797164277 329 1"
            ]),
            [reply(
                1797164277,
                329,
                1,
                true,
                &["parse error: unknown command: not-a-command"]
            )]
        );
    }

    #[test]
    fn only_its_own_guard_ends_a_reply() {
        assert_eq!(
            events(&[
                "%begin 10 5 1",
                "%end 10 4 1",
                "%end 11 5 1",
                "%end 10 5 0",
                "%end 10 5 1 x",
                "%end 10 5 1"
            ]),
            [reply(
                10,
                5,
                1,
                false,
                &["%end 10 4 1", "%end 11 5 1", "%end 10 5 0", "%end 10 5 1 x"]
            )]
        );
    }

    #[test]
    fn notifications_and_stray_lines_come_outside_replies() {
        assert_eq!(
            events(&[
                "%begin 1 314 0",
                "%end 1 314 0",
                "%sessions-changed",
                "%pause %x",
                "hello",
                "%pause %0"
            ]),
            [
                reply(1, 314, 0, false, &[]),
                Event::Notification(Notification::SessionsChanged),
                Event::Malformed {
                    line: b"%pause %x".to_vec(),
                    why: Malformed::Words
                },
                Event::Stray(b"hello".to_vec()),
                Event::Notification(Notification::Pause { pane: PaneId(0) }),
            ]
        );
        assert!(
            !Guard {
                time: 1,
                number: 314,
                flags: 0
            }
            .sent()
        );
        assert!(
            Guard {
                time: 1,
                number: 315,
                flags: 1
            }
            .sent()
        );
    }

    #[test]
    fn a_begin_of_bad_words_is_no_reply() {
        assert_eq!(
            events(&["%begin 1 2", "%begin 1 2 3 4", "%begin a 2 3"]),
            [
                Event::Notification(Notification::Other {
                    name: "begin".into(),
                    rest: b"1 2".to_vec()
                }),
                Event::Notification(Notification::Other {
                    name: "begin".into(),
                    rest: b"1 2 3 4".to_vec()
                }),
                Event::Notification(Notification::Other {
                    name: "begin".into(),
                    rest: b"a 2 3".to_vec()
                }),
            ]
        );
    }

    #[test]
    fn a_reply_past_its_bound_is_cut() {
        let mut parser = Parser::new();
        assert_eq!(parser.line(b"%begin 1 2 1"), None);
        let line = vec![b'x'; Parser::MOST_REPLY / 2 - Parser::LINE_COST];
        assert_eq!(parser.line(&line), None);
        assert_eq!(parser.line(&line), None);
        assert_eq!(parser.line(b"x"), None);
        assert_eq!(parser.line(b"y"), None);
        let Some(Event::Reply(reply)) = parser.line(b"%end 1 2 1") else {
            panic!("a reply");
        };
        assert!(reply.cut);
        assert_eq!(reply.lines.len(), 2);
        assert!(!parser.in_reply());
    }

    #[test]
    fn a_reply_of_empty_lines_is_cut_at_its_bound() {
        let mut parser = Parser::new();
        assert_eq!(parser.line(b"%begin 1 2 1"), None);
        let most = Parser::MOST_REPLY / Parser::LINE_COST;
        for _ in 0..most + 1000 {
            assert_eq!(parser.line(b""), None);
        }
        let Some(Event::Reply(reply)) = parser.line(b"%end 1 2 1") else {
            panic!("a reply");
        };
        assert!(reply.cut);
        assert_eq!(reply.lines.len(), most);
    }

    #[test]
    fn an_overlong_line_cuts_its_reply() {
        let mut parser = Parser::new();
        assert_eq!(parser.overlong(), Some(Event::Stray(Vec::new())));
        parser.line(b"%begin 1 2 1");
        assert_eq!(parser.overlong(), None);
        assert!(matches!(
            parser.line(b"%end 1 2 1"),
            Some(Event::Reply(Reply { cut: true, .. }))
        ));
    }
}
