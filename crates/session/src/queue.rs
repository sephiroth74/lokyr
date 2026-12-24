//! The bytes on their way to the program, which the writer thread writes.

use std::collections::VecDeque;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// The bytes of the terminal's replies that can wait to be written: past
/// them, the next replies are dropped, so that a program that sends
/// queries and never reads its input cannot grow the queue without end.
pub(crate) const REPLY_BYTES: usize = 1 << 20;

/// The bytes of tmux's commands that can wait to be written: past them, the
/// owner's next commands are refused and a pane's keys wait, so that a tmux
/// that reads not its input cannot grow the queue without end.
pub(crate) const COMMAND_BYTES: usize = 64 << 20;

/// The bytes of what is dropped that wait to be written, past which the
/// next waits for room: few, as the keys typed meanwhile go after them.
pub(crate) const DROP_BYTES: usize = 128 << 10;

/// What a write is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// The owner's keys or a paste.
    Input,
    /// The terminal's replies.
    Reply,
    /// A command of tmux's control mode.
    Command,
    /// What a drag tells the program, and what is dropped.
    Drop,
}

#[derive(Debug, Default)]
struct State {
    /// The writes.
    entries: VecDeque<(Vec<u8>, Kind)>,
    /// The bytes of the drags and the drops among them.
    drops: usize,
    /// The bytes of the commands among them.
    commands: usize,
    /// The bytes of the replies among them, and of the reply that the
    /// writer writes, until it asks for the next entry.
    replies: usize,
    /// The bytes of the reply that the writer writes.
    in_flight: usize,
    closed: bool,
    /// Whether the queue takes commands alone, as tmux's control mode reads
    /// any other write as its commands.
    held: bool,
}

/// A queue of the writes to the program, in order.
#[derive(Debug, Default)]
pub(crate) struct Queue {
    state: Mutex<State>,
    ready: Condvar,
    /// Told as a command or a drop's data is taken, as the queue closes, or
    /// as a drop ends.
    room: Condvar,
}

impl Queue {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Queues `bytes`, keys or a paste, which go to the program after what
    /// is queued, and before what comes after, unless they are empty or the
    /// queue is closed.
    pub(crate) fn push(&self, bytes: Vec<u8>) {
        self.add(bytes, Kind::Input);
    }

    /// Queues `bytes`, the terminal's replies, as [`Queue::push`] does,
    /// unless the replies that wait already take [`REPLY_BYTES`].
    pub(crate) fn push_replies(&self, bytes: Vec<u8>) {
        self.add(bytes, Kind::Reply);
    }

    /// Queues `bytes`, a command of tmux's control mode, as [`Queue::push`]
    /// does, whether the queue is held or not.
    pub(crate) fn push_command(&self, bytes: Vec<u8>) {
        self.add(bytes, Kind::Command);
    }

    /// Queues `bytes`, what a drag tells the program, as [`Queue::push`]
    /// does, whatever waits.
    pub(crate) fn push_drag(&self, bytes: Vec<u8>) {
        self.add(bytes, Kind::Drop);
    }

    /// Queues `bytes`, a drag's place, unless what a drag told before
    /// waits still, as a program that is slow to read needs its last place
    /// alone: whether it did.
    pub(crate) fn push_drag_place(&self, bytes: Vec<u8>) -> bool {
        // The main thread alone tells a drag's places.
        let free = self.state().drops == 0;
        if free {
            self.push_drag(bytes);
        }
        free
    }

    /// Queues `bytes`, of what was dropped, once [`DROP_BYTES`] have room
    /// for them, waiting `most` for it at most, or until `ended`, which
    /// [`Queue::wake_drops`] has it look at: whether it did.
    pub(crate) fn push_dropped(
        &self,
        bytes: Vec<u8>,
        most: Duration,
        ended: impl Fn() -> bool,
    ) -> bool {
        let until = Instant::now() + most;
        let mut state = self.state();
        loop {
            if state.closed || state.held || ended() {
                return false;
            }
            if state.drops == 0 || state.drops + bytes.len() <= DROP_BYTES {
                break;
            }
            let left = until.saturating_duration_since(Instant::now());
            if left.is_zero() {
                return false;
            }
            state = self
                .room
                .wait_timeout(state, left)
                .unwrap_or_else(PoisonError::into_inner)
                .0;
        }
        drop(state);
        // A drop's thread alone queues its data, so that the room is still
        // there.
        self.add(bytes, Kind::Drop);
        true
    }

    /// Has what waits for room for a drop's data look whether it ended.
    pub(crate) fn wake_drops(&self) {
        // Under the lock, so that one about to wait does not miss it.
        let _state = self.state();
        self.room.notify_all();
    }

