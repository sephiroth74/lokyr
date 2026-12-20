//! A pane whose program runs tmux's control mode, `tmux -CC`: its
//! gateway to tmux, which shows the session attached across it, and whose
//! keys detach the client or end the control mode. It keeps what tmux
//! tells of the session's windows, their panes and their layouts, which
//! the workspace shows as the tabs of a window of their own, once tmux's
//! version is one that it takes; and the panes that tmux paused, as its
//! client fell behind them, for the pane to have them go on.

use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

use lokyr_session::ControlEvent;
use lokyr_tmux::{self as tmux, Command, Event, Layout, Notification, Reply, SessionId};

use super::{PaneId, RESIZE_PACE, TabId, WindowId};

/// How far behind a pane's output, in seconds, its client may fall before
/// tmux pauses that pane, which then goes on, drawn again as tmux has it:
/// so that a pane that prints more than the client reads holds the others
/// no longer than that.
pub const PAUSE_AFTER: u32 = 5;

/// The most of a session's windows that show, in tmux's order: those past
/// it, or past [`MOST_PANES`], are left out, as each pane is a terminal.
pub const MOST_WINDOWS: usize = 256;

/// The most of a session's panes that show, of the windows that hold them.
pub const MOST_PANES: usize = 512;

/// The most characters of a name that tmux tells, a session's, a window's
/// or a pane's program's, past which it is cut: tmux bounds none, and a
/// line of 4 MiB a name, of [`MOST_WINDOWS`] and [`MOST_PANES`], would hold
/// gigabytes.
pub const MOST_NAME: usize = 256;

/// `name`, of [`MOST_NAME`] characters at most.
fn bounded(name: &str) -> String {
    name.chars().take(MOST_NAME).collect()
}

/// What a pane in tmux's control mode knows of it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gateway {
    /// The tmux session attached, its id and its name, as tmux told them.
    session: Option<(SessionId, String)>,
    /// Whether a detach was asked, which tmux's `%exit` ends.
    detaching: bool,
    /// Whether Lokyr ended the control mode of its own side.
    ended_here: bool,
    /// What the gateway knows of tmux's version.
    version: Version,
    /// The path of the socket of tmux's server, as tmux told it once its
    /// version was one that Lokyr takes.
    socket: Option<String>,
    /// The panes that tmux paused, which go on as the pane takes them.
    paused: Vec<tmux::PaneId>,
    /// The attached session's windows, as tmux told them last.
    windows: BTreeMap<tmux::WindowId, TmuxWindow>,
    /// The session's current window.
    current: Option<tmux::WindowId>,
    /// The tags of the listing under way, of `list-windows` and of
    /// `list-panes`.
    listing: Option<(u64, u64)>,
    /// Whether the listing under way told its windows already, of a reply
    /// that came, which a change told after it tells not.
    windows_listed: bool,
    /// Whether a listing was asked after the windows of the one under way,
    /// which follows it.
    relist: bool,
    /// The windows left out past [`MOST_WINDOWS`] or [`MOST_PANES`], as the
    /// last listing told them.
    left_out: BTreeSet<tmux::WindowId>,
    /// Whether the windows changed since the workspace showed them.
    pub(super) unshown: bool,
    /// What the workspace shows of them.
    pub(super) shown: Shown,
    /// The sizes that tmux was told of the windows.
    sizes: Sizes,
    /// What the replies of the commands sent, by their tags, give.
    promised: BTreeMap<u64, Promise>,
    /// The ids that Lokyr gave the tabs and the panes that tmux makes of
    /// its commands, before they show.
    pub(super) reserved: Reserved,
    /// The program in the foreground of each of tmux's panes, as tmux's
    /// subscription tells it.
    programs: BTreeMap<tmux::PaneId, String>,
    /// The path of the terminal device of each of tmux's panes, as tmux's
    /// subscription tells it.
    ttys: BTreeMap<tmux::PaneId, String>,
    /// The process id of tmux's client, the `tmux -CC` in the pane, as
    /// tmux told it.
    client: Option<u32>,
    /// Whether a pane's terminal device or the client's id came since the
    /// workspace took them.
    ttys_told: bool,
    /// Whether the next listing of the panes is the first of a session
    /// attached, whose panes tmux kept before: captured, as they show.
    capture_listed: bool,
    /// The panes to capture, of their widths, as a session's first listing
    /// told them, which the pane's owner sends.
    captures: Vec<(tmux::PaneId, u16)>,
}

/// What a gateway knows of tmux's version: asked, of the tag of its
/// command; one that it takes, which shows tmux's windows; one that it
/// refuses, older than [`tmux::OLDEST_VERSION`], as tmux told it; or none
/// that it waits for, as tmux's integration was off as tmux started.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
enum Version {
    Asked(u64),
    #[default]
    Taken,
    Refused(String),
    Off,
}

/// What a command's reply gives: the pane, or the window and its pane,
/// that it made, which show of the ids that Lokyr gave them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Promise {
    /// `split-window`'s pane, of the id of Lokyr's pane.
    Pane(PaneId),
    /// `new-window`'s window and its pane, of the ids of Lokyr's tab and
    /// pane.
    Window(TabId, PaneId),
    /// The path of the socket of tmux's server.
    Socket,
    /// The process id of tmux's client.
    Client,
}

/// The ids that Lokyr gave the tabs and the panes that tmux made of its
/// commands, by tmux's, which the workspace takes as they show: the most
/// recent [`Reserved::MOST`] of each.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Reserved {
    pub(super) panes: BTreeMap<tmux::PaneId, PaneId>,
    pub(super) tabs: BTreeMap<tmux::WindowId, TabId>,
}

impl Reserved {
    /// The most ids that wait, of tabs and of panes each, the oldest going
    /// first: as tmux's panes show at once, more than a call opens.
    const MOST: usize = 64;

    /// Notes that tmux's `pane` shows as `id`.
    fn pane(&mut self, pane: tmux::PaneId, id: PaneId) {
        self.panes.insert(pane, id);
        while self.panes.len() > Self::MOST {
            self.panes.pop_first();
        }
    }

    /// Notes that tmux's `window` shows as `tab`.
    fn tab(&mut self, window: tmux::WindowId, tab: TabId) {
        self.tabs.insert(window, tab);
        while self.tabs.len() > Self::MOST {
            self.tabs.pop_first();
        }
    }
}

/// The sizes of tmux's windows, in cells, that its client was told, those
/// that wait to be told at [`RESIZE_PACE`], and when it was told last.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Sizes {
    told: BTreeMap<tmux::WindowId, (u16, u16)>,
    held: BTreeMap<tmux::WindowId, (u16, u16)>,
    at: Option<Instant>,
}

/// A window of tmux's, as its gateway knows it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TmuxWindow {
    /// Its index in the session, which orders the tabs.
    pub index: u32,
    /// Its name.
    pub name: String,
    /// Its panes' layout.
    pub layout: Layout,
    /// Its active pane, once tmux told it.
    pub active: Option<tmux::PaneId>,
    /// Whether it is zoomed, its active pane alone showing.
    pub zoomed: bool,
}

