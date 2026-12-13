//! A client of tmux's control mode, of no I/O: the commands it sends, each
//! of a tag of the caller's, and the bytes that tmux writes back, read into
//! the replies of those commands, in the order sent, and the notifications.

use std::collections::VecDeque;

use crate::command::Command;
use crate::lines::{Line, Lines};
use crate::notification::{Malformed, Notification};
use crate::parser::{self, Parser, Reply};

/// A client of tmux's control mode.
#[derive(Debug)]
pub struct Client<T> {
    lines: Lines,
    parser: Parser,
    /// The tags of the commands sent whose replies have not come, in the
    /// order sent.
    waiting: VecDeque<T>,
}

/// What tmux's bytes tell the client.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event<T> {
    /// The reply of the command of `tag`.
    Reply {
        /// The command's tag.
        tag: T,
        /// Its reply.
        reply: Reply,
    },
    /// A reply of a command that the client did not send, as the command
    /// that started it, or of none that it waits for.
    Unasked(Reply),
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

impl<T> Default for Client<T> {
    fn default() -> Self {
        Self {
            lines: Lines::new(),
            parser: Parser::new(),
            waiting: VecDeque::new(),
        }
    }
}

impl<T> Client<T> {
    /// A client that has sent nothing.
    pub fn new() -> Self {
        Self::default()
    }

    /// Sends `command`, of `tag`, which its reply comes with: the bytes to
    /// write to tmux.
    pub fn send(&mut self, command: &Command, tag: T) -> Vec<u8> {
        self.waiting.push_back(tag);
        command.bytes()
    }

    /// Reads `bytes`, as tmux wrote them after those before, giving what
    /// they tell to `each`.
    pub fn feed(&mut self, bytes: &[u8], mut each: impl FnMut(Event<T>)) {
        let Self {
            lines,
            parser,
            waiting,
        } = self;
        lines.push(bytes, |line| {
            let event = match line {
                Line::Whole(line) => parser.line(line),
                Line::Overlong => parser.overlong(),
            };
            let Some(event) = event else { return };
            each(match event {
                parser::Event::Reply(reply) => {
                    match reply.guard.sent().then(|| waiting.pop_front()).flatten() {
                        Some(tag) => Event::Reply { tag, reply },
                        None => Event::Unasked(reply),
                    }
                }
                parser::Event::Notification(notification) => Event::Notification(notification),
                parser::Event::Malformed { line, why } => Event::Malformed { line, why },
                parser::Event::Stray(line) => Event::Stray(line),
            });
        });
    }

    /// The commands sent whose replies have not come.
    pub fn waiting(&self) -> usize {
        self.waiting.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::id::PaneId;

    fn fed<T>(client: &mut Client<T>, bytes: &[u8]) -> Vec<Event<T>> {
        let mut events = Vec::new();
        client.feed(bytes, |event| events.push(event));
        events
    }

    #[test]
    fn replies_go_to_their_commands_in_order() {
        let mut client = Client::new();
        assert_eq!(
            client.send(&Command::select_pane(PaneId(1)), "first"),
            b"select-pane -t %1\n"
        );
        client.send(
            &Command::split_window(PaneId(1), crate::Direction::Horizontal),
            "second",
        );
        let events = fed(
            &mut client,
            b"%begin 1 314 0\r\n%end 1 314 0\r\n%begin 1 315 1\r\n%end 1 315 1\r\n%output %1 x\r\n%begin 2 316 1\r\n%2\r\n%end 2 316 1\r\n",
        );
        assert!(matches!(&events[0], Event::Unasked(reply) if !reply.guard.sent()));
        assert!(
            matches!(&events[1], Event::Reply { tag: "first", reply } if reply.lines.is_empty())
        );
        assert!(matches!(
            &events[2],
            Event::Notification(Notification::Output { .. })
        ));
        assert!(
            matches!(&events[3], Event::Reply { tag: "second", reply } if reply.lines == [b"%2".to_vec()])
        );
        assert_eq!(client.waiting(), 0);
    }

    #[test]
    fn a_reply_of_no_command_sent_is_unasked() {
        let mut client: Client<()> = Client::new();
        let events = fed(&mut client, b"%begin 1 2 1\n%end 1 2 1\n");
        assert!(matches!(&events[..], [Event::Unasked(_)]));
    }

    #[test]
    fn a_reply_cut_across_reads_comes_once_whole() {
        let mut client = Client::new();
        client.send(&Command::list_windows(), 7);
        let mut events = Vec::new();
        for byte in b"%begin 1 2 1\r\n@0 0 1 80 24 b25d,80x24,0,0,0 bash\r\n%end 1 2 1\r\n" {
            client.feed(&[*byte], |event| events.push(event));
        }
        assert!(matches!(&events[..], [Event::Reply { tag: 7, reply }] if reply.lines.len() == 1));
    }
}
