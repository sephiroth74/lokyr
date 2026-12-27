//! tmux's windows across a gateway's pane, shown as the tabs of a window
//! of their own, each of its window's panes in its splits: a terminal of no
//! PTY each, whose output tmux's pane gives and whose input goes to it.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::PathBuf;
use std::time::Instant;

use lokyr_tmux::{self as tmux, Split};

use super::gateway::{Reserved, Shown, TmuxWindow};
use super::layout::{Direction, Layout, Ratio};
use super::{Grid, Pane, PaneId, Source, TabId, Workspace, WorkspaceEvent};

/// What makes the pane of a tmux pane: a terminal of the id and the
/// `Grid`, whose input goes to the writer, and its source, as
/// [`Pane::of_source`] makes one.
pub type MakePane<'a> =
    dyn FnMut(PaneId, Grid, Box<dyn Write + Send>) -> (Pane, Option<Source>) + 'a;

/// A tab that shows a window of tmux's: the pane of its gateway, tmux's
/// window, and the size, its columns and its rows, of each of the tab's
/// panes that are tmux's, as tmux lays them out, the zoomed one's the
/// window's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TmuxTab {
    /// The pane in tmux's control mode that shows the window.
    pub gateway: PaneId,
    /// tmux's window.
    pub window: tmux::WindowId,
    /// The size of tmux's window, its columns and its rows.
    pub size: (u16, u16),
    /// Each of the tab's tmux panes, of its size.
    pub sizes: BTreeMap<PaneId, (u16, u16)>,
}

impl Workspace {
    /// The window of tmux's that `tab` shows, if it shows one, and the
    /// sizes of its panes.
    pub fn tmux_tab(&self, tab: TabId) -> Option<TmuxTab> {
        self.panes.values().find_map(|pane| {
            let state = pane.gateway.as_ref()?;
            let (&window, _) = state.shown.tabs.iter().find(|(_, shown)| **shown == tab)?;
            let known = state.windows().get(&window)?;
            let cells = |n: u32| u16::try_from(n).unwrap_or(u16::MAX);
            let laid: BTreeMap<tmux::PaneId, (u16, u16)> = known
                .layout
                .sizes()
                .into_iter()
                .map(|(pane, width, height)| (pane, tmux::terminal_size(width, height)))
                .collect();
            let root = &known.layout.root;
            let sizes = state
                .shown
                .panes
                .iter()
                .filter(|(_, (of, _))| *of == window)
                .filter_map(|(tmux_pane, &(_, id))| {
                    let size = if known.zoomed && known.active == Some(*tmux_pane) {
                        tmux::terminal_size(root.width, root.height)
                    } else {
                        *laid.get(tmux_pane)?
                    };
                    Some((id, size))
                })
                .collect();
            Some(TmuxTab {
                gateway: pane.id(),
                window,
                size: (cells(root.width), cells(root.height)),
                sizes,
            })
        })
    }

    /// Whether `tab` shows a window of tmux's, which takes no floating pane
    /// nor popup, as tmux has none.
    pub fn is_tmux_tab(&self, tab: TabId) -> bool {
        self.panes.values().any(|pane| {
            pane.gateway
                .as_ref()
                .is_some_and(|state| state.shown.tabs.values().any(|&shown| shown == tab))
        })
    }

    /// Tells tmux that `tab`'s window has room for `size`, its columns and
    /// its rows, at the pace of [`super::RESIZE_PACE`] after `now`, which
    /// [`Pane::pace`] of its gateway keeps: when to tell it, if it waits.
    pub fn tell_tmux_size(
        &mut self,
        tab: &TmuxTab,
        size: (u16, u16),
        now: Instant,
    ) -> Option<Instant> {
        self.panes
            .get_mut(&tab.gateway)?
            .tell_tmux_size(tab.window, size, now)
    }

