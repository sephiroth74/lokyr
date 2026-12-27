//! The questions that the app asks before it acts: closing a window whose
//! program runs, quitting, a window's title, a paste of several lines, a
//! link to open, a program's read of the clipboard; and their answers.

use std::time::{Duration, Instant};

use lokyr_kernel::commands::Code;
use lokyr_kernel::config::{ConfirmPaste, OpenFile, OpenUrl};
use lokyr_kernel::diagnostics::{About, Diagnostic};
use lokyr_kernel::l10n::Arg;
use lokyr_kernel::plugins::{Closing, host};
use lokyr_kernel::workspace::{self, Pane, PaneId};
use lokyr_kernel::{config, paste};
use lokyr_platform_core::{
    Alert, AlertId, AlertStyle, Platform, PreviewFile, SavePanelId, Target, TargetKind, WindowId,
};
use lokyr_vt_core::terminal::ClipboardRequest;

use super::{App, PREVIEW};
use crate::drawing::Backend;

/// The line and the column, from 1, at which a file opens in the config's
/// editor.
pub(super) type Place = (u32, Option<u32>);

/// What a question before an opening asks of: the target, what it is, and
/// the place at which a file opens.
pub(super) type Asked = (String, TargetKind, Option<Place>);

/// What a target's resolution off the main thread is for: an opening, of
/// the place at which a file opens, or the answer to its question, of what
/// the user chose; or its show in the file manager.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    Open(Option<Place>),
    Answered(Chosen, Option<Place>),
    Reveal,
    QuickLook,
}

/// What the platform told of a target: where it leads, with its text, of
/// one to preview that the preview does not show the text of by itself.
type Resolved = Result<(Target, Option<PreviewFile>), lokyr_platform_core::Error>;

/// A target's resolution: its number, and what the platform told of it.
type Told = (u64, Resolved);

/// A target that resolves off the main thread: its text, its purpose, and
/// the window that asked for it, whose question it shows on.
type Pending = (String, Purpose, Option<WindowId>);

/// The targets that resolve off the main thread, as a path's file system
/// may not answer, each of its number with its target, its purpose and the
/// window that asked, and the channel that their threads tell them on.
#[derive(Debug)]
pub(super) struct Resolutions {
    sender: std::sync::mpsc::Sender<Told>,
    receiver: std::sync::mpsc::Receiver<Told>,
    pub(super) pending: std::collections::BTreeMap<u64, Pending>,
    next: u64,
    /// The number of the last target asked for the preview, while the user
    /// waits for it: another one's answer, a late one, shows nothing.
    previewed: Option<u64>,
}

impl Resolutions {
    /// The user went on, or asked for another: the target that the preview
    /// waits for would take the keyboard from what they do, and shows no
    /// more.
    pub(super) fn no_preview(&mut self) {
        self.previewed = None;
    }

    /// Whether the target of `id`, of `purpose`, as it resolves, is one
    /// that the preview waits for no more.
    fn is_late(&self, id: u64, purpose: &Purpose) -> bool {
        *purpose == Purpose::QuickLook && self.previewed != Some(id)
    }
}

impl Default for Resolutions {
    fn default() -> Self {
        let (sender, receiver) = std::sync::mpsc::channel();
        Self {
            sender,
            receiver,
            pending: std::collections::BTreeMap::new(),
            next: 0,
            previewed: None,
        }
    }
}

/// The folder `start`, a path from `/` or `~`, or the nearest of its
/// parents that is there, which an open panel shows first; on a volume
/// that may not answer, as `may_wait` tells, as an unplugged share, the
/// path as it is, which no look at holds the main thread for the mount's
/// timeout.
pub(super) fn first_folder(
    start: &str,
    may_wait: impl Fn(&std::path::Path) -> bool,
) -> Option<std::path::PathBuf> {
    let start = std::path::PathBuf::from(lokyr_kernel::plugins::host::home_expanded(start));
    if start.is_absolute() && may_wait(&start) {
        return Some(start);
    }
    start
        .ancestors()
        .find(|folder| folder.is_dir())
        .map(std::path::Path::to_path_buf)
}

/// Whether `target` reaches a file system as it resolves: a path, or a
/// `file` URL, whatever its case; any other URL resolves of its text.
fn reaches_files(target: &str) -> bool {
    target.starts_with('/')
        || target
            .get(..5)
            .is_some_and(|scheme| scheme.eq_ignore_ascii_case("file:"))
}

/// A save that a plugin asked, or a folder's or a file's choice, whose
/// panel shows: the window of the workspace that shows it, the plugin, the
/// question's id and what it asks for.
pub(super) struct Save {
    pub(super) window: workspace::WindowId,
    pub(super) plugin: String,
    id: u64,
    asked: AskedFor,
}

/// What a plugin's save or open panel asks for.
enum AskedFor {
    /// Where to write a file, of these bytes.
    Save(Vec<u8>),
    /// A folder.
    Folder,
    /// A file.
    File,
}

impl std::fmt::Debug for AskedFor {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Save(bytes) => write!(formatter, "Save({} bytes)", bytes.len()),
            Self::Folder => formatter.write_str("Folder"),
            Self::File => formatter.write_str("File"),
        }
    }
}

/// A save's file that its thread wrote where the user chose, or failed to:
/// the plugin, the question's id, the path, and the error of a write that
/// failed.
#[derive(Debug)]
pub(super) struct Written {
    plugin: String,
    id: u64,
    path: std::path::PathBuf,
    error: Option<String>,
}

impl std::fmt::Debug for Save {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("Save")
            .field("window", &self.window)
            .field("plugin", &self.plugin)
            .field("id", &self.id)
            .field("asked", &self.asked)
            .finish()
    }
}

impl<B: Backend> App<B> {
    /// Shows `alert` as a sheet of `window`, or of none on its own, whose
    /// loop takes the focus from every window until its answer: kept until
    /// then, so that the focus's loss that it brings is a question's.
    pub(super) fn show_alert(
        &mut self,
        platform: &mut dyn Platform,
        window: Option<WindowId>,
        alert: &Alert,
    ) -> AlertId {
        let id = platform.show_alert(window, alert);
        if window.is_none() {
            self.lone_alerts.insert(id);
        }
        id
    }

    /// Takes `alert` back unanswered.
    pub(super) fn dismiss_alert(&mut self, platform: &mut dyn Platform, alert: AlertId) {
        self.lone_alerts.remove(&alert);
        platform.dismiss_alert(alert);
    }

