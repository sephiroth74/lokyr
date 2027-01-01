//! The AI agents in the panes: the app finds each pane's agent by the
//! names that its foreground's programs go by, as `[agents] programs`
//! lists them, once a look finds another group in its foreground, as the
//! workspace finds those that tell their status; tells
//! the workspace of the keys typed into a pane, which answer an agent that
//! waits; and tells what an agent's state brings, a notification while its
//! window has no focus, unless the agent's own told it, and the Dock's
//! badge of the agents that wait.

use std::time::{Duration, Instant};

use lokyr_kernel::config::AgentsConfig;
use lokyr_kernel::l10n::{Arg, Texts};
use lokyr_kernel::plugins::host::{AgentKind, AgentState};
use lokyr_kernel::workspace::{self, AgentSettings, PaneId};
use lokyr_platform_core::{Platform, WindowId};

use super::App;
use crate::drawing::Backend;

/// How long after a look at a script's agent the next comes, with output.
pub(super) const SCRIPT_AGAIN: Duration = Duration::from_secs(1);

/// What was in a pane's foreground at the last look at its agent.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Look {
    /// The foreground's group.
    group: Option<u32>,
    /// Its program, by its name.
    program: String,
    /// Whether it was at work, rather than a shell at its prompt.
    running: bool,
    /// When a look finds what else runs there of the same program, as a
    /// script's next one; none of any other program.
    again: Option<Instant>,
}

impl Look {
    /// Whether what it found holds for `look`, of `now`.
    fn suits(&self, look: &Self, now: Instant) -> bool {
        (self.group, self.running) == (look.group, look.running)
            && self.program == look.program
            && self.again.is_none_or(|again| now < again)
    }
}

impl<B: Backend> App<B> {
    /// Looks at the agent of `pane`, whose foreground's program is
    /// `program`, at work or a shell at its prompt, as `running` says, as
    /// its place's look finds it: once the foreground's group, its program
    /// or its work is another than at the last look, as a program that a
    /// shell became, the names that its processes go by, of a program at
    /// work, some microseconds a process; nothing otherwise, as the place's
    /// look comes at each output. A script starts its programs one after
    /// another in its own group: its look comes again, [`SCRIPT_AGAIN`]
    /// after the last at the soonest.
    pub(super) fn look_at_agent(&mut self, pane: PaneId, program: &str, running: bool) {
        let Some(shown) = self.workspace.pane(pane) else {
            return;
        };
        let now = Instant::now();
        let script = running && workspace::is_shell(program);
        let look = Look {
            group: shown.foreground_group(),
            program: program.to_owned(),
            running,
            again: script.then(|| now + SCRIPT_AGAIN),
        };
        if self
            .agent_looks
            .get(&pane)
            .is_some_and(|last| last.suits(&look, now))
        {
            return;
        }
        let agents = &self.config.agents;
        let agent = (running && !agents.programs.is_empty())
            .then(|| {
                agents
                    .agent_of(&shown.foreground_names())
                    .map(str::to_owned)
            })
            .flatten();
        self.agent_looks.insert(pane, look);
        self.workspace.set_pane_agent(pane, agent.as_deref());
    }

    /// Looks at every pane's agent anew, as the agents' programs changed.
    fn look_at_agents_again(&mut self) {
        self.agent_looks.clear();
        let panes: Vec<(PaneId, String, bool)> = self
            .workspace
            .panes()
            .map(|pane| {
                let program = pane.foreground_program().unwrap_or_default();
                let running = pane.is_at_work(&program);
                (pane.id(), program, running)
            })
            .collect();
        for (pane, program, running) in panes {
            self.look_at_agent(pane, &program, running);
        }
    }

    /// Forgets the looks at the agents of `panes`, which closed.
    pub(super) fn forget_agents(&mut self, panes: &[PaneId]) {
        for pane in panes {
            self.agent_looks.remove(pane);
        }
    }

