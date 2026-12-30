//! The application: its windows, each with the pane of its program, what
//! they draw, its main menu, and its config, which it reads again when the
//! file changes.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use lokyr_kernel::commands::{Args, Category, Code, Command, Error, Kind, Param, Registry, Value};
use lokyr_kernel::config::{
    self, AppConfig, AppearanceMode, ClipboardRead, CloseOnExit, Config, ConfirmPaste,
    NewDirectory, OpenFile, OpenUrl, StartDirectory, Term,
};
use lokyr_kernel::diagnostics::{About, Diagnostic, Diagnostics};
use lokyr_kernel::keymap::{self, Binding, Context, Invocation, Keymap, When};
use lokyr_kernel::l10n::{self, Arg, Texts};
use lokyr_kernel::plugins::{self, Plugins, Request, WorkspaceEvent, host};
use lokyr_kernel::state;
use lokyr_kernel::themes;
#[cfg(test)]
use lokyr_kernel::workspace::RESIZE_PACE;
#[cfg(test)]
use lokyr_kernel::workspace::TOLD_PACE;
use lokyr_kernel::workspace::{
    self, Environment, Event, Exited, Grid, Pane, PaneId, Settings, TITLE_DASH, Workspace,
    directory_name, place_label,
};
use lokyr_pkg_model::identity::Identity;
use lokyr_platform_core::Layer;
use lokyr_platform_core::{
    AboutLine, AboutPanel, Alert, AlertId, AlertStyle, AppEvent, Appearance, DoubleTaps, GlobalKey,
    Handler, Platform, SavePanelId, ScreenPoint, Size, TimerId, WindowAttributes, WindowEvent,
    WindowId, WindowSize,
};
use lokyr_pty::Program;
use lokyr_render_core::{Renderer, Surface as _};
use lokyr_text_core::FontConfig;
use lokyr_ui_core::paint::Pictures;
use lokyr_ui_core::pane::TextLook;
use lokyr_ui_core::theme::{self as ui_theme, Theme};
use lokyr_vt_core::page::Budget;
use lokyr_vt_core::terminal::{self as vt, ClipboardRequest, Scroll};

use crate::drawing::{self, Backend, Drawing};
use crate::environment;
use crate::icon::Icons;
use crate::latency::{self, LatencyBench};
use crate::output_bench::{self, OutputBench};
use crate::performance::{self, Performance};
use crate::quick;
use crate::size_label;

use crate::watch::Watcher;
use crate::window::{Surfaces, Window};

mod access;
mod automation;
pub(crate) use access::TreeCursor;
mod agents;
pub(crate) mod annotations;
mod asks;
mod broadcast;
pub(crate) mod chrome;
mod claude_code;
mod consent;
pub(crate) mod dividers;
mod drag_out;
pub(crate) mod drops;
mod floating;
mod folders;
pub(crate) mod frame;
mod gateway;
mod held_views;
mod history;
pub(crate) mod images;
pub(crate) mod inline_images;
mod input;
mod installed;
mod installs;
mod menus;
pub(crate) mod notice_card;
mod notices;
mod opens;
mod packages;
pub(crate) mod pane_motion;
mod panels;
mod pickers;
mod read_only;
mod restore;
pub(crate) mod scrollbars;
mod sessions;
mod settings_tab;
mod spawn;
mod ssh;
pub(crate) mod suggestions;
mod surfaces;
mod tab_drag;
pub(crate) mod taildrop;
#[cfg(test)]
mod tests;
mod theme_catalog;
mod theme_copies;
mod theme_imports;
mod theme_renames;
mod tools;
pub(crate) mod trail;
mod triggers;
mod wallpaper;

use input::{show_selection, shown_number};

/// The command that quits.
const QUIT: &str = "app.quit";

/// The folder of the plugins' temporary files, in the state's folder.
const TEMPORARY_FOLDER: &str = "temporary";

/// The command that opens the config file in the text editor, made first
/// when it is not there.
const SETTINGS: &str = "app.settings";

/// The command that opens the settings in a window of their own, of their
/// pages, or brings the one open forward.
const SETTINGS_TAB: &str = "app.settings-window";

/// The command that opens the themes' folder beside the config file in
/// the file manager, made first when it is not there.
const OPEN_THEMES: &str = "app.open-themes-folder";
/// A new theme of a whole copy of an existing one, the one in force or the
/// one that its argument `theme` names; or, of its argument `variant`,
/// `light` or `dark`, a new theme of Lokyr's own values of that appearance.
const NEW_THEME: &str = "app.new-theme";
/// Themes imported, of the files that the open panel chooses.
const IMPORT_THEMES: &str = "app.import-themes";

/// The command that opens the About panel: the app's version and build,
/// its copyright and its credits.
const ABOUT: &str = "app.about";

/// The command that checks for a newer version of the app, where it can
/// update itself.
const CHECK_UPDATES: &str = "app.check-for-updates";

/// The command that opens a new issue of the repository in the browser.
const REPORT_ISSUE: &str = "app.report-issue";

/// The quick tips' command that shows a tip at once, which the help's menu
/// holds, before Report an Issue.
const SHOW_TIP: &str = "quick-tips.show";

/// The tabs' command that closes the tab shown, ⌘W, which closes the
/// settings' window of their own, of their one tab.
const CLOSE_TAB: &str = "tabs.close";

/// The plugin manager's command that opens the settings tab at its page,
/// which the app's menu holds right after the config's item.
const PLUGINS: &str = "plugin-manager.open";

/// The repository, whose issues take the reports of problems.
const REPOSITORY: &str = "https://github.com/sephiroth74/lokyr";

/// The project's site, which the About panel links.
const SITE: &str = "https://lokyr.dev";

/// The command that shows the performance's panel over the windows, or
/// hides it.
const PERFORMANCE: &str = "app.performance";

/// The command that turns Secure Keyboard Entry on for good, until the app
/// quits, or back to its own way, on at a password's prompt.
const SECURE_INPUT: &str = "app.secure-keyboard-entry";

/// The command that asks the system to make Lokyr its default terminal,
/// which its item, ticked and dimmed while it is, shows.
const DEFAULT_TERMINAL: &str = "app.make-default-terminal";

/// The command that links the command line tools, `lokyr` and `sleip`,
/// into a folder of the shells' `PATH`.
const INSTALL_TOOLS: &str = "app.install-command-line-tools";

/// Adds the hooks by which Claude Code tells an agent's state to its
/// settings, of the user's yes for each.
const INSTALL_CLAUDE_CODE: &str = "app.install-claude-code-integration";

/// What stands before the title of the window whose keys Secure Keyboard
/// Entry keeps from other apps.
const SECURE_MARK: &str = "🔒 ";

/// The command that opens a window.
const NEW_WINDOW: &str = "window.new";

/// The command that closes the focused window.
const CLOSE_WINDOW: &str = "window.close";

/// The command that asks for a title of the user's for the focused window.
const SET_TITLE: &str = "window.set-title";

/// Brings forward the window whose number is its `index`, from 1.
const GOTO_WINDOW: &str = "window.goto";

/// Brings forward the next pane whose AI agent waits for the user, or, of
/// none, is done, or, of none, works, in every window.
const NEXT_AGENT: &str = "window.next-agent";
/// The command that brings forward the next window.
const NEXT_WINDOW: &str = "window.next";
/// The command that brings forward the previous window.
const PREVIOUS_WINDOW: &str = "window.previous";

/// The command that keeps the window above the other applications'
/// windows, or puts it back among them, which the Window menu's item ticks.
const FLOAT_ON_TOP: &str = "window.toggle-float-on-top";

/// The command that makes a session of no name, switches to it and opens
/// its first window.
const NEW_SESSION: &str = "window.new-session";
/// The command that switches to the session used before the active one.
const LAST_SESSION: &str = "window.switch-to-last-session";
/// The command that asks for the active session's name.
const RENAME_SESSION: &str = "window.rename-session";
/// The command that closes the active session's windows, once the user
/// confirms it while a program runs in one of them.
const CLOSE_SESSION: &str = "window.close-session";
/// The command that switches to the session of its `name`, for keys of the
/// user's own.
const SWITCH_SESSION: &str = "window.switch-session";
/// The command that saves the active session as a layout, of a name that
/// it asks for.
const SAVE_LAYOUT: &str = "window.save-layout";
/// The command that opens the layout of its `name` as a new session.
const OPEN_LAYOUT: &str = "window.open-layout";
/// The sessions' commands, which the Window menu's Sessions shows.
const SESSIONS: [&str; 5] = [
    NEW_SESSION,
    LAST_SESSION,
    RENAME_SESSION,
    SAVE_LAYOUT,
    CLOSE_SESSION,
];

/// The command that sends the window's typed input to the pane with its
/// keyboard alone.
const BROADCAST_OFF: &str = "window.broadcast-off";
/// The command that sends the window's typed input to every pane of its
/// tab too, or to the pane with its keyboard alone again.
const BROADCAST_TAB: &str = "window.broadcast-to-tab";
/// The command that sends the window's typed input to every pane of the
/// window too, or to the pane with its keyboard alone again.
const BROADCAST_WINDOW: &str = "window.broadcast-to-window";
/// The broadcast's commands, which the Shell menu's Broadcast Input shows,
/// ticked as the window in front broadcasts.
const BROADCASTS: [&str; 3] = [BROADCAST_OFF, BROADCAST_TAB, BROADCAST_WINDOW];
/// The commands of a window that shows tmux's windows as its tabs, which
/// the Shell menu's tmux shows: tmux's client detached, and the gateway's
/// pane, where `tmux -CC` runs, brought forward.
const DETACH_TMUX: &str = "window.detach-tmux";
const SHOW_TMUX_GATEWAY: &str = "window.show-tmux-gateway";
/// The commands that leave the pane with the keyboard out of its window's
/// broadcast and take it back in, which its context menu shows.
const LEAVE_BROADCAST: &str = "pane.leave-broadcast";
const JOIN_BROADCAST: &str = "pane.join-broadcast";
/// The command that makes the pane with the keyboard read-only, its
/// program taking no input, or takes that back, ticked in the menus while
/// it is.
const READ_ONLY: &str = "pane.toggle-read-only";
/// The command that annotates the selection's text with a note that it
/// asks for, the Edit menu's and the context menu's.
const ANNOTATE: &str = "pane.annotate";
/// The commands that edit the note of the annotation at a cell, and take
/// it away, which the context menu shows over an annotation.
const EDIT_NOTE: &str = "pane.edit-annotation";
const REMOVE_NOTE: &str = "pane.remove-annotation";

/// The command that floats a new pane over the active tab's panes.
const NEW_FLOATING: &str = "pane.new-floating";
/// The command that shows the active tab's floating panes, or hides them,
/// or floats a new one over a tab of none.
const TOGGLE_FLOATING: &str = "pane.toggle-floating";
/// The commands that float the pane with the keyboard, of its tab's
/// splits, and move a floating one into them, which its context menu
/// shows.
const FLOAT_PANE: &str = "pane.float";
const DOCK_PANE: &str = "pane.move-into-splits";
/// The command that opens a popup of its `command` over the active tab's
/// panes, which closes as the command ends.
const POPUP: &str = "pane.popup";
/// The command that installs the terminal's integration on the host of the
/// ssh session of the pane with the keyboard, in a popup that shows what
/// it runs and waits for a key first.
const INSTALL_HOST: &str = "pane.install-host-integration";
/// The command that removes the terminal's integration from the host of
/// the ssh session of the pane with the keyboard, in a popup as the
/// install's.
const REMOVE_HOST: &str = "pane.remove-host-integration";
/// The command that forgets the commands of its `line`, which the history
/// of the shells' commands gives no more until it is run again.
const FORGET_COMMAND: &str = "history.forget";
/// The command that forgets every command that the history keeps, once the
/// user confirms it.
const CLEAR_HISTORY: &str = "history.clear";
/// The keys' context while the shell of the pane with the keyboard edits a
/// line at its prompt.
const PROMPT: &str = "pane.prompt";
/// The command that types what the line suggested at the prompt adds to
/// the one typed there.
const TAKE_SUGGESTION: &str = "pane.take-suggestion";
/// The command that types the next word of the line suggested at the
/// prompt.
const TAKE_SUGGESTION_WORD: &str = "pane.take-suggestion-word";
/// The command that hides the line suggested at the prompt, until the one
/// typed there changes.
const HIDE_SUGGESTION: &str = "pane.hide-suggestion";

/// Shows the cursor guide, the band across the cursor's row, or hides it,
/// in every window, until the config's `[cursor] guide` changes.
const CURSOR_GUIDE: &str = "window.toggle-cursor-guide";

/// Shows a translucent window opaque, or translucent again, the config's
/// opacity and blur unchanged, which the View menu's item ticks while the
/// window in front is translucent.
const OPACITY: &str = "window.toggle-opacity";

/// The command that shows the system's definition of the selection, of
/// one line, which the context menu alone shows, naming it.
const LOOK_UP: &str = "pane.look-up";

/// The characters of the selection that Look Up's item names, past which
/// it shortens it.
const LOOK_UP_TITLE: usize = 30;

/// The command that opens a window whose pane shows the man page that the
/// selection names, which the context menu alone shows, naming it.
const MAN_PAGE: &str = "pane.man-page";

/// The longest name of a man page, and of its section, that the man page's
/// command takes.
const MAN_PAGE_NAME: usize = 100;
const MAN_SECTION: usize = 8;

/// The command that opens a window whose pane lists the man pages that the
/// selection's words describe, as `man -k` finds them, which the context
/// menu alone shows, naming them.
const MAN_SEARCH: &str = "pane.man-search";

/// The most words of the selection that the man pages' search takes.
const MAN_KEYWORDS: usize = 8;

/// The command that searches the web for the selection, with the engine of
/// the config, which the context menu alone shows, naming it.
const SEARCH_WEB: &str = "pane.search-web";

/// The commands that the context menu alone shows, as they name the
/// selection.
const CONTEXT_ONLY: [&str; 4] = [LOOK_UP, MAN_PAGE, MAN_SEARCH, SEARCH_WEB];

/// The command that shows the completions of the prompt's word, which no
/// context menu has, as it is of the cursor, not of the cell clicked.
const SHOW_COMPLETIONS: &str = "completions.show";

/// The commands of the completions' popup, whose keys act while it shows,
/// and of the Tab that opens it at zsh's prompt: no menu has them.
const OF_COMPLETIONS: [&str; 3] = [
    "completions.insert",
    "completions.close",
    "completions.complete",
];

/// The commands that give the app an appearance, as the View menu's
/// Appearance chooses it, each with its own and its title's message.
const APPEARANCES: [(&str, AppearanceMode, &str); 3] = [
    (
        "app.appearance-system",
        AppearanceMode::System,
        "appearance-system",
    ),
    (
        "app.appearance-light",
        AppearanceMode::Light,
        "appearance-light",
    ),
    (
        "app.appearance-dark",
        AppearanceMode::Dark,
        "appearance-dark",
    ),
];

/// The lines of a pasted text that its confirmation shows, and the
/// characters of each.
const PREVIEW: (usize, usize) = (3, 60);

/// The share of a refresh within which a step of a live resize that drew
/// does not draw again: steps a refresh apart draw each, and steps of a
/// display of twice the events' rate every other one.
const STEP_SHARE: f64 = 0.5;

/// How deep the commands that plugins run from their commands go, past
/// which the next does not run, as a plugin that runs its own command
/// would go on forever.
const COMMANDS_DEEP: usize = 16;

/// How many commands one chain of commands that ran commands runs at most,
/// past the first, as a plugin's command that runs itself twice would run
/// twice as often at each step, 2^16 times within the depth.
const COMMANDS_WIDE: usize = 256;

/// How many chains of commands the app keeps the runs of, the newest, as a
/// worker's chain goes on over turns; and those under way, whatever their
/// age.
const CHAINS_KEPT: usize = 64;

/// The catalogs of the texts that the app shows, the kernel's and its own,
/// by language.
pub(crate) const CATALOGS: [(&str, &str); 4] = [
    l10n::KERNEL[0],
    l10n::KERNEL[1],
    ("en", include_str!("../resources/locales/en/app.ftl")),
    ("it", include_str!("../resources/locales/it/app.ftl")),
];

/// The size of a new window's content, in points.
const WINDOW_SIZE: Size = Size {
    width: 800.0,
    height: 500.0,
};

/// How long after a window's last frame of output its title looks once
/// more at the program in its foreground, for one that started without a
/// word.
const TITLE_LOOK: Duration = Duration::from_millis(250);

/// The looks at a window's foreground program after its last output, past
/// the first, of a shell that marks no command's start: a program that
/// starts without a word after its command's echo, which a slow shell, as
/// of its first command, starts late.
const OUTPUT_LOOKS: [Duration; 2] = [Duration::from_secs(1), Duration::from_secs(4)];

/// The looks at a window's foreground program after its shell marked a
/// command's start, from the mark, while the command runs and its program
/// is not yet in the foreground.
const COMMAND_LOOKS: [Duration; 5] = [
    Duration::from_millis(250),
    Duration::from_millis(500),
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
];

/// The columns and the rows of a man page's window: `man` lays its pages
/// out for 80 columns.
const MAN_PAGE_CELLS: (u32, u32) = (80, 48);

/// How long the app waits after the last change of the config file, for
/// the changes that come with it, as an editor's write and rename do, before
/// it reads the file once.
const SETTLE: Duration = Duration::from_millis(100);

/// How often the app looks for the status of a program whose output ended.
const EXIT_POLL: Duration = Duration::from_millis(20);

/// The cell of a window that the app does not draw, in pixels.
const UNDRAWN_CELL: (u32, u32) = (8, 16);

/// How long a window's flash for its bell lasts.
const FLASH: Duration = Duration::from_millis(100);

/// How often the view scrolls under a selection that the pointer drags past
/// the grid's top or bottom.
const SELECTION_SCROLL: Duration = Duration::from_millis(50);

/// The most rows that the view scrolls a step under a selection, as the
/// pointer goes farther past the grid.
const SELECTION_SCROLL_ROWS: usize = 8;

/// The opacity of the default text's color over a window as it flashes.
const FLASH_OPACITY: f32 = 0.2;

/// How long after a bell that acted another in the same window does
/// nothing, as a program can ring many at once.
const BELL_PAUSE: Duration = Duration::from_millis(200);

/// How long after a notification that showed another of the same window
/// shows nothing, as a program can send many at once.
const NOTIFICATION_PAUSE: Duration = Duration::from_secs(2);

/// The latest notifications whose panes a click on one brings forward.
const MOST_NOTIFIED: usize = 64;

/// The characters of a notification's title and of its text that show.
const NOTIFICATION_TITLE: usize = 256;
const NOTIFICATION_BODY: usize = 2048;

/// The `TERM` that a window takes in place of the terminal's own when the
/// app has no entry of it to give its programs.
const FALLBACK_TERM: &str = "xterm-256color";

/// The title of a window whose program gives none, and what stands before
/// the title of a window whose bell rang in the background.
const TITLE: &str = "Lokyr";
const BELL_MARK: &str = "🔔 ";

/// How long the startup's and the latency's benches wait for a frame on
/// the display, as one that sleeps, or a machine without one, shows none.
const BENCH_DEADLINE: Duration = Duration::from_secs(15);

/// How long a start that the system made to open files, folders or links
/// waits for what it opens to open a window, before it opens a new one: a
/// theme's file opens none. A start for a service is a default one, whose
/// new window opens beside the service's own.
const UNTITLED_WAIT: Duration = Duration::from_secs(1);

/// How long a frame starts looking up the faces of characters that it has
/// not met, and how long it draws the glyphs that the atlas lacks, on the
/// font's threads: a frame of new glyphs takes up to about 10 ms, within a
/// refresh at 60 Hz, and a page of them shows whole in a few frames.
const GLYPHS_BUDGET: (Duration, Duration) = (Duration::from_millis(2), Duration::from_millis(2));

/// The folder of the bundle's resources of the themes that the app holds.
const HELD_THEMES: &str = "themes";

/// Checks `config` as the app takes it, without applying it: its font,
/// whose failure fails the whole config, and its icon and its language,
/// which the log tells of when they are not Lokyr's, and whose defaults
/// then show; and a plugin's section that does not read, which its plugin
/// refuses alone, as the log tells.
pub fn check<B: Backend>(config: &Config) -> Result<(), String> {
    drawing::font::<B>(config.font.clone())?;
    texts(&config.app.language, &[]);
    for (namespace, section) in config.plugins.sections() {
        if let Some((path, message)) = section.unread() {
            eprintln!(
                "lokyr: {}: {message} in `[plugins.{namespace}]`, which its plugin refuses alone",
                section.at(path)
            );
        }
    }
    for told in &config.triggers_told {
        eprintln!("lokyr: {told}");
    }
    let resources = environment::resources();
    let own = Environment {
        terminfo: environment::terminfo(resources.as_deref()),
        ..Environment::default()
    };
    if let Some(text) = undescribed(&config.terminal.term, &own, &programs_terminfo_dirs()) {
        eprintln!("lokyr: {text}");
    }
    if let Some(icons) = Icons::find() {
        variant(&icons.variants(), &config.app.icon);
    }
    Ok(())
}

/// Where the programs that the app starts look for terminfo entries, of
/// the app's home and `TERMINFO_DIRS`, which they inherit.
fn programs_terminfo_dirs() -> Vec<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    environment::terminfo_dirs(
        home.as_deref(),
        std::env::var_os("TERMINFO_DIRS").as_deref(),
    )
}

/// What is wrong with `term`, if no terminfo entry describes it where the
/// programs look, of `dirs`, nor the terminal's own entry, which
/// `environment` names: its programs take a terminal that they know
/// nothing of for a dumb one, whose line editors draw a line wrongly.
fn undescribed(term: &Term, environment: &Environment, dirs: &[PathBuf]) -> Option<String> {
    let term = term.as_str();
    let own = matches!(term, "xterm-lokyr" | "lokyr") && environment.terminfo.is_some();
    (!own && !environment::describes(dirs, term)).then(|| {
        format!(
            "no terminfo entry describes `{term}`, the `term` of `[terminal]`, where programs look for one, so they take the terminal for a dumb one, whose line editing draws wrongly: `xterm-256color`, the default, is described everywhere"
        )
    })
}

/// The variant of `variants` that `wanted` names; for a name that is none
/// of theirs, the default one, as the log tells.
fn variant<'a>(variants: &[String], wanted: &'a str) -> &'a str {
    if variants.iter().any(|variant| variant == wanted) {
        wanted
    } else {
        eprintln!(
            "lokyr: the icon `{wanted}` is not one of Lokyr's: {}; the default one shows",
            variants.join(", ")
        );
        AppConfig::DEFAULT_ICON
    }
}

/// The window in front and its pane with the keyboard, which a plugin's
/// command found the user typing into, the window that had the focus then,
/// the settings' window too, and the windows that showed then.
struct HeldKeyboard {
    front: WindowId,
    pane: PaneId,
    focus: WindowId,
    windows: BTreeSet<WindowId>,
}

/// What a pane's session wakes the main thread for: that it changed, which
/// the main thread takes, and how many times it woke it.
#[derive(Debug, Default)]
struct PaneWake {
    woken: AtomicBool,
    wakes: AtomicU64,
}

impl PaneWake {
    /// The session changed, from its threads.
    fn wake(&self) {
        self.woken.store(true, Ordering::Release);
        self.wakes.fetch_add(1, Ordering::Relaxed);
    }

    /// Whether it changed since the last take.
    fn take(&self) -> bool {
        self.woken.swap(false, Ordering::AcqRel)
    }
}

/// A file of the config's folder, the config file or the decisions on the
/// plugins' capabilities, and its watch.
#[derive(Debug)]
struct ConfigFile {
    path: PathBuf,
    watcher: Option<Watcher>,
    /// Whether the file may have changed, which the watch's thread tells.
    changed: Arc<AtomicBool>,
    /// The timer of the reading, which waits for the changes that come
    /// together.
    reading: Option<TimerId>,
}

impl ConfigFile {
    /// Watches the file, or its directory's parent while its directory does
    /// not exist, so that its changes wake `platform`.
    fn watch(&mut self, platform: &dyn Platform) {
        let (changed, waker) = (Arc::clone(&self.changed), platform.waker());
        self.watcher = Watcher::new(&self.path, move || {
            changed.store(true, Ordering::Release);
            waker.wake();
        })
        .inspect_err(|error| eprintln!("lokyr: {error}"))
        .ok();
    }
}

/// The files of the themes in force, and those that their names looked
/// for, there or not, whose changes load the themes again.
#[derive(Debug, Default)]
struct ThemeFiles {
    paths: Vec<PathBuf>,
    /// The watches of the paths, each with its path.
    watchers: Vec<(PathBuf, Watcher)>,
    /// Whether a file may have changed, which the watches' threads tell.
    changed: Arc<AtomicBool>,
    /// The timer of the loading, which waits for the changes that come
    /// together.
    reading: Option<TimerId>,
    /// The paths whose watches wait for the launch's end.
    waiting: Option<Vec<PathBuf>>,
}

impl ThemeFiles {
    /// Watches `paths`, unless it watches them already, so that their
    /// changes wake `platform`: anew where a watch went stale, as of a
    /// folder that came since, or of a link to another file.
    fn watch(&mut self, platform: &dyn Platform, paths: Vec<PathBuf>) {
        let stale = self
            .watchers
            .iter()
            .any(|(path, watcher)| watcher.is_stale(path));
        if paths == self.paths && !stale {
            return;
        }
        self.watchers = paths
            .iter()
            .filter_map(|path| {
                let (changed, waker) = (Arc::clone(&self.changed), platform.waker());
                Watcher::new(path, move || {
                    changed.store(true, Ordering::Release);
                    waker.wake();
                })
                .inspect_err(|error| eprintln!("lokyr: {error}"))
                .ok()
                .map(|watcher| (path.clone(), watcher))
            })
            .collect();
        self.paths = paths;
    }
}

/// The colors of a theme in force: its terminal's and its tokens, as its
/// files give them, and those shown before they are written, by their
/// names.
type ThemeColors = (
    themes::TerminalColors,
    BTreeMap<String, themes::TokenValue>,
    Vec<(String, String)>,
);

