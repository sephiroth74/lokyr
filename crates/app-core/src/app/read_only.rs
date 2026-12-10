//! A read-only pane: Shell › Pane › Read-Only, and the pane's context
//! menu's, makes the pane with the keyboard read-only, its program taking
//! no input of the keys, the mouse, a paste, the broadcast, a plugin or a
//! script, as the workspace's pane refuses it; a key or a paste that it
//! refuses rings the bell, once a second at most. Its items are ticked
//! while the pane with the keyboard of the window in front is read-only.

use std::time::{Duration, Instant};

use lokyr_kernel::commands::{Code, Error};
use lokyr_kernel::keymap::{Context, When};
use lokyr_kernel::plugins::host::{self, MenuPlace};
use lokyr_kernel::workspace::{Pane, PaneId};
use lokyr_platform_core::{Platform, WindowId};

use super::menus::{READ_ONLY_CONTEXT, item_id};
use super::{App, READ_ONLY};
use crate::Backend;

/// The least time between two bells of input that a read-only pane
/// refused, as a held key repeats.
const REFUSED_PAUSE: Duration = Duration::from_secs(1);

impl<B: Backend> App<B> {
    /// Makes the pane with the keyboard of the window that acts, or has
    /// the focus, read-only, or takes that back: the user's alone, of a
    /// key, a menu or a click, or of a command that the user's ask ran; a
    /// plugin's run, or a script's or a shortcut's through the automation,
    /// makes a pane read-only and never takes that back, as it would then
    /// type into it.
    pub(super) fn toggle_read_only(&mut self, platform: &mut dyn Platform) -> Result<(), Error> {
        let Some(window) = self.acting.or_else(|| platform.focused_window()) else {
            return Ok(());
        };
        let Some(pane) = self
            .windows
            .get(&window)
            .and_then(|state| self.workspace.focused(state.window))
        else {
            return Ok(());
        };
        let (id, read_only) = (pane.id(), !pane.read_only());
        if !read_only && self.asked_by.is_some() && !self.workspace.asked() {
            return Err(Error::new(Code::Failed, host::read_only_pane(id.into())));
        }
        self.workspace.set_read_only(id, read_only);
        if let Some(state) = self.windows.get_mut(&window) {
            // A composition under way goes, as its commit would go nowhere,
            // and what accessibility calls the pane changes.
            if read_only {
                state.preedit = None;
            }
            state.access_changed = true;
        }
        self.settle_read_only(platform, read_only);
        platform.request_frame(window);
        Ok(())
    }

    /// Ticks the read-only items of the menu bar, the app's command's and
    /// the plugins' items of it, as the pane with the keyboard of the
    /// window in front is `read_only`, of no call to the platform while
    /// they are ticked so.
    pub(super) fn settle_read_only(&mut self, platform: &mut dyn Platform, read_only: bool) {
        if self.read_only_ticked == Some(read_only) {
            return;
        }
        self.read_only_ticked = Some(read_only);
        for id in self.read_only_items(|place| matches!(place, MenuPlace::Bar(_))) {
            platform.set_command_checked(&id, read_only);
        }
    }

    /// The ids of the plugins' items of the read-only command, of no
    /// arguments, in the places that `of` takes.
    pub(super) fn read_only_items(&self, of: impl Fn(&MenuPlace) -> bool) -> Vec<String> {
        self.menu_items
            .iter()
            .enumerate()
            .filter(|(_, entry)| {
                entry.invocation.command == READ_ONLY
                    && entry.invocation.args.is_empty()
                    && of(&entry.place)
            })
            .map(|(at, _)| item_id(at))
            .collect()
    }

    /// The read-only pane with `window`'s keyboard, if it leaves out the
    /// command `name` that a key runs, as ⌘V's Paste: the command's
    /// context holds of the pane as it would take input, and not as it is
    /// read-only.
    pub(super) fn left_out_by_read_only(&self, window: WindowId, name: &str) -> Option<PaneId> {
        let state = self.windows.get(&window)?;
        let pane = self
            .workspace
            .focused(state.window)
            .filter(|pane| pane.read_only() && state.pane_has_focus())?;
        let when = When::parse(self.commands.get(name)?.when.as_deref()?).ok()?;
        let mut names = vec!["pane.focused"];
        names.extend(pane.contexts());
        let read_only = Context::new(names.iter().copied());
        let writable = Context::new(names.into_iter().filter(|name| *name != READ_ONLY_CONTEXT));
        (writable.holds_when(&when) && !read_only.holds_when(&when)).then(|| pane.id())
    }

    /// Whether `pane` is read-only, its program taking no input: a key or
    /// a paste for it rings its bell, once a second at most, as a held
    /// key repeats.
    pub(super) fn refuses_input(&mut self, platform: &mut dyn Platform, pane: PaneId) -> bool {
        if !self.workspace.pane(pane).is_some_and(Pane::read_only) {
            return false;
        }
        let now = Instant::now();
        if self
            .refused_at
            .is_none_or(|at| now.duration_since(at) >= REFUSED_PAUSE)
        {
            self.refused_at = Some(now);
            self.ring(platform, pane);
        }
        true
    }
}
