//! The triggers' actions: what a match of one of the config's triggers, in
//! a line of a pane's program's output, does, as the workspace tells it: a
//! highlight of its text, a notification, a mark of its line, or a
//! command. A trigger's notifications and commands come once a second at
//! most, and a trigger that ran its command too often within a while
//! pauses until the config is saved again, as its command's effect may
//! write a line that it matches again, as `pane.send-text` of a text that
//! the shell echoes.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::time::{Duration, Instant};

use lokyr_kernel::commands::Code;
use lokyr_kernel::config::{Trigger, TriggerAction};
use lokyr_kernel::diagnostics::{About, Diagnostic};
use lokyr_kernel::plugins::host::{Notice, NoticeLevel};
use lokyr_kernel::workspace::{PaneId, TriggerMatch};
use lokyr_platform_core::{Platform, WindowId};
use lokyr_vt_core::page::Rgb;
use lokyr_vt_core::terminal::Look;

use super::App;
use crate::drawing::Backend;

/// How often a trigger notifies or runs its command at most; shorter in
/// the tests, which feed a trigger of its own output.
#[cfg(not(test))]
pub(super) const PACE: Duration = Duration::from_secs(1);
#[cfg(test)]
pub(super) const PACE: Duration = Duration::from_millis(20);

/// How many runs of its command within [`BURST_WINDOW`] pause a trigger.
pub(super) const BURST: usize = 10;

/// The while within which [`BURST`] runs pause a trigger; in the tests,
/// as many paces as the runs that a loop through a program's echo makes,
/// of the workspace's own pace of taking a session's news.
#[cfg(not(test))]
pub(super) const BURST_WINDOW: Duration = Duration::from_secs(10);
#[cfg(test)]
pub(super) const BURST_WINDOW: Duration = Duration::from_secs(2);

/// The most highlights, and marks, that the triggers keep of a pane, past
/// which the oldest go, as the terminal keeps a few thousand of either for
/// every plugin.
pub(super) const MOST_KEPT: usize = 1024;

/// The name that the card of a trigger's notice shows of its teller.
const TELLER: &str = "lokyr/triggers";

/// The token of a mark's color.
const MARK: &str = "trigger.mark";

/// What the triggers did: each trigger's, by its name, each pane's
/// highlights and marks, by their ids, oldest first, and how many of their
/// notifications came while Lokyr was behind, which the Dock's badge
/// counts until a window of Lokyr's takes the focus.
#[derive(Debug, Default)]
pub(super) struct Triggered {
    fired: HashMap<String, Fired>,
    highlights: BTreeMap<PaneId, VecDeque<u64>>,
    marks: BTreeMap<PaneId, VecDeque<u64>>,
    unseen: usize,
}

/// What a trigger did: when it last notified, when it ran its command
/// within the last [`BURST_WINDOW`], and whether it is paused.
#[derive(Debug, Default)]
struct Fired {
    notified: Option<Instant>,
    ran: VecDeque<Instant>,
    paused: bool,
}

impl Triggered {
    /// Starts every trigger again, as a config saved again does: the
    /// paused run, and the paces start anew. Whether one was paused.
    pub(super) fn start_again(&mut self) -> bool {
        let paused = self.fired.values().any(|fired| fired.paused);
        self.fired.clear();
        paused
    }

    /// Whether `name`, a trigger's, may notify at `now`, once a [`PACE`];
    /// it notes it if it may.
    fn may_notify(&mut self, name: &str, now: Instant) -> bool {
        let fired = self.fired.entry(name.to_owned()).or_default();
        if fired.notified.is_some_and(|at| now < at + PACE) {
            return false;
        }
        fired.notified = Some(now);
        true
    }

    /// Whether `name`, a trigger's, may run its command at `now`: once a
    /// [`PACE`], and not paused; it notes the run if it may, and whether
    /// that run pauses it, as the [`BURST`]th within [`BURST_WINDOW`].
    fn may_run(&mut self, name: &str, now: Instant) -> (bool, bool) {
        let fired = self.fired.entry(name.to_owned()).or_default();
        if fired.paused || fired.ran.back().is_some_and(|&at| now < at + PACE) {
            return (false, false);
        }
        while fired
            .ran
            .front()
            .is_some_and(|&at| now.saturating_duration_since(at) >= BURST_WINDOW)
        {
            fired.ran.pop_front();
        }
        fired.ran.push_back(now);
        fired.paused = fired.ran.len() >= BURST;
        (true, fired.paused)
    }

    /// Keeps `id` of `pane` among `kept`'s, giving the oldest back past
    /// [`MOST_KEPT`].
    fn keep(kept: &mut BTreeMap<PaneId, VecDeque<u64>>, pane: PaneId, id: u64) -> Option<u64> {
        let ids = kept.entry(pane).or_default();
        ids.push_back(id);
        (ids.len() > MOST_KEPT).then(|| ids.pop_front()).flatten()
    }

