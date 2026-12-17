//! Lokyr's acts on the tabs and the panes that show tmux's windows and
//! panes, which tmux's commands do, Lokyr showing what tmux then tells; and
//! the moves that tmux has no part in, out of tmux's window or into it,
//! refused.

use lokyr_tmux::{self as tmux, Cell, Command, Kind, Start};

use super::super::gateway::Promise;
use super::super::layout::{Direction, Layout, Side};
use super::super::{PaneId, TabId, WindowId, Workspace, is_shell};

/// What became of an act of Lokyr's on a tab or a pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Routed {
    /// It is not of tmux's, nor into tmux's window: Lokyr does it.
    Lokyr,
    /// It is of tmux's, which was asked to do it: what tmux does shows as
    /// it tells it.
    Tmux,
    /// It is of tmux's, or into tmux's window, which it is not done of.
    Refused,
}

impl Workspace {
    /// The gateway of tmux's pane that `pane` shows, that pane's window
    /// and that pane, if it shows one.
    fn tmux_pane_of(&self, pane: PaneId) -> Option<(PaneId, tmux::WindowId, tmux::PaneId)> {
        self.panes.values().find_map(|gateway| {
            let state = gateway.gateway.as_ref()?;
            let (&tmux_pane, &(window, _)) = state
                .shown
                .panes
                .iter()
                .find(|(_, (_, shown))| *shown == pane)?;
            Some((gateway.id(), window, tmux_pane))
        })
    }

    /// The gateway of tmux's window that `tab` shows, and that window, if
    /// it shows one.
    fn tmux_window_of(&self, tab: TabId) -> Option<(PaneId, tmux::WindowId)> {
        self.panes.values().find_map(|gateway| {
            let state = gateway.gateway.as_ref()?;
            let (&window, _) = state.shown.tabs.iter().find(|(_, shown)| **shown == tab)?;
            Some((gateway.id(), window))
        })
    }

    /// The gateway whose tmux windows `window` shows, as their tabs, if it
    /// is one.
    pub fn tmux_gateway_of(&self, window: WindowId) -> Option<PaneId> {
        self.panes.values().find_map(|gateway| {
            let state = gateway.gateway.as_ref()?;
            (state.shown.window == Some(window)).then(|| gateway.id())
        })
    }

    /// Whether `window` shows tmux's windows, as their tabs.
    pub fn is_tmux_window(&self, window: WindowId) -> bool {
        self.tmux_gateway_of(window).is_some()
    }

    /// Sends tmux `command` through `gateway`, which keeps `promise`:
    /// whether it went.
    fn send_tmux(&mut self, gateway: PaneId, command: &Command, promise: Option<Promise>) -> bool {
        self.panes
            .get_mut(&gateway)
            .is_some_and(|pane| pane.send_tmux(command, promise))
    }

    /// The program other than a shell that runs in `pane`'s foreground, as
    /// [`super::super::Pane::running`] tells it, or, of a pane of tmux's,
    /// as tmux tells it.
    pub fn running(&self, pane: PaneId) -> Option<String> {
        if let Some((gateway, _, tmux_pane)) = self.tmux_pane_of(pane) {
            let program = self.panes.get(&gateway)?.gateway()?.program(tmux_pane)?;
            return (!program.is_empty() && !is_shell(program)).then(|| program.to_owned());
        }
        self.panes.get(&pane)?.running()
    }

    /// A new tab in `window` at `index` of its tabs, or past them, of the
    /// ids `tab` and `pane`, of tmux's `new-window` after the window of the
    /// tab that it lands after, or before the first, its program starting
    /// as `start` tells, in the folder of the tab shown of no other, if
    /// `window` shows tmux's windows.
    pub fn tmux_new_tab(
        &mut self,
        window: WindowId,
        index: usize,
        (tab, pane): (TabId, PaneId),
        start: &Start,
    ) -> Routed {
        let Some(gateway) = self.tmux_gateway_of(window) else {
            return Routed::Lokyr;
        };
        let tabs: Vec<tmux::WindowId> = self
            .windows
            .get(&window)
            .map_or_default(|shown| shown.tabs.clone())
            .into_iter()
            .filter_map(|shown| self.tmux_window_of(shown).map(|(_, window)| window))
            .collect();
        let Some((beside, before)) = beside(&tabs, index) else {
            return Routed::Refused;
        };
        let Ok(command) = Command::new_window_beside(beside, before, start) else {
            return Routed::Refused;
        };
        self.send_tmux(gateway, &command, Some(Promise::Window(tab, pane)));
        Routed::Tmux
    }

