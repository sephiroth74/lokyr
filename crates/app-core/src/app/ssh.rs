//! The ssh sessions in the panes: the app finds the `ssh` in a pane's
//! foreground at the looks that find its agent, once another group or
//! program holds it, and the pane keeps the session until it leaves: its
//! program, its arguments and its folder, as the system tells them of the
//! process. The app runs nothing of them: an ssh of those arguments would
//! read their config, which may run commands, and comes of the user's ask
//! alone.

use std::path::PathBuf;

use lokyr_kernel::ssh::{self, Seen};
use lokyr_kernel::workspace::PaneId;

use super::App;
use crate::drawing::Backend;

impl<B: Backend> App<B> {
    /// Looks at the ssh of `pane`, whose foreground's program is
    /// `program`, as its place's look finds it: once the foreground's group
    /// or its program is another than at the last look, the arguments of
    /// an `ssh` there, its executable and its folder, some microseconds;
    /// the pane keeps the session that they open, and none of any other
    /// program. Nothing otherwise, as the place's look comes at each
    /// output.
    pub(super) fn look_at_ssh(&mut self, pane: PaneId, program: &str) {
        let Some(shown) = self.workspace.pane(pane) else {
            return;
        };
        let group = (shown.foreground_group(), program.to_owned());
        if self.ssh_groups.get(&pane) == Some(&group) {
            return;
        }
        let seen = (program == ssh::SSH)
            .then(|| ssh::seen(program, &shown.foreground_arguments()))
            .flatten()
            .map(|args| Seen {
                program: shown
                    .foreground_executable()
                    .unwrap_or_else(|| PathBuf::from(ssh::SSH)),
                args,
                directory: shown.working_directory(),
            });
        self.ssh_groups.insert(pane, group);
        self.workspace.set_pane_ssh(pane, seen);
    }

    /// Forgets the looks at the ssh of `panes`, which closed.
    pub(super) fn forget_ssh(&mut self, panes: &[PaneId]) {
        for pane in panes {
            self.ssh_groups.remove(pane);
        }
    }
}
