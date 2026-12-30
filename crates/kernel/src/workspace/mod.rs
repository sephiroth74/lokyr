//! The workspace: the windows, their tabs, each tab's layout of panes, and
//! the panes with their sessions.
//!
//! ```text
//! Workspace (its sessions, and the active one, whose windows show)
//! └── Window (its session, its tabs, in their order, and the one that it shows)
//!     └── Tab (title, color, active pane, split pane, zoomed pane)
//!         └── Layout: Split { direction, ratio, first, second } | Leaf
//!             └── Pane ──▶ Session
//! ```
//!
//! The ids of windows, tabs and panes are never reused while the process
//! runs. The workspace's operations are mechanisms, which plugins call:
//! opening, closing, showing and moving tabs; splitting, closing, focusing,
//! resizing and zooming panes, and moving them to a tab or a window of
//! their own. A tab that loses its last pane closes, and a window its last
//! tab. The sessions' events come in on the main thread, as
//! [`Workspace::collect`] gathers them, and wait as [`Event`]s until the
//! embedder takes them.

pub mod agent;
mod broadcast;
mod floating;
mod gateway;
mod groups;
mod layout;
mod pane;
mod sessions;
#[cfg(test)]
mod tests;
mod tmux;
#[cfg(test)]
pub(crate) use tmux::tests::tmux_tabs;
mod waiting;

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host as sdk;
use lokyr_plugin_sdk::host::BroadcastTo;
use lokyr_vt_core::page::Rgb;
use lokyr_vt_core::terminal::{self, ClipboardTarget, StatusState, Terminal};

pub use agent::{Agent, AgentSettings, Hooked};
use agent::{HOOKED, Told};
pub use floating::{Floating, FloatingFrame, LEAST_SHARE as LEAST_FLOATING_SHARE};
pub use gateway::{Gateway, TmuxWindow};
pub use groups::Group;
pub use layout::{Direction, Edge, Layout, Ratio, Side};
pub use lokyr_session::{Source, TriggerMatch};
/// What is dragged over a pane, and dropped on it, for its program.
pub mod drops {
    pub use lokyr_session::{Drag, Dropped, FILES};
}
/// What a pane's program drags out of it.
pub mod drags {
    pub use lokyr_session::{DragAsk, DragData, DragOut};
}
pub use pane::{
    ANSWER_WAIT, Environment, Exited, Grid, PRINTING, Pane, RESIZE_PACE, RemoteHost, RemotePlace,
    Restored, Settings, TITLE_DASH, TOLD_PACE, directory_name, is_shell, place_label,
};
pub use sessions::Session;
pub use tmux::{MakePane, Routed, TmuxTab};
pub use waiting::{POPUP_PAUSE, WaitingSession};

/// The last id that the process gave, to a window, a tab or a pane.
static LAST_ID: AtomicU64 = AtomicU64::new(0);

/// An id that no other window, tab or pane of the process has had.
fn next_id() -> u64 {
    LAST_ID.fetch_add(1, Ordering::Relaxed) + 1
}

macro_rules! id {
    ($(#[$doc:meta])* $name:ident) => {
        $(#[$doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
        pub struct $name(u64);

        impl $name {
            /// A new id, which nothing of the process had: a new pane's, or
            /// the one that a plugin's tab or pane takes as its call
            /// returns, which the host gives it as it asks.
            #[allow(clippy::new_without_default)]
            pub fn new() -> Self {
                Self(next_id())
            }

            /// The id's number.
            pub fn get(self) -> u64 {
                self.0
            }
        }
    };
}

id!(
    /// A window of the workspace.
    WindowId
);
id!(
    /// A tab of a window.
    TabId
);
id!(
    /// A pane of a tab.
    PaneId
);
id!(
    /// A group of a window's tabs.
    GroupId
);
id!(
    /// A session of windows.
    SessionId
);

impl SessionId {
    /// The id of the number `id`, as a plugin's handle gives it, which may
    /// be no session's.
    pub fn of(id: u64) -> Self {
        Self(id)
    }
}

impl From<SessionId> for sdk::SessionId {
    fn from(id: SessionId) -> Self {
        Self(id.0)
    }
}

impl WindowId {
    /// The id of the number `id`, as a plugin's handle gives it, which may
    /// be no window's.
    pub fn of(id: u64) -> Self {
        Self(id)
    }
}

impl TabId {
    /// The id of the number `id`, as a plugin's handle gives it, which may
    /// be no tab's.
    pub fn of(id: u64) -> Self {
        Self(id)
    }
}

impl From<WindowId> for sdk::WindowId {
    fn from(id: WindowId) -> Self {
        Self(id.0)
    }
}

impl From<TabId> for sdk::TabId {
    fn from(id: TabId) -> Self {
        Self(id.0)
    }
}

impl GroupId {
    /// The id of the number `id`, as a plugin's handle gives it, which may
    /// be no group's.
    pub fn of(id: u64) -> Self {
        Self(id)
    }
}

impl From<GroupId> for sdk::GroupId {
    fn from(id: GroupId) -> Self {
        Self(id.0)
    }
}

impl From<PaneId> for sdk::PaneId {
    fn from(id: PaneId) -> Self {
        Self(id.0)
    }
}

impl PaneId {
    /// The id of the number `id`, as a plugin's handle gives it, which may
    /// be no pane's.
    pub fn of(id: u64) -> Self {
        Self(id)
    }
}

/// A window: its tabs, in their order, the one that it shows, and the
/// number and the keys that the app gave it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Window {
    id: WindowId,
    tabs: Vec<TabId>,
    active: TabId,
    number: Option<u32>,
    keys: Option<String>,
    bell: bool,
    /// Whether it has the keyboard's focus, as the app tells it: a bell of
    /// its shown tab marks that tab while it has not.
    focused: bool,
    title: String,
    quick: bool,
    hidden: bool,
    /// Its session; none of a quick window or the settings', which show
    /// whichever session is active.
    session: Option<SessionId>,
    /// Where its typed input goes beside the pane that has its keyboard.
    broadcast: BroadcastTo,
}

impl Window {
    /// The window's id.
    pub fn id(&self) -> WindowId {
        self.id
    }

    /// Whether it has the focus, as the platform told.
    pub fn is_focused(&self) -> bool {
        self.focused
    }

    /// Its tabs, in their order.
    pub fn tabs(&self) -> &[TabId] {
        &self.tabs
    }

    /// The tab that it shows.
    pub fn active_tab(&self) -> TabId {
        self.active
    }

    /// Its number, from 1, if the app gave it one.
    pub fn number(&self) -> Option<u32> {
        self.number
    }

    /// The keys that bring it forward, as the platform writes them, if a
    /// binding has them.
    pub fn keys(&self) -> Option<&str> {
        self.keys.as_deref()
    }

    /// Whether its bell rang while it had not the focus, as the app marks
    /// its title, until it takes it.
    pub fn bell(&self) -> bool {
        self.bell
    }

    /// Its title as the app gives it to the system's titlebar, of none of
    /// the app's marks; empty until the app gives one.
    pub fn title(&self) -> &str {
        &self.title
    }

    /// Whether it is a quick window, which slides in over every app's.
    pub fn quick(&self) -> bool {
        self.quick
    }

    /// Whether it is hidden, as a quick window hides.
    pub fn hidden(&self) -> bool {
        self.hidden
    }

    /// Its session; none of a quick window or the settings', which show
    /// whichever session is active.
    pub fn session(&self) -> Option<SessionId> {
        self.session
    }
}

/// A tab: its title, its color, the layout of its panes, the pane that has
/// the keyboard, and the one that takes the whole room while it is zoomed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tab {
    id: TabId,
    window: WindowId,
    title: String,
    color: Option<Rgb>,
    /// The title and the color that a plugin gave it, in place of its
    /// program's.
    own_title: Option<String>,
    own_color: Option<Rgb>,
    /// Its split pane's folder and program in the foreground, as the app
    /// writes them, as `src — vim`, which its label takes without a title.
    place: Option<String>,
    layout: Layout,
    active: PaneId,
    zoomed: Option<PaneId>,
    /// Its panes that float over its layout's, from the one at the back to
    /// the one in front.
    floating: Vec<Floating>,
    /// Whether its floating panes show, which show or hide together.
    floating_shown: bool,
    /// Its split pane: the pane of its layout that had the keyboard last,
    /// which takes it back as the floating panes hide, and whose title,
    /// color, folder and program the tab and its window take, whichever
    /// floating pane has the keyboard.
    split_active: PaneId,
    /// What a tab bar marks it of.
    marks: Marks,
    /// When it last showed, of the workspace's count of uses, which orders
    /// a window's tabs by their use; 0 of a tab that never showed.
    used: u64,
    /// The group that it is in, its tabs next to one another in their
    /// window.
    group: Option<GroupId>,
}

/// What a tab bar marks a tab of: what came in it while it did not show,
/// what its programs tell, and the keyboard's protected input.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Marks {
    /// Output came in it since its window last showed it, while it did not
    /// show.
    pub activity: bool,
    /// Its bell rang while it did not show, or while its window had not
    /// the focus, since it last showed or its window last took the focus.
    pub bell: bool,
    /// The progress that a program of its panes tells, OSC 9;4's: its
    /// active pane's, or another's.
    pub progress: Option<terminal::Progress>,
    /// Its split pane's program, other than a shell, prints of its own:
    /// output that no input asked for came within the last few seconds,
    /// [`PRINTING`].
    pub printing: bool,
    /// A program other than a shell at its prompt runs in the foreground
    /// of one of its panes, a shell's script too, as the app finds it,
    /// whichever has the keyboard.
    pub running: bool,
    /// Its split pane's program shows the alternate screen, as the app
    /// finds it with `running`.
    pub alternate: bool,
    /// The keyboard's protected input is on for it, as the app has it.
    pub secure: bool,
    /// The state of an AI agent that runs in it.
    pub agent: Option<sdk::AgentState>,
    /// The message of the notification by which an agent of it that waits
    /// asked for the user, as "Claude needs your permission to use Bash".
    pub agent_message: Option<String>,
    /// The status that a program of its panes tells of its session, OSC
    /// 21337's: its active pane's, or another's.
    pub status: Option<terminal::SessionStatus>,
    /// Whether it is pinned: kept at its bar's start, of no close by the
    /// key that closes tabs.
    pub pinned: bool,
}

impl Tab {
    /// The tab's id.
    pub fn id(&self) -> TabId {
        self.id
    }

    /// The window that it is in.
    pub fn window(&self) -> WindowId {
        self.window
    }

    /// Its title: its own, as a plugin gave it, or its split pane's
    /// program's, as the program sets it.
    pub fn title(&self) -> &str {
        self.own_title.as_deref().unwrap_or(&self.title)
    }

    /// Its color: its own, as a plugin gave it, or its split pane's
    /// program's, if either is set.
    pub fn color(&self) -> Option<Rgb> {
        self.own_color.or(self.color)
    }

    /// The title of its own, as a plugin gave it, in place of its
    /// program's, if one did.
    pub fn own_title(&self) -> Option<&str> {
        self.own_title.as_deref()
    }

    /// The color of its own, as a plugin gave it, in place of its
    /// program's, if one did.
    pub fn own_color(&self) -> Option<Rgb> {
        self.own_color
    }

    /// Its label, as a tab bar shows it: its title, as [`Tab::title`] gives
    /// it, or, without one, its split pane's folder and program, as the
    /// app gave them; empty for none.
    pub fn label(&self) -> &str {
        let title = self.title();
        if title.is_empty() {
            self.place.as_deref().unwrap_or_default()
        } else {
            title
        }
    }

    /// What a read of the tabs tells of it that a `tab-changed` tells the
    /// change of: its label and its color.
    fn look(&self) -> Look {
        (self.label().to_owned(), self.color(), self.marks.clone())
    }

    /// What a tab bar marks it of.
    pub fn marks(&self) -> Marks {
        self.marks.clone()
    }

    /// The group that it is in, if it is in one.
    pub fn group(&self) -> Option<GroupId> {
        self.group
    }

    /// The layout of its panes.
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// The pane that has the keyboard.
    pub fn active_pane(&self) -> PaneId {
        self.active
    }

    /// The pane that takes the tab's whole room, while one is zoomed.
    pub fn zoomed(&self) -> Option<PaneId> {
        self.zoomed
    }

    /// Its panes: its layout's, in their order, then those that float over
    /// them, from the back to the front.
    pub fn panes(&self) -> Vec<PaneId> {
        let mut panes = self.layout.panes();
        panes.extend(self.floating.iter().map(|floating| floating.pane));
        panes
    }

