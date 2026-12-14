//! A pane whose program runs tmux's control mode, `tmux -CC`: its gateway
//! to tmux, a band across it of the session attached and of its keys,
//! Escape detaching tmux's client, X ending the control mode of Lokyr's
//! side; the other keys do nothing there, as tmux would read them as its
//! commands.

use lokyr_kernel::l10n::{Arg, Texts};
use lokyr_kernel::workspace::{Gateway, PaneId};
use lokyr_platform_core::{KeyEvent, KeyState, Platform, WindowId};
use lokyr_vt_core::input::Key;

use super::{App, spawn};
use crate::{Backend, keys};

/// What a key does at a gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GatewayKey {
    /// Detaches tmux's client: Escape.
    Detach,
    /// Ends the control mode of Lokyr's side: X.
    End,
}

/// What `key` does at a gateway, as it goes down: Escape and X of no
/// Control, Option nor Command, Shift or not.
pub(super) fn gateway_key(key: &KeyEvent) -> Option<GatewayKey> {
    if key.state != KeyState::Pressed || key.mods.control || key.mods.alt() || key.mods.super_key {
        return None;
    }
    match keys::terminal_key(key)?.key {
        Key::Escape => Some(GatewayKey::Detach),
        Key::Char('x' | 'X') => Some(GatewayKey::End),
        _ => None,
    }
}

impl<B: Backend> App<B> {
    /// Takes `keys`, which went to `pane`, if it is a gateway to tmux:
    /// Escape detaches tmux's client and X ends the control mode, the
    /// others doing nothing. Whether it is one, which took them.
    pub(super) fn gateway_keys(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        pane: PaneId,
        keys: &[KeyEvent],
    ) -> bool {
        let Some(pane) = self
            .workspace
            .pane_mut(pane)
            .filter(|pane| pane.gateway().is_some())
        else {
            return false;
        };
        let mut changed = false;
        for key in keys {
            changed |= match gateway_key(key) {
                Some(GatewayKey::Detach) => pane.detach_tmux(),
                Some(GatewayKey::End) => pane.end_control_mode(),
                None => false,
            };
        }
        // The band's title, which accessibility tells too.
        if changed {
            self.tell_accessibility_soon(platform, window);
        }
        platform.request_frame(window);
        true
    }

    /// A pane's gateway to tmux changed: its window draws it, and tells
    /// accessibility, anew, and tmux's windows show as tabs, each of its
    /// panes a terminal of no PTY, of the program's environment, the
    /// config's terminal and the theme's colors.
    pub(super) fn gateway_changed(&mut self, platform: &mut dyn Platform, pane: PaneId) {
        let settings = self.settings();
        let colors = self.colors(platform.appearance());
        let mut start = spawn::Start {
            program: &self.program,
            environment: &self.environment,
            settings: &settings,
            colors: &colors,
            texts: &self.texts,
            config: &self.config,
            waker: platform.waker(),
            wakes: &mut self.pane_wakes,
        };
        self.workspace.show_tmux(pane, &mut |id, grid, input| {
            start.pane_of_source(id, grid, input)
        });
        let Some(window) = self.window_of(pane) else {
            return;
        };
        self.tell_accessibility_soon(platform, window);
        platform.request_frame(window);
    }
}

/// The title of `gateway`'s band, in `texts`, as tmux's session attaches,
/// once it is attached, and as it detaches.
pub(super) fn gateway_title(texts: &Texts, gateway: &Gateway) -> String {
    if gateway.detaching() {
        return texts.text("tmux-detaching");
    }
    match gateway.session() {
        Some(session) => texts.text_with("tmux-attached", &[("session", Arg::Text(session))]),
        None => texts.text("tmux-attaching"),
    }
}

#[cfg(test)]
mod tests {
    use lokyr_platform_core::{KeyCode, Modifiers};

    use super::*;

    fn key(code: KeyCode, text: &str, mods: Modifiers) -> KeyEvent {
        KeyEvent {
            code,
            state: KeyState::Pressed,
            mods,
            text: text.to_owned(),
            unmodified: text.to_owned(),
            plain: text.to_lowercase(),
            time: None,
        }
    }

    #[test]
    fn escape_detaches_and_x_ends_and_nothing_else_acts() {
        let none = Modifiers::default();
        let shift = Modifiers {
            shift: true,
            ..Modifiers::default()
        };
        let command = Modifiers {
            super_key: true,
            ..Modifiers::default()
        };
        assert_eq!(
            gateway_key(&key(KeyCode::Escape, "\u{1b}", none)),
            Some(GatewayKey::Detach)
        );
        assert_eq!(
            gateway_key(&key(KeyCode::KeyX, "x", none)),
            Some(GatewayKey::End)
        );
        assert_eq!(
            gateway_key(&key(KeyCode::KeyX, "X", shift)),
            Some(GatewayKey::End)
        );
        assert_eq!(gateway_key(&key(KeyCode::KeyX, "x", command)), None);
        assert_eq!(gateway_key(&key(KeyCode::KeyD, "d", none)), None);
        let released = KeyEvent {
            state: KeyState::Released,
            ..key(KeyCode::Escape, "\u{1b}", none)
        };
        assert_eq!(gateway_key(&released), None);
    }
}
