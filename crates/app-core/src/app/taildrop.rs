//! Taildrop of the files dropped on a pane whose shell runs on a tailnet
//! host: a menu at the drop, of their paths pasted, as any drop pastes
//! them, or sent there with Taildrop, by Tailscale's command line on a
//! thread of its own; a notice of how far the send went, its stop, and its
//! end. A Linux host keeps the files in Tailscale's inbox, which the
//! notice's Receive Here empties into the pane's folder, of `tailscale
//! file get` typed at the pane's empty prompt.

use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use lokyr_kernel::diagnostics::{NoticeAction, OwnNotice};
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::plugins::host::{Notice, NoticeLevel, TailnetState};
use lokyr_kernel::tailnet::{self, taildrop};
use lokyr_kernel::workspace::PaneId;
use lokyr_platform_core::{ContextMenu, MenuItem, Platform, TimerId, WindowId};

use super::App;
use crate::drawing::Backend;
use crate::window::NativeMenu;

/// The command of the drop's menu's item that pastes the files' paths.
pub(super) const DROP_PASTE: &str = "drop:paste";

/// The command of the drop's menu's item that sends the files.
pub(super) const DROP_SEND: &str = "drop:taildrop";

/// The prefix of the action of a send's notice that stops it, before its
/// key.
const STOP: &str = "taildrop-stop:";

/// The prefix of the action of a send's notice that receives its files on
/// the host, before its key.
const RECEIVE: &str = "taildrop-receive:";

/// The line that Receive Here runs at the pane's prompt: every file that
/// waits in the inbox comes into the folder, one whose name the folder
/// holds under a name of a number, as `hello (1).txt`, rather than left
/// in the inbox, where each receive after it would refuse it again.
pub(super) const RECEIVE_LINE: &str = "tailscale file get --conflict=rename .";

/// How often a send's notice tells how far it went.
const PACE: Duration = Duration::from_millis(250);

/// How often a drop that waits for the tailnet's first look looks again,
/// and how many times before it pastes as any drop: a second.
const LOOK_AGAIN: Duration = Duration::from_millis(50);
const MOST_LOOKS: u32 = 20;

/// The drops and the sends of Taildrop.
#[derive(Debug, Default)]
pub(crate) struct Taildrop {
    /// The command line that sends, where it is not the `PATH`'s, as a
    /// test's.
    pub(super) cli: Option<PathBuf>,
    /// The drop that waits for the tailnet's first look, and its timer.
    waiting: Option<Waiting>,
    /// The sends under way, and those done whose notice offers to receive
    /// their files.
    pub(super) sends: Vec<Send>,
    /// The number of the next send, its notice's key.
    next: u64,
    /// The timer of the sends' notices, while one runs.
    pub(super) timer: Option<TimerId>,
}

/// A drop on a pane of another machine, before the tailnet tells whether
/// the machine is one of its hosts.
#[derive(Debug)]
struct Waiting {
    window: WindowId,
    pane: PaneId,
    files: Vec<PathBuf>,
    looks: u32,
    timer: TimerId,
}

/// The choice that the drop's menu offers: the pane, the files, and the
/// host that they go to, of the name that it shows and of its target.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct DropChoice {
    pane: PaneId,
    files: Vec<PathBuf>,
    host: String,
    target: Option<String>,
    receives: bool,
    online: bool,
}

/// A send, by its notice's key: its pane and the target that it went to,
/// the host and the files that its notice names, whether the host keeps
/// the files for Receive Here, and the send itself, of the last hundredth
/// that its notice told.
#[derive(Debug)]
pub(super) struct Send {
    key: String,
    pub(super) pane: PaneId,
    pub(super) target: Option<String>,
    host: String,
    files: (usize, String),
    receives: bool,
    pub(super) sending: taildrop::Sending,
    told: Option<u8>,
    ended: bool,
}

impl Taildrop {
    /// Whether `timer` is one of its own.
    pub(super) fn is_timer(&self, timer: TimerId) -> bool {
        self.timer == Some(timer)
            || self
                .waiting
                .as_ref()
                .is_some_and(|wait| wait.timer == timer)
    }

    /// Stops every send under way, as the app quits: a command whose input
    /// ends would take that end as its file's.
    pub(super) fn stop_all(&self) {
        for send in &self.sends {
            send.sending.stop();
        }
    }
}

