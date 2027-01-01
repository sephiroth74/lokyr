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
//! again of them: tmux's own, which its pane options can make smaller than
//! the layout's cells, such as a border's status line or a scroll bar, as
//! tmux told them last of each pane, which it is asked again at each new
//! layout.
//!
//! A pane that tmux kept before the client attached is captured: its
//! history, its screens, its cursor and its modes, drawn again in its
//! terminal before what it prints after. Its output until the capture's
//! last reply is the capture's already, as tmux runs a command after the
//! output that it told before its reply, and goes nowhere. A pane that
//! tmux paused, as the client fell behind, goes on and is captured again,
//! its screens alone, as what tmux dropped meanwhile is lost to the client.
//!
//! The control mode's end, of `%exit` or as the owner ends it, shows the
//! line that the owner gave in its pane, after tmux's last line, before
//! what the program writes next, as a shell's prompt.

use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use lokyr_tmux::{
    CAPTURE_COMMANDS, Client, Command, Event, Layout, Notification, PaneId, PaneState, Reply,
    WindowId,
};

use crate::Source;
use crate::queue::Queue;

/// The most bytes of the panes' output that wait for the owner to route
/// their panes, all of them, past which the next are dropped, as an owner
/// that routes none would let them fill memory.
pub const MOST_HELD_OUTPUT: usize = 4 << 20;

/// The most of the panes' sizes asked of tmux whose replies wait, past
/// which a new layout asks none, as a tmux that answers not would let
/// them fill memory.
const MOST_SIZING: usize = 1024;

/// The most bytes of the panes' input, as tmux's commands, that tmux has
/// not answered yet, past which a paste or a drop waits: few, as a key
/// typed in another pane goes after them, wherever they wait, in the
/// queue, in `ssh` or in tmux; some hundreds of commands, so that a tmux
/// far away still takes many at a time.
pub(crate) const MOST_UNANSWERED: usize = 128 << 10;

/// The most of tmux's notifications that wait for the owner, past which
/// the next are dropped and the owner told [`ControlEvent::Lost`], as an
/// owner that falls behind a stream of them would let them fill memory.
pub const MOST_EVENTS: usize = 4096;

/// The most bytes of tmux's notifications that wait for the owner, of
/// their [`Notification::weight`], past which the next are dropped as past
/// [`MOST_EVENTS`]: a notification's line may be of 4 MiB, a name's or a
/// subscription's value, and [`MOST_EVENTS`] of them would hold gigabytes.
pub const MOST_EVENT_BYTES: usize = 32 * 1024 * 1024;

/// What tmux's control mode tells the session's owner, in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlEvent {
    /// The control mode started: the program's output is tmux's.
    Started,
    /// What tmux told: the reply of a command, of the tag that
    /// [`Session::send_tmux`](crate::Session::send_tmux) gave it, a
    /// notification, `%exit` the last.
    Told(Event<u64>),
    /// Notifications were dropped before this, past [`MOST_EVENTS`] of
    /// them waiting, or [`MOST_EVENT_BYTES`]: what the owner knows of
    /// tmux's windows is to be listed anew.
    Lost,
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
    /// The commands sent before tmux's first block, which wait for it, and
    /// whether it came, of the control mode under way: taken under the
    /// client's lock, so that they keep their order.
    answer: Mutex<Answer>,
    /// The panes' input that tmux has not answered yet.
    typed: Mutex<Typed>,
    /// Told as tmux answers some of it, and as the control mode ends.
    answered: Condvar,
    /// Whether the owner asked the control mode to end, which the I/O
    /// thread does.
    end_asked: AtomicBool,
    /// The next command's tag.
    tags: AtomicU64,
    /// How many control modes started, which tells one from the next, set
    /// under the client's lock.
    starts: AtomicU64,
    /// The events that wait for the owner, whether notifications were
    /// dropped since the owner last took them, and the bytes of the
    /// notifications that wait.
    events: Mutex<(Vec<ControlEvent>, bool, usize)>,
    /// Where the panes' outputs go.
    routes: Mutex<Routes>,
    /// How many of the panes' outputs were dropped, as the output held
    /// for the panes not routed was [`MOST_HELD_OUTPUT`].
    dropped: AtomicU64,
    /// The line that the control mode's end shows, which the owner gave,
    /// and the reason that tmux's `%exit` told.
    end: Mutex<End>,
}

/// Whether tmux answered as a control mode started, its first block, of
/// the command that started its client, and the commands that wait for
/// it: a program that only prints tmux's start, as `cat` of a file of it,
/// is written nothing, as what reads the terminal then is not tmux.
#[derive(Debug, Default)]
struct Answer {
    /// None until the first block; whether it succeeded, a failed one
    /// ending its client, which reads no more.
    came: Option<bool>,
    /// The commands sent before it, each its queue's entry.
    waiting: Vec<Vec<u8>>,
    /// Whether `detach-client` was sent: tmux reads no command after it,
    /// as its client leaves, so that what follows would reach the program
    /// that reads the terminal next, as the shell.
    detached: bool,
}

/// The commands of the panes' input sent whose replies have not come, in
/// order, each its tag and its bytes, and their bytes, all of them.
#[derive(Debug, Default)]
struct Typed {
    commands: VecDeque<(u64, usize)>,
    bytes: usize,
}

impl Typed {
    /// Whether a command of `bytes` more fits within [`MOST_UNANSWERED`].
    fn has_room(&self, bytes: usize) -> bool {
        self.bytes + bytes <= MOST_UNANSWERED
    }
}

/// What the control mode's end shows: the owner's line, and tmux's reason
/// after it; or tmux's words of a first block that failed, as an attach
/// to a session that is gone, which the owner may never have seen start.
#[derive(Debug, Default)]
struct End {
    line: Option<String>,
    reason: Option<String>,
    failed: Option<String>,
}

/// The most characters of tmux's words of a first block that failed that
/// the control mode's end shows.
const MOST_FAILED_WORDS: usize = 256;

/// tmux's words of a block of `lines`, as the control mode's end shows
/// them: each line of its control characters taken out, trimmed, the
/// lines of words joined by `; `, of [`MOST_FAILED_WORDS`] characters at
/// most; none of no word.
fn failed_words(lines: &[Vec<u8>]) -> Option<String> {
    let words: Vec<String> = lines
        .iter()
        .map(|line| {
            String::from_utf8_lossy(line)
                .chars()
                .filter(|c| !c.is_control())
                .collect::<String>()
                .trim()
                .to_owned()
        })
        .filter(|line| !line.is_empty())
        .collect();
    let words: String = words.join("; ").chars().take(MOST_FAILED_WORDS).collect();
    (!words.is_empty()).then_some(words)
}