    /// The answer to the question of `alert`: its `button`, from the first,
    /// whether the user asked that it be not asked again, and the text
    /// given. A program's read of the clipboard: its second button allows
    /// it.
    pub(super) fn alert_closed(
        &mut self,
        platform: &mut dyn Platform,
        alert: AlertId,
        (button, suppressed): (usize, bool),
        text: Option<&str>,
    ) {
        self.lone_alerts.remove(&alert);
        if let Some(ask) = self.theme_asks.remove(&alert) {
            self.theme_answered(platform, &ask, (button, suppressed));
        }
        if let Some(ask) = self.new_theme_asks.remove(&alert) {
            self.new_theme_answered(platform, ask, button, text);
        }
        if let Some(ask) = self.convert_asks.remove(&alert) {
            self.convert_theme_answered(platform, ask, button);
        }
        if let Some(ask) = self.rename_asks.remove(&alert) {
            self.rename_theme_answered(platform, ask, button, text);
        }
        if let Some(import) = self.import_asks.remove(&alert) {
            self.import_answered(platform, &import, button);
        }
        if self.claude_code_answered(platform, alert, button) {
            return;
        }
        if let Some(script) = self.script_asks.remove(&alert) {
            self.script_answered(platform, &script, button);
        }
        if let Some((asked, links)) = self.tools_ask.take() {
            if asked == alert {
                self.tools_answered(platform, links, button);
            } else {
                self.tools_ask = Some((asked, links));
            }
        }
        if let Some((pane, request)) = self.clipboard_asks.remove(&alert)
            && button == 1
            && let Some(pane) = self.workspace.pane(pane)
        {
            pane.reply_clipboard(request, &platform.clipboard_text().unwrap_or_default());
        }
        if let Some(window) = self.close_asks.remove(&alert)
            && button == 0
        {
            self.close(platform, window);
        }
        self.session_answered(platform, alert, button, text);
        if let Some((window, closing)) = self.part_asks.remove(&alert) {
            if button == 0 && self.part_in(window, closing) {
                // Confirmed while its program runs, it closes for good, as
                // the question said that closing ends the program; one that
                // ended meanwhile leaves a shell alone, kept as a close of
                // no question.
                if let Closing::Tab(tab) = closing
                    && self.part_program(closing).is_some()
                {
                    self.kept_closes.remove(&tab);
                }
                self.close_part(platform, window, closing);
            }
            // A close not made keeps nothing.
            if let Closing::Tab(tab) = closing {
                self.kept_closes.remove(&tab);
            }
        }
        // The capabilities granted to the plugin that activates, or refused.
        if let Some(asked) = self.consent_asks.remove(&alert) {
            self.consent_answered(platform, asked, button == 1);
        }
        // The button chosen, to the plugin that asked.
        if let Some((_, plugin, id)) = self.choice_asks.remove(&alert) {
            self.plugins.chosen(&plugin, id, u32::try_from(button).ok());
        }
        // The text given, to the plugin that asked, or none.
        if let Some((_, plugin, id)) = self.text_asks.remove(&alert) {
            let text = (button == 0).then(|| text.unwrap_or_default().to_owned());
            self.plugins.answer(&plugin, id, text);
        }
        self.note_answered(platform, alert, button, text);
        // The title given, or the window's own, for none.
        if let Some(window) = self.title_asks.remove(&alert)
            && button == 0
            && let Some(state) = self.windows.get_mut(&window)
        {
            state.user_title = text
                .map(str::trim)
                .filter(|title| !title.is_empty())
                .map(str::to_owned);
            self.show_title(platform, window);
        }
        if self.history_ask == Some(alert) {
            self.history_ask = None;
            if button == 0 {
                self.history.clear();
                self.forget_suggestions(platform);
            }
        }
        if self.quit_ask == Some(alert) {
            self.quit_ask = None;
            let system = std::mem::take(&mut self.system_quit);
            if button == 0 {
                self.quit(platform);
            } else if system {
                platform.refuse_quit();
            }
        }
        if let Some((_, asked)) = self.open_asks.remove(&alert) {
            self.answer_open(platform, asked, button, suppressed);
        }
        // Paste, as one line, or cancel, into every pane that the paste
        // went to and goes to still, as the broadcast takes them now: one
        // whose program hid its input as it asked, as a password's prompt,
        // and shows it now, as the prompt timed out, takes none of what the
        // pane with the keyboard hides.
        if let Some((panes, text)) = self.paste_asks.remove(&alert)
            && button < 2
        {
            let text = match button {
                0 => text,
                _ => paste::one_line(&text),
            };
            let now = panes
                .first()
                .map_or_else(Vec::new, |&first| self.workspace.broadcast_panes(first));
            for pane in panes.into_iter().filter(|pane| now.contains(pane)) {
                if let Some(shown) = self.workspace.pane(pane) {
                    shown.paste(&text);
                    self.workspace.typed(pane);
                }
            }
            if suppressed {
                self.stop_confirming_pastes();
            }
        }
    }

    /// Whether a question of the app's is open on `window`, or one of no
    /// window, as the question before quitting, whose loop takes the focus
    /// from every window, or a plugin's save panel, which takes the
    /// keyboard as a sheet of the window.
    pub(super) fn asks_on(&self, window: WindowId) -> bool {
        let pane = self.focused(window);
        let shown = self.windows.get(&window).map(|state| state.window);
        !self.lone_alerts.is_empty()
            || self.saves.values().any(|save| Some(save.window) == shown)
            || self.close_asks.values().any(|&asked| asked == window)
            || self.title_asks.values().any(|&asked| asked == window)
            || self.note_asks.values().any(|ask| ask.window == window)
            || self.asks_session_on(window)
            || self.part_asks.values().any(|(asked, _)| *asked == window)
            || self.text_asks.values().any(|(asked, ..)| *asked == window)
            || self
                .choice_asks
                .values()
                .any(|(asked, ..)| *asked == window)
            || self
                .open_asks
                .values()
                .any(|(asked, _)| *asked == Some(window))
            || self
                .clipboard_asks
                .values()
                .any(|(asked, _)| Some(*asked) == pane)
            || self
                .paste_asks
                .values()
                .any(|(asked, _)| pane.is_some_and(|pane| asked.contains(&pane)))
    }