/// The application, which opens a window when it starts, and quits with its
/// last window or from its menu.
#[derive(Debug)]
pub struct App<B: Backend> {
    drawing: Option<Drawing<B>>,
    theme: Theme,
    /// The files of the themes, which their changes load again.
    theme_files: ThemeFiles,
    /// The folder of the themes that the app holds, its bundle's
    /// `Resources/themes`, when it runs from its bundle.
    held_themes: Option<PathBuf>,
    /// The themes that it holds, as a picker lists them, read once.
    theme_catalog: std::cell::RefCell<theme_catalog::ThemeCatalog>,
    /// What wakes the main thread, for the reads of the themes off it.
    waker: Option<lokyr_platform_core::Waker>,
    /// The theme that a plugin's picker previews in place of the
    /// appearance in force's, if one does.
    theme_preview: Option<String>,
    /// The colors of the themes in force as they last loaded, of each
    /// appearance, their files' and those shown before they are written,
    /// and of the themes that the views' parts name, by their names, whose
    /// change the plugins hear, drawn or not.
    theme_colors: Option<(Vec<ThemeColors>, BTreeMap<String, ThemeColors>)>,
    /// The names of the themes that the views' parts name, as they last
    /// loaded, a name of no theme among them, and whether a render named
    /// one since, whose files are to watch.
    theme_parts: BTreeSet<String>,
    theme_parts_new: bool,
    /// The folders that the sessions' switcher lists, as a thread of their
    /// own lists them.
    session_folders: lokyr_kernel::session_folders::Cache,
    /// The drops of files on a tailnet host's panes, and Taildrop's sends.
    taildrop: taildrop::Taildrop,
    /// The tailnet's hosts, as a thread of their own looks at them on a
    /// plugin's ask.
    tailnet: lokyr_kernel::tailnet::Cache,
    /// The user's ssh folder, `~/.ssh`, whose config's hosts a plugin's
    /// ask reads; none of no home.
    ssh_folder: Option<std::path::PathBuf>,
    /// The ssh config's hosts, as a thread of their own reads them on a
    /// plugin's ask.
    ssh_hosts: lokyr_kernel::ssh::config::Cache,
    /// The commands that the panes' shells ran, kept in the state's folder
    /// while a plugin follows them, and looked through on a thread of
    /// their own.
    history: lokyr_kernel::history::History,
    /// What may complete the word at a prompt, looked for on a thread of
    /// their own.
    completions: lokyr_kernel::completions::Completions,
    /// Whether the cursor guide shows, as `[cursor] guide` says until View ›
    /// Show Cursor Guide changes it.
    cursor_guide: bool,
    /// The card of the notice that shows, in every window.
    notice: notice_card::NoticeCard,
    /// The settings tab's pages, the chosen one, and its tree's revision.
    settings: settings_tab::SettingsTab,
    /// The system's monospaced font families, as a picker lists them, when
    /// they were read, and the default family: read again past a while.
    font_list: std::cell::RefCell<Option<pickers::FontList>>,
    /// The font family that a plugin's picker previews in every pane in
    /// place of the config's, if one does.
    font_preview: Option<String>,
    /// The styles of the text's faces that a plugin previews in every pane
    /// in place of the config's, of the family in force.
    style_preview: Vec<(lokyr_kernel::plugins::host::FontFace, String)>,
    /// The program that a new window runs.
    program: Program,
    /// The program that shows man pages, in place of the login shell's
    /// `man`, as the tests give one.
    man: Option<PathBuf>,
    /// The program that an `ssh` link runs, `ssh` as the system finds it,
    /// or the tests' own.
    ssh: PathBuf,
    /// The shell that runs a popup's command, of its `-c`, in place of the
    /// login shell, as the tests give one.
    popup_shell: Option<PathBuf>,
    /// The app's own command, which the install on a host runs in its
    /// popup, in place of the app's executable, as the tests give one.
    lokyr: Option<PathBuf>,
    /// The config in force.
    config: Config,
    /// The file of the config, if it has one.
    config_file: Option<ConfigFile>,
    /// The texts that the app shows, in the language shown.
    texts: Texts,
    /// The user's languages, as the system has them, from the first.
    preferred: Vec<String>,
    /// The commands, which the app and the plugins run.
    commands: Registry,
    /// The built-in plugins.
    plugins: Plugins,
    /// The bindings of keys to commands: the app's, the plugins', and the
    /// config's.
    keymap: Keymap,
    /// The keymap's defaults, the active plugins' bindings of commands that
    /// the registry has, which a read of the settings lists.
    default_bindings: Vec<Binding>,
    /// The size of the text that a plugin gave, in points, in place of the
    /// config's.
    font_size: Option<f32>,
    /// The windows, their tabs and panes.
    workspace: Workspace,
    /// The platform's windows, each with what the app keeps of it.
    windows: BTreeMap<WindowId, Window<B>>,
    /// The clock of the panes' animations.
    pub(crate) motion_clock: pane_motion::Clock,
    /// Whether the app of a test animates: the tests run of no animation,
    /// as of the config's `animations = false`, but those of the
    /// animations, which turn this on.
    #[cfg(test)]
    pub(crate) animates: bool,
    /// Whether every move of the cursor answers the user, or none does, as
    /// a test has it, whatever the time since a key; `None` for as the pane
    /// tells.
    #[cfg(test)]
    pub(crate) cursor_answers: Option<bool>,
    /// The timer of the next change of a blinking cursor, and its time.
    blink_timer: Option<(TimerId, Instant)>,
    /// The timer of the end of the first label of a grid's size that ends,
    /// and its time.
    label_timer: Option<(TimerId, Instant)>,
    /// The timer of the soonest tooltip of a slot's view that waits to
    /// show, and its time.
    tooltip_timer: Option<(TimerId, Instant)>,
    /// The timer of the turn that delivers the plugins' events that their
    /// calls left.
    deliver_timer: Option<TimerId>,
    /// The timer of the next look for the status of a program whose output
    /// ended.
    exit_timer: Option<TimerId>,
    /// The timer past which the startup's and the latency's benches give up
    /// waiting for a frame on the display.
    bench_deadline: Option<TimerId>,
    /// The questions of the scripts that came from the internet, which run
    /// once the user says so, by their alerts.
    script_asks: BTreeMap<AlertId, PathBuf>,
    /// The question of the command line tools' links that replace what is
    /// in their folder, and the links, until the user answers.
    tools_ask: Option<(AlertId, Vec<lokyr_platform_core::ToolLink>)>,
    /// Where the command line tools' links go, and where their binaries
    /// are.
    tools_places: tools::Places,
    /// The pictures of the panes' inline images.
    inline_images: inline_images::InlineImages,
    /// The windows' background image.
    wallpaper: wallpaper::WindowsImage,
    /// The home whose Claude Code's settings take the hooks; the user's
    /// where none.
    claude_home: Option<PathBuf>,
    /// Claude Code's integration under way.
    claude_install: Option<claude_code::Install>,
    /// The panes of the scripts that the system opened with the app, which
    /// keep their screens as their programs end, whatever `close-on-exit`
    /// says.
    scripts: BTreeSet<PaneId>,
    /// The timer past which a start that the system made to open files,
    /// folders or links opens a new window, if what it opened opened none.
    untitled_timer: Option<TimerId>,
    /// The automation's requests that wait for its plugin's answers.
    automations: automation::Automations,
    /// The timer of the next plugin that faulted to start again, and its
    /// time.
    restart_timer: Option<(TimerId, Instant)>,
    /// The timer of the first closed tab that the workspace keeps to close
    /// for good, and its time.
    closed_timer: Option<(TimerId, Instant)>,
    /// The timer at which the plugins' popups that wait for the keyboard
    /// look again.
    popup_timer: Option<TimerId>,
    /// The plugin whose run of a command, or press of a key, runs now, by
    /// its name, as a popup that it opens names it.
    asked_by: Option<String>,
    /// Whether a plugin other than Lokyr's own runs a command, or presses
    /// a key, now while the user types, so that the sessions that it makes
    /// or switches to wait for the pause.
    held_run: bool,
    /// The seconds that a tab whose close the user is asked about is kept
    /// to give back, once closed, by the tab.
    kept_closes: BTreeMap<workspace::TabId, u32>,
    /// Where the plugins that Sleip installed are, which the app adds as it
    /// starts; none for an app of the built-in plugins alone.
    installed: Option<installed::Installed>,
    /// What the app keeps of the installed plugins as they change: their
    /// watches, those loaded and refused, and the reload's timer.
    reloads: installed::Reloads,
    /// The user's decisions on their capabilities, as last read.
    decisions: lokyr_pkg_model::permissions::Permissions,
    /// The answers given while the file of those decisions did not read,
    /// each its plugin, its capabilities and whether it allowed them,
    /// written there once it reads again.
    unwritten_answers: Vec<(String, Vec<lokyr_kernel::commands::Capability>, bool)>,
    /// The errors told of the files about these that did not read, each
    /// once, so that a notice closed stays closed through the reloads.
    unread_told: Vec<(lokyr_kernel::diagnostics::About, String)>,
    /// The file of those decisions, and its watch.
    permissions_file: Option<ConfigFile>,
    /// The questions of the capabilities of the plugins that activate, each
    /// plugin and its capabilities, by their alerts.
    consent_asks: BTreeMap<AlertId, (String, Vec<lokyr_kernel::commands::Capability>)>,
    /// The timer of the next of the plugins' timers to fire, and its time:
    /// none while no plugin's timer waits.
    plugin_timer: Option<(TimerId, Instant)>,
    /// The timer of the turn of the panes whose sessions told something
    /// within the pace of their last look, and its time.
    told_timer: Option<(TimerId, Instant)>,
    /// What each pane's session wakes the main thread for, which tells the
    /// panes that changed.
    pane_wakes: BTreeMap<PaneId, Arc<PaneWake>>,
    /// The events of the slots' views' nodes that their layouts made, as a
    /// list's rows ask for their items, for their plugins as the turn ends.
    ui_events: Vec<(String, plugins::ui::UiEvent)>,
    /// Whether a frame asked plugins for their slots' views, whose calls'
    /// requests the turn's end takes.
    rendered_slots: bool,
    /// The timer of the next size that a program learns, at its pace, and
    /// its time.
    resize_timer: Option<(TimerId, Instant)>,
    /// The timer of the end of the windows' flashes.
    flash_timer: Option<TimerId>,
    /// The timer of the windows' accessibility trees, while one waits.
    access_timer: Option<TimerId>,
    /// The timer of the next step of the views that scroll under a
    /// selection dragged past their grid.
    scroll_timer: Option<TimerId>,
    /// The timer of the start of the next fade of the panes' scroll bars,
    /// and when it fires, while one waits.
    bar_timer: Option<(TimerId, Instant)>,
    /// The timer of the next page of a press held over a bar's track, and
    /// its window, while one waits.
    page_timer: Option<(TimerId, WindowId)>,
    /// Whether Command is held, as the last key told, while which the
    /// pointer's moves go to the plugins that subscribed to them.
    command_held: bool,
    /// Whether the platform records the keys, as a field that records a
    /// shortcut has a window's keyboard.
    recording_keys: bool,
    /// Whether a field that edits text has the keyboard of the window with
    /// the focus, as the platform was told last.
    editing_text: bool,
    /// What the plugins were told last of the pointer, and the modifiers
    /// held then.
    pointer_told: Option<PointerTold>,
    pointer_mods: lokyr_platform_core::Modifiers,
    /// The fingerprint of the plugins that follow the panes' views, as
    /// [`Plugins::listeners`] gives it, as they were last told them.
    viewport_listeners: u64,
    /// The same of the plugins that follow the lines typed at the prompts.
    line_listeners: u64,
    /// Whether the frame drawn changed the text under the pointer that the
    /// plugins were told of, as its row changed or its pane scrolled under
    /// it, of which they are told again.
    pointer_text_changed: bool,
    /// Whether the frame drawn moved the rows under the pointer by a share
    /// of a row, as they scroll by pixels, which can bring another cell
    /// under it, of which the plugins are told then.
    pointer_shifted: bool,
    /// Whether a window opened since the app started, after which none
    /// restores the frame that a window kept, nor starts in the first
    /// window's directory.
    opened_one: bool,
    /// The directory of the app's state, which keeps the directory of the
    /// last window that closed, and the windows open as the app quits;
    /// `None` keeps nothing, as in the tests.
    state: Option<PathBuf>,
    /// Whether the file that rests the shells' own suggestions is there, as
    /// the app last left it; `None` before it looked.
    shell_suggestions_rest: Option<bool>,
    /// The terminals' window that took the focus last, which is the one in
    /// front as the app quits, though the app is not active, or behind the
    /// settings' window of their own, which has no directory.
    front: Option<WindowId>,
    /// What is wrong with the config file, where it does not read, its
    /// settings those that applied last, which a read of the settings tells
    /// and no write of them goes over.
    config_error: Option<lokyr_kernel::plugins::host::ConfigProblem>,
    /// What went wrong that the user is to learn of: the log, and the
    /// notices that the windows show.
    diagnostics: Diagnostics,
    /// Whether the user turned Secure Keyboard Entry on for good, from the
    /// menu, and whether it is on, as the platform has it.
    secure_chosen: bool,
    secure_on: bool,
    /// Whether the menus tick the read-only item, as the pane with the
    /// keyboard of the window in front is; none once the menus are made
    /// anew, until a frame ticks it.
    read_only_ticked: Option<bool>,
    /// When a key or a paste that a read-only pane refused rang the bell
    /// last.
    refused_at: Option<Instant>,
    /// The timer of the windows' titles' last look at the programs in
    /// their foreground, after the frames of a burst of output, with the
    /// time that it is for; and how long after a window's last frame of
    /// output that look comes, `None` for none.
    title_timer: Option<(TimerId, Instant)>,
    /// The panes whose shells marked a command's start, of a shell that
    /// marks its commands, when, and how many of the looks after it came:
    /// until its program shows, or the looks end, whichever pane has the
    /// keyboard meanwhile.
    command_looks: BTreeMap<PaneId, (Instant, usize)>,
    title_look: Option<Duration>,
    /// What was in the foreground of each pane at the last look at its
    /// agent, which looks again once another runs there.
    agent_looks: BTreeMap<PaneId, agents::Look>,
    /// The foreground's group of each pane, and its program, at the last
    /// look at its ssh session, likewise.
    ssh_groups: BTreeMap<PaneId, (Option<u32>, String)>,
    /// Whether a look changed a pane's ssh session since the menus' item
    /// of the install on a host last settled, which the turn's end settles
    /// then, as a look may bring no frame.
    ssh_changed: bool,
    /// The panes whose new ssh session a look found since the turn's end,
    /// each of its host as its arguments name it, which the turn's end
    /// tells of where the shell's `ssh` kept it as one that lacks the
    /// terminal's entry.
    ssh_found: Vec<(PaneId, String)>,
    /// The count of the agents that wait, as the Dock's badge shows it.
    badge: usize,
    /// The panes of the latest notifications, a program's or the app's of
    /// it, by the app's numbers of them, which a click on one brings
    /// forward: [`MOST_NOTIFIED`] at most, the oldest first.
    notified: std::collections::VecDeque<(u64, PaneId)>,
    /// The number of the last notification shown.
    notified_last: u64,
    /// The icon's variants, where the app finds them.
    icons: Option<Icons>,
    /// The variant that the app made the icon, once it made one.
    icon_shown: Option<String>,
    /// The programs' reads of the clipboard that the user is asked about,
    /// by their alerts.
    clipboard_asks: BTreeMap<AlertId, (PaneId, ClipboardRequest)>,
    /// The pastes that the user is asked to confirm, by their alerts.
    paste_asks: BTreeMap<AlertId, (Vec<PaneId>, String)>,
    /// Whether the user asked that pastes be not confirmed, where the
    /// config could not keep it: until the app quits.
    pastes_unconfirmed: bool,
    /// The links that the user is asked about before they open, by their
    /// alerts: the window that the question is on, the URL or the path,
    /// and what it is.
    open_asks: BTreeMap<AlertId, (Option<WindowId>, asks::Asked)>,
    /// The themes' files that the user is asked to install, by their
    /// alerts.
    theme_asks: BTreeMap<AlertId, installs::ThemeInstall>,
    /// The targets that resolve off the main thread, before they open.
    resolutions: asks::Resolutions,
    /// The questions of a new theme's name, each of the theme that it
    /// copies.
    new_theme_asks: BTreeMap<AlertId, theme_copies::NewTheme>,
    /// The questions of an `.itermcolors` theme's conversion, as the Theme
    /// Editor asks them.
    convert_asks: BTreeMap<AlertId, theme_copies::ConvertTheme>,
    /// The questions of the new name of a theme of the folder.
    rename_asks: BTreeMap<AlertId, theme_renames::RenameTheme>,
    /// The themes' colors shown before they are written, as the color
    /// panel moves.
    theme_values: theme_catalog::Previews,
    /// The plugin that showed the color panel last, which hears its colors
    /// and its closing, and whether it holds `config`, as Lokyr's own
    /// plugins do, which another plugin does not take it from.
    color_panel: Option<(String, bool)>,
    /// The window that the system's preview shows over, until it closes.
    quick_look: Option<WindowId>,
    /// Whether the open panel of the themes to import shows, and the
    /// questions of the files of a name in the themes' folder already.
    importing: bool,
    import_asks: BTreeMap<AlertId, theme_imports::ThemeImport>,
    /// The contexts in which the menus' commands that tell one can run, and
    /// whether the platform has each one's items enabled, as the focused
    /// pane's last frame had it.
    menu_contexts: Vec<(String, When)>,
    menu_enabled: BTreeMap<String, bool>,
    /// The plugins' items of the menus, titled, which the menus' items name
    /// by their places here.
    menu_items: Vec<lokyr_kernel::plugins::MenuEntry>,
    /// The plugins' items of the menu bar, as a read of them tells, each of
    /// its menu item's id: titled and of their keys as the menu bar shows
    /// them, made as the menus are, their states read of `menu_enabled`.
    menu_bar: Vec<(String, lokyr_kernel::plugins::host::MenuBarItem)>,
    /// The keymap that the plugins last heard of, as `keys-changed` told
    /// them, which a keymap made anew of the same bindings does not tell
    /// again.
    keys_told: Option<Keymap>,
    /// Whether the launch goes on, from the start until its first windows
    /// are open: the menu bar, the global keys, the Dock's icon, the
    /// config's watch and the updates wait for its end.
    launching: bool,
    /// The window that the last context menu opened on, whose pane marks
    /// the cell that it opened on, which its commands of a cell take.
    context_window: Option<WindowId>,
    /// The window and the pane of what a context menu chose, which may
    /// select once its plugin has heard of it or has read the pane's text,
    /// as a command's output, with the pane's selections before: until it
    /// does, or a press, a key or another command.
    menu_selects: Option<(WindowId, PaneId, u64)>,
    /// The window whose pane the commands run in, in place of the focused
    /// one, while a context menu's do.
    acting: Option<WindowId>,
    /// What the user chose that links do, where the config could not keep
    /// it: until the app quits.
    links_chosen: (Option<OpenUrl>, Option<OpenFile>),
    /// The appearance that the user chose from the menu, where the config
    /// could not keep it: until the app quits, or the config's key changes.
    appearance_chosen: Option<AppearanceMode>,
    /// The performance's panel, while it shows, with what it measures; and
    /// whether the user chose from the menu to show it, until the app quits
    /// or the config's key changes.
    performance: Option<Performance>,
    performance_chosen: Option<bool>,
    /// The runs of each chain of commands that ran commands, of the newest
    /// chains, by their ids, and the chains whose commands run now, one
    /// within another.
    chains: (BTreeMap<u64, usize>, Vec<u64>),
    /// The panes that the app's own commands opened, as plugins' runs
    /// asked them: of each chain, by its id, and when, within the last
    /// second, as the plugins' own panes are bounded.
    plugin_panes: (BTreeMap<u64, usize>, std::collections::VecDeque<Instant>),
    /// What the config's triggers did: their paces, those paused, and the
    /// panes' highlights and marks.
    triggered: triggers::Triggered,
    /// Whether the cursors and the text that blinks blink as on layers of
    /// their own without them, as the tests' fake platform, which draws
    /// nothing, shows them.
    layers: bool,
    /// The windows whose closing the user is asked to confirm, by their
    /// alerts.
    close_asks: BTreeMap<AlertId, WindowId>,
    /// The windows whose title the user is asked for, by their alerts.
    title_asks: BTreeMap<AlertId, WindowId>,
    /// The questions of annotations' notes that show.
    note_asks: BTreeMap<AlertId, annotations::NoteAsk>,
    /// The sessions whose name the user is asked for, or whose closing the
    /// user is asked to confirm, by their alerts, with the window that
    /// shows the question.
    session_asks: BTreeMap<AlertId, (sessions::SessionAsk, workspace::SessionId, WindowId)>,
    /// The window of each session that took the keyboard last, which takes
    /// it again as the session shows.
    session_fronts: BTreeMap<workspace::SessionId, WindowId>,
    /// The session whose windows show, as the app showed them last.
    shown_session: Option<workspace::SessionId>,
    /// The windows kept of each session that has not shown since the app
    /// started, which open as it first shows, their shells starting then,
    /// and which the app keeps again as it quits.
    pending_windows: BTreeMap<workspace::SessionId, Vec<lokyr_kernel::state::windows::Window>>,
    /// The drag that a pane's program may start, or started, from the left
    /// button's press over it.
    drag_out: Option<drag_out::Pull>,
    /// The tabs and the panes, of their windows, that plugins close, whose
    /// closing the user is asked to confirm, by their alerts.
    part_asks: BTreeMap<AlertId, (WindowId, plugins::Closing)>,
    /// The texts that plugins ask the user for, on their windows, with the
    /// plugin and the question's id, by their alerts.
    text_asks: BTreeMap<AlertId, (WindowId, String, u64)>,
    /// The plugins' questions of buttons, each of its window, its plugin
    /// and its id, whose button chosen goes to the plugin.
    choice_asks: BTreeMap<AlertId, (WindowId, String, u64)>,
    /// The saves that plugins asked, and their folders' choices, whose
    /// panels show, by their panels.
    saves: BTreeMap<SavePanelId, asks::Save>,
    /// The saves whose files their threads wrote, or failed to, for their
    /// plugins.
    written: std::sync::Arc<std::sync::Mutex<Vec<asks::Written>>>,
    /// The pictures of the images that the app keeps of each plugin's, which
    /// its views' nodes show, by the images' ids.
    pictures: BTreeMap<String, Pictures>,
    /// The colors of the themes that the views' previews show, by their
    /// names, resolved as a preview first shows, `None` of the names that
    /// resolve to no theme.
    previews: lokyr_ui_core::paint::Previews,
    /// How many times the previews made the built-in themes, which a
    /// test counts.
    #[cfg(test)]
    pub(crate) built_in_previews_made: usize,
    /// The id of the last image that the app kept.
    last_image: u64,
    /// What the app keeps from idle sleep, as the platform last took it,
    /// with its assertion's name.
    awake: (host::Awake, String),
    /// The modifiers whose double taps the platform watches for the
    /// plugins, as the app gave them last.
    double_taps: Vec<host::Modifier>,
    /// The platform's last answer of the double taps that a notice told,
    /// of the modifiers that it named, which the same answer as the app
    /// becomes active tells not again, so that a notice closed stays
    /// closed until the answer or the modifiers change.
    double_taps_told: Option<(DoubleTaps, Vec<host::Modifier>)>,
    /// The jobs of the packages' service, Sleip's commands that Lokyr's own
    /// plugins start.
    packages: packages::Jobs,
    /// Where the windows of the workspace that a plugin's move of a tab
    /// opened go on the screens, until they show in the platform's.
    placing: BTreeMap<workspace::WindowId, ScreenPoint>,
    /// The size of the content of the window that a tab dropped out of
    /// every window opens, as its window's was, below the titlebar, until
    /// the window shows.
    placing_size: Option<(workspace::TabId, Size)>,
    /// Where the window of tmux's tabs goes on the screens, of each pane
    /// that a start attaches tmux's session again in, as it was, until it
    /// shows.
    tmux_places: BTreeMap<PaneId, ScreenPoint>,
    /// A tab dragged out of its bar, or back in it, until its drop.
    tab_drag: Option<tab_drag::TabDrag<B>>,
    /// The question before quitting, while it waits for its answer.
    quit_ask: Option<AlertId>,
    /// The question before the commands' history is cleared, while it waits
    /// for its answer.
    history_ask: Option<AlertId>,
    /// The alerts of no window, each on its own, until their answers.
    lone_alerts: BTreeSet<AlertId>,
    /// Whether the config in force is the defaults, as the start's file did
    /// not apply.
    config_fell_back: bool,
    /// The updates' checks now and then, on or off, as the platform has
    /// them.
    update_checks: bool,
    /// Whether the app updates itself: a release's build alone, a
    /// development's loading the updater alike, so that both do the same
    /// work as they start, and checking for nothing.
    self_updates: bool,
    /// Whether the system asked to quit, and waits for the answer.
    system_quit: bool,
    /// The environment of the programs that the app starts, which the
    /// start completes with the user's locale.
    environment: Environment,
    /// Where the programs look for the terminfo entry of their `TERM`.
    terminfo_dirs: Vec<PathBuf>,
    /// The memory that the windows' scrollbacks share, which the config
    /// sizes.
    budget: Arc<Budget>,
    /// The quick windows, each with the place that it showed at last, and
    /// whether it shows.
    quick: BTreeMap<WindowId, (lokyr_platform_core::QuickPlace, bool)>,
    /// The config's global keys that the Mac's keyboards have, by the
    /// indices that their presses tell, with the commands that they run,
    /// those that another app holds too.
    global_keys: Vec<(keymap::Combo, Invocation)>,
    /// The measure of the startup, with `--bench startup`: when the first
    /// window's first frame showed, once it did, which the app prints
    /// before it quits.
    startup_bench: Option<Arc<Mutex<StartupBench>>>,
    /// The latency's bench, with `--bench latency`.
    latency_bench: Option<LatencyBench>,
    /// Whether the app was started as a bench, of its startup, its
    /// latency or its output, whatever a bench's end empties: a bench's app
    /// neither keeps nor restores the user's windows, takes no global key,
    /// checks for no update, and quits as its last window closes.
    benched: bool,
    /// The output's bench, with `--bench output`.
    output_bench: Option<OutputBench>,
    /// The size of the output bench's window's content, in points, that
    /// `--window` gives.
    bench_size: Option<Size>,
}

/// The measure of the startup.
#[derive(Debug, Default)]
struct StartupBench {
    /// Whether a frame will tell when it shows.
    asked: bool,
    /// When the first frame showed.
    shown: Option<std::time::SystemTime>,
}

/// What the plugins were told of the pointer: its pane, its cell there,
/// if any, and whether Command was held.
type PointerTold = (PaneId, Option<(u16, i64)>, bool);

impl<B: Backend> App<B> {
    /// An application that draws its windows with `drawing`, or nothing
    /// without it, with `config`, which it reads again from `path`, its
    /// file, when that changes.
    pub fn new(mut drawing: Option<Drawing<B>>, config: Config, path: Option<PathBuf>) -> Self {
        // The interface's font, of the plugins' views.
        if let Some(drawing) = &mut drawing {
            drawing.set_interface(&config.interface);
        }
        let integrated = config.terminal.shell_integration;
        let mut workspace = Workspace::new();
        workspace.set_agent_settings(workspace::AgentSettings {
            done_after: config.agents.done_after.duration(),
            on: !config.agents.programs.is_empty(),
        });
        let mut plugins = Plugins::new();
        // The distribution's plugins, whose manifests read, as the build
        // checked them.
        for registration in registrations() {
            if let Err(error) = plugins.add_registered(registration) {
                eprintln!("lokyr: a built-in plugin's manifest does not read: {error}");
            }
        }
        // A view in every slot, for a build of tests.
        #[cfg(feature = "sample-slots")]
        if let Err(error) = plugins.add_builtin(
            crate::sample::MANIFEST,
            Box::new(crate::sample::SampleSlots::default()),
        ) {
            eprintln!("lokyr: a built-in plugin's manifest does not read: {error}");
        }
        // Two pages of the settings tab, for a build of tests.
        #[cfg(feature = "sample-pages")]
        if let Err(error) = plugins.add_builtin(
            crate::sample_pages::MANIFEST,
            Box::new(crate::sample_pages::SamplePages::default()),
        ) {
            eprintln!("lokyr: a built-in plugin's manifest does not read: {error}");
        }
        // A plugin on a thread of its own that renders without pause, for a
        // build of tests.
        #[cfg(feature = "sample-worker")]
        if let Err(error) = plugins.add_builtin_send(
            crate::sample_worker::MANIFEST,
            Box::new(crate::sample_worker::SampleWorker::default()),
        ) {
            eprintln!("lokyr: a built-in plugin's manifest does not read: {error}");
        }
        let commands = commands(&Texts::new(l10n::SOURCE, &CATALOGS), &plugins);
        let default_bindings = bindings(&plugins, &commands);
        let keymap = Keymap::with_config(default_bindings.clone(), &config.keys);
        let budget = Arc::new(Budget::new(config.scrollback.budget.bytes()));
        Self {
            drawing,
            theme: Theme::builtin(),
            theme_files: ThemeFiles::default(),
            held_themes: environment::resources().map(|resources| resources.join(HELD_THEMES)),
            theme_catalog: std::cell::RefCell::default(),
            waker: None,
            theme_preview: None,
            theme_colors: None,
            theme_parts: BTreeSet::new(),
            theme_parts_new: false,
            session_folders: lokyr_kernel::session_folders::Cache::default(),
            taildrop: taildrop::Taildrop::default(),
            tailnet: lokyr_kernel::tailnet::Cache::default(),
            ssh_folder: std::env::home_dir().map(|home| home.join(".ssh")),
            ssh_hosts: lokyr_kernel::ssh::config::Cache::default(),
            history: lokyr_kernel::history::History::default(),
            completions: lokyr_kernel::completions::Completions::default(),
            cursor_guide: config.cursor.guide,
            notice: notice_card::NoticeCard::default(),
            settings: settings_tab::SettingsTab::default(),
            font_list: std::cell::RefCell::new(None),
            font_preview: None,
            style_preview: Vec::new(),
            program: Program::LoginShell,
            man: None,
            ssh: PathBuf::from("ssh"),
            popup_shell: None,
            lokyr: None,
            config,
            config_file: path.map(|path| ConfigFile {
                path,
                watcher: None,
                changed: Arc::new(AtomicBool::new(false)),
                reading: None,
            }),
            commands,
            texts: Texts::new(l10n::SOURCE, &CATALOGS),
            preferred: Vec::new(),
            plugins,
            keymap,
            default_bindings,
            font_size: None,
            workspace,
            windows: BTreeMap::new(),
            motion_clock: pane_motion::Clock::new(),
            #[cfg(test)]
            animates: false,
            #[cfg(test)]
            cursor_answers: None,
            blink_timer: None,
            label_timer: None,
            tooltip_timer: None,
            deliver_timer: None,
            exit_timer: None,
            bench_deadline: None,
            untitled_timer: None,
            automations: automation::Automations::default(),
            restart_timer: None,
            closed_timer: None,
            popup_timer: None,
            asked_by: None,
            held_run: false,
            kept_closes: BTreeMap::new(),
            installed: None,
            reloads: installed::Reloads::default(),
            decisions: lokyr_pkg_model::permissions::Permissions::default(),
            unwritten_answers: Vec::new(),
            unread_told: Vec::new(),
            permissions_file: None,
            consent_asks: BTreeMap::new(),
            plugin_timer: None,
            scripts: BTreeSet::new(),
            script_asks: BTreeMap::new(),
            tools_ask: None,
            tools_places: tools::Places::default(),
            inline_images: inline_images::InlineImages::default(),
            wallpaper: wallpaper::WindowsImage::default(),
            claude_home: None,
            claude_install: None,
            told_timer: None,
            pane_wakes: BTreeMap::new(),
            ui_events: Vec::new(),
            rendered_slots: false,
            resize_timer: None,
            flash_timer: None,
            access_timer: None,
            scroll_timer: None,
            bar_timer: None,
            page_timer: None,
            command_held: false,
            recording_keys: false,
            editing_text: false,
            pointer_told: None,
            pointer_mods: lokyr_platform_core::Modifiers::NONE,
            viewport_listeners: 0,
            line_listeners: 0,
            pointer_text_changed: false,
            pointer_shifted: false,
            title_timer: None,
            command_looks: BTreeMap::new(),
            title_look: Some(TITLE_LOOK),
            agent_looks: BTreeMap::new(),
            ssh_groups: BTreeMap::new(),
            ssh_changed: false,
            ssh_found: Vec::new(),
            badge: 0,
            notified: std::collections::VecDeque::new(),
            notified_last: 0,
            opened_one: false,
            state: None,
            shell_suggestions_rest: None,
            front: None,
            diagnostics: Diagnostics::default(),
            secure_chosen: false,
            secure_on: false,
            read_only_ticked: None,
            refused_at: None,
            icons: Icons::find(),
            icon_shown: None,
            clipboard_asks: BTreeMap::new(),
            paste_asks: BTreeMap::new(),
            pastes_unconfirmed: false,
            open_asks: BTreeMap::new(),
            theme_asks: BTreeMap::new(),
            new_theme_asks: BTreeMap::new(),
            convert_asks: BTreeMap::new(),
            rename_asks: BTreeMap::new(),
            theme_values: theme_catalog::Previews::default(),
            color_panel: None,
            quick_look: None,
            resolutions: asks::Resolutions::default(),
            importing: false,
            import_asks: BTreeMap::new(),
            links_chosen: (None, None),
            appearance_chosen: None,
            performance: None,
            performance_chosen: None,
            chains: (BTreeMap::new(), Vec::new()),
            plugin_panes: (BTreeMap::new(), std::collections::VecDeque::new()),
            triggered: triggers::Triggered::default(),
            layers: false,
            menu_contexts: Vec::new(),
            menu_enabled: BTreeMap::new(),
            menu_items: Vec::new(),
            menu_bar: Vec::new(),
            keys_told: None,
            launching: true,
            context_window: None,
            menu_selects: None,
            acting: None,
            close_asks: BTreeMap::new(),
            title_asks: BTreeMap::new(),
            note_asks: BTreeMap::new(),
            session_asks: BTreeMap::new(),
            session_fronts: BTreeMap::new(),
            shown_session: None,
            pending_windows: BTreeMap::new(),
            drag_out: None,
            part_asks: BTreeMap::new(),
            text_asks: BTreeMap::new(),
            choice_asks: BTreeMap::new(),
            saves: BTreeMap::new(),
            written: std::sync::Arc::default(),
            pictures: BTreeMap::new(),
            previews: lokyr_ui_core::paint::Previews::new(),
            #[cfg(test)]
            built_in_previews_made: 0,
            last_image: 0,
            awake: (host::Awake::Off, String::new()),
            double_taps: Vec::new(),
            double_taps_told: None,
            packages: packages::Jobs::beside_the_app(),
            placing: BTreeMap::new(),
            placing_size: None,
            tmux_places: BTreeMap::new(),
            tab_drag: None,
            quit_ask: None,
            history_ask: None,
            lone_alerts: BTreeSet::new(),
            config_fell_back: false,
            config_error: None,
            update_checks: false,
            self_updates: Identity::of_build() == Identity::Release,
            system_quit: false,
            environment: {
                let resources = environment::resources();
                let scripts = environment::shell_integration(resources.as_deref());
                Environment {
                    terminfo: environment::terminfo(resources.as_deref()),
                    resources,
                    binaries: environment::binaries(),
                    version: env!("CARGO_PKG_VERSION").to_owned(),
                    shell_integration: scripts.filter(|_| integrated),
                    ..Environment::default()
                }
            },
            terminfo_dirs: programs_terminfo_dirs(),
            budget,
            quick: BTreeMap::new(),
            global_keys: Vec::new(),
            startup_bench: None,
            latency_bench: None,
            benched: false,
            output_bench: None,
            bench_size: None,
        }
    }

    /// The app whose programs learn `version` as Lokyr's, in place of the
    /// crate's: the app's own, with the date of its commit.
    pub fn with_version(mut self, version: &str) -> Self {
        self.environment.version = version.to_owned();
        self
    }

    /// The app that measures its startup, from the process's start to its
    /// first window's first frame on the display, prints it as JSON, and
    /// quits.
    pub fn with_startup_bench(mut self) -> Self {
        self.startup_bench = Some(Arc::default());
        self.benched = true;
        self
    }

    /// The app that measures the latency of its keys, from each press to
    /// the frame that shows what it typed, in a window whose program
    /// echoes them, as a shell does, and prints it as JSON as it quits:
    /// of `keys` that it types itself, and then quits, or of the user's;
    /// with `flood`, beside a window that floods its output.
    pub fn with_latency_bench(mut self, keys: usize, flood: bool) -> Self {
        self.program = Program::command("/bin/sh", ["-c", "stty raw -echo; exec cat"]);
        self.latency_bench = Some(LatencyBench {
            keys,
            flood,
            ..LatencyBench::default()
        });
        self.benched = true;
        self
    }

    /// The app that measures its frames' time on the CPU, by their phases,
    /// as `program`'s output draws in a window of `size` points, or of the
    /// config's columns and rows without one, and prints it as JSON, and
    /// quits, as the program ends.
    pub fn with_output_bench(mut self, program: Program, size: Option<Size>) -> Self {
        self.program = program;
        self.output_bench = Some(OutputBench::default());
        self.bench_size = size;
        self.benched = true;
        self
    }

    /// Ends the output's bench, and the app, failing, when its program
    /// could not start, which then tells no exit.
    fn end_output_bench_unstarted(&mut self, platform: &mut dyn Platform) {
        if self.output_bench.is_none() {
            return;
        }
        let started = self.windows.values().any(|state| {
            self.workspace
                .focused(state.window)
                .is_some_and(lokyr_kernel::workspace::Pane::started)
        });
        if !started {
            eprintln!("lokyr: the output's program cannot start, and so no frames to measure");
            crate::BENCH_FAILED.store(true, Ordering::Relaxed);
            self.output_bench = None;
            self.leave(platform);
        }
    }

    /// Prints the output's report, of `window`'s pixels, once.
    fn end_output_bench(&mut self, platform: &mut dyn Platform, window: WindowId) {
        let Some(bench) = self.output_bench.take() else {
            return;
        };
        let pixels = platform
            .window_size(window)
            .map_or((0, 0), |size| (size.pixels.width, size.pixels.height));
        println!("{}", output_bench::report(&bench.frames, pixels));
    }

    /// Starts the latency's bench, as its window opened: the window that
    /// floods, if it has one, and the first key a moment after, for the
    /// programs to start.
    fn start_latency_bench(&mut self, platform: &mut dyn Platform) {
        let measured = self.windows.keys().next().copied();
        let Some(bench) = &mut self.latency_bench else {
            return;
        };
        bench.window = measured;
        let flood = bench.flood;
        if flood {
            let program = Program::command("/bin/sh", ["-c", "exec yes 'flood flood flood flood'"]);
            self.open_window_running(platform, &program, None, None);
            if let Some(measured) = measured {
                platform.focus_window(measured);
            }
        }
        if let Some(bench) = &mut self.latency_bench
            && bench.keys > 0
        {
            bench.timer = Some(platform.start_timer(Instant::now() + Duration::from_millis(1500)));
        }
    }

    /// The bench's next key, when the last one showed or was given up; or
    /// its end, once it typed them all.
    fn latency_step(&mut self, platform: &mut dyn Platform) {
        let now = Instant::now();
        let Some(bench) = &mut self.latency_bench else {
            return;
        };
        bench.timer = None;
        if bench
            .typed_at
            .is_some_and(|typed| now.duration_since(typed) > latency::GIVE_UP)
        {
            bench.pending = None;
            bench.typed_at = None;
        }
        let waiting = bench.pending.is_some() || bench.typed_at.is_some();
        if bench.sent < bench.keys {
            if !waiting && let Some(window) = bench.window {
                let (code, letter) = latency::key_of(bench.sent);
                platform.post_key(window, code, &letter.to_string());
                bench.typed_at = Some(now);
                bench.sent += 1;
            }
            let pause = latency::pause(bench.sent);
            bench.timer = Some(platform.start_timer(now + pause));
            return;
        }
        if waiting {
            bench.timer = Some(platform.start_timer(now + Duration::from_millis(50)));
            return;
        }
        self.end_latency_bench(platform);
        self.leave(platform);
    }

    /// Prints the latency's report, once; of keys that it typed and none
    /// showed in a frame whose time the display told, as on a display that
    /// tells none, it says so.
    fn end_latency_bench(&mut self, platform: &mut dyn Platform) {
        let Some(bench) = self.latency_bench.take() else {
            return;
        };
        let refresh = bench
            .window
            .and_then(|window| platform.refresh_interval(window))
            .unwrap_or(Duration::from_micros(16_667));
        let samples = bench
            .samples
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        let phases = bench
            .phases
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone();
        if bench.keys > 0 && samples.is_empty() {
            eprintln!("lokyr: no frame showed on the display, and so no latency to measure");
        }
        println!(
            "{}",
            latency::report(&samples, &phases, refresh, bench.flood, bench.keys)
        );
    }

