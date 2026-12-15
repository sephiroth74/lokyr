//! The ssh sessions in the panes: the app finds the `ssh` in a pane's
//! foreground at the looks that find its agent, once another group or
//! program holds it, and the pane keeps the session until it leaves: its
//! program, its arguments and its folder, as the system tells them of the
//! process. The app runs nothing of them: an ssh of those arguments would
//! read their config, which may run commands, and comes of the user's ask
//! alone, the install on the session's host or its removal, whose popup
//! shows the command and runs nothing before a key. A host that lacks the
//! terminal's entry is told of in a notice as its first session starts,
//! where the shell's `ssh` kept it by the pane's terminal, of two buttons:
//! the install, and the host left out of the config's hosts from now on.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::floating::{POPUP_HEIGHT, POPUP_WIDTH};
use super::{App, INSTALL_HOST, REMOVE_HOST, spawn};
use crate::drawing::Backend;
use lokyr_kernel::diagnostics::{NoticeAction, OwnNotice};
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::plugins::Data;
use lokyr_kernel::plugins::host::{Notice, NoticeLevel};
use lokyr_kernel::ssh::{self, Seen};
use lokyr_kernel::workspace::{FloatingFrame, Pane, PaneId};
use lokyr_platform_core::Platform;

/// The key of the notice of a host that lacks the terminal's entry, before
/// the host.
const LACKING: &str = "ssh-lacking:";

/// The id of that notice's install, before the number of the session's
/// pane and the host.
const INSTALL_TOLD: &str = "ssh-install:";

/// The id of that notice's action that leaves the host out, before the
/// host.
const IGNORE_TOLD: &str = "ssh-ignore:";

/// The config's key, of `[terminal]`, of the hosts whose sessions keep
/// the `TERM` that every host knows.
const IGNORED_KEY: &str = "ssh-hosts-ignored";

/// The most characters of a host's name among the config's hosts that it
/// leaves out, as its schema bounds them.
const MOST_IGNORED: usize = 256;

impl<B: Backend> App<B> {
    /// Looks at the ssh of `pane`, whose foreground's program is
    /// `program`, as its place's look finds it: once the foreground's group
    /// or its program is another than at the last look, the arguments of
    /// an `ssh` there, its executable and its folder, some microseconds;
    /// the pane keeps the session that they open, and none of any other
    /// program. Nothing otherwise, as the place's look comes at each
    /// output; but an `ssh` whose arguments read none, as one caught in
    /// its `exec`, is looked at again at each look until they do. A change of the pane's session settles the menus' item of
    /// the install at the turn's end.
    pub(super) fn look_at_ssh(&mut self, pane: PaneId, program: &str) {
        let Some(shown) = self.workspace.pane(pane) else {
            return;
        };
        let group = (shown.foreground_group(), program.to_owned());
        if self.ssh_groups.get(&pane) == Some(&group) {
            return;
        }
        let arguments = if program == ssh::SSH {
            shown.foreground_arguments()
        } else {
            Vec::new()
        };
        // An `ssh` caught in its `exec`, whose name the system already
        // tells and whose arguments not yet, or whose arguments do not
        // read: looked at again at the next look, rather than kept as no
        // session.
        if program == ssh::SSH && arguments.is_empty() {
            return;
        }
        let seen = (program == ssh::SSH)
            .then(|| ssh::seen(program, &arguments))
            .flatten()
            .map(|args| Seen {
                program: shown
                    .foreground_executable()
                    .unwrap_or_else(|| PathBuf::from(ssh::SSH)),
                args,
                directory: shown.working_directory(),
            });
        self.ssh_groups.insert(pane, group);
        let host = seen
            .as_ref()
            .and_then(|seen| ssh::destination(&seen.args))
            .map(|destination| destination.host);
        if self.workspace.set_pane_ssh(pane, seen) {
            self.ssh_changed = true;
            if let Some(host) = host.filter(|_| self.state.is_some()) {
                self.ssh_found.push((pane, host));
            }
        }
    }

    /// Tells, in a notice, the host of each new ssh session that a look
    /// found, where the shell's `ssh` kept it by the pane's terminal, a
    /// moment before, as one that lacks the terminal's entry, of its first
    /// session: a look at a small file of the state's folder, which goes,
    /// as a session starts, and nothing else. No output of a program tells
    /// it, so that no host's text shows a notice of the app's. The file of
    /// the hosts keeps it as told as its notice shows, once.
    pub(super) fn tell_lacking_hosts(&mut self, platform: &mut dyn Platform) {
        let found = std::mem::take(&mut self.ssh_found);
        let Some((folder, hosts)) = self
            .state
            .as_ref()
            .map(|state| (state.join(ssh::TOLD_FOLDER), state.join(ssh::HOSTS_FILE)))
        else {
            return;
        };
        let mut told = false;
        for (pane, host) in found {
            let Some(device) = self.workspace.pane(pane).and_then(Pane::terminal_device) else {
                continue;
            };
            let key = ssh::take_told(&folder, device, &host, SystemTime::now());
            if key.is_some_and(|key| ssh::remember_told(&hosts, &key)) {
                self.tell_lacking(pane, &host);
                told = true;
            }
        }
        if told {
            self.request_frames(platform);
        }
    }