    /// Asks the user, with an alert on its window, whether `pane`'s
    /// program can read the clipboard, as `request` asks: the default
    /// button refuses. A read that comes while the pane's ask is open gets
    /// no answer.
    pub(super) fn ask_clipboard_read(
        &mut self,
        platform: &mut dyn Platform,
        pane: PaneId,
        request: ClipboardRequest,
    ) {
        if self
            .clipboard_asks
            .values()
            .any(|(asking, _)| *asking == pane)
        {
            return;
        }
        let Some(window) = self.window_of(pane) else {
            return;
        };
        let alert = Alert {
            style: AlertStyle::Warning,
            message: self.texts.text("clipboard-read-message"),
            detail: self.texts.text("clipboard-read-detail"),
            buttons: vec![
                self.texts.text("clipboard-read-deny"),
                self.texts.text("clipboard-read-allow"),
            ],
            suppression: None,
            input: None,
        };
        let alert = self.show_alert(platform, Some(window), &alert);
        self.clipboard_asks.insert(alert, (pane, request));
    }

    /// Pastes `text` into `window`'s program as a paste of the clipboard
    /// does, and into the other panes that the window broadcasts the input
    /// to: each bracketed where its program asks, and asking first, once
    /// for all, where `confirm-paste` says so of one of them; nothing into
    /// a read-only pane, whose bell rings.
    pub(super) fn paste_into(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        text: String,
    ) {
        let Some(id) = self.focused(window) else {
            return;
        };
        // A read-only pane takes none, and rings its bell.
        if self.workspace.pane(id).is_none() || self.refuses_input(platform, id) {
            return;
        }
        let panes = self.workspace.broadcast_panes(id);
        let bracketed: Vec<bool> = panes
            .iter()
            .map(|&pane| {
                self.workspace
                    .pane(pane)
                    .and_then(Pane::input_modes)
                    .is_some_and(|modes| modes.bracketed_paste)
            })
            .collect();
        let confirm = if self.pastes_unconfirmed {
            ConfirmPaste::Never
        } else {
            self.config.clipboard.confirm_paste
        };
        match paste::decide_all(&text, &bracketed, confirm) {
            Some(texts) => {
                for (&pane, text) in panes.iter().zip(&texts) {
                    if let Some(shown) = self.workspace.pane(pane) {
                        shown.paste(text);
                        self.workspace.typed(pane);
                    }
                }
            }
            None => self.ask_paste(platform, panes, text),
        }
    }

    /// Asks the user to confirm a paste of `text` into `panes`, of which a
    /// program at least takes its line breaks as Return: an alert in the
    /// first pane's window, with the text's first lines as they would reach
    /// the program. A paste into a pane while one waits for its answer
    /// goes.
    pub(super) fn ask_paste(
        &mut self,
        platform: &mut dyn Platform,
        panes: Vec<PaneId>,
        text: String,
    ) {
        let Some(&pane) = panes.first() else {
            return;
        };
        if self
            .paste_asks
            .values()
            .any(|(asking, _)| panes.iter().any(|pane| asking.contains(pane)))
        {
            return;
        }
        let Some(window) = self.window_of(pane) else {
            return;
        };
        let lines = i64::try_from(paste::lines(&text)).unwrap_or(i64::MAX);
        let (most, width) = PREVIEW;
        let alert = Alert {
            style: AlertStyle::Warning,
            message: self
                .texts
                .text_with("paste-lines-message", &[("lines", Arg::Number(lines))]),
            detail: format!(
                "{}\n\n{}",
                self.texts.text("paste-lines-detail"),
                paste::preview(&text, most, width)
            ),
            buttons: vec![
                self.texts.text("paste-lines-paste"),
                self.texts.text("paste-lines-one-line"),
                self.texts.text("paste-lines-cancel"),
            ],
            suppression: Some(self.texts.text("paste-lines-dont-ask")),
            input: None,
        };
        let alert = self.show_alert(platform, Some(window), &alert);
        self.paste_asks.insert(alert, (panes, text));
    }

    /// Opens `target`, a URL or an absolute path, as a plugin asked, and as
    /// [`opening`] decides of what the platform tells it is: a URL or a
    /// file asks the user first, by default, showing it in full; a
    /// directory opens, and a program shows in the file manager, never
    /// running.
    pub(super) fn open_target(&mut self, platform: &mut dyn Platform, target: String) {
        self.open_target_at(platform, target, None);
    }

    /// Opens `target` as [`open_target`](Self::open_target) does, a file
    /// that opens at `place`, its line and column, in the config's editor,
    /// where it names one, once it resolves.
    pub(super) fn open_target_at(
        &mut self,
        platform: &mut dyn Platform,
        target: String,
        place: Option<Place>,
    ) {
        self.resolve_then(platform, target, Purpose::Open(place));
    }

    /// Shows `target`, a file or a folder, in the file manager, as a plugin
    /// asked, once it resolves: nothing opens, so that it asks nothing.
    pub(super) fn reveal_target(&mut self, platform: &mut dyn Platform, target: String) {
        self.resolve_then(platform, target, Purpose::Reveal);
    }

    /// Shows `target`, a file, a folder or a page's URL, in the system's
    /// preview, as a plugin asked, once it resolves: nothing opens, so that
    /// it asks nothing.
    pub(super) fn quick_look_target(&mut self, platform: &mut dyn Platform, target: String) {
        self.resolve_then(platform, target, Purpose::QuickLook);
    }