    /// A split of `pane`, of the id `new` on `side` along `direction`, of
    /// tmux's `split-window`, its program starting as `start` tells, if
    /// `pane` is tmux's.
    pub fn tmux_split(
        &mut self,
        pane: PaneId,
        direction: Direction,
        side: Side,
        new: PaneId,
        start: &Start,
    ) -> Routed {
        let Some((gateway, _, tmux_pane)) = self.tmux_pane_of(pane) else {
            return Routed::Lokyr;
        };
        let direction = match direction {
            Direction::Horizontal => tmux::Direction::Horizontal,
            Direction::Vertical => tmux::Direction::Vertical,
        };
        let Ok(command) =
            Command::split_window_beside(tmux_pane, direction, side == Side::First, start)
        else {
            return Routed::Refused;
        };
        self.send_tmux(gateway, &command, Some(Promise::Pane(new)));
        Routed::Tmux
    }

    /// Closes `pane` of tmux's `kill-pane`, if it is tmux's.
    pub fn tmux_close_pane(&mut self, pane: PaneId) -> Routed {
        let Some((gateway, _, tmux_pane)) = self.tmux_pane_of(pane) else {
            return Routed::Lokyr;
        };
        self.send_tmux(gateway, &Command::kill_pane(tmux_pane), None);
        Routed::Tmux
    }

    /// Closes `tab` of tmux's `kill-window`, if it is tmux's.
    pub fn tmux_close_tab(&mut self, tab: TabId) -> Routed {
        let Some((gateway, window)) = self.tmux_window_of(tab) else {
            return Routed::Lokyr;
        };
        self.send_tmux(gateway, &Command::kill_window(window), None);
        Routed::Tmux
    }

    /// Tells tmux that `pane`, if it is tmux's, has its window's keyboard,
    /// as Lokyr gave it, of `select-pane`, unless tmux has it there.
    pub fn tell_tmux_focus(&mut self, pane: PaneId) {
        let Some((gateway, window, tmux_pane)) = self.tmux_pane_of(pane) else {
            return;
        };
        let active = self
            .tmux_known(gateway, window)
            .and_then(|known| known.active);
        if active != Some(tmux_pane) {
            self.send_tmux(gateway, &Command::select_pane(tmux_pane), None);
        }
    }

    /// Tells tmux that `tab`, if it is tmux's, shows, as Lokyr showed it,
    /// of `select-window`, unless it is tmux's current window.
    pub fn tell_tmux_tab(&mut self, tab: TabId) {
        let Some((gateway, window)) = self.tmux_window_of(tab) else {
            return;
        };
        let current = self
            .panes
            .get(&gateway)
            .and_then(|pane| pane.gateway()?.current());
        if current != Some(window) {
            self.send_tmux(gateway, &Command::select_window(window), None);
        }
    }

    /// Tells tmux that `pane`, if it is tmux's, shows and has the keyboard,
    /// its window current and the pane active, as Lokyr showed it, of what
    /// [`Workspace::tell_tmux_tab`] and [`Workspace::tell_tmux_focus`] send.
    pub fn tell_tmux_shown(&mut self, pane: PaneId) {
        if let Some(tab) = self.tab_of(pane) {
            self.tell_tmux_tab(tab);
        }
        self.tell_tmux_focus(pane);
    }

    /// Names `tab`'s window `title`, of tmux's `rename-window`, or of its
    /// program again, with none, if it is tmux's.
    pub fn tmux_rename(&mut self, tab: TabId, title: Option<&str>) -> Routed {
        let Some((gateway, window)) = self.tmux_window_of(tab) else {
            return Routed::Lokyr;
        };
        let command = match title {
            Some(title) => match Command::rename_window(window, title) {
                Ok(command) => command,
                Err(_) => return Routed::Refused,
            },
            None => Command::automatic_rename(window),
        };
        self.send_tmux(gateway, &command, None);
        Routed::Tmux
    }