    /// Its panes that show: its layout's, then its floating panes that
    /// show, from the back to the front.
    pub fn shown_panes(&self) -> Vec<PaneId> {
        let mut panes = self.layout.panes();
        panes.extend(self.shown_floating().map(|floating| floating.pane));
        panes
    }

    /// Its floating panes that show, from the back to the front: its
    /// popups, which show of their own, and the others while they show.
    pub fn shown_floating(&self) -> impl Iterator<Item = &Floating> {
        self.floating
            .iter()
            .filter(|floating| floating.popup || self.floating_shown)
    }

    /// Its panes that float over its layout's, from the back to the front.
    pub fn floating(&self) -> &[Floating] {
        &self.floating
    }

    /// Its split pane: the layout's pane that had the keyboard last, which
    /// its floating panes float over, and whose title, color, folder and
    /// program it takes.
    pub fn split_active(&self) -> PaneId {
        self.split_active
    }

    /// Whether `pane` is one of its popups.
    pub fn is_popup(&self, pane: PaneId) -> bool {
        self.floating
            .iter()
            .any(|floating| floating.pane == pane && floating.popup)
    }

    /// Whether its floating panes show, but its popups, which show of their
    /// own.
    pub fn floating_shown(&self) -> bool {
        self.floating_shown
    }

    /// Whether `pane` floats over its layout.
    pub fn is_floating(&self, pane: PaneId) -> bool {
        self.floating.iter().any(|floating| floating.pane == pane)
    }

    /// Whether `pane` is the tab's one pane, of its layout and of no other
    /// floating but popups, as a pane that moves out alone takes its tab
    /// along, its popups with it.
    fn alone(&self, pane: PaneId) -> bool {
        self.layout == Layout::Leaf(pane) && self.floating.iter().all(|floating| floating.popup)
    }
}

/// What a tab bar shows of a tab: its label, its color and its marks.
type Look = (String, Option<Rgb>, Marks);

/// What a tab's leaving its window did to the window.
#[derive(Clone, Copy, Debug)]
enum Left {
    /// The window shows the tab that it showed.
    Kept,
    /// The window shows this tab, as it showed the one that left.
    Shows(WindowId, TabId),
    /// The window closed, as it has no tab left, and the session that it
    /// was of.
    Closed(WindowId, Option<SessionId>),
}

/// What happened in the workspace, for the embedder to act on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    /// A change of the workspace's windows, tabs, layouts or panes, as the
    /// operation that made it records it.
    Changed(WorkspaceEvent),
    /// The title of a pane's program changed, which its tab takes when the
    /// pane is its active one.
    TitleChanged(PaneId),
    /// A pane's bell rang.
    Bell(PaneId),
    /// A pane's program wrote to the clipboards.
    ClipboardWrite {
        /// The pane.
        pane: PaneId,
        /// The clipboards.
        target: ClipboardTarget,
        /// What it wrote.
        data: Vec<u8>,
    },
    /// A pane's program's output ended: the program has, with the
    /// processes that it left.
    Ended(PaneId),
    /// A pane's gateway to tmux changed, as its program's control mode
    /// started or ended, or tmux named the session attached.
    Gateway(PaneId),
    /// A pane's program asked something of the drag that it starts from the
    /// pane, as [`Pane::take_drag_asks`] tells.
    DragAsked(PaneId),
    /// The state of the AI agent of a pane changed, as its program's work
    /// and requests tell it: of the agent's program's name, and its state
    /// before and now.
    Agent {
        /// The pane.
        pane: PaneId,
        /// The agent's program's name, as the config lists it.
        name: String,
        /// Its state before.
        before: Option<sdk::AgentState>,
        /// Its state now.
        now: Option<sdk::AgentState>,
        /// Whether it asked for the user by a notification of its own, of
        /// OSC 9 or 777, which shows as a program's, rather than by its
        /// bell.
        told: bool,
    },
    /// A command that a pane's shell marked ended, as its terminal tells
    /// it, of its exit status, if the shell told one, and of its time, from
    /// the look at the pane's output that found its start to the one that
    /// found its end, if one found its start.
    CommandEnded {
        /// The pane.
        pane: PaneId,
        /// The command's id.
        command: u64,
        /// Its exit status.
        status: Option<i32>,
        /// How long it ran.
        took: Option<Duration>,
    },
    /// Another event of a pane's terminal, as the terminal tells it.
    Terminal {
        /// The pane.
        pane: PaneId,
        /// The event.
        event: terminal::Event,
    },
    /// A closed tab that it kept came back, of these panes, whose sessions
    /// told what no look took while they were kept, and whose colors may
    /// be of a theme or an appearance gone: the app looks at them, and
    /// gives them the colors of now.
    Reopened(Vec<PaneId>),
    /// The config's triggers matched lines of a pane's program's output,
    /// as they completed, in their order.
    Triggered {
        /// The pane.
        pane: PaneId,
        /// The matches.
        matches: Vec<TriggerMatch>,
    },
}

/// The windows, their tabs and panes, and the events that wait.
#[derive(Debug, Default)]
pub struct Workspace {
    windows: BTreeMap<WindowId, Window>,
    tabs: BTreeMap<TabId, Tab>,
    panes: BTreeMap<PaneId, Pane>,
    /// The tab of each pane.
    tab_of: BTreeMap<PaneId, TabId>,
    events: Vec<Event>,
    /// The panes whose sessions told something within the pace of their
    /// last look, which wait for the next.
    waiting: BTreeSet<PaneId>,
    /// The agents' settings.
    agents: AgentSettings,
    /// The settings tab, of no pane, one at most in the workspace: its id,
    /// and its window.
    settings: Option<(TabId, WindowId)>,
    /// Whether the settings tab is in a window of its own, which no other
    /// tab goes into, nor it out of.
    settings_window: bool,
    /// The settings tab's title, in the language that the app shows.
    settings_title: String,
    /// The count of the tabs' uses, the last tab's that showed.
    uses: u64,
    /// Whether the order of the tabs' use holds, as Control is held while
    /// Control-Tab steps through it.
    order_held: bool,
    /// The tabs closed that it keeps for a while, to give back, the last
    /// closed last.
    closed: Vec<Closed>,
    /// The groups of the windows' tabs, each of one tab at least.
    groups: BTreeMap<GroupId, Group>,
    /// The sessions, and the active one.
    sessions: sessions::Sessions,
    /// The folders that the panes' shells told last, by OSC 7, of this
    /// machine, the latest first, [`MOST_RECENT_FOLDERS`] at most.
    recent_folders: Vec<String>,
    /// When the user last typed into a pane.
    typed_at: Option<Instant>,
    /// Whether the user ran a command, of a key, a menu or a click, since
    /// the last key typed.
    commanded: bool,
    /// The panes that wait for the keyboard, the plugins' popups and the
    /// panes that a plugin moved it to, as the user typed.
    waiting_keyboard: Vec<PaneId>,
    /// The session that a plugin switched to or made as the user typed,
    /// which shows at the pause.
    waiting_session: Option<WaitingSession>,
    /// Whether a plugin's view waits for the keyboard too, which the app
    /// keeps.
    waiting_view: bool,
    /// The windows that a plugin opened as the user typed, which leave the
    /// focus to the window that has it as they show.
    held_windows: Vec<WindowId>,
    /// How many times what waits for the keyboard looked again, of no
    /// pause to wait for, since the last began to wait, which spaces their
    /// looks out.
    popups_looked: u32,
    /// The terminals' windows that the app told to have the focus, the
    /// latest last, each once, of the open ones and the one that closed
    /// last.
    fronted: Vec<WindowId>,
    /// Whether the user left the terminals' windows: the one that had the
    /// focus last gave it up as none of them took it, the app behind
    /// another or the settings' window in front, and none had it since,
    /// whichever window closed meanwhile.
    left: bool,
    /// When the user came back to a terminals' window from none.
    returned_at: Option<Instant>,
    /// The user's act that the call under way is of, by its instant: a
    /// command that the user ran, as of a global key or the menu bar, or a
    /// click in a plugin's view; what comes of it is the user's ask, while
    /// they are away too. The app's own runs of the act's turn take it,
    /// and each plugin's call, whenever it ends, its own chain's.
    asked: Option<Instant>,
}

/// The most recent folders that the workspace keeps.
pub const MOST_RECENT_FOLDERS: usize = 50;

/// A tab closed that the workspace keeps, out of every window, its panes'
/// programs running and their output read, until its time is up.
#[derive(Debug)]
struct Closed {
    tab: Tab,
    panes: Vec<Pane>,
    /// The window that it was in, and its place among that window's tabs.
    window: WindowId,
    index: usize,
    /// When it closes for good.
    until: Instant,
}

impl Workspace {
    /// An empty workspace.
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a window with one tab, whose layout is `pane`, and returns its
    /// id.
    pub fn open_window(&mut self, pane: Pane) -> WindowId {
        let id = pane.id();
        self.panes.insert(id, pane);
        let tab = self.new_tab(id);
        let window = self.window_for(tab);
        self.created(tab, &[id]);
        window
    }

    /// Opens a quick window of the id `window`, which a plugin's request
    /// gave, of a tab of `pane`, as [`Workspace::open_window`] does a
    /// window.
    pub fn open_quick_window(&mut self, pane: Pane, window: WindowId) -> WindowId {
        let id = pane.id();
        self.panes.insert(id, pane);
        let tab = self.new_tab(id);
        let window = self.window_of_id(tab, window);
        if let Some(shown) = self.windows.get_mut(&window) {
            shown.quick = true;
            shown.session = None;
        }
        self.created(tab, &[id]);
        window
    }

    /// Marks the quick window `window` hidden or shown, as the app hides it
    /// or shows it; whether it is open. Hidden, it takes no keyboard: its
    /// panes that waited for it wait no more.
    pub fn set_window_hidden(&mut self, window: WindowId, hidden: bool) -> bool {
        let Some(shown) = self.windows.get_mut(&window) else {
            return false;
        };
        shown.hidden = hidden;
        if hidden {
            let (tab_of, tabs) = (&self.tab_of, &self.tabs);
            self.waiting_keyboard.retain(|pane| {
                let tab = tab_of.get(pane).and_then(|tab| tabs.get(tab));
                tab.is_none_or(|tab| tab.window != window)
            });
        }
        true
    }

    /// Closes `window`, with its tabs and its panes, whose programs are hung
    /// up; returns whether it was open.
    pub fn close_window(&mut self, window: WindowId) -> bool {
        let Some(closed) = self.windows.remove(&window) else {
            return false;
        };
        for tab in closed.tabs {
            self.drop_tab(tab);
        }
        self.changed(WorkspaceEvent::WindowClosed {
            window: window.into(),
        });
        self.session_lost_window(closed.session);
        true
    }

    /// Takes `tab` and its panes away, which the window that held it no
    /// longer lists, the panes' closings and the tab's told.
    fn drop_tab(&mut self, tab: TabId) {
        if let Some((settings, window)) = self.settings
            && settings == tab
        {
            self.settings = None;
            self.settings_window = false;
            self.changed(WorkspaceEvent::TabClosed {
                tab: tab.into(),
                window: window.into(),
            });
            return;
        }
        let Some(dropped) = self.tabs.remove(&tab) else {
            return;
        };
        let group = dropped.group;
        for pane in dropped.panes() {
            self.tab_of.remove(&pane);
            let gone = self.panes.remove(&pane);
            self.pane_gone(pane, gone);
            self.waiting.remove(&pane);
            self.changed(WorkspaceEvent::PaneClosed {
                pane: pane.into(),
                tab: tab.into(),
            });
        }
        self.changed(WorkspaceEvent::TabClosed {
            tab: tab.into(),
            window: dropped.window.into(),
        });
        self.lost_from_group(group);
    }

    /// Tells that `group`, which a tab that closed was of, lost it, where
    /// it stays.
    fn lost_from_group(&mut self, group: Option<GroupId>) {
        if let Some(group) = group
            && let Some(window) = self.group(group).map(groups::Group::window)
        {
            self.group_changed(group, window);
        }
    }

    /// The folders that the panes' shells told last, the latest first.
    pub fn recent_folders(&self) -> &[String] {
        &self.recent_folders
    }

    /// Gives the workspace the recent folders that a run before kept, the
    /// latest first, each once, [`MOST_RECENT_FOLDERS`] at most, before
    /// those of this run.
    pub fn set_recent_folders(&mut self, folders: Vec<String>) {
        let mut kept: Vec<String> = Vec::new();
        for folder in self.recent_folders.drain(..).chain(folders) {
            if !folder.is_empty() && !kept.contains(&folder) {
                kept.push(folder);
            }
        }
        kept.truncate(MOST_RECENT_FOLDERS);
        self.recent_folders = kept;
    }