    /// Resolves `target`, then goes on with `purpose`: a path or a `file`
    /// URL on a thread of its own, whose answer comes as the main thread
    /// wakes, so that a file system that does not answer, as a network's
    /// volume, holds no main thread; any other URL here, of its text. The
    /// window that the commands run in now, or the focused one, is the
    /// question's, as neither may be by the time the answer comes.
    fn resolve_then(&mut self, platform: &mut dyn Platform, target: String, purpose: Purpose) {
        let window = self.acting.or_else(|| platform.focused_window());
        if purpose == Purpose::QuickLook {
            self.resolutions.no_preview();
        }
        if !reaches_files(&target) {
            let resolved = platform
                .resolve_target(&target)
                .map(|target| (target, None));
            return self.target_resolved(platform, (target, purpose, window), resolved);
        }
        let resolutions = &mut self.resolutions;
        let id = resolutions.next;
        resolutions.next += 1;
        if purpose == Purpose::QuickLook {
            resolutions.previewed = Some(id);
        }
        resolutions
            .pending
            .insert(id, (target.clone(), purpose, window));
        let (resolve, waker) = (platform.target_resolver(), platform.waker());
        let texts = (purpose == Purpose::QuickLook).then(|| platform.preview_texts());
        let sender = resolutions.sender.clone();
        let spawned = std::thread::Builder::new()
            .name("lokyr-targets".to_owned())
            .spawn(move || {
                let resolved = resolve(&target).map(|target| {
                    let text = texts.and_then(|texts| texts(&target));
                    (target, text)
                });
                if sender.send((id, resolved)).is_ok() {
                    waker.wake();
                }
            });
        // Of no thread, here, as before.
        if spawned.is_err()
            && let Some(pending) = self.resolutions.pending.remove(&id)
        {
            let resolved = platform
                .resolve_target(&pending.0)
                .map(|target| (target, None));
            self.target_resolved(platform, pending, resolved);
        }
    }

    /// Takes the targets that their threads resolved since, each going on
    /// with its purpose.
    pub(super) fn take_resolved(&mut self, platform: &mut dyn Platform) {
        while let Ok((id, resolved)) = self.resolutions.receiver.try_recv() {
            if let Some(pending) = self.resolutions.pending.remove(&id)
                && !self.resolutions.is_late(id, &pending.1)
            {
                self.target_resolved(platform, pending, resolved);
            }
        }
    }

    /// Goes on with `purpose` of `target`, as it resolved, `resolved`: an
    /// opening, as [`opening`] decides, its question on `window`, the
    /// answer to its question, or its show in the file manager or in the
    /// preview.
    fn target_resolved(
        &mut self,
        platform: &mut dyn Platform,
        (target, purpose, window): Pending,
        resolved: Resolved,
    ) {
        let (resolved, text) = match resolved {
            Ok(resolved) => resolved,
            Err(error) => {
                eprintln!("lokyr: {error}");
                return;
            }
        };
        let place = match purpose {
            Purpose::Open(place) => place,
            Purpose::Answered(chosen, place) => {
                let program = resolved.kind == TargetKind::Program
                    && self.editor_address(&resolved, place).is_none();
                let done = if program || chosen == Chosen::File(OpenFile::Reveal) {
                    platform.reveal(&resolved)
                } else {
                    self.open_resolved(platform, &resolved, place)
                };
                if let Err(error) = done {
                    eprintln!("lokyr: {error}");
                }
                return;
            }
            Purpose::Reveal => {
                if let Err(error) = platform.reveal(&resolved) {
                    eprintln!("lokyr: {error}");
                }
                return;
            }
            Purpose::QuickLook => {
                // The preview takes the keyboard of the window that asked:
                // of a target that took its time, it takes none of what the
                // user went to meanwhile.
                if let Some(window) = window.filter(|_| platform.focused_window() == window) {
                    match platform.quick_look(window, &resolved, text) {
                        // From another window's, which it leaves.
                        Ok(()) => {
                            if let Some(last) = self.quick_look.replace(window)
                                && last != window
                            {
                                self.tell_focus_lost(platform, last);
                            }
                        }
                        Err(error) => eprintln!("lokyr: {error}"),
                    }
                }
                return;
            }
        };
        // A file that opens in the config's editor at its line is a file
        // to edit, whatever its own application, as a terminal that claims
        // source files: nothing runs.
        let kind = if self.editor_address(&resolved, place).is_some() {
            TargetKind::File
        } else {
            resolved.kind
        };
        let done = match opening(kind, self.links()) {
            Opening::Ask => {
                self.ask_open(platform, (target, kind, place), window);
                return;
            }
            Opening::Reveal => platform.reveal(&resolved),
            Opening::Open => self.open_resolved(platform, &resolved, place),
        };
        if let Err(error) = done {
            eprintln!("lokyr: {error}");
        }
    }

    /// What links do: the config's `[links]`, or what the user chose where
    /// the config could not keep it.
    fn links(&self) -> (OpenUrl, OpenFile) {
        let (urls, files) = self.links_chosen;
        (
            urls.unwrap_or(self.config.links.urls),
            files.unwrap_or(self.config.links.files),
        )
    }

    /// Asks the user whether to open `target`, a URL or a file, of `kind`,
    /// on `window`, the one that asked for it, or, as it closed, the one
    /// that has the focus: a file can show in the file manager instead.
    fn ask_open(
        &mut self,
        platform: &mut dyn Platform,
        (target, kind, place): Asked,
        window: Option<WindowId>,
    ) {
        let file = kind == TargetKind::File;
        let (message, dont_ask) = if file {
            ("open-file-message", "open-file-dont-ask")
        } else {
            ("open-url-message", "open-url-dont-ask")
        };
        let mut buttons = vec![self.texts.text("open-open")];
        if file {
            buttons.push(self.texts.text("open-reveal"));
        }
        buttons.push(self.texts.text("open-cancel"));
        let alert = Alert {
            style: AlertStyle::Informational,
            message: self.texts.text(message),
            detail: shown(&target),
            buttons,
            suppression: Some(self.texts.text(dont_ask)),
            input: None,
        };
        let window = window
            .filter(|window| self.windows.contains_key(window))
            .or_else(|| platform.focused_window());
        let alert = self.show_alert(platform, window, &alert);
        self.open_asks
            .insert(alert, (window, (target, kind, place)));
    }

    /// The user answered the question before opening `target`, of `kind`,
    /// with `button`, its checkbox ticked when `suppressed`: it opens, or
    /// shows in the file manager, and, ticked, the config keeps the answer.
    /// What the target is is asked again, as the question's time can have
    /// changed it: one that became a program shows in the file manager,
    /// whatever the answer.
    fn answer_open(
        &mut self,
        platform: &mut dyn Platform,
        (target, kind, place): Asked,
        button: usize,
        suppressed: bool,
    ) {
        let chosen = match (kind, button) {
            (TargetKind::File, 0) => Chosen::File(OpenFile::Open),
            (TargetKind::File, 1) => Chosen::File(OpenFile::Reveal),
            (_, 0) => Chosen::Url(OpenUrl::Open),
            _ => return,
        };
        if suppressed {
            self.remember_opening(chosen);
        }
        self.resolve_then(platform, target, Purpose::Answered(chosen, place));
    }

