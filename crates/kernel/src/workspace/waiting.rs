//! What waits for the user's keyboard: a pane that a plugin's call moved
//! the keyboard to, a plugin's popup among them, a window that it opened,
//! a view of its own, or a session that it made or switched to, while the
//! user typed, while the pane with the keyboard hid its input, as at a
//! password's prompt, or while the user was away, the app behind another.
//! The keyboard stays with the user's pane, and goes to what waits as the
//! user pauses, or as the user clicks it; the session shows at the pause.

use std::time::{Duration, Instant};

use super::{Pane, PaneId, SessionId, TabId, WindowId, Workspace};

/// How long after the user's last key a plugin's popup, or a pane that a
/// plugin moved the keyboard to, waits to take the keyboard.
pub const POPUP_PAUSE: Duration = Duration::from_secs(1);

/// How soon what waits for the keyboard looks again while the pane that
/// has it hides its input, as at a password's prompt, first: each look in
/// vain twice as late as the last, up to [`POPUP_LATEST_LOOK`].
const POPUP_LOOK: Duration = Duration::from_millis(250);

/// How late what waits looks again at most, the input hidden.
const POPUP_LATEST_LOOK: Duration = Duration::from_secs(2);

/// A session that a plugin switched to, or made, while the user typed,
/// which shows at the pause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WaitingSession {
    /// The session.
    pub session: SessionId,
    /// Whether its first window opens as it shows, of a session that the
    /// plugin made, of no window yet.
    pub first_window: bool,
    /// The folder of that window's pane, a path absolute or from `~`, the
    /// app's of none.
    pub directory: Option<String>,
}

impl Workspace {
    /// Whether the keyboard of `tab` takes the user's keys at `now`: its
    /// pane hides its input, or the user is typing, as [`Workspace::typing`]
    /// tells; or the user is away, as [`Workspace::away`] tells, every
    /// keyboard staying where the user left it, whose next keys there may
    /// come unseen, but for what a command that the user runs from where
    /// they are asks.
    pub(super) fn keyboard_busy(&self, tab: TabId, now: Instant) -> bool {
        let hides = self
            .tabs
            .get(&tab)
            .and_then(|tab| self.panes.get(&tab.active))
            .is_some_and(Pane::hides_input);
        let away = self.away() && self.asked.is_none();
        hides || away || self.typing(now).is_some()
    }

    /// Whether the keyboard of `window`, the one with the focus or the one
    /// that the user left, takes the user's keys at `now`, so that a plugin
    /// moves it not, as [`Workspace::open_plugin_popup`] tells of its tab.
    pub fn keyboard_held(&self, window: WindowId, now: Instant) -> bool {
        self.windows
            .get(&window)
            .is_some_and(|shown| self.keyboard_busy(shown.active, now))
    }

    /// Gives the keyboard of `window` back to `pane`, the user's, its tab
    /// active, if a plugin's call moved it to another pane of the window,
    /// which waits for it as a plugin's popup does; whether it moved.
    /// Nothing of a `pane` that closed or left the window.
    pub fn give_keyboard_back(&mut self, window: WindowId, pane: PaneId) -> bool {
        let Some(moved) = self.active_pane(window).filter(|&moved| moved != pane) else {
            return false;
        };
        let Some(&tab) = self.tab_of.get(&pane) else {
            return false;
        };
        if self.tabs.get(&tab).map(|tab| tab.window) != Some(window) {
            return false;
        }
        self.activate_tab(tab);
        self.focus_pane(pane);
        self.begin_waiting_for_keyboard(moved);
        true
    }

    /// The end of the pause after the user's last key, while the user is
    /// typing at `now`: within [`POPUP_PAUSE`] of a key typed after the
    /// last command that the user ran; none otherwise.
    fn typing(&self, now: Instant) -> Option<Instant> {
        let typed = self.typed_at.filter(|_| !self.commanded)?;
        Some(typed + POPUP_PAUSE).filter(|&end| end > now)
    }

    /// Notes that `pane` waits for the keyboard, a plugin's popup or a pane
    /// that a plugin moved it to, as the user typed, or as the app found
    /// the keyboard held by a panel of its window: it takes it as
    /// [`Workspace::popups_ready`] finds it ready, its tab and its window
    /// too. One put back to wait looks on as seldom as before.
    pub fn wait_for_keyboard(&mut self, pane: PaneId) {
        if !self.waiting_keyboard.contains(&pane) {
            self.waiting_keyboard.push(pane);
        }
    }

    /// Notes that `pane` begins to wait for the keyboard, as
    /// [`Workspace::wait_for_keyboard`] does, which looks again soon.
    pub fn begin_waiting_for_keyboard(&mut self, pane: PaneId) {
        self.wait_for_keyboard(pane);
        self.popups_looked = 0;
    }

    /// Whether `pane` waits for the keyboard.
    pub fn waits_for_keyboard(&self, pane: PaneId) -> bool {
        self.waiting_keyboard.contains(&pane)
    }