/// Whether Taildrop sends `file`, a regular file.
fn sendable(file: &Path) -> bool {
    file.metadata().is_ok_and(|metadata| metadata.is_file())
}

impl<B: Backend> App<B> {
    /// Offers the menu of `files` dropped on `window`, where its focused
    /// pane's shell runs on a host of the tailnet, of a pane that is not
    /// read-only, which a send's Receive Here would type into; waits for
    /// the tailnet's first look, a second at most, where none ended yet.
    /// Whether it took the drop, which pastes the files' paths otherwise.
    pub(super) fn offer_taildrop(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        files: &[PathBuf],
    ) -> bool {
        let Some(pane) = self.focused(window) else {
            return false;
        };
        let remote = self
            .workspace
            .pane(pane)
            .filter(|shown| !shown.read_only())
            .and_then(lokyr_kernel::workspace::Pane::remote);
        if remote.is_none() {
            return false;
        }
        let tailnet = self.tailnet.hosts();
        if tailnet.state == TailnetState::Unknown {
            if let Some(wait) = self.taildrop.waiting.take() {
                platform.cancel_timer(wait.timer);
            }
            self.taildrop.waiting = Some(Waiting {
                window,
                pane,
                files: files.to_vec(),
                looks: 0,
                timer: platform.start_timer(Instant::now() + LOOK_AGAIN),
            });
            return true;
        }
        self.show_drop_menu(platform, window, pane, files)
    }

    /// The menu of `files` dropped on `pane` of `window`, at the pointer,
    /// where its shell runs on a host of the tailnet as the last look tells
    /// it, the one device that its names agree on. Whether it shows.
    fn show_drop_menu(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        pane: PaneId,
        files: &[PathBuf],
    ) -> bool {
        let tailnet = self.tailnet.hosts();
        let Some(remote) = self
            .workspace
            .pane(pane)
            .and_then(lokyr_kernel::workspace::Pane::remote)
        else {
            return false;
        };
        let Some(peer) = tailnet::peer_of_remote(&tailnet, &remote) else {
            return false;
        };
        let choice = DropChoice {
            pane,
            files: files.to_vec(),
            target: taildrop::target(peer),
            receives: peer
                .os
                .as_deref()
                .is_some_and(|os| os.eq_ignore_ascii_case("linux")),
            online: peer.online,
            host: tailnet::shown_name(peer).to_owned(),
        };
        let sends = choice.online
            && choice.target.is_some()
            && !files.is_empty()
            && files.iter().all(|file| sendable(file));
        let item = |title: String, command: &str| MenuItem::Command {
            title,
            command: command.to_owned(),
            shortcut: None,
        };
        let menu = ContextMenu {
            items: vec![
                item(self.texts.text("drop-paste-paths"), DROP_PASTE),
                item(
                    self.texts
                        .text_with("drop-taildrop", &[("host", Arg::Text(&choice.host))]),
                    DROP_SEND,
                ),
            ],
            dimmed: if sends {
                Vec::new()
            } else {
                vec![DROP_SEND.to_owned()]
            },
            ..ContextMenu::default()
        };
        let Some(state) = self.windows.get_mut(&window) else {
            return false;
        };
        let at = platform.pointer_position(window).unwrap_or_default();
        platform.show_context_menu(window, at, &menu);
        state.native.push_back(NativeMenu::Drop(choice));
        true
    }

    /// The drop that waits for the tailnet's first look looks again: its
    /// menu once the look ended, its paths pasted past the wait.
    pub(super) fn taildrop_timer(&mut self, platform: &mut dyn Platform, timer: TimerId) {
        if self.taildrop.timer == Some(timer) {
            self.taildrop.timer = None;
            self.tell_sends(platform);
            return;
        }
        let Some(wait) = self.taildrop.waiting.take() else {
            return;
        };
        let looked = self.tailnet.hosts().state != TailnetState::Unknown;
        if !looked && wait.looks + 1 < MOST_LOOKS {
            self.taildrop.waiting = Some(Waiting {
                looks: wait.looks + 1,
                timer: platform.start_timer(Instant::now() + LOOK_AGAIN),
                ..wait
            });
            return;
        }
        let shown = looked && self.show_drop_menu(platform, wait.window, wait.pane, &wait.files);
        if !shown {
            self.paste_dropped(platform, wait.window, &wait.files);
        }
    }