    /// Shows what tmux told across `gateway`, a pane in tmux's control
    /// mode, once it changed: a window of a tab each of tmux's windows, in
    /// their order, a tab's splits its window's layout, each of tmux's
    /// panes a pane that `make` makes, whose output tmux's pane gives and
    /// whose input goes to it; a tab's title its window's name, its
    /// keyboard on its window's active pane, zoomed as that window is, and
    /// the window showing the session's current window, as tmux changes
    /// them. What Lokyr closed opens not again: a tab, a pane, or the whole
    /// window, after which nothing shows. Nothing shows before tmux told
    /// its version, nor of a version that Lokyr refuses.
    pub fn show_tmux(&mut self, gateway: PaneId, make: &mut MakePane<'_>) {
        let Some(pane) = self.panes.get_mut(&gateway) else {
            return;
        };
        let cell = pane.grid();
        // Not while a listing is under way, which tells where the panes
        // that left their windows went: a pane that tmux moves to a new
        // window leaves its layout before the window is known.
        let Some(state) = pane
            .gateway
            .as_mut()
            .filter(|state| state.unshown && !state.lists() && state.takes())
        else {
            return;
        };
        state.unshown = false;
        let (windows, current) = (state.windows().clone(), state.current());
        let mut shown = std::mem::take(&mut state.shown);
        let mut reserved = std::mem::take(&mut state.reserved);
        self.let_go(gateway, &mut shown);
        if !shown.closed {
            self.show_windows(gateway, &mut shown, &mut reserved, &windows, cell, make);
            self.show_focus(&mut shown, &windows, current);
        }
        if let Some(state) = self
            .panes
            .get_mut(&gateway)
            .and_then(|pane| pane.gateway.as_mut())
        {
            state.shown = shown;
            state.reserved = reserved;
        }
        self.settle_tmux_terminals(gateway);
    }

    /// Gives each pane of tmux's that `gateway` shows the terminal device
    /// of its tmux pane, as tmux told it, whose settings tell whether it
    /// hides what is typed, as at a password's prompt: of a tmux on this
    /// Mac alone, whose client, the `tmux -CC` that tmux names, runs in the
    /// gateway's foreground; none of a tmux elsewhere, such as over ssh,
    /// whose devices are another machine's.
    pub(super) fn settle_tmux_terminals(&mut self, gateway: PaneId) {
        let Some(pane) = self.panes.get(&gateway) else {
            return;
        };
        let Some(state) = pane.gateway.as_ref() else {
            return;
        };
        let local = state
            .client()
            .zip(pane.foreground_group())
            .is_some_and(|(client, group)| lokyr_pty::process_group(client) == Some(group));
        let devices: Vec<(PaneId, Option<PathBuf>)> = state
            .shown
            .panes
            .iter()
            .map(|(&tmux_pane, &(_, id))| {
                let device = local.then(|| state.tty(tmux_pane)).flatten();
                (id, device.map(PathBuf::from))
            })
            .collect();
        for (id, device) in devices {
            if let Some(pane) = self.panes.get_mut(&id) {
                pane.set_source_terminal(device);
            }
        }
    }

    /// Lets go of what Lokyr closed or moved of what `shown` holds, which
    /// shows no more: the window, its tabs and its panes.
    fn let_go(&mut self, gateway: PaneId, shown: &mut Shown) {
        if shown
            .window
            .is_some_and(|window| !self.windows.contains_key(&window))
        {
            for &pane in shown.panes.keys() {
                self.unroute_tmux_pane(gateway, pane);
            }
            *shown = Shown {
                closed: true,
                ..Shown::default()
            };
            return;
        }
        let tabs = &self.tabs;
        shown.tabs.retain(|window, tab| {
            let kept = tabs
                .get(tab)
                .is_some_and(|tab| Some(tab.window) == shown.window);
            if !kept {
                shown.let_go_tabs.insert(*window);
            }
            kept
        });
        let mut gone = Vec::new();
        for (&pane, &(window, id)) in &shown.panes {
            let tab = shown.tabs.get(&window);
            let kept = tab.is_some_and(|&tab| {
                self.tab_of.get(&id) == Some(&tab)
                    && self
                        .tabs
                        .get(&tab)
                        .is_some_and(|tab| tab.layout.contains(id))
            });
            if !kept {
                gone.push((pane, id));
            }
        }
        for (pane, id) in gone {
            shown.panes.remove(&pane);
            shown.let_go_panes.insert(pane);
            // A pane that closed takes nothing more; one moved away keeps
            // its output.
            if !self.panes.contains_key(&id) {
                self.unroute_tmux_pane(gateway, pane);
            }
        }
    }