    /// Puts `folder` first among the recent folders.
    fn saw_folder(&mut self, folder: String) {
        if folder.is_empty() || self.recent_folders.first() == Some(&folder) {
            return;
        }
        self.recent_folders.retain(|kept| *kept != folder);
        self.recent_folders.insert(0, folder);
        self.recent_folders.truncate(MOST_RECENT_FOLDERS);
    }

    /// Records `event`, for the embedder.
    fn changed(&mut self, event: WorkspaceEvent) {
        // A tab's progress and status are its panes', which a change of its
        // layout or of its active pane changes, or its panes that came from
        // another.
        let progressed = match &event {
            WorkspaceEvent::LayoutChanged { tab }
            | WorkspaceEvent::PaneFocused { tab, .. }
            | WorkspaceEvent::TabCreated { tab, .. } => Some(TabId::of(tab.0)),
            _ => None,
        };
        // A tab that comes between two of a group joins it, and the groups
        // settle as their window's tabs change.
        let placed = match &event {
            WorkspaceEvent::TabCreated { tab, .. } | WorkspaceEvent::TabMoved { tab, .. } => {
                Some(TabId::of(tab.0))
            }
            _ => None,
        };
        let settles = matches!(
            event,
            WorkspaceEvent::TabCreated { .. }
                | WorkspaceEvent::TabClosed { .. }
                | WorkspaceEvent::TabMoved { .. }
                | WorkspaceEvent::WindowClosed { .. }
        );
        self.events.push(Event::Changed(event));
        if let Some(tab) = placed {
            self.join_between(tab);
        }
        if settles {
            self.settle_groups();
        }
        if let Some(tab) = progressed {
            let progress = self.tab_progress(tab);
            let status = self.tab_status(tab);
            let (agent, message) = self.tab_agent(tab);
            self.mark(tab, |marks| {
                marks.progress = progress;
                marks.status = status;
                marks.agent = agent;
                marks.agent_message = message;
            });
        }
    }

    /// Records that `tab`, at its place in its window, and its `panes`
    /// opened.
    fn created(&mut self, tab: TabId, panes: &[PaneId]) {
        let Some(window) = self.tabs.get(&tab).map(|tab| tab.window) else {
            return;
        };
        let index = self
            .windows
            .get(&window)
            .and_then(|shown| shown.tabs.iter().position(|&id| id == tab))
            .unwrap_or(0);
        self.changed(WorkspaceEvent::TabCreated {
            tab: tab.into(),
            window: window.into(),
            index,
        });
        for &pane in panes {
            self.changed(WorkspaceEvent::PaneCreated {
                pane: pane.into(),
                tab: tab.into(),
            });
        }
    }

    /// The settings tab, of no pane, if one is open: its id and its
    /// window.
    pub fn settings_tab(&self) -> Option<(TabId, WindowId)> {
        self.settings
    }

    /// Whether `tab` is the settings tab.
    pub fn is_settings(&self, tab: TabId) -> bool {
        self.settings.is_some_and(|(settings, _)| settings == tab)
    }

    /// The settings tab's title, as the app gave it.
    pub fn settings_title(&self) -> &str {
        &self.settings_title
    }

    /// Opens the settings tab, of no pane, of the title `title`, in
    /// `window`, right after the tab that it shows, and shows it; or shows
    /// the one open, in its own window, of which there is one at most. Its
    /// id, if `window` is open or the tab was.
    pub fn open_settings(&mut self, window: WindowId, title: &str) -> Option<TabId> {
        title.clone_into(&mut self.settings_title);
        if let Some((tab, _)) = self.settings {
            self.activate_tab(tab);
            return Some(tab);
        }
        let shown = self.windows.get_mut(&window)?;
        let index = shown
            .tabs
            .iter()
            .position(|&id| id == shown.active)
            .map_or(shown.tabs.len(), |at| at + 1);
        let tab = TabId::new();
        shown.tabs.insert(index, tab);
        shown.active = tab;
        self.settings = Some((tab, window));
        self.changed(WorkspaceEvent::TabCreated {
            tab: tab.into(),
            window: window.into(),
            index,
        });
        self.changed(WorkspaceEvent::TabActivated {
            tab: tab.into(),
            window: window.into(),
        });
        Some(tab)
    }

    /// Opens the settings in a window of their own, of the settings tab
    /// alone, titled `title`, which no other tab goes into, nor the tab out
    /// of, and which closes with it; or the window of the settings tab
    /// open, which shows it. Its window.
    pub fn open_settings_window(&mut self, title: &str) -> WindowId {
        title.clone_into(&mut self.settings_title);
        if let Some((tab, window)) = self.settings {
            self.activate_tab(tab);
            return window;
        }
        let tab = TabId::new();
        let window = WindowId::new();
        self.settings = Some((tab, window));
        self.settings_window = true;
        self.window_of_id(tab, window);
        if let Some(shown) = self.windows.get_mut(&window) {
            shown.session = None;
        }
        self.changed(WorkspaceEvent::TabCreated {
            tab: tab.into(),
            window: window.into(),
            index: 0,
        });
        self.changed(WorkspaceEvent::TabActivated {
            tab: tab.into(),
            window: window.into(),
        });
        window
    }

    /// The settings' window of their own, if they are open in one.
    pub fn settings_window(&self) -> Option<WindowId> {
        self.settings
            .filter(|_| self.settings_window)
            .map(|(_, window)| window)
    }

    /// The window of `tab`, a tab of panes or the settings tab, if it is
    /// open.
    fn window_of_tab(&self, tab: TabId) -> Option<WindowId> {
        match self.tabs.get(&tab) {
            Some(shown) => Some(shown.window),
            None => self
                .settings
                .filter(|(settings, _)| *settings == tab)
                .map(|(_, window)| window),
        }
    }

    /// The window `id`, if it is open.
    pub fn window(&self, id: WindowId) -> Option<&Window> {
        self.windows.get(&id)
    }

    /// The windows, in the order they opened.
    pub fn windows(&self) -> impl Iterator<Item = &Window> {
        self.windows.values()
    }

    /// The tab `id`, if it is open.
    pub fn tab(&self, id: TabId) -> Option<&Tab> {
        self.tabs.get(&id)
    }

    /// The pane `id`, if it is open.
    pub fn pane(&self, id: PaneId) -> Option<&Pane> {
        self.panes.get(&id)
    }

    /// The pane `id`, to change, if it is open.
    pub fn pane_mut(&mut self, id: PaneId) -> Option<&mut Pane> {
        self.panes.get_mut(&id)
    }

    /// The panes, in the order they opened.
    pub fn panes(&self) -> impl Iterator<Item = &Pane> {
        self.panes.values()
    }

    /// The panes, to change, in the order they opened.
    pub fn panes_mut(&mut self) -> impl Iterator<Item = &mut Pane> {
        self.panes.values_mut()
    }

    /// The pane that has the keyboard in `window`: its active tab's.
    pub fn active_pane(&self, window: WindowId) -> Option<PaneId> {
        let window = self.windows.get(&window)?;
        Some(self.tabs.get(&window.active)?.active)
    }

    /// The pane that has the keyboard in `window`, as
    /// [`Workspace::active_pane`] names it.
    pub fn focused(&self, window: WindowId) -> Option<&Pane> {
        self.panes.get(&self.active_pane(window)?)
    }

    /// The split pane of `window`'s active tab, whose title, folder and
    /// program the window and the tab take: the pane of its layout that
    /// had the keyboard last, which its floating panes float over, the one
    /// with the keyboard where no floating pane has it.
    pub fn split_pane(&self, window: WindowId) -> Option<&Pane> {
        let window = self.windows.get(&window)?;
        self.panes.get(&self.tabs.get(&window.active)?.split_active)
    }

    /// The pane that has the keyboard in `window`, to change.
    pub fn focused_mut(&mut self, window: WindowId) -> Option<&mut Pane> {
        let pane = self.active_pane(window)?;
        self.panes.get_mut(&pane)
    }

    /// The panes of every tab of `window`, in the tabs' order and their
    /// layouts'.
    pub fn panes_of(&self, window: WindowId) -> Vec<PaneId> {
        self.windows.get(&window).map_or_else(Vec::new, |window| {
            window
                .tabs
                .iter()
                .filter_map(|tab| self.tabs.get(tab))
                .flat_map(Tab::panes)
                .collect()
        })
    }