    /// Opens `resolved`: a file of a `place` in the config's editor, of its
    /// address, where it names one, and as the system opens it where it
    /// names none or the editor does not open, as one not installed; the
    /// rest as the system opens it.
    pub(super) fn open_resolved(
        &mut self,
        platform: &mut dyn Platform,
        resolved: &Target,
        place: Option<Place>,
    ) -> Result<(), lokyr_platform_core::Error> {
        if let Some(address) = self.editor_address(resolved, place) {
            let editor = Target {
                kind: TargetKind::Url,
                location: address,
            };
            match platform.open(&editor) {
                Ok(()) => return Ok(()),
                Err(error) => eprintln!("lokyr: the editor did not open: {error}"),
            }
        }
        // A file that would run shows in the Finder, never running.
        if resolved.kind == TargetKind::Program {
            return platform.reveal(resolved);
        }
        platform.open(resolved)
    }

    /// The config's editor's address of `resolved` at `place`: of a file
    /// that is no folder, whether its own application would open it or run
    /// it, as a terminal that claims source files, or a script, which the
    /// editor shows as text; none of no place, or of the system's editor.
    fn editor_address(&self, resolved: &Target, place: Option<Place>) -> Option<String> {
        let (line, column) = place?;
        let file = matches!(resolved.kind, TargetKind::File | TargetKind::Program)
            && !std::path::Path::new(&resolved.location).is_dir();
        if !file {
            return None;
        }
        self.config
            .links
            .editor
            .url(&resolved.location, line, column)
    }

    /// Keeps `chosen`, what links do, as the user answered without wanting
    /// to be asked again: the config file takes it, or, if it cannot, it
    /// lasts until the app quits.
    fn remember_opening(&mut self, chosen: Chosen) {
        let (key, value) = match chosen {
            Chosen::Url(urls) => {
                self.config.links.urls = urls;
                ("urls", "open")
            }
            Chosen::File(files) => {
                self.config.links.files = files;
                (
                    "files",
                    if files == OpenFile::Reveal {
                        "reveal"
                    } else {
                        "open"
                    },
                )
            }
        };
        let written = match &self.config_file {
            Some(file) => config::set_string(&file.path, "links", key, value)
                .map_err(|error| error.to_string()),
            None => Err("there is no config file, without a home directory".to_owned()),
        };
        if let Err(error) = written {
            eprintln!("lokyr: {error}");
            eprintln!("lokyr: links {key} {value} until Lokyr quits");
            match chosen {
                Chosen::Url(urls) => self.links_chosen.0 = Some(urls),
                Chosen::File(files) => self.links_chosen.1 = Some(files),
            }
        }
    }

    /// Asks the user for a title of `window`, which takes the place of its
    /// program's and of its own, in a field that holds the one that the
    /// user gave before; an empty one gives the window's own back. A window
    /// that waits for the answer asks nothing more.
    pub(super) fn ask_title(&mut self, platform: &mut dyn Platform, window: WindowId) {
        if self.title_asks.values().any(|&asked| asked == window) {
            return;
        }
        let Some(state) = self.windows.get(&window) else {
            return;
        };
        let alert = Alert {
            style: AlertStyle::Informational,
            message: self.texts.text("set-title-message"),
            detail: self.texts.text("set-title-detail"),
            buttons: vec![
                self.texts.text("set-title-set"),
                self.texts.text("set-title-cancel"),
            ],
            suppression: None,
            input: Some(state.user_title.clone().unwrap_or_default()),
        };
        let asked = self.show_alert(platform, Some(window), &alert);
        self.title_asks.insert(asked, window);
    }

    /// Closes `window`, once the user confirms it while a program other
    /// than a shell runs in it, which closing ends; a window that waits for
    /// the answer asks nothing more.
    pub(super) fn ask_close(&mut self, platform: &mut dyn Platform, window: WindowId) {
        if self.close_asks.values().any(|&asked| asked == window) {
            return;
        }
        let Some(state) = self.windows.get(&window) else {
            return;
        };
        let running = self
            .workspace
            .panes_of(state.window)
            .into_iter()
            .find_map(|pane| self.workspace.pane(pane).and_then(Pane::running));
        let Some(program) = running else {
            self.close(platform, window);
            return;
        };
        let program = self.program_name(program);
        let alert = Alert {
            style: AlertStyle::Warning,
            message: self.texts.text("close-running-message"),
            detail: self
                .texts
                .text_with("close-running-detail", &[("program", Arg::Text(&program))]),
            buttons: vec![
                self.texts.text("close-running-close"),
                self.texts.text("close-running-cancel"),
            ],
            suppression: None,
            input: None,
        };
        let alert = self.show_alert(platform, Some(window), &alert);
        self.close_asks.insert(alert, window);
    }

    /// Closes `closing`, a tab or a pane that a plugin closes, once the
    /// user confirms it while a program other than a shell runs there,
    /// which closing ends, as for a window, and as the window's close
    /// asks, of the window's last; one that waits for the answer asks
    /// nothing more.
    pub(super) fn ask_close_part(&mut self, platform: &mut dyn Platform, closing: Closing) {
        if self.part_asks.values().any(|(_, asked)| *asked == closing) {
            return;
        }
        // The settings tab, of no program, closes at once, as a tab of its
        // window.
        if let Closing::Tab(tab) = closing
            && let Some((settings, shown)) = self.workspace.settings_tab()
            && settings == tab
        {
            let window = self
                .windows
                .iter()
                .find(|(_, state)| state.window == shown)
                .map(|(&window, _)| window);
            if let Some(window) = window {
                self.close_part(platform, window, closing);
            }
            return;
        }
        let panes = self.part_panes(closing);
        let Some(window) = panes.first().and_then(|&pane| self.window_of(pane)) else {
            return;
        };
        // The window's last tab or pane closes the window, which asks as
        // the window's close does.
        let last = self
            .windows
            .get(&window)
            .is_some_and(|state| self.workspace.panes_of(state.window).len() <= panes.len());
        if last {
            if let Closing::Tab(tab) = closing {
                self.kept_closes.remove(&tab);
            }
            self.ask_close(platform, window);
            return;
        }
        let Some(program) = self.part_program(closing) else {
            self.close_part(platform, window, closing);
            return;
        };
        let program = self.program_name(program);
        let (message, detail) = match closing {
            Closing::Tab(_) => ("close-tab-running-message", "close-tab-running-detail"),
            Closing::Pane(_) => ("close-pane-running-message", "close-pane-running-detail"),
        };
        let alert = Alert {
            style: AlertStyle::Warning,
            message: self.texts.text(message),
            detail: self
                .texts
                .text_with(detail, &[("program", Arg::Text(&program))]),
            buttons: vec![
                self.texts.text("close-running-close"),
                self.texts.text("close-running-cancel"),
            ],
            suppression: None,
            input: None,
        };
        let alert = self.show_alert(platform, Some(window), &alert);
        self.part_asks.insert(alert, (window, closing));
    }