    /// The notice of `host`, of the session of `pane`, that lacks the
    /// terminal's entry: what its session's `TERM` is, a button that
    /// installs the entry on it, and one that the config leaves it out of
    /// from now on, of a name that the config takes.
    fn tell_lacking(&mut self, pane: PaneId, host: &str) {
        let number = lokyr_kernel::plugins::host::PaneId::from(pane).0;
        let mut actions = vec![NoticeAction {
            id: format!("{INSTALL_TOLD}{number}:{host}"),
            title: self.texts.text("ssh-lacking-install"),
        }];
        if host.chars().count() <= MOST_IGNORED {
            actions.push(NoticeAction {
                id: format!("{IGNORE_TOLD}{host}"),
                title: self.texts.text("ssh-lacking-ignore"),
            });
        }
        self.diagnostics.tell_own(OwnNotice {
            key: format!("{LACKING}{host}"),
            notice: Notice {
                level: NoticeLevel::Info,
                title: host.to_owned(),
                text: self.texts.text("ssh-lacking"),
            },
            actions,
            stays: false,
        });
    }

    /// The action `id` of a notice of a host that lacks the terminal's
    /// entry: its install, or its place among the hosts that the config
    /// leaves out. Whether `id` is one of those.
    pub(super) fn lacking_action(&mut self, platform: &mut dyn Platform, id: &str) -> bool {
        if let Some(told) = id.strip_prefix(INSTALL_TOLD) {
            let Some((pane, host)) = told.split_once(':') else {
                return true;
            };
            if let Ok(pane) = pane.parse() {
                self.install_told(platform, PaneId::of(pane), host);
            }
            return true;
        }
        if let Some(host) = id.strip_prefix(IGNORE_TOLD) {
            self.ignore_told(platform, host);
            return true;
        }
        false
    }

    /// Opens the install on `host` of the session of `pane`, as the menus'
    /// item does, its tab and its window brought forward, while that pane
    /// keeps its session to that host, as the last look found it; a notice
    /// tells otherwise that the session is gone.
    fn install_told(&mut self, platform: &mut dyn Platform, pane: PaneId, host: &str) {
        self.diagnostics.forget_own(&format!("{LACKING}{host}"));
        let open = self
            .workspace
            .pane(pane)
            .and_then(Pane::ssh_destination)
            .is_some_and(|destination| destination.host == host);
        match open.then(|| self.window_of(pane)).flatten() {
            Some(window) => {
                if let Some(tab) = self.workspace.tab_of(pane) {
                    self.workspace.activate_tab(tab);
                }
                self.workspace.focus_pane(pane);
                self.workspace.tell_tmux_shown(pane);
                if let Some(&(place, _)) = self.quick.get(&window) {
                    self.show_quick(platform, window, Some(place));
                } else {
                    platform.focus_window(window);
                }
                let acting = self.acting.replace(window);
                self.on_host(platform, false);
                self.acting = acting;
            }
            None => self.diagnostics.tell_own(OwnNotice {
                key: format!("{LACKING}{host}"),
                notice: Notice {
                    level: NoticeLevel::Warning,
                    title: host.to_owned(),
                    text: self
                        .texts
                        .text_with("ssh-lacking-gone", &[("host", Arg::Text(host))]),
                },
                actions: Vec::new(),
                stays: false,
            }),
        }
        self.request_frames(platform);
    }

    /// Adds `host` to the hosts that the config leaves out, as the
    /// settings write a key, the config read again at once, and a notice
    /// tells it once the config has it.
    fn ignore_told(&mut self, platform: &mut dyn Platform, host: &str) {
        self.diagnostics.forget_own(&format!("{LACKING}{host}"));
        let mut ignored = self.config.terminal.ssh_hosts_ignored.clone();
        if !ignored.iter().any(|named| named == host) {
            ignored.push(host.to_owned());
            let list = Data::List(ignored.into_iter().map(Data::Text).collect());
            self.set_setting(platform, &["terminal".to_owned()], IGNORED_KEY, Some(&list));
        }
        if self
            .config
            .terminal
            .ssh_hosts_ignored
            .iter()
            .any(|named| named == host)
        {
            self.diagnostics.tell_own(OwnNotice {
                key: format!("{LACKING}{host}"),
                notice: Notice {
                    level: NoticeLevel::Success,
                    title: host.to_owned(),
                    text: self
                        .texts
                        .text_with("ssh-lacking-ignored", &[("host", Arg::Text(host))]),
                },
                actions: Vec::new(),
                stays: false,
            });
        }
        self.request_frames(platform);
    }