    /// How many of their notifications came while Lokyr was behind, since a
    /// window of Lokyr's last took the focus.
    pub(super) fn unseen(&self) -> usize {
        self.unseen
    }

    /// Forgets the notifications that came while Lokyr was behind, as a
    /// window of Lokyr's takes the focus; whether there were some.
    pub(super) fn seen(&mut self) -> bool {
        std::mem::take(&mut self.unseen) > 0
    }

    /// Forgets the panes that `open` does not hold.
    fn forget_closed(&mut self, open: impl Fn(PaneId) -> bool) {
        self.highlights.retain(|&pane, _| open(pane));
        self.marks.retain(|&pane, _| open(pane));
    }
}

impl<B: Backend> App<B> {
    /// Does what the triggers that matched `matches`, lines of `pane`'s
    /// program's output, say, each match by its trigger's index among
    /// those that match, in their order.
    pub(super) fn triggered(
        &mut self,
        platform: &mut dyn Platform,
        pane: PaneId,
        matches: &[TriggerMatch],
    ) {
        let triggers: Vec<(String, Trigger)> = self
            .config
            .triggers
            .enabled()
            .map(|(name, trigger)| (name.to_owned(), trigger.clone()))
            .collect();
        let now = Instant::now();
        // The highlights and the marks of the take, each color looked up
        // once, drawn under one lock of the pane's terminal each, as a
        // flood of them would wait for the output's parse at each.
        let mut colors: BTreeMap<&str, Option<Rgb>> = BTreeMap::new();
        let mut highlights: Vec<(u64, &TriggerMatch, Look)> = Vec::new();
        let mut marks: Vec<(u64, &TriggerMatch, Rgb)> = Vec::new();
        for matched in matches {
            let Some((name, trigger)) = triggers.get(matched.trigger) else {
                continue;
            };
            match &trigger.action {
                TriggerAction::Highlight { color } => {
                    let color = *colors
                        .entry(color.as_str())
                        .or_insert_with(|| self.match_color(platform, pane, color));
                    if let Some(background) = color {
                        let look = Look {
                            background: Some(background),
                            ..Look::default()
                        };
                        highlights.push((lokyr_kernel::plugins::new_id(), matched, look));
                    }
                }
                TriggerAction::Notify { title } => {
                    if self.triggered.may_notify(name, now) {
                        let title = expand(title.as_deref().unwrap_or(name), &matched.groups);
                        self.tell_match(platform, pane, &title, &matched.line);
                    }
                }
                TriggerAction::Mark => {
                    let color = *colors
                        .entry(MARK)
                        .or_insert_with(|| self.match_color(platform, pane, MARK));
                    if let Some(color) = color {
                        marks.push((lokyr_kernel::plugins::new_id(), matched, color));
                    }
                }
                TriggerAction::Command { command, args } => {
                    self.run_for_match(platform, pane, name, command, args, now);
                }
            }
        }
        let drawn = self.draw_matches(pane, &highlights, &marks);
        let workspace = &self.workspace;
        self.triggered
            .forget_closed(|pane| workspace.pane(pane).is_some());
        if drawn && let Some(window) = self.window_of(pane) {
            platform.request_frame(window);
        }
    }

    /// The opaque color of `token`, a theme's token or `#rrggbb`, of the
    /// variant of `pane`'s window, laid over its terminal's background as
    /// a translucent one shows; none of a token that the theme lacks.
    fn match_color(&self, platform: &dyn Platform, pane: PaneId, token: &str) -> Option<Rgb> {
        let window = self.window_of(pane)?;
        let variant = self.variant(platform, window);
        let color = variant.tokens.get(token)?;
        let under = variant.colors.background;
        let over = |top: f32, below: u8| -> u8 {
            let below = f32::from(below) / 255.0;
            let mixed = top * color.alpha + below * (1.0 - color.alpha);
            // Within 0 to 255, and saturating.
            (mixed * 255.0).round() as u8
        };
        Some(Rgb {
            r: over(color.red, under.r),
            g: over(color.green, under.g),
            b: over(color.blue, under.b),
        })
    }