    /// Notes that `waiting`, a session that a plugin switched to or made
    /// while the user typed, shows at the pause, as
    /// [`Workspace::session_ready`] finds it, in place of one that waited
    /// before it.
    pub fn wait_for_session(&mut self, waiting: WaitingSession) {
        self.waiting_session = Some(waiting);
        self.popups_looked = 0;
    }

    /// Notes that `window`, which a plugin's call opened while the user
    /// typed, leaves the focus to the window that has it as it shows, as
    /// [`Workspace::takes_held_window`] tells the app.
    pub fn hold_window(&mut self, window: WindowId) {
        if !self.held_windows.contains(&window) {
            self.held_windows.push(window);
        }
    }

    /// Whether `window`, which shows now, leaves the focus to the window
    /// that has it, as a plugin opened it while the user typed; it is told
    /// once.
    pub fn takes_held_window(&mut self, window: WindowId) -> bool {
        let held = self.held_windows.contains(&window);
        // Those that closed before they showed are forgotten too.
        let windows = &self.windows;
        self.held_windows
            .retain(|&kept| kept != window && windows.contains_key(&kept));
        held
    }

    /// The end of the pause after the user came back to a terminals'
    /// window from none, while it lasts at `now`: what waited meanwhile
    /// leaves the user's first keys to the pane that they left. None once
    /// the user ran a command since.
    fn returning(&self, now: Instant) -> Option<Instant> {
        let returned = self.returned_at?;
        Some(returned + POPUP_PAUSE).filter(|&end| end > now)
    }

    /// Notes whether a plugin's view waits for the keyboard too, which the
    /// app keeps, as a panel of a plugin's that took the focus while the
    /// user typed: [`Workspace::popups_due`] looks for it as for a pane
    /// that waits, one that begins to wait soon.
    pub fn set_view_waiting(&mut self, waiting: bool) {
        if waiting && !self.waiting_view {
            self.popups_looked = 0;
        }
        self.waiting_view = waiting;
    }

    /// When what waits for the keyboard looks again, as of `now`: at the
    /// pause after the user's last key, or after the user came back, or,
    /// as the input hides, a while after `now`, each look in vain later
    /// than the last; none while nothing waits, nor while no terminals'
    /// window has the focus, the user away or the app started behind,
    /// which the next window to take the focus ends.
    pub fn popups_due(&self, now: Instant) -> Option<Instant> {
        if self.waiting_keyboard.is_empty() && self.waiting_session.is_none() && !self.waiting_view
        {
            return None;
        }
        if !self.terminal_focused() {
            return None;
        }
        let look = POPUP_LOOK
            .saturating_mul(1 << self.popups_looked.min(8))
            .min(POPUP_LATEST_LOOK);
        let pause = self.typing(now).max(self.returning(now));
        Some(pause.unwrap_or(now + look))
    }

    /// Whether the user's keyboard takes the user's keys at `now`: of the
    /// window with the focus, as the app told it, and of `tab`, if given;
    /// or the user is away, of no terminals' window with the focus, or
    /// just back.
    fn user_busy(&self, tab: Option<TabId>, now: Instant) -> bool {
        if self.away() || self.returning(now).is_some() {
            return true;
        }
        let focused = self
            .windows
            .values()
            .find(|window| window.focused)
            .is_some_and(|window| self.keyboard_busy(window.active, now));
        focused
            || tab.map_or_else(
                || self.typing(now).is_some(),
                |tab| self.keyboard_busy(tab, now),
            )
    }

    /// Whether the keyboard of `window` may go from its pane at `now` to
    /// a plugin's view that waited for it: the user neither types nor is
    /// away or just back, and neither its pane nor the pane of the window
    /// with the focus hides its input.
    pub fn keyboard_free(&self, window: WindowId, now: Instant) -> bool {
        self.windows
            .get(&window)
            .is_some_and(|shown| !self.user_busy(Some(shown.active), now))
    }

    /// The panes that waited for the keyboard and may take it at `now`,
    /// for the app to give it to, their tabs and their windows too, which
    /// wait no more; those that closed wait no more either, nor do those
    /// that took it as the user clicked them.
    pub fn popups_ready(&mut self, now: Instant) -> Vec<PaneId> {
        let mut ready = Vec::new();
        for pane in std::mem::take(&mut self.waiting_keyboard) {
            let Some(&tab) = self.tab_of.get(&pane) else {
                continue;
            };
            if self.user_busy(Some(tab), now) {
                self.waiting_keyboard.push(pane);
            } else {
                ready.push(pane);
            }
        }
        if self.typing(now).is_none() {
            self.popups_looked = self.popups_looked.saturating_add(1);
        }
        ready
    }

    /// The session that waited to show and may at `now`, for the app to
    /// switch to, which waits no more; none while the user types, or of
    /// one that closed.
    pub fn session_ready(&mut self, now: Instant) -> Option<WaitingSession> {
        let session = self.waiting_session.as_ref()?.session;
        if self.session(session).is_none() {
            self.waiting_session = None;
            return None;
        }
        if self.user_busy(None, now) {
            return None;
        }
        self.waiting_session.take()
    }
}
