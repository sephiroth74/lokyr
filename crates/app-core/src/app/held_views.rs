//! The plugins' views that wait for the keyboard: what a plugin other than
//! Lokyr's own gave the keyboard to in a view of its own, a node that it
//! named or a panel that takes the focus or holds keys back as it opens,
//! while the pane of the view's window had the keyboard and the user typed
//! into it, or it hid its input, as at a password's prompt. The pane keeps
//! the keyboard, and the view takes it at the user's pause, as a plugin's
//! popup does, or as the user clicks it.

use std::time::Instant;

use lokyr_kernel::plugins::ui::ViewId;
use lokyr_kernel::plugins::view::Key as NodeKey;
use lokyr_platform_core::{Platform, WindowId};
use lokyr_ui_core::focus::Target;

use super::App;
use super::chrome::Waits;
use crate::drawing::Backend;

impl<B: Backend> App<B> {
    /// Holds the focus that `plugin` gave to the node `key` of its view
    /// `view` until the user's pause, of `held`, while the pane of the
    /// view's window has the keyboard: whether it holds it. A focus that
    /// goes at once ends what the view waited for.
    pub(super) fn hold_node(
        &mut self,
        platform: &mut dyn Platform,
        (plugin, view): (&str, &ViewId),
        key: &NodeKey,
        held: bool,
    ) -> bool {
        let found = self.windows.values_mut().find_map(|state| {
            let pane = state.pane_has_focus();
            state
                .chrome
                .iter_mut()
                .find(|shown| shown.plugin == plugin && &shown.view == view)
                .map(|shown| (pane, shown))
        });
        let Some((pane, shown)) = found else {
            return false;
        };
        if !held || !pane {
            shown.waits = None;
            return false;
        }
        shown.waits = Some(Waits::Node(key.clone()));
        self.view_waits(platform);
        true
    }

    /// Notes that a view began to wait for the keyboard, which the next
    /// look of what waits for it finds.
    pub(super) fn view_waits(&mut self, platform: &mut dyn Platform) {
        self.workspace.set_view_waiting(true);
        self.arm_popup_timer(platform);
    }

    /// Gives the keyboard to the views that waited for it, each in its
    /// window, as the user paused and the window's pane, which has the
    /// keyboard, hides no input: the focus to the node that its plugin
    /// named, or to its panel's first, and the keys that its panel holds
    /// back. The others wait on; one that has the focus since, as the user
    /// clicked it, waits for nothing more, the focus where the user put it.
    pub(super) fn give_views_keyboard(&mut self, platform: &mut dyn Platform) {
        let now = Instant::now();
        let waiting: Vec<(WindowId, u32)> = self
            .windows
            .iter()
            .flat_map(|(&window, state)| {
                state
                    .chrome
                    .iter()
                    .filter(|view| view.waits.is_some())
                    .map(move |view| (window, view.id))
            })
            .collect();
        let mut waits_on = false;
        for (window, id) in waiting {
            let Some(state) = self.windows.get(&window) else {
                continue;
            };
            let has = matches!(state.focus.target(), Target::Node { panel, .. } if panel == id);
            let free =
                self.workspace.keyboard_free(state.window, now) && !self.keyboard_taken(window);
            if !has && !free {
                waits_on = true;
                continue;
            }
            let found = self
                .windows
                .get_mut(&window)
                .and_then(|state| state.chrome.iter_mut().find(|shown| shown.id == id));
            let Some(shown) = found else {
                continue;
            };
            let waited = shown.waits.take();
            if has {
                continue;
            }
            let (plugin, view) = (shown.plugin.clone(), shown.view.clone());
            match waited {
                Some(Waits::Node(key)) => self.focus_node(platform, (&plugin, &view), &key),
                // One of no tree yet has no node to take it, and takes it
                // as its first tree comes.
                Some(Waits::First) => self.focus_first(platform, window, id),
                Some(Waits::Keys) | None => {}
            }
        }
        self.workspace.set_view_waiting(waits_on);
    }
}