    /// Draws `highlights`' texts in `pane`, each of its decoration's id and
    /// look, and lays `marks` in its gutter, each of its mark's id and
    /// color, stops of the jumps between the prompts, under one lock of its
    /// terminal each, the oldest past [`MOST_KEPT`] taken away; whether it
    /// drew one.
    fn draw_matches(
        &mut self,
        pane: PaneId,
        highlights: &[(u64, &TriggerMatch, Look)],
        marks: &[(u64, &TriggerMatch, Rgb)],
    ) -> bool {
        let Some(shown) = self.workspace.pane(pane) else {
            return false;
        };
        let mut drawn = false;
        // The ones that a take of more than are kept would push out go
        // first, of the ones that it holds after them.
        let keep = |kept: &mut BTreeMap<PaneId, VecDeque<u64>>, ids: &[u64]| -> Vec<u64> {
            ids.iter()
                .filter_map(|&id| Triggered::keep(kept, pane, id))
                .collect()
        };
        if !highlights.is_empty() {
            let took = shown.decorate_matches(highlights, &[]);
            let ids: Vec<u64> = highlights
                .iter()
                .zip(&took)
                .filter(|(_, took)| **took)
                .map(|(&(id, ..), _)| id)
                .collect();
            let gone = keep(&mut self.triggered.highlights, &ids);
            if !gone.is_empty() {
                shown.decorate_matches(&[], &gone);
            }
            drawn |= !ids.is_empty();
        }
        if !marks.is_empty() {
            let took = shown.mark_matches(marks, &[]);
            let ids: Vec<u64> = marks
                .iter()
                .zip(&took)
                .filter(|(_, took)| **took)
                .map(|(&(id, ..), _)| id)
                .collect();
            let gone = keep(&mut self.triggered.marks, &ids);
            if !gone.is_empty() {
                shown.mark_matches(&[], &gone);
            }
            drawn |= !ids.is_empty();
        }
        drawn
    }

    /// Tells a match of `title` and of its line, `line`: in a notification
    /// while `pane`'s window is not the one in front, in Lokyr's card while
    /// it is; while Lokyr is behind another app, the Dock's icon bounces
    /// once, and its badge counts it.
    fn tell_match(&mut self, platform: &mut dyn Platform, pane: PaneId, title: &str, line: &str) {
        let Some(window) = self.window_of(pane) else {
            return;
        };
        let (title, line) = notice_texts(title, line);
        let (title, line) = (title.as_str(), line.as_str());
        if self.windows.get(&window).is_some_and(|state| state.focused) {
            let notice = Notice {
                level: NoticeLevel::Info,
                title: title.to_owned(),
                text: line.to_owned(),
            };
            self.diagnostics.tell(TELLER, notice);
            self.request_frames(platform);
        } else {
            self.notify(platform, pane, title, line);
        }
        if platform.focused_window().is_none() {
            platform.request_attention();
            self.triggered.unseen += 1;
            self.show_badge(platform);
        }
    }

    /// Runs `command` of `args`, of the trigger `name`'s match in `pane`,
    /// as a key bound to it would: while `pane` has the keyboard in the
    /// window in front alone, so that output in a pane behind never acts
    /// on another, and where the command's context holds, so that a write
    /// to a read-only pane runs not, of no notice at each match; once a
    /// [`PACE`], and the [`BURST`]th run within [`BURST_WINDOW`] pausing
    /// the trigger, of a notice.
    fn run_for_match(
        &mut self,
        platform: &mut dyn Platform,
        pane: PaneId,
        name: &str,
        command: &str,
        args: &BTreeMap<String, lokyr_kernel::config::ArgValue>,
        now: Instant,
    ) {
        let front = platform.focused_window();
        let window = self.window_of(pane);
        let has_keys = window
            .is_some_and(|window| front == Some(window) && self.focused_pane(window) == Some(pane));
        if !has_keys {
            eprintln!(
                "lokyr: the trigger `{name}` runs no `{command}`, as its pane does not have the keyboard"
            );
            return;
        }
        let when = self
            .commands
            .get(command)
            .and_then(|found| found.when.as_deref())
            .and_then(|when| lokyr_kernel::keymap::When::parse(when).ok());
        let holds = when.is_none_or(|when| {
            let state = window.and_then(|window| self.windows.get(&window));
            state
                .zip(self.workspace.pane(pane))
                .is_some_and(|(state, shown)| {
                    super::input::key_context(&self.plugins, state, Some(shown)).holds_when(&when)
                })
        });
        if !holds {
            eprintln!(
                "lokyr: the trigger `{name}` runs no `{command}`, as its context holds not in its pane, as of a read-only one"
            );
            return;
        }
        let (runs, paused) = self.triggered.may_run(name, now);
        if !runs {
            return;
        }
        self.run(platform, command, lokyr_kernel::keymap::args_of(args));
        if paused {
            let text = format!(
                "`[triggers.{name}]` is paused, as it ran `{command}` {BURST} times within {} seconds, which may write a line that it matches again; saving the config starts it again",
                BURST_WINDOW.as_secs_f64()
            );
            self.report(
                platform,
                Diagnostic::new(Code::Failed, text, About::Triggers),
            );
        }
    }