    /// The user typed into `window`'s pane that has the keyboard, keys, a
    /// text or a paste: what its agent waited for is answered.
    pub(super) fn typed_into(&mut self, window: WindowId) {
        let pane = self
            .windows
            .get(&window)
            .and_then(|state| self.workspace.focused(state.window))
            .map(workspace::Pane::id);
        // The panes that the window broadcasts the input to took it too.
        let panes = pane.map_or_else(Vec::new, |pane| self.workspace.broadcast_panes(pane));
        for pane in panes {
            self.workspace.typed(pane);
            // A block that a plugin selected goes as the program takes keys.
            self.plugins
                .end_block_selections(lokyr_kernel::plugins::host::PaneId(pane.get()));
        }
    }

    /// The agent `name` of `pane` went from `before` to `now`: the Dock's
    /// badge counts the agents that wait, and one that starts waiting, or
    /// is done, tells it in a notification while its window has no focus,
    /// as `[agents]` says, of its tab's title, which a click brings
    /// forward; one that asked for the user by a notification of its own,
    /// `told`, which shows as a program's, is not told twice. A frame
    /// draws the ring round its pane as it starts or stops waiting.
    pub(super) fn agent_changed(
        &mut self,
        platform: &mut dyn Platform,
        pane: PaneId,
        name: &str,
        (before, now): (Option<AgentState>, Option<AgentState>),
        told: bool,
    ) {
        self.show_badge(platform);
        // The ring round its pane, in a tab of several.
        if (before == Some(AgentState::Waiting)) != (now == Some(AgentState::Waiting))
            && let Some(window) = self.window_of(pane)
        {
            platform.request_frame(window);
        }
        if !self.config.agents.notify {
            return;
        }
        if !matches!(
            now,
            Some(AgentState::Waiting) if before != Some(AgentState::Waiting) && !told
        ) && !matches!(now, Some(AgentState::Done | AgentState::Error))
        {
            return;
        }
        let Some(window) = self.window_of(pane) else {
            return;
        };
        if self.windows.get(&window).is_none_or(|state| state.focused) {
            return;
        }
        let title = self
            .workspace
            .tab_of(pane)
            .and_then(|tab| self.workspace.tab(tab))
            .map_or_default(|tab| unspun(tab.title()).to_owned());
        let agent = self.workspace.pane(pane).and_then(workspace::Pane::agent);
        let body = agent_notice(
            &self.texts,
            name,
            now,
            agent.and_then(workspace::Agent::message),
            agent.and_then(workspace::Agent::kind),
        );
        self.notify(platform, pane, &title, &body);
    }

    /// Brings forward the next pane after the one that has the keyboard, in
    /// the windows' order, as their numbers go, their tabs' and their
    /// panes', whose agent waits for the user; or, of none, failed; or is
    /// done; or works: its window, its tab and its pane; nothing of no
    /// agent.
    pub(super) fn next_agent(&mut self, platform: &mut dyn Platform) {
        // Every pane, from the one after the focused one, round.
        let mut windows: Vec<(WindowId, workspace::WindowId)> = self
            .windows
            .iter()
            .filter(|(window, _)| !self.quick.contains_key(window))
            .map(|(&window, state)| (window, state.window))
            .collect();
        windows.sort_by_key(|&(_, shown)| {
            self.workspace
                .window(shown)
                .and_then(workspace::Window::number)
                .unwrap_or(u32::MAX)
        });
        let mut panes: Vec<(WindowId, workspace::TabId, PaneId)> = Vec::new();
        for &(window, shown) in &windows {
            let Some(open) = self.workspace.window(shown) else {
                continue;
            };
            for &tab in open.tabs() {
                if let Some(tab) = self.workspace.tab(tab) {
                    panes.extend(
                        tab.layout()
                            .panes()
                            .into_iter()
                            .map(|pane| (window, tab.id(), pane)),
                    );
                }
            }
        }
        let focused = self
            .windows
            .values()
            .find(|state| state.focused)
            .and_then(|state| self.workspace.focused(state.window))
            .map(workspace::Pane::id);
        let start = focused
            .and_then(|focused| panes.iter().position(|&(_, _, pane)| pane == focused))
            .map_or(0, |at| at + 1);
        let state_of = |pane: PaneId| {
            self.workspace
                .pane(pane)
                .and_then(workspace::Pane::agent)
                .and_then(workspace::Agent::state)
        };
        let found = [
            AgentState::Waiting,
            AgentState::Error,
            AgentState::Done,
            AgentState::Working,
        ]
        .into_iter()
        .find_map(|wanted| {
            (0..panes.len())
                .map(|step| panes[(start + step) % panes.len()])
                .find(|&(_, _, pane)| state_of(pane) == Some(wanted))
        });
        let Some((window, tab, pane)) = found else {
            return;
        };
        self.workspace.activate_tab(tab);
        self.workspace.focus_pane(pane);
        self.workspace.tell_tmux_shown(pane);
        platform.focus_window(window);
    }

