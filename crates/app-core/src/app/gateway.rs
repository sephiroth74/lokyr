//! A pane whose program runs tmux's control mode, `tmux -CC`: its gateway
//! to tmux, a band across it of the session attached and of its keys,
//! Escape detaching tmux's client, X ending the control mode of Lokyr's
//! side; the other keys do nothing there, as tmux would read them as its
//! commands. A tmux older than the oldest that Lokyr takes is detached as
//! it tells its version, and every tmux as it starts while tmux's
//! integration is off. The control mode's end shows a line in the pane of
//! how it ended, which the pane's session is given before the end can
//! come.

use lokyr_kernel::l10n::{Arg, Texts};
use lokyr_kernel::workspace::{Gateway, Pane, PaneId};
use lokyr_platform_core::{KeyEvent, KeyState, Platform, WindowId};
use lokyr_vt_core::input::Key;

use super::{App, DETACH_TMUX, SHOW_TMUX_GATEWAY, spawn};
use crate::{Backend, keys};

/// What a key does at a gateway.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GatewayKey {
    /// Detaches tmux's client: Escape.
    Detach,
    /// Ends the control mode of Lokyr's side: X.
    End,
}

/// How a gateway's control mode ends, which the line in its pane tells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum TmuxEnd {
    /// Lokyr detached tmux's client as it started, as tmux's integration
    /// is off.
    Off,
    /// Lokyr detached tmux's client, as tmux's version is older than it
    /// takes.
    Refused,
    /// Lokyr detached tmux's client: Escape, or tmux's window closed.
    Detached,
    /// Lokyr ended the control mode of its own side: X.
    EndedHere,
    /// tmux ended it: its session ended, its server, or another client
    /// detached this one, which tmux tells alike.
    Ended,
}

impl TmuxEnd {
    /// How `gateway`'s control mode would end now, as Lokyr asked it.
    fn of(gateway: &Gateway) -> Self {
        if gateway.off() {
            Self::Off
        } else if gateway.refused().is_some() {
            Self::Refused
        } else if gateway.ended_here() {
            Self::EndedHere
        } else if gateway.detaching() {
            Self::Detached
        } else {
            Self::Ended
        }
    }
}

/// The line in `gateway`'s pane, in `texts`, as its control mode ends as
/// `end` tells.
pub(super) fn tmux_end_line(texts: &Texts, gateway: &Gateway, end: TmuxEnd) -> String {
    let session = gateway.session();
    match (end, session) {
        (TmuxEnd::Off, _) => texts.text("tmux-line-off"),
        (TmuxEnd::Refused, _) => match gateway.refused().filter(|version| !version.is_empty()) {
            Some(version) => {
                texts.text_with("tmux-line-refused", &[("version", Arg::Text(version))])
            }
            None => texts.text("tmux-line-refused-unknown"),
        },
        (TmuxEnd::Detached, Some(session)) => {
            texts.text_with("tmux-line-detached", &[("session", Arg::Text(session))])
        }
        (TmuxEnd::Detached, None) => texts.text("tmux-line-detached-none"),
        (TmuxEnd::EndedHere, _) => texts.text("tmux-line-ended-here"),
        (TmuxEnd::Ended, Some(session)) => {
            texts.text_with("tmux-line-ended", &[("session", Arg::Text(session))])
        }
        (TmuxEnd::Ended, None) => texts.text("tmux-line-ended-none"),
    }
}