    /// Zooms `pane` of `tab`, or ends its zoom with none, of tmux's
    /// `resize-pane -Z`, if `tab` is tmux's.
    pub fn tmux_zoom(&mut self, tab: TabId, pane: Option<PaneId>) -> Routed {
        let Some((gateway, window)) = self.tmux_window_of(tab) else {
            return Routed::Lokyr;
        };
        let Some((zoomed, active)) = self.tmux_known(gateway, window).map(|known| {
            let first = known.layout.panes().first().copied();
            (known.zoomed, known.active.or(first))
        }) else {
            return Routed::Refused;
        };
        let wanted = match pane {
            Some(pane) => match self.tmux_pane_of(pane) {
                Some((_, of, tmux_pane)) if of == window => Some(tmux_pane),
                _ => return Routed::Refused,
            },
            None => None,
        };
        let shown = zoomed.then_some(active).flatten();
        if shown == wanted {
            return Routed::Tmux;
        }
        // Zoomed, any pane's zoom ends it; then the pane wanted zooms.
        if zoomed && let Some(active) = active.or(wanted) {
            self.send_tmux(gateway, &Command::zoom_pane(active), None);
        }
        if let Some(wanted) = wanted {
            self.send_tmux(gateway, &Command::zoom_pane(wanted), None);
        }
        Routed::Tmux
    }

    /// Swaps `pane` and `with` of tmux's `swap-pane`, the keyboard staying
    /// on the pane that had it, if they are tmux's, of one window.
    pub(in crate::workspace) fn tmux_swap(&mut self, pane: PaneId, with: PaneId) -> Routed {
        let (Some(first), Some(second)) = (self.tmux_pane_of(pane), self.tmux_pane_of(with)) else {
            return Routed::Lokyr;
        };
        let ((gateway, window, pane), (_, other, with)) = (first, second);
        if window != other {
            return Routed::Refused;
        }
        let active = self
            .tmux_known(gateway, window)
            .and_then(|known| known.active);
        self.send_tmux(gateway, &Command::swap_pane(pane, with), None);
        // tmux keeps the keyboard in its place, on the pane that comes
        // there.
        if let Some(active) = active.filter(|&active| active == pane || active == with) {
            self.send_tmux(gateway, &Command::select_pane(active), None);
        }
        Routed::Tmux
    }

    /// Lays `tab`'s window out as `after`, of the shares of its splits, of
    /// tmux's `resize-pane` of each divider that moves, if it is tmux's:
    /// refused where `after` is not of the shape of tmux's layout, or
    /// holds a pane of Lokyr's own.
    pub(in crate::workspace) fn tmux_relayout(&mut self, tab: TabId, after: &Layout) -> Routed {
        let Some((gateway, window)) = self.tmux_window_of(tab) else {
            return Routed::Lokyr;
        };
        let Some(root) = self
            .tmux_known(gateway, window)
            .map(|known| known.layout.root.clone())
        else {
            return Routed::Refused;
        };
        let Some(state) = self.panes.get(&gateway).and_then(|pane| pane.gateway()) else {
            return Routed::Refused;
        };
        let of = |id: PaneId| {
            state
                .shown
                .panes
                .iter()
                .find(|(_, (_, shown))| *shown == id)
                .map(|(&pane, _)| pane)
        };
        let mut commands = Vec::new();
        let size = (root.width, root.height);
        if !resizes(&root, size, after, &of, &mut commands) {
            return Routed::Refused;
        }
        for command in commands {
            self.send_tmux(gateway, &command, None);
        }
        Routed::Tmux
    }

    /// Moves `tab` to `window` at `index` of its tabs: a tab of tmux's
    /// within its window, of tmux's `move-window` after the window of the
    /// tab that it lands after, or before the first, the session's current
    /// window staying so; refused to another window, as a tab into tmux's
    /// window.
    pub fn tmux_move_tab(&mut self, tab: TabId, window: WindowId, index: usize) -> Routed {
        if self.tmux_keeps_tab(tab, Some(window)) {
            return Routed::Refused;
        }
        let Some((gateway, moved)) = self.tmux_window_of(tab) else {
            return Routed::Lokyr;
        };
        let others: Vec<tmux::WindowId> = self
            .windows
            .get(&window)
            .map_or_default(|shown| shown.tabs.clone())
            .into_iter()
            .filter(|&shown| shown != tab)
            .filter_map(|shown| self.tmux_window_of(shown).map(|(_, window)| window))
            .collect();
        // The tab that Lokyr shows is tmux's current window, or will be as
        // tmux reads the `select-window` sent of it.
        let current = self
            .windows
            .get(&window)
            .is_some_and(|shown| shown.active == tab);
        if let Some((beside, before)) = beside(&others, index) {
            let command = Command::move_window(moved, beside, before, current);
            self.send_tmux(gateway, &command, None);
        }
        Routed::Tmux
    }