/// What the workspace shows of a gateway's tmux: the window of its tabs, a
/// tab of each of tmux's windows and a pane of each of its panes, of the
/// window that it is in; what showed of the windows' keyboards and of the
/// session's current window, which a change of tmux's alone shows anew;
/// and the tabs and the panes that Lokyr closed, which no change of tmux's
/// opens again, nor anything once the window closed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Shown {
    pub(super) window: Option<WindowId>,
    pub(super) tabs: BTreeMap<tmux::WindowId, TabId>,
    pub(super) panes: BTreeMap<tmux::PaneId, (tmux::WindowId, PaneId)>,
    pub(super) focus: BTreeMap<tmux::WindowId, (Option<tmux::PaneId>, bool)>,
    pub(super) current: Option<tmux::WindowId>,
    pub(super) closed: bool,
    pub(super) let_go_tabs: BTreeSet<tmux::WindowId>,
    pub(super) let_go_panes: BTreeSet<tmux::PaneId>,
}

impl Gateway {
    /// The name of the tmux session attached, once tmux told it.
    pub fn session(&self) -> Option<&str> {
        self.session.as_ref().map(|(_, name)| name.as_str())
    }

    /// Whether the client's detach was asked, which tmux's `%exit` ends.
    pub fn detaching(&self) -> bool {
        self.detaching
    }

    /// Whether Lokyr ended the control mode of its own side, tmux's client
    /// running on.
    pub fn ended_here(&self) -> bool {
        self.ended_here
    }

    /// tmux's version, as it told it, if it is older than
    /// [`tmux::OLDEST_VERSION`], which Lokyr refuses: none of one that it
    /// takes, or that it waits for; empty of a tmux that tells none.
    pub fn refused(&self) -> Option<&str> {
        match &self.version {
            Version::Refused(version) => Some(version),
            _ => None,
        }
    }

    /// The path of the socket of tmux's server, once tmux told it, which
    /// another client attaches the session through.
    pub fn socket(&self) -> Option<&str> {
        self.socket.as_deref()
    }

    /// Whether tmux's integration was off as tmux started: nothing of
    /// tmux's shows, its client detached.
    pub fn off(&self) -> bool {
        self.version == Version::Off
    }

    /// Whether tmux's version is one that Lokyr takes, whose windows show.
    pub(super) fn takes(&self) -> bool {
        self.version == Version::Taken
    }

    /// Turns tmux's integration off, of a gateway that waits for tmux's
    /// version, as tmux starts: whether it did, nothing of tmux's showing
    /// from then on; one whose version came keeps showing.
    pub(super) fn turn_off(&mut self) -> bool {
        let starting = matches!(self.version, Version::Asked(_));
        if starting {
            self.version = Version::Off;
        }
        starting
    }

    /// The attached session's windows, as tmux told them last.
    pub fn windows(&self) -> &BTreeMap<tmux::WindowId, TmuxWindow> {
        &self.windows
    }

    /// The session's current window, as tmux told it last.
    pub fn current(&self) -> Option<tmux::WindowId> {
        self.current
    }

    /// Notes that the client's detach was asked.
    pub(super) fn detach(&mut self) {
        self.detaching = true;
    }

    /// Notes that Lokyr ended the control mode of its own side.
    pub(super) fn end_here(&mut self) {
        self.ended_here = true;
    }

    /// The panes that tmux paused since the last call that a window shown
    /// holds, of their widths, as their windows' layouts tell them; the
    /// others wait for a listing that shows them.
    pub(super) fn take_paused(&mut self) -> Vec<(tmux::PaneId, u16)> {
        let widths: BTreeMap<tmux::PaneId, u32> = self
            .windows
            .values()
            .flat_map(|window| window.layout.sizes())
            .map(|(pane, width, _)| (pane, width))
            .collect();
        let cells = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
        let (held, waiting) = std::mem::take(&mut self.paused)
            .into_iter()
            .partition(|pane| widths.contains_key(pane));
        self.paused = waiting;
        held.into_iter()
            .map(|pane: tmux::PaneId| (pane, cells(widths[&pane])))
            .collect()
    }

    /// Keeps `promise`, which the reply of the command of `tag` gives.
    pub(super) fn promise(&mut self, tag: u64, promise: Promise) {
        self.promised.insert(tag, promise);
    }

    /// The program in the foreground of tmux's `pane`, as tmux told it
    /// last.
    pub fn program(&self, pane: tmux::PaneId) -> Option<&str> {
        self.programs.get(&pane).map(String::as_str)
    }

    /// The path of the terminal device of tmux's `pane`, as tmux told it.
    pub(super) fn tty(&self, pane: tmux::PaneId) -> Option<&str> {
        self.ttys.get(&pane).map(String::as_str)
    }

    /// The process id of tmux's client, as tmux told it.
    pub(super) fn client(&self) -> Option<u32> {
        self.client
    }

    /// Whether a pane's terminal device or the client's id came since the
    /// last call.
    pub(super) fn take_ttys_told(&mut self) -> bool {
        std::mem::take(&mut self.ttys_told)
    }

    /// Tells tmux, through `send`, that its client has `size`, its columns
    /// and its rows, for `window`, and for the windows that it was told
    /// none for, as new ones: unless it was told that size already, or a
    /// size within [`RESIZE_PACE`] before `now`, the size then held until
    /// then, in place of one held before. Returns when to tell it, if it
    /// waits.
    pub(super) fn tell_size(
        &mut self,
        window: tmux::WindowId,
        size: (u16, u16),
        now: Instant,
        send: &mut dyn FnMut(&Command) -> Option<u64>,
    ) -> Option<Instant> {
        if self.sizes.told.get(&window) == Some(&size) {
            self.sizes.held.remove(&window);
        } else {
            self.sizes.held.insert(window, size);
        }
        self.pace(now, send)
    }

    /// Tells tmux the sizes held, through `send`, once none was told within
    /// [`RESIZE_PACE`] before `now`: returns when to tell them, if they
    /// wait.
    pub(super) fn pace(
        &mut self,
        now: Instant,
        send: &mut dyn FnMut(&Command) -> Option<u64>,
    ) -> Option<Instant> {
        let sizes = &mut self.sizes;
        if sizes.held.is_empty() {
            return None;
        }
        if let Some(at) = sizes.at
            && now < at + RESIZE_PACE
        {
            return Some(at + RESIZE_PACE);
        }
        sizes.at = Some(now);
        let mut last = None;
        for (window, size) in std::mem::take(&mut sizes.held) {
            let (columns, rows) = size;
            send(&Command::refresh_window_size(
                window,
                u32::from(columns),
                u32::from(rows),
            ));
            sizes.told.insert(window, size);
            last = Some(size);
        }
        // The client's own, which tmux gives a new window.
        if let Some((columns, rows)) = last {
            send(&Command::refresh_client_size(
                u32::from(columns),
                u32::from(rows),
            ));
        }
        None
    }

