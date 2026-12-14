//! tmux's control mode in a session's terminal: `tmux -CC` writes
//! `DCS 1000 p`, after which its output is tmux's lines, never the
//! terminal's, until its `%exit` line, whose string terminator the
//! terminal's parser takes again. The I/O thread reads the lines into the
//! events of the client, which wait for the session's owner; the program
//! takes none of the keys, the pastes nor the terminal's replies
//! meanwhile, as tmux reads what comes as its commands, but the commands
//! that the owner sends.
//!
//! What tmux's panes print goes, on the I/O thread, to the source of each
//! pane's own terminal that the owner routed it to, never through the
//! owner's thread: held until the owner routes it, within a bound. The
//! panes' new sizes, as a window's new layout tells them, go there too,
//! between what they printed before and after, as their programs draw
//! again of them.

use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lokyr_tmux::{Client, Command, Event, Layout, Notification, PaneId};

use crate::Source;
use crate::queue::Queue;

/// The most bytes of the panes' output that wait for the owner to route
/// their panes, all of them, past which the next are dropped, as an owner
/// that routes none would let them fill memory.
pub const MOST_HELD_OUTPUT: usize = 4 << 20;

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
    /// How many control modes started, which tells one from the next, set
    /// under the client's lock.
    starts: AtomicU64,
    /// The events that wait for the owner.
    events: Mutex<Vec<ControlEvent>>,
    /// Where the panes' outputs go.
    routes: Mutex<Routes>,
    /// How many of the panes' outputs were dropped, as the output held
    /// for the panes not routed was [`MOST_HELD_OUTPUT`].
    dropped: AtomicU64,
}

/// Where the panes' outputs go: each routed pane's source, which a lock
/// of its own keeps in order as the owner gives it what was held; the
/// output held for the panes not routed yet; and the panes whose
/// terminals went, whose output goes nowhere.
#[derive(Debug, Default)]
struct Routes {
    sources: HashMap<PaneId, Arc<Mutex<Source>>>,
    held: HashMap<PaneId, Vec<u8>>,
    held_bytes: usize,
    gone: HashSet<PaneId>,
}

impl Control {
    /// Whether a control mode is under way.
    pub(crate) fn is_open(&self) -> bool {
        self.open.load(Ordering::Acquire)
    }

    /// Starts a control mode, of `queue` held: the I/O thread's, as the
    /// parser found its start.
    pub(crate) fn start(&self, queue: &Queue) {
        {
            let mut client = lock(&self.client);
            *client = Some(Client::new());
            self.starts.fetch_add(1, Ordering::AcqRel);
        }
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
        let mut any = exited;
        for event in told {
            match event {
                Event::Notification(
                    Notification::Output { pane, data }
                    | Notification::ExtendedOutput { pane, data, .. },
                ) => self.deliver(pane, &data),
                event => {
                    if let Event::Notification(Notification::LayoutChange {
                        layout, visible, ..
                    }) = &event
                    {
                        self.resize(layout, visible.as_ref());
                    }
                    self.push(ControlEvent::Told(event));
                    any = true;
                }
            }
        }
        if exited {
            self.finish(queue);
        }
        (taken, any)
    }

    /// Gives `pane`'s terminal `data`, which tmux told that its program
    /// printed: to its source, or held until the owner routes it, unless
    /// its terminal went.
    fn deliver(&self, pane: PaneId, data: &[u8]) {
        let mut routes = lock(&self.routes);
        if routes.gone.contains(&pane) {
            return;
        }
        let Some(source) = routes.sources.get(&pane).cloned() else {
            if routes.held_bytes + data.len() > MOST_HELD_OUTPUT {
                self.dropped.fetch_add(1, Ordering::Relaxed);
                return;
            }
            routes.held_bytes += data.len();
            routes.held.entry(pane).or_default().extend_from_slice(data);
            return;
        };
        // Its push waits while its terminal is behind, which no other
        // thread waits for under the routes' lock.
        drop(routes);
        if !lock(&source).push(data) {
            // Its terminal went: its next output goes nowhere.
            let mut routes = lock(&self.routes);
            routes.sources.remove(&pane);
            routes.gone.insert(pane);
        }
    }