    /// Moves `pane` into a tab of its own in `window`: a pane of tmux's
    /// within its window, of tmux's `break-pane` after the window of its
    /// tab, the pane and its screen moving as tmux tells it, its tab shown
    /// as tmux makes its window current; refused to another window, as a
    /// pane into tmux's window.
    pub fn tmux_pane_to_new_tab(&mut self, pane: PaneId, window: WindowId) -> Routed {
        if self.tmux_keeps_pane(pane, Some(window)) {
            return Routed::Refused;
        }
        let Some((gateway, of, tmux_pane)) = self.tmux_pane_of(pane) else {
            return Routed::Lokyr;
        };
        self.send_tmux(gateway, &Command::break_pane(tmux_pane, of), None);
        Routed::Tmux
    }

    /// Whether `tab` stays where it is, rather than move to `window`, or
    /// to a window of its own with none: a tab of tmux's stays in its
    /// window, and a tab of Lokyr's goes not into tmux's.
    pub fn tmux_keeps_tab(&self, tab: TabId, window: Option<WindowId>) -> bool {
        let from = self.window_of_tab(tab);
        match self.tmux_window_of(tab) {
            Some(_) => window.is_none_or(|window| Some(window) != from),
            None => window.is_some_and(|window| self.is_tmux_window(window)),
        }
    }

    /// Whether `pane` stays where it is, rather than move into a tab of its
    /// own in `window`, or in a window of its own with none, as
    /// [`Workspace::tmux_keeps_tab`] tells of a tab.
    pub fn tmux_keeps_pane(&self, pane: PaneId, window: Option<WindowId>) -> bool {
        let from = self.tab_of(pane).and_then(|tab| self.window_of_tab(tab));
        match self.tmux_pane_of(pane) {
            Some(_) => window.is_none_or(|window| Some(window) != from),
            None => window.is_some_and(|window| self.is_tmux_window(window)),
        }
    }

    /// Whether `tab` stays where it is, rather than go into `pane`'s tab:
    /// either of tmux's, whose panes move into no other tab, nor another's
    /// into theirs.
    pub fn tmux_keeps_tab_from_pane(&self, tab: TabId, pane: PaneId) -> bool {
        self.tmux_window_of(tab).is_some() || self.tmux_pane_of(pane).is_some()
    }

    /// What `gateway` knows of tmux's `window`.
    fn tmux_known(
        &self,
        gateway: PaneId,
        window: tmux::WindowId,
    ) -> Option<&super::super::gateway::TmuxWindow> {
        self.panes.get(&gateway)?.gateway()?.windows().get(&window)
    }
}

/// The window of `windows` that a tab at `index` of their tabs lands
/// beside, and whether before it: after the one before that place, or of
/// none, before the first.
fn beside(windows: &[tmux::WindowId], index: usize) -> Option<(tmux::WindowId, bool)> {
    match index.min(windows.len()).checked_sub(1) {
        Some(after) => Some((windows[after], false)),
        None => windows.first().map(|&first| (first, true)),
    }
}