    /// Gathers what the sessions of `panes` tell, on the main thread, once
    /// they woke it, at `now`, and of the panes that waited for their
    /// turn: the titles, which the tabs of their split panes take, the
    /// bells, the writes to the clipboards, the ends of the output, and the
    /// terminals' other events, as [`Event`]s. A pane looked at within
    /// [`TOLD_PACE`] waits for its turn, as its session wakes the main
    /// thread for nothing it tells meanwhile. A tab's split pane's program
    /// other than a shell that prints of its own marks it while it prints,
    /// until [`PRINTING`] after its last output of its own. A gateway's
    /// control mode that ended closes the window of tmux's tabs that it
    /// showed. This returns when the first pane that waits has its turn, or
    /// the first that prints may be quiet, for the app to collect again.
    pub fn collect(&mut self, panes: &[PaneId], now: Instant) -> Option<Instant> {
        let mut asked: BTreeSet<PaneId> = std::mem::take(&mut self.waiting);
        asked.extend(panes);
        // The windows of tmux's tabs whose control modes ended, tmux's
        // programs running on in tmux.
        let mut ended_tmux = Vec::new();
        let mut told_terminals = Vec::new();
        for id in asked {
            let Some(pane) = self.panes.get_mut(&id) else {
                continue;
            };
            if pane.told_due().is_some_and(|due| due > now) {
                self.waiting.insert(id);
                continue;
            }
            let Some(happened) = pane.happened(now) else {
                continue;
            };
            pane.look_at_printing(now);
            if happened.drags {
                self.events.push(Event::DragAsked(id));
            }
            if pane.take_control(&happened.control) {
                self.events.push(Event::Gateway(id));
            }
            if pane.gateway.as_mut().is_some_and(Gateway::take_ttys_told) {
                told_terminals.push(id);
            }
            if let Some(window) = pane.take_ended_tmux_window() {
                ended_tmux.push(window);
            }
            // A program that tells its status is an agent, whether the
            // config lists it or not, of the foreground's group as it
            // tells it.
            let group = happened
                .told
                .is_some()
                .then(|| pane.foreground_group())
                .flatten();
            if matches!(happened.told, Some(Some(_))) && pane.agent.is_none() && self.agents.on {
                let program = pane.foreground_program().unwrap_or_default();
                pane.agent = Some(Agent::unlisted(&program));
            }
            // A title whose spinner turned, which its agent's work tells.
            let spun = happened
                .title
                .as_ref()
                .is_some_and(|title| agent::spins(&pane.title, title));
            // A program's title goes with it: the title of before, as the
            // shell is back, unless the shell titled the tab as it came.
            let given_back = pane.title_left(happened.title.is_some());
            // The pane keeps its program's title and color, for when it
            // takes its tab's keyboard.
            if let Some(title) = &happened.title {
                pane.title.clone_from(title);
            }
            if let Some(before) = &given_back {
                pane.give_title_back(before, &pane.title);
                pane.title.clone_from(before);
            }
            if let Some(color) = happened.events.iter().rev().find_map(|event| match event {
                terminal::Event::TabColor(color) => Some(*color),
                _ => None,
            }) {
                pane.tab_color = color;
            }
            // The pane keeps its program's session's status, which its tab
            // shows.
            if let Some(status) = happened.session {
                pane.session_status = (!status.is_empty()).then_some(status);
            }
            // The pane keeps its program's progress, which its tab shows,
            // until the command's end mark that follows it, or until the
            // program leaves the foreground: a program stopped before it
            // told its end, as a build's Ctrl-C, leaves none.
            let told_at = happened
                .events
                .iter()
                .rposition(|event| matches!(event, terminal::Event::Progress(_)));
            if let Some(terminal::Event::Progress(progress)) =
                told_at.map(|at| &happened.events[at])
            {
                pane.progress = match progress {
                    terminal::Progress::Remove => None,
                    progress => Some(*progress),
                };
            }
            let ended_at = happened
                .events
                .iter()
                .rposition(|event| matches!(event, terminal::Event::CommandEnded { .. }));
            if pane.take_program_gone() || ended_at > told_at {
                pane.progress = None;
            }
            // What its agent did: printed of its own, told a progress that
            // runs or turned its title's spinner, and asked for the user,
            // by a notification or its bell.
            let printed = pane.printing().then(|| pane.printed_at()).flatten();
            let busy = pane.progress_runs();
            // The last notification's message, its text or its title, but
            // those of an agent's hooks, which tell its state, the last of
            // them and its message.
            let told = happened.events.iter().rev().find_map(|event| match event {
                terminal::Event::Notification { title, body } if !title.starts_with(HOOKED) => {
                    Some(if body.trim().is_empty() { title } else { body })
                }
                _ => None,
            });
            let hooked =
                happened
                    .events
                    .iter()
                    .enumerate()
                    .rev()
                    .find_map(|(at, event)| match event {
                        terminal::Event::Notification { title, body } => {
                            Hooked::of(title).map(|state| {
                                (
                                    at,
                                    state,
                                    Some(body.trim().to_owned()).filter(|body| !body.is_empty()),
                                )
                            })
                        }
                        _ => None,
                    });
            // What its status tells, if it changed, and where in the batch,
            // the newer of it and its hooks' state holding.
            let status = happened.told.map(|told| {
                let at = happened
                    .events
                    .iter()
                    .rposition(|event| *event == terminal::Event::StatusChanged);
                (at, told)
            });
            let asked = happened.bell || told.is_some();
            let told = told.map(|message| message.trim().to_owned());
            // The commands' times, from the look that found a command's
            // start to the one that finds its end, without a timer.
            let mut took = Vec::new();
            let mut told_folder = false;
            for event in &happened.events {
                match *event {
                    // A folder told of this machine, of the names that the
                    // system gave it since the pane started, which it keeps
                    // the one of now among: the one that the system finds
                    // the shell working in, among the recent ones.
                    terminal::Event::WorkingDirectory(ref told) => {
                        let here = lokyr_pty::host_name();
                        pane.saw_host(&here);
                        told_folder |= pane.is_here(&told.host, &here);
                    }
                    terminal::Event::CommandStarted(command) => {
                        pane.command_started = Some((command, now));
                        pane.commands_told = true;
                    }
                    terminal::Event::CommandEnded { id: command, .. } => {
                        if let Some((_, at)) = pane
                            .command_started
                            .take_if(|(started, _)| *started == command)
                        {
                            took.push((command, now.saturating_duration_since(at)));
                        }
                    }
                    _ => {}
                }
            }
            // The tab that takes the pane's title and color, as its split
            // pane, whichever floating pane has the keyboard.
            let active = self.tab_of.get(&id).copied().filter(|tab| {
                self.tabs
                    .get(tab)
                    .is_some_and(|shown| shown.split_active == id)
            });
            let before = active.and_then(|tab| self.tabs.get(&tab)).map(Tab::look);
            let mut tab = active.and_then(|tab| self.tabs.get_mut(&tab));
            let mut retitled = false;
            for event in happened.events {
                let event = match event {
                    terminal::Event::TitleChanged => {
                        if let (Some(tab), Some(title)) = (tab.as_deref_mut(), &happened.title) {
                            tab.title.clone_from(title);
                        }
                        retitled = true;
                        Event::TitleChanged(id)
                    }
                    terminal::Event::ClipboardWrite { target, data } => Event::ClipboardWrite {
                        pane: id,
                        target,
                        data,
                    },
                    terminal::Event::TabColor(color) => {
                        if let Some(tab) = tab.as_deref_mut() {
                            tab.color = color;
                        }
                        Event::Terminal {
                            pane: id,
                            event: terminal::Event::TabColor(color),
                        }
                    }
                    terminal::Event::CommandEnded {
                        id: command,
                        status,
                    } => Event::CommandEnded {
                        pane: id,
                        command,
                        status,
                        took: took
                            .iter()
                            .find(|(ended, _)| *ended == command)
                            .map(|&(_, took)| took),
                    },
                    // An agent's hooks' notification, which tells its state,
                    // or one of a state that this version does not know, and
                    // shows nothing; and a change of its status, which its
                    // agent takes, or of its session's, which its tab does.
                    terminal::Event::Notification { title, .. } if title.starts_with(HOOKED) => {
                        continue;
                    }
                    terminal::Event::StatusChanged | terminal::Event::SessionStatusChanged => {
                        continue;
                    }
                    event => Event::Terminal { pane: id, event },
                };
                self.events.push(event);
            }
            if let Some(title) = given_back {
                if let Some(tab) = tab {
                    tab.title = title;
                }
                retitled = true;
                self.events.push(Event::TitleChanged(id));
            }
            // Of the system's folder, never the one that output named, which
            // any program, file or remote host may print, as a session
            // opened from the switcher would run its shell there.
            if told_folder
                && let Some(folder) = self.panes.get(&id).and_then(Pane::new_pane_directory)
                && let Some(folder) = folder.to_str()
            {
                self.saw_folder(folder.to_owned());
            }
            if let (Some(tab), Some(before)) = (active, before) {
                self.tab_looked(tab, &before);
            }
            // Its title, which its header shows, if it changed.
            if retitled {
                self.look_at_headers(&[id]);
            }
            self.change_agent(id, told.is_some(), |agent| {
                if let Some(at) = printed {
                    agent.worked(at);
                }
                if spun || busy {
                    agent.worked(now);
                }
                // An agent whose hooks or status tell its state asks by
                // them alone: its bell and plain notifications, as its idle
                // prompt's, tell nothing, whatever their order in the batch.
                if asked && hooked.is_none() && !agent.is_hooked() && !agent.is_told() {
                    agent.asked_for_user(told.as_deref());
                }
                let hooked_at = hooked.as_ref().map(|&(at, ..)| at);
                let (status_at, mut status) =
                    status.map_or((None, None), |(at, told)| (at, Some(told)));
                let mut by_status = |agent: &mut Agent| {
                    if let Some(told) = status.take() {
                        agent.told(told, group);
                    }
                };
                if hooked_at > status_at {
                    by_status(agent);
                }
                if let Some((_, state, message)) = &hooked {
                    agent.hooked(*state, message.as_deref());
                }
                by_status(agent);
            });
            // Its tab's marks: its progress and status, whether its program
            // prints, the output that came while it did not show, and the
            // bell too while it showed in a window of no focus.
            if let Some(owner) = self.tab_of.get(&id).copied() {
                let shown = self.is_shown(owner);
                let seen = shown && self.window_of_tab_focused(owner);
                let progress = self.tab_progress(owner);
                let status = self.tab_status(owner);
                let printing = self.tab_printing(owner);
                self.mark(owner, |marks| {
                    marks.progress = progress;
                    marks.status = status;
                    marks.printing = printing;
                    if !shown {
                        marks.activity |= happened.output;
                    }
                    if !seen {
                        marks.bell |= happened.bell;
                    }
                });
            }
            if happened.bell {
                self.events.push(Event::Bell(id));
            }
            if !happened.triggered.is_empty() {
                self.events.push(Event::Triggered {
                    pane: id,
                    matches: happened.triggered,
                });
            }
            if happened.ended {
                self.events.push(Event::Ended(id));
            }
        }
        // tmux's panes of the terminals that tmux told.
        for gateway in told_terminals {
            self.settle_tmux_terminals(gateway);
        }
        for window in ended_tmux {
            self.close_window(window);
        }
        // The programs that printed, quiet once their time is up but if
        // they printed since.
        let quiet: Vec<PaneId> = self
            .panes
            .values()
            .filter(|pane| pane.printing_due().is_some_and(|due| due <= now))
            .map(Pane::id)
            .collect();
        for id in quiet {
            if self
                .panes
                .get_mut(&id)
                .is_some_and(|pane| pane.look_at_printing(now))
                && let Some(owner) = self.tab_of.get(&id).copied()
            {
                let printing = self.tab_printing(owner);
                self.mark(owner, |marks| marks.printing = printing);
            }
        }
        // The agents at work whose time is up, done but if they printed
        // since, which a pane that is not drawn tells no look of, or tell a
        // progress that runs.
        let settings = self.agents;
        let due: Vec<PaneId> = self
            .panes
            .values()
            .filter(|pane| {
                pane.agent()
                    .and_then(|agent| agent.due(settings))
                    .is_some_and(|due| due <= now)
            })
            .map(Pane::id)
            .collect();
        for id in due {
            let Some(pane) = self.panes.get(&id) else {
                continue;
            };
            let (printed, busy) = (pane.printed_at(), pane.progress_runs());
            self.change_agent(id, false, |agent| {
                if let Some(at) = printed {
                    agent.worked(at);
                }
                agent.look(now, settings, busy);
            });
        }
        let told = self
            .waiting
            .iter()
            .filter_map(|id| self.panes.get(id)?.told_due());
        let printing = self.panes.values().filter_map(Pane::printing_due);
        let agents = self
            .panes
            .values()
            .filter_map(|pane| pane.agent()?.due(settings));
        told.chain(printing).chain(agents).min()
    }

    /// Looks at the titles that the headers of `panes` show, their
    /// programs' or their folders and programs, as [`Pane::header_title`]
    /// gives them, and at their labels, of [`Pane::label`], and tells
    /// `pane-changed` of each that changed since the last look: as a title
    /// changes, and as the app finds the panes' places after their output,
    /// a look at a pane's foreground of some microseconds.
    pub fn look_at_headers(&mut self, panes: &[PaneId]) {
        for &id in panes {
            let Some(pane) = self.panes.get_mut(&id) else {
                continue;
            };
            let header = pane.header_title(true);
            let label = pane.label();
            if header == pane.header && label == pane.label {
                continue;
            }
            pane.header = header;
            pane.label = label;
            if let Some(owner) = self.tab_of.get(&id).copied() {
                self.changed(WorkspaceEvent::PaneChanged {
                    pane: id.into(),
                    tab: owner.into(),
                });
            }
        }
    }

    /// Every pane's id, for a look at them all.
    pub fn pane_ids(&self) -> Vec<PaneId> {
        self.panes.keys().copied().collect()
    }

    /// Takes the events that wait, oldest first.
    pub fn take_events(&mut self) -> Vec<Event> {
        std::mem::take(&mut self.events)
    }

    /// The tab that `pane` is in.
    pub fn tab_of(&self, pane: PaneId) -> Option<TabId> {
        self.tab_of.get(&pane).copied()
    }

    /// Opens a tab in `window`, at `index` of its tabs, or at their end
    /// past them, whose layout is `pane`, and returns its id; the window
    /// shows the tab that it showed.
    pub fn open_tab(&mut self, window: WindowId, pane: Pane, index: usize) -> Option<TabId> {
        self.open_tab_as(window, pane, index, TabId::new())
    }

    /// Opens a tab of the id `tab`, which nothing of the process took, as
    /// [`Workspace::open_tab`] opens one.
    pub(crate) fn open_tab_as(
        &mut self,
        window: WindowId,
        pane: Pane,
        index: usize,
        tab: TabId,
    ) -> Option<TabId> {
        if !self.windows.contains_key(&window) || self.settings_window() == Some(window) {
            return None;
        }
        let id = pane.id();
        self.panes.insert(id, pane);
        let tab = self.insert_tab_as(window, id, index, tab);
        self.created(tab, &[id]);
        Some(tab)
    }

    /// Makes a tab of `pane`, which the workspace holds, in `window`, which
    /// exists, at `index` of its tabs, and returns its id.
    fn insert_tab(&mut self, window: WindowId, pane: PaneId, index: usize) -> TabId {
        self.insert_tab_as(window, pane, index, TabId::new())
    }

    /// Makes a tab of the id `tab` as [`Workspace::insert_tab`] makes one.
    fn insert_tab_as(&mut self, window: WindowId, pane: PaneId, index: usize, tab: TabId) -> TabId {
        let tab = self.new_tab_as(pane, tab);
        if let Some(moved) = self.tabs.get_mut(&tab) {
            moved.window = window;
        }
        let pinned = self.pinned_in(window);
        if let Some(window) = self.windows.get_mut(&window) {
            let index = index.clamp(pinned, window.tabs.len());
            window.tabs.insert(index, tab);
        }
        tab
    }

    /// How many of `window`'s tabs are pinned, which its first tabs are.
    fn pinned_in(&self, window: WindowId) -> usize {
        self.windows.get(&window).map_or(0, |window| {
            window
                .tabs
                .iter()
                .take_while(|tab| self.tabs.get(tab).is_some_and(|shown| shown.marks.pinned))
                .count()
        })
    }

    /// Pins `tab`, which goes to its window's start, after the tabs pinned
    /// before it, or unpins it, which goes right after them; whether it is
    /// open.
    pub fn set_tab_pinned(&mut self, tab: TabId, pinned: bool) -> bool {
        let Some(window) = self.window_of_tab(tab) else {
            return false;
        };
        if self
            .tabs
            .get(&tab)
            .is_none_or(|shown| shown.marks.pinned == pinned)
        {
            return self.tabs.contains_key(&tab);
        }
        // Pinned, it leaves its group first, right after the group's tabs.
        if pinned {
            self.leave_group(tab);
        }
        // Its place among the others, of the pinned ones but itself, which
        // a tab not pinned before it, as the settings tab, leaves out.
        let others = self.pinned_in(window).saturating_sub(usize::from(!pinned));
        self.mark(tab, |marks| marks.pinned = pinned);
        self.move_tab(tab, window, others)
    }