    /// Gives the routed panes of a window their sizes in `layout`, or in
    /// `visible`, of its zoomed pane, where it holds them, after what they
    /// printed before.
    fn resize(&self, layout: &Layout, visible: Option<&Layout>) {
        let mut sizes: HashMap<PaneId, (u32, u32)> = layout
            .sizes()
            .into_iter()
            .map(|(pane, width, height)| (pane, (width, height)))
            .collect();
        for (pane, width, height) in visible.map_or_default(Layout::sizes) {
            sizes.insert(pane, (width, height));
        }
        let routed: Vec<_> = {
            let routes = lock(&self.routes);
            sizes
                .into_iter()
                .filter_map(|(pane, size)| Some((routes.sources.get(&pane)?.clone(), size)))
                .collect()
        };
        let cells = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
        // Each push may wait while its terminal is behind, which no other
        // thread waits for under the routes' lock.
        for (source, (width, height)) in routed {
            lock(&source).resize(cells(width), cells(height));
        }
    }

    /// Routes `pane`'s output to `source`, from what was held for it, in
    /// order: none outside a control mode, which drops `source`.
    pub(crate) fn route(&self, pane: PaneId, source: Source) {
        let route = Arc::new(Mutex::new(source));
        // The output that comes meanwhile waits for what was held.
        let held_route = Arc::clone(&route);
        let held_source = lock(&held_route);
        let held = {
            let mut routes = lock(&self.routes);
            // Under the routes' lock, which the end takes after it marks
            // the control mode closed, so that no route outlives it.
            if !self.is_open() {
                return;
            }
            routes.gone.remove(&pane);
            routes.sources.insert(pane, route);
            let held = routes.held.remove(&pane).unwrap_or_default();
            routes.held_bytes -= held.len();
            held
        };
        if !held.is_empty() && !held_source.push(&held) {
            let mut routes = lock(&self.routes);
            routes.sources.remove(&pane);
            routes.gone.insert(pane);
        }
    }