/// Detaches `pane`'s tmux client, in `texts`, as [`Pane::detach_tmux`]
/// does, its line given first: whether a control mode was under way.
fn detach(texts: &Texts, pane: &mut Pane, end: TmuxEnd) -> bool {
    let Some(gateway) = pane.gateway() else {
        return false;
    };
    pane.set_control_end_line(Some(tmux_end_line(texts, gateway, end)));
    pane.detach_tmux()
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
        let texts = &self.texts;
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
                Some(GatewayKey::Detach) => detach(texts, pane, TmuxEnd::Detached),
                Some(GatewayKey::End) => match pane.gateway() {
                    Some(gateway) => {
                        let line = tmux_end_line(texts, gateway, TmuxEnd::EndedHere);
                        pane.set_control_end_line(Some(line));
                        pane.end_control_mode()
                    }
                    None => false,
                },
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

    /// The gateway whose tabs the window that the commands run in shows,
    /// if it shows tmux's windows.
    pub(super) fn acting_tmux_gateway(&self, platform: &dyn Platform) -> Option<PaneId> {
        let window = self.acting.or_else(|| platform.focused_window())?;
        let shown = self.windows.get(&window)?.window;
        self.workspace.tmux_gateway_of(shown)
    }

    /// Whether Shell › tmux › Detach would detach a client: the window that
    /// the commands run in shows tmux's windows, of a gateway that does not
    /// detach yet.
    pub(super) fn detaches_tmux(&self, platform: &dyn Platform) -> bool {
        self.acting_tmux_gateway(platform)
            .and_then(|gateway| self.workspace.pane(gateway)?.gateway())
            .is_some_and(|gateway| !gateway.detaching())
    }

    /// Detaches the tmux client whose windows the window that the commands
    /// run in shows, as Escape at its gateway does: Shell › tmux › Detach.
    pub(super) fn detach_acting_tmux(&mut self, platform: &mut dyn Platform) {
        let Some(gateway) = self.acting_tmux_gateway(platform) else {
            return;
        };
        if let Some(pane) = self.workspace.pane_mut(gateway) {
            detach(&self.texts, pane, TmuxEnd::Detached);
        }
        if let Some(window) = self.window_of(gateway) {
            self.tell_accessibility_soon(platform, window);
            platform.request_frame(window);
        }
    }

    /// Brings the gateway whose windows the window that the commands run in
    /// shows forward, its tab shown and its pane with the keyboard: Shell ›
    /// tmux › Show Gateway.
    pub(super) fn show_acting_tmux_gateway(&mut self, platform: &mut dyn Platform) {
        let Some(gateway) = self.acting_tmux_gateway(platform) else {
            return;
        };
        if let Some(tab) = self.workspace.tab_of(gateway) {
            self.workspace.activate_tab(tab);
        }
        self.workspace.focus_pane(gateway);
        let Some(window) = self.window_of(gateway) else {
            return;
        };
        if let Some(&(place, _)) = self.quick.get(&window) {
            self.show_quick(platform, window, Some(place));
        } else {
            platform.focus_window(window);
        }
        platform.request_frame(window);
    }

    /// Enables the Shell menu's tmux items while the window in front shows
    /// tmux's windows, Detach while their client does not detach yet, and
    /// dims them otherwise: only a change reaches the platform.
    pub(super) fn settle_tmux_items(&mut self, platform: &mut dyn Platform) {
        let gateway = platform
            .focused_window()
            .and_then(|window| self.windows.get(&window))
            .and_then(|state| self.workspace.tmux_gateway_of(state.window));
        let detaches = gateway
            .and_then(|gateway| self.workspace.pane(gateway)?.gateway())
            .is_some_and(|gateway| !gateway.detaching());
        for (command, enabled) in [
            (DETACH_TMUX, detaches),
            (SHOW_TMUX_GATEWAY, gateway.is_some()),
        ] {
            if self.menu_enabled.get(command) != Some(&enabled) {
                platform.set_command_enabled(command, enabled);
                self.menu_enabled.insert(command.to_owned(), enabled);
            }
        }
    }

    /// Detaches every gateway's tmux client, as the app quits once the
    /// windows were kept: tmux's sessions run on, which the next start
    /// attaches again.
    pub(super) fn detach_every_tmux(&mut self) {
        let texts = &self.texts;
        for pane in self.workspace.panes_mut() {
            if pane.gateway().is_some_and(|gateway| !gateway.detaching()) {
                detach(texts, pane, TmuxEnd::Detached);
            }
        }
    }

    /// Detaches the tmux client of the gateway whose tabs `window` shows, if
    /// it shows some, as the window closes: tmux's programs run on.
    pub(super) fn detach_tmux_of(&mut self, window: lokyr_kernel::workspace::WindowId) {
        let Some(gateway) = self.workspace.tmux_gateway_of(window) else {
            return;
        };
        if let Some(pane) = self.workspace.pane_mut(gateway) {
            detach(&self.texts, pane, TmuxEnd::Detached);
        }
    }

    /// A pane's gateway to tmux changed: its window draws it, and tells
    /// accessibility, anew, and tmux's windows show as tabs, each of its
    /// panes a terminal of no PTY, of the program's environment, the
    /// config's terminal and the theme's colors. A tmux that starts while
    /// tmux's integration is off, and one of a version that Lokyr refuses,
    /// are detached; the control mode's end has its line.
    pub(super) fn gateway_changed(&mut self, platform: &mut dyn Platform, pane: PaneId) {
        let off = !self.config.terminal.tmux_integration;
        if let Some(gateway_pane) = self.workspace.pane_mut(pane) {
            if off && gateway_pane.turn_tmux_off() {
                detach(&self.texts, gateway_pane, TmuxEnd::Off);
            } else if let Some(gateway) = gateway_pane.gateway() {
                let end = TmuxEnd::of(gateway);
                if end == TmuxEnd::Refused && !gateway.detaching() {
                    detach(&self.texts, gateway_pane, end);
                } else {
                    let line = tmux_end_line(&self.texts, gateway, end);
                    gateway_pane.set_control_end_line(Some(line));
                }
            }
        }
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
        // The window of tmux's tabs takes the session's name in its title,
        // as it is renamed too.
        let tmux_window = self
            .windows
            .iter()
            .find(|(_, state)| self.workspace.tmux_gateway_of(state.window) == Some(pane))
            .map(|(&window, _)| window);
        if let Some(window) = tmux_window {
            self.show_title(platform, window);
        }
        self.settle_tmux_items(platform);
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