/// Where the panes' outputs go: each routed pane's source, which a lock
/// of its own keeps in order as the owner gives it what was held; the
/// output held for the panes not routed yet; the panes whose terminals
/// went, whose output goes nowhere; and the captures under way, and those
/// read of the panes not routed yet, which go before what was held.
#[derive(Debug, Default)]
struct Routes {
    sources: HashMap<PaneId, Arc<Mutex<Source>>>,
    held: HashMap<PaneId, Vec<u8>>,
    held_bytes: usize,
    gone: HashSet<PaneId>,
    capturing: HashMap<PaneId, Capturing>,
    captured: HashMap<PaneId, Captured>,
    /// Each routed pane's sizes.
    sized: HashMap<PaneId, Sized>,
    /// The tags of the panes' sizes asked of tmux, whose replies are the
    /// control mode's own.
    sizing: HashSet<u64>,
}

/// A routed pane's sizes, each its columns and its rows: of its layout's
/// cell, as tmux told it last; how much smaller tmux's pane is, as tmux
/// told it last of that pane; and its terminal's, as given last.
#[derive(Clone, Copy, Debug)]
struct Sized {
    cell: (u32, u32),
    less: (u32, u32),
    given: (u32, u32),
}

impl Sized {
    /// The size of tmux's pane in its cell, as far as tmux told.
    fn of_tmux(self) -> (u32, u32) {
        (
            self.cell.0.saturating_sub(self.less.0).max(1),
            self.cell.1.saturating_sub(self.less.1).max(1),
        )
    }

    /// Takes tmux's `size` of the pane, of its cell as now; whether its
    /// terminal is to take it.
    fn told(&mut self, size: (u32, u32)) -> bool {
        self.less = (
            self.cell.0.saturating_sub(size.0),
            self.cell.1.saturating_sub(size.1),
        );
        let changed = self.given != size;
        self.given = size;
        changed
    }
}

/// A capture read of a pane not routed yet: its drawing, and tmux's size
/// of the pane that it told, if it told one.
#[derive(Debug, Default)]
struct Captured {
    drawing: Vec<u8>,
    size: Option<(u32, u32)>,
}

/// A pane's capture under way: the tag of its first command, the others'
/// after it, the replies come, and whether it draws the pane's screens
/// alone, as a pane that tmux paused catches up.
#[derive(Debug)]
struct Capturing {
    first: u64,
    replies: Vec<Reply>,
    screens_alone: bool,
}

