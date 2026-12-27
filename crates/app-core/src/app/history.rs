//! The history of the commands that the panes' shells ran, which the
//! kernel keeps on a thread of its own: the app gives it the commands as
//! they start and as they end, while a plugin follows it; and the user's
//! commands that forget one of them, or every one.

use std::time::Duration;

use super::App;
use crate::drawing::Backend;
use lokyr_kernel::commands::{Args, Code, Error, Value};
use lokyr_kernel::diagnostics::{About, Diagnostic};
use lokyr_kernel::history::Run;
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::plugins;
use lokyr_kernel::workspace::PaneId;
use lokyr_platform_core::{Alert, AlertStyle, Platform};

/// How long the quit waits for the last commands to be written.
const LAST_WRITE: Duration = Duration::from_millis(200);

impl<B: Backend> App<B> {
    /// Has every pane tell the commands that start in it while a plugin
    /// follows the history, and tells the user of the file that could not
    /// be written.
    pub(super) fn settle_history(&mut self, platform: &mut dyn Platform) {
        let follows = self.plugins.subscribes(plugins::PAST_COMMANDS);
        for pane in self.workspace.panes_mut() {
            pane.set_tells_entered(follows);
        }
        if let Some(error) = self.history.take_fault() {
            let text = self
                .texts
                .text_with("command-history-unwritten", &[("error", Arg::Text(&error))]);
            self.report(platform, Diagnostic::new(Code::Failed, text, About::Other));
        }
    }

    /// Gives the history the commands that started in `pane`, as their
    /// marks came: the `ssh` in its foreground, whose host's they may be,
    /// looked at now, as the marks of a program that runs after one are no
    /// host's.
    pub(super) fn keep_started(&mut self, pane: PaneId) {
        if !self.plugins.subscribes(plugins::PAST_COMMANDS) {
            return;
        }
        if let Some(program) = self
            .workspace
            .pane(pane)
            .and_then(lokyr_kernel::workspace::Pane::foreground_program)
        {
            self.look_at_ssh(pane, &program);
        }
        for started in self
            .workspace
            .pane(pane)
            .map_or_default(lokyr_kernel::workspace::Pane::take_started)
        {
            self.history.started(started);
        }
    }

    /// Tells the history that the command of the id `command` of `pane`
    /// ended, of `status`.
    pub(super) fn keep_ended(&self, pane: PaneId, command: u64, status: Option<i32>) {
        let pane = pane.get();
        self.history.ended(Run { pane, command }, status);
    }

    /// Writes the commands that still run, as the app quits, those that
    /// started since the last turn too.
    pub(super) fn finish_history(&mut self) {
        let panes: Vec<PaneId> = self.workspace.panes_mut().map(|pane| pane.id()).collect();
        for pane in panes {
            self.keep_started(pane);
        }
        self.history.finish(LAST_WRITE);
    }

    /// Forgets the command of the line that `args` name, wherever it ran.
    pub(super) fn forget_command(
        &mut self,
        platform: &mut dyn Platform,
        args: &Args,
    ) -> Result<(), Error> {
        match args.get("line") {
            Some(Value::String(line)) if !line.is_empty() => {
                self.history.forget(line);
                self.forget_suggestions(platform);
                Ok(())
            }
            _ => Err(Error::new(Code::Failed, "a command of no line")),
        }
    }

    /// Asks the user before it forgets every command that Lokyr keeps, as
    /// none comes back; one that waits for the answer asks nothing more.
    pub(super) fn ask_clear_history(&mut self, platform: &mut dyn Platform) {
        if self.history_ask.is_some() {
            return;
        }
        let alert = Alert {
            style: AlertStyle::Warning,
            message: self.texts.text("clear-history-message"),
            detail: self.texts.text("clear-history-detail"),
            buttons: vec![
                self.texts.text("clear-history-clear"),
                self.texts.text("clear-history-cancel"),
            ],
            suppression: None,
            input: None,
        };
        self.history_ask = Some(self.show_alert(platform, None, &alert));
    }
}