    /// Ends the startup's bench, and the latency's of the keys that it types,
    /// as the display showed no frame of them in [`BENCH_DEADLINE`], as on
    /// a display asleep or a machine without one: each says so, the
    /// latency's report of no samples, and the app quits. The latency of
    /// the user's own keys, or of keys that showed, goes on.
    fn give_up_benches(&mut self, platform: &mut dyn Platform) {
        let seconds = BENCH_DEADLINE.as_secs();
        if self.startup_bench.take().is_some() {
            eprintln!(
                "lokyr: no frame showed on the display in {seconds} s, and so no startup to measure"
            );
            self.leave(platform);
            return;
        }
        let shown = self.latency_bench.as_ref().is_none_or(|bench| {
            bench.keys == 0
                || !bench
                    .samples
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .is_empty()
        });
        if !shown {
            eprintln!("lokyr: no frame showed on the display in {seconds} s");
            self.end_latency_bench(platform);
            self.leave(platform);
        }
    }

    /// Prints the startup's measure and quits, once the first frame
    /// showed; quits at once without a drawing, which shows no frame.
    fn end_startup_bench(&mut self, platform: &mut dyn Platform) {
        let Some(bench) = &self.startup_bench else {
            return;
        };
        if self.drawing.is_none() {
            eprintln!("lokyr: no frame shows without a GPU, and so no startup to measure");
            self.startup_bench = None;
            self.leave(platform);
            return;
        }
        let (asked, shown) = {
            let bench = bench.lock().unwrap_or_else(PoisonError::into_inner);
            (bench.asked, bench.shown)
        };
        let Some(shown) = shown else {
            // The display skipped the frame: the windows draw again, whole.
            if !asked {
                for (&window, state) in &mut self.windows {
                    state.shown = None;
                    platform.request_frame(window);
                }
            }
            return;
        };
        let started = platform.process_started();
        let Some(elapsed) = started.and_then(|started| shown.duration_since(started).ok()) else {
            eprintln!("lokyr: the process's start cannot be read, and so the startup");
            self.startup_bench = None;
            self.leave(platform);
            return;
        };
        println!(
            "{{\"pid\":{},\"first_frame_ms\":{:.1}}}",
            std::process::id(),
            elapsed.as_secs_f64() * 1000.0
        );
        self.startup_bench = None;
        self.leave(platform);
    }

    /// The app, with `plugin` of `manifest`, as a built-in one, after the
    /// others.
    #[cfg(test)]
    fn with_builtin(mut self, manifest: &str, plugin: Box<dyn plugins::Plugin>) -> Self {
        let before = self.tab_bar_providers();
        if let Err(error) = self.plugins.add_builtin(manifest, plugin) {
            eprintln!("lokyr: {error}");
        }
        self.take_tab_bar(&before);
        self
    }

    /// The plugins' names.
    #[cfg(test)]
    fn tab_bar_providers(&self) -> Vec<String> {
        self.plugins.names().map(str::to_owned).collect()
    }

    /// A test's plugin of a tab bar, added since `before`, of the plugins'
    /// names, shows it, as the config would choose it, unless the config
    /// chooses another.
    #[cfg(test)]
    fn take_tab_bar(&mut self, before: &[String]) {
        let added = self.plugins.names().find(|name| {
            !before.iter().any(|known| known == name)
                && self.plugins.manifest(name).is_some_and(|manifest| {
                    manifest
                        .contributes
                        .slots
                        .iter()
                        .any(|slot| slot == "tab-bar")
                })
        });
        if self.config.slots.tab_bar.is_none() {
            self.config.slots.tab_bar = added.map(str::to_owned);
        }
    }

    /// The app, with the plugin of `registration`, as a built-in one of a
    /// distribution, after the others.
    #[cfg(test)]
    fn with_registration(mut self, registration: plugins::Registration) -> Self {
        if let Err(error) = self.plugins.add_registered(registration) {
            eprintln!("lokyr: {error}");
        }
        self
    }

    /// The app, with `plugin` of `manifest`, as a built-in one of the
    /// thread that its manifest asks for, after the others.
    #[cfg(test)]
    fn with_builtin_send(
        mut self,
        manifest: &str,
        plugin: Box<dyn plugins::Plugin + Send>,
    ) -> Self {
        let before = self.tab_bar_providers();
        if let Err(error) = self.plugins.add_builtin_send(manifest, plugin) {
            eprintln!("lokyr: {error}");
        }
        self.take_tab_bar(&before);
        self
    }

    /// The app, whose packages' service runs `sleip`, or none.
    #[cfg(test)]
    fn with_sleip(mut self, sleip: Option<PathBuf>) -> Self {
        self.packages.sleip = sleip;
        self.packages.env.clear();
        self
    }

    /// The app, with `plugin` of `manifest`, as a third party's, of what
    /// its manifest declares, after the others.
    #[cfg(test)]
    fn with_declared(mut self, manifest: &str, plugin: Box<dyn plugins::Plugin>) -> Self {
        let declared = match lokyr_pkg_model::manifest::Manifest::parse(manifest) {
            Ok(declared) => declared,
            Err(error) => panic!("{error}"),
        };
        if let Err(error) = self.plugins.add_declared(declared, plugin) {
            eprintln!("lokyr: {error}");
        }
        self
    }

    /// The app, with `plugin`, by its `name`, after the built-in ones.
    #[cfg(test)]
    fn with_plugin(mut self, name: &str, plugin: Box<dyn plugins::Plugin>) -> Self {
        if let Err(error) = self.plugins.add(name, plugin) {
            eprintln!("lokyr: {error}");
        }
        self
    }

    /// The app, whose notices start with those of `diagnostics`, as a
    /// config that does not read as the app starts.
    pub fn with_diagnostics(mut self, diagnostics: Diagnostics) -> Self {
        // A notice of the config at the start tells that the config in
        // force is the defaults, of a file that did not apply.
        self.config_fell_back = diagnostics.tells(&About::Config);
        self.diagnostics = diagnostics;
        // What is wrong with it, for the settings.
        if self.config_fell_back
            && let Some(file) = &self.config_file
            && let Err(error) = Config::read(&file.path)
        {
            self.config_error = Some(problem_of(&error));
        }
        self
    }

    /// The app, which keeps the directory of the last window that closed in
    /// `state`, its state's directory, for the next start, and the commands
    /// that the shells ran.
    pub fn with_state(mut self, state: Option<PathBuf>) -> Self {
        self.history = lokyr_kernel::history::History::new(state.as_deref());
        self.environment.shell_suggestions =
            state.as_ref().map(|state| state.join(suggestions::REST));
        self.environment.shell_completions = state.as_ref().and_then(|_| {
            // A folder of this app's alone, whatever others its process
            // makes at the same moment, under the system's temporary one, as
            // a socket's path is short.
            static MADE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
            let since =
                std::time::SystemTime::now().duration_since(std::time::SystemTime::UNIX_EPOCH);
            let folder = format!(
                "lokyr-{}-{:x}-{}",
                std::process::id(),
                since.unwrap_or_default().as_nanos(),
                MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            );
            self.completions
                .set_shells(std::env::temp_dir().join(folder))
        });
        self.state = state;
        self
    }

    /// The app, which adds the plugins that Sleip installed as it starts:
    /// those of the lockfile `lock`, of their packages in `store`.
    pub fn with_installed(mut self, lock: PathBuf, store: lokyr_pkg_model::store::Store) -> Self {
        let permissions = lock.with_file_name(lokyr_pkg_model::permissions::FILE);
        self.installed = Some(installed::Installed {
            lock,
            store,
            permissions,
        });
        self
    }

    /// The app, whose windows run `program` rather than the login shell;
    /// its titles take no last look after a burst of output, whose timer
    /// the tests of the other timers would count, but where a test gives
    /// them one.
    #[cfg(test)]
    fn with_program(mut self, program: Program) -> Self {
        self.program = program;
        self.title_look = None;
        self
    }

    /// The app, whose programs find its resources in `resources`.
    #[cfg(test)]
    fn with_resources(mut self, resources: Option<PathBuf>) -> Self {
        self.environment.resources = resources;
        self
    }

    /// The pane of `window`.
    #[cfg(test)]
    fn pane(&self, window: WindowId) -> &Pane {
        let shown = self.windows[&window].window;
        self.workspace.focused(shown).expect("the window's pane")
    }

    /// The pane that has `window`'s keyboard: its active tab's active one.
    fn focused(&self, window: WindowId) -> Option<PaneId> {
        self.workspace
            .active_pane(self.windows.get(&window)?.window)
    }

    /// The app, whose icon's variants are `icons`.
    #[cfg(test)]
    fn with_icons(mut self, icons: Option<Icons>) -> Self {
        self.icons = icons;
        self
    }

    /// Reads the config file again: a valid config applies whole, and an
    /// invalid one changes nothing, as the log tells.
    fn reload(&mut self, platform: &mut dyn Platform) {
        let Some(file) = &mut self.config_file else {
            return;
        };
        if file
            .watcher
            .as_ref()
            .is_none_or(|watcher| watcher.is_stale(&file.path))
        {
            file.watch(platform);
        }
        match Config::read(&file.path) {
            Ok(config) => {
                // A file that reads again: the settings are its own.
                if self.config_error.take().is_some() {
                    self.plugins.post(plugins::Event::SettingsChanged);
                }
                self.apply(platform, config);
            }
            Err(error) => {
                // The settings tell what is wrong with it, and write nothing.
                let problem = problem_of(&error);
                if self.config_error.as_ref() != Some(&problem) {
                    self.config_error = Some(problem);
                    self.plugins.post(plugins::Event::SettingsChanged);
                }
                let text =
                    format!("{error}; none of the config applies, and the one in force stays");
                let diagnostic = Diagnostic::new(Code::InvalidConfig, text, About::Config);
                self.report(platform, diagnostic);
            }
        }
    }

    /// Tells the config's `[keys]` entries of the same keys written two
    /// ways, the first in the notice and every one in the log, or takes
    /// their notice away where the config has none.
    fn tell_keys(&mut self, platform: &mut dyn Platform) {
        let Some((first, rest)) = self.config.told.split_first() else {
            return self.resolve(platform, &About::Keys);
        };
        for told in rest {
            eprintln!("lokyr: {told}");
        }
        let more = match rest.len() {
            0 => String::new(),
            count => format!(", and {count} more in the log"),
        };
        let text = format!("{first}{more}");
        self.report(
            platform,
            Diagnostic::new(Code::InvalidConfig, text, About::Keys),
        );
    }

    /// Tells the config's triggers that are wrong, the first in the notice
    /// and every one in the log, or takes their notice away where the
    /// config has none.
    fn tell_triggers(&mut self, platform: &mut dyn Platform) {
        let Some((first, rest)) = self.config.triggers_told.split_first() else {
            return self.resolve(platform, &About::Triggers);
        };
        for told in rest {
            eprintln!("lokyr: {told}");
        }
        let more = match rest.len() {
            0 => String::new(),
            count => format!(", and {count} more in the log"),
        };
        let text = format!("{first}{more}");
        self.report(
            platform,
            Diagnostic::new(Code::InvalidConfig, text, About::Triggers),
        );
    }

    /// Checks the plugins' sections of the config against their schemas,
    /// which tell what they refused and ignored in notices of their own,
    /// in place of those of the config before.
    fn configure_plugins(&mut self, platform: &mut dyn Platform) {
        let notices = self.plugins.configure(&self.config.plugins);
        if self
            .diagnostics
            .resolve_all(|about| matches!(about, About::PluginConfig(_)))
        {
            self.request_frames(platform);
        }
        for notice in notices {
            let diagnostic = Diagnostic::new(
                Code::InvalidConfig,
                notice.text,
                About::PluginConfig(notice.namespace),
            );
            self.report(platform, diagnostic);
        }
        // The sections that are plugins' now, which the file still has.
        for (namespace, told) in self.config.moved.clone() {
            let diagnostic = Diagnostic::new(
                Code::InvalidConfig,
                told.to_string(),
                About::PluginConfig(namespace),
            );
            self.report(platform, diagnostic);
        }
    }

    /// Takes the notice about `about` away, as a fix does.
    fn resolve(&mut self, platform: &mut dyn Platform, about: &About) {
        if self.diagnostics.resolve(about) {
            self.request_frames(platform);
        }
    }

    /// Where the app finds themes: the themes' folder beside the config
    /// file, and the folder of those that it holds.
    pub(super) fn theme_places(&self) -> theme_catalog::Places {
        theme_catalog::Places {
            folder: self
                .config_file
                .as_ref()
                .and_then(|file| themes::directory(&file.path)),
            held: self.held_themes.clone(),
        }
    }

    /// Loads the themes that `[theme]` names, of the themes' folder beside
    /// the config file, held or built in: they take the place of those in
    /// force,
    /// whose notice goes, the panes and the views taking their colors; an
    /// error tells itself, with its line, and the themes in force stay. The
    /// files looked for are watched, those of an error too, so that the
    /// file that fixes it loads.
    fn load_themes(&mut self, platform: &mut dyn Platform) {
        let places = self.theme_places();
        let directory = places.folder.clone();
        let builtins = [ui_theme::light_spec(), ui_theme::dark_spec()];
        let config = &self.config.theme;
        let mut paths = Vec::new();
        let mut resolved = Vec::new();
        let mut colors: Vec<ThemeColors> = Vec::new();
        let mut errors = Vec::new();
        let mut notices = Vec::new();
        // A picker's preview in place of the appearance in force's.
        let mut names = [config.light.clone(), config.dark.clone()];
        if let Some(preview) = &self.theme_preview {
            match platform.appearance() {
                Appearance::Light => names[0] = preview.clone(),
                Appearance::Dark => names[1] = preview.clone(),
            }
        }
        for name in &names {
            match places.resolve(name, &builtins) {
                Ok(mut theme) => {
                    colors.push((
                        theme.theme.terminal.clone(),
                        theme.theme.tokens.clone(),
                        self.theme_values
                            .of(name)
                            .map(|(color, value)| (color.to_owned(), value.to_owned()))
                            .collect(),
                    ));
                    // The colors shown before they are written.
                    for (color, value) in self.theme_values.of(name) {
                        if let Err(why) = themes::with_value(&mut theme.theme, color, value) {
                            eprintln!("lokyr: {why}");
                        }
                    }
                    paths.extend(theme.files);
                    // Once each, of a theme of both appearances.
                    for notice in theme.notices {
                        if !notices.contains(&notice) {
                            notices.push(notice);
                        }
                    }
                    resolved.push(theme.theme);
                }
                Err(error) => {
                    paths.extend(theme_catalog::fixing(directory.as_deref(), name, &error));
                    errors.push(error);
                }
            }
        }
        // The themes that the views' parts name, as they resolve now: their
        // files watched too, a name of no theme's in the folder among them,
        // and the windows that show them drawn anew as they change.
        let shown: BTreeSet<String> = self
            .windows
            .values()
            .flat_map(|state| chrome::parts_shown(&state.chrome))
            .collect();
        let mut parts = BTreeMap::new();
        let mut part_colors = BTreeMap::new();
        for name in &shown {
            match places.resolve(name, &builtins) {
                Ok(mut theme) => {
                    part_colors.insert(
                        name.clone(),
                        (
                            theme.theme.terminal.clone(),
                            theme.theme.tokens.clone(),
                            self.theme_values
                                .of(name)
                                .map(|(color, value)| (color.to_owned(), value.to_owned()))
                                .collect(),
                        ),
                    );
                    for (color, value) in self.theme_values.of(name) {
                        let _ = themes::with_value(&mut theme.theme, color, value);
                    }
                    paths.extend(theme.files);
                    parts.insert(name.clone(), self.themed(&theme.theme));
                }
                Err(error) => {
                    paths.extend(theme_catalog::fixing(directory.as_deref(), name, &error));
                }
            }
        }
        self.theme_parts = shown;
        self.theme_parts_new = false;
        if parts != self.previews.parts {
            let before = std::mem::replace(&mut self.previews.parts, parts);
            for (&window, state) in &mut self.windows {
                if chrome::parts_shown(&state.chrome)
                    .iter()
                    .any(|name| before.get(name) != self.previews.parts.get(name))
                {
                    state.views_changed = true;
                    platform.request_frame(window);
                }
            }
        }
        // A part's theme whose colors changed, which the plugins hear, as
        // one of those in force; one that a part newly names tells nothing.
        let parts_recolored = self.theme_colors.as_ref().is_some_and(|(_, before)| {
            part_colors
                .iter()
                .any(|(name, colors)| before.get(name).is_some_and(|before| before != colors))
        });
        paths.sort();
        paths.dedup();
        // The watches at the launch's end, after the first windows show.
        if self.launching {
            self.theme_files.waiting = Some(paths);
        } else {
            self.theme_files.waiting = None;
            self.theme_files.watch(platform, paths);
        }
        if let Some(error) = errors.into_iter().next() {
            if let Some((_, kept)) = &mut self.theme_colors {
                *kept = part_colors;
            }
            if parts_recolored {
                self.plugins.post(plugins::Event::ThemeChanged);
            }
            let text = format!("{error}; the themes in force stay");
            let diagnostic = Diagnostic::new(Code::InvalidConfig, text, About::Theme);
            self.report(platform, diagnostic);
            return;
        }
        // What colors nothing, told, the first in the notice and every one
        // in the log; the rest of the themes in force.
        match notices.split_first() {
            Some((first, rest)) => {
                for notice in rest {
                    eprintln!("lokyr: {notice}");
                }
                let more = match rest.len() {
                    0 => String::new(),
                    count => format!(", and {count} more in the log"),
                };
                let text = format!("{first}{more}; the rest of the theme is in force");
                let diagnostic = Diagnostic::new(Code::InvalidConfig, text, About::Theme);
                self.report(platform, diagnostic);
            }
            None => self.resolve(platform, &About::Theme),
        }
        // The previews of the themes loaded, of their files as they are
        // now, as a saved file changes them.
        let mut changed = BTreeSet::new();
        for (name, spec) in names.iter().zip(&resolved) {
            let colors = Some(lokyr_ui_core::paint::PreviewColors::of(&spec.terminal));
            if self.previews.contains_key(name) && self.previews.get(name) != Some(&colors) {
                self.previews.insert(name.clone(), colors);
                changed.insert(name.clone());
            }
        }
        self.previews_changed(platform, &changed);
        // The plugins hear a change of the colors once: of the panes' and
        // the interface's, as the appearance's change tells it, or of those
        // that nothing draws yet, as `link`, and of a file's value that one
        // shown before it was written showed already.
        let recolored = self
            .theme_colors
            .replace((colors.clone(), part_colors))
            .is_some_and(|(before, _)| before != colors)
            || parts_recolored;
        let theme = Theme::of(&resolved[0], &resolved[1]);
        if theme != self.theme {
            self.theme = theme;
            let appearance = platform.appearance();
            self.appearance_changed(platform, appearance);
        } else if recolored {
            self.plugins.post(plugins::Event::ThemeChanged);
        }
    }

    /// What a view's part draws of the theme `theme`: its tokens, of its
    /// terminal's background and foreground, opaque, and its terminal's
    /// specimen.
    fn themed(&self, theme: &themes::Theme) -> lokyr_ui_core::paint::Themed {
        let variant = lokyr_ui_core::theme::Variant::of(theme);
        let (bg, fg) = (variant.colors.background, variant.colors.foreground);
        let mut tokens = variant.tokens.clone();
        tokens.set(
            "terminal.bg",
            lokyr_render_core::Color::from_rgb8(bg.r, bg.g, bg.b),
        );
        tokens.set(
            "terminal.fg",
            lokyr_render_core::Color::from_rgb8(fg.r, fg.g, fg.b),
        );
        lokyr_ui_core::paint::Themed {
            tokens,
            dark: themes::rules::is_dark(&theme.terminal),
            specimen: self.specimen(&variant),
        }
    }

    /// The terminal's specimen of `variant`, of the config's text.
    pub(super) fn specimen(
        &self,
        variant: &lokyr_ui_core::theme::Variant,
    ) -> lokyr_ui_core::specimen::Specimen {
        lokyr_ui_core::specimen::Specimen {
            colors: variant.colors.clone(),
            selection: variant.selection,
            matches: variant.match_colors(),
            labels: variant.label_colors(),
            text: TextLook {
                config: self.config.text,
                blink_shown: true,
                minimum_contrast: self.config.theme.minimum_contrast.value(),
                cursor_guide: variant.tokens.get("cursor.guide"),
                annotation: variant.tokens.get("annotation"),
            },
            cursor: lokyr_ui_core::pane::CursorLook {
                shape: lokyr_render_core::CursorShape::Block,
                thickness: 2,
                length: 1.0,
            },
        }
    }

    /// Keeps the themes of `names` that the parts of the views that a
    /// render gave name, as they resolve now, of the values shown before
    /// they are written: one that the app does not keep yet, whose files
    /// the next frame watches.
    pub(super) fn keep_parts(&mut self, names: Vec<String>) {
        for name in names {
            if self.theme_parts.contains(&name) {
                continue;
            }
            let builtins = [ui_theme::light_spec(), ui_theme::dark_spec()];
            if let Ok(mut theme) = self.theme_places().resolve(&name, &builtins) {
                for (color, value) in self.theme_values.of(&name) {
                    let _ = themes::with_value(&mut theme.theme, color, value);
                }
                let themed = self.themed(&theme.theme);
                self.previews.parts.insert(name.clone(), themed);
            }
            self.theme_parts.insert(name);
            self.theme_parts_new = true;
        }
    }

    /// Keeps the colors of the themes of `names` that the views' previews
    /// show, of the themes' folder beside the config file, held or built
    /// in, as `[theme]`'s themes resolve, once each: a name of no theme
    /// keeps none, and its preview draws nothing, until the themes' list
    /// changes. Every frame asks, so that one of no new name does nothing.
    pub(super) fn keep_previews(&mut self, names: Vec<String>) {
        let (built_in, read): (Vec<String>, Vec<String>) = names
            .into_iter()
            .filter(|name| !self.previews.contains_key(name))
            .partition(|name| [themes::LIGHT, themes::DARK].contains(&name.as_str()));
        if built_in.is_empty() && read.is_empty() {
            return;
        }
        let places = self.theme_places();
        // The folder's and the held ones of the read off the main thread,
        // which their previews show as placeholders until it gives their
        // colors; of no theme where a read that ended colored them not.
        if !read.is_empty() {
            let mut catalog = self.theme_catalog.borrow_mut();
            if catalog.finished() {
                for name in read {
                    self.previews.insert(name, None);
                }
            } else {
                catalog.refresh(places.clone(), self.waker.as_ref(), Instant::now());
            }
        }
        // The built-in ones here, of no file, made for a new one alone, as
        // the themes' rules make them dear.
        if built_in.is_empty() {
            return;
        }
        #[cfg(test)]
        {
            self.built_in_previews_made += 1;
        }
        let builtins = [ui_theme::light_spec(), ui_theme::dark_spec()];
        for name in built_in {
            let colors = places
                .resolve(&name, &builtins)
                .ok()
                .map(|theme| lokyr_ui_core::paint::PreviewColors::of(&theme.theme.terminal));
            self.previews.insert(name, colors);
        }
    }

    /// Takes the parts of the themes' read off the main thread: a list that
    /// changed, which the plugins that subscribe hear, and which the names
    /// of no theme wait for anew; the colors that the previews draw; and
    /// the read's end, the names that it colored not being of no theme.
    /// The windows whose previews show colors that changed draw anew.
    pub(super) fn take_themes(&mut self, platform: &mut dyn Platform) {
        let parts = self.theme_catalog.borrow_mut().take();
        let mut changed: BTreeSet<String> = BTreeSet::new();
        for part in parts {
            match part {
                theme_catalog::Part::Listed(list) => {
                    let mut catalog = self.theme_catalog.borrow_mut();
                    let new = catalog.listed.as_ref() != Some(&list);
                    catalog.listed = Some(list);
                    drop(catalog);
                    if new {
                        self.plugins.post(plugins::Event::ThemesChanged);
                        self.previews.retain(|_, colors| colors.is_some());
                    }
                }
                theme_catalog::Part::Colors(colors) => {
                    for (name, terminal) in colors {
                        let colors = Some(lokyr_ui_core::paint::PreviewColors::of(&terminal));
                        if self.previews.get(&name) != Some(&colors) {
                            self.previews.insert(name.clone(), colors);
                            changed.insert(name);
                        }
                    }
                }
                theme_catalog::Part::Ended => {
                    let shown: BTreeSet<String> = self
                        .windows
                        .values()
                        .flat_map(|state| chrome::previews_shown(&state.chrome))
                        .collect();
                    for name in shown {
                        if !self.previews.contains_key(&name) {
                            self.previews.insert(name.clone(), None);
                            changed.insert(name);
                        }
                    }
                }
            }
        }
        self.previews_changed(platform, &changed);
    }

    /// Draws anew the windows whose previews show a theme of `changed`.
    fn previews_changed(&mut self, platform: &mut dyn Platform, changed: &BTreeSet<String>) {
        if changed.is_empty() {
            return;
        }
        for (&window, state) in &mut self.windows {
            if chrome::previews_shown(&state.chrome)
                .iter()
                .any(|name| changed.contains(name))
            {
                state.views_changed = true;
                platform.request_frame(window);
            }
        }
    }

    /// Tells what the font lacks of the config's, or takes the notice of
    /// what it lacked away.
    fn tell_font(&mut self, platform: &mut dyn Platform) {
        let Some(drawing) = &self.drawing else {
            return;
        };
        match drawing.missing() {
            Some(text) => self.report(
                platform,
                Diagnostic::new(Code::Unavailable, text, About::Font),
            ),
            None => self.resolve(platform, &About::Font),
        }
    }

    /// Tells that no terminfo entry describes the `TERM` of the config,
    /// where the programs look, or takes the notice of it away.
    fn tell_term(&mut self, platform: &mut dyn Platform) {
        match undescribed(
            &self.config.terminal.term,
            &self.environment,
            &self.terminfo_dirs,
        ) {
            Some(text) => {
                self.report(
                    platform,
                    Diagnostic::new(Code::Unavailable, text, About::Term),
                );
            }
            None => self.resolve(platform, &About::Term),
        }
    }

    /// Takes `config` in place of the one in force, whole, in every window;
    /// or nothing of it, if its font fails.
    fn apply(&mut self, platform: &mut dyn Platform, config: Config) {
        // A config saved again, whatever it changed, starts the triggers
        // that paused again.
        if self.triggered.start_again() && config.triggers_told.is_empty() {
            self.resolve(platform, &About::Triggers);
        }
        if config == self.config {
            // The plugins' sections of the same values moved, as lines above
            // them came or went: their notices tell their new places.
            let check = config.updates.check;
            let moved = !config.plugins.same_places(&self.config.plugins);
            self.config.plugins = config.plugins;
            if moved {
                self.configure_plugins(platform);
            }
            self.resolve(platform, &About::Config);
            self.settle_update_checks(platform, check);
            self.settle_wallpaper(platform);
            return;
        }
        let font_changed = config.font != self.config.font;
        // A family or a style that a picker previews ends as the config's
        // font changes.
        if font_changed {
            self.font_preview = None;
            self.style_preview.clear();
        }
        if font_changed
            && let Some(drawing) = &mut self.drawing
            && let Err(error) = drawing.set_font(sized(&config.font, self.font_size))
        {
            let text = format!("{error}; none of the config applies, and the one in force stays");
            let diagnostic = Diagnostic::new(Code::InvalidConfig, text, About::Config);
            self.report(platform, diagnostic);
            return;
        }
        // The plugins that read the settings hear that they changed, of a
        // config that applies.
        self.plugins.post(plugins::Event::SettingsChanged);
        self.resolve(platform, &About::Config);
        if font_changed {
            self.tell_font(platform);
        }
        if config.interface != self.config.interface
            && let Some(drawing) = &mut self.drawing
        {
            drawing.set_interface(&config.interface);
            for &window in self.windows.keys() {
                platform.request_frame(window);
            }
        }
        let icon_changed = config.app.icon != self.config.app.icon;
        let language_changed = config.app.language != self.config.app.language;
        let appearance_changed = config.app.appearance != self.config.app.appearance;
        let keys_changed = config.keys != self.config.keys;
        let shortcut_changed = config.window.title_shortcut != self.config.window.title_shortcut;
        let remember_changed = config.window.remember_frame != self.config.window.remember_frame;
        let performance_changed =
            config.debug.performance_overlay != self.config.debug.performance_overlay;
        let term_changed = config.terminal.term != self.config.terminal.term;
        // Scrolling by pixels turned off leaves no pane a share of a row,
        // nor a wheel's glide, nor a trackpad's ease.
        let smooth_off = self.config.window.smooth_scroll && !config.window.smooth_scroll;
        let themes_changed = config.theme.light != self.config.theme.light
            || config.theme.dark != self.config.theme.dark;
        self.settle_update_checks(platform, config.updates.check);
        if keys_changed {
            self.keymap = Keymap::with_config(self.default_bindings.clone(), &config.keys);
        }
        let plugins_changed =
            config.plugins != self.config.plugins || config.moved != self.config.moved;
        // The shells' integration, as the config has it, of the panes that
        // start from now.
        if config.terminal.shell_integration != self.config.terminal.shell_integration {
            self.environment.shell_integration = config
                .terminal
                .shell_integration
                .then(|| environment::shell_integration(self.environment.resources.as_deref()))
                .flatten();
        }
        if config.cursor.guide != self.config.cursor.guide {
            self.cursor_guide = config.cursor.guide;
            platform.set_command_checked(CURSOR_GUIDE, self.cursor_guide);
        }
        // A new opacity or blur shows in every window, those shown opaque
        // too, as the config's new values are what it asks to see.
        let translucency_changed = config.window.background_opacity
            != self.config.window.background_opacity
            || config.window.background_blur != self.config.window.background_blur;
        if translucency_changed {
            for state in self.windows.values_mut() {
                state.opaque = false;
            }
        }
        let told = config.told != self.config.told;
        let triggers_told = config.triggers_told != self.config.triggers_told;
        // The panes match the new triggers from the lines that complete
        // now.
        if config.triggers != self.config.triggers {
            let triggers = config.triggers.compiled();
            for pane in self.workspace.panes() {
                pane.set_triggers(triggers.clone());
            }
        }
        let agents = std::mem::replace(&mut self.config, config).agents;
        if told {
            self.tell_keys(platform);
        }
        if triggers_told {
            self.tell_triggers(platform);
        }
        if self.config.agents != agents {
            self.apply_agents(platform, &agents);
        }
        if translucency_changed {
            let front = platform.focused_window();
            self.show_opacity(platform, front);
        }
        // The plugins take their sections, and hear of their changes; those
        // that their sections turn off stop, and those turned on again
        // start.
        if plugins_changed {
            self.configure_plugins(platform);
            for error in self.with_plugins(platform, Plugins::activate) {
                eprintln!("lokyr: {error}");
            }
            self.after_plugins(platform);
        }
        if term_changed {
            self.tell_term(platform);
        }
        if themes_changed {
            self.load_themes(platform);
        }
        self.settle_wallpaper(platform);
        // The open windows keep their frames, or not, as the user moves or
        // resizes them from now; a man page's never does.
        if remember_changed {
            for (&window, state) in &self.windows {
                if self.quick.contains_key(&window) {
                    continue;
                }
                let remember = self.config.window.remember_frame && state.page.is_none();
                platform.set_window_remember(window, remember);
            }
        }
        let (left, right) = self.config.keyboard.option_as_meta.sides();
        platform.set_option_as_meta(left, right);
        platform.set_press_and_hold(self.config.keyboard.press_and_hold);
        // The open windows take the settings for their output to come;
        // their programs keep the `TERM` that they started with.
        let terminal = &self.config.terminal;
        let widths = terminal.widths();
        self.budget.set_limit(self.config.scrollback.budget.bytes());
        for pane in self.workspace.panes() {
            pane.set_scroll_on_output(self.config.scrollback.scroll_on_output);
            pane.set_clipboard_reads(self.config.clipboard.read == ClipboardRead::Ask);
            pane.set_width_tables(widths.tables, widths.ambiguous_wide);
            pane.set_normalization(terminal.normalization.form());
            pane.set_scrollback_limit(self.config.scrollback.limit.bytes());
            if smooth_off {
                pane.drop_fraction();
            }
        }
        if smooth_off {
            for (&window, state) in &mut self.windows {
                state.mouse.glide = None;
                state.mouse.ease = None;
                platform.request_frame(window);
            }
        }
        if icon_changed {
            self.show_icon(platform);
        }
        if appearance_changed {
            self.appearance_chosen = None;
            self.show_appearance(platform);
        }
        if performance_changed {
            self.performance_chosen = None;
            self.show_performance(platform);
        }
        if language_changed {
            self.texts = texts(&self.config.app.language, &self.preferred);
            self.commands = commands(&self.texts, &self.plugins);
            self.set_menu(platform);
            // The plugins' views too, whose texts are those of their last
            // render, as the tab bar's tooltips.
            self.render_views(platform);
        } else if keys_changed || shortcut_changed {
            // The windows' keys too, which the titlebar shows as the config
            // says.
            self.set_menu(platform);
        }
        if keys_changed {
            self.take_global_keys(platform);
        }
        for &window in self.windows.keys() {
            platform.request_frame(window);
        }
    }