    /// Shows on the Dock's icon the count of the agents that wait, as
    /// `[agents] dock-badge` says, and of the triggers' notifications that
    /// came while Lokyr was behind, or none, once it changed.
    pub(super) fn show_badge(&mut self, platform: &mut dyn Platform) {
        let agents = if self.config.agents.dock_badge {
            self.workspace.agents_waiting()
        } else {
            0
        };
        let count = agents + self.triggered.unseen();
        if count == self.badge {
            return;
        }
        self.badge = count;
        let label = (count > 0).then(|| count.to_string());
        platform.set_badge(label.as_deref());
    }

    /// Takes `[agents]` as the config gives it anew, after `before`: the
    /// workspace's settings, the panes' agents of other programs, and the
    /// badge.
    pub(super) fn apply_agents(&mut self, platform: &mut dyn Platform, before: &AgentsConfig) {
        let agents = &self.config.agents;
        self.workspace.set_agent_settings(AgentSettings {
            done_after: agents.done_after.duration(),
            on: !agents.programs.is_empty(),
        });
        if agents.programs != before.programs {
            self.look_at_agents_again();
        }
        self.show_badge(platform);
    }
}

/// `title` without the spinner's glyph before its text, as an agent's tab's
/// title shows its work, for a notification's title.
fn unspun(title: &str) -> &str {
    let mut characters = title.chars();
    match characters.next() {
        Some(first) if !first.is_alphanumeric() && characters.as_str().starts_with(' ') => {
            characters.as_str().trim_start()
        }
        _ => title,
    }
}

/// The text of the notification of the agent `name` that is `now`, in
/// `texts`: of the message that it told, or, of none, of what it asks for
/// while it waits.
pub(super) fn agent_notice(
    texts: &Texts,
    name: &str,
    now: Option<AgentState>,
    message: Option<&str>,
    kind: Option<AgentKind>,
) -> String {
    let agent = ("agent", Arg::Text(name));
    let id = match (now, message, kind) {
        (Some(AgentState::Error), Some(message), _) => {
            return texts.text_with(
                "agent-failed-told",
                &[agent, ("message", Arg::Text(message))],
            );
        }
        (_, Some(message), _) => {
            return texts.text_with("agent-told", &[agent, ("message", Arg::Text(message))]);
        }
        (Some(AgentState::Waiting), None, Some(AgentKind::Permission)) => "agent-permission",
        (Some(AgentState::Waiting), None, Some(AgentKind::Question)) => "agent-question",
        (Some(AgentState::Waiting), None, Some(AgentKind::Auth)) => "agent-auth",
        (Some(AgentState::Waiting), ..) => "agent-waiting",
        (Some(AgentState::Error), ..) => "agent-failed",
        _ => "agent-done",
    };
    texts.text_with(id, &[agent])
}

#[cfg(test)]
mod tests {
    use super::unspun;

    #[test]
    fn a_notification_s_title_leaves_the_spinner_out() {
        assert_eq!(unspun("✳ Fix the parser"), "Fix the parser");
        assert_eq!(unspun("⠋ Fix the parser"), "Fix the parser");
        assert_eq!(unspun("Fix the parser"), "Fix the parser");
        assert_eq!(unspun("vim"), "vim");
        assert_eq!(unspun(""), "");
    }
}