    /// The panes of `closing`, a tab's or a pane alone.
    fn part_panes(&self, closing: Closing) -> Vec<PaneId> {
        match closing {
            Closing::Tab(tab) => self
                .workspace
                .tab(tab)
                .map_or_default(lokyr_kernel::workspace::Tab::panes),
            Closing::Pane(pane) => vec![pane],
        }
    }

    /// The program other than a shell that runs in one of `closing`'s
    /// panes, which closing it ends; none of a shell alone. Of tmux's
    /// panes, as tmux tells it.
    fn part_program(&self, closing: Closing) -> Option<String> {
        self.part_panes(closing)
            .into_iter()
            .find_map(|pane| self.workspace.running(pane))
    }

    /// Whether `closing`, a tab or a pane, is still open in `window`, as
    /// its question asked of it: a program that ends by itself closes its
    /// own, and a plugin moves one to another window.
    fn part_in(&self, window: WindowId, closing: Closing) -> bool {
        let pane = match closing {
            Closing::Pane(pane) => Some(pane),
            Closing::Tab(tab) => self
                .workspace
                .tab(tab)
                .and_then(|tab| tab.layout().panes().first().copied()),
        };
        pane.and_then(|pane| self.window_of(pane)) == Some(window)
    }

    /// Withdraws the questions of the close of a tab or a pane that is no
    /// longer in its window, which its answer would close nothing of.
    pub(super) fn drop_gone_part_asks(&mut self, platform: &mut dyn Platform) {
        let gone: Vec<AlertId> = self
            .part_asks
            .iter()
            .filter(|(_, (window, closing))| !self.part_in(*window, *closing))
            .map(|(&alert, _)| alert)
            .collect();
        for alert in gone {
            if let Some((_, Closing::Tab(tab))) = self.part_asks.remove(&alert) {
                self.kept_closes.remove(&tab);
            }
            self.dismiss_alert(platform, alert);
        }
    }

    /// Closes `closing`, of `window`'s: a tab, the window with its last; a
    /// pane, as the app closes one.
    pub(super) fn close_part(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        closing: Closing,
    ) {
        match closing {
            Closing::Pane(pane) => self.close_pane(platform, window, pane),
            Closing::Tab(tab) => {
                // What a close keeps goes with it, whichever way it closes.
                let keep = self.kept_closes.remove(&tab);
                let Some(shown) = self.windows.get(&window).map(|state| state.window) else {
                    return;
                };
                if self
                    .workspace
                    .window(shown)
                    .is_none_or(|shown| shown.tabs().len() <= 1)
                {
                    self.close(platform, window);
                    return;
                }
                // Of tmux's, tmux kills its window, which goes as tmux
                // tells it, kept for none.
                if self.workspace.tmux_close_tab(tab) == workspace::Routed::Tmux {
                    return;
                }
                // Kept for its seconds, its panes' wakes kept, to give back.
                match keep {
                    Some(keep) => {
                        let until = Instant::now() + Duration::from_secs(u64::from(keep));
                        self.workspace.close_tab_kept(tab, until);
                        self.arm_closed_timer(platform);
                    }
                    None => {
                        let panes = self
                            .workspace
                            .tab(tab)
                            .map_or_default(lokyr_kernel::workspace::Tab::panes);
                        self.forget_panes(&panes);
                        self.workspace.close_tab(tab);
                    }
                }
                self.keyboard_moved(platform, window);
                self.show_title(platform, window);
                platform.request_frame(window);
            }
        }
    }

    /// The message and the detail of `plugin`'s question, of its catalogs
    /// in the language shown, of no character that hides the text around
    /// it and bounded as a notice's, the detail naming the plugin unless it
    /// holds `config`, as Lokyr's own plugins do, of `settings`: an alert of
    /// a plugin's reads as the plugin's, not the app's.
    pub(super) fn question_texts(
        &self,
        plugin: &str,
        settings: bool,
        (message, detail): (&str, &str),
    ) -> (String, String) {
        use lokyr_kernel::plugins::text::cleaned;
        let language = self.texts.language();
        let message = cleaned(
            &self.plugins.text_of(plugin, language, message),
            host::LONGEST_QUESTION,
            false,
        );
        let mut detail = cleaned(
            &self.plugins.text_of(plugin, language, detail),
            host::LONGEST_NOTICE,
            true,
        );
        if !settings {
            let asked = self
                .texts
                .text_with("ask-plugin", &[("plugin", Arg::Text(plugin))]);
            if !detail.trim().is_empty() {
                detail.push_str("\n\n");
            }
            detail.push_str(&asked);
        }
        (message, detail)
    }

    /// Asks the user for a text, of `alert`, for `plugin`'s question `id`,
    /// on the platform's window that shows `window`, or on the focused
    /// one, or, of the settings' window in front, which shows no plugin's
    /// question, on the terminals' window that had the focus last: without
    /// a window, the answer is none.
    pub(super) fn ask_text(
        &mut self,
        platform: &mut dyn Platform,
        (plugin, id): (String, u64),
        window: Option<workspace::WindowId>,
        alert: &Alert,
    ) {
        let shown = match window {
            Some(window) => self
                .windows
                .iter()
                .find(|(_, state)| state.window == window)
                .map(|(&shown, _)| shown),
            None => platform
                .focused_window()
                .filter(|focused| self.windows.contains_key(focused))
                .filter(|&focused| !self.shows_settings(focused))
                .or(self.front),
        };
        let Some(shown) = shown.filter(|&shown| !self.shows_settings(shown)) else {
            self.plugins.answer(&plugin, id, None);
            return;
        };
        let asked = self.show_alert(platform, Some(shown), alert);
        self.text_asks.insert(asked, (shown, plugin, id));
    }