    /// Opens the About panel, the platform's own of the app's version, build
    /// and copyright, with its credits: the project's site, the license, the
    /// repository, and, in a bundle, the notices of the licenses of what it
    /// includes.
    fn show_about(&mut self, platform: &mut dyn Platform) {
        let mut credits = vec![
            AboutLine {
                text: self.texts.text("about-site"),
                link: platform.resolve_target(SITE).ok(),
            },
            AboutLine {
                text: self.texts.text("about-license"),
                link: None,
            },
            AboutLine {
                text: self.texts.text("about-repository"),
                link: platform.resolve_target(REPOSITORY).ok(),
            },
        ];
        let licenses = self
            .environment
            .resources
            .as_ref()
            .map(|resources| resources.join("licenses"))
            .filter(|licenses| licenses.is_dir());
        if let Some(licenses) = licenses {
            credits.push(AboutLine {
                text: self.texts.text("about-licenses"),
                link: platform.resolve_target(&licenses.to_string_lossy()).ok(),
            });
        }
        platform.show_about(&AboutPanel { credits });
    }

    /// Opens a new issue of the repository in the browser, which tells
    /// the app's version and the system's, and asks what happened.
    fn report_issue(&mut self, platform: &mut dyn Platform) {
        let url = issue_url(&self.environment.version, &platform.system_version());
        let opened = platform
            .resolve_target(&url)
            .and_then(|target| platform.open(&target));
        if let Err(error) = opened {
            eprintln!("lokyr: the page of a new issue does not open, {error}");
        }
    }

    /// Starts the app's updates, where it can update itself, with the
    /// config's checks now and then, once the first window has opened, as
    /// the updater loads out of its way; the menu's item is dimmed where it
    /// cannot. The benches leave the updater alone, as its checks would
    /// reach the network while they measure.
    fn start_updates(&mut self, platform: &mut dyn Platform) {
        let benched = self.benched;
        // Off where the config in force is the defaults of a file that did
        // not apply, which may have turned them off.
        self.update_checks =
            self.self_updates && self.config.updates.check && !self.config_fell_back;
        let can = !benched && platform.start_updates(self.update_checks);
        platform.set_command_enabled(CHECK_UPDATES, can && self.self_updates);
    }

    /// Has the updates' checks now and then follow `check`, of a config
    /// that applied, if they do not; never on of a development's build.
    fn settle_update_checks(&mut self, platform: &mut dyn Platform, check: bool) {
        let check = check && self.self_updates;
        if self.update_checks != check {
            self.update_checks = check;
            platform.set_update_checks(check);
        }
    }

    /// Shows the icon's variant that the config names, or the default one
    /// for a name that is no variant's, as the log tells; nothing when that
    /// variant shows already, as the bundle's own does at the start, or
    /// when the app found no variants, which the log tells too.
    fn show_icon(&mut self, platform: &mut dyn Platform) {
        let Some(icons) = &self.icons else {
            eprintln!(
                "lokyr: no icon's variants found, neither in the bundle nor in the source tree; the icon `{}` cannot show",
                self.config.app.icon
            );
            return;
        };
        let variant = variant(&icons.variants(), &self.config.app.icon);
        let shown = self
            .icon_shown
            .as_deref()
            .or_else(|| icons.bundled().then_some(AppConfig::DEFAULT_ICON));
        if shown == Some(variant) {
            return;
        }
        match platform.set_app_icon(icons.file(variant).as_deref()) {
            Ok(()) => self.icon_shown = Some(variant.to_owned()),
            Err(error) => eprintln!("lokyr: {error}"),
        }
    }

    /// Shows the performance's panel over every window, or hides it, as the
    /// menu chose, else as the config says, and ticks the menu's item: while
    /// it shows, its timer measures each second, which wakes the app, and
    /// draws every window once more.
    fn show_performance(&mut self, platform: &mut dyn Platform) {
        let shown = self
            .performance_chosen
            .unwrap_or(self.config.debug.performance_overlay);
        platform.set_command_checked(PERFORMANCE, shown);
        match (shown, self.performance.take()) {
            (true, None) => {
                let now = Instant::now();
                // The GPU's times from before it shows are not its own.
                if let Some(drawing) = &mut self.drawing {
                    drawing.renderer.take_gpu_times();
                }
                let windows: Vec<WindowId> = self.windows.keys().copied().collect();
                let bytes = self.output_bytes();
                let mut shown = Performance::new(now, &windows, platform.usage(), bytes);
                shown.timer = Some(platform.start_timer(now + performance::INTERVAL));
                self.performance = Some(shown);
            }
            (true, Some(shown)) => self.performance = Some(shown),
            (false, Some(hidden)) => {
                if let Some(timer) = hidden.timer {
                    platform.cancel_timer(timer);
                }
            }
            (false, None) => {}
        }
        for &window in self.windows.keys() {
            platform.request_frame(window);
        }
    }

    /// The performance's timer fired: it measures the second that went, a
    /// window's lines each, and asks every window for the frame that shows
    /// them.
    fn measure_performance(&mut self, platform: &mut dyn Platform) {
        let now = Instant::now();
        let bytes = self.output_bytes();
        let gpu = self
            .drawing
            .as_mut()
            .map_or_default(|drawing| drawing.renderer.take_gpu_times());
        let windows: Vec<WindowId> = self.windows.keys().copied().collect();
        let Some(shown) = &mut self.performance else {
            return;
        };
        let measures = shown.measure(now, &windows, gpu, platform.usage(), bytes);
        shown.keep(&windows);
        for (window, measure) in measures {
            eprintln!("{}", performance::log_line(window.get(), &measure));
            shown.set_lines(window, performance::lines(&measure, &self.texts));
            platform.request_frame(window);
        }
        shown.timer = Some(platform.start_timer(now + performance::INTERVAL));
    }

    /// The bytes that each pane's program wrote, by the pane's number.
    fn output_bytes(&self) -> BTreeMap<u64, u64> {
        self.workspace
            .panes()
            .map(|pane| (pane.id().get(), pane.output_bytes()))
            .collect()
    }

    /// Opens the config file in the system's text editor, made first, when
    /// it is not there, of every key commented out with its default and its
    /// text; an alert tells why it cannot, as without a home directory,
    /// which gives it no path.
    fn open_settings(&mut self, platform: &mut dyn Platform) {
        let failed = match &self.config_file {
            None => Some(self.texts.text("settings-no-home")),
            Some(file) => config::make(&file.path)
                .err()
                .map(|error| error.to_string())
                .or_else(|| {
                    platform
                        .open_in_text_editor(&file.path)
                        .err()
                        .map(|error| error.to_string())
                }),
        };
        if let Some(why) = failed {
            self.tell_settings_failed(platform, why);
        }
    }

    /// Tells, in an alert of the window that the commands run in, or of the
    /// one that has the focus, that Settings… opens nothing, and `why`, as
    /// the log does.
    fn tell_settings_failed(&mut self, platform: &mut dyn Platform, why: String) {
        eprintln!("lokyr: {why}");
        let alert = Alert {
            style: AlertStyle::Warning,
            message: self.texts.text("settings-failed-message"),
            detail: why,
            buttons: Vec::new(),
            suppression: None,
            input: None,
        };
        let window = self.acting.or_else(|| platform.focused_window());
        self.show_alert(platform, window, &alert);
    }

    fn open_window(&mut self, platform: &mut dyn Platform) {
        let program = self.program.clone();
        self.open_window_running(platform, &program, None, None);
    }

    /// Opens a window, whose pane runs `program`, and quits if it cannot
    /// while no other window is open: of the man page of the title `page`,
    /// as `man ls`, of its size and colors, when it shows one; in the
    /// folder `directory`, if given, or a new window's. The window, if it
    /// opened.
    fn open_window_running(
        &mut self,
        platform: &mut dyn Platform,
        program: &Program,
        page: Option<String>,
        directory: Option<PathBuf>,
    ) -> Option<WindowId> {
        self.open_window_running_with(platform, program, page, directory, Vec::new())
    }

    /// Opens a window as [`App::open_window_running`] does, its program
    /// taking `variables` over the terminal's own.
    fn open_window_running_with(
        &mut self,
        platform: &mut dyn Platform,
        program: &Program,
        page: Option<String>,
        directory: Option<PathBuf>,
        variables: Vec<(String, String)>,
    ) -> Option<WindowId> {
        // The windows of a session left hide first, as a new session's
        // window opens.
        self.settle_sessions(platform);
        // Of its cells, at the scale of the screen that it opens on; a man
        // page's of its own, which it neither keeps nor restores.
        let window_config = &self.config.window;
        let cells = match page {
            Some(_) => MAN_PAGE_CELLS,
            None => (
                u32::from(window_config.columns.count()),
                u32::from(window_config.rows.count()),
            ),
        };
        // The output bench's window takes its own size, or the config's
        // grid, never the frame that the last window left.
        let remember =
            window_config.remember_frame && page.is_none() && self.output_bench.is_none();
        let size = self
            .bench_size
            .unwrap_or_else(|| self.size_of(platform, cells));
        let environment = Environment {
            directory: directory.or_else(|| self.start_directory(platform)),
            variables,
            ..self.environment.clone()
        };
        let attributes = WindowAttributes {
            title: page.clone().unwrap_or_else(|| TITLE.to_owned()),
            size,
            remember,
            // The first window as the app starts; the others take the size
            // that a window kept, cascaded.
            restore: remember && !self.opened_one,
            restore_size: remember && self.opened_one,
            frame: None,
        };
        self.opened_one = true;
        match platform.create_window(&attributes) {
            Ok(window) => {
                self.run_in(platform, window, (program, page), &environment, None);
                Some(window)
            }
            Err(error) => {
                eprintln!("lokyr: {error}");
                if self.windows.is_empty() && self.quits_without_windows() {
                    self.leave(platform);
                }
                None
            }
        }
    }

    /// Gives the platform's new `window` a pane that runs `program` in
    /// `environment`, of the man page of the title `page`, as `man ls`, of
    /// its colors, when it shows one; and draws it. A quick window is the
    /// workspace's of the id `quick`.
    fn run_in(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        (program, page): (&Program, Option<String>),
        environment: &Environment,
        quick: Option<workspace::WindowId>,
    ) {
        let size = platform
            .window_size(window)
            .unwrap_or_else(|| WindowSize::new(WINDOW_SIZE, 1.0));
        let grid = self.grid(platform, size);
        let colors = match page {
            Some(_) => self.theme.man_page.colors.clone(),
            None => self.colors(platform.appearance()),
        };
        let pane = self.spawn_pane(platform, program, environment, grid, &colors);
        let shown = match quick {
            Some(id) => self.workspace.open_quick_window(pane, id),
            None => self.workspace.open_window(pane),
        };
        // A man page's window shows whichever session is active.
        if page.is_some() {
            self.workspace.leave_sessions(shown);
        }
        self.attach(platform, window, shown, page);
    }

    /// Has the platform's new `window` show `shown`, a window of the
    /// workspace, of the man page of the title `page` when it shows one;
    /// and draws it.
    fn attach(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        shown: workspace::WindowId,
        page: Option<String>,
    ) {
        self.attach_holding(platform, window, shown, page, false);
    }

    /// Attaches `window` as [`App::attach`] does, holding the window of
    /// tmux's that its active tab shows from its first frame, where
    /// `holds_tmux`.
    fn attach_holding(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        shown: workspace::WindowId,
        page: Option<String>,
        holds_tmux: bool,
    ) {
        let surfaces = Surfaces {
            window: self.surface(platform, window),
            text: self.layer_surface(platform, window, Layer::BlinkingText),
            cursor: self.layer_surface(platform, window, Layer::Cursor),
        };
        let focused = platform.focused_window() == Some(window);
        let size = platform
            .window_size(window)
            .unwrap_or_else(|| WindowSize::new(WINDOW_SIZE, 1.0));
        let mut state = Window::new(surfaces, shown, focused, Instant::now());
        self.workspace.set_window_focused(shown, focused);
        state.page = page;
        state.tmux_fit = holds_tmux.then_some(size.points);
        state.keyboard = self.workspace.focused(shown).map(Pane::id);
        state.split = self.workspace.split_pane(shown).map(Pane::id);
        // The lowest number that no other open window of its session has;
        // the quick terminal's has none, nor the settings' of their own.
        let quick =
            self.quick.contains_key(&window) || self.workspace.settings_window() == Some(shown);
        let session = self
            .workspace
            .window(shown)
            .and_then(workspace::Window::session);
        let number = (!quick).then(|| self.free_number(session));
        self.workspace.number_window(shown, number, None);
        self.windows.insert(window, state);
        self.window_keys(platform);
        // Its tab's folder and program, which its program, started, has
        // already, for the first frame's title to be the one that stays: as
        // the frame looks after its output, of the program alone while its
        // folder cannot be read, as `login`'s, which runs as root. A label
        // that changed after the frame drew the slots' views would draw
        // them again a refresh later, as the window shows, which puts its
        // showing off by a refresh.
        self.look_at_place(window);
        self.draw(platform, window, size);
    }

    /// The lowest number, from 1, that no open window that shows beside a
    /// window of `session` has: of `session`, or of none, as a man page's
    /// window shows in every session; of any session, for a window of
    /// none.
    fn free_number(&self, session: Option<workspace::SessionId>) -> u32 {
        let taken: BTreeSet<u32> = self
            .windows
            .values()
            .filter_map(|state| self.workspace.window(state.window))
            .filter(|shown| {
                session.is_none() || shown.session().is_none() || shown.session() == session
            })
            .filter_map(workspace::Window::number)
            .collect();
        (1..).find(|number| !taken.contains(number)).unwrap_or(1)
    }

    /// Gives each numbered window the keys that bring it forward, as the
    /// keymap binds `window.goto` of its number and the platform writes
    /// them, which the plugins read and its titlebar shows, a bar of tabs
    /// there too; none while the config hides them from the titlebar.
    fn window_keys(&mut self, platform: &mut dyn Platform) {
        let shown = self.config.window.title_shortcut;
        let mut changed = Vec::new();
        for (&window, state) in &self.windows {
            let Some(number) = self
                .workspace
                .window(state.window)
                .and_then(workspace::Window::number)
            else {
                continue;
            };
            let args = Args::from([("index".to_owned(), Value::Integer(i64::from(number)))]);
            let keys = self
                .keymap
                .shortcut_with(GOTO_WINDOW, &args)
                .and_then(menus::shortcut)
                .filter(|_| shown)
                .map(|shortcut| platform.shortcut_text(shortcut));
            let told = self
                .workspace
                .window(state.window)
                .and_then(workspace::Window::keys);
            if told != keys.as_deref() {
                self.workspace
                    .number_window(state.window, Some(number), keys);
                changed.push(window);
            }
        }
        for window in changed {
            self.show_window_keys(platform, window);
        }
    }

    /// Shows the keys that bring `window` forward at the right of its
    /// titlebar of its title, unless the config hides them; a titlebar of
    /// tabs leaves them to the bar's plugin. It takes no frame.
    pub(super) fn show_window_keys(&mut self, platform: &mut dyn Platform, window: WindowId) {
        let Some(state) = self.windows.get(&window) else {
            return;
        };
        let tabs = state.titlebar == lokyr_platform_core::Titlebar::Tabs;
        let keys = self
            .workspace
            .window(state.window)
            .and_then(workspace::Window::keys)
            .filter(|_| !tabs);
        // The session's name before them, of a session of a name.
        let name = self.session_name_of(state.window).filter(|_| !tabs);
        let shown = match (name, keys) {
            (Some(name), Some(keys)) => Some(format!("{name} · {keys}")),
            (Some(text), None) | (None, Some(text)) => Some(text.to_owned()),
            (None, None) => None,
        };
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        if shown != state.accessory {
            platform.set_title_accessory(window, shown.as_deref());
            state.accessory = shown;
        }
    }

    /// Brings forward the window whose number is `args`' `index`, if one
    /// is open.
    fn goto_window(&mut self, platform: &mut dyn Platform, args: &Args) {
        let Some(&Value::Integer(index)) = args.get("index") else {
            return;
        };
        let found = self.windows.iter().find(|(_, state)| {
            self.workspace.in_active_session(state.window)
                && self
                    .workspace
                    .window(state.window)
                    .and_then(workspace::Window::number)
                    .is_some_and(|number| i64::from(number) == index)
        });
        if let Some((&window, _)) = found {
            platform.focus_window(window);
        }
    }

    /// Brings forward the window after the one with the focus, or before
    /// it where not `forward`, in the order that the windows opened, round:
    /// the terminals' windows of the active session and the settings', not
    /// the quick terminal's, which its own key shows and hides; the first of
    /// no window of them with the focus.
    fn cycle_window(&mut self, platform: &mut dyn Platform, forward: bool) {
        let windows: Vec<WindowId> = self
            .windows
            .iter()
            .filter(|(window, state)| {
                !self.quick.contains_key(window) && self.workspace.in_active_session(state.window)
            })
            .map(|(&window, _)| window)
            .collect();
        let focused = self
            .windows
            .iter()
            .find(|(_, state)| state.focused)
            .map(|(&window, _)| window)
            .or_else(|| platform.focused_window());
        let at = focused.and_then(|focused| windows.iter().position(|&window| window == focused));
        let count = windows.len();
        let next = match at {
            Some(at) if forward => windows.get((at + 1) % count),
            Some(at) => windows.get((at + count - 1) % count),
            None => windows.first(),
        };
        if let Some(&next) = next
            && Some(next) != focused
        {
            platform.focus_window(next);
        }
    }

    /// Shows `shown`, a window of the workspace that a plugin's move made,
    /// as a tab's or a pane's out to a window of its own, in a window of
    /// the platform's, of its focused pane's cells, or of the cells of the
    /// window of tmux's that it shows, which it then holds; a window that
    /// does not open closes `shown`, with its panes, as the log tells.
    fn show_window(&mut self, platform: &mut dyn Platform, shown: workspace::WindowId) {
        let Some(grid) = self.workspace.focused(shown).map(Pane::grid) else {
            return;
        };
        let tab = self
            .workspace
            .window(shown)
            .map(workspace::Window::active_tab);
        let tmux = tab.and_then(|tab| self.workspace.tmux_tab(tab));
        let cells = tmux
            .as_ref()
            .map_or((u32::from(grid.columns), u32::from(grid.rows)), |tmux| {
                (u32::from(tmux.size.0), u32::from(tmux.size.1))
            });
        // A tab dropped out of every window takes its window's size.
        let dropped = tab
            .and_then(|tab| self.placing_size.take_if(|(placed, _)| *placed == tab))
            .map(|(_, size)| size);
        // A window opened for tmux's holds it, past its chrome, until its
        // size changes otherwise; one of a tab dropped keeps its own.
        let holds_tmux = tmux.is_some() && dropped.is_none();
        let attributes = WindowAttributes {
            title: TITLE.to_owned(),
            size: dropped.unwrap_or_else(|| self.size_of(platform, cells)),
            remember: false,
            restore: false,
            restore_size: false,
            frame: None,
        };
        // A window of tmux's that a start attached again goes where it was.
        let place = self.placing.remove(&shown).or_else(|| {
            let gateway = tmux.as_ref().and(self.workspace.tmux_gateway_of(shown))?;
            self.tmux_places.remove(&gateway)
        });
        match platform.create_window(&attributes) {
            Ok(window) => {
                if let Some(at) = place {
                    platform.set_window_origin(window, at);
                }
                self.attach_holding(platform, window, shown, None, holds_tmux);
                self.show_title(platform, window);
            }
            Err(error) => {
                eprintln!("lokyr: {error}");
                let panes = self.workspace.panes_of(shown);
                self.forget_panes(&panes);
                self.workspace.close_window(shown);
            }
        }
    }

    /// Puts the content's top left corner of the platform's window of
    /// `shown` at `at` on the screens, or, of a window of the workspace
    /// that has yet to show, as it shows.
    fn place_window(
        &mut self,
        platform: &mut dyn Platform,
        shown: workspace::WindowId,
        at: ScreenPoint,
    ) {
        let window = self
            .windows
            .iter()
            .find(|(_, state)| state.window == shown)
            .map(|(&window, _)| window);
        match window {
            Some(window) => platform.set_window_origin(window, at),
            None if self.workspace.window(shown).is_some() => {
                self.placing.insert(shown, at);
            }
            None => {}
        }
    }

    /// A pane that runs `program` in `environment`, of `grid` and `colors`,
    /// whose session wakes the app as it tells something, of the config's
    /// scrolling and clipboard's reads.
    fn spawn_pane(
        &mut self,
        platform: &dyn Platform,
        program: &Program,
        environment: &Environment,
        grid: Grid,
        colors: &lokyr_vt_core::terminal::Colors,
    ) -> Pane {
        let settings = self.settings();
        spawn::Start {
            program,
            environment,
            settings: &settings,
            colors,
            texts: &self.texts,
            config: &self.config,
            waker: platform.waker(),
            wakes: &mut self.pane_wakes,
        }
        .pane(PaneId::new(), grid)
    }

    /// Opens a quick window of a new pane, the workspace's of the id
    /// `shown`, which shows at `place` and takes the focus; its pane starts
    /// in `directory`, or as a new window's.
    fn open_quick(
        &mut self,
        platform: &mut dyn Platform,
        shown: workspace::WindowId,
        place: lokyr_platform_core::QuickPlace,
        directory: Option<PathBuf>,
    ) {
        let environment = Environment {
            directory: directory.or_else(|| self.start_directory(platform)),
            ..self.environment.clone()
        };
        match platform.create_quick_window(TITLE) {
            Ok(window) => {
                // Shown first, so that its pane starts of its size, and
                // known as a quick one before it draws.
                platform.show_quick_window(window, Some(&place));
                self.quick.insert(window, (place, true));
                let program = self.program.clone();
                self.run_in(
                    platform,
                    window,
                    (&program, None),
                    &environment,
                    Some(shown),
                );
            }
            Err(error) => eprintln!("lokyr: {error}"),
        }
    }

    /// Shows the quick window `window` at `place`, which takes the focus,
    /// or hides it, of `None`, the app that had the focus taking it back.
    fn show_quick(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        place: Option<lokyr_platform_core::QuickPlace>,
    ) {
        let Some((kept, shown)) = self.quick.get_mut(&window) else {
            return;
        };
        platform.show_quick_window(window, place.as_ref());
        if let Some(place) = place {
            *kept = place;
        }
        *shown = place.is_some();
        if let Some(state) = self.windows.get(&window) {
            self.workspace
                .set_window_hidden(state.window, place.is_none());
        }
    }

    /// Takes the config's global keys from every app, in place of those
    /// before, and tells those that the platform refused, as another app
    /// takes them, and those of a character that the US layout has no key
    /// for, by which they go.
    fn take_global_keys(&mut self, platform: &mut dyn Platform) {
        let mut refused = Vec::new();
        let mut keys: Vec<GlobalKey> = Vec::new();
        self.global_keys.clear();
        // The config's, then the plugins' of other keys.
        let mut bindings = keymap::global_bindings(&self.config.keys);
        for (combo, invocation) in self.plugins.global_bindings() {
            if bindings.iter().all(|(taken, _)| taken != combo) {
                bindings.push((*combo, invocation.clone()));
            }
        }
        for (combo, invocation) in bindings {
            match quick::global_key(combo) {
                Some(key) => {
                    keys.push(key);
                    self.global_keys.push((combo, invocation));
                }
                None => refused.push(combo),
            }
        }
        let refused_keys = platform.set_global_keys(&keys);
        for index in refused_keys {
            if let Some(&(combo, _)) = self.global_keys.get(index) {
                refused.push(combo);
            }
        }
        if refused.is_empty() {
            self.resolve(platform, &About::GlobalKeys);
            return;
        }
        let named: Vec<String> = refused
            .iter()
            .map(|combo| format!("`{}{combo}`", keymap::GLOBAL))
            .collect();
        let text = format!(
            "{} cannot be taken from every app: another app holds it, or the Mac's keyboards have no such key",
            named.join(", ")
        );
        let diagnostic = Diagnostic::new(Code::Unavailable, text, About::GlobalKeys);
        self.report(platform, diagnostic);
    }

    /// Tells whether the double taps that the plugins hear are watched:
    /// where the system's leave to see the modifiers in other apps is not
    /// given, a notice tells where to give it, as the platform asked for
    /// it; where the platform could not watch them all the same, a notice
    /// tells it; else the notice goes.
    fn tell_double_taps(&mut self, platform: &mut dyn Platform, watching: DoubleTaps) {
        if self.double_taps.is_empty() || matches!(watching, DoubleTaps::Off | DoubleTaps::Watching)
        {
            self.double_taps_told = None;
            self.resolve(platform, &About::DoubleTaps);
            return;
        }
        // The same answer of the same modifiers, as the app becomes active
        // again, told already: its notice, closed or not, as it is.
        let told = Some((watching, self.double_taps.clone()));
        if self.double_taps_told == told {
            return;
        }
        self.double_taps_told = told;
        let named: Vec<&str> = self
            .double_taps
            .iter()
            .map(|modifier| match modifier {
                host::Modifier::Ctrl => "Control",
                host::Modifier::Alt => "Option",
                host::Modifier::Cmd => "Command",
                host::Modifier::Shift => "Shift",
            })
            .collect();
        let text = if watching == DoubleTaps::Failed {
            format!(
                "the double tap of {} is not watched: macOS gave Lokyr no tap of the modifiers' changes, as the log tells; it is tried again as you come back to Lokyr",
                named.join(", ")
            )
        } else {
            format!(
                "the double tap of {} needs Lokyr allowed in System Settings › Privacy & Security › Input Monitoring, to see the modifiers in other apps; it works once you allow it and come back to Lokyr",
                named.join(", ")
            )
        };
        let diagnostic = Diagnostic::new(Code::Unavailable, text, About::DoubleTaps);
        self.report(platform, diagnostic);
    }

    /// The directory that a window that opens now starts in: the first
    /// window's, as the app starts, `start-directory` says; another's,
    /// `new-directory`, of the window that the commands run in, or the one
    /// that has the focus, or, while the app is not active, the one that
    /// had it last. `None` for the home directory, as a directory that is
    /// not there, or cannot be read, takes too, which the log tells.
    fn start_directory(&self, platform: &dyn Platform) -> Option<PathBuf> {
        let home = std::env::home_dir();
        let (key, chosen) = if self.opened_one {
            let chosen = match &self.config.window.new_directory {
                NewDirectory::Home => None,
                NewDirectory::Inherit => self
                    .acting
                    .or_else(|| platform.focused_window())
                    .filter(|&window| !self.shows_settings(window))
                    .or(self.front)
                    .and_then(|window| self.directory_of(window)),
                NewDirectory::Path(path) => config::expanded(path, home.as_deref()),
            };
            ("new-directory", chosen)
        } else {
            let chosen = match &self.config.window.start_directory {
                StartDirectory::Home => None,
                StartDirectory::Last => self.state.as_deref().and_then(state::last_directory),
                StartDirectory::Path(path) => config::expanded(path, home.as_deref()),
            };
            ("start-directory", chosen)
        };
        let chosen = chosen?;
        if !chosen.is_dir() {
            eprintln!(
                "lokyr: the window starts in the home directory, as `{key}`'s {} is not a directory that it can enter",
                chosen.display()
            );
            return None;
        }
        Some(chosen)
    }

    /// The directory of the program in `window`'s foreground, or, once it
    /// ended or where it cannot be read, the one that its title saw last.
    fn directory_of(&self, window: WindowId) -> Option<PathBuf> {
        let state = self.windows.get(&window)?;
        self.workspace
            .focused(state.window)
            .and_then(Pane::working_directory)
            .or_else(|| state.directory.clone())
    }

    /// Keeps the directory of `window`, unless it shows a man page, as the
    /// last window's, for a next start in it.
    fn keep_directory(&self, window: WindowId) {
        let Some(kept) = &self.state else {
            return;
        };
        if self
            .windows
            .get(&window)
            .is_none_or(|shown| shown.page.is_some())
        {
            return;
        }
        if let Some(directory) = self.directory_of(window)
            && let Err(error) = state::keep_last_directory(kept, &directory)
        {
            eprintln!("lokyr: the last window's directory cannot be kept: {error}");
        }
    }

    /// Quits, as the directory of the window in front is kept as the last
    /// window's, and the windows for the next start, as the config says;
    /// then tmux's clients detach, their sessions running on.
    fn quit(&mut self, platform: &mut dyn Platform) {
        let focused = platform
            .focused_window()
            .filter(|&window| !self.shows_settings(window));
        if let Some(front) = self.front.or(focused) {
            self.keep_directory(front);
        }
        self.keep_windows(platform);
        self.detach_every_tmux();
        self.end_latency_bench(platform);
        self.leave(platform);
    }

    /// Quits the platform, every way that the app quits by: the plugins'
    /// temporary files gone, and Taildrop's sends stopped, as a command
    /// whose input ends would take that end as its file's.
    fn leave(&mut self, platform: &mut dyn Platform) {
        self.plugins.empty_temporary();
        self.completions.end_shells();
        self.finish_history();
        self.taildrop.stop_all();
        platform.quit();
    }

    /// Whether the app quits as its last window closes: as the config
    /// says, and always for a bench, whose measure ends with the app.
    fn quits_without_windows(&self) -> bool {
        self.config.app.quit_after_last_window_closed || self.benched
    }

    /// Closes `window`, and quits with the last one, if the config says so.
    fn close(&mut self, platform: &mut dyn Platform, window: WindowId) {
        // A tab dragged out of its bar ends its drag with its window.
        if self.tab_dragged_of(window) {
            self.end_tab_drag(platform, true);
        }
        self.leave_drag_out(platform, window);
        self.keep_directory(window);
        if self.front == Some(window) {
            self.front = None;
        }
        // The surface and the session go before the window, and the asks of
        // its program's reads with it.
        if let Some(mut state) = self.windows.remove(&window) {
            // The pictures of its panes that were going go with it.
            state.pane_motions.clear();
            if let Some(drawing) = &mut self.drawing {
                for picture in state.pane_motions.let_go() {
                    drawing.renderer.drop_picture(picture);
                }
            }
            drop(state.surface);
            let panes = self.workspace.panes_of(state.window);
            self.forget_panes(&panes);
            self.open_asks
                .retain(|_, (asked, _)| *asked != Some(window));
            self.close_asks.retain(|_, asked| *asked != window);
            self.title_asks.retain(|_, asked| *asked != window);
            self.note_asks.retain(|_, ask| ask.window != window);
            self.forget_session_asks(window);
            let kept = &mut self.kept_closes;
            self.part_asks.retain(|_, (asked, closing)| {
                let stays = *asked != window;
                if let (false, plugins::Closing::Tab(tab)) = (stays, *closing) {
                    kept.remove(&tab);
                }
                stays
            });
            // A question whose window closed has no answer.
            let unanswered: Vec<AlertId> = self
                .text_asks
                .iter()
                .filter(|(_, (asked, ..))| *asked == window)
                .map(|(&alert, _)| alert)
                .collect();
            for alert in unanswered {
                if let Some((_, plugin, id)) = self.text_asks.remove(&alert) {
                    self.plugins.answer(&plugin, id, None);
                }
            }
            let unchosen: Vec<AlertId> = self
                .choice_asks
                .iter()
                .filter(|(_, (asked, ..))| *asked == window)
                .map(|(&alert, _)| alert)
                .collect();
            for alert in unchosen {
                if let Some((_, plugin, id)) = self.choice_asks.remove(&alert) {
                    self.plugins.chosen(&plugin, id, None);
                }
            }
            self.forget_theme_asks(window);
            // A window of tmux's tabs detaches its client: tmux's programs
            // run on.
            self.detach_tmux_of(state.window);
            self.workspace.close_window(state.window);
        }
        self.quick.remove(&window);
        platform.close_window(window);
        // The secure entry goes with the window that had the focus, whose
        // loss of it the platform tells no more, unless another takes it.
        self.settle_secure_input(platform);
        // The app stays open without windows, its icon in the Dock or a
        // command opening one, and a global key showing the quick terminal;
        // unless the config quits with the last window, the hidden quick
        // terminal with it, after the question for a program in it.
        if !self.quits_without_windows() {
            return;
        }
        if self.windows.is_empty() {
            // The latency's bench of the user's keys tells them as its
            // window closes; the windows kept, none now, forgotten.
            self.end_latency_bench(platform);
            self.keep_windows(platform);
            self.leave(platform);
        } else if self
            .windows
            .keys()
            .all(|window| self.quick.get(window).is_some_and(|&(_, shown)| !shown))
        {
            self.ask_quit(platform, false);
        }
    }

    /// Gives `pane`, one of `window`'s, the window's keyboard, as
    /// [`App::keyboard_moved`] tells, and the title takes its program's.
    pub(super) fn focus_pane(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        pane: PaneId,
    ) {
        if self.window_of(pane) != Some(window) || !self.workspace.focus_pane(pane) {
            return;
        }
        self.workspace.tell_tmux_shown(pane);
        self.keyboard_moved(platform, window);
        self.show_title(platform, window);
    }

