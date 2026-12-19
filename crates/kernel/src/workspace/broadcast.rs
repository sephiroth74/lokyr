//! A window's broadcast of the typed input: the keys, the input method's
//! text and the user's pastes go to the pane that has its keyboard, or to
//! every pane of its tab or of the window too, each encoded of its own
//! terminal's modes, but the panes left out, which take their own alone,
//! and the read-only ones, which take none.
//! What is typed while the pane's program hides its input, as a password's
//! prompt does, goes to the panes that hide theirs alone, as the same
//! password typed at several hosts' prompts: none of a shell that would
//! echo it, keep it in its history or in its scrollback.

use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host::BroadcastTo;

use super::{Pane, PaneId, TabId, WindowId, Workspace};

impl Workspace {
    /// Where `window`'s typed input goes beside the pane that has its
    /// keyboard; off of a window that is not there.
    pub fn broadcast(&self, window: WindowId) -> BroadcastTo {
        self.windows
            .get(&window)
            .map_or(BroadcastTo::Off, |shown| shown.broadcast)
    }

    /// Sends `window`'s typed input to `to`; whether the window is there.
    pub fn set_broadcast(&mut self, window: WindowId, to: BroadcastTo) -> bool {
        let Some(shown) = self.windows.get_mut(&window) else {
            return false;
        };
        if shown.broadcast != to {
            shown.broadcast = to;
            self.broadcast_changed(window);
        }
        true
    }

    /// Leaves `pane` out of its window's broadcast, or takes it back in;
    /// whether it is there.
    pub fn set_pane_broadcast(&mut self, pane: PaneId, left_out: bool) -> bool {
        let Some(shown) = self.panes.get_mut(&pane) else {
            return false;
        };
        if shown.broadcast_left != left_out {
            shown.broadcast_left = left_out;
            if let Some(window) = self.window_of_pane(pane) {
                self.broadcast_changed(window);
            }
        }
        true
    }

    /// Makes `pane` read-only, its program taking no input, or takes that
    /// back; whether it is there. Its tab's mark, its window's broadcast
    /// and its view change with it.
    pub fn set_read_only(&mut self, pane: PaneId, read_only: bool) -> bool {
        let Some(shown) = self.panes.get_mut(&pane) else {
            return false;
        };
        if shown.read_only == read_only {
            return true;
        }
        shown.read_only = read_only;
        if let Some(tab) = self.tab_of(pane) {
            self.changed(WorkspaceEvent::PaneChanged {
                pane: pane.into(),
                tab: tab.into(),
            });
            self.changed(WorkspaceEvent::TabChanged { tab: tab.into() });
        }
        if let Some(window) = self.window_of_pane(pane) {
            self.broadcast_changed(window);
        }
        true
    }

    /// Whether the panes of `tab` take its window's broadcast: every tab's
    /// of a broadcast to the window's panes, the window's active tab's of
    /// a broadcast to the tab's.
    pub fn broadcasts_tab(&self, tab: TabId) -> bool {
        let Some(window) = self.window_of_tab(tab) else {
            return false;
        };
        match self.broadcast(window) {
            BroadcastTo::Off => false,
            BroadcastTo::Tab => self
                .windows
                .get(&window)
                .is_some_and(|shown| shown.active == tab),
            BroadcastTo::Window => true,
        }
    }

    /// The panes of `window` left out of its broadcast, in their order.
    pub fn broadcast_left_out(&self, window: WindowId) -> Vec<PaneId> {
        self.panes_of(window)
            .into_iter()
            .filter(|pane| {
                self.panes
                    .get(pane)
                    .is_some_and(|shown| shown.broadcast_left)
            })
            .collect()
    }