    /// Shows `plugin`'s question of buttons `id`, `alert`, on the platform's
    /// window that shows `window`, or on the focused one, the settings
    /// window too where `settings` lets it, or the front one: without one,
    /// the question has no answer.
    pub(super) fn ask_choice(
        &mut self,
        platform: &mut dyn Platform,
        (plugin, id): (String, u64),
        (window, settings): (Option<workspace::WindowId>, bool),
        alert: &Alert,
    ) {
        let shown = match window {
            Some(window) => self
                .windows
                .iter()
                .find(|(_, state)| state.window == window)
                .map(|(&shown, _)| shown),
            None => platform
                .focused_window()
                .filter(|focused| self.windows.contains_key(focused))
                .filter(|&focused| settings || !self.shows_settings(focused))
                .or(self.front),
        };
        let Some(shown) = shown.filter(|&shown| settings || !self.shows_settings(shown)) else {
            self.plugins.chosen(&plugin, id, None);
            return;
        };
        let asked = self.show_alert(platform, Some(shown), alert);
        self.choice_asks.insert(asked, (shown, plugin, id));
    }

    /// Shows the save panel of `plugin`'s save `id` on the platform's window
    /// that shows `window`, of `name` suggested: without one, the save ends
    /// of none, as a panel that the user cancelled.
    pub(super) fn ask_save(
        &mut self,
        platform: &mut dyn Platform,
        (plugin, id): (String, u64),
        window: workspace::WindowId,
        name: &str,
        bytes: Vec<u8>,
    ) {
        let shown = self
            .windows
            .iter()
            .find(|(_, state)| state.window == window)
            .map(|(&shown, _)| shown)
            .filter(|&shown| !self.shows_settings(shown));
        let Some(shown) = shown else {
            self.plugins.saved(&plugin, id, None, None);
            return;
        };
        // A window shows one panel at a time, though two plugins' threads
        // asked for one each in a turn.
        if self.saves.values().any(|save| save.window == window) {
            let error = lokyr_kernel::plugins::SAVING.to_owned();
            self.plugins.saved(&plugin, id, None, Some(error));
            return;
        }
        let message = self
            .texts
            .text_with("save-panel-message", &[("name", Arg::Text(&plugin))]);
        let panel = platform.show_save_panel(shown, name, &message);
        self.saves.insert(
            panel,
            Save {
                window,
                plugin,
                id,
                asked: AskedFor::Save(bytes),
            },
        );
    }

    /// Shows the open panel of `plugin`'s choice `id`, of a folder, or of a
    /// file of the extensions `files` where given, on the platform's window
    /// that shows `window`, the settings' one too, as the host let it, of
    /// the folder `start` shown first, or the nearest of its parents that is
    /// there: without one, the choice ends of none, as a panel that the user
    /// cancelled.
    pub(super) fn ask_panel(
        &mut self,
        platform: &mut dyn Platform,
        (plugin, id): (String, u64),
        window: workspace::WindowId,
        (start, files): (Option<&str>, Option<&[String]>),
    ) {
        let shown = self
            .windows
            .iter()
            .find(|(_, state)| state.window == window)
            .map(|(&shown, _)| shown);
        let chosen = |plugins: &mut lokyr_kernel::plugins::Plugins, error| match files {
            Some(_) => plugins.file_chosen(&plugin, id, None, error),
            None => plugins.folder_chosen(&plugin, id, None, error),
        };
        let Some(shown) = shown else {
            chosen(&mut self.plugins, None);
            return;
        };
        // A window shows one panel at a time, though two plugins' threads
        // asked for one each in a turn.
        if self.saves.values().any(|save| save.window == window) {
            let error = lokyr_kernel::plugins::SAVING.to_owned();
            chosen(&mut self.plugins, Some(error));
            return;
        }
        // The settings' window is Lokyr's own, whose panel needs no name.
        let (own, named) = match files {
            Some(_) => ("file-panel-message-settings", "file-panel-message"),
            None => ("folder-panel-message-settings", "folder-panel-message"),
        };
        let message = if self.shows_settings(shown) {
            self.texts.text(own)
        } else {
            self.texts.text_with(named, &[("name", Arg::Text(&plugin))])
        };
        // The system's mounts as it tells them without asking any.
        let volumes = lokyr_pty::Volumes::now();
        let start = start.and_then(|start| first_folder(start, |path| volumes.may_wait(path)));
        let (panel, asked) = match files {
            Some(files) => (
                platform.show_file_panel(shown, start.as_deref(), files, &message),
                AskedFor::File,
            ),
            None => (
                platform.show_folder_panel(shown, start.as_deref(), &message),
                AskedFor::Folder,
            ),
        };
        self.saves.insert(
            panel,
            Save {
                window,
                plugin,
                id,
                asked,
            },
        );
    }