    /// Shows `windows` as tabs and their panes as splits, as
    /// [`Workspace::show_tmux`] does, of `cell`'s size of a cell, a tab or
    /// a pane that tmux made of Lokyr's command of the id that `reserved`
    /// gives it; a pane that went to another of tmux's windows moves to its
    /// tab, of its screen, but the last of its tab, which shows anew.
    fn show_windows(
        &mut self,
        gateway: PaneId,
        shown: &mut Shown,
        reserved: &mut Reserved,
        windows: &BTreeMap<tmux::WindowId, TmuxWindow>,
        cell: Grid,
        make: &mut MakePane<'_>,
    ) {
        // The windows that show, in their order, and where each pane is.
        let mut ordered: Vec<(&tmux::WindowId, &TmuxWindow)> = windows
            .iter()
            .filter(|(window, _)| !shown.let_go_tabs.contains(window))
            .collect();
        ordered.sort_by_key(|(_, window)| window.index);
        let mut wanted = BTreeMap::new();
        for &(&window, known) in &ordered {
            for pane in known.layout.panes() {
                if !shown.let_go_panes.contains(&pane) {
                    wanted.insert(pane, window);
                }
            }
        }
        // The panes that went to another window, which move out of their
        // tabs, but the last of theirs; and those that went, whose
        // terminals close, as those of the windows that went.
        let mut moving: BTreeMap<tmux::WindowId, Vec<(PaneId, TabId)>> = BTreeMap::new();
        for (&pane, entry) in &mut shown.panes {
            let (window, id) = *entry;
            let Some(&to) = wanted.get(&pane).filter(|&&to| to != window) else {
                continue;
            };
            let Some(&from) = self.tab_of.get(&id) else {
                continue;
            };
            if self.tabs.get(&from).is_none_or(|tab| tab.alone(id)) {
                continue;
            }
            self.detach_pane(id);
            moving.entry(to).or_default().push((id, from));
            *entry = (to, id);
        }
        let mut closing = BTreeSet::new();
        let mut left = Vec::new();
        shown.panes.retain(|pane, &mut (window, id)| {
            let kept = wanted.get(pane) == Some(&window);
            if !kept {
                closing.insert(id);
                left.push(*pane);
            }
            kept
        });
        for pane in left {
            self.unroute_tmux_pane(gateway, pane);
        }
        let mut closing_tabs = Vec::new();
        shown.tabs.retain(|window, tab| {
            let kept = windows.contains_key(window);
            if !kept {
                closing_tabs.push(*tab);
            }
            kept
        });
        // Each window's tab, of its new panes.
        for &(&window, known) in &ordered {
            let mut new = Vec::new();
            for (pane, width, height) in known.layout.sizes() {
                if wanted.get(&pane) != Some(&window) || shown.panes.contains_key(&pane) {
                    continue;
                }
                let Some(input) = self
                    .panes
                    .get(&gateway)
                    .and_then(|gateway| gateway.tmux_input(pane))
                else {
                    continue;
                };
                let (columns, rows) = tmux::terminal_size(width, height);
                let grid = Grid {
                    columns,
                    rows,
                    ..cell
                };
                let id = reserved
                    .panes
                    .remove(&pane)
                    .filter(|id| !self.panes.contains_key(id))
                    .unwrap_or_else(PaneId::new);
                let (mut made, source) = make(id, grid, Box::new(input));
                // Its sizes tmux's, which its output tells.
                made.take_sizes_of_source();
                if let (Some(source), Some(gateway)) = (source, self.panes.get(&gateway)) {
                    gateway.route_tmux_pane(pane, source);
                }
                shown.panes.insert(pane, (window, made.id()));
                new.push(made);
            }
            let panes: BTreeMap<tmux::PaneId, PaneId> = shown
                .panes
                .iter()
                .filter(|(_, (of, _))| *of == window)
                .map(|(&pane, &(_, id))| (pane, id))
                .collect();
            let Some(tree) = tree_of(&known.layout.splits(), &panes) else {
                continue;
            };
            let mut moved = moving.remove(&window).unwrap_or_default();
            let tab = match shown.tabs.get(&window) {
                Some(&tab) => tab,
                None => {
                    let Some(tab) =
                        self.open_tmux_tab(shown, reserved, window, &mut new, &mut moved)
                    else {
                        continue;
                    };
                    shown.tabs.insert(window, tab);
                    tab
                }
            };
            self.take_tmux_layout(tab, tree, new, &moved, &closing);
            if self
                .tabs
                .get(&tab)
                .is_some_and(|shown| shown.own_title.as_deref() != Some(known.name.as_str()))
            {
                self.set_tab_title(tab, Some(known.name.clone()));
            }
        }
        for tab in closing_tabs {
            self.close_tab(tab);
        }
        // The panes that closed of no tab's change: those of a tab that
        // went of the windows that stay.
        for pane in closing {
            if self.panes.contains_key(&pane) {
                self.close_pane(pane);
            }
        }
        self.order_tmux_tabs(shown, &ordered);
    }