    /// The pane that has `window`'s keyboard, if it is another than the one
    /// that had it, as the app or a plugin moved it: while the window has
    /// the focus, and the pane rather than a slot's view, the programs that
    /// asked learn of it, the one that it leaves first; a composition under
    /// way ends, which the input method forgets, so that its commit goes to
    /// no other pane, and so does a selection being made; the cursor starts
    /// blinking, on; the window looks at its new place, its program and its
    /// directory, and draws again; the protected input and its lock follow
    /// the keyboard. A new split pane under the floating pane that keeps the
    /// keyboard has the window look at its place alone.
    fn keyboard_moved(&mut self, platform: &mut dyn Platform, window: WindowId) {
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        let now = self.workspace.focused(state.window).map(Pane::id);
        // The split pane under a floating pane with the keyboard can change
        // of its own, as it closes: the window's title takes the next.
        let split = self.workspace.split_pane(state.window).map(Pane::id);
        let split_moved = std::mem::replace(&mut state.split, split) != split;
        if now == state.keyboard {
            if split_moved {
                self.look_at_place(window);
            }
            return;
        }
        if state.focused && state.pane_has_focus() {
            // A pane that closed tells nothing.
            for (id, focused) in [(state.keyboard, false), (now, true)] {
                if let Some(pane) = id.and_then(|id| self.workspace.pane(id)) {
                    pane.focus(focused);
                }
            }
        }
        state.keyboard = now;
        if state.preedit.take().is_some() {
            platform.end_composition(window);
        }
        state.selecting = None;
        state.blink.restart(Instant::now());
        self.look_at_place(window);
        // The tab's other panes' programs too, as the one that had the
        // keyboard may run one that started without a word.
        let others: Vec<PaneId> = self
            .windows
            .get(&window)
            .and_then(|state| self.workspace.window(state.window))
            .and_then(|shown| self.workspace.tab(shown.active_tab()))
            .map_or_default(lokyr_kernel::workspace::Tab::panes)
            .into_iter()
            .filter(|&pane| Some(pane) != now)
            .collect();
        for pane in others {
            self.look_at_tab_place(pane);
        }
        platform.request_frame(window);
        // The protected input is the pane's that has the keyboard now, as
        // another tab shows, and the lock its tab's.
        self.settle_secure_input(platform);
    }

    /// Closes `pane` of `window`, whose program is hung up: its room goes
    /// to its sibling, and the keyboard, if it had it, to the sibling's
    /// pane nearest to it; a tab that it leaves without panes closes. The
    /// window's last pane closes the window, as [`App::close`] does.
    pub(super) fn close_pane(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        pane: PaneId,
    ) {
        let Some(shown) = self.windows.get(&window).map(|state| state.window) else {
            return;
        };
        if self.workspace.panes_of(shown).len() <= 1 {
            self.close(platform, window);
            return;
        }
        // Of tmux's, tmux kills it, which goes as tmux tells it.
        if self.workspace.tmux_close_pane(pane) == workspace::Routed::Tmux {
            return;
        }
        self.forget_panes(&[pane]);
        self.workspace.close_pane(pane);
        self.keyboard_moved(platform, window);
        self.show_title(platform, window);
        platform.request_frame(window);
    }

    /// Forgets what the app keeps of `panes`, which close: their programs'
    /// reads of the clipboard and their pastes that the user is asked
    /// about, their wakes, and the mouse's buttons that they held.
    fn forget_panes(&mut self, panes: &[PaneId]) {
        self.forget_input(panes);
        self.forget_agents(panes);
        self.forget_ssh(panes);
        for &pane in panes {
            self.history.pane_closed(pane.get());
            self.pane_wakes.remove(&pane);
            self.scripts.remove(&pane);
            self.tmux_places.remove(&pane);
        }
    }

    /// Forgets what the windows' input and questions held of `panes`, which
    /// left their windows: the mouse that one of them held, its buttons
    /// down, and the questions of their pastes and their clipboards' reads.
    fn forget_input(&mut self, panes: &[PaneId]) {
        self.clipboard_asks
            .retain(|_, (pane, _)| !panes.contains(pane));
        for (asked, _) in self.paste_asks.values_mut() {
            asked.retain(|pane| !panes.contains(pane));
        }
        self.paste_asks.retain(|_, (asked, _)| !asked.is_empty());
        for &pane in panes {
            for state in self.windows.values_mut() {
                state.mouse.forget(pane);
            }
        }
    }

    /// Does what `close-on-exit` says with the windows whose program has
    /// ended, and looks again soon for the status of those whose output
    /// ended before it.
    fn exits(&mut self, platform: &mut dyn Platform) {
        let now = Instant::now();
        let close = self.config.window.close_on_exit;
        let mut closing = Vec::new();
        let mut ended = Vec::new();
        let mut waiting = false;
        let panes: Vec<(WindowId, PaneId, bool)> = self
            .windows
            .iter()
            .flat_map(|(&window, state)| {
                let page = state.page.is_some();
                self.workspace
                    .panes_of(state.window)
                    .into_iter()
                    .map(move |pane| (window, pane, page))
            })
            .collect();
        for (window, id, page) in panes {
            let popup = self.workspace.is_popup(id);
            let Some(pane) = self.workspace.pane_mut(id) else {
                continue;
            };
            // A man page's window keeps the page, from its top, and a
            // script's pane what it printed; a popup closes of its own
            // rule, whatever `close-on-exit` says.
            let close = if page || self.scripts.contains(&id) {
                CloseOnExit::Never
            } else {
                close
            };
            let exited = if popup {
                pane.popup_exited(now, &self.texts)
            } else {
                pane.exited(close, now, &self.texts)
            };
            // A popup's plugin hears its command's status as it closes,
            // which a pane of no plugin's popup takes nothing of.
            if exited.is_some() {
                let status = pane.exit_status().map(|exit| match exit {
                    lokyr_pty::Exit::Code(code) => code,
                    lokyr_pty::Exit::Signal(signal) => 128 + signal,
                });
                self.plugins.popup_ended(id, status);
            }
            match exited {
                Some(Exited::Close) => {
                    closing.push((window, id));
                    ended.push(window);
                }
                Some(Exited::Keep) => {
                    if page {
                        pane.scroll(Scroll::Top);
                    }
                    platform.request_frame(window);
                    ended.push(window);
                }
                None => waiting |= pane.is_waiting(),
            }
        }
        // The output's bench ends with its program.
        if self.output_bench.is_some()
            && let Some(&window) = ended.first()
        {
            self.end_output_bench(platform, window);
            self.leave(platform);
            return;
        }
        for (window, pane) in closing {
            self.close_pane(platform, window, pane);
        }
        if waiting && self.exit_timer.is_none() {
            self.exit_timer = Some(platform.start_timer(now + EXIT_POLL));
        }
    }

    /// Runs the command `name` with `args`, as the menus and the keys ask,
    /// once the registry took them: in the plugin that registered it, or
    /// in the app; an error goes to the log.
    fn run(&mut self, platform: &mut dyn Platform, name: &str, args: Args) {
        self.menu_selects = None;
        // Copy, paste and select all, of the Edit menu or of their keys, are
        // the field's that has the keyboard's focus.
        if self.field_command(platform, name) {
            return;
        }
        // The tabs' close, ⌘W, of the settings' window in front closes it,
        // as its one tab, which the plugins see no window of.
        if name == CLOSE_TAB
            && self.settings_in_front(platform)
            && let Some(window) = self.acting.or_else(|| platform.focused_window())
        {
            self.ask_close(platform, window);
            return;
        }
        self.run_deep(platform, name, args, plugins::new_chain());
    }

    /// Whether the app's own command `command` may run, as to the panes
    /// that it opens: a command of the user's own, or one that opens none,
    /// runs; one that opens panes, as a plugin's run asks it, counts
    /// against the chain under way's [`plugins::host::MOST_PANES_A_CALL`]
    /// and the plugins' runs' [`plugins::host::MOST_PANES_A_SECOND`], as
    /// a plugin's own panes do.
    fn may_open_panes(&mut self, command: &str) -> bool {
        const OPENS_PANES: [&str; 10] = [
            NEW_WINDOW,
            NEW_SESSION,
            NEW_FLOATING,
            // It makes a pane in a tab of none.
            TOGGLE_FLOATING,
            POPUP,
            MAN_PAGE,
            MAN_SEARCH,
            INSTALL_HOST,
            REMOVE_HOST,
            OPEN_LAYOUT,
        ];
        let Some(&chain) = self.chains.1.last() else {
            return true;
        };
        if !OPENS_PANES.contains(&command) {
            return true;
        }
        let now = Instant::now();
        let (of_chains, recent) = &mut self.plugin_panes;
        while recent
            .front()
            .is_some_and(|&at| now.saturating_duration_since(at) >= Duration::from_secs(1))
        {
            recent.pop_front();
        }
        let opened = of_chains.get(&chain).copied().unwrap_or(0);
        if opened >= plugins::host::MOST_PANES_A_CALL
            || recent.len() >= plugins::host::MOST_PANES_A_SECOND
        {
            return false;
        }
        of_chains.insert(chain, opened + 1);
        // The newest chains' counts alone, as the chains' runs are kept.
        while of_chains.len() > CHAINS_KEPT {
            of_chains.pop_first();
        }
        recent.push_back(now);
        true
    }

    /// Counts a run of `chain`, which commands asked: whether it may run,
    /// within the chain's depth and its runs.
    fn may_run(&mut self, chain: plugins::Chain, command: &str) -> bool {
        if chain.depth >= COMMANDS_DEEP {
            eprintln!(
                "lokyr: `{command}` does not run, as commands that ran commands took it {COMMANDS_DEEP} deep"
            );
            return false;
        }
        let (chains, under_way) = &mut self.chains;
        let runs = *chains
            .entry(chain.id)
            .and_modify(|runs| *runs += 1)
            .or_insert(1);
        // The oldest go, but those under way, whose runs a chain's
        // commands' calls go on asking, so that none counts anew.
        while chains.len() > CHAINS_KEPT {
            let Some(old) = chains
                .keys()
                .copied()
                .find(|id| *id != chain.id && !under_way.contains(id))
            else {
                break;
            };
            chains.remove(&old);
        }
        if runs > COMMANDS_WIDE {
            // Told once a chain.
            if runs == COMMANDS_WIDE + 1 {
                eprintln!(
                    "lokyr: `{command}` does not run, as commands that ran commands ran {COMMANDS_WIDE} of one chain"
                );
            }
            return false;
        }
        true
    }

    /// Runs `name`, of the chain `chain` of commands of plugins that ran
    /// it.
    fn run_deep(
        &mut self,
        platform: &mut dyn Platform,
        name: &str,
        args: Args,
        chain: plugins::Chain,
    ) {
        let ran = match self.commands.check(name, args) {
            Err(error) => Err(error),
            // A command that the registry gives to a plugin, never the
            // app's own, whatever a plugin's activation names.
            Ok(args) if self.commands.owner(name).is_some() && self.plugins.owns(name) => {
                let owner = self.plugins.owner_of(name).map(str::to_owned);
                let ran = self.with_plugins(platform, |plugins, context| {
                    plugins.run_deep(name, args, chain, context)
                });
                self.after_plugins(platform);
                // A fault that stopped its plugin shows as the plugins that
                // stopped do, once.
                let stopped = owner.is_some_and(|owner| {
                    self.plugins.status(&owner) == Some(plugins::Status::Disabled)
                });
                if stopped {
                    return;
                }
                ran
            }
            // The app's own commands that open panes, as a plugin's run asks
            // them, within the bounds of the panes that plugins open.
            Ok(_) if !self.may_open_panes(name) => Err(Error::new(
                Code::Failed,
                format!(
                    "`{name}` opens no pane, as plugins' runs open {} a call and {} a second at most",
                    plugins::host::MOST_PANES_A_CALL,
                    plugins::host::MOST_PANES_A_SECOND
                ),
            )),
            Ok(args) => match name {
                QUIT => {
                    self.ask_quit(platform, false);
                    Ok(())
                }
                SETTINGS => {
                    self.open_settings(platform);
                    Ok(())
                }
                OPEN_THEMES => {
                    self.open_themes_folder(platform);
                    Ok(())
                }
                IMPORT_THEMES => {
                    self.ask_import_themes(platform);
                    Ok(())
                }
                NEW_THEME => {
                    let from = match args.get("theme") {
                        Some(Value::String(theme)) if !theme.is_empty() => Some(theme.clone()),
                        _ => None,
                    };
                    let variant = match args.get("variant") {
                        Some(Value::String(variant)) if variant == "light" => {
                            Some(themes::ThemeVariant::Light)
                        }
                        Some(Value::String(variant)) if variant == "dark" => {
                            Some(themes::ThemeVariant::Dark)
                        }
                        _ => None,
                    };
                    self.ask_new_theme(platform, (from, variant), None);
                    Ok(())
                }
                SETTINGS_TAB => {
                    self.open_settings_tab(platform);
                    Ok(())
                }
                ABOUT => {
                    self.show_about(platform);
                    Ok(())
                }
                CHECK_UPDATES => {
                    if self.self_updates {
                        platform.check_for_updates();
                    }
                    Ok(())
                }
                REPORT_ISSUE => {
                    self.report_issue(platform);
                    Ok(())
                }
                PERFORMANCE => {
                    self.performance_chosen = Some(self.performance.is_none());
                    self.show_performance(platform);
                    Ok(())
                }
                SECURE_INPUT => {
                    self.secure_chosen = !self.secure_chosen;
                    platform.set_command_checked(SECURE_INPUT, self.secure_chosen);
                    self.settle_secure_input(platform);
                    Ok(())
                }
                DEFAULT_TERMINAL => {
                    self.make_default_terminal(platform);
                    Ok(())
                }
                INSTALL_TOOLS => {
                    self.install_tools(platform);
                    Ok(())
                }
                INSTALL_CLAUDE_CODE => {
                    self.install_claude_code(platform);
                    Ok(())
                }
                CURSOR_GUIDE => {
                    self.cursor_guide = !self.cursor_guide;
                    platform.set_command_checked(CURSOR_GUIDE, self.cursor_guide);
                    self.request_frames(platform);
                    Ok(())
                }
                OPACITY => {
                    if let Some(window) = self.acting.or_else(|| platform.focused_window())
                        && self.translucent_by_config(window)
                        && let Some(state) = self.windows.get_mut(&window)
                    {
                        state.opaque = !state.opaque;
                        platform.request_frame(window);
                        self.show_opacity(platform, Some(window));
                    }
                    Ok(())
                }
                BROADCAST_OFF | BROADCAST_TAB | BROADCAST_WINDOW => {
                    self.broadcast_to(platform, name);
                    Ok(())
                }
                LEAVE_BROADCAST | JOIN_BROADCAST => {
                    self.leave_broadcast(platform, name == LEAVE_BROADCAST);
                    Ok(())
                }
                DETACH_TMUX => {
                    self.detach_acting_tmux(platform);
                    Ok(())
                }
                SHOW_TMUX_GATEWAY => {
                    self.show_acting_tmux_gateway(platform);
                    Ok(())
                }
                READ_ONLY => self.toggle_read_only(platform),
                ANNOTATE => self.annotate(platform),
                EDIT_NOTE => self.edit_note(platform, &args),
                REMOVE_NOTE => self.remove_note(platform, &args),
                NEW_FLOATING => {
                    self.new_floating_pane(platform);
                    Ok(())
                }
                TOGGLE_FLOATING => {
                    self.toggle_floating_panes(platform);
                    Ok(())
                }
                FLOAT_PANE | DOCK_PANE => {
                    self.float_or_dock(platform, name == FLOAT_PANE);
                    Ok(())
                }
                POPUP => self.open_popup(platform, &args),
                TAKE_SUGGESTION | TAKE_SUGGESTION_WORD => {
                    self.take_suggestion(platform, name == TAKE_SUGGESTION)
                }
                HIDE_SUGGESTION => self.hide_suggestion(platform),
                FORGET_COMMAND => self.forget_command(platform, &args),
                CLEAR_HISTORY => {
                    self.ask_clear_history(platform);
                    Ok(())
                }
                INSTALL_HOST | REMOVE_HOST => {
                    self.on_host(platform, name == REMOVE_HOST);
                    Ok(())
                }
                FLOAT_ON_TOP => {
                    if let Some(window) = self.acting.or_else(|| platform.focused_window())
                        && !self.quick.contains_key(&window)
                        && let Some(state) = self.windows.get_mut(&window)
                    {
                        state.floating = !state.floating;
                        platform.set_window_floating(window, state.floating);
                        self.show_floating(platform, Some(window));
                    }
                    Ok(())
                }
                NEW_WINDOW => {
                    self.open_window(platform);
                    Ok(())
                }
                NEW_SESSION => {
                    self.new_session(platform);
                    Ok(())
                }
                LAST_SESSION => {
                    self.switch_to_last_session(platform);
                    Ok(())
                }
                RENAME_SESSION => {
                    self.ask_session_name(platform);
                    Ok(())
                }
                CLOSE_SESSION => {
                    self.ask_close_session(platform);
                    Ok(())
                }
                SWITCH_SESSION => self.switch_session_named(platform, &args),
                SAVE_LAYOUT => {
                    self.ask_layout_name(platform);
                    Ok(())
                }
                OPEN_LAYOUT => self.open_layout(platform, &args),
                CLOSE_WINDOW => {
                    if let Some(window) = platform.focused_window() {
                        self.ask_close(platform, window);
                    }
                    Ok(())
                }
                SET_TITLE => {
                    if let Some(window) = self.acting.or_else(|| platform.focused_window()) {
                        self.ask_title(platform, window);
                    }
                    Ok(())
                }
                GOTO_WINDOW => {
                    self.goto_window(platform, &args);
                    Ok(())
                }
                NEXT_AGENT => {
                    self.next_agent(platform);
                    Ok(())
                }
                NEXT_WINDOW => {
                    self.cycle_window(platform, true);
                    Ok(())
                }
                PREVIOUS_WINDOW => {
                    self.cycle_window(platform, false);
                    Ok(())
                }
                LOOK_UP => {
                    self.look_up(platform);
                    Ok(())
                }
                MAN_PAGE => {
                    self.open_man_page(platform);
                    Ok(())
                }
                MAN_SEARCH => {
                    self.search_man_pages(platform);
                    Ok(())
                }
                SEARCH_WEB => {
                    self.search_web(platform);
                    Ok(())
                }
                _ if let Some(&(_, mode, _)) =
                    APPEARANCES.iter().find(|(command, ..)| *command == name) =>
                {
                    self.choose_appearance(platform, mode);
                    Ok(())
                }
                _ => Err(Error::new(
                    Code::Failed,
                    format!("`{name}` has no action in the app"),
                )),
            },
        };
        if let Err(error) = ran {
            self.report(
                platform,
                Diagnostic::new(error.code, error.message, About::Other),
            );
        }
    }

    /// Activates the plugins, which register their commands and bind their
    /// keys; one that fails is disabled, as the log tells.
    fn activate_plugins(&mut self, platform: &mut dyn Platform) {
        // The plugins on threads of their own wake the main thread as they
        // send it messages, which the turns take.
        let waker = platform.waker();
        self.waker = Some(waker.clone());
        let wakes = waker.clone();
        self.history.set_wake(move || wakes.wake());
        let wakes = waker.clone();
        self.completions.set_wake(move || wakes.wake());
        self.plugins.set_wake(move || waker.wake());
        // Their states and their sections of the config, which their
        // activation reads, the installed plugins' too. A bench's plugins
        // neither read nor keep theirs, so that a run leaves nothing to the
        // next and no card that shows once in a while comes in a measure.
        self.plugins
            .set_state_directory(self.state.clone().filter(|_| !self.benched));
        // Their temporary files, marked as the platform marks a download,
        // in a folder that the start empties, and the quit.
        self.plugins.set_temporary_directory(
            self.state
                .as_ref()
                .filter(|_| !self.benched)
                .map(|state| state.join(TEMPORARY_FOLDER)),
            platform.quarantine(),
        );
        self.add_installed(platform);
        self.configure_plugins(platform);
        self.tell_keys(platform);
        self.tell_triggers(platform);
        // A plugin whose activation failed is disabled, which the notice of
        // the plugins that stopped tells.
        let _failed = self.with_plugins(platform, Plugins::activate);
        self.after_plugins(platform);
    }

    /// Calls `call` with the plugins and what their host reaches of the
    /// app: the registry, the workspace, the platform's clipboard, the
    /// focused window, or the one that a context menu's commands run in,
    /// and the text's size.
    fn with_plugins<T>(
        &mut self,
        platform: &mut dyn Platform,
        call: impl FnOnce(&mut Plugins, &mut plugins::Context<'_>) -> T,
    ) -> T {
        let shown = self
            .acting
            .or_else(|| platform.focused_window())
            .and_then(|window| self.windows.get(&window));
        // The settings' window of their own is none to the plugins, which
        // show nothing of the terminals' there.
        let focused = shown
            .map(|state| state.window)
            .filter(|&window| self.workspace.settings_window() != Some(window));
        // The images of cells at the scale of the focused window's last
        // frame, or else of the largest of the others', or of a Mac's own
        // display, of no question to the platform.
        let scale = shown
            .and_then(|state| state.shown.as_ref())
            .map(|drawn| drawn.scale)
            .or_else(|| {
                self.windows
                    .values()
                    .filter_map(|state| state.shown.as_ref().map(|drawn| drawn.scale))
                    .reduce(f64::max)
            })
            .unwrap_or(2.0);
        let font_size = self.font_size.unwrap_or(self.config.font.size.points());
        let confirm_paste = if self.pastes_unconfirmed {
            ConfirmPaste::Never
        } else {
            self.config.clipboard.confirm_paste
        };
        // The plugins' new panes start as a window's, beside the pane that
        // they split or the window's focused one.
        let dark = platform.appearance() == Appearance::Dark;
        let mut panes = spawn::Spawner {
            program: &self.program,
            popup_shell: self.popup_shell.as_deref(),
            environment: &self.environment,
            budget: &self.budget,
            colors: &self.theme.variant(dark).colors,
            texts: &self.texts,
            config: &self.config,
            waker: platform.waker(),
            wakes: &mut self.pane_wakes,
        };
        // The keys of a command, of the keymap, as the platform writes them:
        // those of every context, or else, of a command of its own context,
        // those that run it there.
        let writer = platform.shortcut_writer();
        let (keymap, contexts) = (&self.keymap, &self.menu_contexts);
        let of_its_context = move |command: &str| {
            let (_, when) = contexts.iter().find(|(name, _)| name == command)?;
            keymap.key_where(command, when)
        };
        let keys = move |command: &str, args: &Args| {
            keymap
                .shortcut_with(command, args)
                .or_else(|| of_its_context(command).filter(|_| args.is_empty()))
                .and_then(menus::shortcut)
                .map(writer)
        };
        // The themes that a picker lists, read as a plugin asks, of the
        // places of themes then.
        let (config_file, held_themes) = (&self.config_file, &self.held_themes);
        // The layouts of the config's folder, read as the switcher opens.
        let layouts = || {
            config_file.as_ref().map_or_default(|file| {
                lokyr_kernel::layouts::names(&lokyr_kernel::layouts::folder(&file.path))
            })
        };
        let catalog = &self.theme_catalog;
        let (appearance, theme_config) = (platform.appearance(), &self.config.theme);
        let waker = self.waker.as_ref();
        let theme_list = || {
            let places = theme_catalog::Places {
                folder: config_file
                    .as_ref()
                    .and_then(|file| themes::directory(&file.path)),
                held: held_themes.clone(),
            };
            pickers::theme_list(catalog, (&places, waker), appearance, theme_config)
        };
        // A theme's tokens, read as a plugin asks, of the same places, of
        // the colors shown before they are written.
        let theme_values = &self.theme_values;
        let theme_tokens = |name: Option<&str>| {
            let places = theme_catalog::Places {
                folder: config_file
                    .as_ref()
                    .and_then(|file| themes::directory(&file.path)),
                held: held_themes.clone(),
            };
            theme_catalog::theme_tokens(&places, name, (appearance, theme_config), theme_values)
        };
        // Whether a theme's color can take a value, as its names resolve.
        let theme_value = |theme: &str, name: &str, value: Option<&str>| {
            let places = theme_catalog::Places {
                folder: config_file
                    .as_ref()
                    .and_then(|file| themes::directory(&file.path)),
                held: held_themes.clone(),
            };
            theme_catalog::theme_value(&places, theme, name, value)
        };
        // The monospaced families that a picker lists, of the config's
        // family in force, read as a plugin asks, again past a while.
        let font_list = &self.font_list;
        let configured = self
            .config
            .font
            .family
            .as_ref()
            .map(lokyr_text_core::Name::as_str);
        let fonts = || pickers::font_list::<B>(font_list, configured);
        let font_styles = |family: &str| pickers::font_styles::<B>(family);
        // Whether the menus enable a command, as the last frame of the
        // focused pane settled them.
        let menu_enabled = &self.menu_enabled;
        let enabled = |command: &str| menu_enabled.get(command).copied().unwrap_or(true);
        // The plugins' items of the menu bar, each enabled as the menus
        // enable its item now.
        let menu_bar_items = &self.menu_bar;
        let menu_bar = || {
            menu_bar_items
                .iter()
                .map(|(id, item)| lokyr_kernel::plugins::host::MenuBarItem {
                    enabled: menu_enabled.get(id).copied().unwrap_or(true),
                    ..item.clone()
                })
                .collect()
        };
        // Whether a window of the workspace shows a save panel.
        let saves = &self.saves;
        let saving = |window: workspace::WindowId| saves.values().any(|save| save.window == window);
        // The keys' context of each read-only pane, as it would have its
        // window's keyboard, where a key that a plugin presses resolves.
        let read_only_contexts: BTreeMap<PaneId, keymap::Context> = self
            .workspace
            .panes()
            .filter(|pane| pane.read_only())
            .filter_map(|pane| {
                let tab = self.workspace.tab(self.workspace.tab_of(pane.id())?)?;
                let state = self
                    .windows
                    .values()
                    .find(|state| state.window == tab.window())?;
                Some((
                    pane.id(),
                    input::key_context(&self.plugins, state, Some(pane)),
                ))
            })
            .collect();
        let keymap = &self.keymap;
        let read_only_key_runs = |pane: PaneId, combo: keymap::Combo| {
            read_only_contexts.get(&pane).is_some_and(|context| {
                let pressed = keymap::Pressed {
                    mods: combo.mods,
                    press: combo.press,
                    us: None,
                };
                !matches!(
                    keymap::Resolver::new().press(keymap, pressed, context),
                    keymap::Resolved::Program { .. }
                )
            })
        };
        let mut images = images::ImagePainter::new(
            self.drawing.as_mut(),
            (&mut self.pictures, &mut self.last_image),
            &self.theme.variant(dark).colors,
            &self.config,
            scale as f32,
        );
        let mut clipboard = PlatformClipboard(platform);
        // The plugins, as a read of them tells, the same list until one of
        // them changes.
        let plugin_infos = self.plugins.infos();
        // The plugins' sections of the settings, the same until a plugin
        // comes or goes or the config applies anew.
        let plugin_settings = self.plugins.settings_sections();
        let mut context = plugins::Context {
            registry: &mut self.commands,
            workspace: &mut self.workspace,
            panes: &mut panes,
            clipboard: &mut clipboard,
            images: &mut images,
            focused,
            font_size,
            confirm_paste,
            keys: &keys,
            enabled: &enabled,
            read_only_key_runs: &read_only_key_runs,
            themes: &theme_list,
            theme_tokens: &theme_tokens,
            theme_value: &theme_value,
            fonts: &fonts,
            font_styles: &font_styles,
            layouts: &layouts,
            session_folders: &self.session_folders,
            tailnet: &self.tailnet,
            ssh_folder: self.ssh_folder.as_deref(),
            ssh_hosts: &self.ssh_hosts,
            history: &self.history,
            completions: &self.completions,
            menu_bar: &menu_bar,
            plugins: &plugin_infos,
            config: &self.config,
            default_bindings: &self.default_bindings,
            plugin_settings: &plugin_settings,
            config_error: self.config_error.as_ref(),
            day: std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |since| since.as_secs() / 86_400),
            local_time: &crate::clock::local_time,
            notice: self.diagnostics.shown().is_some(),
            saving: &saving,
            language: self.texts.language(),
            now: Instant::now(),
        };
        call(&mut self.plugins, &mut context)
    }