    /// Whether commands of `bytes` more fit within [`COMMAND_BYTES`].
    pub(crate) fn has_room(&self, bytes: usize) -> bool {
        self.state().commands + bytes <= COMMAND_BYTES
    }

    /// Waits, a tenth of a second at most, for a command to be taken, or
    /// for the queue to close.
    pub(crate) fn wait_for_room(&self) {
        let state = self.state();
        if state.closed {
            return;
        }
        drop(
            self.room
                .wait_timeout(state, std::time::Duration::from_millis(100))
                .unwrap_or_else(PoisonError::into_inner),
        );
    }

    /// Takes commands alone, the keys, the pastes and the replies dropped,
    /// while `held`; what waits already goes.
    pub(crate) fn hold(&self, held: bool) {
        self.state().held = held;
    }

    fn add(&self, bytes: Vec<u8>, kind: Kind) {
        let mut state = self.state();
        if bytes.is_empty()
            || state.closed
            || state.held && kind != Kind::Command
            || kind == Kind::Reply && state.replies >= REPLY_BYTES
        {
            return;
        }
        match kind {
            Kind::Input => {}
            Kind::Reply => state.replies += bytes.len(),
            Kind::Command => state.commands += bytes.len(),
            Kind::Drop => state.drops += bytes.len(),
        }
        state.entries.push_back((bytes, kind));
        self.ready.notify_one();
    }

    /// The bytes of the replies that wait.
    #[cfg(test)]
    pub(crate) fn replies(&self) -> usize {
        self.state().replies
    }

    /// The bytes of every write that waits.
    #[cfg(test)]
    pub(crate) fn waiting(&self) -> usize {
        self.state()
            .entries
            .iter()
            .map(|(bytes, _)| bytes.len())
            .sum()
    }

    /// Drops the writes still queued, takes no more, and stops the writer.
    pub(crate) fn close(&self) {
        let mut state = self.state();
        state.closed = true;
        state.entries.clear();
        state.replies = 0;
        state.commands = 0;
        state.drops = 0;
        state.in_flight = 0;
        self.ready.notify_one();
        self.room.notify_all();
    }

    /// Whether no write waits.
    pub(crate) fn is_empty(&self) -> bool {
        self.state().entries.is_empty()
    }

    /// Whether the queue is closed.
    pub(crate) fn is_closed(&self) -> bool {
        self.state().closed
    }