    /// Takes what tmux told of the attached session, sending through `send`
    /// what lists its windows anew as they change: whether that changed
    /// what the gateway shows, or the windows.
    fn told(&mut self, event: &Event<u64>, send: &mut dyn FnMut(&Command) -> Option<u64>) -> bool {
        match event {
            Event::Notification(notification) => self.notified(notification, send),
            Event::Reply { tag, reply } => self.replied(*tag, reply, send),
            _ => false,
        }
    }

    fn notified(
        &mut self,
        notification: &Notification,
        send: &mut dyn FnMut(&Command) -> Option<u64>,
    ) -> bool {
        match notification {
            Notification::SessionChanged { session, name } => {
                // Another session's windows, which a listing tells.
                let another = self.session.as_ref().is_none_or(|(id, _)| id != session);
                if another {
                    self.windows.clear();
                    self.left_out.clear();
                    self.current = None;
                    self.unshown = true;
                    self.capture_listed = true;
                }
                self.session = Some((*session, bounded(name)));
                self.list(send);
                // The client's subscriptions, once of each session.
                if another {
                    send(&Command::subscribe_programs());
                    send(&Command::subscribe_ttys());
                }
                true
            }
            Notification::SessionRenamed { session, name } if self.is_attached(*session) => {
                self.session = Some((*session, bounded(name)));
                true
            }
            Notification::SessionWindowChanged { session, window }
                if self.is_attached(*session) =>
            {
                self.current = Some(*window);
                self.changed()
            }
            // A window's panes come of a listing, as tmux tells no layout
            // of a window of one pane.
            Notification::WindowAdd { .. } => {
                self.list(send);
                false
            }
            // A listing tells whether the window went: tmux tells a window
            // that moved within the session closed, as it left its place.
            Notification::WindowClose { window } => {
                if self.windows.contains_key(window) {
                    self.list(send);
                }
                false
            }
            Notification::WindowRenamed { window, name } => match self.windows.get_mut(window) {
                Some(known) => {
                    known.name = bounded(name);
                    self.changed()
                }
                None => false,
            },
            // A window whose panes would pass the bound is left out.
            Notification::LayoutChange { window, layout, .. }
                if self.windows.contains_key(window)
                    && self.panes_but(*window) + layout.panes().len() > MOST_PANES =>
            {
                self.windows.remove(window);
                self.left_out.insert(*window);
                if self.current == Some(*window) {
                    self.current = None;
                }
                self.changed()
            }
            Notification::LayoutChange {
                window,
                layout,
                flags,
                ..
            } => match self.windows.get_mut(window) {
                Some(known) => {
                    known.layout = layout.clone();
                    known.zoomed = flags.contains('Z');
                    if known
                        .active
                        .is_some_and(|pane| !layout.panes().contains(&pane))
                    {
                        known.active = None;
                    }
                    self.changed()
                }
                None => {
                    if !self.left_out.contains(window) {
                        self.list(send);
                    }
                    false
                }
            },
            Notification::SubscriptionChanged {
                name,
                pane: Some(pane),
                value,
                ..
            } if name == tmux::PROGRAMS => {
                // Of no control character, as the subscription asks.
                if self.holds(*pane) {
                    let program = value
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(MOST_NAME)
                        .collect();
                    self.programs.insert(*pane, program);
                }
                false
            }
            // A pane's terminal, which tmux tells once: of a pane that the
            // windows hold, or of one that a listing under way may bring,
            // as many as the panes shown.
            Notification::SubscriptionChanged {
                name,
                pane: Some(pane),
                value,
                ..
            } if name == tmux::TTYS => {
                if let Some(tty) = tmux::tty_of(value)
                    && (self.holds(*pane) || self.ttys.len() < MOST_PANES)
                {
                    self.ttys.insert(*pane, tty);
                    self.ttys_told = true;
                }
                false
            }
            // A pane that no window shows waits to be captured and
            // continued until one does, as many as the panes shown.
            Notification::Pause { pane } => {
                if !self.paused.contains(pane) && self.paused.len() < MOST_PANES {
                    self.paused.push(*pane);
                }
                false
            }
            Notification::WindowPaneChanged { window, pane } => {
                match self.windows.get_mut(window) {
                    Some(known) => {
                        known.active = Some(*pane);
                        self.changed()
                    }
                    None => false,
                }
            }
            _ => false,
        }
    }

    /// Takes the reply of the command of `tag`, if it is the version's,
    /// the listing's, or one that a promise waits for; a version that
    /// Lokyr takes asks, through `send`, the path of the server's socket.
    fn replied(
        &mut self,
        tag: u64,
        reply: &Reply,
        send: &mut dyn FnMut(&Command) -> Option<u64>,
    ) -> bool {
        if self.version == Version::Asked(tag) {
            // A tmux that cannot tell is taken, as its control mode runs.
            let version = (!reply.failed).then(|| tmux::version_of(&reply.lines));
            self.version = match version {
                Some(version) if !tmux::takes_version(&version) => Version::Refused(version),
                _ => Version::Taken,
            };
            if self.takes() {
                if let Some(tag) = send(&Command::socket_path()) {
                    self.promise(tag, Promise::Socket);
                }
                if let Some(tag) = send(&Command::client_pid()) {
                    self.promise(tag, Promise::Client);
                }
            }
            return self.changed();
        }
        if let Some(promise) = self.promised.remove(&tag) {
            if !reply.failed {
                match promise {
                    Promise::Pane(id) => {
                        if let Some(pane) = tmux::new_pane_of(&reply.lines) {
                            self.reserved.pane(pane, id);
                        }
                    }
                    Promise::Window(tab, id) => {
                        if let Some((window, pane)) = tmux::new_window_of(&reply.lines) {
                            self.reserved.tab(window, tab);
                            self.reserved.pane(pane, id);
                        }
                    }
                    Promise::Socket => self.socket = tmux::socket_path_of(&reply.lines),
                    Promise::Client => {
                        self.client = tmux::client_pid_of(&reply.lines);
                        self.ttys_told = true;
                    }
                }
            }
            return false;
        }
        let Some((windows, panes)) = self.listing else {
            return false;
        };
        if tag == windows {
            let listed = (!reply.failed)
                .then(|| tmux::windows_of(&reply.lines))
                .flatten();
            let Some(listed) = listed else {
                self.listed(send);
                return false;
            };
            self.windows_listed = true;
            // Each window's keyboard and zoom as they were, until the
            // panes' listing tells them; those past the bounds left out.
            let mut known = BTreeMap::new();
            let mut left_out = BTreeSet::new();
            let mut shown_panes = 0;
            for window in listed {
                let before = self.windows.get(&window.window);
                let panes = window.layout.panes();
                if known.len() == MOST_WINDOWS || shown_panes + panes.len() > MOST_PANES {
                    left_out.insert(window.window);
                    continue;
                }
                shown_panes += panes.len();
                if window.active {
                    self.current = Some(window.window);
                }
                known.insert(
                    window.window,
                    TmuxWindow {
                        index: window.index,
                        name: bounded(&window.name),
                        active: before
                            .and_then(|before| before.active)
                            .filter(|pane| panes.contains(pane)),
                        zoomed: before.is_some_and(|before| before.zoomed),
                        layout: window.layout,
                    },
                );
            }
            self.windows = known;
            self.left_out = left_out;
            // The programs of the panes that went go with them.
            let panes: BTreeSet<tmux::PaneId> = self
                .windows
                .values()
                .flat_map(|window| window.layout.panes())
                .collect();
            self.programs.retain(|pane, _| panes.contains(pane));
            self.ttys.retain(|pane, _| panes.contains(pane));
            return self.changed();
        }
        if tag != panes {
            return false;
        }
        self.listed(send);
        let Some(listed) = (!reply.failed)
            .then(|| tmux::panes_of(&reply.lines))
            .flatten()
        else {
            return false;
        };
        for pane in listed {
            if let Some(window) = self.windows.get_mut(&pane.window) {
                window.zoomed = pane.zoomed;
                if pane.active {
                    window.active = Some(pane.pane);
                }
            }
        }
        if std::mem::take(&mut self.capture_listed) {
            let cells = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
            self.captures = self
                .windows
                .values()
                .flat_map(|window| window.layout.sizes())
                .map(|(pane, width, _)| (pane, cells(width)))
                .collect();
        }
        self.changed()
    }