    /// Forgets the looks at the ssh of `panes`, which closed.
    pub(super) fn forget_ssh(&mut self, panes: &[PaneId]) {
        for pane in panes {
            self.ssh_groups.remove(pane);
        }
    }

    /// The ssh session of the pane with the keyboard, of the window that
    /// acts, or has the focus, as [`App::ssh_in`] finds it.
    fn acting_ssh(&mut self, platform: &dyn Platform) -> Option<Seen> {
        let window = self.acting.or_else(|| platform.focused_window())?;
        self.ssh_in(window)
    }

    /// The ssh session of the pane with the keyboard of `window`, as a
    /// look at its foreground finds it now: a command's ask comes long
    /// after the last look, and of a program that may have started without
    /// a word.
    pub(super) fn ssh_in(&mut self, window: lokyr_platform_core::WindowId) -> Option<Seen> {
        let shown = self.windows.get(&window)?.window;
        let pane = self.workspace.focused(shown)?;
        let (id, program) = (pane.id(), pane.foreground_program().unwrap_or_default());
        self.look_at_ssh(id, &program);
        self.workspace.pane(id)?.ssh().cloned()
    }

    /// Whether the install on a host, or its removal, has a session of a
    /// host: the pane with the keyboard keeps one, as a look finds now.
    /// Which host it is, and what it holds, only the session's ssh tells,
    /// as it reads its config: the popup's, once the user confirms it.
    pub(super) fn host_install_applies(&mut self, platform: &dyn Platform) -> bool {
        self.acting_ssh(platform).is_some()
    }

    /// Opens the popup of the install on the host of the ssh session of
    /// the pane with the keyboard, or of its removal where it `removes`,
    /// over its tab; nothing of a pane of no session. The popup runs the app's own command, which shows the
    /// session's ssh and waits for a key before it runs anything: its
    /// arguments are the session's own, each an argument of the program,
    /// which no shell reads, and its folder the session's, which the
    /// paths among them are of. The login shell runs it, so that ssh has
    /// the user's own environment, as their `PATH` and their agent's
    /// socket, of their login files; nothing of the environment of the
    /// program in front, which is its own choice. The ssh is the session's own, by its path,
    /// while that is a file still, and the one that the system finds
    /// otherwise. The popup's header tells what it is in the app's own
    /// words, rather than by the session's folder.
    pub(super) fn on_host(&mut self, platform: &mut dyn Platform, removes: bool) {
        let Some(seen) = self.acting_ssh(platform) else {
            return;
        };
        let Some(lokyr) = self.lokyr.clone().or_else(|| std::env::current_exe().ok()) else {
            return;
        };
        let mut args: Vec<OsString> = vec!["+ssh-install".into(), "--ask".into()];
        if removes {
            args.push("--remove".into());
        }
        if seen.program.is_absolute() && seen.program.is_file() {
            args.extend(["--ssh".into(), seen.program.into_os_string()]);
        }
        args.push("--".into());
        args.extend(seen.args.into_iter().map(OsString::from));
        let program = spawn::login_program(self.popup_shell.as_deref(), lokyr, args);
        let folder = seen.directory.as_deref().and_then(Path::to_str);
        let opened = self.float_new(platform, Some(&program), folder, Some(None), |_| {
            FloatingFrame::centered(POPUP_WIDTH, POPUP_HEIGHT)
        });
        if let Some(pane) = opened {
            let title = if removes {
                self.texts.text("ssh-remove-title")
            } else {
                self.texts.text("ssh-install-title")
            };
            if let Some(shown) = self.workspace.pane_mut(pane) {
                shown.set_own_title(&title);
            }
            self.workspace.look_at_headers(&[pane]);
        }
    }

    /// Enables the menus' items of the install on a host and its removal
    /// while the pane with the keyboard, of the window in front, keeps an
    /// ssh session, as the last look found, and dims them otherwise: only a
    /// change reaches the platform.
    pub(super) fn settle_host_item(&mut self, platform: &mut dyn Platform) {
        let enabled = platform
            .focused_window()
            .and_then(|window| self.windows.get(&window))
            .and_then(|state| self.workspace.focused(state.window))
            .is_some_and(|pane| pane.ssh().is_some());
        for command in [INSTALL_HOST, REMOVE_HOST] {
            if self.menu_enabled.get(command) != Some(&enabled) {
                platform.set_command_enabled(command, enabled);
                self.menu_enabled.insert(command.to_owned(), enabled);
            }
        }
    }
}