    /// Pastes the paths of `files` into `window`, as a drop of files does.
    pub(super) fn paste_dropped(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        files: &[PathBuf],
    ) {
        let paths: Vec<String> = files
            .iter()
            .map(|path| path.to_string_lossy().into_owned())
            .collect();
        let text = lokyr_kernel::paste::dropped_paths(paths.iter().map(String::as_str));
        self.paste_into(platform, window, text);
    }

    /// The item `command` of the drop's menu of `choice`: the paths pasted,
    /// or the files sent.
    pub(super) fn drop_chosen(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        choice: DropChoice,
        command: &str,
    ) {
        match command {
            DROP_PASTE => self.paste_dropped(platform, window, &choice.files),
            DROP_SEND => self.send_files(platform, choice),
            _ => {}
        }
    }

    /// Sends the files of `choice` to its host, its notice telling how far
    /// it went, of a button that stops it.
    fn send_files(&mut self, platform: &mut dyn Platform, choice: DropChoice) {
        let files = match choice.files.as_slice() {
            [one] => (1, named(one)),
            many => (many.len(), String::new()),
        };
        self.taildrop.next += 1;
        let key = format!("taildrop-{}", self.taildrop.next);
        let cli = self
            .taildrop
            .cli
            .clone()
            .or_else(|| tailnet::cli(std::env::var_os("PATH").as_deref()));
        let sending = match (cli, &choice.target) {
            (Some(cli), Some(target)) => taildrop::send(&cli, target, &choice.files),
            _ => taildrop::Sending::failed(&self.texts.text("taildrop-no-cli")),
        };
        self.taildrop.sends.push(Send {
            key,
            pane: choice.pane,
            target: choice.target,
            host: choice.host,
            files,
            receives: choice.receives,
            sending,
            told: None,
            ended: false,
        });
        self.tell_sends(platform);
    }

    /// Tells how far each send went, of its notice, as its hundredths
    /// change, then its end: a send whose notice was closed tells its end
    /// alone. Looks again after [`PACE`] while one runs; the windows draw
    /// only as a notice changes.
    fn tell_sends(&mut self, platform: &mut dyn Platform) {
        let mut changed = Vec::new();
        for send in self.taildrop.sends.iter_mut().filter(|send| !send.ended) {
            let sent = send.sending.sent();
            let percent = sent.percent();
            let shows = send.told.is_none() || self.diagnostics.own(&send.key).is_some();
            if sent.end.is_none() && (send.told == Some(percent) || !shows) {
                continue;
            }
            send.told = Some(percent);
            send.ended = sent.end.is_some();
            changed.push((
                send.key.clone(),
                send.host.clone(),
                send.files.clone(),
                send.receives,
                sent,
            ));
        }
        let told = !changed.is_empty();
        for (key, host, (count, name), receives, sent) in changed {
            let files = self.texts.text_with(
                "taildrop-files",
                &[
                    (
                        "count",
                        Arg::Number(i64::try_from(count).unwrap_or(i64::MAX)),
                    ),
                    ("name", Arg::Text(&name)),
                ],
            );
            let args = [("files", Arg::Text(&files)), ("host", Arg::Text(&host))];
            let notice = |level, text: String| Notice {
                level,
                title: "Taildrop".to_owned(),
                text,
            };
            let action = |id: String, title: &str| {
                vec![NoticeAction {
                    id,
                    title: self.texts.text(title),
                }]
            };
            let own = match &sent.end {
                None => {
                    let percent = Arg::Number(i64::from(sent.percent()));
                    let mut args = args.to_vec();
                    args.push(("percent", percent));
                    OwnNotice {
                        notice: notice(
                            NoticeLevel::Info,
                            self.texts.text_with("taildrop-sending", &args),
                        ),
                        actions: action(format!("{STOP}{key}"), "taildrop-stop"),
                        stays: true,
                        key,
                    }
                }
                Some(taildrop::End::Sent) if receives => OwnNotice {
                    notice: notice(
                        NoticeLevel::Success,
                        self.texts.text_with("taildrop-sent-inbox", &args),
                    ),
                    actions: action(format!("{RECEIVE}{key}"), "taildrop-receive"),
                    stays: false,
                    key,
                },
                Some(taildrop::End::Sent) => OwnNotice {
                    notice: notice(
                        NoticeLevel::Success,
                        self.texts.text_with("taildrop-sent", &args),
                    ),
                    actions: Vec::new(),
                    stays: false,
                    key,
                },
                Some(taildrop::End::Stopped) => OwnNotice {
                    notice: notice(
                        NoticeLevel::Warning,
                        self.texts.text_with("taildrop-stopped", &args),
                    ),
                    actions: Vec::new(),
                    stays: false,
                    key,
                },
                Some(taildrop::End::Failed(why)) => {
                    let mut args = args.to_vec();
                    args.push(("reason", Arg::Text(why)));
                    OwnNotice {
                        notice: notice(
                            NoticeLevel::Error,
                            self.texts.text_with("taildrop-failed", &args),
                        ),
                        actions: Vec::new(),
                        stays: false,
                        key,
                    }
                }
            };
            self.diagnostics.tell_own(own);
        }
        // The sends done go, but those whose notice offers Receive Here
        // while it shows.
        let diagnostics = &self.diagnostics;
        self.taildrop.sends.retain(|send| {
            !send.ended
                || (send.receives
                    && send.sending.sent().end == Some(taildrop::End::Sent)
                    && diagnostics.own(&send.key).is_some())
        });
        if self.taildrop.sends.iter().any(|send| !send.ended) && self.taildrop.timer.is_none() {
            self.taildrop.timer = Some(platform.start_timer(Instant::now() + PACE));
        }
        if told {
            self.request_frames(platform);
        }
    }