    /// The panes that the input typed into `pane` goes to: `pane` first,
    /// then the others that take its window's broadcast, of its tab or of
    /// the window, in their order, as [`Workspace::takes_broadcast`] tells
    /// them, and, while `pane`'s program hides its input, as a password's
    /// prompt, those whose programs hide theirs alone; `pane` alone of a
    /// broadcast that is off, of a pane that takes none, as one left out,
    /// one whose program ended, a popup or one of a tab that does not
    /// broadcast.
    pub fn broadcast_panes(&self, pane: PaneId) -> Vec<PaneId> {
        let mut panes = vec![pane];
        let Some(window) = self.window_of_pane(pane) else {
            return panes;
        };
        if !self.takes_broadcast(pane) {
            return panes;
        }
        let others = match self.broadcast(window) {
            BroadcastTo::Off => return panes,
            BroadcastTo::Tab => self
                .tab_of(pane)
                .and_then(|tab| self.tabs.get(&tab))
                .map_or_else(Vec::new, takers),
            BroadcastTo::Window => self.windows.get(&window).map_or_else(Vec::new, |shown| {
                shown
                    .tabs
                    .iter()
                    .filter_map(|tab| self.tabs.get(tab))
                    .flat_map(takers)
                    .collect()
            }),
        };
        // A look at each terminal's settings, of a pane that hides its
        // input alone, fresh as the input comes, a terminal elsewhere's
        // too, which may have changed them of no output.
        let hides = |shown: &Pane| {
            shown.look_at_input_again();
            shown.hides_input()
        };
        let hidden = self.panes.get(&pane).is_some_and(hides);
        panes.extend(others.into_iter().filter(|&other| {
            other != pane
                && self.panes.get(&other).is_some_and(|shown| {
                    !shown.broadcast_left
                        && !shown.read_only
                        && !shown.is_kept()
                        && (!hidden || hides(shown))
                })
        }));
        panes
    }

    /// Whether the input typed into its window goes to `pane` as it is
    /// typed now, as the broadcast's ring tells: a pane that takes the
    /// broadcast, as [`Workspace::takes_broadcast`] tells it, of the input
    /// typed into the pane with the window's keyboard, which hides it, as a
    /// password's prompt, only of a pane that hides its own too.
    pub fn hears_broadcast(&self, pane: PaneId) -> bool {
        if !self.takes_broadcast(pane) {
            return false;
        }
        let Some(focused) = self
            .window_of_pane(pane)
            .and_then(|window| self.focused(window))
        else {
            return true;
        };
        focused.id() == pane
            || !self.takes_broadcast(focused.id())
            || !focused.hides_input()
            || self.panes.get(&pane).is_some_and(Pane::hides_input)
    }

    /// Whether `pane` takes its window's broadcast, and broadcasts what is
    /// typed into it: a pane of a tab that broadcasts, as
    /// [`Workspace::broadcasts_tab`] tells it, that shows, not hidden by a
    /// zoom, nor a popup, which runs a command of its own, nor left out,
    /// nor read-only, nor of a program that ended.
    pub fn takes_broadcast(&self, pane: PaneId) -> bool {
        let Some(shown) = self.panes.get(&pane) else {
            return false;
        };
        if shown.broadcast_left || shown.read_only || shown.is_kept() {
            return false;
        }
        self.tab_of(pane).is_some_and(|tab| {
            self.broadcasts_tab(tab)
                && self
                    .tabs
                    .get(&tab)
                    .is_some_and(|held| takers(held).contains(&pane))
        })
    }

    /// The window that holds `pane`, if one does.
    fn window_of_pane(&self, pane: PaneId) -> Option<WindowId> {
        self.tab_of(pane).and_then(|tab| self.window_of_tab(tab))
    }

    /// Records that `window`'s broadcast changed, for the embedder.
    fn broadcast_changed(&mut self, window: WindowId) {
        self.changed(WorkspaceEvent::BroadcastChanged {
            window: window.into(),
        });
    }
}

/// The panes of `tab` that a broadcast reaches: those that show, but the
/// panes that a zoom hides and the popups.
fn takers(tab: &super::Tab) -> Vec<PaneId> {
    let shown = match tab.zoomed() {
        Some(zoomed) => {
            let mut shown = vec![zoomed];
            shown.extend(tab.shown_floating().map(|floating| floating.pane));
            shown
        }
        None => tab.shown_panes(),
    };
    shown
        .into_iter()
        .filter(|&pane| !tab.is_popup(pane))
        .collect()
}