    /// Routes `pane`'s output nowhere from now, as its terminal goes: its
    /// source is dropped, which ends its terminal's output.
    pub(crate) fn unroute(&self, pane: PaneId) {
        let mut routes = lock(&self.routes);
        let source = routes.sources.remove(&pane);
        if let Some(held) = routes.held.remove(&pane) {
            routes.held_bytes -= held.len();
        }
        routes.gone.insert(pane);
        drop(routes);
        drop(source);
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

    /// The number of the control mode under way, which
    /// [`Control::send_in`] takes; none outside one.
    pub(crate) fn under_way(&self) -> Option<u64> {
        let client = lock(&self.client);
        client
            .is_some()
            .then(|| self.starts.load(Ordering::Acquire))
    }

    /// Sends `command` to tmux through `queue`, of a new tag, which its
    /// reply comes with; none outside a control mode.
    pub(crate) fn send(&self, command: &Command, queue: &Queue) -> Option<u64> {
        self.send_of(None, command, queue)
    }

    /// Sends `command` as [`Control::send`] does, in the control mode of
    /// the number `started` alone, which [`Control::under_way`] gave.
    pub(crate) fn send_in(&self, started: u64, command: &Command, queue: &Queue) -> Option<u64> {
        self.send_of(Some(started), command, queue)
    }

    fn send_of(&self, started: Option<u64>, command: &Command, queue: &Queue) -> Option<u64> {
        let mut client = lock(&self.client);
        if started.is_some_and(|started| started != self.starts.load(Ordering::Acquire)) {
            return None;
        }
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

    /// How many of the panes' outputs were dropped, as the output held for
    /// the panes not routed was too much.
    pub(crate) fn dropped(&self) -> u64 {
        self.dropped.load(Ordering::Relaxed)
    }

    /// The control mode's end: the queue takes every write again, and the
    /// panes' sources go, which ends their terminals' output.
    fn finish(&self, queue: &Queue) {
        self.open.store(false, Ordering::SeqCst);
        self.end_asked.store(false, Ordering::Release);
        queue.hold(false);
        let routes = std::mem::take(&mut *lock(&self.routes));
        drop(routes);
        self.push(ControlEvent::Ended);
    }

    /// Keeps `event` for the owner.
    fn push(&self, event: ControlEvent) {
        lock(&self.events).push(event);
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
    fn a_command_of_an_earlier_control_mode_goes_nowhere() {
        let (control, queue) = (Control::default(), Queue::default());
        assert_eq!(control.under_way(), None);
        control.start(&queue);
        let first = control.under_way().unwrap();
        assert!(
            control
                .send_in(first, &Command::list_panes(), &queue)
                .is_some()
        );
        control.feed(b"%exit\r\n", &queue);
        assert_eq!(control.under_way(), None);
        assert_eq!(control.send_in(first, &Command::list_panes(), &queue), None);
        control.start(&queue);
        let second = control.under_way().unwrap();
        assert_ne!(first, second);
        assert_eq!(control.send_in(first, &Command::list_panes(), &queue), None);
        assert!(
            control
                .send_in(second, &Command::list_panes(), &queue)
                .is_some()
        );
    }

    /// A source, and the read-ahead that its terminal would parse.
    fn source(size: usize) -> (Source, lokyr_pty::ReadAhead) {
        let (output, pusher) = lokyr_pty::ReadAhead::pushed(size).unwrap();
        let source = Source {
            pusher,
            exit: Arc::default(),
        };
        (source, output)
    }

    /// What `output` holds now, of no wait.
    fn read(output: &mut lokyr_pty::ReadAhead) -> Vec<u8> {
        let mut bytes = Vec::new();
        while let lokyr_pty::Next::Output(batch) = output.next(Some(std::time::Instant::now())) {
            bytes.extend_from_slice(&batch);
        }
        bytes
    }

    #[test]
    fn output_is_held_until_its_pane_is_routed_then_comes_in_order() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.take_events();
        // Output tells the owner nothing: it goes to the panes.
        let (_, told) = control.feed(b"%output %1 ab\r\n%output %2 zz\r\n", &queue);
        assert!(!told);
        let (one, mut one_output) = source(64);
        control.route(PaneId(1), one);
        assert_eq!(read(&mut one_output), b"ab");
        control.feed(b"%output %1 c\\015\\012d\r\n", &queue);
        assert_eq!(read(&mut one_output), b"c\r\nd");
        // The other pane's waits still.
        let (two, mut two_output) = source(64);
        control.route(PaneId(2), two);
        assert_eq!(read(&mut two_output), b"zz");
        assert_eq!(read(&mut one_output), b"");
        assert!(control.take_events().is_empty());
        assert_eq!(control.dropped(), 0);
    }

    #[test]
    fn held_output_past_the_bound_is_dropped_and_the_rest_kept() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        let line = format!("%output %1 {}\r\n", "x".repeat(1000));
        let lines = MOST_HELD_OUTPUT / 1000 + 10;
        control.feed(line.repeat(lines).as_bytes(), &queue);
        control.feed(b"%window-add @1\r\n", &queue);
        assert_eq!(control.dropped(), 10);
        assert!(matches!(
            control.take_events().last(),
            Some(ControlEvent::Told(Event::Notification(
                Notification::WindowAdd { .. }
            )))
        ));
        // What was held comes whole, to the bound.
        let (one, mut output) = source(64 << 10);
        let reading = std::thread::spawn(move || {
            let mut bytes = 0;
            while let lokyr_pty::Next::Output(batch) = output.next(None) {
                bytes += batch.len();
            }
            bytes
        });
        control.route(PaneId(1), one);
        control.unroute(PaneId(1));
        assert_eq!(reading.join().unwrap(), MOST_HELD_OUTPUT / 1000 * 1000);
    }

    #[test]
    fn a_pane_that_went_takes_nothing_and_the_end_drops_every_source() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        let (one, mut one_output) = source(64);
        let (two, two_output) = source(64);
        control.route(PaneId(1), one);
        control.route(PaneId(2), two);
        // Its terminal went: its source ends, and its output is held no
        // more.
        control.unroute(PaneId(1));
        assert!(matches!(one_output.next(None), lokyr_pty::Next::End));
        control.feed(b"%output %1 lost\r\n", &queue);
        assert_eq!(lock(&control.routes).held_bytes, 0);
        // Its terminal dropped of its own: the next output finds it gone.
        drop(two_output);
        control.feed(b"%output %2 lost\r\n", &queue);
        assert!(lock(&control.routes).gone.contains(&PaneId(2)));
        // The end drops the sources; a route after it is dropped too.
        let (three, mut three_output) = source(64);
        control.route(PaneId(3), three);
        control.feed(b"%exit\r\n", &queue);
        assert!(matches!(three_output.next(None), lokyr_pty::Next::End));
        let (four, mut four_output) = source(64);
        control.route(PaneId(4), four);
        assert!(matches!(four_output.next(None), lokyr_pty::Next::End));
        assert!(lock(&control.routes).sources.is_empty());
    }
}