    /// Takes what the plugins' calls changed and asked, once they
    /// returned: their commands into the registry, titled from their
    /// catalogs, and their bindings into the keymap, which the menu
    /// shows; and their requests, of which a command runs one deeper than
    /// the command whose call asked it; the windows draw again, as a call
    /// can change what a pane shows.
    fn after_plugins(&mut self, platform: &mut dyn Platform) {
        if self.plugins.take_declarations_changed() {
            self.commands = commands(&self.texts, &self.plugins);
            self.default_bindings = bindings(&self.plugins, &self.commands);
            self.keymap = Keymap::with_config(self.default_bindings.clone(), &self.config.keys);
            // The menu bar and the global keys once the launch ends, which
            // sets them once.
            if self.launching {
                self.menu_contexts = menus::menu_contexts(&self.commands, &self.menu_items);
                self.tell_keys_changed();
            } else {
                self.set_menu(platform);
                // The plugins' global keys, which the benches leave to the
                // user's Lokyr.
                if !self.benched {
                    self.take_global_keys(platform);
                }
            }
        }
        for request in self.plugins.take_requests() {
            match request {
                Request::Run {
                    invocation,
                    chain,
                    plugin,
                } => {
                    // A call of no command's starts a chain, which the
                    // kernel gives its runs.
                    let chain = match chain.id {
                        0 => plugins::new_chain(),
                        _ => chain,
                    };
                    if self.may_run(chain, &invocation.command) {
                        let deeper = plugins::Chain {
                            depth: chain.depth + 1,
                            ..chain
                        };
                        self.chains.1.push(chain.id);
                        self.as_plugin_asks(platform, plugin, chain, |app, platform| {
                            app.run_deep(platform, &invocation.command, invocation.args, deeper);
                        });
                        self.chains.1.pop();
                    }
                }
                Request::OpenWindow {
                    directory: None,
                    environment,
                    held,
                } if environment.is_empty() => {
                    let holding = self.holding(platform, held);
                    self.open_window(platform);
                    self.leave_focus(platform, holding);
                }
                Request::OpenQuickWindow {
                    window,
                    place,
                    directory,
                    held,
                } => {
                    let holding = self.holding(platform, held);
                    let folder = directory.as_deref().and_then(spawn::folder_of);
                    self.open_quick(platform, window, quick::host_place(&place), folder);
                    self.leave_focus(platform, holding);
                }
                // One that shows takes the focus: of `held`, it leaves it
                // to the window that the user types into, as one that
                // opens does.
                Request::ShowQuickWindow {
                    window,
                    place,
                    held,
                } => {
                    let shown = self
                        .windows
                        .iter()
                        .find(|(_, state)| state.window == window)
                        .map(|(&shown, _)| shown);
                    if let Some(shown) = shown {
                        let holding = self.holding(platform, held);
                        let place = place.as_ref().map(quick::host_place);
                        self.show_quick(platform, shown, place);
                        if let Some((front, _)) = holding
                            && front != shown
                        {
                            self.leave_focus_of(platform, front, vec![shown]);
                        }
                    }
                }
                // A plugin's new session's first window, in that session,
                // which shows; none of one that a later write of its call
                // took away, as a switch from it of no window does.
                Request::OpenSessionWindow { session, directory } => {
                    if self.workspace.switch_session(session) {
                        let program = self.program.clone();
                        let folder = directory.as_deref().and_then(spawn::folder_of);
                        self.open_window_running(platform, &program, None, folder);
                    }
                }
                // A window in the folder that the plugin asked for, or a
                // new window's of a path that is not there, of the
                // variables that it asked for.
                Request::OpenWindow {
                    directory,
                    environment,
                    held,
                } => {
                    let holding = self.holding(platform, held);
                    let program = self.program.clone();
                    let folder = directory.as_deref().and_then(spawn::folder_of);
                    let variables = environment.into_iter().collect();
                    self.open_window_running_with(platform, &program, None, folder, variables);
                    self.leave_focus(platform, holding);
                }
                Request::CloseWindow(window) => {
                    let shown = self
                        .windows
                        .iter()
                        .find(|(_, state)| state.window == window)
                        .map(|(&shown, _)| shown);
                    if let Some(shown) = shown {
                        self.ask_close(platform, shown);
                    }
                }
                Request::Quit => self.ask_quit(platform, false),
                Request::PressKey {
                    pane,
                    combo,
                    chain,
                    plugin,
                } => {
                    self.as_plugin_asks(platform, plugin, chain, |app, platform| {
                        app.press_key(platform, pane, combo, chain);
                    });
                }
                Request::CompleteLine {
                    pane,
                    line,
                    erase,
                    insert,
                } => {
                    let completion = host::LineCompletion {
                        line: &line,
                        erase,
                        insert: &insert,
                    };
                    self.complete_line(platform, pane, &completion);
                }
                Request::FontSize(size) => self.set_font_size(platform, size),
                Request::PreviewTheme(name) => self.preview_theme(platform, name),
                Request::SetTheme { variant, name } => self.set_theme(platform, variant, &name),
                Request::SetPluginEnabled { namespace, enabled } => {
                    self.set_plugin_enabled(platform, &namespace, enabled);
                }
                Request::SetSetting {
                    section,
                    key,
                    value,
                } => self.set_setting(platform, &section, &key, value.as_ref()),
                Request::ShowPage { plugin, page } => self.show_page(platform, &plugin, &page),
                Request::PreviewFont(family) => self.preview_font(platform, family),
                Request::PreviewFontStyle { face, style } => {
                    self.preview_font_style(platform, face, style);
                }
                Request::SetFont(family) => self.set_font(platform, &family),
                Request::ConfirmPaste { panes, text } => self.ask_paste(platform, panes, text),
                Request::Open(target) => self.open_target(platform, target),
                Request::OpenAt {
                    target,
                    line,
                    column,
                } => self.open_target_at(platform, target, Some((line, column))),
                Request::RevealFile(target) => self.reveal_target(platform, target),
                Request::QuickLook(target) => self.quick_look_target(platform, target),
                // A plugin's panel over its window; one that its plugin
                // closed, the plugins' host forgot already.
                Request::OpenPanel {
                    plugin,
                    id,
                    window,
                    options,
                    held,
                } => self.open_panel(platform, (plugin, id), window, options, held),
                Request::ClosePanel { plugin, id } => self.panel_gone(platform, &plugin, &id),
                Request::CloseAsked(closing, keep) => {
                    if let plugins::Closing::Tab(tab) = closing {
                        if keep > 0 {
                            self.kept_closes.insert(tab, keep);
                        } else {
                            self.kept_closes.remove(&tab);
                        }
                    }
                    self.ask_close_part(platform, closing);
                }
                Request::AskConsent {
                    plugin,
                    capabilities,
                } => self.ask_consent(platform, plugin, capabilities),
                Request::SaveFile {
                    plugin,
                    id,
                    window,
                    name,
                    bytes,
                } => self.ask_save(platform, (plugin, id), window, &name, bytes),
                Request::ChooseFolder {
                    plugin,
                    id,
                    window,
                    start,
                } => self.ask_panel(platform, (plugin, id), window, (start.as_deref(), None)),
                Request::ChooseFile {
                    plugin,
                    id,
                    window,
                    start,
                    extensions,
                } => {
                    let shown = (start.as_deref(), Some(extensions.as_slice()));
                    self.ask_panel(platform, (plugin, id), window, shown);
                }
                Request::Notify { plugin, notice } => {
                    self.diagnostics.tell(&plugin, notice);
                    self.request_frames(platform);
                }
                Request::TmuxKeeps => self.tell_tmux_keeps(platform),
                Request::Packages { plugin, id, call } => {
                    self.start_packages(platform, (plugin, id), &call);
                }
                Request::CancelPackages { plugin, id } => self.cancel_packages(&plugin, id),
                Request::AnswerAutomation { id, answer } => {
                    self.answer_automation(platform, id, answer);
                }
                // A theme copied, or one of the folder's `.itermcolors`
                // converted, as the Theme Editor asks, of the user's answer.
                Request::CopyTheme { plugin, id, name } => {
                    self.ask_new_theme(platform, (Some(name), None), Some((plugin, id)));
                }
                Request::NewTheme {
                    plugin,
                    id,
                    variant,
                } => {
                    self.ask_new_theme(platform, (None, Some(variant)), Some((plugin, id)));
                }
                Request::ConvertTheme { plugin, id, name } => {
                    self.ask_convert_theme(platform, (plugin, id), name);
                }
                Request::RenameTheme { plugin, id, name } => {
                    self.ask_rename_theme(platform, (plugin, id), name);
                }
                Request::SetThemeValue { theme, name, value } => {
                    self.set_theme_value(platform, &theme, &name, value.as_deref());
                }
                // A theme's color shown before it is written, as the color
                // panel moves, or its file's again.
                Request::PreviewThemeValue {
                    plugin,
                    theme,
                    name,
                    value,
                } => {
                    self.theme_values.set(&plugin, (&theme, &name), value);
                    self.load_themes(platform);
                }
                // A stopped plugin's colors shown before they were written.
                Request::EndPreviews { plugin } => {
                    if self.theme_values.end_of(&plugin) {
                        self.load_themes(platform);
                    }
                }
                // The color panel, its colors and its closing told to the
                // plugin that showed it last, the one before hearing it
                // closed; one of Lokyr's own plugins keeps it from the
                // others, which hear it closed at once.
                Request::ShowColorPanel {
                    plugin,
                    settings,
                    color,
                    alpha,
                } => {
                    match &self.color_panel {
                        Some((owner, true)) if *owner != plugin && !settings => {
                            self.plugins.color_panel_closed(&plugin);
                            continue;
                        }
                        Some((owner, _)) if *owner != plugin => {
                            let owner = owner.clone();
                            self.plugins.color_panel_closed(&owner);
                        }
                        _ => {}
                    }
                    let color = lokyr_platform_core::PanelColor {
                        red: color.red,
                        green: color.green,
                        blue: color.blue,
                        alpha: color.alpha,
                    };
                    platform.show_color_panel(color, alpha);
                    self.color_panel = Some((plugin, settings));
                }
                Request::CloseColorPanel { plugin } => {
                    if self
                        .color_panel
                        .as_ref()
                        .is_some_and(|(owner, _)| *owner == plugin)
                    {
                        self.color_panel = None;
                        platform.close_color_panel();
                    }
                }
                Request::AskChoice {
                    plugin,
                    id,
                    window,
                    settings,
                    message,
                    detail,
                    buttons,
                } => {
                    let (message, detail) =
                        self.question_texts(&plugin, settings, (&message, &detail));
                    let language = self.texts.language().to_owned();
                    let alert = Alert {
                        style: AlertStyle::Informational,
                        message,
                        detail,
                        buttons: buttons
                            .iter()
                            .map(|button| {
                                plugins::text::cleaned(
                                    &self.plugins.text_of(&plugin, &language, button),
                                    host::MOST_BUTTON_CHARS,
                                    false,
                                )
                            })
                            .collect(),
                        suppression: None,
                        input: None,
                    };
                    self.ask_choice(platform, (plugin, id), (window, settings), &alert);
                }
                Request::AskText {
                    plugin,
                    id,
                    window,
                    settings,
                    message,
                    detail,
                    text,
                } => {
                    let (message, detail) =
                        self.question_texts(&plugin, settings, (&message, &detail));
                    let alert = Alert {
                        style: AlertStyle::Informational,
                        message,
                        detail,
                        buttons: vec![
                            self.texts.text("ask-text-ok"),
                            self.texts.text("ask-text-cancel"),
                        ],
                        suppression: None,
                        input: Some(text),
                    };
                    self.ask_text(platform, (plugin, id), window, &alert);
                }
                // A field's text and a list's selection in a slot's view.
                Request::SetText {
                    plugin,
                    view,
                    key,
                    text,
                    revision,
                } => self.set_field_text(platform, (&plugin, &view, &key), &text, revision),
                Request::Select {
                    plugin,
                    view,
                    key,
                    item,
                } => self.select_item(platform, (&plugin, &view, &key), item),
                Request::Reveal { plugin, view, key } => {
                    self.reveal_node(platform, (&plugin, &view), key);
                }
                Request::FocusNode {
                    plugin,
                    view,
                    key,
                    held,
                } => {
                    if !self.hold_node(platform, (&plugin, &view), &key, held) {
                        self.focus_node(platform, (&plugin, &view), &key);
                    }
                }
                Request::PlaceWindow { window, at } => {
                    self.place_window(platform, window, ScreenPoint { x: at.x, y: at.y });
                }
            }
        }
        // The views whose renders the calls asked for, and their panels'
        // first, are kept for the windows.
        for (plugin, view) in self.plugins.take_renders() {
            if let Err(error) = self.with_plugins(platform, |plugins, context| {
                plugins.render(&plugin, &view, context)
            }) {
                eprintln!("lokyr: {error}");
            }
        }
        // The quick windows of the plugins that stopped, which none can show
        // again, close, shown first if hidden, so that the close's question
        // of a program that runs shows.
        for window in self.plugins.take_stopped_quick_windows() {
            let shown = self
                .windows
                .iter()
                .find(|(_, state)| state.window == window)
                .map(|(&shown, _)| shown);
            let Some(shown) = shown else {
                continue;
            };
            if let Some(&(place, false)) = self.quick.get(&shown) {
                self.show_quick(platform, shown, Some(place));
            }
            self.ask_close(platform, shown);
        }
        // A window that shows a view rendered anew draws it.
        self.frame_rendered(platform);
        // The Mac kept awake as the active plugins ask, the strongest of
        // them, of an assertion that names them; let sleep as the last lets
        // go or stops.
        let (awake, asking) = self.plugins.keep_awake();
        let reason = if asking.is_empty() {
            String::new()
        } else {
            format!("Lokyr, kept awake by {}", asking.join(", "))
        };
        if (awake, &reason) != (self.awake.0, &self.awake.1) {
            platform.keep_awake(
                match awake {
                    host::Awake::Off => lokyr_platform_core::Awake::Off,
                    host::Awake::System => lokyr_platform_core::Awake::System,
                    host::Awake::Display => lokyr_platform_core::Awake::Display,
                },
                &reason,
            );
            self.awake = (awake, reason);
        }
        // The double taps that the active plugins hear, watched in every
        // app; none watches nothing, which costs nothing.
        let taps = self.plugins.double_taps();
        if taps != self.double_taps {
            let modifiers: Vec<lokyr_platform_core::Modifier> = taps
                .iter()
                .map(|&modifier| platform_modifier(modifier))
                .collect();
            let watching = platform.watch_double_taps(&modifiers);
            self.double_taps = taps;
            self.tell_double_taps(platform, watching);
        }
        // The images that plugins that stopped kept go, of their pictures.
        let plugins = &self.plugins;
        let stopped: Vec<String> = self
            .pictures
            .keys()
            .filter(|plugin| plugins.status(plugin) != Some(plugins::Status::Active))
            .cloned()
            .collect();
        for plugin in stopped {
            let gone = self.pictures.remove(&plugin).unwrap_or_default();
            if let Some(drawing) = &mut self.drawing {
                for picture in gone.values() {
                    drawing.renderer.drop_picture(picture.id);
                }
            }
        }
        // The save panels of plugins that stopped go, of no write.
        let ended: Vec<SavePanelId> = self
            .saves
            .iter()
            .filter(|(_, save)| plugins.status(&save.plugin) != Some(plugins::Status::Active))
            .map(|(&panel, _)| panel)
            .collect();
        for panel in ended {
            self.saves.remove(&panel);
            platform.dismiss_save_panel(panel);
        }
        // A plugin's state that could not be written goes to the log.
        for fault in self.plugins.take_faults() {
            eprintln!("lokyr: {fault}");
        }
        // A call of the main thread's that took long goes to the log.
        for slow in self.plugins.take_slow() {
            eprintln!(
                "lokyr: the plugin `{}` took {:.1} ms in `{}` on the main thread",
                slow.plugin,
                slow.took.as_secs_f64() * 1000.0,
                slow.callback
            );
        }
        // A plugin that stopped, whose views show as they were and take no
        // event, tells it in a notice.
        // A capability that no plugin has yet, which a manifest declared,
        // refused: the plugin runs without it, as a notice tells.
        for (plugin, capability) in self.plugins.take_withheld() {
            // Of Lokyr's own plugins alone, or of none yet.
            let message = if capability.is_first_party_only() {
                "plugin-capability-first-party"
            } else {
                "plugin-capability-withheld"
            };
            let capability = capability.to_string();
            let text = self.texts.text_with(
                message,
                &[
                    ("name", Arg::Text(&plugin)),
                    ("capability", Arg::Text(&capability)),
                ],
            );
            self.report(
                platform,
                Diagnostic::new(Code::Unavailable, text, About::Other).of_plugin(plugin),
            );
        }
        // The plugins that faulted start again after a while, which the
        // notice tells, or are turned off, after three faults in a minute.
        // A plugin that replaced another, turned off so, gives it back.
        if self.plugins.schedule_restarts(Instant::now()) {
            for error in self.with_plugins(platform, Plugins::activate) {
                eprintln!("lokyr: {error}");
            }
        }
        match self.plugins.next_restart() {
            Some(at) if self.restart_timer.is_none_or(|(_, armed)| armed != at) => {
                if let Some((timer, _)) = self.restart_timer.take() {
                    platform.cancel_timer(timer);
                }
                self.restart_timer = Some((platform.start_timer(at), at));
            }
            None => {
                if let Some((timer, _)) = self.restart_timer.take() {
                    platform.cancel_timer(timer);
                }
            }
            Some(_) => {}
        }
        self.arm_plugin_timer(platform);
        self.arm_closed_timer(platform);
        self.arm_popup_timer(platform);
        for (plugin, fault) in self.plugins.take_disabled() {
            let text = self.texts.text_with(
                "plugin-stopped",
                &[("name", Arg::Text(&plugin)), ("fault", Arg::Text(&fault))],
            );
            self.report(
                platform,
                Diagnostic::new(Code::Fault, text, About::Other).of_plugin(plugin),
            );
        }
        // A plugin that started following the panes' views, which heard
        // none of them, hears each at the windows' next frames.
        let listeners = self.plugins.listeners(plugins::VIEWPORT_CHANGED);
        if listeners != self.viewport_listeners {
            self.viewport_listeners = listeners;
            for pane in self.workspace.panes_mut() {
                pane.tell_viewport_again();
            }
            self.request_frames(platform);
        }
        self.settle_shell_suggestions();
        // The same of the lines typed at the prompts.
        let listeners = self.plugins.listeners(plugins::LINE_CHANGED);
        if listeners != self.line_listeners {
            self.line_listeners = listeners;
            for pane in self.workspace.panes_mut() {
                pane.tell_line_again();
            }
            self.request_frames(platform);
        }
        // What the windows show changed only through the calls' writes; a
        // turn whose plugins wrote nothing, as the start's, whose events
        // they only take, draws no frame more.
        if self.plugins.take_written() {
            for &window in self.windows.keys() {
                platform.request_frame(window);
            }
        }
    }

    /// Arms the platform's timer at the time of the first closed tab that
    /// the workspace keeps to close for good; none while it keeps none.
    pub(super) fn arm_closed_timer(&mut self, platform: &mut dyn Platform) {
        match self.workspace.next_closed_due() {
            Some(at) if self.closed_timer.is_none_or(|(_, armed)| armed != at) => {
                if let Some((timer, _)) = self.closed_timer.take() {
                    platform.cancel_timer(timer);
                }
                self.closed_timer = Some((platform.start_timer(at), at));
            }
            None => {
                if let Some((timer, _)) = self.closed_timer.take() {
                    platform.cancel_timer(timer);
                }
            }
            Some(_) => {}
        }
    }

    /// Arms the platform's timer at which the plugins' popups that wait for
    /// the keyboard look again, once; none while none waits.
    pub(super) fn arm_popup_timer(&mut self, platform: &mut dyn Platform) {
        match self.workspace.popups_due(Instant::now()) {
            Some(at) if self.popup_timer.is_none() => {
                self.popup_timer = Some(platform.start_timer(at));
            }
            None => {
                if let Some(timer) = self.popup_timer.take() {
                    platform.cancel_timer(timer);
                }
            }
            Some(_) => {}
        }
    }

    /// Gives the keyboard to the panes that waited for it, the plugins'
    /// popups and the panes that a plugin moved it to, as the user paused
    /// and the pane that has it hides no input, each in its window, which
    /// takes the focus, and its tab, and then to the plugins' views that
    /// waited for it; the others wait on, and so do those
    /// of a window whose keyboard a panel, a sheet, a selection that the
    /// mouse holds or a composition under way holds, or of the window in
    /// front so held, and all of them while no window of the app's has the
    /// focus, which none of them brings forward. A session that a plugin
    /// switched to or made as the user typed shows then, its first window
    /// opening.
    fn give_popups_keyboard(&mut self, platform: &mut dyn Platform) {
        for pane in self.workspace.popups_ready(Instant::now()) {
            let Some(window) = self.window_of(pane) else {
                continue;
            };
            let front = platform.focused_window();
            let held = front.is_none()
                || [Some(window), front]
                    .into_iter()
                    .flatten()
                    .any(|window| self.keyboard_taken(window));
            if held {
                self.workspace.wait_for_keyboard(pane);
                continue;
            }
            if front != Some(window) {
                platform.focus_window(window);
            }
            if let Some(tab) = self.workspace.tab_of(pane) {
                self.workspace.activate_tab(tab);
            }
            self.focus_pane(platform, window, pane);
            platform.request_frame(window);
        }
        self.give_views_keyboard(platform);
        let taken = platform
            .focused_window()
            .is_some_and(|front| self.keyboard_taken(front));
        if !taken && let Some(waiting) = self.workspace.session_ready(Instant::now()) {
            self.show_waiting_session(platform, &waiting);
        }
        self.events(platform);
        self.arm_popup_timer(platform);
    }

    /// Whether the keyboard of `window` is taken from its pane, by a panel,
    /// a sheet, a press of the mouse that goes on, as a selection or a
    /// drag, or a composition under way, so that what waits for the
    /// keyboard waits on, rather than end the press halfway.
    fn keyboard_taken(&self, window: WindowId) -> bool {
        let held = self.windows.get(&window).is_some_and(|state| {
            !state.pane_has_focus() || state.pressing() || state.preedit.is_some()
        });
        held || self.drags_out(window) || self.asks_on(window)
    }

    /// Does `act`, a command's run or a key's press that `plugin` asked of
    /// its call's `chain`: a chain of the user's ask, whenever its call
    /// ended, asks for what it does too; a plugin other than Lokyr's own
    /// moves not the keyboard that the user types into, which goes back to
    /// the user's pane after it, the pane that it moved it to waiting for
    /// the pause; and a popup that it opens names the plugin.
    fn as_plugin_asks(
        &mut self,
        platform: &mut dyn Platform,
        plugin: String,
        chain: plugins::Chain,
        act: impl FnOnce(&mut Self, &mut dyn Platform),
    ) {
        // Its call's own act, if one began it, whatever act this turn
        // holds: a timer's call served in the turn of the user's key asks
        // for nothing.
        let was = self.workspace.set_asked(chain.asked);
        let held = self.held_keyboard(platform, &plugin);
        let holding = std::mem::replace(&mut self.held_run, held.is_some());
        let asked = self.asked_by.replace(plugin);
        act(self, platform);
        self.asked_by = asked;
        self.held_run = holding;
        self.workspace.set_asked(was);
        if let Some(held) = held {
            self.give_keyboard_back(platform, held);
        }
    }

    /// The window in front and its pane with the keyboard, and the windows
    /// that show, while a command that `plugin` runs, or a key that it
    /// presses, may move the keyboard that the user types into, as the
    /// plugin is not one of Lokyr's own; of no terminals' window in front,
    /// the one that the user left, whose keyboard stays where the user left
    /// it. None otherwise.
    fn held_keyboard(&self, platform: &dyn Platform, plugin: &str) -> Option<HeldKeyboard> {
        if !self.plugins.is_third_party(plugin) {
            return None;
        }
        let front = self.user_window(platform)?;
        let shown = self.windows.get(&front)?.window;
        let pane = self.workspace.active_pane(shown)?;
        self.workspace
            .keyboard_held(shown, Instant::now())
            .then(|| HeldKeyboard {
                front,
                pane,
                focus: self.focus_holder(platform).unwrap_or(front),
                windows: self.windows.keys().copied().collect(),
            })
    }

    /// Gives the keyboard of the window in front back to the user's pane,
    /// as [`App::held_keyboard`] found it, if a plugin's command moved it,
    /// the pane that it moved it to waiting for the pause; the windows that
    /// the command opened leave the focus to the window that had it.
    fn give_keyboard_back(&mut self, platform: &mut dyn Platform, held: HeldKeyboard) {
        let shown = self.windows.get(&held.front).map(|state| state.window);
        if let Some(shown) = shown
            && self.workspace.give_keyboard_back(shown, held.pane)
        {
            self.keyboard_moved(platform, held.front);
            self.show_title(platform, held.front);
        }
        self.leave_focus(platform, Some((held.focus, held.windows)));
    }

    /// The terminals' window that the user left, while none of them has
    /// the focus, as the workspace tells, or else the window with the
    /// focus.
    fn user_window(&self, platform: &dyn Platform) -> Option<WindowId> {
        let left = self.workspace.left_window().and_then(|left| {
            self.windows
                .iter()
                .find(|(_, state)| state.window == left)
                .map(|(&window, _)| window)
        });
        left.or_else(|| platform.focused_window())
    }

    /// The window with the focus, as [`App::focus_holder`] finds it, and
    /// the windows that show, before a window that leaves the focus to it
    /// opens, as `held` says; none otherwise. The focus goes back to the
    /// window that had it alone: the terminals' window left behind the
    /// settings' takes none of the keys typed into them.
    fn holding(
        &self,
        platform: &dyn Platform,
        held: bool,
    ) -> Option<(WindowId, BTreeSet<WindowId>)> {
        let front = self.focus_holder(platform).filter(|_| held)?;
        Some((front, self.windows.keys().copied().collect()))
    }

    /// The window with the focus, the settings' window too, or of none the
    /// terminals' window that the user left: the one that a window that a
    /// plugin opens or shows as the user types leaves the focus to.
    fn focus_holder(&self, platform: &dyn Platform) -> Option<WindowId> {
        platform
            .focused_window()
            .filter(|window| self.windows.contains_key(window))
            .or_else(|| self.user_window(platform))
    }

    /// Gives the focus back to the window in front, of `holding`, if
    /// windows opened since that are none of its windows, each of whose
    /// pane with the keyboard waits for the pause, as a plugin opened them
    /// while the user typed. While no window of the app's has the focus,
    /// the app behind another, none takes it: the app stays behind.
    fn leave_focus(
        &mut self,
        platform: &mut dyn Platform,
        holding: Option<(WindowId, BTreeSet<WindowId>)>,
    ) {
        let Some((front, windows)) = holding else {
            return;
        };
        let opened: Vec<WindowId> = self
            .windows
            .keys()
            .copied()
            .filter(|window| !windows.contains(window))
            .collect();
        self.leave_focus_of(platform, front, opened);
    }

    /// Gives the focus back to `front`, the window that had it, from `shown`,
    /// the windows that a plugin opened or showed while the user typed,
    /// each of whose pane with the keyboard waits for the pause; nothing of
    /// none shown, nor of a `front` that closed. While no window of the
    /// app's has the focus, none takes it.
    fn leave_focus_of(
        &mut self,
        platform: &mut dyn Platform,
        front: WindowId,
        shown: Vec<WindowId>,
    ) {
        if shown.is_empty() || !self.windows.contains_key(&front) {
            return;
        }
        for window in shown {
            let pane = self
                .windows
                .get(&window)
                .and_then(|state| self.workspace.active_pane(state.window));
            if let Some(pane) = pane {
                self.workspace.begin_waiting_for_keyboard(pane);
            }
        }
        if platform.focused_window().is_some() {
            platform.focus_window(front);
        }
        self.arm_popup_timer(platform);
    }

    /// Arms the platform's timer at the time of the next of the plugins'
    /// timers, as their calls started and cancelled them and as they
    /// fired; none while no plugin's timer waits, which costs nothing.
    fn arm_plugin_timer(&mut self, platform: &mut dyn Platform) {
        match self.plugins.next_timer() {
            Some(at) if self.plugin_timer.is_none_or(|(_, armed)| armed != at) => {
                if let Some((timer, _)) = self.plugin_timer.take() {
                    platform.cancel_timer(timer);
                }
                self.plugin_timer = Some((platform.start_timer(at), at));
            }
            None => {
                if let Some((timer, _)) = self.plugin_timer.take() {
                    platform.cancel_timer(timer);
                }
            }
            Some(_) => {}
        }
    }

    /// Gives the text `size`, in points, or the config's with `None`, in
    /// every window; a font that fails leaves the one in force, as the log
    /// tells.
    fn set_font_size(&mut self, platform: &mut dyn Platform, size: Option<f32>) {
        let font = sized(&self.font_in_force(), size);
        if let Some(drawing) = &mut self.drawing
            && let Err(error) = drawing.set_font(font)
        {
            eprintln!("lokyr: {error}");
            return;
        }
        self.font_size = size;
        for &window in self.windows.keys() {
            platform.request_frame(window);
        }
    }

    /// Gathers what the sessions of `panes` told, and of those that waited
    /// for their turn, and acts on it; a timer brings the turn of those
    /// that wait still.
    fn collect(&mut self, platform: &mut dyn Platform, panes: &[PaneId]) {
        // Their programs and agents first, so that what their output tells
        // counts, as an agent's first request or a program's first title,
        // which goes as the program leaves: a look at each foreground's
        // group and its program's path, as a shell's `exec` changes the
        // program of the same group, some microseconds, which the tab's
        // place takes again below.
        for &pane in panes {
            let shown = self.workspace.pane(pane).filter(|shown| !shown.is_kept());
            let program = shown.and_then(Pane::foreground_program).unwrap_or_default();
            let running = shown.is_some_and(|shown| shown.is_at_work(&program));
            if let Some(alternate) = shown.map(Pane::is_alternate_screen) {
                self.workspace.set_pane_running(pane, running, alternate);
            }
            self.look_at_agent(pane, &program, running);
        }
        let due = self.workspace.collect(panes, Instant::now());
        // The tabs of the panes whose output came take their places anew,
        // and their headers.
        for &pane in panes {
            self.look_at_tab_place(pane);
        }
        self.workspace.look_at_headers(panes);
        self.events(platform);
        if let Some(due) = due
            && self.told_timer.is_none_or(|(_, at)| at > due)
        {
            if let Some((timer, _)) = self.told_timer.take() {
                platform.cancel_timer(timer);
            }
            self.told_timer = Some((platform.start_timer(due), due));
        }
    }

    /// Ends a turn of the main thread: the workspace's events, whose
    /// changes the plugins take; what the plugins' threads and the reads of
    /// rows sent since, which a command's failure among tells the user;
    /// then the plugins' events delivered, a batch to each plugin of those
    /// that it subscribed to, whose calls' requests the app then takes, and
    /// whose writes' changes of the workspace the windows follow. A turn
    /// without events costs nothing. A command that the user ran in it
    /// asks for nothing more after it, but in its chain's calls, which
    /// keep the ask.
    fn end_turn(&mut self, platform: &mut dyn Platform) {
        self.settle_turn(platform);
        self.workspace.turn_ended();
    }

    /// Ends a turn as [`App::end_turn`] does, but for the user's ask.
    fn settle_turn(&mut self, platform: &mut dyn Platform) {
        self.events(platform);
        // The install's item, of a look that found a pane's ssh session, or
        // its end, as no frame may come of it.
        if std::mem::take(&mut self.ssh_changed) {
            self.settle_host_item(platform);
            self.tell_lacking_hosts(platform);
        }
        // The settings tab's page that shows now, for its plugin.
        self.settle_page();
        // The lines and the ends of the packages' jobs, for their plugins.
        self.take_packages(platform);
        // The saves' files written, for their plugins.
        self.take_written(platform);
        self.settle_history(platform);
        let served = if self.plugins.waiting() {
            self.with_plugins(platform, Plugins::serve)
        } else {
            plugins::Served::default()
        };
        for error in served.commands {
            self.report(
                platform,
                Diagnostic::new(error.code, error.message, About::Other),
            );
        }
        for error in &served.errors {
            eprintln!("lokyr: {error}");
        }
        let ui_events = std::mem::take(&mut self.ui_events);
        // A plugin's state that a call changed, or a plugin installed or
        // removed, which the plugins that follow them hear in this turn.
        self.plugins.look_at_changes();
        let delivers = self.plugins.has_events();
        let rendered = std::mem::take(&mut self.rendered_slots);
        if ui_events.is_empty() && !delivers && !rendered && !served.any {
            // The keys recorded while a field that records a shortcut has
            // the keyboard, as a click or a key moved the focus.
            self.settle_recording(platform);
            self.settle_sessions(platform);
            return;
        }
        for (plugin, event) in &ui_events {
            // The app's button of the titlebar's buttons that find no room.
            if plugin == chrome::OVERFLOW {
                if event.view == notice_card::notice_view() {
                    self.notice_event(platform, event);
                } else if event.view == settings_tab::settings_view() {
                    self.settings_event(platform, event);
                } else {
                    self.overflow_event(platform, event);
                }
                continue;
            }
            if event.kind.is_act() {
                self.workspace.commanded();
            }
            let given = self.with_plugins(platform, |plugins, context| {
                plugins.ui_event(plugin, event, context)
            });
            if let Err(error) = given {
                eprintln!("lokyr: {error}");
            }
        }
        if delivers {
            for error in self.with_plugins(platform, Plugins::deliver) {
                eprintln!("lokyr: {error}");
            }
        }
        self.after_plugins(platform);
        self.settle_menu_selection(platform);
        // What the calls' writes changed of the workspace shows now, and
        // waits for the next delivery, which a turn of its own brings, as
        // no event of the platform's may come soon.
        self.events(platform);
        self.plugins.look_at_changes();
        if self.plugins.has_events() && self.deliver_timer.is_none() {
            self.deliver_timer = Some(platform.start_timer(Instant::now()));
        }
        // The keys recorded while a field that records a shortcut has the
        // keyboard, as the focus moved in the turn.
        self.settle_recording(platform);
        // The windows of the session that the turn left active show, the
        // others' hide.
        self.settle_sessions(platform);
    }

    /// Takes the workspace's events, whose changes the plugins take. A
    /// program's write to the clipboard puts its text there, and the
    /// primary selection, which macOS lacks, takes nothing; its read asks
    /// the user, once at a time for each pane.
    /// A window takes the title of its active tab, which its program's
    /// gives; a bell does what `[bell]` says, and a program's notification
    /// shows as the system's. The tabs keep their programs' colors, which
    /// the windows do not show, and a program's end waits for its status,
    /// which the exits take.
    fn events(&mut self, platform: &mut dyn Platform) {
        for event in self.workspace.take_events() {
            match event {
                Event::ClipboardWrite { target, data, .. } => {
                    if target.clipboard {
                        platform.set_clipboard_text(&String::from_utf8_lossy(&data));
                    }
                }
                Event::Terminal {
                    pane,
                    event: vt::Event::ClipboardRead(request),
                } => self.ask_clipboard_read(platform, pane, request),
                Event::TitleChanged(pane) => {
                    if let Some(window) = self.window_of(pane) {
                        self.show_title(platform, window);
                    }
                }
                Event::Bell(pane) => self.ring(platform, pane),
                Event::Terminal {
                    pane,
                    event: vt::Event::Notification { title, body },
                } => self.notify(platform, pane, &title, &body),
                Event::Changed(change) => {
                    self.follow(platform, &change);
                    self.plugins.post(plugins::Event::Workspace(change));
                }
                // The commands that the shell marked, for the plugins that
                // follow them.
                Event::Terminal {
                    pane,
                    event: vt::Event::CommandStarted(command),
                } => {
                    self.keep_started(pane);
                    self.plugins.post(plugins::Event::CommandStarted {
                        pane: host::PaneId(pane.get()),
                        command,
                    });
                    self.look_after_command(platform, pane);
                }
                Event::CommandEnded {
                    pane,
                    command,
                    status,
                    took,
                } => {
                    self.keep_ended(pane, command, status);
                    self.plugins.post(plugins::Event::CommandEnded {
                        pane: host::PaneId(pane.get()),
                        command,
                        status,
                    });
                    if let Some(took) = took {
                        self.long_command_ended(platform, pane, command, status, took);
                    }
                }
                Event::Agent {
                    pane,
                    name,
                    before,
                    now,
                    told,
                } => self.agent_changed(platform, pane, &name, (before, now), told),
                Event::Reopened(panes) => self.reopened(platform, &panes),
                Event::Triggered { pane, matches } => self.triggered(platform, pane, &matches),
                Event::Gateway(pane) => self.gateway_changed(platform, pane),
                Event::DragAsked(pane) => self.drag_out_asked(platform, pane),
                Event::Ended(_) | Event::Terminal { .. } => {}
            }
        }
        if !self.part_asks.is_empty() {
            self.drop_gone_part_asks(platform);
        }
        self.give_up_gone_drag_out(platform);
    }

    /// Follows `change`, of the workspace, as a plugin's write made it,
    /// which the app's own operations have followed already: a window
    /// that opened without one of the platform's shows in one, and one
    /// that closed with one closes it; a pane that closed is forgotten; and
    /// the windows whose tabs, panes or layouts changed take their active
    /// tab's title. They draw again as the plugins' writes ask, and the
    /// app's own operations ask for their own frames.
    fn follow(&mut self, platform: &mut dyn Platform, change: &WorkspaceEvent) {
        let showing = |app: &Self, shown: workspace::WindowId| {
            app.windows
                .iter()
                .find(|(_, state)| state.window == shown)
                .map(|(&window, _)| window)
        };
        let of_tab = |app: &Self, tab: host::TabId| {
            app.workspace
                .tab(workspace::TabId::of(tab.0))
                .and_then(|tab| showing(app, tab.window()))
        };
        let changed = match *change {
            // A window that a plugin opened as the user typed leaves the
            // focus to the user's.
            WorkspaceEvent::WindowOpened { window } => {
                let shown = workspace::WindowId::of(window.0);
                if showing(self, shown).is_none() {
                    let held = self.workspace.takes_held_window(shown);
                    let holding = self.holding(platform, held);
                    self.show_window(platform, shown);
                    self.leave_focus(platform, holding);
                }
                return;
            }
            WorkspaceEvent::WindowClosed { window } => {
                let shown = workspace::WindowId::of(window.0);
                self.placing.remove(&shown);
                if let Some(window) = showing(self, shown) {
                    self.close(platform, window);
                }
                return;
            }
            WorkspaceEvent::PaneClosed { pane, tab } => {
                // A pane of a closed tab kept to give back keeps its wakes,
                // its script and its agent, and leaves the windows' input
                // and what the plugins left on it.
                let pane = PaneId::of(pane.0);
                if self.workspace.keeps_closed_pane(pane) {
                    self.forget_input(&[pane]);
                    self.plugins.release_kept_pane(&self.workspace, pane);
                } else {
                    self.forget_panes(&[pane]);
                }
                self.close_strayed_panels(platform);
                vec![of_tab(self, tab)]
            }
            WorkspaceEvent::TabCreated { window, .. }
            | WorkspaceEvent::TabClosed { window, .. }
            | WorkspaceEvent::TabActivated { window, .. } => {
                vec![showing(self, workspace::WindowId::of(window.0))]
            }
            WorkspaceEvent::TabMoved { from, window, .. } => {
                self.close_strayed_panels(platform);
                vec![
                    showing(self, workspace::WindowId::of(from.0)),
                    showing(self, workspace::WindowId::of(window.0)),
                ]
            }
            WorkspaceEvent::PaneCreated { tab, .. }
            | WorkspaceEvent::PaneFocused { tab, .. }
            | WorkspaceEvent::LayoutChanged { tab } => vec![of_tab(self, tab)],
            // A tab's label and color, a group and a session, which the
            // plugins' views show.
            WorkspaceEvent::TabChanged { .. }
            | WorkspaceEvent::PaneChanged { .. }
            | WorkspaceEvent::GroupChanged { .. }
            | WorkspaceEvent::SessionChanged { .. } => return,
            // The panes that take the window's input, which it rings, and
            // the menu's ticks of the window in front.
            WorkspaceEvent::BroadcastChanged { window } => {
                let front = platform.focused_window();
                self.show_broadcast(platform, front);
                let shown = showing(self, workspace::WindowId::of(window.0));
                // What accessibility calls its panes changes too.
                if let Some(shown) = shown {
                    self.tell_accessibility_soon(platform, shown);
                }
                vec![shown]
            }
            WorkspaceEvent::PaneMoved { from, tab, .. } => {
                self.close_strayed_panels(platform);
                vec![of_tab(self, from), of_tab(self, tab)]
            }
        };
        // A plugin's moves do what the app's own do.
        for window in changed.into_iter().flatten() {
            self.keyboard_moved(platform, window);
            self.show_title(platform, window);
        }
    }