    /// Waits for the next entry, with whether it is the terminal's own, a
    /// reply or what a drag brings, or for the queue to close; the entry
    /// before, which the writer has written, no longer counts.
    pub(crate) fn next(&self) -> Option<(Vec<u8>, bool)> {
        let mut state = self.state();
        state.replies -= std::mem::take(&mut state.in_flight);
        loop {
            if state.closed {
                return None;
            }
            if let Some((bytes, kind)) = state.entries.pop_front() {
                match kind {
                    Kind::Input => {}
                    Kind::Reply => state.in_flight = bytes.len(),
                    Kind::Command => {
                        state.commands -= bytes.len();
                        self.room.notify_all();
                    }
                    Kind::Drop => {
                        state.drops -= bytes.len();
                        self.room.notify_all();
                    }
                }
                return Some((bytes, matches!(kind, Kind::Reply | Kind::Drop)));
            }
            state = self
                .ready
                .wait(state)
                .unwrap_or_else(PoisonError::into_inner);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_come_in_order_until_the_queue_closes() {
        let queue = Queue::default();
        queue.push(b"a".to_vec());
        queue.push(Vec::new());
        queue.push(b"b".to_vec());
        assert_eq!(queue.next(), Some((b"a".to_vec(), false)));
        assert_eq!(queue.next(), Some((b"b".to_vec(), false)));
        assert!(!queue.is_closed());
        queue.push(b"c".to_vec());
        queue.close();
        assert!(queue.is_closed());
        queue.push(b"d".to_vec());
        assert_eq!(queue.next(), None, "closing drops what is queued");
    }

    #[test]
    fn replies_wait_up_to_a_limit_and_keys_past_it() {
        let queue = Queue::default();
        let reply = vec![b'r'; REPLY_BYTES / 2];
        queue.push_replies(reply.clone());
        queue.push_replies(reply.clone());
        assert_eq!(queue.replies(), REPLY_BYTES);
        // Past the limit, a reply is dropped, but not a key.
        queue.push_replies(b"dropped".to_vec());
        queue.push(b"key".to_vec());
        assert_eq!(queue.replies(), REPLY_BYTES);
        // A reply that the writer writes still counts, until it asks for
        // the next entry, having written it.
        assert_eq!(queue.next(), Some((reply.clone(), true)));
        assert_eq!(queue.replies(), REPLY_BYTES);
        queue.push_replies(b"dropped".to_vec());
        assert_eq!(queue.next(), Some((reply, true)));
        assert_eq!(queue.replies(), REPLY_BYTES / 2);
        queue.push_replies(b"kept".to_vec());
        assert_eq!(queue.next(), Some((b"key".to_vec(), false)));
        assert_eq!(queue.next(), Some((b"kept".to_vec(), true)));
        queue.push(b"last".to_vec());
        assert_eq!(queue.next(), Some((b"last".to_vec(), false)));
        assert_eq!(queue.replies(), 0);
    }

    #[test]
    fn a_held_queue_takes_commands_alone() {
        let queue = Queue::default();
        queue.push(b"before".to_vec());
        queue.hold(true);
        queue.push(b"key".to_vec());
        queue.push_replies(b"reply".to_vec());
        queue.push_command(b"list-windows\n".to_vec());
        queue.hold(false);
        queue.push(b"after".to_vec());
        assert_eq!(queue.next(), Some((b"before".to_vec(), false)));
        assert_eq!(queue.next(), Some((b"list-windows\n".to_vec(), false)));
        assert_eq!(queue.next(), Some((b"after".to_vec(), false)));
        assert_eq!(queue.replies(), 0);
    }

    #[test]
    fn what_is_dropped_waits_for_room_and_a_drag_s_place_for_none_before() {
        let queue = Queue::default();
        assert!(queue.push_drag_place(b"here".to_vec()));
        assert!(!queue.push_drag_place(b"there".to_vec()), "one waits");
        assert_eq!(queue.next(), Some((b"here".to_vec(), true)));
        assert!(queue.push_drag_place(b"there".to_vec()));
        assert_eq!(queue.next(), Some((b"there".to_vec(), true)));
        let now = Duration::ZERO;
        let going = || false;
        // One past the bound goes where nothing waits; the next has none.
        assert!(queue.push_dropped(vec![0; DROP_BYTES + 1], now, going));
        assert!(!queue.push_dropped(vec![1], now, going));
        assert_eq!(
            queue.next().map(|(bytes, _)| bytes.len()),
            Some(DROP_BYTES + 1)
        );
        assert!(queue.push_dropped(vec![0; DROP_BYTES - 1], now, going));
        assert!(queue.push_dropped(vec![1], now, going));
        assert!(!queue.push_dropped(vec![2], now, going));
        // The keys go all the same, after what waits.
        queue.push(b"key".to_vec());
        assert_eq!(queue.waiting(), DROP_BYTES + 3);
        // One that ended, one of a held queue and one of a closed queue go
        // not.
        queue.next();
        queue.next();
        assert!(!queue.push_dropped(vec![2], now, || true));
        queue.hold(true);
        assert!(!queue.push_dropped(vec![2], now, going));
        queue.hold(false);
        assert_eq!(queue.next(), Some((b"key".to_vec(), false)));
        queue.close();
        assert!(!queue.push_dropped(vec![2], now, going));
    }

    #[test]
    fn a_drop_s_data_waits_until_it_is_read_or_the_drop_ends() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let queue = std::sync::Arc::new(Queue::default());
        let ended = std::sync::Arc::new(AtomicBool::new(false));
        let long = Duration::from_secs(60);
        let push = |byte| {
            let (queue, ended) = (queue.clone(), ended.clone());
            std::thread::spawn(move || {
                queue.push_dropped(vec![byte], long, || ended.load(Ordering::SeqCst))
            })
        };
        queue.push_drag(vec![0; DROP_BYTES]);
        let waits = push(1);
        queue.next();
        assert!(waits.join().unwrap());
        assert_eq!(queue.next(), Some((vec![1], true)));
        queue.push_drag(vec![0; DROP_BYTES]);
        let waits = push(2);
        ended.store(true, Ordering::SeqCst);
        queue.wake_drops();
        assert!(!waits.join().unwrap());
        // The queue's end is one too.
        ended.store(false, Ordering::SeqCst);
        let waits = push(3);
        queue.close();
        assert!(!waits.join().unwrap());
    }

    #[test]
    fn a_waiting_writer_wakes_for_an_entry() {
        let queue = std::sync::Arc::new(Queue::default());
        let writer = {
            let queue = std::sync::Arc::clone(&queue);
            std::thread::spawn(move || queue.next())
        };
        std::thread::sleep(std::time::Duration::from_millis(20));
        queue.push(b"a".to_vec());
        assert_eq!(writer.join().unwrap(), Some((b"a".to_vec(), false)));
    }
}