    /// The panes to capture, of their widths, once: those that tmux kept
    /// before the session attached, as its first listing told them, once
    /// tmux's version is one that Lokyr takes.
    pub(super) fn take_captures(&mut self) -> Vec<(tmux::PaneId, u16)> {
        if !self.takes() {
            return Vec::new();
        }
        std::mem::take(&mut self.captures)
    }

    /// Whether a listing of the windows is under way.
    pub(super) fn lists(&self) -> bool {
        self.listing.is_some()
    }

    /// Lists the session's windows and their panes anew.
    /// A listing under way tells what changed before its windows' reply,
    /// as tmux writes its notifications and its replies in the order of
    /// what they tell: one is asked again after it alone of a change told
    /// between its two replies.
    fn list(&mut self, send: &mut dyn FnMut(&Command) -> Option<u64>) {
        if self.listing.is_some() {
            self.relist |= self.windows_listed;
            return;
        }
        let windows = send(&Command::list_windows());
        let panes = send(&Command::list_panes());
        self.listing = windows.zip(panes);
        self.windows_listed = false;
    }

    /// The listing under way ended: the one asked after its windows is
    /// sent.
    fn listed(&mut self, send: &mut dyn FnMut(&Command) -> Option<u64>) {
        self.listing = None;
        self.windows_listed = false;
        if std::mem::take(&mut self.relist) {
            self.list(send);
        }
    }

    /// How many panes the windows shown but `window` hold.
    fn panes_but(&self, window: tmux::WindowId) -> usize {
        self.windows
            .iter()
            .filter(|(id, _)| **id != window)
            .map(|(_, known)| known.layout.panes().len())
            .sum()
    }

    /// Whether a window shown holds `pane`.
    fn holds(&self, pane: tmux::PaneId) -> bool {
        self.windows
            .values()
            .any(|window| window.layout.panes().contains(&pane))
    }

    /// Whether `session` is the one attached.
    fn is_attached(&self, session: SessionId) -> bool {
        self.session.as_ref().is_some_and(|(id, _)| *id == session)
    }

    /// Notes that the windows changed, for the workspace to show: true.
    fn changed(&mut self) -> bool {
        self.unshown = true;
        true
    }
}