    /// Whether `window`, in a live resize, drew a frame within `share` of
    /// this refresh of its display. Its frames then show with Core
    /// Animation's transaction, which lets their drawables go once it is
    /// committed: the display's frame, which comes within the commit of a
    /// step's transaction, would wait for a drawable that the commit, which
    /// waits for it in turn, lets go, until the drawables' wait gives up a
    /// second later, the window held, its content stretched; it waits for
    /// the next refresh instead, past a frame within the whole of it. A
    /// step draws in its own transaction, past a frame within
    /// [`STEP_SHARE`] of the refresh: a step that waited for a frame within
    /// the whole of it, as the steps come a refresh apart, waited for the
    /// display's next frame nearly every time, which showed in a
    /// transaction of its own, so that the resize drew at half the
    /// display's rate.
    fn drew_within(&self, platform: &dyn Platform, window: WindowId, share: f64) -> bool {
        let refresh = platform.refresh_interval(window).unwrap_or_default();
        self.windows.get(&window).is_some_and(|state| {
            state.live_resize
                && state
                    .drawn_at
                    .is_some_and(|drawn| drawn.elapsed() < refresh.mul_f64(share))
        })
    }

    /// What a new window's terminal takes of the config: its `TERM`, its
    /// widths and normal form, and its scrollback's limit, within the
    /// budget that the windows share. The terminal's own `TERM`, without
    /// its entry, as outside the bundle before `cargo xtask terminfo`,
    /// gives way to `xterm-256color`, as the log tells, rather than leave
    /// the programs a terminal that they cannot know.
    fn settings(&self) -> Settings {
        spawn::settings(&self.config, &self.environment, &self.budget)
    }

    /// The platform's window that shows `pane`, in one of its tabs.
    fn window_of(&self, pane: PaneId) -> Option<WindowId> {
        let tab = self.workspace.tab(self.workspace.tab_of(pane)?)?;
        self.windows
            .iter()
            .find(|(_, state)| state.window == tab.window())
            .map(|(&window, _)| window)
    }

    /// Ticks the Window menu's Float on Top as `window`, the one in front,
    /// floats, dimmed for the quick terminal's, which floats of its own,
    /// and without a window.
    fn show_floating(&self, platform: &mut dyn Platform, window: Option<WindowId>) {
        let state = window
            .filter(|window| !self.quick.contains_key(window))
            .and_then(|window| self.windows.get(&window));
        platform.set_command_checked(FLOAT_ON_TOP, state.is_some_and(|state| state.floating));
        platform.set_command_enabled(FLOAT_ON_TOP, state.is_some());
    }

    /// Ticks the View menu's Use Transparency as `window`, the one in
    /// front, shows translucent, dimmed for one that the config keeps
    /// opaque, for the settings' window and without a window.
    pub(super) fn show_opacity(&self, platform: &mut dyn Platform, window: Option<WindowId>) {
        let translucent = window.filter(|&window| self.translucent_by_config(window));
        let opaque = translucent
            .and_then(|window| self.windows.get(&window))
            .is_none_or(|state| state.opaque);
        platform.set_command_checked(OPACITY, !opaque);
        platform.set_command_enabled(OPACITY, translucent.is_some());
    }

    /// Whether the config makes `window` translucent, a terminal's of a
    /// background's opacity below 1, whether or not it shows opaque.
    pub(super) fn translucent_by_config(&self, window: WindowId) -> bool {
        self.windows.contains_key(&window)
            && !self.shows_settings(window)
            && self.config.window.background_opacity.is_translucent()
    }

    /// Gives `window` the title of its active tab, or Lokyr's when its
    /// program gives none, after 🔔 when its bell rang while it had no
    /// focus.
    fn show_title(&mut self, platform: &mut dyn Platform, window: WindowId) {
        let title = self.title_of(window);
        let secure = self.secure_on;
        // The plugins read the title of no mark, which a single tab's title
        // in the titlebar draws in the system's place: its view renders
        // again as it changes, a bar elsewhere showing no window's title.
        if let Some(state) = self.windows.get(&window) {
            let shown = state.window;
            let titled = chrome::tab_bar_place(&state.chrome, &self.plugins)
                == lokyr_kernel::plugins::host::BarPlace::Title;
            if self.workspace.set_window_title(shown, &title) && titled {
                self.render_tab_bar(platform, shown);
            }
        }
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        // Its tab bar marks the protected input of its tab, where one
        // shows; a title in its place, of a single tab, leaves the window's
        // own the lock for its menu and the system's lists of windows.
        let titled = chrome::tab_bar_place(&state.chrome, &self.plugins)
            == lokyr_kernel::plugins::host::BarPlace::Title;
        let lock = if secure && state.focused && (!chrome::has_tab_bar(&state.chrome) || titled) {
            SECURE_MARK
        } else {
            ""
        };
        let mark = if state.bell_marked { BELL_MARK } else { "" };
        let title = format!("{lock}{mark}{title}");
        if state.title_shown.as_ref() != Some(&title) {
            platform.set_title(window, &title);
            state.title_shown = Some(title);
        }
    }

    /// Turns Secure Keyboard Entry on while the user chose it, or while the
    /// program in the window that has the focus hides what is typed, as at
    /// a password's prompt, which its terminal tells as output comes and
    /// before each key, never by a timer; off otherwise, and without a
    /// window that has the focus, as while another app is active. The
    /// focused window's title shows a lock while it is on. A fresh look at
    /// the settings of a terminal elsewhere, as of a pane of tmux's, which
    /// a key may have changed of no output.
    fn settle_secure_input(&mut self, platform: &mut dyn Platform) {
        if let Some(pane) = self
            .windows
            .values()
            .find(|state| state.focused)
            .and_then(|state| self.workspace.focused(state.window))
        {
            pane.look_at_input_again();
        }
        self.settle_secure_input_as_looked(platform);
    }

    /// Settles Secure Keyboard Entry as [`App::settle_secure_input`] does,
    /// of the last look at a terminal elsewhere, as a frame's that its
    /// output brought.
    fn settle_secure_input_as_looked(&mut self, platform: &mut dyn Platform) {
        let focused = self
            .windows
            .iter()
            .find(|(_, state)| state.focused)
            .map(|(&window, state)| (window, state.window));
        let keyboard = focused.and_then(|(_, shown)| self.workspace.focused(shown));
        let hides = keyboard.is_some_and(Pane::hides_input);
        let on = focused.is_some() && (self.secure_chosen || hides);
        // Its cursor shows a lock while it hides what is typed, as the frame
        // draws it: a frame where that changed and no output told it, as at
        // a key after a silent `stty -echo`.
        let locked = keyboard.is_some_and(|pane| {
            hides
                && !self
                    .plugins
                    .holds_cursor(lokyr_kernel::plugins::host::PaneId(pane.id().get()))
        });
        if let Some((window, _)) = focused
            && self
                .windows
                .get(&window)
                .is_some_and(|state| state.cursor_locked != locked)
        {
            platform.request_frame(window);
        }
        if on != self.secure_on {
            platform.set_secure_input(on);
            self.secure_on = on;
            let windows: Vec<WindowId> = self.windows.keys().copied().collect();
            for window in windows {
                self.show_title(platform, window);
            }
        }
        // The tab that shows in the window with the focus is marked of it.
        let marked = focused
            .filter(|_| on)
            .and_then(|(_, shown)| self.workspace.window(shown))
            .map(workspace::Window::active_tab);
        let tabs: Vec<workspace::TabId> = self
            .windows
            .values()
            .filter_map(|state| self.workspace.window(state.window))
            .flat_map(|shown| shown.tabs().to_vec())
            .collect();
        for tab in tabs {
            self.workspace.set_tab_secure(tab, Some(tab) == marked);
        }
    }

    /// The title of `window`, as [`App::base_title`] gives it, then its
    /// split pane's grid's size, as `— 100×33`, unless the config leaves it
    /// out: a floating pane's own shows in its header alone.
    fn title_of(&self, window: WindowId) -> String {
        let title = self.base_title(window);
        let grid = self
            .windows
            .get(&window)
            .and_then(|state| self.workspace.split_pane(state.window))
            .map(Pane::grid);
        match grid {
            Some(grid) if self.config.window.title_size => {
                format!("{title}{TITLE_DASH}{}×{}", grid.columns, grid.rows)
            }
            _ => title,
        }
    }

    /// The title of `window` before its size: its name, as
    /// [`App::window_name`] gives it, then the program in its foreground,
    /// as `lokyr — vim`, which a shell's title of its own, set at its
    /// prompt, would otherwise hide; but a man page's, and a program whose
    /// name is the title's.
    fn base_title(&self, window: WindowId) -> String {
        // The user's, in place of the rest.
        if let Some(title) = self
            .windows
            .get(&window)
            .and_then(|state| state.user_title.clone())
        {
            return title;
        }
        // The settings tab's, as it shows.
        let settings = self.windows.get(&window).is_some_and(|state| {
            self.workspace
                .window(state.window)
                .is_some_and(|shown| self.workspace.is_settings(shown.active_tab()))
        });
        if settings {
            return self.workspace.settings_title().to_owned();
        }
        if let Some(title) = self.tmux_title(window) {
            return title;
        }
        let name = self.window_name(window);
        let program = self
            .windows
            .get(&window)
            .filter(|state| state.page.is_none() && !state.remote)
            .map(|state| state.place.1.as_str())
            .filter(|program| !program.is_empty() && *program != name);
        match program {
            Some(program) => format!("{name}{TITLE_DASH}{program}"),
            None => name,
        }
    }

    /// The title of `window`, if it shows tmux's windows as its tabs: the
    /// name of tmux's session, then its active tab's title, tmux's window's
    /// name, as `work — editor`.
    fn tmux_title(&self, window: WindowId) -> Option<String> {
        let shown = self.windows.get(&window)?.window;
        let gateway = self.workspace.tmux_gateway_of(shown)?;
        let session = self.workspace.pane(gateway)?.gateway()?.session()?;
        let tab = self
            .workspace
            .window(shown)
            .and_then(|shown| self.workspace.tab(shown.active_tab()))
            .map(workspace::Tab::title)
            .filter(|title| !title.is_empty() && *title != session);
        Some(match tab {
            Some(tab) => format!("{session}{TITLE_DASH}{tab}"),
            None => session.to_owned(),
        })
    }

    /// The name of `window`: its active tab's title, which its program
    /// gives; or its man page's; or the last part of its program's
    /// directory, as `lokyr`; or Lokyr's.
    fn window_name(&self, window: WindowId) -> String {
        let state = self.windows.get(&window);
        state
            .and_then(|state| self.workspace.window(state.window))
            .and_then(|shown| self.workspace.tab(shown.active_tab()))
            .map(workspace::Tab::title)
            .filter(|title| !title.is_empty())
            .or_else(|| state.and_then(|state| state.page.as_deref()))
            .or_else(|| {
                state
                    .map(|state| state.place.0.as_str())
                    .filter(|directory| !directory.is_empty())
            })
            .unwrap_or(TITLE)
            .to_owned()
    }

    /// Shows `window`'s title, if it changed, after a frame, which brought
    /// `output` or not: one of output looks again at the directory and the
    /// program in its foreground, while its program runs; a look reads the
    /// terminal's foreground group and its first process's path and
    /// directory, some microseconds. A frame of output comes after what a
    /// program wrote last, as `cd`'s prompt; the titles' timer looks once
    /// more [`TITLE_LOOK`] after a window's last one, for a program that
    /// started without a word after the echo of its command, as `sleep`:
    /// a wakeup or a few a burst, and none for the cursor's blinking.
    fn refresh_title(&mut self, platform: &mut dyn Platform, window: WindowId, output: bool) {
        if output && self.look_at_place(window) {
            let now = Instant::now();
            if let Some(state) = self.windows.get_mut(&window) {
                state.output_at = Some(now);
                state.output_looks = 0;
            }
            if let Some(after) = self.title_look {
                self.arm_title_look(platform, now + after);
            }
        }
        self.show_title(platform, window);
    }

    /// Starts the titles' timer for `due`, unless it comes before.
    fn arm_title_look(&mut self, platform: &mut dyn Platform, due: Instant) {
        if self.title_timer.is_some_and(|(_, at)| at <= due) {
            return;
        }
        if let Some((timer, _)) = self.title_timer.take() {
            platform.cancel_timer(timer);
        }
        self.title_timer = Some((platform.start_timer(due), due));
    }

    /// Whether the shell of `window`'s split pane, whose program its title
    /// takes, marks its commands' starts, of its integration, which the
    /// config loads.
    fn tells_commands(&self, window: WindowId) -> bool {
        self.config.terminal.shell_integration
            && self
                .windows
                .get(&window)
                .and_then(|state| self.workspace.split_pane(state.window))
                .is_some_and(Pane::tells_commands)
    }

    /// The shell of `pane` marked a command's start: the app looks at its
    /// foreground program a few times after it, until the program shows
    /// there, whichever pane has the keyboard meanwhile.
    fn look_after_command(&mut self, platform: &mut dyn Platform, pane: PaneId) {
        if self.title_look.is_none() {
            return;
        }
        let now = Instant::now();
        self.command_looks.insert(pane, (now, 0));
        self.arm_title_look(platform, now + COMMAND_LOOKS[0]);
    }

    /// Looks at the directory and the program in the foreground of
    /// `window`'s split pane, which its title and its tab take, while its
    /// program runs, and at the program of a floating pane that has the
    /// keyboard over it, which its header takes: whether it did.
    fn look_at_place(&mut self, window: WindowId) -> bool {
        let Some(state) = self.windows.get_mut(&window) else {
            return false;
        };
        // A floating pane's place is its header's alone.
        let floating = self
            .workspace
            .focused(state.window)
            .map(Pane::id)
            .filter(|&focused| {
                self.workspace
                    .split_pane(state.window)
                    .is_some_and(|split| split.id() != focused)
            });
        let Some(pane) = self.workspace.split_pane(state.window) else {
            return false;
        };
        if pane.is_kept() {
            return false;
        }
        // A directory that cannot be read, as a program's of another user,
        // as `sudo`, keeps the one before; a place on another machine, as
        // over `ssh`, names that machine's folder, and keeps this one's
        // directory, which a new window starts in.
        let program = pane.foreground_program().unwrap_or_default();
        let remote = pane.told_host(&lokyr_pty::host_name(), &program);
        if let Some(directory) = pane.working_directory() {
            if remote.is_none() {
                state.place.0 = directory_name(&directory, std::env::home_dir().as_deref());
            }
            state.directory = Some(directory);
        }
        if let Some(remote) = &remote {
            state.place.0 = remote.title();
        }
        state.remote = remote.is_some();
        state.place.1 = program;
        let place = match remote {
            Some(_) => state.place.0.clone(),
            None => place_label(&state.place.0, &state.place.1),
        };
        let id = pane.id();
        let running = pane.is_at_work(&state.place.1);
        let alternate = pane.is_alternate_screen();
        let program = state.place.1.clone();
        self.workspace.set_pane_running(id, running, alternate);
        self.look_at_agent(id, &program, running);
        self.look_at_ssh(id, &program);
        if let Some(tab) = self.workspace.tab_of(id) {
            self.workspace.set_tab_place(tab, Some(place));
        }
        if let Some(floating) = floating {
            self.look_at_tab_place(floating);
        }
        true
    }

    /// Looks at `pane`'s program in the foreground, whether it is one other
    /// than a shell, which its tab's marks take, and gives its tab, while
    /// the pane is its split pane, its folder and that program, which the
    /// tab's label takes without a title: a look at the terminal's
    /// foreground group and its first process's path and directory, some
    /// microseconds, as the pane's output comes.
    fn look_at_tab_place(&mut self, pane: PaneId) {
        let Some(shown) = self.workspace.pane(pane).filter(|shown| !shown.is_kept()) else {
            return;
        };
        let program = shown.foreground_program().unwrap_or_default();
        let running = shown.is_at_work(&program);
        let alternate = shown.is_alternate_screen();
        let remote = shown.told_host(&lokyr_pty::host_name(), &program);
        let directory = shown.working_directory();
        self.workspace.set_pane_running(pane, running, alternate);
        self.look_at_agent(pane, &program, running);
        self.look_at_ssh(pane, &program);
        let Some(tab) = self.workspace.tab_of(pane) else {
            return;
        };
        if self
            .workspace
            .tab(tab)
            .is_none_or(|tab| tab.split_active() != pane)
        {
            return;
        }
        if let Some(remote) = remote {
            self.workspace.set_tab_place(tab, Some(remote.title()));
            return;
        }
        let Some(directory) = directory else {
            return;
        };
        let name = directory_name(&directory, std::env::home_dir().as_deref());
        self.workspace
            .set_tab_place(tab, Some(place_label(&name, &program)));
    }

    /// The titles' timer fired: the windows whose last frame of output came
    /// [`TITLE_LOOK`] or more before the time that it was for look once
    /// more; the timer starts again for the others, at the first of their
    /// times.
    fn look_at_places_again(&mut self, platform: &mut dyn Platform) {
        let (Some((_, at)), Some(first)) = (self.title_timer.take(), self.title_look) else {
            return;
        };
        let mut next: Option<Instant> = None;
        let mut sooner = |due: Instant| next = Some(next.map_or(due, |next| next.min(due)));
        let mut due = Vec::new();
        let windows: Vec<WindowId> = self.windows.keys().copied().collect();
        for window in windows {
            let told = self.tells_commands(window);
            let Some(state) = self.windows.get_mut(&window) else {
                continue;
            };
            let mut looks = false;
            // After its last output: once, of a shell that marks its
            // commands, whose marks bring their own looks; a few times
            // otherwise.
            if let Some(output) = state.output_at {
                let delay = |step: usize| match step {
                    0 => Some(first),
                    step if !told => OUTPUT_LOOKS.get(step - 1).copied(),
                    _ => None,
                };
                if let Some(after) = delay(state.output_looks)
                    && output + after <= at
                {
                    looks = true;
                    state.output_looks += 1;
                }
                match delay(state.output_looks) {
                    Some(after) => sooner(output + after),
                    None => state.output_at = None,
                }
            }
            if looks {
                due.push(window);
            }
        }
        // After a pane's command's start, while its program is not yet in
        // the foreground, whichever pane has the keyboard.
        let mut commands = Vec::new();
        self.command_looks
            .retain(|&pane, (started, step)| match COMMAND_LOOKS.get(*step) {
                Some(&after) if *started + after <= at => {
                    commands.push(pane);
                    *step += 1;
                    true
                }
                Some(&after) => {
                    sooner(*started + after);
                    true
                }
                None => false,
            });
        for pane in commands {
            self.look_at_tab_place(pane);
            self.workspace.look_at_headers(&[pane]);
            // Its title too, of the window whose split pane it is.
            let window = self
                .windows
                .iter()
                .find(|(_, state)| {
                    self.workspace
                        .split_pane(state.window)
                        .is_some_and(|split| split.id() == pane)
                })
                .map(|(&window, _)| window);
            if let Some(window) = window
                && !due.contains(&window)
            {
                due.push(window);
            }
            // A command's looks end as its program shows, or as it ends.
            let shows = self
                .workspace
                .pane(pane)
                .is_none_or(|shown| !shown.runs_command() || shown.runs_program());
            if shows {
                self.command_looks.remove(&pane);
            } else if let Some(&(started, step)) = self.command_looks.get(&pane) {
                match COMMAND_LOOKS.get(step) {
                    Some(&after) => sooner(started + after),
                    None => {
                        self.command_looks.remove(&pane);
                    }
                }
            }
        }
        for window in due {
            self.look_at_place(window);
            self.show_title(platform, window);
            let Some(shown) = self.windows.get(&window).map(|state| state.window) else {
                continue;
            };
            // The panes' headers, of a program that started without a word.
            let panes = self.workspace.panes_of(shown);
            self.workspace.look_at_headers(&panes);
        }
        if let Some(next) = next {
            self.title_timer = Some((platform.start_timer(next), next));
        }
    }

    /// Gives the app the appearance `mode`, as the user chose it from the
    /// menu: the config file takes it, or, if it cannot, as the log tells,
    /// the app keeps it until it quits, or until the config's key changes.
    fn choose_appearance(&mut self, platform: &mut dyn Platform, mode: AppearanceMode) {
        let written = match &self.config_file {
            Some(file) => config::set_string(&file.path, "app", "appearance", mode.name())
                .map_err(|error| error.to_string()),
            None => Err("there is no config file, without a home directory".to_owned()),
        };
        match written {
            Ok(()) => {
                self.config.app.appearance = mode;
                self.appearance_chosen = None;
            }
            Err(error) => {
                eprintln!("lokyr: {error}");
                eprintln!("lokyr: the appearance is {} until Lokyr quits", mode.name());
                self.appearance_chosen = Some(mode);
            }
        }
        self.show_appearance(platform);
    }

    /// Gives the platform the appearance that the user chose, or the
    /// system's, ticks its item in the View menu, and draws the panes in
    /// its theme's variant.
    fn show_appearance(&mut self, platform: &mut dyn Platform) {
        let mode = self.appearance_chosen.unwrap_or(self.config.app.appearance);
        platform.set_appearance(match mode {
            AppearanceMode::System => None,
            AppearanceMode::Light => Some(Appearance::Light),
            AppearanceMode::Dark => Some(Appearance::Dark),
        });
        for (command, choice, _) in APPEARANCES {
            platform.set_command_checked(command, choice == mode);
        }
        let appearance = platform.appearance();
        self.appearance_changed(platform, appearance);
    }

    /// Follows a closed tab that came back, of `panes`: what their sessions
    /// told while they were kept, which no look took, is looked at as their
    /// wakes come, and they take the theme's colors of now where theirs
    /// are others.
    fn reopened(&mut self, platform: &mut dyn Platform, panes: &[PaneId]) {
        let colors = self.colors(platform.appearance());
        for &pane in panes {
            if let Some(shown) = self.workspace.pane(pane) {
                shown.renew_colors(&colors);
            }
            if let Some(wake) = self.pane_wakes.get(&pane) {
                wake.wake();
            }
        }
        platform.waker().wake();
    }

    /// Asks the plugins for every view of theirs again, as what all of them
    /// draw of changed: the theme's variant, or the language.
    fn render_views(&mut self, platform: &mut dyn Platform) {
        for (plugin, view) in self.plugins.views() {
            let result = self.with_plugins(platform, |plugins, context| {
                plugins.render(&plugin, &view, context)
            });
            if let Err(error) = result {
                eprintln!("lokyr: {error}");
            }
            self.rendered_slots = true;
        }
    }

    /// The app's appearance is `appearance`: the panes take its theme's
    /// variant, every pane of every tab, and the windows draw again.
    fn appearance_changed(&mut self, platform: &mut dyn Platform, appearance: Appearance) {
        // The plugins that read the theme's tokens read them anew.
        self.plugins.post(plugins::Event::ThemeChanged);
        let colors = self.colors(appearance);
        for state in self.windows.values().filter(|state| state.page.is_none()) {
            for id in self.workspace.panes_of(state.window) {
                if let Some(pane) = self.workspace.pane(id) {
                    pane.set_colors(&colors);
                }
            }
        }
        // The plugins' views render again, of the theme's other variant.
        self.render_views(platform);
        // The chrome's tokens anew, of the theme as it is now: a theme of
        // the same terminal colors whose tokens changed, as its accent,
        // keeps the windows' looks.
        for state in self.windows.values_mut() {
            state.chrome_tokens = None;
        }
        let windows: Vec<WindowId> = self.windows.keys().copied().collect();
        for window in windows {
            if let Some(size) = platform.window_size(window) {
                self.draw(platform, window, size);
            }
        }
    }

    /// Keeps the timer of the programs' sizes at `at`, unless it comes
    /// sooner.
    fn pace_at(&mut self, platform: &mut dyn Platform, at: Instant) {
        if self.resize_timer.is_some_and(|(_, current)| current <= at) {
            return;
        }
        if let Some((timer, _)) = self.resize_timer.take() {
            platform.cancel_timer(timer);
        }
        self.resize_timer = Some((platform.start_timer(at), at));
    }
}

/// The platform's calls, each a turn of the main thread.
impl<B: Backend> App<B> {
    fn start(&mut self, platform: &mut dyn Platform) {
        self.preferred = platform.locales();
        self.texts = texts(&self.config.app.language, &self.preferred);
        self.commands = commands(&self.texts, &self.plugins);
        // The plugins' commands, registered in English, take their
        // catalogs' titles in the language shown as their activations end.
        self.activate_plugins(platform);
        // The themes before the first window, whose panes take their colors.
        self.load_themes(platform);
        self.settle_wallpaper(platform);
        // The plugins hear of the keys before the first frame, which the
        // tabs show; the menu bar waits for the launch's end.
        self.tell_keys_changed();
        self.show_appearance(platform);
        self.show_performance(platform);
        self.tell_font(platform);
        self.tell_term(platform);
        let (left, right) = self.config.keyboard.option_as_meta.sides();
        platform.set_option_as_meta(left, right);
        platform.set_press_and_hold(self.config.keyboard.press_and_hold);
        self.environment.locale =
            environment::utf8_locale(&self.preferred, &environment::system_locales());
        // The windows kept as the app last quit, or a new one; none yet
        // where the system started the app to open files, folders or
        // links, whose events came before the start and follow it, which
        // open their own windows.
        if !self.restore_windows(platform) {
            if platform.default_launch() || self.benched {
                self.open_window(platform);
            } else {
                self.untitled_timer = Some(platform.start_timer(Instant::now() + UNTITLED_WAIT));
            }
        }
        self.end_output_bench_unstarted(platform);
        self.end_startup_bench(platform);
        self.start_latency_bench(platform);
        if self.startup_bench.is_some() || self.latency_bench.is_some() {
            self.bench_deadline = Some(platform.start_timer(Instant::now() + BENCH_DEADLINE));
        }
    }

    /// The launch's end, its first windows open: what none of them needs,
    /// each once, which the plugins' activation left to it.
    fn end_launch(&mut self, platform: &mut dyn Platform) {
        self.launching = false;
        self.set_menu(platform);
        if let Some(paths) = self.theme_files.waiting.take() {
            self.theme_files.watch(platform, paths);
        }
        self.watch_wallpaper(platform);
        self.watch_installed_at_launch(platform);
        self.show_icon(platform);
        // The benches leave the user's global keys to the user's Lokyr.
        if !self.benched {
            self.take_global_keys(platform);
        }
        if let Some(file) = &mut self.config_file {
            if let Err(error) = crate::watch::make_directory(&file.path) {
                eprintln!(
                    "lokyr: the config's directory cannot be made, for {}: {error}",
                    file.path.display()
                );
            }
            file.watch(platform);
        }
        self.start_updates(platform);
    }