    /// Opens the tab of tmux's `window`, of the first of its panes `new`
    /// or `moved`, which it takes, of the id that `reserved` gives it, in
    /// `shown`'s window, or a window of its own of the first: none of no
    /// pane.
    fn open_tmux_tab(
        &mut self,
        shown: &mut Shown,
        reserved: &mut Reserved,
        window: tmux::WindowId,
        new: &mut Vec<Pane>,
        moved: &mut Vec<(PaneId, TabId)>,
    ) -> Option<TabId> {
        let id = reserved
            .tabs
            .remove(&window)
            .filter(|id| !self.tabs.contains_key(id));
        let Some(shown_window) = shown.window else {
            if new.is_empty() {
                return None;
            }
            let opened = self.open_window(new.remove(0));
            shown.window = Some(opened);
            return Some(self.windows[&opened].active);
        };
        if !new.is_empty() {
            let first = new.remove(0);
            let id = id.unwrap_or_else(TabId::new);
            return self.open_tab_as(shown_window, first, usize::MAX, id);
        }
        if moved.is_empty() {
            return None;
        }
        let (first, from) = moved.remove(0);
        let tab = self.insert_tab(shown_window, first, usize::MAX);
        self.created(tab, &[]);
        self.changed(WorkspaceEvent::PaneMoved {
            pane: first.into(),
            from: from.into(),
            tab: tab.into(),
        });
        Some(tab)
    }

    /// Gives `tab` the layout `tree`, of the panes `new`, which the
    /// workspace takes, and `moved`, of the tabs that they come from, its
    /// panes that `tree` lacks closing; a pane of the tab's own that is not
    /// tmux's, as `closing` tells those that are, stays right of tmux's.
    fn take_tmux_layout(
        &mut self,
        tab_id: TabId,
        mut tree: Layout,
        new: Vec<Pane>,
        moved: &[(PaneId, TabId)],
        closing: &BTreeSet<PaneId>,
    ) {
        let Some(tab) = self.tabs.get(&tab_id) else {
            return;
        };
        let own: Vec<PaneId> = tab
            .layout
            .panes()
            .into_iter()
            .filter(|pane| !tree.contains(*pane) && !closing.contains(pane))
            .filter(|pane| !new.iter().any(|new| new.id() == *pane))
            .filter(|pane| !moved.iter().any(|&(moved, _)| moved == *pane))
            .collect();
        for pane in own {
            tree = Layout::Split {
                direction: Direction::Horizontal,
                ratio: None,
                first: Box::new(tree),
                second: Box::new(Layout::Leaf(pane)),
            };
        }
        for pane in new {
            let id = pane.id();
            self.panes.insert(id, pane);
            self.tab_of.insert(id, tab_id);
            self.changed(WorkspaceEvent::PaneCreated {
                pane: id.into(),
                tab: tab_id.into(),
            });
        }
        for &(id, from) in moved {
            self.tab_of.insert(id, tab_id);
            self.changed(WorkspaceEvent::PaneMoved {
                pane: id.into(),
                from: from.into(),
                tab: tab_id.into(),
            });
        }
        let Some(tab) = self.tabs.get_mut(&tab_id) else {
            return;
        };
        if tab.layout == tree {
            return;
        }
        let gone: Vec<PaneId> = tab
            .layout
            .panes()
            .into_iter()
            .filter(|pane| !tree.contains(*pane))
            .collect();
        tab.layout = tree;
        let split = tab.split_active;
        if !tab.layout.contains(tab.split_active) {
            tab.split_active = tab.layout.first_pane();
        }
        let refocused = !tab.layout.contains(tab.active) && !tab.is_floating(tab.active);
        if refocused {
            tab.active = tab.split_active;
        }
        if tab.zoomed.is_some_and(|pane| !tab.layout.contains(pane)) {
            tab.zoomed = None;
        }
        let active = tab.active;
        let moved = tab.split_active != split;
        for pane in gone {
            self.tab_of.remove(&pane);
            let closed = self.panes.remove(&pane);
            self.pane_gone(pane, closed);
            self.waiting.remove(&pane);
            self.changed(WorkspaceEvent::PaneClosed {
                pane: pane.into(),
                tab: tab_id.into(),
            });
        }
        if moved {
            self.take_split_look(tab_id);
        }
        self.changed(WorkspaceEvent::LayoutChanged { tab: tab_id.into() });
        if refocused {
            self.changed(WorkspaceEvent::PaneFocused {
                pane: active.into(),
                tab: tab_id.into(),
            });
        }
    }