    /// Makes a tab whose layout is `pane`, which the workspace holds, and
    /// returns its id; its window is to be set, as it goes into one.
    fn new_tab(&mut self, pane: PaneId) -> TabId {
        self.new_tab_as(pane, TabId::new())
    }

    /// Makes a tab of the id `tab` as [`Workspace::new_tab`] makes one, of
    /// its pane's title and color.
    fn new_tab_as(&mut self, pane: PaneId, tab: TabId) -> TabId {
        self.tab_of.insert(pane, tab);
        self.tabs.insert(
            tab,
            Tab {
                id: tab,
                window: WindowId::of(0),
                title: String::new(),
                color: None,
                own_title: None,
                own_color: None,
                place: None,
                layout: Layout::Leaf(pane),
                active: pane,
                zoomed: None,
                floating: Vec::new(),
                floating_shown: true,
                split_active: pane,
                marks: Marks::default(),
                used: 0,
                group: None,
            },
        );
        self.take_split_look(tab);
        tab
    }

    /// Gives `tab` the title and the color that the program of its split
    /// pane set, and whether it prints, as another pane of its layout
    /// becomes that pane: a floating pane that takes the keyboard leaves
    /// them as they were.
    fn take_split_look(&mut self, tab: TabId) {
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return;
        };
        let before = shown.look();
        if let Some(pane) = self.panes.get(&shown.split_active) {
            shown.title.clone_from(&pane.title);
            shown.color = pane.tab_color;
        }
        // Its place is the new pane's, which the app gives it anew.
        shown.place = None;
        let programs = self.programs_of(tab);
        if let Some(shown) = self.tabs.get_mut(&tab) {
            (
                shown.marks.running,
                shown.marks.alternate,
                shown.marks.printing,
            ) = programs;
        }
        self.tab_looked(tab, &before);
    }

    /// Opens a window whose one tab, which it shows, is `tab`, and returns
    /// its id.
    fn window_for(&mut self, tab: TabId) -> WindowId {
        self.window_of_id(tab, WindowId::new())
    }

    /// A window of the id `window`, of `tab` alone, as [`Workspace::window_for`]
    /// opens one.
    fn window_of_id(&mut self, tab: TabId, window: WindowId) -> WindowId {
        let session = self.session_for(self.window_of_tab(tab));
        if let Some(moved) = self.tabs.get_mut(&tab) {
            moved.window = window;
        }
        if let Some((settings, of)) = &mut self.settings
            && *settings == tab
        {
            *of = window;
        }
        self.windows.insert(
            window,
            Window {
                id: window,
                tabs: vec![tab],
                active: tab,
                number: None,
                keys: None,
                bell: false,
                focused: true,
                title: String::new(),
                quick: false,
                hidden: false,
                session,
                broadcast: BroadcastTo::Off,
            },
        );
        self.changed(WorkspaceEvent::WindowOpened {
            window: window.into(),
        });
        self.tab_shown(tab);
        window
    }

    /// Closes `tab`, with its panes, whose programs are hung up; its window
    /// shows the tab after it, or before it, if it showed that one, and
    /// closes if it has no tab left. Whether the tab was open.
    pub fn close_tab(&mut self, tab: TabId) -> bool {
        if !self.tabs.contains_key(&tab) && !self.is_settings(tab) {
            return false;
        }
        let left = self.detach_tab(tab);
        self.drop_tab(tab);
        self.tell_left(left);
        true
    }

    /// Takes `tab` out of its window's tabs, which shows the tab after it,
    /// or before it, if it showed that one, and which closes if it has none
    /// left; what it did, for the caller to tell after the tab's own
    /// change. The tab itself stays.
    fn detach_tab(&mut self, tab: TabId) -> Left {
        let Some(window_id) = self.window_of_tab(tab) else {
            return Left::Kept;
        };
        let Some(window) = self.windows.get_mut(&window_id) else {
            return Left::Kept;
        };
        let Some(index) = window.tabs.iter().position(|&id| id == tab) else {
            return Left::Kept;
        };
        window.tabs.remove(index);
        if window.tabs.is_empty() {
            let session = window.session;
            self.windows.remove(&window_id);
            return Left::Closed(window_id, session);
        }
        if window.active != tab {
            return Left::Kept;
        }
        let shown = window.tabs[index.min(window.tabs.len() - 1)];
        window.active = shown;
        Left::Shows(window_id, shown)
    }

    /// Tells what a tab's leaving did to its window.
    fn tell_left(&mut self, left: Left) {
        match left {
            Left::Kept => {}
            Left::Shows(window, tab) => {
                self.changed(WorkspaceEvent::TabActivated {
                    tab: tab.into(),
                    window: window.into(),
                });
                self.tab_shown(tab);
            }
            Left::Closed(window, session) => {
                self.changed(WorkspaceEvent::WindowClosed {
                    window: window.into(),
                });
                self.session_lost_window(session);
            }
        }
    }

    /// Gives `window` its `number` and the `keys` that bring it forward,
    /// as the platform writes them, which the plugins read; whether it is
    /// open.
    pub fn number_window(
        &mut self,
        window: WindowId,
        number: Option<u32>,
        keys: Option<String>,
    ) -> bool {
        let Some(shown) = self.windows.get_mut(&window) else {
            return false;
        };
        shown.number = number;
        shown.keys = keys;
        true
    }

    /// Marks `window` of a bell that rang while it had not the focus, or of
    /// none, as the app marks its title; whether it is open.
    pub fn set_window_bell(&mut self, window: WindowId, bell: bool) -> bool {
        let Some(shown) = self.windows.get_mut(&window) else {
            return false;
        };
        shown.bell = bell;
        true
    }

    /// Tells whether `window` has the keyboard's focus: a bell of its shown
    /// tab marks that tab while it has not, as one of a tab that does not
    /// show always does; as it takes it, its shown tab's bell is seen, the
    /// others' staying until they show. Whether it is open.
    pub fn set_window_focused(&mut self, window: WindowId, focused: bool) -> bool {
        let Some(shown) = self.windows.get_mut(&window) else {
            return false;
        };
        shown.focused = focused;
        let tab = shown.active;
        if focused {
            self.mark(tab, |marks| marks.bell = false);
        }
        // The settings' window takes the user from the terminals' as
        // another app does; a window whose pane waits for the keyboard,
        // which a plugin opened, is none that the user left or came back
        // to, as it takes the focus and leaves it to the user's; nor is one
        // that the app never told to have the focus one that the user left,
        // as a window that opens behind.
        let waits = self
            .active_pane(window)
            .is_some_and(|pane| self.waits_for_keyboard(pane));
        if self.settings_window() != Some(window) && !waits {
            if focused {
                let open = &self.windows;
                self.fronted
                    .retain(|&fronted| fronted != window && open.contains_key(&fronted));
                self.fronted.push(window);
                if std::mem::take(&mut self.left) {
                    self.returned_at = Some(Instant::now());
                }
            } else if self.fronted.last() == Some(&window) && !self.terminal_focused() {
                self.left = true;
            }
        }
        true
    }

    /// Whether the user is away from the terminals' windows: one had the
    /// focus and gave it up, none taking it since, whatever closed
    /// meanwhile. Not before any had the focus, as the app started behind.
    pub(super) fn away(&self) -> bool {
        self.left && !self.terminal_focused()
    }

    /// Whether a terminals' window has the keyboard's focus, as the app
    /// told it.
    fn terminal_focused(&self) -> bool {
        let settings = self.settings_window();
        self.windows
            .iter()
            .any(|(&id, window)| window.focused && Some(id) != settings)
    }

    /// The terminals' window that the user left, while none of them has the
    /// focus, as the app is behind another or the settings' window is in
    /// front: its keyboard stays with its pane until the user is back, as
    /// [`Workspace::popups_ready`] and a plugin's calls hold it. Of one
    /// that closed since, the one that had the focus before it, still
    /// open, or else another terminals' window, as the user is away all
    /// the same and a third party's calls are held of every window; none
    /// before any had the focus.
    pub fn left_window(&self) -> Option<WindowId> {
        if !self.away() {
            return None;
        }
        let settings = self.settings_window();
        self.fronted
            .iter()
            .rev()
            .find(|fronted| self.windows.contains_key(fronted))
            .or_else(|| self.windows.keys().find(|&&open| Some(open) != settings))
            .copied()
    }

    /// Gives `window` the title that the app shows in its titlebar, of
    /// none of its marks, for the plugins that draw it in the system's
    /// place; whether it changed.
    pub fn set_window_title(&mut self, window: WindowId, title: &str) -> bool {
        let Some(shown) = self.windows.get_mut(&window) else {
            return false;
        };
        if shown.title == title {
            return false;
        }
        title.clone_into(&mut shown.title);
        true
    }

    /// Gives `tab` a title of its own, in place of its program's, or with
    /// `None` gives its program's back, which its window takes as of its
    /// split pane's title; whether it is open.
    pub fn set_tab_title(&mut self, tab: TabId, title: Option<String>) -> bool {
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return false;
        };
        if shown.own_title != title {
            let before = shown.look();
            shown.own_title = title;
            // Its window takes it, as of its split pane's title.
            self.events.push(Event::TitleChanged(shown.split_active));
            self.tab_looked(tab, &before);
        }
        true
    }

    /// Gives `tab` its split pane's folder and program, as the app writes
    /// them, which its label takes without a title; whether it is open.
    pub fn set_tab_place(&mut self, tab: TabId, place: Option<String>) -> bool {
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return false;
        };
        if shown.place != place {
            let before = shown.look();
            shown.place = place;
            self.tab_looked(tab, &before);
        }
        true
    }

    /// Tells `tab-changed` of `tab` if its look, of [`Tab::look`], is
    /// another than `before`.
    fn tab_looked(&mut self, tab: TabId, before: &Look) {
        if self
            .tabs
            .get(&tab)
            .is_some_and(|shown| shown.look() != *before)
        {
            self.changed(WorkspaceEvent::TabChanged { tab: tab.into() });
        }
    }

    /// Gives `tab` a color of its own, in place of its program's, or with
    /// `None` gives its program's back; whether it is open.
    pub fn set_tab_color(&mut self, tab: TabId, color: Option<Rgb>) -> bool {
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return false;
        };
        let before = shown.look();
        shown.own_color = color;
        self.tab_looked(tab, &before);
        true
    }

    /// Closes `tab` as [`Workspace::close_tab`] does, as its plugins and its
    /// window learn, but keeps it until `until`, its panes' programs running
    /// and their output read, to give back: the settings tab, a tab of a
    /// gateway to tmux, and a window's last tab, which closes the window,
    /// close as before. Past
    /// [`sdk::MOST_CLOSED_TABS`] kept, the oldest are due at once, which the next
    /// [`Workspace::drop_closed_tabs`] closes for good. Whether the tab was
    /// open.
    pub fn close_tab_kept(&mut self, tab: TabId, until: Instant) -> bool {
        let Some(shown) = self.tabs.get(&tab) else {
            return self.close_tab(tab);
        };
        // A gateway's tab closes for good, so that its tmux client is hung
        // up, tmux's tabs closing with it.
        let gateway = shown.panes().iter().any(|pane| {
            self.panes
                .get(pane)
                .is_some_and(|pane| pane.gateway().is_some())
        });
        let window = shown.window;
        if gateway {
            return self.close_tab(tab);
        }
        let Some(index) = self
            .windows
            .get(&window)
            .filter(|shown| shown.tabs.len() > 1)
            .and_then(|shown| shown.tabs.iter().position(|&id| id == tab))
        else {
            return self.close_tab(tab);
        };
        let left = self.detach_tab(tab);
        let Some(kept) = self.tabs.remove(&tab) else {
            return false;
        };
        let mut panes = Vec::new();
        for pane in kept.panes() {
            self.tab_of.remove(&pane);
            self.waiting.remove(&pane);
            if let Some(gone) = self.panes.remove(&pane) {
                // Its agent leaves the windows, as the Dock's badge counts.
                if let Some(before) = gone.agent().and_then(Agent::state) {
                    self.events.push(Event::Agent {
                        pane,
                        name: gone.agent().map_or_default(Agent::name).to_owned(),
                        before: Some(before),
                        now: None,
                        told: false,
                    });
                }
                panes.push(gone);
            }
            self.changed(WorkspaceEvent::PaneClosed {
                pane: pane.into(),
                tab: tab.into(),
            });
        }
        self.changed(WorkspaceEvent::TabClosed {
            tab: tab.into(),
            window: window.into(),
        });
        self.lost_from_group(kept.group);
        self.closed.push(Closed {
            tab: kept,
            panes,
            window,
            index,
            until,
        });
        let past = self.closed.len().saturating_sub(sdk::MOST_CLOSED_TABS);
        if past > 0 {
            let now = Instant::now();
            for oldest in &mut self.closed[..past] {
                oldest.until = oldest.until.min(now);
            }
        }
        self.tell_left(left);
        true
    }

    /// Gives back the tab closed last that it keeps, at its place in its
    /// window, or of `fallback` once its window closed or is of a hidden
    /// session, which shows it, as a tab opened anew, of its panes, tells;
    /// none of none kept.
    pub fn reopen_tab(&mut self, fallback: WindowId) -> Option<TabId> {
        let closed = self.closed.pop()?;
        // A window that shows: not of a hidden session, which nothing would
        // show it in.
        let open = |window: &WindowId| {
            self.windows.contains_key(window)
                && self.settings_window() != Some(*window)
                && self.in_active_session(*window)
        };
        let window = if open(&closed.window) {
            closed.window
        } else if open(&fallback) {
            fallback
        } else {
            self.closed.push(closed);
            return None;
        };
        let Closed {
            mut tab,
            panes,
            index,
            ..
        } = closed;
        let id = tab.id;
        tab.window = window;
        let pinned = tab.marks.pinned;
        let ids: Vec<PaneId> = panes.iter().map(Pane::id).collect();
        for pane in panes {
            self.tab_of.insert(pane.id(), id);
            self.panes.insert(pane.id(), pane);
        }
        self.tabs.insert(id, tab);
        let held = self.pinned_in(window);
        if let Some(shown) = self.windows.get_mut(&window) {
            let index = if pinned {
                index.min(held)
            } else {
                index.clamp(held, shown.tabs.len())
            };
            shown.tabs.insert(index, id);
        }
        self.created(id, &ids);
        // Its group takes it back, where it stays.
        let group = self.tabs.get(&id).and_then(|shown| shown.group);
        self.lost_from_group(group);
        // Its agents come back to the windows, before its tab shows, which
        // sees those that are done.
        for &pane in &ids {
            if let Some(agent) = self.panes.get(&pane).and_then(Pane::agent)
                && let Some(now) = agent.state()
            {
                let name = agent.name().to_owned();
                self.events.push(Event::Agent {
                    pane,
                    name,
                    before: None,
                    now: Some(now),
                    told: false,
                });
            }
        }
        self.activate_tab(id);
        self.events.push(Event::Reopened(ids));
        Some(id)
    }

    /// Whether it keeps a closed tab to give back.
    pub fn keeps_closed_tabs(&self) -> bool {
        !self.closed.is_empty()
    }

    /// Whether `pane` is of a closed tab that it keeps.
    pub fn keeps_closed_pane(&self, pane: PaneId) -> bool {
        self.kept_pane(pane).is_some()
    }

    /// The pane `pane` of a closed tab that it keeps, whose terminal lives
    /// on to come back.
    pub fn kept_pane(&self, pane: PaneId) -> Option<&Pane> {
        self.closed
            .iter()
            .flat_map(|closed| &closed.panes)
            .find(|kept| kept.id() == pane)
    }

    /// When the first of the closed tabs that it keeps closes for good.
    pub fn next_closed_due(&self) -> Option<Instant> {
        self.closed.iter().map(|closed| closed.until).min()
    }

    /// Closes for good the closed tabs whose time is up at `now`, or every
    /// one of `all`, their panes' programs hung up: their panes, for the
    /// app to forget.
    pub fn drop_closed_tabs(&mut self, now: Instant, all: bool) -> Vec<PaneId> {
        let mut gone = Vec::new();
        self.closed.retain(|closed| {
            let due = all || closed.until <= now;
            if due {
                gone.extend(closed.panes.iter().map(Pane::id));
            }
            !due
        });
        gone
    }

    /// The tabs of `window`, in the order of their use, the one that showed
    /// last first, of the tabs' own order among those that never showed;
    /// none of a window that is not there.
    pub fn recent_tabs(&self, window: WindowId) -> Option<Vec<TabId>> {
        let mut tabs = self.windows.get(&window)?.tabs.clone();
        tabs.sort_by_key(|tab| std::cmp::Reverse(self.tabs.get(tab).map_or(0, |shown| shown.used)));
        Some(tabs)
    }

    /// Holds the order of the tabs' use, as Control is held while
    /// Control-Tab steps through it, or lets it go, as Control is released:
    /// the tab that each window shows then is its tab used last.
    pub fn hold_tab_order(&mut self, held: bool) {
        if std::mem::replace(&mut self.order_held, held) && !held {
            let shown: Vec<TabId> = self.windows.values().map(|window| window.active).collect();
            for tab in shown {
                self.used(tab);
            }
        }
    }

    /// Marks `tab` its window's tab used last.
    fn used(&mut self, tab: TabId) {
        if let Some(shown) = self.tabs.get_mut(&tab) {
            self.uses += 1;
            shown.used = self.uses;
        }
    }

    /// Shows `tab` in its window; whether it is open.
    pub fn activate_tab(&mut self, tab: TabId) -> bool {
        let Some(window) = self.window_of_tab(tab) else {
            return false;
        };
        let Some(shown) = self.windows.get_mut(&window) else {
            return false;
        };
        if shown.active != tab {
            shown.active = tab;
            self.changed(WorkspaceEvent::TabActivated {
                tab: tab.into(),
                window: window.into(),
            });
            self.tab_shown(tab);
        }
        true
    }

    /// Whether `tab`'s window shows it.
    fn is_shown(&self, tab: TabId) -> bool {
        self.tabs
            .get(&tab)
            .and_then(|shown| self.windows.get(&shown.window))
            .is_some_and(|window| window.active == tab)
    }

    /// Whether `tab`'s window has the keyboard's focus, as the app told.
    fn window_of_tab_focused(&self, tab: TabId) -> bool {
        self.tabs
            .get(&tab)
            .and_then(|shown| self.windows.get(&shown.window))
            .is_some_and(|window| window.focused)
    }

    /// The progress that `tab`'s panes tell: its active pane's, or the
    /// first of the others' in its layout's order.
    fn tab_progress(&self, tab: TabId) -> Option<terminal::Progress> {
        let tab = self.tabs.get(&tab)?;
        let of = |pane: PaneId| self.panes.get(&pane).and_then(Pane::progress);
        of(tab.active).or_else(|| tab.panes().into_iter().find_map(of))
    }

    /// The status that `tab`'s panes tell of their sessions: its active
    /// pane's, or the first of the others' in its layout's order.
    fn tab_status(&self, tab: TabId) -> Option<terminal::SessionStatus> {
        let tab = self.tabs.get(&tab)?;
        let of = |pane: PaneId| self.panes.get(&pane)?.session_status().cloned();
        of(tab.active).or_else(|| tab.panes().into_iter().find_map(of))
    }

    /// Whether the program of `tab`'s split pane prints of its own, while
    /// it is marked of one that runs, other than a shell, or runs
    /// elsewhere: a shell's prompt tells nothing.
    fn tab_printing(&self, tab: TabId) -> bool {
        self.programs_of(tab).2
    }

    /// The marks of `tab`'s programs: whether one of its panes runs a
    /// program other than a shell, whether its split pane's shows the
    /// alternate screen, and whether it prints of its own.
    fn programs_of(&self, tab: TabId) -> (bool, bool, bool) {
        let Some(tab) = self.tabs.get(&tab) else {
            return (false, false, false);
        };
        let running = tab
            .layout
            .panes()
            .into_iter()
            .any(|pane| self.panes.get(&pane).is_some_and(Pane::runs_program));
        let split = self.panes.get(&tab.split_active);
        let (runs, alternate) = split.map_or((false, false), |pane| pane.program);
        // A program elsewhere, whose foreground no one here sees, is taken
        // of its output alone.
        let runs = runs || split.is_some_and(Pane::runs_elsewhere);
        let printing = runs && split.is_some_and(Pane::printing);
        (running, runs && alternate, printing)
    }

    /// Takes `tab`'s programs' marks anew, as one of its panes' program, or
    /// its panes, changed; whether it is open.
    fn look_at_programs(&mut self, tab: TabId) -> bool {
        let programs = self.programs_of(tab);
        self.mark(tab, |marks| {
            (marks.running, marks.alternate, marks.printing) = programs;
        })
    }

    /// Changes `tab`'s marks as `change` does, which `tab-changed` tells if
    /// they changed; whether it is open.
    fn mark(&mut self, tab: TabId, change: impl FnOnce(&mut Marks)) -> bool {
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return false;
        };
        let before = shown.look();
        change(&mut shown.marks);
        self.tab_looked(tab, &before);
        true
    }

    /// `tab` shows in its window: the output and the bell that came while
    /// it did not show are seen, and what its agents did; it is its
    /// window's tab used last, unless the order of use holds.
    fn tab_shown(&mut self, tab: TabId) {
        if !self.order_held {
            self.used(tab);
        }
        self.unfold_group_of(tab);
        let panes = self.tabs.get(&tab).map_or_default(Tab::panes);
        for pane in panes {
            self.change_agent(pane, false, Agent::seen);
        }
        let (agent, message) = self.tab_agent(tab);
        self.mark(tab, |marks| {
            marks.activity = false;
            marks.bell = false;
            marks.agent = agent;
            marks.agent_message = message;
        });
    }

    /// The state that `tab` shows of its panes' agents, the most urgent.
    /// and the message of the first of its panes' agents that waits of
    /// one.
    fn tab_agent(&self, tab: TabId) -> (Option<sdk::AgentState>, Option<String>) {
        let Some(tab) = self.tabs.get(&tab) else {
            return (None, None);
        };
        let agents: Vec<&Agent> = tab
            .layout
            .panes()
            .into_iter()
            .filter_map(|pane| self.panes.get(&pane)?.agent())
            .collect();
        let state = agent::most_urgent(agents.iter().map(|agent| agent.state()));
        let message = agents
            .iter()
            .find_map(|agent| agent.message())
            .map(str::to_owned);
        (state, message)
    }

    /// Marks `tab` of its panes' agents' state and message.
    fn mark_agent(&mut self, tab: TabId) {
        let (agent, message) = self.tab_agent(tab);
        self.mark(tab, |marks| {
            marks.agent = agent;
            marks.agent_message = message;
        });
    }

    /// Changes the agent of `pane`, if it has one, as `change` does: a
    /// change of its state is told, of whether it asked for the user by a
    /// notification of its own, `told`, and its tab takes it.
    ///
    /// What its status told that it did or failed, once seen, goes from
    /// its terminal's records, the rest telling its state; an agent spent,
    /// of no state nor status, whose program left or that the config does
    /// not list, goes from its pane.
    fn change_agent(&mut self, pane: PaneId, told: bool, change: impl FnOnce(&mut Agent)) {
        let Some(shown) = self.panes.get_mut(&pane) else {
            return;
        };
        let Some(mut agent) = shown.agent.take() else {
            return;
        };
        let before = agent.state();
        let looked = (agent.message().map(str::to_owned), agent.progress());
        change(&mut agent);
        if agent.is_told()
            && matches!(before, Some(sdk::AgentState::Done | sdk::AgentState::Error))
            && agent.state().is_none()
        {
            // Of no record left, an agent of the config's program keeps
            // telling its status, of no guess, and another is spent.
            let rest = shown
                .terminal()
                .map_or_else(Told::default, |mut terminal| forget_finished(&mut terminal));
            let keeps = agent.is_listed() || rest != Told::default();
            agent.told(keeps.then_some(rest), None);
        }
        let now = agent.state();
        let relooked = looked != (agent.message().map(str::to_owned), agent.progress());
        if before != now {
            agent.changed_at(Instant::now());
        }
        let name = agent.name().to_owned();
        if !agent.is_spent() {
            shown.agent = Some(agent);
        }
        let tab = self.tab_of.get(&pane).copied();
        if before != now {
            self.events.push(Event::Agent {
                pane,
                name,
                before,
                now,
                told: told && now == Some(sdk::AgentState::Waiting),
            });
        }
        if let Some(tab) = tab.filter(|_| before != now || relooked) {
            self.mark_agent(tab);
            let progress = self.tab_progress(tab);
            self.mark(tab, |marks| marks.progress = progress);
        }
    }

    /// Lets `pane` go, which `gone` held as it closed: the window of tmux's
    /// tabs that it showed as their gateway closes, its tmux client hung up
    /// with its PTY, tmux's session running on; and its agent is gone, if
    /// it showed a state, as the Dock's badge counts it.
    fn pane_gone(&mut self, pane: PaneId, gone: Option<Pane>) {
        let tmux = gone.as_ref().and_then(Pane::tmux_window);
        let agent = gone.and_then(|gone| gone.agent);
        if let Some(window) = tmux {
            self.close_window(window);
        }
        let Some(agent) = agent else {
            return;
        };
        if let Some(before) = agent.state() {
            self.events.push(Event::Agent {
                pane,
                name: agent.name().to_owned(),
                before: Some(before),
                now: None,
                told: false,
            });
        }
    }

    /// Takes the agents' `settings`, as the config gives them.
    pub fn set_agent_settings(&mut self, settings: AgentSettings) {
        self.agents = settings;
    }

    /// Keeps the ssh session that runs in the foreground of `pane`, as the
    /// app finds it, `seen`, or none as it leaves; whether the pane is open
    /// and held another.
    pub fn set_pane_ssh(&mut self, pane: PaneId, seen: Option<crate::ssh::Seen>) -> bool {
        let Some(shown) = self.panes.get_mut(&pane) else {
            return false;
        };
        let changed = shown.ssh != seen;
        shown.ssh = seen;
        changed
    }

    /// Marks `pane` of the AI agent of the program `name` that runs in its
    /// foreground, as the app finds it, or of none: an agent of another
    /// name starts anew, of no state; whether the pane is open.
    ///
    /// A program that tells its status keeps its states while its group
    /// holds the foreground, whether the config lists it or not; once
    /// another holds it, as its program exited, its records of work, of
    /// waiting and of idle go, and what it did or failed stays until seen,
    /// unless an agent of the config's comes.
    pub fn set_pane_agent(&mut self, pane: PaneId, name: Option<&str>) -> bool {
        let Some(shown) = self.panes.get_mut(&pane) else {
            return false;
        };
        let group = shown.foreground_group();
        if let Some(agent) = shown
            .agent
            .as_mut()
            .filter(|agent| agent.is_told() && self.agents.on)
        {
            if agent.told_group() == group {
                if let Some(name) = name {
                    agent.listed_as(name);
                }
                return true;
            }
            let rest = shown.terminal().and_then(|mut terminal| {
                terminal.forget_statuses(|status| {
                    matches!(status.state, StatusState::Done | StatusState::Error)
                });
                Told::of(&terminal)
            });
            self.change_agent(pane, false, |agent| {
                agent.leave();
                agent.told(rest, None);
            });
        }
        let Some(shown) = self.panes.get_mut(&pane) else {
            return false;
        };
        let current = shown.agent.as_ref();
        if current
            .filter(|agent| !agent.has_left())
            .map(Agent::program)
            == name
            || (name.is_none() && current.is_some_and(Agent::has_left))
        {
            return true;
        }
        let before = shown.agent.as_ref().and_then(Agent::state);
        let gone = shown.agent.take();
        shown.agent = name.map(Agent::new);
        if let (Some(gone), Some(before)) = (gone, before) {
            self.events.push(Event::Agent {
                pane,
                name: gone.name().to_owned(),
                before: Some(before),
                now: None,
                told: false,
            });
        }
        if let Some(tab) = self.tab_of.get(&pane).copied() {
            self.mark_agent(tab);
        }
        true
    }

    /// The user typed into `pane`, keys, a text or a paste: what its agent
    /// waited for is answered, and what it did is seen.
    pub fn typed(&mut self, pane: PaneId) {
        let now = Instant::now();
        self.typed_at = Some(now);
        self.commanded = false;
        self.change_agent(pane, false, |agent| agent.typed(now));
    }

    /// The user ran a command, of a key, a menu or a click on a plugin's
    /// view, rather than typing: a plugin's popup that comes of it takes
    /// the keyboard at once, as [`Workspace::open_plugin_popup`] tells,
    /// while the user is away too, as of a global key, of the command's
    /// turn and chain alone ([`Workspace::turn_ended`]), and the pause
    /// after the user's return ends.
    pub fn commanded(&mut self) {
        self.commanded = true;
        self.returned_at = None;
        self.asked = Some(Instant::now());
    }

    /// Whether the call under way is of an act of the user's, as
    /// [`Workspace::commanded`] and [`Workspace::set_asked`] tell.
    pub fn asked(&self) -> bool {
        self.asked.is_some()
    }

    /// The instant of the user's act that the call under way is of, if it
    /// is of one.
    pub fn asked_at(&self) -> Option<Instant> {
        self.asked
    }

    /// Notes the user's act that the call under way is of, by its instant,
    /// or none: its chain's, as a plugin's call of a thread of its own ends
    /// after the turn of its act, or none of a call that no act began, as
    /// a timer's or an event's: what it was.
    pub fn set_asked(&mut self, asked: Option<Instant>) -> Option<Instant> {
        std::mem::replace(&mut self.asked, asked)
    }

    /// The app's turn ended: an act of the user's in it asks for nothing
    /// more, but in the calls of its chain, which keep its ask.
    pub fn turn_ended(&mut self) {
        self.asked = None;
    }

    /// How many agents wait for the user, of every pane.
    pub fn agents_waiting(&self) -> usize {
        self.panes
            .values()
            .filter(|pane| pane.agent().and_then(Agent::state) == Some(sdk::AgentState::Waiting))
            .count()
    }

    /// Marks `tab`'s active pane of a program other than a shell running
    /// in its foreground, or of none, and of whether it shows the
    /// alternate screen, as [`Workspace::set_pane_running`] does; whether
    /// the tab is open.
    pub fn set_tab_running(&mut self, tab: TabId, running: bool, alternate: bool) -> bool {
        let Some(active) = self.tabs.get(&tab).map(|tab| tab.active) else {
            return false;
        };
        self.set_pane_running(active, running, alternate)
    }

    /// Marks `pane` of a program other than a shell running in its
    /// foreground, or of none, and of whether it shows the alternate
    /// screen, as the app finds them: its tab runs one while any of its
    /// panes does, and takes the alternate screen of its split pane's; a
    /// program that leaves takes its session's status and its progress
    /// away; whether the pane is open.
    pub fn set_pane_running(&mut self, pane: PaneId, running: bool, alternate: bool) -> bool {
        let Some(shown) = self.panes.get_mut(&pane) else {
            return false;
        };
        shown.set_running(running);
        // A program's session's status and progress go with it.
        let left = shown.program.0 && !running;
        let forgot_status = left && shown.forget_session_status();
        let forgot_progress = left && shown.progress.take().is_some();
        shown.program = (running, alternate);
        if let Some(tab) = self.tab_of.get(&pane).copied() {
            self.look_at_programs(tab);
            if forgot_status || forgot_progress {
                let (status, progress) = (self.tab_status(tab), self.tab_progress(tab));
                self.mark(tab, |marks| {
                    (marks.status, marks.progress) = (status, progress);
                });
            }
        }
        true
    }

    /// Marks `tab` of the keyboard's protected input, or of none, as the
    /// app has it; whether it is open.
    pub fn set_tab_secure(&mut self, tab: TabId, secure: bool) -> bool {
        self.mark(tab, |marks| marks.secure = secure)
    }

    /// Marks `tab` of the state of an AI agent that runs in it, or of
    /// none; whether it is open.
    pub fn set_tab_agent(&mut self, tab: TabId, agent: Option<sdk::AgentState>) -> bool {
        self.mark(tab, |marks| marks.agent = agent)
    }

    /// Moves `tab` to `window`, its own or another, at `index` of that
    /// window's tabs, or at their end past them; the window that it leaves
    /// shows the tab after it, or before it, if it showed this one, and
    /// closes if it has none left; the window that takes it shows the tab
    /// that it showed. Whether both are open.
    pub fn move_tab(&mut self, tab: TabId, window: WindowId, index: usize) -> bool {
        let Some(from) = self.window_of_tab(tab) else {
            return false;
        };
        // The settings' window of their own takes no other tab, nor gives
        // its own.
        if let Some(settings) = self.settings_window()
            && (settings == window || settings == from)
            && from != window
        {
            return false;
        }
        if !self.windows.contains_key(&window) {
            return false;
        }
        let was = self.windows[&from].tabs.iter().position(|&id| id == tab);
        let left = if from == window {
            if let Some(window) = self.windows.get_mut(&window) {
                window.tabs.retain(|&id| id != tab);
            }
            Left::Kept
        } else {
            self.detach_tab(tab)
        };
        if let Some(moved) = self.tabs.get_mut(&tab) {
            moved.window = window;
        }
        if let Some((settings, of)) = &mut self.settings
            && *settings == tab
        {
            *of = window;
        }
        // A pinned tab among the pinned ones, the others after them.
        let pinned = self.pinned_in(window);
        let held = self.tabs.get(&tab).is_some_and(|shown| shown.marks.pinned);
        let mut placed = 0;
        if let Some(window) = self.windows.get_mut(&window) {
            placed = if held {
                index.min(pinned)
            } else {
                index.clamp(pinned, window.tabs.len())
            };
            window.tabs.insert(placed, tab);
        }
        if from != window || was != Some(placed) {
            self.changed(WorkspaceEvent::TabMoved {
                tab: tab.into(),
                from: from.into(),
                window: window.into(),
                index: placed,
            });
        }
        self.tell_left(left);
        true
    }

    /// Moves `tab` to a window of its own, which shows it, and returns that
    /// window; a tab alone in its window stays there.
    pub fn tab_to_new_window(&mut self, tab: TabId) -> Option<WindowId> {
        let from = self.window_of_tab(tab)?;
        if self.windows.get(&from)?.tabs.len() == 1 {
            return Some(from);
        }
        let left = self.detach_tab(tab);
        let window = self.window_for(tab);
        self.changed(WorkspaceEvent::TabMoved {
            tab: tab.into(),
            from: from.into(),
            window: window.into(),
            index: 0,
        });
        self.tell_left(left);
        Some(window)
    }

    /// Splits the part of `pane` along `direction`, with `new` on `side`,
    /// in `pane`'s tab, whose zoom it ends, and returns the new pane's id;
    /// the tab's keyboard stays where it was.
    pub fn split(
        &mut self,
        pane: PaneId,
        direction: Direction,
        new: Pane,
        side: Side,
    ) -> Option<PaneId> {
        let tab_id = *self.tab_of.get(&pane)?;
        let tab = self.tabs.get_mut(&tab_id)?;
        let id = new.id();
        if !tab.layout.split(pane, direction, id, side) {
            return None;
        }
        tab.zoomed = None;
        self.panes.insert(id, new);
        self.tab_of.insert(id, tab_id);
        self.changed(WorkspaceEvent::PaneCreated {
            pane: id.into(),
            tab: tab_id.into(),
        });
        self.changed(WorkspaceEvent::LayoutChanged { tab: tab_id.into() });
        Some(id)
    }

    /// Takes `pane` out of its tab's layout, its room to its sibling, and
    /// the tab's keyboard and zoom away from it, and tells the change of the
    /// layout; a tab that it leaves without panes leaves its window, which
    /// closes if it has no tab left. The pane itself stays. Returns the tab
    /// that it left, if it was in one, and, if that tab is left empty, what
    /// its leaving did to its window, which the caller tells after the
    /// tab's end.
    fn detach_pane(&mut self, pane: PaneId) -> Option<(TabId, Option<Left>)> {
        let tab_id = self.tab_of.remove(&pane)?;
        let tab = self.tabs.get_mut(&tab_id)?;
        let split = tab.split_active;
        let nearest = if let Some(at) = tab.floating.iter().position(|of| of.pane == pane) {
            // A floating pane: the keyboard to the one in front of those
            // left, or to the layout's pane that had it last.
            tab.floating.remove(at);
            tab.shown_floating()
                .last()
                .map_or(tab.split_active, |front| front.pane)
        } else if let Some(nearest) = tab.layout.remove(pane) {
            if tab.split_active == pane {
                tab.split_active = nearest;
            }
            nearest
        } else if let Some(at) = tab.floating.iter().rposition(|floating| !floating.popup) {
            // Its layout's one pane, whose place the floating pane in front
            // takes, so that the tab stays; a popup, which runs a command of
            // its own, never takes it.
            let front = tab.floating.remove(at);
            tab.layout = Layout::Leaf(front.pane);
            tab.split_active = front.pane;
            front.pane
        } else {
            // Its one pane, of no floating pane but popups, which close with
            // the tab.
            let popups: Vec<PaneId> = tab
                .floating
                .drain(..)
                .map(|floating| floating.pane)
                .collect();
            for popup in popups {
                self.tab_of.remove(&popup);
                let gone = self.panes.remove(&popup);
                self.pane_gone(popup, gone);
                self.waiting.remove(&popup);
                self.changed(WorkspaceEvent::PaneClosed {
                    pane: popup.into(),
                    tab: tab_id.into(),
                });
            }
            return Some((tab_id, Some(self.detach_tab(tab_id))));
        };
        let refocused = tab.active == pane;
        if refocused {
            tab.active = nearest;
        }
        if tab.zoomed == Some(pane) {
            tab.zoomed = None;
        }
        if tab.split_active == split {
            self.look_at_programs(tab_id);
        } else {
            self.take_split_look(tab_id);
        }
        self.changed(WorkspaceEvent::LayoutChanged { tab: tab_id.into() });
        if refocused {
            self.changed(WorkspaceEvent::PaneFocused {
                pane: nearest.into(),
                tab: tab_id.into(),
            });
        }
        Some((tab_id, None))
    }

    /// Closes `pane`, whose program is hung up: its room goes to its
    /// sibling, and its tab's keyboard, if it had it, to the sibling's pane
    /// nearest to it; a tab that it leaves without panes closes, and a
    /// window without tabs. Whether it was open.
    pub fn close_pane(&mut self, pane: PaneId) -> bool {
        let Some(&tab) = self.tab_of.get(&pane) else {
            return false;
        };
        let gone = self.panes.remove(&pane);
        self.pane_gone(pane, gone);
        self.waiting.remove(&pane);
        self.changed(WorkspaceEvent::PaneClosed {
            pane: pane.into(),
            tab: tab.into(),
        });
        if let Some((tab, Some(left))) = self.detach_pane(pane) {
            if let Some(gone) = self.tabs.remove(&tab) {
                self.changed(WorkspaceEvent::TabClosed {
                    tab: tab.into(),
                    window: gone.window.into(),
                });
                self.lost_from_group(gone.group);
            }
            self.tell_left(left);
        }
        true
    }

    /// Gives `pane` its tab's keyboard; whether it is open. A zoom of
    /// another pane of its tab ends, so that the keyboard is on a pane that
    /// shows.
    pub fn focus_pane(&mut self, pane: PaneId) -> bool {
        let Some(&tab_id) = self.tab_of.get(&pane) else {
            return false;
        };
        // A pane that waited for the keyboard has it.
        self.waiting_keyboard.retain(|&waiting| waiting != pane);
        let Some(tab) = self.tabs.get_mut(&tab_id) else {
            return false;
        };
        // A floating pane comes in front of the others, which show, over a
        // zoomed pane too; a pane of the layout is the one that takes the
        // keyboard back as they hide.
        let floating = tab.is_floating(pane);
        let split = tab.split_active;
        let mut moved = false;
        if floating {
            if tab.floating.last().is_some_and(|front| front.pane != pane)
                && let Some(at) = tab.floating.iter().position(|of| of.pane == pane)
            {
                let raised = tab.floating.remove(at);
                tab.floating.push(raised);
                moved = true;
            }
            // A popup shows of its own, the others hidden still.
            if !tab.floating_shown && !tab.is_popup(pane) {
                tab.floating_shown = true;
                moved = true;
            }
        } else {
            tab.split_active = pane;
        }
        let unzoomed = !floating && tab.zoomed.is_some_and(|zoomed| zoomed != pane);
        if unzoomed {
            tab.zoomed = None;
        }
        let refocused = tab.active != pane;
        tab.active = pane;
        // The tab's look is its split pane's, which a floating pane leaves.
        if tab.split_active != split {
            self.take_split_look(tab_id);
        }
        if refocused {
            self.changed(WorkspaceEvent::PaneFocused {
                pane: pane.into(),
                tab: tab_id.into(),
            });
        }
        if unzoomed || moved {
            self.changed(WorkspaceEvent::LayoutChanged { tab: tab_id.into() });
        }
        true
    }

    /// Sets the ratio of the split at `path` of `tab`'s layout, or, with
    /// `None`, shares its room by its parts' weights; whether a split is
    /// there. A tab of Lokyr's takes it within [`Ratio::MIN`] and
    /// [`Ratio::MAX`]; a tab of tmux's as it is, tmux keeping a cell at
    /// least of each pane.
    pub fn set_ratio(&mut self, tab: TabId, path: &[Side], ratio: Option<Ratio>) -> bool {
        let ratio = if self.is_tmux_tab(tab) {
            ratio
        } else {
            ratio.map(Ratio::bounded)
        };
        self.relayout(tab, |layout| layout.set_ratio(path, ratio))
    }

    /// Moves the `edge` of `pane` by `by`, a share of the room of the split
    /// whose divider it is: right and down for a positive one; whether
    /// `pane` has such an edge. A tab of tmux's takes the share as it is,
    /// as [`Layout::resize_of_cells`] does.
    pub fn resize_pane(&mut self, pane: PaneId, edge: Edge, by: f64) -> bool {
        let Some(&tab) = self.tab_of.get(&pane) else {
            return false;
        };
        if self.is_tmux_tab(tab) {
            return self.relayout(tab, |layout| layout.resize_of_cells(pane, edge, by));
        }
        self.relayout(tab, |layout| layout.resize(pane, edge, by))
    }

    /// Swaps `pane` and `with`, of one tab, each taking the other's room,
    /// the tab's keyboard staying with its pane; whether both are of one
    /// tab. Of tmux's, tmux swaps them, as [`Workspace::tmux_swap`] asks.
    pub fn swap_panes(&mut self, pane: PaneId, with: PaneId) -> bool {
        let (Some(tab), Some(other)) = (self.tab_of(pane), self.tab_of(with)) else {
            return false;
        };
        if tab != other {
            return false;
        }
        match self.tmux_swap(pane, with) {
            Routed::Lokyr => self.relayout(tab, |layout| layout.swap(pane, with)),
            Routed::Tmux => true,
            Routed::Refused => false,
        }
    }

    /// Shares the room of every split of `tab` by its parts' weights;
    /// whether the tab is open.
    pub fn equalize(&mut self, tab: TabId) -> bool {
        self.relayout(tab, |layout| {
            layout.equalize();
            true
        })
    }

    /// Changes `tab`'s layout with `change`, and tells it if the layout is
    /// another; what `change` returns, or false without the tab. A tab of
    /// tmux's keeps its layout, which tmux lays out as the change would,
    /// as [`Workspace::tmux_relayout`] asks, its layout then tmux's.
    fn relayout(&mut self, tab: TabId, change: impl FnOnce(&mut Layout) -> bool) -> bool {
        if self.is_tmux_tab(tab) {
            let Some(mut after) = self.tabs.get(&tab).map(|shown| shown.layout.clone()) else {
                return false;
            };
            let done = change(&mut after);
            return done && self.tmux_relayout(tab, &after) == Routed::Tmux;
        }
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return false;
        };
        let before = shown.layout.clone();
        let done = change(&mut shown.layout);
        if shown.layout != before {
            self.changed(WorkspaceEvent::LayoutChanged { tab: tab.into() });
        }
        done
    }

    /// Zooms `pane`, which takes its tab's whole room and its keyboard, or,
    /// with `None`, ends `tab`'s zoom; whether `pane` is one of `tab`'s.
    pub fn zoom(&mut self, tab: TabId, pane: Option<PaneId>) -> bool {
        let Some(shown) = self.tabs.get_mut(&tab) else {
            return false;
        };
        if pane.is_some_and(|pane| !shown.layout.contains(pane)) {
            return false;
        }
        if shown.zoomed != pane {
            shown.zoomed = pane;
            self.changed(WorkspaceEvent::LayoutChanged { tab: tab.into() });
        }
        // The keyboard on the pane that shows.
        if let Some(pane) = pane {
            self.focus_pane(pane);
        }
        true
    }

    /// Moves the panes of `tab` beside `pane`, of another tab, at its
    /// `edge`, `tab`'s layout whole in that half of `pane`'s part, half and
    /// half: `tab` goes, its programs running on, and its window shows the
    /// tab next to it, or closes if it has none left; `pane`'s tab, its zoom
    /// ended, shows in its window, its keyboard at the pane of `tab` that had
    /// it. Whether both are open, and `pane` is not of `tab`.
    pub fn tab_into_pane(&mut self, tab: TabId, pane: PaneId, edge: Edge) -> bool {
        let Some(&into) = self.tab_of.get(&pane) else {
            return false;
        };
        if into == tab {
            return false;
        }
        let (Some(moving), Some(target)) = (self.tabs.get(&tab), self.tabs.get(&into)) else {
            return false;
        };
        let mut grafted = target.layout.clone();
        if !grafted.graft(pane, edge, moving.layout.clone(), Some(Ratio::HALF)) {
            return false;
        }
        let left = self.detach_tab(tab);
        let Some(moved) = self.tabs.remove(&tab) else {
            return false;
        };
        let panes = moved.panes();
        // Its keyboard on a floating pane, which shows: the tab's floating
        // panes show with it, as a floating pane focused shows them, so that
        // the keys go to a pane drawn; a popup shows of its own.
        let floats = moved.is_floating(moved.active) && !moved.is_popup(moved.active);
        let Some(target) = self.tabs.get_mut(&into) else {
            return false;
        };
        target.layout = grafted;
        target.zoomed = None;
        target.active = moved.active;
        // Its floating panes float over the tab that takes it, its split
        // pane the tab's.
        target.floating.extend(moved.floating);
        target.floating_shown |= floats;
        target.split_active = moved.split_active;
        for &moved_pane in &panes {
            self.tab_of.insert(moved_pane, into);
        }
        for &moved_pane in &panes {
            self.changed(WorkspaceEvent::PaneMoved {
                pane: moved_pane.into(),
                from: tab.into(),
                tab: into.into(),
            });
        }
        self.changed(WorkspaceEvent::TabClosed {
            tab: tab.into(),
            window: moved.window.into(),
        });
        self.lost_from_group(moved.group);
        self.take_split_look(into);
        self.changed(WorkspaceEvent::LayoutChanged { tab: into.into() });
        self.changed(WorkspaceEvent::PaneFocused {
            pane: moved.active.into(),
            tab: into.into(),
        });
        self.tell_left(left);
        self.activate_tab(into);
        true
    }

    /// Moves `pane` out of its tab into a tab of its own in `window`, at
    /// `index` of its tabs, or at their end past them, and returns that
    /// tab; a pane alone in its tab moves with it, and a popup, which stays
    /// over its tab, not at all.
    pub fn pane_to_new_tab(
        &mut self,
        pane: PaneId,
        window: WindowId,
        index: usize,
    ) -> Option<TabId> {
        let tab = *self.tab_of.get(&pane)?;
        if !self.windows.contains_key(&window)
            || self.settings_window() == Some(window)
            || self.is_popup(pane)
        {
            return None;
        }
        if self.tabs.get(&tab)?.alone(pane) {
            return self.move_tab(tab, window, index).then_some(tab);
        }
        self.detach_pane(pane);
        let created = self.insert_tab(window, pane, index);
        self.created(created, &[]);
        self.changed(WorkspaceEvent::PaneMoved {
            pane: pane.into(),
            from: tab.into(),
            tab: created.into(),
        });
        Some(created)
    }

    /// Moves `pane` out of its tab into a window of its own, and returns
    /// that window; a pane alone in its tab moves with it, as
    /// [`Workspace::tab_to_new_window`] moves a tab, and a popup not at
    /// all.
    pub fn pane_to_new_window(&mut self, pane: PaneId) -> Option<WindowId> {
        let tab = *self.tab_of.get(&pane)?;
        if self.is_popup(pane) {
            return None;
        }
        if self.tabs.get(&tab)?.alone(pane) {
            return self.tab_to_new_window(tab);
        }
        let session = self.session_for(self.window_of_tab(tab));
        self.detach_pane(pane);
        let created = self.new_tab(pane);
        let window = self.window_for(created);
        if let Some(shown) = self.windows.get_mut(&window) {
            shown.session = session;
        }
        self.created(created, &[]);
        self.changed(WorkspaceEvent::PaneMoved {
            pane: pane.into(),
            from: tab.into(),
            tab: created.into(),
        });
        Some(window)
    }
}

/// Takes away the records of `terminal` of what its programs did or
/// failed, as seen: what the rest tell, nothing of none, its program
/// telling its status still.
fn forget_finished(terminal: &mut Terminal) -> Told {
    terminal
        .forget_statuses(|status| !matches!(status.state, StatusState::Done | StatusState::Error));
    Told::of(terminal).unwrap_or_default()
}