/// Takes `events` of a pane's control mode into its `gateway`, sending
/// tmux through `send` what asks its version and has it pause the panes
/// that the client falls behind, as the control mode starts, and what
/// lists its windows as they change, or as what tmux told was lost:
/// whether what it shows changed, as the control mode started, ended,
/// tmux told its version, named the session attached, or its windows
/// changed.
pub(super) fn take(
    gateway: &mut Option<Gateway>,
    send: &mut dyn FnMut(&Command) -> Option<u64>,
    events: &[ControlEvent],
) -> bool {
    let mut changed = false;
    for event in events {
        match event {
            ControlEvent::Started => {
                let version = send(&Command::version()).map_or(Version::Taken, Version::Asked);
                send(&Command::pause_after(PAUSE_AFTER));
                *gateway = Some(Gateway {
                    version,
                    ..Gateway::default()
                });
                changed = true;
            }
            ControlEvent::Told(event) => {
                changed |= gateway
                    .as_mut()
                    .is_some_and(|gateway| gateway.told(event, send));
            }
            // What tmux told was dropped as the app fell behind: its
            // windows are listed anew.
            ControlEvent::Lost => {
                if let Some(gateway) = gateway.as_mut() {
                    gateway.list(send);
                }
            }
            ControlEvent::Ended => {
                changed |= gateway.take().is_some();
            }
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notification(notification: Notification) -> ControlEvent {
        ControlEvent::Told(Event::Notification(notification))
    }

    /// A tmux that takes the commands sent, each of the next tag.
    #[derive(Default)]
    struct Sent(Vec<String>);

    impl Sent {
        fn send(&mut self) -> impl FnMut(&Command) -> Option<u64> + '_ {
            |command| {
                self.0.push(command.line().to_owned());
                Some(self.0.len() as u64 - 1)
            }
        }
    }

    /// A layout's text of `body`, its checksum first.
    pub(crate) fn layout(body: &str) -> String {
        format!("{:04x},{body}", tmux::checksum(body.as_bytes()))
    }

    fn reply(tag: u64, lines: &[String]) -> ControlEvent {
        ControlEvent::Told(Event::Reply {
            tag,
            reply: Reply {
                guard: tmux::Guard {
                    time: 1,
                    number: tag,
                    flags: 1,
                },
                failed: false,
                lines: lines.iter().map(|line| line.as_bytes().to_vec()).collect(),
                cut: false,
            },
        })
    }

    #[test]
    fn a_window_s_size_is_told_once_at_the_pace_of_the_last_held() {
        let mut gateway = Gateway::default();
        let mut sent = Sent::default();
        let (one, two) = (tmux::WindowId(1), tmux::WindowId(2));
        let start = Instant::now();
        assert_eq!(
            gateway.tell_size(one, (100, 30), start, &mut sent.send()),
            None
        );
        assert_eq!(
            sent.0,
            ["refresh-client -C @1:100x30", "refresh-client -C 100x30"]
        );
        // The same size again tells nothing.
        let soon = start + RESIZE_PACE / 2;
        assert_eq!(
            gateway.tell_size(one, (100, 30), soon, &mut sent.send()),
            None
        );
        assert_eq!(sent.0.len(), 2);
        // Sizes within the pace wait, the last held of each window.
        let due = Some(start + RESIZE_PACE);
        assert_eq!(
            gateway.tell_size(one, (90, 30), soon, &mut sent.send()),
            due
        );
        assert_eq!(
            gateway.tell_size(one, (80, 30), soon, &mut sent.send()),
            due
        );
        assert_eq!(
            gateway.tell_size(two, (70, 20), soon, &mut sent.send()),
            due
        );
        assert_eq!(gateway.pace(soon, &mut sent.send()), due);
        assert_eq!(sent.0.len(), 2);
        assert_eq!(gateway.pace(start + RESIZE_PACE, &mut sent.send()), None);
        assert_eq!(
            sent.0[2..],
            [
                "refresh-client -C @1:80x30",
                "refresh-client -C @2:70x20",
                "refresh-client -C 70x20"
            ]
        );
        // A size held back to the one told goes untold.
        let later = start + RESIZE_PACE * 3 / 2;
        assert!(
            gateway
                .tell_size(one, (60, 30), later, &mut sent.send())
                .is_some()
        );
        assert_eq!(
            gateway.tell_size(one, (80, 30), later, &mut sent.send()),
            None
        );
        assert_eq!(
            gateway.pace(start + RESIZE_PACE * 3, &mut sent.send()),
            None
        );
        assert_eq!(sent.0.len(), 5);
    }

    #[test]
    fn a_gateway_lasts_from_the_start_to_the_end_of_its_session_s_name() {
        let mut gateway = None;
        let mut sent = Sent::default();
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionsChanged)]
        ));
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[ControlEvent::Started]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), None);
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::SessionChanged {
                    session: SessionId(1),
                    name: "work".to_owned(),
                }),
                notification(Notification::WindowAdd {
                    window: tmux::WindowId(1),
                }),
            ]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), Some("work"));
        // Another session's rename is not the attached one's.
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionRenamed {
                session: SessionId(2),
                name: "other".to_owned(),
            })]
        ));
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionRenamed {
                session: SessionId(1),
                name: "renamed".to_owned(),
            })]
        ));
        assert_eq!(gateway.as_ref().and_then(Gateway::session), Some("renamed"));
        assert!(take(&mut gateway, &mut sent.send(), &[ControlEvent::Ended]));
        assert_eq!(gateway, None);
    }

    #[test]
    fn notifications_lost_list_tmux_s_windows_anew() {
        let mut gateway = None;
        let mut sent = Sent::default();
        // Of no control mode, nothing to list.
        take(&mut gateway, &mut sent.send(), &[ControlEvent::Lost]);
        assert!(sent.0.is_empty());
        take(&mut gateway, &mut sent.send(), &[ControlEvent::Started]);
        let started = sent.0.len();
        take(&mut gateway, &mut sent.send(), &[ControlEvent::Lost]);
        assert_eq!(
            sent.0[started..],
            [
                Command::list_windows().line().to_owned(),
                Command::list_panes().line().to_owned()
            ]
        );
    }

    #[test]
    fn a_control_mode_that_starts_and_ends_in_one_batch_changes_the_pane() {
        let mut gateway = None;
        assert!(take(
            &mut gateway,
            &mut Sent::default().send(),
            &[ControlEvent::Started, ControlEvent::Ended]
        ));
        assert_eq!(gateway, None);
    }

    /// A gateway attached to a session of two windows, the first of two
    /// panes side by side, zoomed, the second current, of one pane, of
    /// tmux 3.8a.
    fn attached(sent: &mut Sent) -> Option<Gateway> {
        let mut gateway = None;
        take(
            &mut gateway,
            &mut sent.send(),
            &[
                ControlEvent::Started,
                notification(Notification::SessionChanged {
                    session: SessionId(0),
                    name: "work".to_owned(),
                }),
            ],
        );
        assert_eq!(
            sent.0,
            [
                Command::version().line(),
                Command::pause_after(PAUSE_AFTER).line(),
                Command::list_windows().line(),
                Command::list_panes().line(),
                Command::subscribe_programs().line(),
                Command::subscribe_ttys().line()
            ]
        );
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[reply(0, &["3.8a".to_owned()])]
        ));
        let windows = [
            format!(
                "@0 0 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 1 1 80 24 {} two words", layout("80x24,0,0,2")),
        ];
        let panes = ["@0 %0 0 1", "@0 %1 1 1", "@1 %2 1 0"].map(str::to_owned);
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[reply(2, &windows), reply(3, &panes)]
        ));
        // The server's socket and the client's id, asked once the version
        // came.
        assert_eq!(sent.0[6], Command::socket_path().line());
        assert_eq!(sent.0[7], Command::client_pid().line());
        assert_eq!(gateway.as_ref().unwrap().socket(), None);
        assert_eq!(gateway.as_ref().unwrap().client(), None);
        take(
            &mut gateway,
            &mut sent.send(),
            &[
                reply(6, &["/private/tmp/tmux-501/default".to_owned()]),
                reply(7, &["4321".to_owned()]),
            ],
        );
        let known = gateway.as_mut().unwrap();
        assert_eq!(known.socket(), Some("/private/tmp/tmux-501/default"));
        assert_eq!(known.client(), Some(4321));
        assert!(known.take_ttys_told());
        assert!(!known.take_ttys_told());
        gateway
    }

    /// A window's line of `list-windows`, of `panes` panes in a row, its
    /// first `first`.
    fn row_window(window: u32, first: u32, panes: u32) -> String {
        let width = 2 * panes - 1;
        let cells: Vec<String> = (0..panes)
            .map(|n| format!("1x1,{},0,{}", 2 * n, first + n))
            .collect();
        let body = if panes == 1 {
            format!("1x1,0,0,{first}")
        } else {
            format!("{width}x1,0,0{{{}}}", cells.join(","))
        };
        format!("@{window} {window} 0 {width} 1 {} w", layout(&body))
    }

    /// Answers the listing under way of `windows` and no panes.
    fn listed(gateway: &mut Option<Gateway>, sent: &mut Sent, windows: &[String]) {
        let (windows_tag, panes_tag) = gateway.as_ref().unwrap().listing.unwrap();
        take(
            gateway,
            &mut sent.send(),
            &[reply(windows_tag, windows), reply(panes_tag, &[])],
        );
    }

    #[test]
    fn windows_past_their_bound_are_left_out_and_heard_not() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let add = notification(Notification::WindowAdd {
            window: tmux::WindowId(9),
        });
        take(&mut gateway, &mut sent.send(), &[add]);
        let count = u32::try_from(MOST_WINDOWS).unwrap() + 44;
        let windows: Vec<String> = (0..count).map(|n| row_window(n, n, 1)).collect();
        listed(&mut gateway, &mut sent, &windows);
        let known = gateway.as_ref().unwrap();
        assert_eq!(known.windows().len(), MOST_WINDOWS);
        assert_eq!(known.left_out.len(), 44);
        // A left-out window's change asks no listing; its pane's program
        // is not kept, and its pause waits.
        let before = sent.0.len();
        let last = tmux::WindowId(count - 1);
        let pane = tmux::PaneId(count - 1);
        take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::LayoutChange {
                    window: last,
                    layout: Layout::parse(&layout(&format!("1x1,0,0,{}", pane.0))).unwrap(),
                    visible: None,
                    flags: String::new(),
                }),
                notification(Notification::SubscriptionChanged {
                    name: tmux::PROGRAMS.to_owned(),
                    session: SessionId(0),
                    window: Some(last),
                    pane: Some(pane),
                    value: "vim".to_owned(),
                }),
                notification(Notification::Pause { pane }),
            ],
        );
        assert_eq!(sent.0.len(), before);
        let known = gateway.as_mut().unwrap();
        assert_eq!(known.program(pane), None);
        assert_eq!(known.take_paused(), []);
        assert_eq!(known.paused, [pane]);
    }

    #[test]
    fn panes_past_their_bound_leave_their_windows_out() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let add = notification(Notification::WindowAdd {
            window: tmux::WindowId(9),
        });
        take(&mut gateway, &mut sent.send(), &[add]);
        let windows: Vec<String> = (0..3).map(|n| row_window(n, 200 * n, 200)).collect();
        listed(&mut gateway, &mut sent, &windows);
        let known = gateway.as_ref().unwrap();
        assert_eq!(
            known.windows().keys().copied().collect::<Vec<_>>(),
            [tmux::WindowId(0), tmux::WindowId(1)]
        );
        assert_eq!(known.left_out, BTreeSet::from([tmux::WindowId(2)]));
        // A window that grows past the bound is left out too.
        let grown = row_window(0, 1000, 313);
        let grown = grown.split(' ').nth(5).unwrap();
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::LayoutChange {
                window: tmux::WindowId(0),
                layout: Layout::parse(grown).unwrap(),
                visible: None,
                flags: String::new(),
            })]
        ));
        let known = gateway.as_ref().unwrap();
        assert_eq!(
            known.windows().keys().copied().collect::<Vec<_>>(),
            [tmux::WindowId(1)]
        );
        assert!(known.left_out.contains(&tmux::WindowId(0)));
    }

    #[test]
    fn a_change_told_between_a_listing_s_replies_lists_again_after_it() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let add = |window| {
            notification(Notification::WindowAdd {
                window: tmux::WindowId(window),
            })
        };
        take(&mut gateway, &mut sent.send(), &[add(9)]);
        // A change before the windows' reply is the listing's own.
        take(&mut gateway, &mut sent.send(), &[add(10)]);
        let (windows_tag, panes_tag) = gateway.as_ref().unwrap().listing.unwrap();
        let before = sent.0.len();
        let windows = [row_window(0, 0, 1)];
        take(
            &mut gateway,
            &mut sent.send(),
            &[reply(windows_tag, &windows), add(11)],
        );
        assert_eq!(sent.0.len(), before, "none while one is under way");
        take(&mut gateway, &mut sent.send(), &[reply(panes_tag, &[])]);
        assert_eq!(
            sent.0[before..],
            [
                Command::list_windows().line().to_owned(),
                Command::list_panes().line().to_owned()
            ]
        );
    }

    #[test]
    fn tmux_s_integration_turns_off_as_tmux_starts_and_never_once_attached() {
        let mut sent = Sent::default();
        let mut gateway = None;
        take(&mut gateway, &mut sent.send(), &[ControlEvent::Started]);
        // Off as it waits for the version: the version that comes, and the
        // windows listed, show nothing.
        assert!(gateway.as_mut().unwrap().turn_off());
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionChanged {
                session: SessionId(0),
                name: "work".to_owned(),
            })],
        );
        let windows = [format!("@0 0 1 80 24 {} one", layout("80x24,0,0,0"))];
        take(
            &mut gateway,
            &mut sent.send(),
            &[
                reply(0, &["3.8a".to_owned()]),
                reply(2, &windows),
                reply(3, &["@0 %0 1 0".to_owned()]),
            ],
        );
        let known = gateway.as_mut().unwrap();
        assert!(known.off() && !known.takes() && known.refused().is_none());
        assert_eq!(known.take_captures(), []);
        // Once attached, it stays on.
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let known = gateway.as_mut().unwrap();
        assert!(!known.turn_off());
        assert!(!known.off() && known.takes());
    }

    #[test]
    fn a_version_before_3_2_is_refused_and_one_from_it_taken() {
        let started = |sent: &mut Sent| {
            let mut gateway = None;
            take(&mut gateway, &mut sent.send(), &[ControlEvent::Started]);
            gateway
        };
        let mut sent = Sent::default();
        let mut gateway = started(&mut sent);
        let known = gateway.as_ref().unwrap();
        assert!(!known.takes() && known.refused().is_none(), "asked");
        // Listed before the version came: captured not yet.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionChanged {
                session: SessionId(0),
                name: "work".to_owned(),
            })],
        );
        let windows = [format!("@0 0 1 80 24 {} one", layout("80x24,0,0,0"))];
        take(
            &mut gateway,
            &mut sent.send(),
            &[reply(2, &windows), reply(3, &["@0 %0 1 0".to_owned()])],
        );
        assert_eq!(gateway.as_mut().unwrap().take_captures(), []);
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[reply(0, &["3.1c".to_owned()])]
        ));
        let known = gateway.as_mut().unwrap();
        assert_eq!(known.refused(), Some("3.1c"));
        assert!(!known.takes());
        assert_eq!(known.take_captures(), []);
        // A tmux of no version's format tells an empty line.
        let mut sent = Sent::default();
        let mut gateway = started(&mut sent);
        take(
            &mut gateway,
            &mut sent.send(),
            &[reply(0, &[String::new()])],
        );
        assert_eq!(gateway.as_ref().unwrap().refused(), Some(""));
        // 3.2 is taken, and a version that tmux could not tell too, the
        // panes listed before it captured as it comes.
        for version in [reply(0, &["3.2".to_owned()]), {
            let ControlEvent::Told(Event::Reply { tag, mut reply }) = reply(0, &["3.0".to_owned()])
            else {
                unreachable!()
            };
            reply.failed = true;
            ControlEvent::Told(Event::Reply { tag, reply })
        }] {
            let mut sent = Sent::default();
            let mut gateway = started(&mut sent);
            take(
                &mut gateway,
                &mut sent.send(),
                &[notification(Notification::SessionChanged {
                    session: SessionId(0),
                    name: "work".to_owned(),
                })],
            );
            take(
                &mut gateway,
                &mut sent.send(),
                &[reply(2, &windows), reply(3, &["@0 %0 1 0".to_owned()])],
            );
            take(&mut gateway, &mut sent.send(), &[version]);
            let known = gateway.as_mut().unwrap();
            assert!(known.takes() && known.refused().is_none());
            assert_eq!(known.take_captures(), [(tmux::PaneId(0), 80)]);
        }
    }

    #[test]
    fn a_paused_pane_is_taken_once_of_its_width() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let pause = |pane| {
            notification(Notification::Pause {
                pane: tmux::PaneId(pane),
            })
        };
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[pause(1), pause(1), pause(7)]
        ));
        let known = gateway.as_mut().unwrap();
        // A pane that no window shows waits for one that does.
        assert_eq!(known.take_paused(), [(tmux::PaneId(1), 39)]);
        assert_eq!(known.take_paused(), [], "once");
        assert_eq!(known.paused, [tmux::PaneId(7)]);
    }

    #[test]
    fn a_pane_s_terminal_is_kept_as_tmux_tells_it_and_goes_with_its_pane() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let tty = |pane: u32, value: &str| {
            notification(Notification::SubscriptionChanged {
                name: tmux::TTYS.to_owned(),
                session: SessionId(0),
                window: Some(tmux::WindowId(0)),
                pane: Some(tmux::PaneId(pane)),
                value: value.to_owned(),
            })
        };
        // A device's path alone; one of a pane that a listing under way
        // may bring kept until a listing tells it gone.
        take(
            &mut gateway,
            &mut sent.send(),
            &[
                tty(0, "/dev/ttys004"),
                tty(1, "/etc/passwd"),
                tty(7, "/dev/ttys009"),
            ],
        );
        let known = gateway.as_mut().unwrap();
        assert!(known.take_ttys_told());
        assert_eq!(known.tty(tmux::PaneId(0)), Some("/dev/ttys004"));
        assert_eq!(known.tty(tmux::PaneId(1)), None);
        assert_eq!(known.tty(tmux::PaneId(7)), Some("/dev/ttys009"));
        // A value that is no device's tells nothing new.
        take(&mut gateway, &mut sent.send(), &[tty(2, "")]);
        assert!(!gateway.as_mut().unwrap().take_ttys_told());
        // The next listing, of the panes there are: pane 7's goes.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowAdd {
                window: tmux::WindowId(9),
            })],
        );
        let windows = [
            format!(
                "@0 0 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 1 1 80 24 {} two words", layout("80x24,0,0,2")),
        ];
        listed(&mut gateway, &mut sent, &windows);
        let known = gateway.as_ref().unwrap();
        assert_eq!(known.tty(tmux::PaneId(0)), Some("/dev/ttys004"));
        assert_eq!(known.tty(tmux::PaneId(7)), None);
    }

    #[test]
    fn a_pane_s_terminals_are_held_as_many_as_the_panes_shown() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let told: Vec<ControlEvent> = (100..100 + u32::try_from(MOST_PANES).unwrap() + 10)
            .map(|pane| {
                notification(Notification::SubscriptionChanged {
                    name: tmux::TTYS.to_owned(),
                    session: SessionId(0),
                    window: None,
                    pane: Some(tmux::PaneId(pane)),
                    value: format!("/dev/ttys{pane}"),
                })
            })
            .collect();
        take(&mut gateway, &mut sent.send(), &told);
        assert_eq!(gateway.as_ref().unwrap().ttys.len(), MOST_PANES);
        // A pane that the windows hold is kept past the bound.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SubscriptionChanged {
                name: tmux::TTYS.to_owned(),
                session: SessionId(0),
                window: Some(tmux::WindowId(1)),
                pane: Some(tmux::PaneId(2)),
                value: "/dev/ttys002".to_owned(),
            })],
        );
        assert_eq!(
            gateway.as_ref().unwrap().tty(tmux::PaneId(2)),
            Some("/dev/ttys002")
        );
    }

    #[test]
    fn a_listing_tells_the_windows_their_panes_and_the_current_one() {
        let mut sent = Sent::default();
        let gateway = attached(&mut sent).unwrap();
        assert!(gateway.unshown);
        assert_eq!(gateway.current(), Some(tmux::WindowId(1)));
        let windows = gateway.windows();
        let first = &windows[&tmux::WindowId(0)];
        assert_eq!((first.index, first.name.as_str()), (0, "editor"));
        assert_eq!(first.layout.panes(), [tmux::PaneId(0), tmux::PaneId(1)]);
        assert_eq!((first.active, first.zoomed), (Some(tmux::PaneId(1)), true));
        let second = &windows[&tmux::WindowId(1)];
        assert_eq!((second.index, second.name.as_str()), (1, "two words"));
        assert_eq!(
            (second.active, second.zoomed),
            (Some(tmux::PaneId(2)), false)
        );
    }

    #[test]
    fn a_session_s_first_listing_alone_tells_the_panes_to_capture() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let captures = |gateway: &mut Option<Gateway>| gateway.as_mut().unwrap().take_captures();
        let (zero, one, two) = (tmux::PaneId(0), tmux::PaneId(1), tmux::PaneId(2));
        assert_eq!(captures(&mut gateway), [(zero, 40), (one, 39), (two, 80)]);
        assert_eq!(captures(&mut gateway), [], "once");
        // A window added later lists the panes anew, whose new pane prints
        // from its start: none captured.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowAdd {
                window: tmux::WindowId(2),
            })],
        );
        let windows = [
            format!("@1 1 1 80 24 {} two words", layout("80x24,0,0,2")),
            format!("@2 2 0 80 24 {} new", layout("80x24,0,0,3")),
        ];
        let panes = ["@1 %2 1 0", "@2 %3 1 0"].map(str::to_owned);
        take(
            &mut gateway,
            &mut sent.send(),
            &[reply(8, &windows), reply(9, &panes)],
        );
        assert_eq!(gateway.as_ref().unwrap().windows().len(), 2);
        assert_eq!(captures(&mut gateway), []);
        // The same session told again keeps its panes.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionChanged {
                session: SessionId(0),
                name: "work".to_owned(),
            })],
        );
        take(
            &mut gateway,
            &mut sent.send(),
            &[reply(10, &windows), reply(11, &panes)],
        );
        assert_eq!(captures(&mut gateway), []);
        // Another session's panes, kept before it attached, are captured
        // of the first listing that succeeds.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionChanged {
                session: SessionId(1),
                name: "other".to_owned(),
            })],
        );
        let failed = ControlEvent::Told(Event::Reply {
            tag: 12,
            reply: Reply {
                guard: tmux::Guard {
                    time: 1,
                    number: 12,
                    flags: 1,
                },
                failed: true,
                lines: Vec::new(),
                cut: false,
            },
        });
        take(&mut gateway, &mut sent.send(), &[failed]);
        assert_eq!(captures(&mut gateway), []);
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowAdd {
                window: tmux::WindowId(5),
            })],
        );
        let windows = [format!("@5 0 1 120 40 {} far", layout("120x40,0,0,9"))];
        take(
            &mut gateway,
            &mut sent.send(),
            &[reply(16, &windows), reply(17, &["@5 %9 1 0".to_owned()])],
        );
        assert_eq!(captures(&mut gateway), [(tmux::PaneId(9), 120)]);
        // The tags of the replies above.
        assert_eq!(
            &sent.0[12..18],
            [
                Command::list_windows().line(),
                Command::list_panes().line(),
                Command::subscribe_programs().line(),
                Command::subscribe_ttys().line(),
                Command::list_windows().line(),
                Command::list_panes().line(),
            ]
        );
    }

    #[test]
    fn the_windows_follow_what_tmux_tells() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let window = tmux::WindowId(1);
        // A split of the second window, its new pane active.
        let split = Layout::parse(&layout("80x24,0,0[80x12,0,0,2,80x11,0,13,3]")).unwrap();
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::WindowPaneChanged {
                    window,
                    pane: tmux::PaneId(3),
                }),
                notification(Notification::LayoutChange {
                    window,
                    layout: split.clone(),
                    visible: Some(split.clone()),
                    flags: "*".to_owned(),
                }),
                notification(Notification::WindowRenamed {
                    window,
                    name: "logs".to_owned(),
                }),
                notification(Notification::SessionWindowChanged {
                    session: SessionId(0),
                    window: tmux::WindowId(0),
                }),
            ]
        ));
        let known = &gateway.as_ref().unwrap().windows()[&window];
        assert_eq!(known.layout, split);
        assert_eq!(known.active, Some(tmux::PaneId(3)));
        assert_eq!(known.name, "logs");
        // A name past the bound, cut to it.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowRenamed {
                window,
                name: "x".repeat(MOST_NAME * 64),
            })],
        );
        let known = &gateway.as_ref().unwrap().windows()[&window];
        assert_eq!(known.name, "x".repeat(MOST_NAME));
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowRenamed {
                window,
                name: "logs".to_owned(),
            })],
        );
        assert_eq!(gateway.as_ref().unwrap().current(), Some(tmux::WindowId(0)));
        // Another session's current window is not this one's.
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SessionWindowChanged {
                session: SessionId(5),
                window,
            })]
        ));
        // A window added lists them anew; a layout of a window not known
        // waits for it.
        sent.0.clear();
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::WindowAdd {
                    window: tmux::WindowId(2),
                }),
                notification(Notification::LayoutChange {
                    window: tmux::WindowId(2),
                    layout: split.clone(),
                    visible: None,
                    flags: String::new(),
                }),
            ]
        ));
        assert_eq!(
            sent.0,
            [Command::list_windows().line(), Command::list_panes().line()]
        );
        // A window closed goes once a listing tells it gone: the one under
        // way, whose reply comes after the close.
        sent.0.clear();
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowClose { window })]
        ));
        assert!(sent.0.is_empty(), "{:?}", sent.0);
        let windows = [format!(
            "@0 0 1 80 24 {} editor",
            layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
        )];
        let panes = ["@0 %0 0 1", "@0 %1 1 1"].map(str::to_owned);
        let (windows_tag, panes_tag) = gateway.as_ref().unwrap().listing.unwrap();
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[reply(windows_tag, &windows), reply(panes_tag, &panes)]
        ));
        assert!(!gateway.as_ref().unwrap().windows().contains_key(&window));
        assert!(sent.0.is_empty(), "{:?}", sent.0);
    }

    #[test]
    fn a_window_that_moved_within_the_session_stays() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        sent.0.clear();
        let window = tmux::WindowId(0);
        // tmux 3.8a tells a window that moves as added, then closed.
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[
                notification(Notification::WindowAdd { window }),
                notification(Notification::WindowClose { window }),
            ]
        ));
        let windows = [
            format!("@1 0 1 80 24 {} two words", layout("80x24,0,0,2")),
            format!(
                "@0 1 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
        ];
        let panes = ["@1 %2 1 0", "@0 %0 0 1", "@0 %1 1 1"].map(str::to_owned);
        // One listing, of the tags after the cleared ones, which tells
        // both.
        assert_eq!(sent.0.len(), 2);
        assert!(take(
            &mut gateway,
            &mut sent.send(),
            &[reply(0, &windows), reply(1, &panes)]
        ));
        assert_eq!(sent.0.len(), 2);
        let known = gateway.as_ref().unwrap().windows();
        assert_eq!(known[&window].index, 1);
        assert_eq!(known[&tmux::WindowId(1)].index, 0);
    }

    #[test]
    fn a_pane_s_program_follows_its_subscription_and_goes_with_it() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let program = |gateway: &Option<Gateway>, pane| {
            gateway
                .as_ref()
                .unwrap()
                .program(tmux::PaneId(pane))
                .map(str::to_owned)
        };
        let changed = |pane: u32, value: &str| {
            notification(Notification::SubscriptionChanged {
                name: tmux::PROGRAMS.to_owned(),
                session: SessionId(0),
                window: Some(tmux::WindowId(1)),
                pane: Some(tmux::PaneId(pane)),
                value: value.to_owned(),
            })
        };
        // A name of control characters, which a tmux of the subscription's
        // format never tells, of none of them.
        take(
            &mut gateway,
            &mut sent.send(),
            &[changed(2, "v\u{1b}i\tm\u{7f}")],
        );
        assert_eq!(program(&gateway, 2).as_deref(), Some("vim"));
        // A name past the bound, cut to it.
        let long = "é".repeat(MOST_NAME * 64);
        take(&mut gateway, &mut sent.send(), &[changed(2, &long)]);
        let cut = program(&gateway, 2).unwrap();
        assert_eq!(cut.chars().count(), MOST_NAME);
        take(&mut gateway, &mut sent.send(), &[changed(2, "vim")]);
        assert_eq!(program(&gateway, 2).as_deref(), Some("vim"));
        // Another subscription's value is not a program.
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::SubscriptionChanged {
                name: "other".to_owned(),
                session: SessionId(0),
                window: Some(tmux::WindowId(1)),
                pane: Some(tmux::PaneId(2)),
                value: "less".to_owned(),
            })],
        );
        assert_eq!(program(&gateway, 2).as_deref(), Some("vim"));
        // A pane that a listing finds no more takes its program away.
        sent.0.clear();
        take(
            &mut gateway,
            &mut sent.send(),
            &[notification(Notification::WindowAdd {
                window: tmux::WindowId(1),
            })],
        );
        let windows = [format!(
            "@0 0 1 80 24 {} editor",
            layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
        )];
        let panes = ["@0 %0 0 1", "@0 %1 1 1"].map(str::to_owned);
        take(
            &mut gateway,
            &mut sent.send(),
            &[reply(0, &windows), reply(1, &panes)],
        );
        assert_eq!(program(&gateway, 2), None);
    }

    #[test]
    fn a_promise_s_reply_reserves_the_ids_that_tmux_gave() {
        let mut sent = Sent::default();
        let mut gateway = attached(&mut sent);
        let pane = PaneId::new();
        let (tab, first) = (TabId::new(), PaneId::new());
        let known = gateway.as_mut().unwrap();
        known.promise(10, Promise::Pane(pane));
        known.promise(11, Promise::Window(tab, first));
        known.promise(12, Promise::Pane(PaneId::new()));
        let failed = ControlEvent::Told(Event::Reply {
            tag: 12,
            reply: Reply {
                guard: tmux::Guard {
                    time: 1,
                    number: 12,
                    flags: 1,
                },
                failed: true,
                lines: vec![b"%9".to_vec()],
                cut: false,
            },
        });
        assert!(!take(
            &mut gateway,
            &mut sent.send(),
            &[
                reply(10, &["%4".to_owned()]),
                reply(11, &["@3 %5".to_owned()]),
                failed,
            ]
        ));
        let reserved = &gateway.as_ref().unwrap().reserved;
        assert_eq!(reserved.panes.get(&tmux::PaneId(4)), Some(&pane));
        assert_eq!(reserved.panes.get(&tmux::PaneId(5)), Some(&first));
        assert_eq!(reserved.tabs.get(&tmux::WindowId(3)), Some(&tab));
        assert_eq!(reserved.panes.get(&tmux::PaneId(9)), None);
    }
}