impl Routes {
    /// The pane whose capture's command is of `tag`.
    fn capture_of(&self, tag: u64) -> Option<PaneId> {
        self.capturing.iter().find_map(|(&pane, capturing)| {
            (capturing.first..capturing.first + CAPTURE_COMMANDS as u64)
                .contains(&tag)
                .then_some(pane)
        })
    }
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
            *lock(&self.answer) = Answer::default();
            self.forget_typed();
            self.starts.fetch_add(1, Ordering::AcqRel);
        }
        self.end_asked.store(false, Ordering::Release);
        *lock(&self.end) = End::default();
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
        // tmux's first block lets the commands that waited for it go, under
        // the client's lock, before the next.
        let first = told.iter().find_map(|event| match event {
            Event::Reply { reply, .. } | Event::Unasked(reply) => Some(reply),
            _ => None,
        });
        if let Some(reply) = first {
            let failed = reply.failed;
            let mut answer = lock(&self.answer);
            if answer.came.is_none() {
                answer.came = Some(!failed);
                if failed {
                    lock(&self.end).failed = failed_words(&reply.lines);
                }
                let waiting = std::mem::take(&mut answer.waiting);
                if !failed {
                    for bytes in waiting {
                        queue.push_command(bytes);
                    }
                }
            }
        }
        drop(client);
        let mut any = exited;
        for event in told {
            match event {
                Event::Notification(
                    Notification::Output { pane, data }
                    | Notification::ExtendedOutput { pane, data, .. },
                ) => self.deliver(pane, &data),
                Event::Reply { tag, reply } => {
                    self.take_answer(tag);
                    if lock(&self.routes).sizing.remove(&tag) {
                        self.take_sizes(&reply);
                    } else if let Some(reply) = self.take_capture_reply(tag, reply) {
                        self.push(ControlEvent::Told(Event::Reply { tag, reply }));
                        any = true;
                    }
                }
                Event::Notification(Notification::Exit { reason }) => {
                    lock(&self.end).reason.clone_from(&reason);
                    self.push(ControlEvent::Told(Event::Notification(
                        Notification::Exit { reason },
                    )));
                    any = true;
                }
                // Lines that tell the owner nothing.
                Event::Unasked(_) | Event::Malformed { .. } | Event::Stray(_) => {}
                Event::Notification(notification) => {
                    if let Notification::LayoutChange {
                        window,
                        layout,
                        visible,
                        ..
                    } = &notification
                    {
                        self.resize(*window, layout, visible.as_ref(), queue);
                    }
                    self.push_notification(notification);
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
        // A capture under way holds what the pane printed before it.
        if routes.gone.contains(&pane) || routes.capturing.contains_key(&pane) {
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

    /// Captures `pane`, of `history` rows of its history at most: its
    /// commands sent together, through `queue`, what was held of its
    /// output dropped, as is what it prints until their last reply, which
    /// the capture holds. Whether they went: not outside a control mode,
    /// nor of a pane whose terminal went.
    pub(crate) fn capture(&self, pane: PaneId, history: u32, queue: &Queue) -> bool {
        self.capture_after(pane, history, None, queue)
    }

    /// Has `pane`, which tmux paused as the client fell behind, go on, and
    /// captures it again, as [`Control::capture`] does: its screens alone
    /// where its terminal shows what it printed before and no capture
    /// draws it, whole of `history` rows otherwise, as one that tmux
    /// paused before its capture came. Whether its commands went: not
    /// outside a control mode; a pane whose terminal went goes on alone.
    pub(crate) fn continue_pane(&self, pane: PaneId, history: u32, queue: &Queue) -> bool {
        self.capture_after(pane, history, Some(Command::continue_pane(pane)), queue)
    }

    /// Captures `pane` as [`Control::capture`] and [`Control::continue_pane`]
    /// do, `first` sent before.
    fn capture_after(
        &self,
        pane: PaneId,
        history: u32,
        first: Option<Command>,
        queue: &Queue,
    ) -> bool {
        let mut client = lock(&self.client);
        let Some(client) = client.as_mut() else {
            return false;
        };
        // Of a tmux that reads not its commands, a capture's at most.
        if !self.has_room(4096, queue) {
            return false;
        }
        let continues = first.is_some();
        let mut bytes = Vec::new();
        // The tags in a row, of the client's lock, which every send takes.
        if let Some(command) = first {
            let tag = self.tags.fetch_add(1, Ordering::Relaxed);
            bytes.extend(client.send(&command, tag));
        }
        let screens_alone = {
            let mut routes = lock(&self.routes);
            if routes.gone.contains(&pane) {
                if continues {
                    self.push_command(bytes, queue);
                }
                return continues;
            }
            let screens_alone = continues
                && routes.sources.contains_key(&pane)
                && !routes.capturing.contains_key(&pane);
            if let Some(held) = routes.held.remove(&pane) {
                routes.held_bytes -= held.len();
            }
            routes.captured.remove(&pane);
            routes.capturing.insert(
                pane,
                Capturing {
                    first: self.tags.load(Ordering::Relaxed),
                    replies: Vec::new(),
                    screens_alone,
                },
            );
            screens_alone
        };
        let first = self
            .tags
            .fetch_add(CAPTURE_COMMANDS as u64, Ordering::Relaxed);
        let history = if screens_alone { 0 } else { history };
        // One write, which tmux reads at once and runs of no output of the
        // pane between.
        for (tag, command) in (first..).zip(lokyr_tmux::capture_commands(pane, history)) {
            bytes.extend(client.send(&command, tag));
        }
        self.push_command(bytes, queue);
        true
    }

    /// Whether commands of `bytes` more fit, those that wait for tmux's
    /// first block with those that the queue holds; under the client's
    /// lock.
    fn has_room(&self, bytes: usize, queue: &Queue) -> bool {
        let waiting: usize = lock(&self.answer).waiting.iter().map(Vec::len).sum();
        queue.has_room(bytes + waiting)
    }

    /// Queues `bytes` of commands once tmux's first block came, kept until
    /// it does, dropped of a client whose first block failed or that was
    /// asked to detach; under the client's lock.
    fn push_command(&self, bytes: Vec<u8>, queue: &Queue) {
        let mut answer = lock(&self.answer);
        if answer.detached {
            return;
        }
        match answer.came {
            Some(true) => queue.push_command(bytes),
            Some(false) => {}
            None => answer.waiting.push(bytes),
        }
    }

    /// Takes `reply` of the command of `tag` if it is a capture's: the
    /// last one's capture drawn in its pane's terminal, or held for it
    /// until the owner routes it. The reply back, of no capture.
    fn take_capture_reply(&self, tag: u64, reply: Reply) -> Option<Reply> {
        let mut routes = lock(&self.routes);
        let Some(pane) = routes.capture_of(tag) else {
            return Some(reply);
        };
        let capturing = routes.capturing.get_mut(&pane)?;
        capturing.replies.push(reply);
        if capturing.replies.len() < CAPTURE_COMMANDS {
            return None;
        }
        let Capturing {
            replies,
            screens_alone,
            ..
        } = routes.capturing.remove(&pane)?;
        if routes.gone.contains(&pane) {
            return None;
        }
        // A capture that tmux told not draws nothing; what the pane prints
        // after goes on.
        let bytes = if screens_alone {
            lokyr_tmux::caught_up(&replies)?
        } else {
            lokyr_tmux::drawn(&replies)?
        };
        // Drawn at tmux's size of the pane, which its state tells.
        let size = replies
            .first()
            .and_then(|state| PaneState::of(&state.lines))
            .map(|state| (state.width, state.height));
        let Some(source) = routes.sources.get(&pane).cloned() else {
            let drawing = bytes;
            routes.captured.insert(pane, Captured { drawing, size });
            return None;
        };
        let resized = size.filter(|&size| {
            routes
                .sized
                .get_mut(&pane)
                .is_some_and(|sized| sized.told(size))
        });
        // Its push waits while its terminal is behind, which no other
        // thread waits for under the routes' lock.
        drop(routes);
        let source = lock(&source);
        if let Some((width, height)) = resized {
            resize_terminal(&source, width, height);
        }
        if !source.push(&bytes) {
            drop(source);
            let mut routes = lock(&self.routes);
            routes.sources.remove(&pane);
            routes.gone.insert(pane);
        }
        None
    }

    /// Gives the routed panes of `window` their sizes in `layout`, or in
    /// `visible`, of its zoomed pane, where it holds them, after what they
    /// printed before: tmux's own of each, as far as tmux told them, its
    /// cell less what its options take; and asks tmux for them, through
    /// `queue`, which [`Control::take_sizes`] takes.
    fn resize(&self, window: WindowId, layout: &Layout, visible: Option<&Layout>, queue: &Queue) {
        let mut sizes: HashMap<PaneId, (u32, u32)> = layout
            .sizes()
            .into_iter()
            .map(|(pane, width, height)| (pane, (width, height)))
            .collect();
        for (pane, width, height) in visible.map_or_default(Layout::sizes) {
            sizes.insert(pane, (width, height));
        }
        let routed: Vec<_> = {
            let mut routes = lock(&self.routes);
            let routes = &mut *routes;
            sizes
                .into_iter()
                .filter_map(|(pane, cell)| {
                    let source = routes.sources.get(&pane)?.clone();
                    let sized = routes.sized.get_mut(&pane)?;
                    sized.cell = cell;
                    sized.given = sized.of_tmux();
                    Some((source, sized.given))
                })
                .collect()
        };
        if routed.is_empty() {
            return;
        }
        // Each push may wait while its terminal is behind, which no other
        // thread waits for under the routes' lock.
        for (source, (width, height)) in routed {
            resize_terminal(&lock(&source), width, height);
        }
        self.ask_sizes(window, queue);
    }

    /// Asks tmux for the size of each pane of `window`, whose reply
    /// [`Control::take_sizes`] takes; none of a tmux that answers not.
    fn ask_sizes(&self, window: WindowId, queue: &Queue) {
        self.ask_sizes_of(&Command::pane_sizes(window), queue);
    }

    /// Asks tmux for sizes of `command`, of [`Command::pane_sizes`] or
    /// [`Command::pane_size`], as [`Control::ask_sizes`] does.
    fn ask_sizes_of(&self, command: &Command, queue: &Queue) {
        let mut client = lock(&self.client);
        let Some(client) = client.as_mut() else {
            return;
        };
        if !self.has_room(command.line().len() + 1, queue) {
            return;
        }
        let mut routes = lock(&self.routes);
        if routes.sizing.len() >= MOST_SIZING {
            return;
        }
        let tag = self.tags.fetch_add(1, Ordering::Relaxed);
        routes.sizing.insert(tag);
        drop(routes);
        self.push_command(client.send(command, tag), queue);
    }

    /// Takes tmux's sizes of a window's panes, `reply`: each routed pane's
    /// terminal takes its own, after what it printed before, of what its
    /// cell has more learned for its next layout.
    fn take_sizes(&self, reply: &Reply) {
        let told = lokyr_tmux::pane_sizes_of(&reply.lines);
        let resized: Vec<_> = {
            let mut routes = lock(&self.routes);
            let routes = &mut *routes;
            told.into_iter()
                .filter_map(|(pane, width, height)| {
                    let source = routes.sources.get(&pane)?;
                    let sized = routes.sized.get_mut(&pane)?;
                    sized
                        .told((width, height))
                        .then(|| (source.clone(), (width, height)))
                })
                .collect()
        };
        for (source, (width, height)) in resized {
            resize_terminal(&lock(&source), width, height);
        }
    }

    /// Routes `pane`'s output to `source`, from what was held for it, in
    /// order, its capture first: none outside a control mode, which drops
    /// `source`. Its terminal takes tmux's size of the pane, as its capture
    /// tells it, or as tmux is asked through `queue` of a pane that none
    /// captures, as one that tmux made after the attach.
    pub(crate) fn route(&self, pane: PaneId, source: Source, queue: &Queue) {
        let route = Arc::new(Mutex::new(source));
        // The output that comes meanwhile waits for what was held.
        let held_route = Arc::clone(&route);
        let held_source = lock(&held_route);
        let (held, resized, ask) = {
            let mut routes = lock(&self.routes);
            // Under the routes' lock, which the end takes after it marks
            // the control mode closed, so that no route outlives it.
            if !self.is_open() {
                return;
            }
            routes.gone.remove(&pane);
            routes.sources.insert(pane, route);
            // Its terminal's size its cell's, as its owner made it, until
            // tmux tells its own, as its capture does.
            let cell = (u32::from(held_source.size.0), u32::from(held_source.size.1));
            let mut sized = Sized {
                cell,
                less: (0, 0),
                given: cell,
            };
            let Captured {
                drawing: mut held,
                size,
            } = routes.captured.remove(&pane).unwrap_or_default();
            let ask = size.is_none() && !routes.capturing.contains_key(&pane);
            let resized = size.filter(|&size| sized.told(size));
            routes.sized.insert(pane, sized);
            let output = routes.held.remove(&pane).unwrap_or_default();
            routes.held_bytes -= output.len();
            held.extend(output);
            (held, resized, ask)
        };
        // Each push may wait while its terminal is behind, which no other
        // thread waits for under the routes' lock.
        if let Some((width, height)) = resized {
            resize_terminal(&held_source, width, height);
        }
        if !held.is_empty() && !held_source.push(&held) {
            let mut routes = lock(&self.routes);
            routes.sources.remove(&pane);
            routes.gone.insert(pane);
            return;
        }
        drop(held_source);
        if ask {
            self.ask_sizes_of(&Command::pane_size(pane), queue);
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
        // A capture under way takes its replies still, which go nowhere.
        routes.captured.remove(&pane);
        routes.sized.remove(&pane);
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

    /// Has the control mode's end show `line`, of its reason that tmux's
    /// `%exit` tells after it, as [`Control::take_end_line`] gives it; none
    /// of none.
    pub(crate) fn set_end_line(&self, line: Option<String>) {
        lock(&self.end).line = line;
    }

    /// The line that the control mode's end shows, once, as the owner
    /// gave it, tmux's reason after it; of a first block that failed,
    /// tmux's words, as nothing attached, such as `tmux: can't find
    /// session: work`.
    pub(crate) fn take_end_line(&self) -> Option<String> {
        let End {
            line,
            reason,
            failed,
        } = std::mem::take(&mut *lock(&self.end));
        let line = match failed {
            Some(words) => format!("tmux: {words}"),
            None => line?,
        };
        // tmux's words alone, none of a control of the terminal's.
        let reason = reason.map(|reason| {
            reason
                .chars()
                .filter(|c| !c.is_control())
                .collect::<String>()
        });
        Some(match reason.filter(|reason| !reason.is_empty()) {
            Some(reason) => format!("{line} ({reason})"),
            None => line,
        })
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

    /// Sends `command`, of a pane's input, as [`Control::send`] does, in the
    /// control mode of the number `started` alone, which
    /// [`Control::under_way`] gave: none either, where it `waits`, of
    /// [`MOST_UNANSWERED`] bytes of input before it.
    pub(crate) fn send_in(
        &self,
        started: u64,
        command: &Command,
        waits: bool,
        queue: &Queue,
    ) -> Option<u64> {
        self.send_of(Some((started, waits)), command, queue)
    }

    /// Waits for tmux to answer the panes' input until `command` more fits,
    /// a tenth of a second at most: whether it did as it was called, with
    /// no wait.
    pub(crate) fn wait_for_answers(&self, command: &Command) -> bool {
        let bytes = command.line().len() + 1;
        let typed = lock(&self.typed);
        if typed.has_room(bytes) {
            return true;
        }
        drop(
            self.answered
                .wait_timeout_while(typed, Duration::from_millis(100), |typed| {
                    !typed.has_room(bytes)
                })
                .unwrap_or_else(PoisonError::into_inner),
        );
        false
    }

    /// Takes tmux's answer to the command of `tag`, if it is of a pane's
    /// input.
    fn take_answer(&self, tag: u64) {
        let mut typed = lock(&self.typed);
        if let Some(&(first, bytes)) = typed.commands.front()
            && first == tag
        {
            typed.commands.pop_front();
            typed.bytes -= bytes;
            self.answered.notify_all();
        }
    }

    /// Forgets the panes' input that tmux has not answered, as the control
    /// mode that it went in ended.
    fn forget_typed(&self) {
        *lock(&self.typed) = Typed::default();
        self.answered.notify_all();
    }

    fn send_of(&self, input: Option<(u64, bool)>, command: &Command, queue: &Queue) -> Option<u64> {
        let started = input.map(|(started, _)| started);
        let bytes = command.line().len() + 1;
        let mut client = lock(&self.client);
        if started.is_some_and(|started| started != self.starts.load(Ordering::Acquire)) {
            return None;
        }
        let client = client.as_mut()?;
        if lock(&self.answer).detached {
            return None;
        }
        // A tmux that reads not its commands gets no more past the bound.
        if !self.has_room(bytes, queue) {
            return None;
        }
        let tag = self.tags.fetch_add(1, Ordering::Relaxed);
        if let Some((_, waits)) = input {
            let mut typed = lock(&self.typed);
            if waits && !typed.has_room(bytes) {
                return None;
            }
            typed.commands.push_back((tag, bytes));
            typed.bytes += bytes;
        }
        // Under the client's lock, so that the commands reach tmux in the
        // order of their tags, which their replies come in.
        self.push_command(client.send(command, tag), queue);
        if *command == Command::detach_client() {
            lock(&self.answer).detached = true;
        }
        Some(tag)
    }

    /// The events since the last call, in order, [`ControlEvent::Lost`]
    /// after them of notifications dropped meanwhile.
    pub(crate) fn take_events(&self) -> Vec<ControlEvent> {
        let mut events = lock(&self.events);
        let (mut taken, lost, _) = std::mem::take(&mut *events);
        drop(events);
        if lost {
            taken.push(ControlEvent::Lost);
        }
        taken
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
        // What waited for a first block that never came goes nowhere.
        *lock(&self.answer) = Answer::default();
        self.forget_typed();
        queue.hold(false);
        let routes = std::mem::take(&mut *lock(&self.routes));
        drop(routes);
        self.push(ControlEvent::Ended);
    }

    /// Keeps `event` for the owner.
    fn push(&self, event: ControlEvent) {
        lock(&self.events).0.push(event);
    }

    /// Keeps `notification` for the owner, unless [`MOST_EVENTS`] wait
    /// already, or it would take those that wait past [`MOST_EVENT_BYTES`]:
    /// the owner is told that it lost some.
    fn push_notification(&self, notification: Notification) {
        let weight = notification.weight();
        let mut events = lock(&self.events);
        if events.0.len() < MOST_EVENTS && events.2 + weight <= MOST_EVENT_BYTES {
            events.2 += weight;
            events
                .0
                .push(ControlEvent::Told(Event::Notification(notification)));
        } else {
            events.1 = true;
        }
    }
}

/// Resizes `source`'s terminal to tmux's pane of `width` columns and
/// `height` rows, within [`lokyr_tmux::MOST_AREA`].
fn resize_terminal(source: &Source, width: u32, height: u32) {
    let (columns, rows) = lokyr_tmux::terminal_size(width, height);
    source.resize(columns, rows);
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
                .send_in(first, &Command::list_panes(), true, &queue)
                .is_some()
        );
        control.feed(b"%exit\r\n", &queue);
        assert_eq!(control.under_way(), None);
        assert_eq!(
            control.send_in(first, &Command::list_panes(), true, &queue),
            None
        );
        control.start(&queue);
        let second = control.under_way().unwrap();
        assert_ne!(first, second);
        assert_eq!(
            control.send_in(first, &Command::list_panes(), true, &queue),
            None
        );
        assert!(
            control
                .send_in(second, &Command::list_panes(), true, &queue)
                .is_some()
        );
    }

    #[test]
    fn nothing_goes_to_tmux_after_its_detach() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.feed(FIRST, &queue);
        assert!(control.send(&Command::list_panes(), &queue).is_some());
        assert!(control.send(&Command::detach_client(), &queue).is_some());
        // As a size told after it, which the shell would read once tmux's
        // client left: none, of a command, a pane's size or keys.
        assert_eq!(
            control.send(&Command::refresh_client_size(80, 24), &queue),
            None
        );
        control.ask_sizes(WindowId(1), &queue);
        let lines: Vec<Vec<u8>> =
            std::iter::from_fn(|| (!queue.is_empty()).then(|| queue.next().unwrap().0)).collect();
        let lines: Vec<String> = lines
            .iter()
            .map(|line| String::from_utf8_lossy(line).trim_end().to_owned())
            .collect();
        assert_eq!(lines.len(), 2, "{lines:?}");
        assert!(lines[0].starts_with("list-panes"), "{lines:?}");
        assert_eq!(lines[1], "detach-client");
        // A control mode after it takes commands again.
        control.feed(b"%exit\r\n", &queue);
        control.start(&queue);
        control.feed(FIRST, &queue);
        assert!(control.send(&Command::list_panes(), &queue).is_some());
    }

    /// A source, and the read-ahead that its terminal would parse.
    fn source(size: usize) -> (Source, lokyr_pty::ReadAhead) {
        let (output, pusher) = lokyr_pty::ReadAhead::pushed(size).unwrap();
        let source = Source {
            pusher,
            exit: Arc::default(),
            size: (40, 24),
        };
        (source, output)
    }

    /// A batch read, of the size that its terminal takes before it, if one.
    type SizedBatch = (Option<(u16, u16)>, Vec<u8>);

    /// What `output` holds now, of no wait, each batch of the size that
    /// its terminal takes before it, if one.
    fn read_sized(output: &mut lokyr_pty::ReadAhead) -> Vec<SizedBatch> {
        let mut batches = Vec::new();
        while let lokyr_pty::Next::Output(batch) = output.next(Some(std::time::Instant::now())) {
            let size = batch.size().map(|size| (size.cols, size.rows));
            batches.push((size, batch.to_vec()));
        }
        batches
    }

    /// Routes `pane` to `source`, tmux answering the size that its route
    /// asks, if it asks one: its cell's, 40 columns and 24 rows.
    fn routed(control: &Control, pane: PaneId, source: Source, queue: &Queue) {
        control.route(pane, source, queue);
        if lock(&control.routes).sizing.is_empty() {
            return;
        }
        if !queue.is_empty() {
            assert!(queue.next().unwrap().0.starts_with(b"display -p -t %"));
        }
        let reply = format!("%begin 1 0 1\r\n{pane} 40 24\r\n%end 1 0 1\r\n");
        control.feed(reply.as_bytes(), queue);
    }

    /// A layout of `cell`, a pane's of the window whole, as tmux prints it.
    fn layout_of(cell: &str) -> String {
        let body = format!("{cell},0,0,1");
        format!("{:04x},{body}", lokyr_tmux::checksum(body.as_bytes()))
    }

    #[test]
    fn a_pane_takes_tmux_s_size_less_than_its_cell_s_at_once_from_then() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.feed(FIRST, &queue);
        let (one, mut output) = source(256);
        routed(&control, PaneId(1), one, &queue);
        // A layout of its cell as it was: tmux is asked its size.
        let change = |cell: &str, after: &str| {
            let layout = layout_of(cell);
            format!("%layout-change @0 {layout} {layout} *\r\n%output %1 {after}\r\n")
        };
        control.feed(change("40x24", "a").as_bytes(), &queue);
        assert_eq!(read_sized(&mut output), [(Some((40, 24)), b"a".to_vec())]);
        assert_eq!(
            queue.next().unwrap().0,
            b"list-panes -t @0 -F '#{pane_id} #{pane_width} #{pane_height}'\n"
        );
        // tmux's pane a row less, of a border's status line: its terminal
        // takes it, after what it printed before.
        control.feed(
            b"%output %1 b\r\n%begin 1 1 1\r\n%1 40 23\r\n%end 1 1 1\r\n%output %1 c\r\n",
            &queue,
        );
        assert_eq!(
            read_sized(&mut output),
            [(None, b"b".to_vec()), (Some((40, 23)), b"c".to_vec())]
        );
        // The next layout's cell less that row at once.
        control.feed(change("50x30", "d").as_bytes(), &queue);
        assert_eq!(read_sized(&mut output), [(Some((50, 29)), b"d".to_vec())]);
        assert!(queue.next().is_some());
        // As tmux tells it, nothing more; nor does the owner hear the reply.
        control.feed(
            b"%begin 1 2 1\r\n%1 50 29\r\n%end 1 2 1\r\n%output %1 e\r\n",
            &queue,
        );
        assert_eq!(read_sized(&mut output), [(None, b"e".to_vec())]);
        assert!(
            !control
                .take_events()
                .iter()
                .any(|event| matches!(event, ControlEvent::Told(Event::Reply { .. })))
        );
    }

    #[test]
    fn a_pane_s_terminal_takes_tmux_s_size_within_the_area_bound() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.feed(FIRST, &queue);
        let (one, mut output) = source(256);
        routed(&control, PaneId(1), one, &queue);
        let bounded = lokyr_tmux::terminal_size(10_000, 10_000);
        assert!(u32::from(bounded.0) * u32::from(bounded.1) <= lokyr_tmux::MOST_AREA);
        // A layout of tmux's whole bound: its columns, its rows cut.
        let layout = layout_of("10000x10000");
        control.feed(
            format!("%layout-change @0 {layout} {layout} *\r\n%output %1 a\r\n").as_bytes(),
            &queue,
        );
        assert_eq!(read_sized(&mut output), [(Some(bounded), b"a".to_vec())]);
        assert!(queue.next().is_some());
        // tmux's size of the pane, past the bound too: the terminal of the
        // same bound.
        control.feed(
            b"%begin 1 1 1\r\n%1 10000 9999\r\n%end 1 1 1\r\n%output %1 b\r\n",
            &queue,
        );
        assert_eq!(read_sized(&mut output), [(Some(bounded), b"b".to_vec())]);
    }

    #[test]
    fn a_pane_s_capture_takes_tmux_s_size_routed_or_not_yet() {
        for first in [true, false] {
            let (control, queue) = (Control::default(), Queue::default());
            control.start(&queue);
            control.feed(FIRST, &queue);
            let (one, mut output) = source(256);
            if first {
                routed(&control, PaneId(1), one, &queue);
                assert!(control.capture(PaneId(1), 10, &queue));
                control.feed(&capture_replies(0), &queue);
            } else {
                assert!(control.capture(PaneId(1), 10, &queue));
                control.feed(&capture_replies(0), &queue);
                routed(&control, PaneId(1), one, &queue);
            }
            // Of the state's 4 columns and 2 rows, before what it draws.
            let read = read_sized(&mut output);
            assert_eq!(
                read.first().map(|batch| batch.0),
                Some(Some((4, 2))),
                "{first}"
            );
            let bytes: Vec<u8> = read.into_iter().flat_map(|batch| batch.1).collect();
            assert_eq!(bytes, CAPTURED, "{first}");
        }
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
    fn commands_past_the_queue_s_bound_are_refused_until_it_has_room() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        queue.push_command(vec![b'x'; crate::queue::COMMAND_BYTES]);
        assert_eq!(control.send(&Command::list_windows(), &queue), None);
        assert!(!control.capture(PaneId(1), 10, &queue));
        // The writer takes it.
        assert!(queue.next().is_some());
        assert_eq!(control.send(&Command::list_windows(), &queue), Some(0));
        assert!(control.capture(PaneId(1), 10, &queue));
    }

    #[test]
    fn a_paste_waits_for_tmux_s_answers_and_a_key_goes_past_it() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.feed(FIRST, &queue);
        let started = control.under_way().unwrap();
        let paste = Command::send_keys(PaneId(1), &[b'x'; Command::KEYS_A_LINE]).remove(0);
        let key = Command::send_keys(PaneId(2), b"a").remove(0);
        // The paste goes until what tmux has not answered is at its bound,
        // the queue's writer taking all of it, as `ssh` would.
        let mut sent = 0;
        let mut commands = 0;
        while control.send_in(started, &paste, true, &queue).is_some() {
            sent += queue.next().unwrap().0.len();
            commands += 1;
            assert!(sent <= 2 * MOST_UNANSWERED, "no bound");
        }
        assert!(sent <= MOST_UNANSWERED && MOST_UNANSWERED < sent + paste.line().len() + 1);
        assert!(!control.wait_for_answers(&paste));
        // A key of another pane goes at once, and so do the owner's own
        // commands.
        assert!(control.send_in(started, &key, false, &queue).is_some());
        assert_eq!(queue.next().unwrap().0, key.bytes());
        assert!(control.send(&Command::list_panes(), &queue).is_some());
        assert!(control.send_in(started, &paste, true, &queue).is_none());
        // As tmux answers two, one goes at least, the key's in the place of
        // the other.
        let answer = b"%begin 1 2 1\r\n%end 1 2 1\r\n";
        control.feed(&answer.repeat(2), &queue);
        assert!(control.wait_for_answers(&paste));
        let mut more = 0;
        while control.send_in(started, &paste, true, &queue).is_some() {
            more += 1;
        }
        assert!((1..=2).contains(&more), "{more}");
        // Those of the key and of the owner's command among them.
        control.feed(&answer.repeat(commands + more), &queue);
        assert_eq!(lock(&control.typed).bytes, 0);
        assert!(lock(&control.typed).commands.is_empty());
        // None of an ended control mode counts in the next.
        assert!(control.send_in(started, &paste, true, &queue).is_some());
        control.feed(b"%exit\r\n", &queue);
        assert_eq!(lock(&control.typed).bytes, 0);
    }

    #[test]
    fn notifications_past_their_bound_are_lost_and_stray_lines_kept_not() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.take_events();
        // Lines that tell the owner nothing are kept not.
        let (_, told) = control.feed(
            b"stray\r\n%begin 1 1 0\r\n%end 1 1 0\r\n%window-add x\r\n",
            &queue,
        );
        assert!(!told);
        assert!(control.take_events().is_empty());
        let flood = "%window-add @1\r\n".repeat(MOST_EVENTS + 100);
        control.feed(flood.as_bytes(), &queue);
        assert_eq!(control.send(&Command::list_windows(), &queue), Some(0));
        control.feed(b"%begin 1 2 1\r\n%end 1 2 1\r\n", &queue);
        let events = control.take_events();
        assert_eq!(events.len(), MOST_EVENTS + 2, "the reply and the loss");
        assert!(matches!(
            &events[MOST_EVENTS],
            ControlEvent::Told(Event::Reply { tag: 0, .. })
        ));
        assert_eq!(events.last(), Some(&ControlEvent::Lost));
        // The owner took them: the next are kept, of no loss.
        control.feed(b"%window-add @2\r\n", &queue);
        assert_eq!(control.take_events().len(), 1);
    }

    #[test]
    fn notifications_past_their_bytes_are_lost_however_few() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.take_events();
        // Forty names of a MiB each, far fewer than the count's bound.
        let line = format!("%window-renamed @1 {}\r\n", "a".repeat(1024 * 1024));
        let flood = line.repeat(40);
        control.feed(flood.as_bytes(), &queue);
        let events = control.take_events();
        assert_eq!(events.last(), Some(&ControlEvent::Lost));
        let kept: usize = events
            .iter()
            .filter_map(|event| match event {
                ControlEvent::Told(Event::Notification(notification)) => {
                    Some(notification.weight())
                }
                _ => None,
            })
            .sum();
        assert!(events.len() < 40, "{}", events.len());
        assert!(kept <= MOST_EVENT_BYTES, "{kept}");
        assert!(kept > MOST_EVENT_BYTES - 2 * line.len(), "{kept}");
        // The owner took them: their bytes are free again.
        control.feed(line.as_bytes(), &queue);
        assert_eq!(control.take_events().len(), 1);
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
        routed(&control, PaneId(1), one, &queue);
        assert_eq!(read(&mut one_output), b"ab");
        control.feed(b"%output %1 c\\015\\012d\r\n", &queue);
        assert_eq!(read(&mut one_output), b"c\r\nd");
        // The other pane's waits still.
        let (two, mut two_output) = source(64);
        routed(&control, PaneId(2), two, &queue);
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
        routed(&control, PaneId(1), one, &queue);
        control.unroute(PaneId(1));
        assert_eq!(reading.join().unwrap(), MOST_HELD_OUTPUT / 1000 * 1000);
    }

    /// tmux's replies to a capture's commands, from the reply numbered
    /// `number`, of a pane of 4 columns and 2 rows, of no history, its
    /// cursor at the second row's second column, its screen `ab` in bold
    /// and `cd`.
    fn capture_replies(number: u64) -> Vec<u8> {
        let mut bytes = Vec::new();
        for (at, lines) in [
            &["4 2 0 0 0 0 1 1 0 1 1 default 0 0 0 0 0 0 0 0 0 0 0 1"][..],
            &[][..],
            &[""][..],
            &["\\033[1mab", "cd"][..],
        ]
        .iter()
        .enumerate()
        {
            let number = number + at as u64;
            bytes.extend(format!("%begin 1 {number} 1\r\n").into_bytes());
            for line in *lines {
                bytes.extend(format!("{line}\r\n").into_bytes());
            }
            bytes.extend(format!("%end 1 {number} 1\r\n").into_bytes());
        }
        bytes
    }

    /// What the capture of [`capture_replies`] draws.
    const CAPTURED: &[u8] = b"\x1b[1mab\x1b[0m\r\ncd\x1b[2;2H";

    /// tmux's first block, of the command that started its client.
    const FIRST: &[u8] = b"%begin 1 0 0\r\n%end 1 0 0\r\n";

    #[test]
    fn commands_wait_for_tmux_s_first_block_and_go_nowhere_of_a_failed_one() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        // A program that only printed tmux's start is written nothing.
        assert_eq!(control.send(&Command::version(), &queue), Some(0));
        assert!(control.capture(PaneId(1), 10, &queue));
        assert!(queue.is_empty());
        control.feed(b"%output %1 a\r\n", &queue);
        assert!(queue.is_empty());
        // tmux's first block lets them go, in their order, and those after.
        control.feed(FIRST, &queue);
        assert!(
            queue
                .next()
                .unwrap()
                .0
                .starts_with(b"display -p '#{version}'")
        );
        assert!(queue.next().unwrap().0.starts_with(b"display -p -t %1 "));
        assert_eq!(control.send(&Command::detach_client(), &queue), Some(5));
        assert_eq!(queue.next().unwrap().0, b"detach-client\n");
        control.feed(b"%exit\r\n", &queue);
        // Of a failed first block, none goes; the next start waits anew.
        control.start(&queue);
        assert!(control.send(&Command::version(), &queue).is_some());
        control.feed(b"%begin 1 0 0\r\nno server\r\n%error 1 0 0\r\n", &queue);
        assert!(control.send(&Command::detach_client(), &queue).is_some());
        assert!(queue.is_empty());
        control.feed(b"%exit\r\n", &queue);
        control.start(&queue);
        assert!(control.send(&Command::version(), &queue).is_some());
        assert!(queue.is_empty());
        control.feed(FIRST, &queue);
        assert!(
            queue
                .next()
                .unwrap()
                .0
                .starts_with(b"display -p '#{version}'")
        );
    }

    #[test]
    fn a_capture_draws_before_the_output_after_it_and_takes_the_output_before() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.feed(FIRST, &queue);
        // A command before, whose reply is the owner's.
        assert_eq!(control.send(&Command::list_panes(), &queue), Some(0));
        control.feed(b"%output %1 before\r\n", &queue);
        assert!(control.capture(PaneId(1), 100, &queue));
        // The commands in one write, after the one before.
        queue.next();
        let written = queue.next().unwrap().0;
        let lines: Vec<&[u8]> = written.split(|&byte| byte == b'\n').collect();
        assert_eq!(lines.len(), CAPTURE_COMMANDS + 1);
        assert!(lines[0].starts_with(b"display -p -t %1 "));
        assert_eq!(lines[1], b"capture-pane -p -e -C -J -t %1 -S -100 -E -1");
        // What it prints until the last reply is the capture's.
        control.feed(b"%begin 1 1 1\r\n%end 1 1 1\r\n", &queue);
        control.feed(b"%output %1 during\r\n", &queue);
        control.feed(&capture_replies(2), &queue);
        control.feed(b"%output %1 after\r\n", &queue);
        let (one, mut output) = source(64);
        routed(&control, PaneId(1), one, &queue);
        let mut drawn = CAPTURED.to_vec();
        drawn.extend_from_slice(b"after");
        assert_eq!(read(&mut output), drawn);
        // The owner had the reply of its own command alone.
        let events = control.take_events();
        assert_eq!(events.len(), 2, "{events:?}");
        assert!(matches!(
            &events[1],
            ControlEvent::Told(Event::Reply { tag: 0, .. })
        ));
        assert_eq!(lock(&control.routes).held_bytes, 0);
    }

    #[test]
    fn a_routed_pane_s_capture_goes_to_its_terminal_and_a_gone_one_s_nowhere() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        let (one, mut output) = source(64);
        routed(&control, PaneId(1), one, &queue);
        assert!(control.capture(PaneId(1), 100, &queue));
        control.feed(b"%output %1 during\r\n", &queue);
        assert_eq!(read(&mut output), b"");
        control.feed(&capture_replies(1), &queue);
        control.feed(b"%output %1 after\r\n", &queue);
        let mut drawn = CAPTURED.to_vec();
        drawn.extend_from_slice(b"after");
        assert_eq!(read(&mut output), drawn);
        // A pane gone before its capture's replies: they go nowhere, and
        // a pane gone is captured no more.
        assert!(control.capture(PaneId(2), 100, &queue));
        control.unroute(PaneId(2));
        control.feed(&capture_replies(5), &queue);
        assert!(lock(&control.routes).captured.is_empty());
        assert!(!control.capture(PaneId(2), 100, &queue));
        assert_eq!(control.take_events().len(), 1, "the start alone");
        // Outside a control mode, none.
        control.feed(b"%exit\r\n", &queue);
        assert!(!control.capture(PaneId(3), 100, &queue));
    }

    #[test]
    fn a_paused_pane_goes_on_and_draws_its_screens_alone_or_whole() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.feed(FIRST, &queue);
        // A routed pane: its terminal keeps what it printed before, and its
        // capture draws its screens alone, of no history.
        let (one, mut output) = source(256);
        routed(&control, PaneId(1), one, &queue);
        control.feed(b"%output %1 before\r\n%pause %1\r\n", &queue);
        assert_eq!(read(&mut output), b"before");
        assert!(control.continue_pane(PaneId(1), 100, &queue));
        let written = queue.next().unwrap().0;
        let lines: Vec<&[u8]> = written.split(|&byte| byte == b'\n').collect();
        assert_eq!(lines.len(), CAPTURE_COMMANDS + 2);
        assert_eq!(lines[0], b"refresh-client -A '%1:continue'");
        assert!(lines[1].starts_with(b"display -p -t %1 "));
        assert_eq!(lines[2], b"capture-pane -p -e -C -J -t %1 -S -1 -E -1");
        // tmux's reply of the continue, then its output dropped until the
        // capture's last reply.
        control.feed(b"%begin 1 1 1\r\n%end 1 1 1\r\n%continue %1\r\n", &queue);
        control.feed(b"%output %1 during\r\n", &queue);
        control.feed(&capture_replies(2), &queue);
        control.feed(b"%output %1 after\r\n", &queue);
        let drawn = read(&mut output);
        let (set_back, drawn_again) = drawn.split_at(drawn.len() - CAPTURED.len() - 5);
        assert!(set_back.starts_with(b"\x1b[?1049l"));
        assert!(set_back.ends_with(b"\x1b[H\x1b[2J"));
        assert_eq!(drawn_again, [CAPTURED, b"after"].concat());
        // A pane not routed yet: its capture whole, of its history.
        control.feed(b"%output %2 held\r\n%pause %2\r\n", &queue);
        assert!(control.continue_pane(PaneId(2), 100, &queue));
        let written = queue.next().unwrap().0;
        assert!(written.ends_with(b"capture-pane -p -e -C -t %2\n"));
        assert!(
            written
                .split(|&byte| byte == b'\n')
                .any(|line| line == b"capture-pane -p -e -C -J -t %2 -S -100 -E -1")
        );
        assert_eq!(lock(&control.routes).held_bytes, 0);
        // A pane gone: it goes on alone.
        control.unroute(PaneId(3));
        assert!(control.continue_pane(PaneId(3), 100, &queue));
        assert_eq!(
            queue.next().unwrap().0,
            b"refresh-client -A '%3:continue'\n"
        );
        // Nothing after it, but what comes next.
        queue.push_command(b"next".to_vec());
        assert_eq!(queue.next().unwrap().0, b"next");
    }

    #[test]
    fn the_end_s_line_is_the_owner_s_of_tmux_s_reason_once() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        assert_eq!(control.take_end_line(), None);
        control.set_end_line(Some("ended".to_owned()));
        control.feed(b"%exit server\x1b[2J exited\r\n", &queue);
        assert_eq!(
            control.take_end_line().as_deref(),
            Some("ended (server[2J exited)")
        );
        assert_eq!(control.take_end_line(), None, "once");
        // A new control mode shows none until it is given one.
        control.set_end_line(Some("stale".to_owned()));
        control.start(&queue);
        control.feed(b"%exit\r\n", &queue);
        assert_eq!(control.take_end_line(), None);
    }

    #[test]
    fn a_start_that_failed_tells_tmux_s_words_at_its_end() {
        // An attach to a session that is gone, which ends before the owner
        // gave a line: tmux's words alone, of no control character.
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        control.feed(
            b"%begin 1 0 0\r\ncan't find session: gone\x1b[2J\r\n%error 1 0 0\r\n%exit\r\n",
            &queue,
        );
        assert_eq!(
            control.take_end_line().as_deref(),
            Some("tmux: can't find session: gone[2J")
        );
        assert_eq!(control.take_end_line(), None, "once");
        // The owner's line gives way to them, tmux's reason after them.
        control.start(&queue);
        control.set_end_line(Some("ended".to_owned()));
        control.feed(
            b"%begin 1 0 0\r\nno sessions\r\n\r\n%error 1 0 0\r\n%exit gone\r\n",
            &queue,
        );
        assert_eq!(
            control.take_end_line().as_deref(),
            Some("tmux: no sessions (gone)")
        );
        // A failed block of no words leaves the owner's line.
        control.start(&queue);
        control.set_end_line(Some("ended".to_owned()));
        control.feed(b"%begin 1 0 0\r\n%error 1 0 0\r\n%exit\r\n", &queue);
        assert_eq!(control.take_end_line().as_deref(), Some("ended"));
        // A later block's failure is not the start's.
        control.start(&queue);
        control.set_end_line(Some("ended".to_owned()));
        control.feed(FIRST, &queue);
        control.feed(b"%begin 2 1 1\r\nbad\r\n%error 2 1 1\r\n%exit\r\n", &queue);
        assert_eq!(control.take_end_line().as_deref(), Some("ended"));
    }

    #[test]
    fn a_pane_that_went_takes_nothing_and_the_end_drops_every_source() {
        let (control, queue) = (Control::default(), Queue::default());
        control.start(&queue);
        let (one, mut one_output) = source(64);
        let (two, two_output) = source(64);
        routed(&control, PaneId(1), one, &queue);
        routed(&control, PaneId(2), two, &queue);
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
        routed(&control, PaneId(3), three, &queue);
        control.feed(b"%exit\r\n", &queue);
        assert!(matches!(three_output.next(None), lokyr_pty::Next::End));
        let (four, mut four_output) = source(64);
        routed(&control, PaneId(4), four, &queue);
        assert!(matches!(four_output.next(None), lokyr_pty::Next::End));
        assert!(lock(&control.routes).sources.is_empty());
    }
}