    /// The pane that has the keyboard in `window`, if one does.
    fn focused_pane(&self, window: WindowId) -> Option<PaneId> {
        let shown = self.windows.get(&window)?.window;
        self.workspace
            .focused(shown)
            .map(lokyr_kernel::workspace::Pane::id)
    }
}

/// `title` of `$1` to `$9` the texts of `groups`, a group that took no part
/// none, and `$$` a `$`.
/// The title and the text of a match's notice, of `title` and of its
/// line, `line`, of what the program printed, as a plugin's notice is: no
/// control character, none that hides or moves the text around it, within
/// a notice's bounds.
fn notice_texts(title: &str, line: &str) -> (String, String) {
    use lokyr_kernel::plugins::host::{LONGEST_NOTICE, LONGEST_NOTICE_TITLE};
    use lokyr_kernel::plugins::text::cleaned;
    (
        cleaned(title, LONGEST_NOTICE_TITLE, false),
        cleaned(line, LONGEST_NOTICE, false),
    )
}

fn expand(title: &str, groups: &[Option<String>]) -> String {
    let mut out = String::with_capacity(title.len());
    let mut chars = title.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '$' {
            out.push(c);
            continue;
        }
        match chars.peek().copied() {
            Some('$') => {
                chars.next();
                out.push('$');
            }
            Some(digit @ '1'..='9') => {
                chars.next();
                let at = digit as usize - '1' as usize;
                if let Some(Some(group)) = groups.get(at) {
                    out.push_str(group);
                }
            }
            _ => out.push('$'),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_title_takes_the_groups_by_their_numbers() {
        let groups = [Some("3.2s".to_owned()), None];
        assert_eq!(expand("Built in $1", &groups), "Built in 3.2s");
        assert_eq!(expand("[$2] $3 $$1 $x $", &groups), "[]  $1 $x $");
    }

    #[test]
    fn a_match_s_notice_holds_no_hidden_character_within_a_notice_s_bounds() {
        use lokyr_kernel::plugins::host::{LONGEST_NOTICE, LONGEST_NOTICE_TITLE};
        // A line of a change of direction, which would show its text
        // reversed, of a mark of no width and of a bell; a title of a
        // group that repeats past the bound.
        let title = expand("Told $1 $1 $1", &[Some("x".repeat(300))]);
        let (title, text) = notice_texts(&title, "tell zz\u{202E}moc.evil\u{200B}\u{0007}");
        assert_eq!(text, "tell zzmoc.evil");
        assert_eq!(title.chars().count(), LONGEST_NOTICE_TITLE);
        let (_, text) = notice_texts("t", &"y".repeat(LONGEST_NOTICE + 10));
        assert_eq!(text.chars().count(), LONGEST_NOTICE);
    }

    #[test]
    fn a_trigger_runs_once_a_pace_and_pauses_at_its_burst() {
        let mut triggered = Triggered::default();
        let start = Instant::now();
        let at = |paces: u32| start + PACE * paces;
        assert_eq!(triggered.may_run("a", start), (true, false));
        // Within the pace: not again.
        assert_eq!(triggered.may_run("a", start + PACE / 2), (false, false));
        // Another trigger keeps its own pace.
        assert_eq!(triggered.may_run("b", start), (true, false));
        // Once a pace: the tenth within the window pauses it.
        let burst = u32::try_from(BURST).unwrap();
        for pace in 1..burst - 1 {
            assert_eq!(triggered.may_run("a", at(pace)), (true, false), "{pace}");
        }
        assert_eq!(triggered.may_run("a", at(burst - 1)), (true, true));
        assert_eq!(triggered.may_run("a", at(100)), (false, false));
        // Started again, as the config is saved again.
        assert!(triggered.start_again());
        assert!(!triggered.start_again());
        assert_eq!(triggered.may_run("a", at(101)), (true, false));
    }

    #[test]
    fn runs_spread_past_the_window_never_pause() {
        let mut triggered = Triggered::default();
        let start = Instant::now();
        for run in 0..30u32 {
            let at = start + BURST_WINDOW / 5 * run;
            assert_eq!(triggered.may_run("a", at), (true, false), "{run}");
        }
    }

    #[test]
    fn notifications_come_once_a_pace() {
        let mut triggered = Triggered::default();
        let start = Instant::now();
        assert!(triggered.may_notify("a", start));
        assert!(!triggered.may_notify("a", start + PACE / 2));
        assert!(triggered.may_notify("a", start + PACE));
    }

    #[test]
    fn a_pane_keeps_its_newest_highlights() {
        let mut kept = BTreeMap::new();
        let pane = PaneId::new();
        for id in 0..MOST_KEPT as u64 {
            assert_eq!(Triggered::keep(&mut kept, pane, id), None);
        }
        assert_eq!(Triggered::keep(&mut kept, pane, 9999), Some(0));
    }
}