/// Gathers in `commands` the `resize-pane` of each divider of `cell`, a
/// part of tmux's layout, to be of `size`, its columns and its rows, that
/// moves for its parts to take the shares of `layout`, its own in Lokyr's,
/// of the panes that `of` tells tmux's; every divider of a part whose size
/// changes, as tmux shares the change among its parts its own way: whether
/// `layout` is of `cell`'s shape.
fn resizes(
    cell: &Cell,
    size: (u32, u32),
    layout: &Layout,
    of: &dyn Fn(PaneId) -> Option<tmux::PaneId>,
    commands: &mut Vec<Command>,
) -> bool {
    let (children, direction) = match &cell.kind {
        Kind::Pane(pane) => {
            return matches!(layout, Layout::Leaf(id) if of(*id) == Some(*pane));
        }
        Kind::Row(children) => (children, Direction::Horizontal),
        Kind::Column(children) => (children, Direction::Vertical),
    };
    let moved = size != (cell.width, cell.height);
    let along = |cell: &Cell| match direction {
        Direction::Horizontal => cell.width,
        Direction::Vertical => cell.height,
    };
    let (room, across) = match direction {
        Direction::Horizontal => size,
        Direction::Vertical => (size.1, size.0),
    };
    // The chain of splits of the row's or the column's parts: each part's
    // layout, and the share of the room that it and those after it take.
    let mut parts = Vec::with_capacity(children.len());
    let mut rest = layout;
    for index in 0..children.len() {
        if index + 1 == children.len() {
            parts.push((rest, None));
            break;
        }
        let Layout::Split {
            direction: own,
            first,
            second,
            ..
        } = rest
        else {
            return false;
        };
        if *own != direction {
            return false;
        }
        parts.push((first.as_ref(), rest.share()));
        rest = second;
    }
    // Each part's size, of the room without the dividers, but the least of
    // the parts after it.
    let least: Vec<u32> = children
        .iter()
        .map(|child| least_of(child, direction))
        .collect();
    let mut room = room.saturating_sub(u32::try_from(children.len() - 1).unwrap_or(0));
    let mut sizes = Vec::with_capacity(children.len());
    for (index, &(_, share)) in parts.iter().enumerate() {
        let after: u32 = least[index + 1..].iter().sum();
        let size = match share {
            Some(share) => (share * f64::from(room)).round() as u32,
            None => room,
        };
        let size = size
            .max(least[index])
            .min(room.saturating_sub(after))
            .max(1);
        sizes.push(size);
        room = room.saturating_sub(size);
    }
    for (index, (child, &(part, _))) in children.iter().zip(&parts).enumerate() {
        let size = sizes[index];
        let resized = size != along(child);
        if index + 1 < children.len() && (resized || moved) {
            // A pane of the part whose nearest row or column is this one;
            // of none, the last part's, which moves the same divider.
            let last = index + 2 == children.len();
            let target = clean_pane(child, direction)
                .map(|pane| (pane, size))
                .or_else(|| {
                    last.then(|| clean_pane(&children[index + 1], direction))
                        .flatten()
                        .map(|pane| (pane, sizes[index + 1]))
                });
            if let Some((pane, size)) = target {
                commands.push(match direction {
                    Direction::Horizontal => Command::resize_pane_width(pane, size),
                    Direction::Vertical => Command::resize_pane_height(pane, size),
                });
            }
        }
        let size = match direction {
            Direction::Horizontal => (size, across),
            Direction::Vertical => (across, size),
        };
        if !resizes(child, size, part, of, commands) {
            return false;
        }
    }
    true
}

/// The least size of `cell` along `direction`: a pane's a cell, a row's or
/// a column's of that direction its parts' and the dividers between them,
/// of the other the most of its parts'.
fn least_of(cell: &Cell, direction: Direction) -> u32 {
    let (children, own) = match &cell.kind {
        Kind::Pane(_) => return 1,
        Kind::Row(children) => (children, Direction::Horizontal),
        Kind::Column(children) => (children, Direction::Vertical),
    };
    let least = children.iter().map(|child| least_of(child, direction));
    if own == direction {
        least.sum::<u32>() + u32::try_from(children.len() - 1).unwrap_or(0)
    } else {
        least.max().unwrap_or(1)
    }
}

/// A pane of `cell` whose nearest row or column of `direction`, as tmux
/// looks up from a pane, is `cell`'s own: `cell` itself, or one of its
/// parts across `direction` alone; none of a cell whose panes each lie in
/// a row or a column of `direction` within it.
fn clean_pane(cell: &Cell, direction: Direction) -> Option<tmux::PaneId> {
    match (&cell.kind, direction) {
        (Kind::Pane(pane), _) => Some(*pane),
        (Kind::Row(_), Direction::Horizontal) | (Kind::Column(_), Direction::Vertical) => None,
        (Kind::Row(children) | Kind::Column(children), _) => children
            .iter()
            .find_map(|child| clean_pane(child, direction)),
    }
}

#[cfg(test)]
mod tests;