    /// Writes the file of the save whose panel `panel` closed where the
    /// user chose, `path`, whole, on a thread of its own, marked as come
    /// from elsewhere, as a plugin chose its bytes and its type, so that
    /// the system asks before it opens as a program; its end comes back as
    /// [`App::take_written`] takes it. Of none, its plugin hears that the
    /// user cancelled.
    pub(super) fn save_panel_closed(
        &mut self,
        platform: &mut dyn Platform,
        panel: SavePanelId,
        path: Option<std::path::PathBuf>,
    ) {
        let Some(save) = self.saves.remove(&panel) else {
            return;
        };
        // A folder's or a file's choice tells its path alone.
        let text =
            |path: Option<std::path::PathBuf>| path.map(|path| path.to_string_lossy().into_owned());
        let bytes = match save.asked {
            AskedFor::Save(bytes) => bytes,
            AskedFor::Folder => {
                self.plugins
                    .folder_chosen(&save.plugin, save.id, text(path), None);
                return;
            }
            AskedFor::File => {
                self.plugins
                    .file_chosen(&save.plugin, save.id, text(path), None);
                return;
            }
        };
        let Some(path) = path else {
            self.plugins.saved(&save.plugin, save.id, None, None);
            return;
        };
        let (written, waker, quarantine) = (
            std::sync::Arc::clone(&self.written),
            platform.waker(),
            platform.quarantine(),
        );
        std::thread::spawn(move || {
            let error = lokyr_pkg_model::write_whole_marked(&path, &bytes, quarantine)
                .err()
                .map(|error| error.to_string());
            written
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner)
                .push(Written {
                    plugin: save.plugin,
                    id: save.id,
                    path,
                    error,
                });
            waker.wake();
        });
    }

    /// Tells each plugin the end of its saves that their threads wrote: the
    /// path, or the error of a write that failed, which the user hears in a
    /// notice too, as the plugin may tell nothing of it.
    pub(super) fn take_written(&mut self, platform: &mut dyn Platform) {
        let written = std::mem::take(
            &mut *self
                .written
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
        );
        for written in written {
            match written.error {
                None => {
                    let path = written.path.to_string_lossy().into_owned();
                    self.plugins
                        .saved(&written.plugin, written.id, Some(path), None);
                }
                Some(error) => {
                    let shown = written.path.display().to_string();
                    let told = self.texts.text_with(
                        "save-failed",
                        &[("path", Arg::Text(&shown)), ("error", Arg::Text(&error))],
                    );
                    self.report(platform, Diagnostic::new(Code::Failed, told, About::Other));
                    let error = format!("{shown} cannot be written: {error}");
                    self.plugins
                        .saved(&written.plugin, written.id, None, Some(error));
                }
            }
        }
    }

    /// Quits, once the user confirms it while programs other than shells
    /// run, which quitting ends: the system's request, when `system`, waits
    /// for the answer, and gives up when the user cancels. A question that
    /// waits for its answer takes the request too. A gateway's tmux is no
    /// such program, as the quit detaches it and its session runs on.
    pub(super) fn ask_quit(&mut self, platform: &mut dyn Platform, system: bool) {
        self.system_quit |= system;
        if self.quit_ask.is_some() {
            return;
        }
        let mut programs = Vec::new();
        let mut windows = 0;
        for state in self.windows.values() {
            let mut running = false;
            for pane in self.workspace.panes_of(state.window) {
                let ends = self
                    .workspace
                    .pane(pane)
                    .filter(|pane| pane.gateway().is_none())
                    .and_then(Pane::running);
                if let Some(program) = ends {
                    running = true;
                    let program = self.program_name(program);
                    if !programs.contains(&program) {
                        programs.push(program);
                    }
                }
            }
            windows += i64::from(running);
        }
        if windows == 0 {
            self.system_quit = false;
            self.quit(platform);
            return;
        }
        let programs = programs.join(", ");
        let alert = Alert {
            style: AlertStyle::Warning,
            message: self.texts.text("quit-running-message"),
            detail: self.texts.text_with(
                "quit-running-detail",
                &[
                    ("windows", Arg::Number(windows)),
                    ("programs", Arg::Text(&programs)),
                ],
            ),
            buttons: vec![
                self.texts.text("quit-running-quit"),
                self.texts.text("quit-running-cancel"),
            ],
            suppression: None,
            input: None,
        };
        self.quit_ask = Some(self.show_alert(platform, None, &alert));
    }

    /// The name of a program that runs, or "a program" for one whose name
    /// could not be read.
    pub(super) fn program_name(&self, program: String) -> String {
        if program.is_empty() {
            self.texts.text("program-unknown")
        } else {
            program
        }
    }

    /// Pastes no longer ask, as the user said with the question's
    /// checkbox: the config file takes `confirm-paste = "never"`, or, if it
    /// cannot, as the log tells, the app keeps it until it quits.
    fn stop_confirming_pastes(&mut self) {
        self.config.clipboard.confirm_paste = ConfirmPaste::Never;
        let written = match &self.config_file {
            Some(file) => config::set_string(&file.path, "clipboard", "confirm-paste", "never")
                .map_err(|error| error.to_string()),
            None => Err("there is no config file, without a home directory".to_owned()),
        };
        if let Err(error) = written {
            eprintln!("lokyr: {error}");
            eprintln!("lokyr: pastes are not confirmed until Lokyr quits");
            self.pastes_unconfirmed = true;
        }
    }
}

/// `target` as a question shows it: each character that shows nothing,
/// or that turns the text's direction, as `\u{202E}`, so that the target
/// reads as it is.
pub(super) fn shown(target: &str) -> String {
    let mut shown = String::with_capacity(target.len());
    for c in target.chars() {
        if invisible(c) {
            shown.push_str(&format!("\\u{{{:X}}}", u32::from(c)));
        } else {
            shown.push(c);
        }
    }
    shown
}

/// Whether `c` shows nothing, or turns the text's direction: the controls,
/// the separators of lines and paragraphs, and Unicode's characters that
/// are ignorable by default, as the bidirectional overrides and isolates,
/// the zero-width ones, the variation selectors and the tags.
pub(super) fn invisible(c: char) -> bool {
    c.is_control()
        || matches!(
            u32::from(c),
            0xAD | 0x34F
                | 0x61C
                | 0x115F..=0x1160
                | 0x17B4..=0x17B5
                | 0x180B..=0x180F
                | 0x200B..=0x200F
                | 0x2028..=0x202E
                | 0x2060..=0x206F
                | 0x3164
                | 0xFE00..=0xFE0F
                | 0xFEFF
                | 0xFFA0
                | 0xFFF9..=0xFFFB
                | 0x1BCA0..=0x1BCA3
                | 0x1D173..=0x1D17A
                | 0xE0000..=0xE0FFF
        )
}

/// What the user chose that links do, as the config writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Chosen {
    /// What a URL does.
    Url(OpenUrl),
    /// What a file does.
    File(OpenFile),
}

/// What the app does with a target that a plugin opens.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Opening {
    /// Opens it with the system's handler.
    Open,
    /// Shows it in the file manager, selected.
    Reveal,
    /// Asks the user first, whose answer opens it or shows it.
    Ask,
}

/// What the app does with a target of `kind`, as the platform tells it:
/// a program shows in the file manager, and never runs, whatever `urls`
/// and `files` say; a directory opens; a URL and a file do as they say,
/// asking first by default.
pub(super) fn opening(kind: TargetKind, (urls, files): (OpenUrl, OpenFile)) -> Opening {
    match (kind, urls, files) {
        (TargetKind::Program, ..) | (TargetKind::File, _, OpenFile::Reveal) => Opening::Reveal,
        (TargetKind::Url, OpenUrl::Ask, _) | (TargetKind::File, _, OpenFile::Ask) => Opening::Ask,
        (TargetKind::Directory, ..)
        | (TargetKind::Url, OpenUrl::Open, _)
        | (TargetKind::File, _, OpenFile::Open) => Opening::Open,
    }
}