    fn take_app_event(&mut self, platform: &mut dyn Platform, event: AppEvent) {
        match event {
            AppEvent::Command(command) => {
                self.workspace.commanded();
                match self.menu_item(&command) {
                    Some(invocation) => self.run(platform, &invocation.command, invocation.args),
                    None => self.run(platform, &command, Args::new()),
                }
            }
            AppEvent::GlobalKey(index) => {
                if let Some((_, invocation)) = self.global_keys.get(index).cloned() {
                    self.workspace.commanded();
                    self.run(platform, &invocation.command, invocation.args);
                }
            }
            // A modifier tapped twice, to the plugins that watch it, at the
            // turn's end; it works, whatever a notice told before.
            AppEvent::DoubleTap(modifier) => {
                self.double_taps_told = None;
                self.resolve(platform, &About::DoubleTaps);
                self.plugins.double_tapped(host_modifier(modifier));
            }
            // Watched again as the app became active: the notice goes once
            // they are, or tells what holds them.
            AppEvent::DoubleTapsWatched(watching) => self.tell_double_taps(platform, watching),
            AppEvent::Reopen => self.open_window(platform),
            AppEvent::QuitRequested => self.ask_quit(platform, true),
            // What woke the application changed what a window shows, ended
            // its program, or changed the config file.
            AppEvent::Wake => {
                self.end_startup_bench(platform);
                // The panes whose sessions woke it, alone, and their
                // windows' frames.
                let changed: Vec<PaneId> = self
                    .pane_wakes
                    .iter()
                    .filter(|(_, wake)| wake.take())
                    .map(|(&pane, _)| pane)
                    .collect();
                self.collect(platform, &changed);
                self.exits(platform);
                // The targets that their threads resolved, which open.
                self.take_resolved(platform);
                // The reading waits for the changes to settle: each change
                // puts it off.
                if let Some(file) = &mut self.config_file
                    && file.changed.swap(false, Ordering::AcqRel)
                {
                    if let Some(timer) = file.reading.take() {
                        platform.cancel_timer(timer);
                    }
                    file.reading = Some(platform.start_timer(Instant::now() + SETTLE));
                }
                if self.reloads.changed.swap(false, Ordering::AcqRel) {
                    if let Some(timer) = self.reloads.timer.take() {
                        platform.cancel_timer(timer);
                    }
                    self.reloads.timer =
                        Some(platform.start_timer(Instant::now() + installed::RELOAD_SETTLE));
                }
                if let Some(file) = &mut self.permissions_file
                    && file.changed.swap(false, Ordering::AcqRel)
                {
                    if let Some(timer) = file.reading.take() {
                        platform.cancel_timer(timer);
                    }
                    file.reading = Some(platform.start_timer(Instant::now() + SETTLE));
                }
                // The parts of the themes' read off the main thread.
                self.take_themes(platform);
                let themes = &mut self.theme_files;
                if themes.changed.swap(false, Ordering::AcqRel) {
                    if let Some(timer) = themes.reading.take() {
                        platform.cancel_timer(timer);
                    }
                    themes.reading = Some(platform.start_timer(Instant::now() + SETTLE));
                }
                for pane in changed {
                    if let Some(window) = self.window_of(pane) {
                        platform.request_frame(window);
                    }
                }
                // The inline images' pictures that their thread made.
                if self.inline_images.has_made() {
                    self.request_frames(platform);
                }
                self.take_wallpaper(platform);
            }
            AppEvent::Timer(timer)
                if self
                    .latency_bench
                    .as_ref()
                    .is_some_and(|bench| bench.timer == Some(timer)) =>
            {
                self.latency_step(platform);
            }
            // The time of a failure's card came.
            AppEvent::Timer(timer)
                if self.notice.timer.is_some_and(|(armed, _)| armed == timer) =>
            {
                self.notice_timer_fired(platform);
            }
            AppEvent::Timer(timer) if self.bench_deadline == Some(timer) => {
                self.bench_deadline = None;
                self.give_up_benches(platform);
            }
            // The plugins' popups that waited for the keyboard take it, as
            // the user paused.
            AppEvent::Timer(timer) if self.popup_timer == Some(timer) => {
                self.popup_timer = None;
                self.give_popups_keyboard(platform);
            }
            // The closed tabs kept whose time came close for good, their
            // programs hung up.
            AppEvent::Timer(timer)
                if self.closed_timer.is_some_and(|(armed, _)| armed == timer) =>
            {
                self.closed_timer = None;
                let gone = self.workspace.drop_closed_tabs(Instant::now(), false);
                self.forget_panes(&gone);
                self.arm_closed_timer(platform);
            }
            // The plugins' timers whose time came fire, whose events the
            // turn's end delivers: as of the time that the platform's timer
            // was armed for, at least, which came.
            AppEvent::Timer(timer)
                if self.plugin_timer.is_some_and(|(armed, _)| armed == timer) =>
            {
                let now = Instant::now();
                let due = self.plugin_timer.take().map_or(now, |(_, at)| at.max(now));
                self.plugins.timers_due(due);
                self.arm_plugin_timer(platform);
            }
            AppEvent::Timer(timer)
                if self
                    .restart_timer
                    .is_some_and(|(restart, _)| restart == timer) =>
            {
                self.restart_timer = None;
                let now = Instant::now();
                for error in self.with_plugins(platform, |plugins, context| {
                    plugins.restart_due(now, context)
                }) {
                    eprintln!("lokyr: {error}");
                }
                self.after_plugins(platform);
            }
            AppEvent::Timer(timer) if self.taildrop.is_timer(timer) => {
                self.taildrop_timer(platform, timer);
            }
            AppEvent::Timer(timer) if self.automations.is_timer(timer) => {
                let now = self.automations.fired_at(Instant::now());
                self.automations_late(platform, now);
            }
            // A script's or a shortcut's request, to the automation's plugin.
            AppEvent::Automation {
                id,
                client,
                request,
            } => self.take_automation(platform, id, client, request),
            AppEvent::Timer(timer) if self.untitled_timer == Some(timer) => {
                self.untitled_timer = None;
                if self
                    .windows
                    .keys()
                    .all(|window| self.quick.contains_key(window))
                {
                    self.open_window(platform);
                }
            }
            AppEvent::Timer(timer) if self.told_timer.is_some_and(|(told, _)| told == timer) => {
                self.told_timer = None;
                self.collect(platform, &[]);
            }
            AppEvent::Timer(timer) if self.wallpaper.takes_timer(timer) => {
                self.reload_wallpaper(platform);
            }
            AppEvent::Timer(timer) if self.theme_files.reading == Some(timer) => {
                self.theme_files.reading = None;
                self.load_themes(platform);
            }
            AppEvent::Timer(timer) if self.reloads.timer == Some(timer) => {
                self.reloads.timer = None;
                self.reload_installed(platform);
            }
            AppEvent::Timer(timer)
                if self
                    .permissions_file
                    .as_ref()
                    .is_some_and(|file| file.reading == Some(timer)) =>
            {
                if let Some(file) = &mut self.permissions_file {
                    file.reading = None;
                }
                self.watch_permissions(platform);
                self.permissions_changed(platform);
            }
            AppEvent::Timer(timer)
                if self
                    .config_file
                    .as_ref()
                    .is_some_and(|file| file.reading == Some(timer)) =>
            {
                if let Some(file) = &mut self.config_file {
                    file.reading = None;
                }
                self.reload(platform);
            }
            // The programs whose grid changed within their pace learn it.
            AppEvent::Timer(timer)
                if self.resize_timer.is_some_and(|(resize, _)| resize == timer) =>
            {
                let Some((_, at)) = self.resize_timer.take() else {
                    return;
                };
                // The timer fires once its time has come, or later.
                let now = Instant::now().max(at);
                let next = self
                    .workspace
                    .panes_mut()
                    .filter_map(|pane| pane.pace(now))
                    .min();
                if let Some(next) = next {
                    self.pace_at(platform, next);
                }
                // The screens that waited for their programs' drawing at a
                // new size show, whether it came or not.
                self.request_frames(platform);
            }
            // The performance's panel measures again.
            AppEvent::Timer(timer)
                if self
                    .performance
                    .as_ref()
                    .is_some_and(|shown| shown.timer == Some(timer)) =>
            {
                self.measure_performance(platform);
            }
            // The titles look once more after a burst of output.
            AppEvent::Timer(timer) if self.title_timer.is_some_and(|(title, _)| title == timer) => {
                self.look_at_places_again(platform);
            }
            // The panes' scroll bars that showed a while fade.
            AppEvent::Timer(timer) if self.bar_timer.is_some_and(|(bar, _)| bar == timer) => {
                self.bar_timer_fired(platform);
            }
            // A press held over a scroll bar's track pages again.
            AppEvent::Timer(timer) if self.page_timer.is_some_and(|(page, _)| page == timer) => {
                self.page_timer_fired(platform);
            }
            // A selection dragged past a window's edge scrolls its view.
            AppEvent::Timer(timer) if self.scroll_timer == Some(timer) => {
                self.scroll_selections(platform);
            }
            // The windows' flashes end.
            AppEvent::Timer(timer) if self.flash_timer == Some(timer) => {
                self.flash_timer = None;
                for (&window, state) in &mut self.windows {
                    if state.flash_until.take().is_some() {
                        platform.request_frame(window);
                    }
                }
            }
            AppEvent::Timer(timer) if self.access_timer == Some(timer) => {
                self.accessibility_due(platform);
            }
            // A turn for the plugins' events, which its end delivers.
            AppEvent::Timer(timer) if self.deliver_timer == Some(timer) => {
                self.deliver_timer = None;
            }
            // A tooltip of a slot's view shows.
            AppEvent::Timer(timer) if self.tooltip_timer.is_some_and(|(due, _)| due == timer) => {
                self.tooltips_due(platform);
            }
            AppEvent::Timer(timer) if self.exit_timer == Some(timer) => {
                self.exit_timer = None;
                self.exits(platform);
            }
            // The labels of the grids' sizes that end go.
            AppEvent::Timer(timer) if self.label_timer.is_some_and(|(label, _)| label == timer) => {
                // Its time, which has come, ends the labels of that time.
                let now = self
                    .label_timer
                    .take()
                    .map_or_else(Instant::now, |(_, at)| at.max(Instant::now()));
                let mut next = None;
                for (&window, state) in &mut self.windows {
                    match state.size_label {
                        // The end of its live resize starts its time.
                        Some(_) if state.live_resize => {}
                        Some(until) if until <= now => {
                            state.size_label = None;
                            platform.request_frame(window);
                        }
                        Some(until) => {
                            next = Some(next.map_or(until, |next: Instant| next.min(until)));
                        }
                        None => {}
                    }
                }
                if let Some(next) = next {
                    self.label_at(platform, next);
                }
            }
            // A blinking cursor changes.
            AppEvent::Timer(timer) if self.blink_timer.is_some_and(|(blink, _)| blink == timer) => {
                self.blink_timer = None;
                for (&window, state) in &self.windows {
                    if state.blinking {
                        platform.request_frame(window);
                    }
                }
            }
            // A click on a program's notification brings its window forward.
            // The text editor did not open the config file, as the system
            // told once it had taken the open on.
            AppEvent::OpenFailed { target, error } => {
                let config = self
                    .config_file
                    .as_ref()
                    .is_some_and(|file| file.path.display().to_string() == target);
                if config {
                    self.tell_settings_failed(platform, error);
                } else {
                    eprintln!("lokyr: {error}");
                }
            }
            AppEvent::NotificationClicked(window, id) => {
                self.notification_clicked(platform, window, id);
            }
            AppEvent::AlertClosed {
                alert,
                button,
                suppressed,
                text,
            } => self.alert_closed(platform, alert, (button, suppressed), text.as_deref()),
            AppEvent::FilesChosen(paths) => self.themes_chosen(platform, paths),
            AppEvent::SavePanelClosed { panel, path } => {
                self.save_panel_closed(platform, panel, path);
            }
            AppEvent::AppearanceChanged(appearance) => {
                self.appearance_changed(platform, appearance);
            }
            // The panes' bars show otherwise, and keep their room at the
            // panes' right or give it back: each window's next frame lays
            // its panes out anew, their grids too.
            AppEvent::ScrollersChanged => {
                for &window in self.windows.keys() {
                    platform.request_frame(window);
                }
            }
            AppEvent::OpenFiles(paths) => self.open_files(platform, paths),
            AppEvent::OpenFolders { folders, tabs } => self.open_folders(platform, folders, tabs),
            AppEvent::OpenUrls(links) => self.open_links(platform, &links),
            AppEvent::DefaultTerminalMade { failed } => {
                self.default_terminal_made(platform, &failed);
            }
            AppEvent::DefaultTerminalKnown => self.show_default_terminal(platform),
            AppEvent::ToolsLinked(outcome) => self.tools_linked(platform, &outcome),
            AppEvent::ColorPicked(color) => {
                if let Some((plugin, _)) = &self.color_panel {
                    let color = themes::ThemeColor {
                        red: color.red,
                        green: color.green,
                        blue: color.blue,
                        alpha: color.alpha,
                    };
                    self.plugins.color_picked(plugin, color);
                }
            }
            AppEvent::ColorPanelClosed => {
                if let Some((plugin, _)) = self.color_panel.take() {
                    self.plugins.color_panel_closed(&plugin);
                }
            }
            AppEvent::QuickLookClosed => self.quick_look_closed(platform),
            // To another window or app, while the preview still shows: the
            // plugins hear of it now, and no more as the preview closes.
            AppEvent::QuickLookLeft if self.quick_look != platform.focused_window() => {
                self.quick_look_closed(platform);
            }
            _ => {}
        }
    }

    /// The system's preview closed: the window that it showed over, whose
    /// loss of the focus to it the plugins were not told, lost it if another
    /// window or app has it now, as a quick window that hides with it.
    fn quick_look_closed(&mut self, platform: &mut dyn Platform) {
        if let Some(window) = self.quick_look.take() {
            self.tell_focus_lost(platform, window);
        }
    }

    /// Tells the plugins that `window`, which the system's preview showed
    /// over, lost the focus, if another window or app has it.
    fn tell_focus_lost(&mut self, platform: &mut dyn Platform, window: WindowId) {
        if platform.focused_window() != Some(window)
            && !self.shows_settings(window)
            && let Some(state) = self.windows.get(&window)
        {
            self.plugins
                .post(lokyr_kernel::plugins::Event::WindowFocus {
                    window: state.window.into(),
                    focused: false,
                });
        }
    }

    fn take_window_event(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        event: WindowEvent,
    ) {
        if input::goes_on(&event) {
            self.resolutions.no_preview();
        }
        // A window of a session that hides, which keeps the keyboard as it
        // animates out of full screen, takes no keys, text, clicks nor
        // scrolls: they would reach the session left.
        let input = matches!(
            event,
            WindowEvent::Key(_)
                | WindowEvent::Ime(_)
                | WindowEvent::MouseButton { .. }
                | WindowEvent::ForceClick { .. }
                | WindowEvent::Scroll { .. }
                | WindowEvent::DragOver(_)
                | WindowEvent::Dropped(_)
        );
        if input
            && self
                .windows
                .get(&window)
                .is_some_and(|state| state.session_hidden)
        {
            return;
        }
        match event {
            // A step of a live resize draws at once, so that the content
            // follows the edge, but not within half a refresh of the last
            // frame, the display's frames not within a whole one: see
            // `drew_within`.
            WindowEvent::Resized(size) | WindowEvent::ScaleChanged(size) => {
                if self.drew_within(platform, window, STEP_SHARE) {
                    platform.request_frame(window);
                } else {
                    self.draw(platform, window, size);
                }
            }
            // A live resize presents its frames with Core Animation's
            // transaction, which moves the window's edge; its label of the
            // grid's size stays a moment after it ends.
            WindowEvent::LiveResize(resizing) => {
                // Its end tells the programs their last grids, within the
                // pace of their last signals, as its steps do.
                if !resizing {
                    let shown = self.windows.get(&window).map(|state| state.window);
                    let now = Instant::now();
                    let panes = shown.map(|shown| self.workspace.panes_of(shown));
                    let due = panes
                        .into_iter()
                        .flatten()
                        .filter_map(|pane| self.workspace.pane_mut(pane)?.end_live_resize(now))
                        .min();
                    if let Some(due) = due {
                        self.pace_at(platform, due);
                    }
                }
                if let Some(state) = self.windows.get_mut(&window) {
                    state.live_resize = resizing;
                    if let Some(surface) = &state.surface {
                        surface.set_presents_with_transaction(resizing);
                    }
                    if !resizing && state.size_label.is_some() {
                        let until = Instant::now() + size_label::HOLD;
                        state.size_label = Some(until);
                        self.label_at(platform, until);
                    }
                    platform.request_frame(window);
                }
            }
            WindowEvent::Frame => {
                if self.drew_within(platform, window, 1.0) {
                    platform.request_frame(window);
                } else if let Some(size) = platform.window_size(window) {
                    self.draw(platform, window, size);
                }
            }
            // The focus, and a key, start the cursor blinking again, on.
            // A window that loses the focus forgets the keys that the keymap
            // took, whose releases go elsewhere, and the panes that took
            // the keys that are down, whose repeats it takes no more.
            // A window that takes the focus loses its bell's mark.
            WindowEvent::Focused(focused) => {
                // Command's release, out of the window, comes to another,
                // and Control's, which lets the order of the tabs' use go.
                // The drags and presses under way end as their releases would,
                // which go elsewhere.
                if !focused {
                    self.command_held = false;
                    self.workspace.hold_tab_order(false);
                    self.tell_pointer(platform, window, None, lokyr_platform_core::Modifiers::NONE);
                    self.surface_cancel(platform, window);
                    self.let_go(platform, window);
                }
                let settings = self.shows_settings(window);
                if let Some(state) = self.windows.get_mut(&window) {
                    // A program that asked learns of it, while its pane has
                    // the window's keyboard rather than a slot's view.
                    if let Some(pane) = self.workspace.focused(state.window)
                        && state.pane_has_focus()
                    {
                        pane.focus(focused);
                    }
                    state.focused = focused;
                    if focused && !settings {
                        self.front = Some(window);
                    }
                    if focused {
                        state.blink.restart(Instant::now());
                    } else {
                        state.taken.clear();
                        state.key_panes.clear();
                    }
                    platform.request_frame(window);
                    // Its title takes the lock, or leaves it, and its bell's
                    // mark goes with the focus, its shown tab's too, which
                    // the workspace marks of a bell while it has not.
                    let shown = state.window;
                    self.workspace.set_window_focused(shown, focused);
                    if focused {
                        self.mark_bell(platform, window, false);
                    }
                    // The triggers' notifications that came while Lokyr was
                    // behind are seen, which the Dock's badge counted.
                    if focused && self.triggered.seen() {
                        self.show_badge(platform);
                    }
                    self.settle_secure_input(platform);
                    self.show_title(platform, window);
                }
                self.settle_recording(platform);
                self.settle_host_item(platform);
                self.settle_tmux_items(platform);
                if focused {
                    self.session_focused(platform, window);
                    self.show_floating(platform, Some(window));
                    self.show_opacity(platform, Some(window));
                    self.show_broadcast(platform, Some(window));
                }
                // The plugins hear it, but of a question on the window, which
                // takes the focus as a part of it, or of the system's preview,
                // and of the settings' window of their own, which is none to
                // them.
                if let Some(state) = self.windows.get(&window)
                    && (focused || !(self.asks_on(window) || self.quick_look == Some(window)))
                    && !settings
                {
                    let shown = state.window;
                    self.plugins
                        .post(lokyr_kernel::plugins::Event::WindowFocus {
                            window: shown.into(),
                            focused,
                        });
                }
            }
            // A key goes to the program, and starts the cursor blinking
            // again, on; a key that types or acts, not a modifier, a lock,
            // Fn or a Command key that no menu took, closes a window whose
            // program ended.
            WindowEvent::Key(key) => self.key(platform, window, &key),
            WindowEvent::Ime(ime) => self.ime(platform, window, ime),
            WindowEvent::MouseButton {
                button,
                pressed,
                position,
                mods,
                clicks,
            } => self.mouse_button(platform, window, (button, pressed, clicks), position, mods),
            WindowEvent::ForceClick { position, mods } => {
                self.force_click(platform, window, position, mods);
            }
            WindowEvent::MouseMoved { position, mods } => {
                self.mouse_moved(platform, window, position, mods);
            }
            WindowEvent::MouseExited => {
                self.bar_hovered(platform, window, None);
                self.floating_hovered(platform, window, None);
                self.note_hovered(platform, window, None);
                self.surface_exited(platform, window);
            }
            WindowEvent::Scroll {
                delta,
                phase,
                momentum,
                position,
                mods,
            } => self.scroll(platform, window, (delta, phase, momentum), position, mods),
            WindowEvent::CloseRequested => self.ask_close(platform, window),
            // An accessibility client asked for the window's tree, or for
            // an action on one of its nodes.
            WindowEvent::AccessibilityAsked => self.give_accessibility(platform, window),
            WindowEvent::AccessibilityAction(request) => {
                self.accessibility_action(platform, window, &request);
            }
            WindowEvent::DragOver(dragged) => self.dragged_over(platform, window, dragged),
            WindowEvent::DragLeft => self.drag_left(window),
            WindowEvent::Dropped(dropped) => self.dropped(platform, window, dropped),
            WindowEvent::DragOutEnded(end) => self.drag_out_ended(window, end),
            // A choice of a native menu of a plugin's panel, or of the
            // window's own.
            WindowEvent::ContextCommand(command) => {
                if !self.native_chosen(platform, window, &command) {
                    self.context_command(platform, window, &command);
                }
            }
            WindowEvent::ContextHighlighted(command) => {
                self.native_highlighted(window, command.as_deref());
            }
            WindowEvent::ContextMenuClosed => self.native_closed(platform, window),
            // A window that does not show lets its drawables go, and draws
            // again as it shows.
            WindowEvent::Occluded(occluded) => {
                if let Some(state) = self.windows.get_mut(&window) {
                    state.occluded = occluded;
                    if occluded {
                        // The next frame draws whole, as the surface lets
                        // its drawables go.
                        state.shown = None;
                        let surfaces = [
                            &state.surface,
                            &state.text_layer.surface,
                            &state.cursor_layer.surface,
                        ];
                        for surface in surfaces.into_iter().flatten() {
                            surface.release();
                        }
                    } else {
                        platform.request_frame(window);
                    }
                }
            }
        }
    }
}

/// Each call of the platform's ends a turn of the main thread, which
/// delivers the plugins' events.
impl<B: Backend> Handler for App<B> {
    fn started(&mut self, platform: &mut dyn Platform) {
        self.start(platform);
        self.end_turn(platform);
    }

    fn launched(&mut self, platform: &mut dyn Platform) {
        self.end_launch(platform);
        self.end_turn(platform);
    }

    fn app_event(&mut self, platform: &mut dyn Platform, event: AppEvent) {
        self.take_app_event(platform, event);
        self.end_turn(platform);
    }

    fn window_event(&mut self, platform: &mut dyn Platform, window: WindowId, event: WindowEvent) {
        self.take_window_event(platform, window, event);
        self.end_turn(platform);
    }
}

/// The platform's modifier of the plugins' `modifier`.
fn platform_modifier(modifier: host::Modifier) -> lokyr_platform_core::Modifier {
    match modifier {
        host::Modifier::Ctrl => lokyr_platform_core::Modifier::Control,
        host::Modifier::Alt => lokyr_platform_core::Modifier::Alt,
        host::Modifier::Cmd => lokyr_platform_core::Modifier::Command,
        host::Modifier::Shift => lokyr_platform_core::Modifier::Shift,
    }
}

/// The plugins' modifier of the platform's `modifier`.
fn host_modifier(modifier: lokyr_platform_core::Modifier) -> host::Modifier {
    match modifier {
        lokyr_platform_core::Modifier::Control => host::Modifier::Ctrl,
        lokyr_platform_core::Modifier::Alt => host::Modifier::Alt,
        lokyr_platform_core::Modifier::Command => host::Modifier::Cmd,
        lokyr_platform_core::Modifier::Shift => host::Modifier::Shift,
    }
}

/// The context of the keys in a window of `pane`: its pane has the
/// keyboard, and holds the pane's contexts, the alternate screen and the
/// selection, and its shell's prompt while it edits a line there, and
/// whether that is fish's; of none, as of a window that shows the settings
/// tab, none.
fn context(pane: Option<&Pane>) -> Context {
    let Some(pane) = pane else {
        return Context::new(Vec::<&str>::new());
    };
    let mut names = vec!["pane.focused"];
    names.extend(pane.contexts());
    let mut context = Context::new(names);
    hold_prompt(pane, &mut context);
    context
}

/// Holds in `context` the prompt of `pane`, whose shell edits a line there,
/// as its last frame shows it, and whether it is fish's, or this machine's
/// zsh's, which tells what completes a word of it.
fn hold_prompt(pane: &Pane, context: &mut Context) {
    if pane.shown_line().is_some() {
        context.hold(PROMPT);
        if pane.shown_line_suggested() {
            context.hold("pane.fish");
        }
        if pane.shown_line_completed() {
            context.hold("pane.zsh");
        }
    }
}

/// The clipboard of the platform, for the plugins' host.
struct PlatformClipboard<'a>(&'a mut dyn Platform);

impl plugins::Clipboard for PlatformClipboard<'_> {
    fn text(&self) -> Option<String> {
        self.0.clipboard_text()
    }

    fn set_text(&mut self, text: &str) {
        self.0.set_clipboard_text(text);
    }

    fn set_image(&mut self, png: &[u8]) {
        self.0.set_clipboard_image(png);
    }
}

/// What a read of the settings tells of `error`, of a config file that does
/// not read: why, and its line and column, from 1, where it has them.
fn problem_of(error: &lokyr_kernel::config::Error) -> lokyr_kernel::plugins::host::ConfigProblem {
    let at = |value: usize| u32::try_from(value).ok();
    lokyr_kernel::plugins::host::ConfigProblem {
        message: error.message.clone(),
        line: error.position.and_then(|position| at(position.line)),
        column: error.position.and_then(|position| at(position.column)),
    }
}

/// `font`, at `size` in points when it is one, rather than its own.
fn sized(font: &FontConfig, size: Option<f32>) -> FontConfig {
    let size = size.and_then(|size| lokyr_text_core::Size::try_from(f64::from(size)).ok());
    FontConfig {
        size: size.unwrap_or(font.size),
        ..font.clone()
    }
}

/// The default bindings, the active plugins', of the commands that
/// `commands` holds: a plugin's binding of a command that no plugin
/// registers, as one of a plugin turned off, takes no key.
fn bindings(plugins: &Plugins, commands: &Registry) -> Vec<Binding> {
    plugins
        .bindings()
        .filter(|binding| commands.get(&binding.invocation.command).is_some())
        .cloned()
        .collect()
}

/// The registrations of the build's plugins, its distribution's; a test
/// of another system than the Mac takes the Mac's default shortcuts first,
/// as the tests press them.
fn registrations() -> Vec<plugins::Registration> {
    #[cfg_attr(any(not(test), target_os = "macos"), expect(unused_mut))]
    let mut registrations = crate::dist::plugins();
    #[cfg(all(test, not(target_os = "macos")))]
    registrations.insert(0, lokyr_keymap_macos::registration());
    registrations
}

/// The address of a new issue of the repository, its text telling the
/// app's `version` and the `system`, and asking what happened, in English,
/// as the issues are.
fn issue_url(version: &str, system: &str) -> String {
    let body = format!(
        "**Lokyr**: {version}\n**System**: {system}\n\n### What happened\n\n\n### What you expected\n\n\n### How to make it happen again\n\n"
    );
    format!("{REPOSITORY}/issues/new?body={}", query_encoded(&body))
}

/// `text` as a URL's query takes it: every byte but the unreserved ones of
/// RFC 3986 percent-encoded.
fn query_encoded(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~') {
            encoded.push(char::from(byte));
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

/// The texts of the language `chosen`, as the config names it, or of the
/// first of the user's `preferred` languages that the catalogs have; a
/// language that they lack goes to the log, with those that they have.
fn texts(chosen: &str, preferred: &[String]) -> Texts {
    let available = l10n::languages(&CATALOGS);
    let (language, unknown) = l10n::choose(chosen, preferred, &available);
    if unknown {
        eprintln!(
            "lokyr: the language `{chosen}` is not one of Lokyr's: {}; the system's shows",
            available.join(", ")
        );
    }
    Texts::new(&language, &CATALOGS)
}

/// The texts that the app's command line tells, of the app's catalogs: in
/// the language `chosen`, as the config names it, or of the first of the
/// locales `preferred`, as the environment's, that the catalogs have; the
/// source's otherwise, and of a language that they lack, of which it tells
/// nothing.
pub fn command_line_texts(chosen: &str, preferred: &[String]) -> Texts {
    let available = l10n::languages(&CATALOGS);
    let (language, _) = l10n::choose(chosen, preferred, &available);
    Texts::new(&language, &CATALOGS)
}

/// The app's commands, which it runs itself, with their titles in `texts`,
/// and the active plugins'.
fn commands(texts: &Texts, plugins: &Plugins) -> Registry {
    let mut registry = Registry::new();
    let commands = [
        (ABOUT, "app-about", Category::App),
        (CHECK_UPDATES, "app-check-for-updates", Category::App),
        (REPORT_ISSUE, "app-report-issue", Category::App),
        (SETTINGS, "app-settings", Category::App),
        (SECURE_INPUT, "app-secure-keyboard-entry", Category::App),
        (DEFAULT_TERMINAL, "app-make-default-terminal", Category::App),
        (
            INSTALL_TOOLS,
            "app-install-command-line-tools",
            Category::App,
        ),
        (
            INSTALL_CLAUDE_CODE,
            "app-install-claude-code-integration",
            Category::App,
        ),
        (PERFORMANCE, "app-performance", Category::View),
        (OPEN_THEMES, "app-open-themes-folder", Category::View),
        (NEW_THEME, "app-new-theme", Category::View),
        (IMPORT_THEMES, "app-import-themes", Category::View),
        (SETTINGS_TAB, "app-settings-window", Category::App),
        (NEW_WINDOW, "window-new", Category::Windows),
        (CLOSE_WINDOW, "window-close", Category::Windows),
        (SET_TITLE, "window-set-title", Category::Windows),
        (GOTO_WINDOW, "window-goto", Category::Windows),
        (NEXT_AGENT, "window-next-agent", Category::Windows),
        (NEXT_WINDOW, "window-next", Category::Windows),
        (PREVIOUS_WINDOW, "window-previous", Category::Windows),
        (
            FLOAT_ON_TOP,
            "window-toggle-float-on-top",
            Category::Windows,
        ),
        (NEW_SESSION, "window-new-session", Category::Windows),
        (
            LAST_SESSION,
            "window-switch-to-last-session",
            Category::Windows,
        ),
        (RENAME_SESSION, "window-rename-session", Category::Windows),
        (CLOSE_SESSION, "window-close-session", Category::Windows),
        (SWITCH_SESSION, "window-switch-session", Category::Windows),
        (SAVE_LAYOUT, "window-save-layout", Category::Windows),
        (OPEN_LAYOUT, "window-open-layout", Category::Windows),
        (BROADCAST_OFF, "window-broadcast-off", Category::Input),
        (BROADCAST_TAB, "window-broadcast-to-tab", Category::Input),
        (
            BROADCAST_WINDOW,
            "window-broadcast-to-window",
            Category::Input,
        ),
        (DETACH_TMUX, "window-detach-tmux", Category::Windows),
        (
            SHOW_TMUX_GATEWAY,
            "window-show-tmux-gateway",
            Category::Windows,
        ),
        (LEAVE_BROADCAST, "pane-leave-broadcast", Category::Panes),
        (JOIN_BROADCAST, "pane-join-broadcast", Category::Panes),
        (READ_ONLY, "pane-toggle-read-only", Category::Panes),
        (ANNOTATE, "pane-annotate", Category::Edit),
        (EDIT_NOTE, "pane-edit-annotation", Category::Edit),
        (REMOVE_NOTE, "pane-remove-annotation", Category::Edit),
        (NEW_FLOATING, "pane-new-floating", Category::Panes),
        (TOGGLE_FLOATING, "pane-toggle-floating", Category::Panes),
        (FLOAT_PANE, "pane-float", Category::Panes),
        (DOCK_PANE, "pane-move-into-splits", Category::Panes),
        (POPUP, "pane-popup", Category::Panes),
        (
            INSTALL_HOST,
            "pane-install-host-integration",
            Category::Panes,
        ),
        (REMOVE_HOST, "pane-remove-host-integration", Category::Panes),
        (FORGET_COMMAND, "history-forget", Category::Edit),
        (CLEAR_HISTORY, "history-clear", Category::Edit),
        (TAKE_SUGGESTION, "pane-take-suggestion", Category::Edit),
        (
            TAKE_SUGGESTION_WORD,
            "pane-take-suggestion-word",
            Category::Edit,
        ),
        (HIDE_SUGGESTION, "pane-hide-suggestion", Category::Edit),
        (CURSOR_GUIDE, "window-toggle-cursor-guide", Category::View),
        (OPACITY, "window-toggle-opacity", Category::View),
        (QUIT, "app-quit", Category::App),
        (LOOK_UP, "pane-look-up", Category::Edit),
        (MAN_PAGE, "pane-man-page", Category::Windows),
        (MAN_SEARCH, "pane-man-search", Category::Windows),
        (SEARCH_WEB, "pane-search-web", Category::Edit),
    ]
    .into_iter()
    .chain(
        APPEARANCES
            .into_iter()
            .map(|(name, _, title)| (name, title, Category::View)),
    );
    for (name, title, category) in commands {
        // Bringing a window forward takes its number; a new theme the
        // name of the theme that it copies, of the one in force for none.
        let params = if name == GOTO_WINDOW {
            vec![Param {
                name: "index".to_owned(),
                kind: Kind::Integer,
                default: None,
            }]
        } else if name == EDIT_NOTE || name == REMOVE_NOTE {
            // The cell of the annotation, by its column and its row's
            // number, which the context menu gives.
            ["column", "row"]
                .map(|name| Param {
                    name: name.to_owned(),
                    kind: Kind::Integer,
                    default: None,
                })
                .to_vec()
        } else if name == FORGET_COMMAND {
            vec![Param {
                name: "line".to_owned(),
                kind: Kind::String,
                default: None,
            }]
        } else if name == SWITCH_SESSION || name == OPEN_LAYOUT {
            vec![Param {
                name: "name".to_owned(),
                kind: Kind::String,
                default: None,
            }]
        } else if name == POPUP {
            // Its command, of no default; its folder, the pane's in front's
            // for none; and its shares of the tab's room.
            let param = |name: &str, kind, default| Param {
                name: name.to_owned(),
                kind,
                default,
            };
            vec![
                param("command", Kind::String, None),
                param("folder", Kind::String, Some(Value::String(String::new()))),
                param(
                    "width",
                    Kind::Number,
                    Some(Value::Number(floating::POPUP_WIDTH)),
                ),
                param(
                    "height",
                    Kind::Number,
                    Some(Value::Number(floating::POPUP_HEIGHT)),
                ),
            ]
        } else if name == NEW_THEME {
            ["theme", "variant"]
                .map(|name| Param {
                    name: name.to_owned(),
                    kind: Kind::String,
                    default: Some(Value::String(String::new())),
                })
                .to_vec()
        } else {
            Vec::new()
        };
        let capabilities = command_capabilities(name);
        let command = Command {
            name: name.to_owned(),
            title: texts.text(&format!("command-{title}")),
            category,
            capabilities,
            params,
            when: if name == ANNOTATE {
                Some("selection && !alternate-screen".to_owned())
            } else if suggestions::takes(name) {
                Some(suggestions::CONTEXT.to_owned())
            } else {
                CONTEXT_ONLY.contains(&name).then(|| "selection".to_owned())
            },
        };
        if let Err(error) = registry.register(command) {
            eprintln!("lokyr: {error}");
        }
    }
    // Each of its plugin, which the plugins' reads of the commands tell.
    for (command, plugin, waits) in plugins.commands_in(texts.language()) {
        let registered = if waits {
            registry.register_waiting(command, &plugin)
        } else {
            registry.register_for(command, &plugin)
        };
        if let Err(error) = registered {
            eprintln!("lokyr: {error}");
        }
    }
    registry
}

/// The capabilities that the app's command `name` takes of a plugin that
/// runs it, those of what it does, so that a plugin runs no command that
/// does more than its capabilities allow: the workspace's writes of the
/// windows, tabs, panes, sessions and the quit; with the programs' input
/// too, of a layout's commands, a popup's and the broadcast; a pane's and
/// a window's looks; the appearance; the themes' files; the history of the
/// commands, as a plugin that reads it forgets one; what opens in
/// another app; and the user's own, of the system and the integrations,
/// which a plugin runs as the user's alone. The user's keys, menus and
/// palette take none.
fn command_capabilities(name: &str) -> Vec<lokyr_kernel::commands::Capability> {
    use lokyr_kernel::commands::Capability::{
        AppearanceWrite, Config, HistoryRead, Open, PaneView, PtyWrite, TerminalRead, UserCommands,
        WorkspaceWrite,
    };
    if name == OPEN_LAYOUT
        || name == POPUP
        || BROADCASTS.contains(&name)
        || name == LEAVE_BROADCAST
        || name == JOIN_BROADCAST
        || name == READ_ONLY
    {
        return vec![WorkspaceWrite, PtyWrite];
    }
    if APPEARANCES
        .iter()
        .any(|(appearance, ..)| *appearance == name)
    {
        return vec![AppearanceWrite];
    }
    if SESSIONS.contains(&name) {
        return vec![WorkspaceWrite];
    }
    match name {
        SWITCH_SESSION | NEW_FLOATING | TOGGLE_FLOATING | FLOAT_PANE | DOCK_PANE | NEW_WINDOW
        | CLOSE_WINDOW | GOTO_WINDOW | NEXT_WINDOW | PREVIOUS_WINDOW | NEXT_AGENT
        | FLOAT_ON_TOP | SETTINGS_TAB | QUIT | MAN_PAGE | MAN_SEARCH => vec![WorkspaceWrite],
        SET_TITLE | CURSOR_GUIDE | OPACITY | ANNOTATE | EDIT_NOTE | REMOVE_NOTE
        | HIDE_SUGGESTION => {
            vec![PaneView]
        }
        NEW_THEME | IMPORT_THEMES => vec![Config],
        FORGET_COMMAND | CLEAR_HISTORY => vec![HistoryRead],
        TAKE_SUGGESTION | TAKE_SUGGESTION_WORD => vec![PtyWrite],
        SETTINGS | OPEN_THEMES | REPORT_ISSUE => vec![Open],
        SEARCH_WEB => vec![Open, TerminalRead],
        DEFAULT_TERMINAL | INSTALL_TOOLS | INSTALL_CLAUDE_CODE | INSTALL_HOST | REMOVE_HOST
        | SECURE_INPUT | CHECK_UPDATES => {
            vec![UserCommands]
        }
        _ => Vec::new(),
    }
}
