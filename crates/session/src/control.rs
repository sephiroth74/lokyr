//! tmux's control mode in a session's terminal: `tmux -CC` writes
//! `DCS 1000 p`, after which its output is tmux's lines, never the
//! terminal's, until its `%exit` line, whose string terminator the
//! terminal's parser takes again. The I/O thread reads the lines into the
//! events of the client, which wait for the session's owner; the program
//! takes none of the keys, the pastes nor the terminal's replies
//! meanwhile, as tmux reads what comes as its commands, but the commands
//! that the owner sends.

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};

use lokyr_tmux::{Client, Command, Event, Notification};

use crate::queue::Queue;

/// The most events that wait for the session's owner, past which the
/// next panes' output that tmux tells is dropped, as an owner that takes
/// none would let it fill memory; the others are kept, as the replies and
/// the windows' changes that the owner follows.
pub const MOST_CONTROL_EVENTS: usize = 4096;

/// What tmux's control mode tells the session's owner, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlEvent {
    /// The control mode started: the program's output is tmux's.
    Started,
    /// What tmux told: the reply of a command, of the tag that
    /// [`Session::send_tmux`](crate::Session::send_tmux) gave it, a
    /// notification, `%exit` the last.
    Told(Event<u64>),
    /// The control mode ended, of `%exit`, of
    /// [`Session::end_control_mode`](crate::Session::end_control_mode), or
    /// as the output did: the program's output is the terminal's again.
    Ended,
}

/// The control mode's state, which the I/O thread and the owner share.
#[derive(Debug, Default)]
pub(crate) struct Control {
    /// The client of the control mode under way, none outside one.
    client: Mutex<Option<Client<u64>>>,
    /// Whether a control mode is under way, read without the lock.
    open: AtomicBool,
    /// Whether the owner asked the control mode to end, which the I/O
    /// thread does.
    end_asked: AtomicBool,
    /// The next command's tag.
    tags: AtomicU64,
    /// The events that wait for the owner.
    events: Mutex<Vec<ControlEvent>>,
    /// How many of the panes' outputs were dropped, as the events that
    /// waited were [`MOST_CONTROL_EVENTS`].
    dropped: AtomicU64,
}

impl Control {
    /// Whether a control mode is under way.
    pub(crate) fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire)
    }

    /// Starts a control mode, of `queue` held: the I/O thread's, as the
    /// parser found its start.
    pub(crate) fn start(&self, queue: &Queue) {
        *lock(&self.client) = Some(Client::new());
        self.end_asked.store(false, Ordering::Release);
        queue.hold(true);
        self.open.store(true, Ordering::Release);
        self.push(ControlEvent::Started);
    }

    /// Reads `bytes` of the control mode under way, as they came, into its
    /// events: how many it took, those after `%exit`, which ends it, the
    /// terminal's; whether it told something.
    pub(crate) fn feed(&self, bytes: &[u8], queue: &Queue) -> (usize, bool) {
        let mut client = lock(&self.client);
        let Some(reading) = client.as_mut() else {
            return (0, false);
        };
        let mut told = Vec::new();
        let taken = reading.feed(bytes, |event| told.push(event));
        let exited = reading.exited();
        if exited {
            *client = None;
        }
        drop(client);
        let any = !told.is_empty() || exited;
        for event in told {
            self.push(ControlEvent::Told(event));
        }
        if exited {
            self.finish(queue);
        }
        (taken, any)
    }

    /// Ends the control mode under way of no `%exit`, as the owner asked
    /// or the output ended: the start of a line that its end never came
    /// of, which is the terminal's, as a shell's prompt after its client
    /// was killed; none of no control mode.
    pub(crate) fn end(&self, queue: &Queue) -> Option<Vec<u8>> {
        let partial = lock(&self.client).take()?.take_partial();
        self.finish(queue);
        Some(partial)
    }

    /// Whether the owner asked the control mode to end, once.
    pub(crate) fn take_end_asked(&self) -> bool {
        self.end_asked.swap(false, Ordering::AcqRel)
    }

    /// Asks the I/O thread to end the control mode: whether one is under
    /// way.
    pub(crate) fn ask_end(&self) -> bool {
        if !self.is_open() {
            return false;
        }
        self.end_asked.store(true, Ordering::Release);
        true
    }

    /// Sends `command` to tmux through `queue`, of a new tag, which its
    /// reply comes with; none outside a control mode.
    pub(crate) fn send(&self, command: &Command, queue: &Queue) -> Option<u64> {
        let mut client = lock(&self.client);
        let client = client.as_mut()?;
        let tag = self.tags.fetch_add(1, Ordering::Relaxed);
        // Under the client's lock, so that the commands reach tmux in the
        // order of their tags, which their replies come in.
        queue.push_command(client.send(command, tag));
        Some(tag)
    }

    /// The events since the last call, in order.
    pub(crate) fn take_events(&self) -> Vec<ControlEvent> {
        std::mem::take(&mut *lock(&self.events))
    }

    /// How many of the panes' outputs were dropped, as the events that
    /// waited for the owner were too many.
    pub(crate) fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// The control mode's end: the queue takes every write again.
    fn finish(&self, queue: &Queue) {
        self.open.store(false, Ordering::Release);
        self.end_asked.store(false, Ordering::Release);
        queue.hold(false);
        self.push(ControlEvent::Ended);
    }

    /// Keeps `event` for the owner, unless it is a pane's output past
    /// [`MOST_CONTROL_EVENTS`].
    fn push(&self, event: ControlEvent) {
        let mut events = lock(&self.events);
        let output = matches!(
            event,
            ControlEvent::Told(Event::Notification(
                Notification::Output { .. } | Notification::ExtendedOutput { .. }
            ))
        );
        if output && events.len() >= MOST_CONTROL_EVENTS {
            self.dropped.fetch_add(1, Ordering::Relaxed);
            return;
        }
        events.push(event);
    }
}

fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex.lock().unwrap_or_else(PoisonError::into_inner)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_control_mode_holds_the_queue_until_its_exit() {
        let (control, queue) = (Control::default(), Queue::default());
        assert!(!control.is_open());
        assert_eq!(control.send(&Command::detach_client(), &queue), None);
        control.start(&queue);
        assert!(control.is_open());
        queue.push(b"typed".to_vec());
        assert_eq!(control.send(&Command::list_windows(), &queue), Some(0));
        assert_eq!(control.send(&Command::detach_client(), &queue), Some(1));
        let bytes = b"%begin 1 1 1\r\n%end 1 1 1\r\n%exit\r\n\x1b\\$ ";
        let (taken, told) = control.feed(bytes, &queue);
        assert!(told);
        assert_eq!(&bytes[taken..], b"\x1b\\$ ");
        assert!(!control.is_open());
        let events = control.take_events();
        assert_eq!(events.first(), Some(&ControlEvent::Started));
        assert_eq!(events.last(), Some(&ControlEvent::Ended));
        assert!(matches!(
            &events[1],
            ControlEvent::Told(Event::Reply { tag: 0, .. })
        ));
        assert!(matches!(
            &events[2],
            ControlEvent::Told(Event::Notification(Notification::Exit { .. }))
        ));
        // The commands alone went, the queue taking every write again.
        queue.push(b"after".to_vec());
        assert_eq!(queue.next().map(|entry| entry.0), Some(b"list-windows -F '#{window_id} #{window_index} #{window_active} #{window_width} #{window_height} #{window_layout} #{window_name}'\n".to_vec()));
        assert_eq!(
            queue.next().map(|entry| entry.0),
            Some(b"detach-client\n".to_vec())
        );
        assert_eq!(queue.next().map(|entry| entry.0), Some(b"after".to_vec()));
    }

    #[test]
    fn an_end_asked_gives_the_line_s_start_back() {
        let (control, queue) = (Control::default(), Queue::default());
        assert!(!control.ask_end());
        control.start(&queue);
        control.feed(b"%output %1 a\r\nbash$ ", &queue);
        assert!(control.ask_end());
        assert!(control.take_end_asked());
        assert!(!control.take_end_asked(), "once");
        assert_eq!(control.end(&queue), Some(b"bash$ ".to_vec()));
        assert!(!control.is_open());
        assert_eq!(control.end(&queue), None);
        assert_eq!(control.take_events().last(), Some(&ControlEvent::Ended));
    }

    #[test]
    fn output_past_the_bound_is_dropped_and_the_rest_kept() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        let output = b"%output %1 x\r\n".repeat(MOST_CONTROL_EVENTS + 10);
        control.feed(&output, &queue);
        control.feed(b"%window-add @1\r\n", &queue);
        let events = control.take_events();
        assert_eq!(events.len(), MOST_CONTROL_EVENTS + 1);
        assert_eq!(control.dropped(), 11);
        assert!(matches!(
            events.last(),
            Some(ControlEvent::Told(Event::Notification(
                Notification::WindowAdd { .. }
            )))
        ));
    }
}