    /// The action `id` of a Taildrop send's notice: the send stopped, or
    /// its files received on the host. Whether `id` is one of those.
    pub(super) fn taildrop_action(&mut self, platform: &mut dyn Platform, id: &str) -> bool {
        if let Some(key) = id.strip_prefix(STOP) {
            if let Some(send) = self.taildrop.sends.iter().find(|send| send.key == key) {
                send.sending.stop();
            }
            return true;
        }
        if let Some(key) = id.strip_prefix(RECEIVE) {
            let to = self
                .taildrop
                .sends
                .iter()
                .find(|send| send.key == key)
                .map(|send| (send.pane, send.target.clone()));
            self.receive_here(platform, key, to);
            return true;
        }
        false
    }

    /// Runs [`RECEIVE_LINE`] at the empty prompt of the pane of `to`,
    /// while an `ssh` in its foreground reaches the device that the send
    /// of `key` went to, of its target, its notice gone; a notice tells why
    /// where it runs not.
    fn receive_here(
        &mut self,
        platform: &mut dyn Platform,
        key: &str,
        to: Option<(PaneId, Option<String>)>,
    ) {
        let tailnet = self.tailnet.hosts();
        let shown = to.and_then(|(pane, target)| Some((self.workspace.pane(pane)?, target)));
        let refused = match shown {
            None => Some("taildrop-pane-gone"),
            // At the prompt of the host's shell, empty as its marks tell
            // it, while the pane's `ssh` reaches that device still, as its
            // names agree on it now: the app's own line, of the user's
            // click, never a program's text; never on a jump host that the
            // pane went back to, nor in a read-only pane, which takes no
            // input.
            Some((shown, Some(target)))
                if !shown.read_only()
                    && shown.ssh_destination().is_some()
                    && shown.remote().is_some_and(|remote| {
                        tailnet::peer_of_remote(&tailnet, &remote)
                            .and_then(taildrop::target)
                            .as_ref()
                            == Some(&target)
                    })
                    && shown.remote_edited_command_line().as_deref() == Some("") =>
            {
                shown.paste(RECEIVE_LINE);
                shown.send_text("\r");
                None
            }
            Some(_) => Some("taildrop-receive-refused"),
        };
        match refused {
            None => {
                self.diagnostics.forget_own(key);
                self.taildrop.sends.retain(|send| send.key != key);
            }
            Some(why) => self.diagnostics.tell_own(OwnNotice {
                key: format!("{key}-receive"),
                notice: Notice {
                    level: NoticeLevel::Warning,
                    title: "Taildrop".to_owned(),
                    text: self
                        .texts
                        .text_with(why, &[("line", Arg::Text(RECEIVE_LINE))]),
                },
                actions: Vec::new(),
                stays: false,
            }),
        }
        self.request_frames(platform);
    }
}

/// The name that `file` goes by: its last part.
fn named(file: &Path) -> String {
    file.file_name().map_or_else(
        || file.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}