    /// Puts the tabs of `shown` in the order of `ordered`, tmux's windows',
    /// in the places among their window's tabs that they take.
    fn order_tmux_tabs(&mut self, shown: &Shown, ordered: &[(&tmux::WindowId, &TmuxWindow)]) {
        let Some(window) = shown.window else {
            return;
        };
        let tabs: Vec<TabId> = ordered
            .iter()
            .filter_map(|(window, _)| shown.tabs.get(window).copied())
            .collect();
        for (at, &tab) in tabs.iter().enumerate() {
            let Some(shown_window) = self.windows.get(&window) else {
                return;
            };
            let places: Vec<usize> = shown_window
                .tabs
                .iter()
                .enumerate()
                .filter(|(_, id)| tabs.contains(id))
                .map(|(place, _)| place)
                .collect();
            if let Some(&place) = places.get(at)
                && shown_window.tabs[place] != tab
            {
                self.move_tab(tab, window, place);
            }
        }
    }

    /// Gives each tab the keyboard of its window's active pane and its
    /// zoom, and the window the session's current window's tab, as they
    /// changed since they showed.
    fn show_focus(
        &mut self,
        shown: &mut Shown,
        windows: &BTreeMap<tmux::WindowId, TmuxWindow>,
        current: Option<tmux::WindowId>,
    ) {
        shown.focus.retain(|window, _| windows.contains_key(window));
        for (window, known) in windows {
            let Some(&tab) = shown.tabs.get(window) else {
                continue;
            };
            let focus = (known.active, known.zoomed);
            if shown.focus.get(window) == Some(&focus) {
                continue;
            }
            let active = known
                .active
                .and_then(|pane| shown.panes.get(&pane))
                .map(|&(_, id)| id);
            // tmux tells a new pane active before the layout that shows it,
            // which may come in a later read: the keyboard waits for the pane.
            if active.is_some() || known.active.is_none() {
                shown.focus.insert(*window, focus);
            }
            if let Some(active) = active {
                self.focus_pane(active);
            }
            let zoomed = known.zoomed.then_some(active).flatten();
            if self.tabs.get(&tab).is_some_and(|tab| tab.zoomed != zoomed) {
                self.zoom(tab, zoomed);
            }
        }
        // tmux tells a new window current before it tells the window: its
        // tab shows once it opens.
        if current != shown.current
            && let Some(&tab) = current.and_then(|window| shown.tabs.get(&window))
        {
            shown.current = current;
            self.activate_tab(tab);
        }
    }

    /// Routes tmux's `pane`'s output nowhere, in `gateway`'s control mode.
    fn unroute_tmux_pane(&self, gateway: PaneId, pane: tmux::PaneId) {
        if let Some(gateway) = self.panes.get(&gateway) {
            gateway.unroute_tmux_pane(pane);
        }
    }
}

/// The layout of `split` of the panes of `panes`, a split of a part of none
/// of them its other part's; none of no pane.
fn tree_of(split: &Split, panes: &BTreeMap<tmux::PaneId, PaneId>) -> Option<Layout> {
    match split {
        Split::Pane(pane) => panes.get(pane).map(|&id| Layout::Leaf(id)),
        Split::Parts {
            direction,
            share,
            first,
            second,
        } => match (tree_of(first, panes), tree_of(second, panes)) {
            (Some(first), Some(second)) => Some(Layout::Split {
                direction: match direction {
                    tmux::Direction::Horizontal => Direction::Horizontal,
                    tmux::Direction::Vertical => Direction::Vertical,
                },
                ratio: Some(Ratio::of_cells(*share)),
                first: Box::new(first),
                second: Box::new(second),
            }),
            (first, second) => first.or(second),
        },
    }
}

mod acts;

pub use acts::Routed;

#[cfg(test)]
pub(super) mod tests;
