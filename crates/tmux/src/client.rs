//! A client of tmux's control mode, of no I/O: the commands it sends, each
//! of a tag of the caller's, and the bytes that tmux writes back, read into
//! the replies of those commands, in the order sent, and the notifications.

use std::collections::VecDeque;
use std::ops::ControlFlow;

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
    /// Whether `%exit` came, after which nothing is tmux's.
    exited: bool,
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
            exited: false,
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
    /// they tell to `each`, up to the line of `%exit`, the control mode's
    /// last: how many bytes it took, the bytes after that line not tmux's,
    /// as the string terminator that ends the control mode; none once
    /// `%exit` came.
    pub fn feed(&mut self, bytes: &[u8], mut each: impl FnMut(Event<T>)) -> usize {
        let Self {
            lines,
            parser,
            waiting,
            exited,
        } = self;
        if *exited {
            return 0;
        }
        lines.push_until(bytes, |line| {
            let event = match line {
                Line::Whole(line) => parser.line(line),
                Line::Overlong => parser.overlong(),
            };
            let Some(event) = event else {
                return ControlFlow::Continue(());
            };
            *exited = matches!(
                event,
                parser::Event::Notification(Notification::Exit { .. })
            );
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
            if *exited {
                ControlFlow::Break(())
            } else {
                ControlFlow::Continue(())
            }
        })
    }

    /// Whether `%exit` came, the control mode's end.
    pub fn exited(&self) -> bool {
        self.exited
    }

    /// Takes the start of a line whose end has not come, which a control
    /// mode that ends of no `%exit`, as its client was killed, leaves: the
    /// terminal's, as a shell's prompt.
    pub fn take_partial(&mut self) -> Vec<u8> {
        self.lines.take_partial()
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

    #[test]
    fn exit_ends_what_the_client_takes() {
        let mut client: Client<()> = Client::new();
        let bytes = b"%sessions-changed\r\n%exit detached\r\n\x1b\\$ ";
        let mut events = Vec::new();
        let taken = client.feed(bytes, |event| events.push(event));
        assert_eq!(&bytes[taken..], b"\x1b\\$ ");
        assert!(matches!(
            &events[..],
            [
                Event::Notification(Notification::SessionsChanged),
                Event::Notification(Notification::Exit { reason: Some(reason) }),
            ] if reason == "detached"
        ));
        assert!(client.exited());
        assert_eq!(client.feed(b"%exit\r\n", |_| panic!("after the exit")), 0);
    }

    #[test]
    fn exit_within_a_reply_is_the_reply_s() {
        let mut client = Client::new();
        client.send(&Command::list_windows(), 1);
        let bytes = b"%begin 1 2 1\r\n%exit\r\n%end 1 2 1\r\n";
        let mut events = Vec::new();
        assert_eq!(client.feed(bytes, |event| events.push(event)), bytes.len());
        assert!(!client.exited());
        assert!(
            matches!(&events[..], [Event::Reply { tag: 1, reply }] if reply.lines == [b"%exit".to_vec()])
        );
    }

    #[test]
    fn a_line_s_start_is_taken_back_of_a_control_mode_cut_short() {
        let mut client: Client<()> = Client::new();
        client.feed(b"%output %1 a\r\nbash-5.2$ ", |_| {});
        assert_eq!(client.take_partial(), b"bash-5.2$ ");
    }
}
