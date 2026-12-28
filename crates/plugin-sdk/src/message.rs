//! The plugin API as messages: the requests of a plugin to the host, each
//! with the plugin that asks, the host's responses, and the events that the
//! host tells. They are plain data, which serde carries, so that a plugin
//! on the main thread, one on a thread of its own, a Luau VM, and the IPC's
//! and MCP's clients reach the host through the same messages.
//!
//! The host answers a read with its state as it handles the request, and
//! queues a write, which it applies, in the order of the plugin's writes,
//! as the plugin's call returns: a plugin that reads what it just wrote, in
//! the same call, reads the state before its write. What changes the app,
//! as a window to open or a command to run, comes once the call returns
//! too, after the writes. A plugin's declarations, its commands, its keys,
//! the events that it subscribes to and its timers, take effect at once, as
//! the host checks them; a timer's event comes to its plugin alone.
//!
//! The host gathers the events, the workspace's changes and those that
//! plugins emit, and delivers them in batches, in their order, each plugin
//! the events that it subscribed to, once a turn of the main thread: an
//! event that a call emits comes after the call returns, never within it,
//! and one that a delivery's call emits, in the next batch.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::command::{Args, Capability, Command, Error};
use crate::event::WorkspaceEvent;
use crate::host::{
    AskShell, BarPlace, Binding, Bytes, Color, CommandInfo, Completion, Current, DecorationLook,
    Direction, Edge, Found, GroupId, GroupInfo, Layout, Line, LineText, PaneId, PastCommand,
    ScreenPoint, Scroll, SearchMatch, SearchQuery, SelectionKind, SessionId, SessionInfo,
    ShellCommand, Side, StyleRun, TabId, TabInfo, TypedLine, Viewport, WindowId, WindowInfo,
};
use crate::ui::{PanelId, PanelOptions, ViewId};
use crate::view::Key;

/// A request, with the plugin that asks it, by its name, as it crosses to
/// the host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Call {
    /// The plugin that asks.
    pub caller: String,
    /// What it asks.
    pub request: Request,
}

/// The message of the error of a request that splits a floating pane,
/// which floats over its tab's layout of no layout of its own.
pub const FLOATING_SPLITS_NOT: &str = "a floating pane splits not";

/// The message of the error of a request that moves a popup out of its
/// tab, as a popup stays over the tab that it opened in.
pub const POPUP_STAYS: &str = "a popup stays over its tab";

/// The message of the error of a request that opens a popup over a tab of
/// tmux's windows, which keeps tmux's panes alone, as tmux has no floating
/// panes.
pub const TMUX_FLOATS_NOT: &str = "a tab of tmux's takes no popup";

/// The error of a request of a tab's panes, title or color, of the settings
/// tab, which has none of them.
pub const SETTINGS_TAB: &str =
    "the settings' tab has no pane, and its title and color are the host's";

/// The error of a request that puts a tab into the settings' window of
/// their own, as a new tab or one moved there, which takes none.
pub const SETTINGS_WINDOW: &str = "the settings' window takes no other tab";

/// The error of a request that closes, moves or shows the settings'
/// window of their own or its tab, or asks a question on it, which are
/// none of a plugin's: their window closes by its own button and ⌘W.
pub const SETTINGS_OWN: &str = "the settings' window is not a plugin's to close, move or ask on";

/// The error of a request that opens a panel in the settings' window of
/// their own, which shows none but those of its pages' nodes and of their
/// panels' nodes.
pub const SETTINGS_PANELS: &str =
    "the settings' window shows no panel but those of its pages' nodes and of their panels'";

/// The message of the error of [`Request::TabIntoPane`] of a pane of the
/// tab itself, which every host gives alike.
pub const OWN_PANE: &str = "a tab goes into a pane of another tab, not of its own";

/// The message of the error of [`Request::SetInactiveDim`] of a dim out of
/// its range, which every host gives alike.
pub const DIM_RANGE: &str = "a dim is a share from 0 to 1";

/// The message of the error of [`Request::StartTimer`] of a delay past
/// [`MOST_DELAY`](crate::host::MOST_DELAY), which every host gives alike.
pub const DELAY_RANGE: &str = "a timer's delay is a day at most, 86400000 ms";

/// The message of the error of [`Request::StartTimer`] of a plugin that
/// has [`MOST_TIMERS`](crate::host::MOST_TIMERS) timers, which every host
/// gives alike.
pub const TIMERS_BOUND: &str = "a plugin has 64 timers at most, until one fires or is cancelled";

pub use crate::image::IMAGES_BOUND;

/// The message of the error of [`Request::SaveFile`],
/// [`Request::ChooseFolder`] and [`Request::ChooseFile`] on a window that
/// shows a save or open panel, or that the call asked one of already, which
/// every host gives alike.
pub const SAVING: &str = "a window shows one save or open panel at a time";

/// The message of the error of [`Request::Notify`] within a second of the
/// plugin's last notice.
pub const NOTICE_PAUSED: &str = "a plugin shows a notice a second at most";

/// The message of the error of [`Request::SaveFile`],
/// [`Request::ChooseFolder`] and [`Request::ChooseFile`] of no window given
/// and none focused, which every host gives alike.
pub const NO_WINDOW: &str = "a save or open panel shows on a window, and none has the focus";

/// The message of the error of [`Request::SaveFile`],
/// [`Request::ChooseFolder`] and [`Request::ChooseFile`] of a call that no
/// act of the user's began, or that began long before, or of an act that
/// showed its panel, which every host gives alike.
pub const SAVE_UNASKED: &str = "a save or open panel shows once of each act of the user's, a command run by hand, a click in a view or an answer to a question, soon after it";

/// What a plugin asks of the host.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Request {
    /// Registers a command, whose calls come to the plugin.
    RegisterCommand(Command),
    /// Binds keys to a command, which needs not be registered yet.
    Bind(Binding),
    /// Takes away the bindings that the plugin made of these keys, in every
    /// context, however they are written, as `cmd+}` those of
    /// `cmd+shift+]`: another plugin's, and the config's, stay.
    Unbind(String),
    /// Subscribes to the events of these names: the workspace's, as
    /// `tab-created`, or plugins' own, as `search.progress`.
    Subscribe(Vec<String>),
    /// Emits an event of the plugin's own, whose name is of its namespace,
    /// as `search.progress`, to the plugins that subscribed to it, once the
    /// call returns.
    Emit {
        /// Its name, `namespace.event`.
        name: String,
        /// The id of its value's schema, as `search.progress/1`.
        schema: String,
        /// Its value.
        value: Data,
    },
    /// The registered commands, in the order of their registrations, as
    /// the menus list them.
    Commands,
    /// The items that the plugins added to the menu bar, in their menus'
    /// order, of `user-commands`, as the palette lists those whose commands
    /// take arguments.
    MenuBarItems,
    /// The themes that the app can show, the appearance in force and its
    /// theme.
    Themes,
    /// Every token of the theme of a name, or of the appearance in force's
    /// of none, as it resolves: its color and where it comes from, a file's
    /// path to a plugin of `config` alone, its name to the others.
    ThemeTokens(Option<String>),
    /// Shows the theme of a name in place of the appearance in force's,
    /// for a while, as a picker previews it, until the next preview, the
    /// theme's choice, or `None`, which shows the config's again.
    PreviewTheme(Option<String>),
    /// Names a theme in the config's `[theme]`, for the appearance of
    /// `variant`, which the app shows at once, a preview ending: a theme
    /// that is there, of either appearance.
    SetTheme {
        /// The appearance whose theme it names.
        variant: crate::theme::ThemeVariant,
        /// The theme's name.
        name: String,
    },
    /// Asks the name of a copy of the theme of a name, as Duplicate… does,
    /// and writes it into the user's themes folder, of Lokyr's format, of
    /// every color of the theme's, named in `[theme]` for its appearance:
    /// the host answers with the question's id, and the copy's name comes
    /// as [`Event::Answered`] to the plugin alone once it is written, or
    /// none as the user cancels or the copy fails, which the host tells.
    /// Of the capability `config`, Lokyr's own plugins' alone.
    CopyTheme(String),
    /// Asks the name of a new theme of Lokyr's own values of the appearance
    /// of a variant, as the Themes page's New… does, and writes it into the
    /// user's themes folder, every key written, its optional ones as
    /// comments, named in `[theme]` for its appearance: the host answers
    /// with the question's id, and the theme's name comes as
    /// [`Event::Answered`] to the plugin alone once it is written, or none
    /// as the user cancels or the write fails, which the host tells. Of the
    /// capability `config`, Lokyr's own plugins' alone.
    NewTheme(crate::theme::ThemeVariant),
    /// Asks whether to convert the `.itermcolors` theme of a name of the
    /// user's themes folder to Lokyr's format, to edit it, and converts it:
    /// a file of Lokyr's format of its colors and of its name, its
    /// `.itermcolors` file moved to the Trash, so that `[theme]` names it
    /// still. The host answers with the question's id, and the theme's
    /// name comes as [`Event::Answered`] to the plugin alone once it is
    /// converted, or none as the user cancels or the conversion fails,
    /// which the host tells. Of the capability `config`, Lokyr's own
    /// plugins' alone.
    ConvertTheme(String),
    /// Asks the new name of a theme of the user's themes folder, of either
    /// format, and renames it: its file, the name in it, and what names it,
    /// the config's `[theme]` and the folder's themes that extend it, so
    /// that a theme in use stays in use. The host answers with the
    /// question's id, and the theme's new name comes as
    /// [`Event::Answered`] to the plugin alone once it is renamed, or none
    /// as the user cancels, keeps its name, or the rename fails, which the
    /// host tells. Of the capability `config`, Lokyr's own plugins' alone.
    RenameTheme(String),
    /// Shows the color `name` of the theme `theme`, a theme of Lokyr's
    /// format of the user's themes folder, of `value` in place of its
    /// file's, for a while, as a color panel moves, wherever the theme
    /// shows, until the value is written, its write fails, its plugin
    /// stops, or a preview of none ends it, whatever the color; a value
    /// checked as [`Request::SetThemeValue`]'s is. Of the capability
    /// `config`, Lokyr's own plugins' alone.
    PreviewThemeValue {
        /// The theme's name.
        theme: String,
        /// The color's name.
        name: String,
        /// Its value shown; none shows its file's again.
        value: Option<String>,
    },
    /// Shows the system's color panel of `color`, of its opacity's slider
    /// where `alpha`, or gives it `color` where it shows: each color that
    /// the user chooses in it comes as [`Event::ColorPicked`] to the
    /// plugin alone, and its closing as [`Event::ColorPanelClosed`]; the
    /// plugin that shows it last hears it, the one before hearing it
    /// closed. Of no capability: the plugin learns the colors chosen alone;
    /// while one of Lokyr's own plugins, of `config`, shows it, another
    /// plugin's hears it closed at once, and it closes as its plugin stops.
    ShowColorPanel {
        /// The color that it shows.
        color: crate::theme::ThemeColor,
        /// Whether it shows its opacity's slider.
        alpha: bool,
    },
    /// Closes the color panel, if the plugin showed it last.
    CloseColorPanel,
    /// Sets the color `name` of the theme `theme`, a theme of Lokyr's
    /// format of the user's themes folder, to `value`, or takes it away of
    /// none, in the theme's file, which the host writes, its comments and
    /// its order kept, then reads again: a key of `[terminal]` or a color of
    /// its palette, by the names that a read of the theme's colors gives
    /// them, a color; or a token, a color or an expression of its rules,
    /// refused where its names do not resolve. Of the capability `config`,
    /// Lokyr's own plugins' alone.
    SetThemeValue {
        /// The theme's name.
        theme: String,
        /// The color's name.
        name: String,
        /// Its value, as the file writes it; none takes it away.
        value: Option<String>,
    },
    /// The system's monospaced font families, and the family in force.
    Fonts,
    /// The day of the system's clock, in days since 1970-01-01, in UTC, as
    /// a plugin that shows something once in a while counts its days.
    Day,
    /// The time of the system's clock and the local time zone's offset
    /// from UTC, as a plugin that shows a time of day reads them.
    Now,
    /// Whether a notice of the app's shows, as of a config that does not
    /// read, which a plugin's card of its own yields to.
    NoticeShows,
    /// Whether the host keeps the plugin's state between the app's runs, in
    /// a file of its own, which it does not without a state's folder: a
    /// plugin that shows something once in a while shows nothing then.
    KeepsState,
    /// Writes `bytes` as the plugin's temporary file `name`, in a folder of
    /// the plugin's own that the host empties at the quit and at the start,
    /// a file of the same name in place of the old one, marked as come from
    /// elsewhere, so that the system asks before it opens as a program: the
    /// host answers with its path, as an editor opens it. Within
    /// [`TemporaryFiles::check`](crate::host::TemporaryFiles::check)'s
    /// bounds; no capability, as the plugin's folder is its own.
    TempFile {
        /// The file's name.
        name: String,
        /// Its bytes.
        bytes: Bytes,
    },
    /// The branch of the git repository that holds the folder of this
    /// absolute path, as its `HEAD` tells, which the host reads up from the
    /// folder, a worktree's too, without running git: a detached head's
    /// short hash; none out of a repository.
    GitBranch {
        /// The folder's absolute path.
        folder: String,
    },
    /// The AI agents that run in the panes, of every window, in the
    /// windows', tabs' and panes' order, of `process-read`, as they tell
    /// the programs that run.
    Agents,
    /// The folders that the sessions' switcher lists, of `process-read`, as
    /// the panes' shells told them.
    SessionFolders,
    /// The tailnet's hosts, of `tailnet-read`, as Tailscale's command line
    /// tells them: the host's last look at once, a look anew on a thread
    /// of its own where the last is older than two seconds, none at rest.
    TailnetHosts,
    /// The hosts that the user's ssh config names, of
    /// `fs-read:~/.ssh/config` ([`crate::host::SSH_CONFIG`]): each `Host`
    /// line's names but its patterns, in the file's order, of the files
    /// that its `Include`s name under `~/.ssh` too, each name once, as a
    /// thread of the host's read them last: anew where that read is older
    /// than two seconds, none while a first read runs past a short wait.
    SshHosts,
    /// The plugins, built in and installed, in the order of their
    /// activation: each one's state and its capabilities' decisions. Of
    /// the capability `packages`, Lokyr's own plugins' alone.
    Plugins,
    /// The settings: the app's sections of its config's schema, then each
    /// plugin's of a config schema, each key of its kind and its value in
    /// force. Of the capability `config`, Lokyr's own plugins' alone.
    Settings,
    /// The styles of the font family of a name, by the names that the font
    /// gives its faces, as `Regular` or `Bold Italic`, from the lightest,
    /// each upright before its italic; none of a family that the system
    /// lacks.
    FontStyles(String),
    /// Turns the plugin of a name on or off, as its section of the config,
    /// `[plugins.<namespace>] enabled`, which the host writes, keeping the
    /// rest of the file: it stops at once, or starts anew, as the config is
    /// read again. Of the capability `packages`, Lokyr's own plugins'
    /// alone.
    SetPluginEnabled {
        /// The plugin, as `owner/name`.
        plugin: String,
        /// Whether it runs.
        enabled: bool,
    },
    /// Writes a key of the settings into the config file, keeping the rest
    /// of it and its comments, which the config read again applies at
    /// once: a key of an app's section, or of a plugin's section,
    /// `[plugins.<namespace>]`; a value that the key does not take is
    /// refused, and nothing is written; of no value, the key goes, back to
    /// its default. Of the capability `config`, Lokyr's own plugins' alone.
    SetSetting {
        /// The section, as the settings name it: an app's, as `font`, or a
        /// plugin's namespace.
        section: String,
        /// The plugin of the section, as `owner/name`; none of an app's.
        #[serde(default)]
        plugin: Option<String>,
        /// The key.
        key: String,
        /// Its value; none takes the key away.
        #[serde(default)]
        value: Option<Data>,
    },
    /// Shows the monospaced family of a name in every pane in place of the
    /// config's, for a while, as a picker previews it, until the next
    /// preview, the family's choice, or `None`, which shows the config's
    /// again.
    PreviewFont(Option<String>),
    /// Shows a face of the terminal's text in every pane of a style of the
    /// family in force, in place of the config's, for a while, as a picker
    /// previews it, a family's preview kept, until the next preview of the
    /// face or [`Request::PreviewFont`] of `None`, which shows the config's
    /// font again.
    PreviewFontStyle {
        /// The face.
        face: crate::host::FontFace,
        /// The style, by its name, one of the family's.
        style: String,
    },
    /// Names a monospaced family in the config's `[font] family`, which
    /// the app shows at once, a preview ending.
    SetFont(String),
    /// Adds a menu item of a command of its arguments, registered, to the
    /// menu bar or to the pane's context menu, for as long as the plugin
    /// runs.
    AddMenuItem(crate::host::MenuItem),
    /// Runs a command with arguments, once the call returns; the call is
    /// checked as it is asked: of a plugin of `user-commands`, as the
    /// user's, any command without a declaration.
    RunCommand {
        /// The command's name.
        name: String,
        /// Its arguments, none if not given.
        #[serde(default)]
        args: Args,
    },
    /// The clipboard's text.
    ClipboardText,
    /// Puts text on the clipboard.
    SetClipboardText(String),
    /// Puts an image on the clipboard, a PNG, in place of what it held.
    SetClipboardImage(Bytes),
    /// Keeps the system, or the system and the display, from idle sleep,
    /// or lets it sleep, as the call returns: the host holds the strongest
    /// that a plugin asks, until the plugin lets go, stops, faults or is
    /// turned off.
    KeepAwake(crate::host::Awake),
    /// Asks the user where to save bytes as a file, in the platform's save
    /// panel, a sheet on `window` or on the focused one, of the name `name`
    /// suggested: the host answers with the question's id, writes the bytes
    /// where the user chose, replacing a file that the panel confirmed, and
    /// tells the path, or none as the user cancelled, as an
    /// [`Event::Saved`] of that id, to the plugin alone. A window shows one
    /// panel at a time; no capability, as the user chooses the place. A
    /// call that the user's act began alone asks it, a command that the
    /// user ran, of a key, a menu or the palette, or a click or a choice in
    /// one of the plugin's views, so that no panel comes on its own, of a
    /// timer or an event, nor again as the user cancels it.
    SaveFile {
        /// The window, or the focused one.
        window: Option<WindowId>,
        /// The file's name, as the panel suggests it.
        name: String,
        /// Its bytes, [`MOST_BYTES`](crate::host::MOST_BYTES) at most.
        bytes: Bytes,
    },
    /// Asks the user to choose a folder, in the platform's open panel, a
    /// sheet on `window` or on the focused one, of the folder `start` shown
    /// first, or the nearest of its parents that is there: the host
    /// answers with the question's id and tells the folder's path, or none
    /// as the user cancelled, as an [`Event::FolderChosen`] of that id, to
    /// the plugin alone. As [`Request::SaveFile`] has it, a window shows
    /// one panel at a time, a save panel's or this one's, and a call that
    /// the user's act began alone asks it; no capability, as the user
    /// chooses the folder, whose path alone the plugin learns. A plugin of
    /// `config` shows it on the settings window too.
    ChooseFolder {
        /// The window, or the focused one.
        window: Option<WindowId>,
        /// The folder shown first, from `/` or `~`,
        /// [`MOST_PATH`](crate::host::MOST_PATH) bytes at most.
        start: Option<String>,
    },
    /// Asks the user to choose a file, in the platform's open panel, as
    /// [`Request::ChooseFolder`] asks for a folder: of the extensions
    /// `extensions`, or of any where it names none, the folder `start` shown
    /// first. The host answers with the question's id and tells the file's
    /// path, or none as the user cancelled, as an [`Event::FileChosen`] of
    /// that id, to the plugin alone. No capability, as the user chooses the
    /// file, whose path alone the plugin learns, never what it holds.
    ChooseFile {
        /// The window, or the focused one.
        window: Option<WindowId>,
        /// The folder shown first, from `/` or `~`,
        /// [`MOST_PATH`](crate::host::MOST_PATH) bytes at most.
        start: Option<String>,
        /// The extensions of the files that can be chosen, without their
        /// dots, as `png`, [`MOST_EXTENSIONS`](crate::host::MOST_EXTENSIONS)
        /// at most; none, of any file.
        extensions: Vec<String>,
    },
    /// Shows `text` in the host's notice card, at the panes' top right, of
    /// the icon and the color of its level and of its title, the plugin's
    /// namespace without one: it goes by itself after a while, 4 seconds
    /// of an info's or a success's, 8 of a warning's or an error's, unless
    /// the pointer rests on it, and takes the place of the plugin's last
    /// notice. Its text and title as
    /// [`check_notice`](crate::host::check_notice) bounds them, one notice
    /// each [`NOTICE_PAUSE`](crate::host::NOTICE_PAUSE) at most; no
    /// capability, as the card names the plugin.
    Notify {
        /// What it tells.
        text: String,
        /// How much it matters: an info's by default.
        #[serde(default)]
        level: crate::host::NoticeLevel,
        /// Its title, or the plugin's namespace.
        #[serde(default)]
        title: Option<String>,
    },
    /// Runs a call of the packages' service, Sleip's command of `--json`,
    /// as the call returns: the host answers with the job's id, and tells
    /// each line that the command tells as an [`Event::Package`] of that
    /// id, then its end as an [`Event::PackagesEnded`], to the plugin
    /// alone; Lokyr reloads the plugins that it installs, updates or
    /// removes. Of the capability `packages`, Lokyr's own plugins' alone.
    Packages(crate::host::Packages),
    /// Shows the settings' window at the plugin's own page of an id, of its
    /// manifest's, opening the window or bringing it forward: its view
    /// renders, and the plugin hears it shown. Of Lokyr's own plugins
    /// alone, as their manifests have pages.
    ShowPage(String),
    /// Ends a job of the packages' service that runs, as the user stops
    /// it: its command ends, and its end comes as an
    /// [`Event::PackagesEnded`] of no success; a job that ended already is
    /// left as it is.
    CancelPackages(u64),
    /// Answers the automation's request `id`, which came as an
    /// [`Event::Automation`] to the plugin alone, as the host gives the
    /// answer back to the script or the shortcut that asked; a request
    /// answers once, within
    /// [`ANSWER_WITHIN_MS`](crate::automation::ANSWER_WITHIN_MS), past which
    /// the host failed it. Lokyr's own plugins' alone.
    AnswerAutomation {
        /// The request's id.
        id: u64,
        /// The answer.
        answer: crate::automation::AutomationAnswer,
    },
    /// The window that has the focus.
    FocusedWindow,
    /// The pane that has the focus: the active one of the focused window.
    FocusedPane,
    /// The text of a pane's selection.
    SelectionText(PaneId),
    /// The text of the logical line of a pane's row, by its number, as far
    /// as `reach` rows before it and after it, with each character's cell.
    LineText {
        /// The pane.
        pane: PaneId,
        /// The row's number.
        row: i64,
        /// The rows before it and after it that the read takes.
        reach: usize,
    },
    /// The target of the OSC 8 link at a cell of a pane, by its column and
    /// its row's number.
    LinkAt {
        /// The pane.
        pane: PaneId,
        /// The cell's column.
        column: u16,
        /// Its row's number.
        row: i64,
    },
    /// The working directory of the program in a pane's foreground.
    WorkingDirectory(PaneId),
    /// Reads the texts of a pane's rows, from the row numbered `first`,
    /// `count` at most, on a thread of the host's, a part at a time: the
    /// host answers with the read's id, and the rows come as an
    /// [`Event::Lines`] of that id, to the plugin alone.
    ReadLines {
        /// The pane.
        pane: PaneId,
        /// The first row's number.
        first: i64,
        /// How many rows, [`MOST_LINES`](crate::host::MOST_LINES) at most.
        count: usize,
    },
    /// Searches a pane's terminal, its scrollback too, for `query`, on a
    /// thread of the host's, a part of its rows at a time, from those that
    /// its view shows outward: the host answers with the search's id, and
    /// the matches come as [`Event::Searched`] events of that id, a part's
    /// each, to the plugin alone. The plugin's search of the pane before
    /// ends. The matches, kept as their cells' pins through new output, the
    /// view's scrolls and a resize's reflow,
    /// [`MOST_MATCHES`](crate::host::MOST_MATCHES) at most and the count
    /// past them, stay until the plugin's next search of the pane, its
    /// [`Request::EndSearch`], or the pane's close.
    Search {
        /// The pane.
        pane: PaneId,
        /// What it looks for.
        query: SearchQuery,
    },
    /// Ends one of the plugin's searches, at once: it stops, and its
    /// matches go.
    EndSearch(u64),
    /// Selects a pane's cells from one to another, by their columns and
    /// their rows' numbers, as `kind` takes them, in reading order of the
    /// cells by default, as a drag across them would, which a copy then
    /// takes, and scrolls its view, through the scrollback, to show the
    /// last, the end that a keyboard's selection moves.
    SelectCells {
        /// The pane.
        pane: PaneId,
        /// The first cell.
        first: (u16, i64),
        /// The last cell.
        last: (u16, i64),
        /// What the selection takes of them.
        #[serde(default)]
        kind: SelectionKind,
    },
    /// Takes a pane's selection away, as a click would.
    Deselect(PaneId),
    /// Shows a cursor of the plugin's over a pane's cell, by its column and
    /// its row's number, in place of the terminal's, which hides while it
    /// shows, as a mode of the keyboard's over the scrollback moves one: of
    /// the terminal's cursor's shape and colors, still, while the view
    /// shows its row, keeping its text as output scrolls it and a resize
    /// reflows it; while the other screen shows, the terminal's. `None`
    /// gives the terminal's cursor back.
    ShowCursor {
        /// The pane.
        pane: PaneId,
        /// The cell, or none.
        at: Option<(u16, i64)>,
    },
    /// The cell of a pane's terminal's own cursor, by its column and its
    /// row's number.
    CursorCell(PaneId),
    /// Shows one of the plugin's searches' matches over its pane's cells,
    /// in the colors of the theme's `search.match`, or hides them, as `all`
    /// says, and its current match apart, if it gives one, in those of
    /// `search.match.current`, whose row the view scrolls to: at each frame,
    /// the host draws those that the view shows, until the search ends.
    ShowMatches {
        /// The search's id.
        search: u64,
        /// Whether the view shows every match.
        all: bool,
        /// The current match, if one.
        current: Option<SearchMatch>,
    },
    /// Shows the rows of one of the plugin's searches' matches alone in its
    /// pane's view of the primary screen, each run of the rows between them
    /// a blank row, scrolled by whole rows, the rows that new output brings
    /// searched as they come, until the search ends; or, of `filter` false,
    /// the view as it was, at the search's current match.
    FilterMatches {
        /// The search's id.
        search: u64,
        /// Whether the view shows the matches' rows alone.
        filter: bool,
    },
    /// The matches of one of the plugin's searches, in the rows' order,
    /// from the one at `first`, `count` at most, as their cells are now: a
    /// match whose cells left the scrollback is no more.
    SearchMatches {
        /// The search's id.
        search: u64,
        /// The first match's place among them, from 0.
        first: usize,
        /// How many, [`MOST_LINES`](crate::host::MOST_LINES) at most.
        count: usize,
    },
    /// The current match of one of the plugin's searches, as its cells
    /// are now, which a resize's reflow moves, and its place among the
    /// search's matches now, which the matches that leave the scrollback
    /// lower; and how many of them the host keeps. A search that went to
    /// its end reads again first the rows that output brought or changed
    /// since, as a program such as a pager redraws its screen, so that a
    /// step through its matches finds them; its new count comes as an
    /// [`Event::Searched`] of no match. Past a part of those rows, it reads
    /// the others a part each turn, each part's count an
    /// [`Event::Searched`] of no match, not done until the last, as
    /// [`Request::SearchMatches`] tells meanwhile, so that a step can wait
    /// for the matches of all.
    CurrentMatch(u64),
    /// The commands that the shell marked in a pane, as its integration
    /// tells them, [`MOST_COMMANDS`](crate::host::MOST_COMMANDS) at most,
    /// whose rows meet the rows numbered from `top` to before `bottom`,
    /// oldest first: the last whose first row is at `top` or above it, whose
    /// output the row `top` may show, and those after it whose first rows
    /// are above `bottom`. A command's first row is its prompt's; of a
    /// prompt that left the scrollback, the pane's oldest row, unless every
    /// row of it left too.
    ShellCommands {
        /// The pane.
        pane: PaneId,
        /// The first row's number.
        top: i64,
        /// The number of the row past the last.
        bottom: i64,
    },
    /// The line of a pane's command, by its id, as the user typed it: as
    /// the shell told it, if it did, which a right prompt on its row leaves
    /// out, or else the text from its input's mark to its output's.
    CommandLine {
        /// The pane.
        pane: PaneId,
        /// The command's id.
        command: u64,
    },
    /// A pane's command, by its id, as a read of the commands gives it, if
    /// the pane keeps it.
    ShellCommand {
        /// The pane.
        pane: PaneId,
        /// The command's id.
        command: u64,
    },
    /// The command of a pane whose block holds a row: from its first row,
    /// its prompt's or, of a prompt that left the scrollback, the pane's
    /// oldest, to its end's row, which is its own where the end is past its
    /// first column and the next prompt's otherwise, or, of a command that
    /// has not ended, to the next command's first row; none of a row above
    /// every command's, or past an end before the next command.
    CommandAt {
        /// The pane.
        pane: PaneId,
        /// The row's number.
        row: i64,
    },
    /// A pane's view, as its last frame showed it, or as its terminal is
    /// before its first frame.
    Viewport(PaneId),
    /// The styles of a pane's row, by its number, as runs of cells.
    Styles {
        /// The pane.
        pane: PaneId,
        /// The row's number.
        row: i64,
    },
    /// The cells of a pane's selection, if it has one, as an image draws
    /// them: of each row the columns that it takes, a rectangle's alike on
    /// every row, their text and their styles, a background that an erase
    /// left among them; [`MOST_ROWS`](crate::image::MOST_ROWS) rows at most,
    /// from its first.
    SelectionCells(PaneId),
    /// The cells of the rows that a pane's view shows, from its top, as an
    /// image draws them.
    ScreenCells(PaneId),
    /// The cells of `count` rows of a pane's active screen from the row
    /// numbered `first`, whole, as an image draws them, as many as the
    /// pane holds from it, [`MOST_ROWS`](crate::image::MOST_ROWS) at most:
    /// a block of a command, say; none of a first row that the pane does
    /// not hold.
    RowCells {
        /// The pane.
        pane: PaneId,
        /// The first row's number.
        first: i64,
        /// How many rows.
        count: usize,
    },
    /// Renders an image of cells, of their styles, in the theme's colors
    /// and the terminal's font, as a window shows them, in a frame as a
    /// window's, offscreen: the host answers with the PNG. It reads nothing
    /// of the app's but the theme and the font, and takes no capability;
    /// [`MOST_IMAGES`](crate::image::MOST_IMAGES) a call, and none of a call
    /// that only looks.
    RenderImage(crate::image::ImageSpec),
    /// Lets go an image that the host keeps, by its id, whose views' nodes
    /// then show nothing, as the call returns; one that it does not keep
    /// stays so.
    DropImage(u64),
    /// Decorates a pane's cells, from one to another in reading order,
    /// each by its column and its row's number, with a look: the host
    /// answers with the decoration's id, and lays it as the call returns.
    /// The decoration keeps its text as output scrolls it and a resize
    /// reflows it, and goes with it.
    Decorate {
        /// The pane.
        pane: PaneId,
        /// The first cell.
        from: (u16, i64),
        /// The last cell.
        to: (u16, i64),
        /// How it looks.
        look: DecorationLook,
    },
    /// Takes away one of the plugin's decorations of a pane.
    Undecorate {
        /// The pane.
        pane: PaneId,
        /// The decoration's id.
        id: u64,
    },
    /// Lays a mark of a color in a pane's gutter, at the left of its cells,
    /// on a row by its number: the host answers with the mark's id, and
    /// lays it as the call returns. The mark keeps its row as output
    /// scrolls it and a resize reflows it, and goes with it.
    MarkGutter {
        /// The pane.
        pane: PaneId,
        /// The row's number.
        row: i64,
        /// Its color, red, green and blue.
        color: (u8, u8, u8),
    },
    /// Takes away one of the plugin's marks of a pane's gutter.
    UnmarkGutter {
        /// The pane.
        pane: PaneId,
        /// The mark's id.
        id: u64,
    },
    /// Opens a URL, or a path, absolute or from `~`, with the system's
    /// handler, as the user's config says.
    Open(String),
    /// Opens a file, a path absolute or from `~` or a `file` URL, at its
    /// `line`, from 1, and `column`, from 1, in the editor that the user's
    /// config names, of the editor's own address; as [`Request::Open`]
    /// does where it names none, or the editor does not open.
    OpenAt {
        /// The file.
        target: String,
        /// Its line, from 1.
        line: u32,
        /// Its column, from 1, if one is known.
        #[serde(default)]
        column: Option<u32>,
    },
    /// Shows a file or a folder, a path absolute or from `~` or a `file`
    /// URL, selected in the system's file manager; nothing opens.
    RevealFile(String),
    /// Shows a file or a folder, a path absolute or from `~` or a `file`
    /// URL, or the page of a URL of `http` or `https`, in the system's
    /// preview, as Quick Look on the Mac; nothing opens nor runs. Of
    /// Lokyr's own plugins alone, as a page loads from the network, by
    /// whose address a plugin could send what it reads.
    QuickLook(String),
    /// Whether [`Request::Open`] would open the target.
    Opens(String),
    /// Whether [`Request::OpenRemoteAt`] would open a file of the pane's:
    /// whether ssh runs in its foreground, of a destination of a plain
    /// name, and the editor that the user's config names opens a file of
    /// another machine.
    OpensRemote(PaneId),
    /// Opens a file of the machine that the pane's ssh logged into, the
    /// absolute `path` there, at its `line`, from 1, and `column`, from 1,
    /// in the editor that the user's config names, of the editor's own
    /// address of the host as ssh's command line names it, which its own
    /// ssh connects to; as [`Request::Open`] opens a URL, as the config
    /// says. Fails where [`Request::OpensRemote`] says no.
    OpenRemoteAt {
        /// The pane whose ssh names the host.
        pane: PaneId,
        /// The file's absolute path on the host.
        path: String,
        /// Its line, from 1.
        line: u32,
        /// Its column, from 1, if one is known.
        #[serde(default)]
        column: Option<u32>,
    },
    /// Selects everything of a pane: its scrollback and its screen.
    SelectAll(PaneId),
    /// Clears a pane's scrollback.
    ClearScrollback(PaneId),
    /// Clears a pane's scrollback, and its screen but the prompt.
    Clear(PaneId),
    /// Pastes text into a pane, as the user pastes.
    Paste {
        /// The pane.
        pane: PaneId,
        /// The text.
        text: String,
        /// Whether a text of several lines asks the user first where the
        /// program sets no pastes apart, whatever `[clipboard]
        /// confirm-paste` says, as of a text that the user has not read,
        /// such as a command that a program's output may have forged:
        /// such a program runs each line as it comes.
        #[serde(default, skip_serializing_if = "std::ops::Not::not")]
        ask: bool,
    },
    /// Sends text to a pane's program as it is, as typed keys would.
    SendText {
        /// The pane.
        pane: PaneId,
        /// The text.
        text: String,
    },
    /// Sends a pane's program a key, pressed and released, as the app's
    /// keyboard encodes it of the modes that the program asked for:
    /// `keys`, one combination as a binding writes it, as `ctrl+c`, `up`
    /// or `shift+tab`, of no click nor wheel. Option acts as Meta; Command
    /// reaches a program of the keyboard protocol alone.
    SendKey {
        /// The pane.
        pane: PaneId,
        /// The key and its modifiers.
        keys: String,
    },
    /// Sends a pane's program a mouse event over a cell of its screen, as
    /// the app's mouse encodes it of the modes and the encoding that the
    /// program asked for; of a program that takes no mouse, a scroll
    /// scrolls the pane's view, a row a step, and the others do nothing.
    SendMouse {
        /// The pane.
        pane: PaneId,
        /// The event.
        input: crate::host::MouseInput,
    },
    /// Presses a key in a pane as the user presses it in Lokyr, which takes
    /// `user-commands` beside `pty-write`: the pane takes its window's
    /// keyboard, and a binding of `keys` in its context runs its command,
    /// as `cmd+a` selects all; a key of no binding goes to the program as
    /// [`Request::SendKey`] sends it.
    PressKey {
        /// The pane.
        pane: PaneId,
        /// The key and its modifiers.
        keys: String,
    },
    /// The command line that a pane's shell edits at its prompt, as its
    /// cells show it, if it edits one: after its input's mark and before
    /// its output's (OSC 133), on the primary screen, of no right prompt,
    /// its lines apart, without the spaces that end it; empty of nothing
    /// typed. None while a command runs, a program's own screen shows, the
    /// shell marks no prompt, or a program other than a shell is in the
    /// pane's foreground, whose output may hold a prompt's marks of its own.
    EditedLine(PaneId),
    /// The line that a pane's shell edits at its prompt around the cursor,
    /// if it edits one and the cursor is in its first line, as
    /// [`Event::LineChanged`] tells its changes. None as for
    /// [`Request::EditedLine`], and while the shell's line editor draws
    /// over its prompt, as readline does through a search of its history;
    /// of a shell on another machine that marks its prompts, over the
    /// `ssh` in the pane's foreground, its own.
    TypedLine(PaneId),
    /// Looks for the commands that were run before on the machine whose
    /// shell shows a pane's prompt, on a thread of the host's: the host
    /// answers with the ask's id, and the commands come as an
    /// [`Event::PastCommands`] of that id, to the plugin alone. Those whose
    /// lines start with `start` and go on after it, or all of an empty one:
    /// first those that ran in the folder that the shell is in, however
    /// long ago, then those that ran elsewhere, then those that the shell's
    /// own history alone holds, the latest first in each, a line once. None
    /// that failed, but one that Control-C ended, nor one typed after a
    /// space, of several lines, or while the shell hid it; of a shell on
    /// another machine, over `ssh`, those that ran there alone, and none of
    /// a pane that shows no prompt. A new ask of the same pane takes the
    /// place of the plugin's last one, which has no answer then.
    PastCommands {
        /// The pane.
        pane: PaneId,
        /// What their lines start with, as the line typed before the
        /// cursor.
        start: String,
        /// How many, [`MOST_PAST_COMMANDS`](crate::host::MOST_PAST_COMMANDS)
        /// at most.
        limit: usize,
    },
    /// Looks for what completes the word before the cursor of a pane's
    /// prompt, as the shell on this machine edits a line, on a thread of
    /// the host's: the host answers with the ask's id, and they come as an
    /// [`Event::Completions`] of that id, to the plugin alone. For a path,
    /// the files and folders of the one that it names from the shell's,
    /// folders alone after `cd`, those of a `.` before their names only
    /// after a `.` typed; for a command's name, once a letter of it is
    /// typed, the programs of the shell's `PATH` and the shell's own. In
    /// their names' order, those that go on as typed before those of
    /// another case. None of a word of a variable, a pattern or an option,
    /// of a folder of a network's volume, in fish, which has its own, of a
    /// shell on another machine, nor of a pane that shows no prompt. As
    /// `shell` says, what the pane's own zsh completes the word with comes
    /// in their place, options, arguments and descriptions, in the shell's
    /// order; the host's come where it tells nothing, or takes longer than
    /// a moment, until it tells. A new ask of the same pane takes the place
    /// of the plugin's last one, which has no answer then.
    Completions {
        /// The pane.
        pane: PaneId,
        /// How many, [`MOST_COMPLETIONS`](crate::host::MOST_COMPLETIONS) at
        /// most.
        limit: usize,
        /// Whether it asks the pane's shell too, which takes `pty-write`.
        #[serde(default)]
        shell: AskShell,
    },
    /// Types at a pane's prompt what completes the line before the cursor,
    /// as the user types it, into the panes that take their keys: `erase`
    /// characters erased, one at a time, then `insert`, as a
    /// [`Completion`](crate::host::Completion) of `line` has them. Where the
    /// user typed on meanwhile toward the completed line, what it lacks of
    /// it alone; where the line is another, nothing, and it is refused,
    /// `unavailable`, as while the shell edits no line. It runs nothing:
    /// `insert` holds no control character.
    CompleteLine {
        /// The pane.
        pane: PaneId,
        /// The text before the cursor that it completes.
        line: String,
        /// How many of its last characters go.
        erase: usize,
        /// What is typed after.
        insert: String,
    },
    /// Suggests a whole command line for the one being typed at a pane's
    /// prompt, or none, in place of the plugin's last one of the pane: the
    /// host draws what the typed text lacks after the cursor, faint, never
    /// as text of the terminal, and shortens it in the frame that shows a
    /// key typed, or hides it once the typed text differs. It shows while
    /// [`Event::LineChanged`] tells a line of the cursor at its end, in the
    /// pane with the keyboard, neither scrolled back nor read-only; and it
    /// goes as the line ends or is emptied. The user takes it whole with
    /// `pane.take-suggestion`, or a word of it with
    /// `pane.take-suggestion-word`, in the keys' context `suggestion`, and
    /// the host types it; `pane.hide-suggestion` hides every plugin's until
    /// the line is another.
    SuggestLine {
        /// The pane.
        pane: PaneId,
        /// The suggestion, or none.
        suggestion: Option<crate::host::Suggestion>,
    },
    /// Has the panes' shells rest the suggestions of their own, in place of
    /// which the plugin's show, while the plugin runs, as any plugin asks
    /// it: zsh-autosuggestions' in zsh, from a shell's next prompt on, and
    /// back at the next one once no plugin asks it. The shells' integration
    /// does it in the panes' own shells, of no file of the user's changed.
    ReplaceShellSuggestions(bool),
    /// Runs a command line in a pane's shell, at its prompt: while the
    /// shell edits an empty command line there, as a read of the edited
    /// line tells it, the host pastes `line`, bracketed as the program
    /// asks, and Return, of no question, as a paste of several lines may
    /// ask, as the line is one to run; refused, `unavailable`, otherwise,
    /// and of a line of nothing but spaces.
    RunLine {
        /// The pane.
        pane: PaneId,
        /// The command line.
        line: String,
    },
    /// Scrolls a pane's view.
    Scroll {
        /// The pane.
        pane: PaneId,
        /// How.
        scroll: Scroll,
    },
    /// The size of the text, in points, of every window.
    FontSize,
    /// Gives the text a size, in points, from 4 to 200; with `None`, the
    /// config's.
    SetFontSize(Option<f32>),
    /// Opens a window, its pane in `directory`, a path absolute or from
    /// `~`, or in the folder of a file there, if given; in the folder of a
    /// new window's pane otherwise. Its pane's program takes `environment`
    /// over the terminal's variables, which takes `pty-write` too, as a
    /// variable can run a command in the shell.
    OpenWindow {
        /// The folder of its pane.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        directory: Option<String>,
        /// Its pane's environment variables, as
        /// [`check_variables`](crate::host::check_variables) bounds them.
        #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
        environment: crate::host::Variables,
    },
    /// Opens a quick window of a new pane, which shows at `place` over every
    /// app's windows, as a global key shows it, and takes the focus: its id,
    /// which the host gives at once, as it opens it once the call returns.
    /// Its pane starts in `directory`, as a new tab's does, if given; in the
    /// folder of a new window's pane otherwise.
    OpenQuickWindow {
        /// Where it shows.
        place: crate::host::QuickPlace,
        /// The folder of its pane.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        directory: Option<String>,
    },
    /// Shows a quick window at `place`, giving it the focus, or hides it, of
    /// `None`, the focus going back to the app that had it.
    ShowQuickWindow {
        /// The quick window.
        window: WindowId,
        /// Where it shows, or `None` to hide it.
        place: Option<crate::host::QuickPlace>,
    },
    /// Closes a window.
    CloseWindow(WindowId),
    /// Quits the app.
    Quit,
    /// The windows, each with its tabs and the one that it shows.
    Windows,
    /// A window's tabs, in their order.
    Tabs(WindowId),
    /// A window's tabs, in the order of their use, the one that showed last
    /// first: an order that holds while Control is held, as Control-Tab
    /// steps through it, and takes the tab that shows first as Control is
    /// released.
    RecentTabs(WindowId),
    /// A window's groups of tabs, in the order of their tabs.
    Groups(WindowId),
    /// A tab's layout.
    Layout(TabId),
    /// Opens a tab in a window, at `index` of its tabs, or at their end
    /// without one or past them, of a pane whose program starts as a new
    /// pane's does, beside the window's focused pane: the host answers
    /// with the tab's id and the pane's, and opens them as the call
    /// returns. The window shows the tab that it showed. Its pane starts in
    /// `directory`, a path absolute or from `~`, or in the folder of a file
    /// there, if given, of `environment` as [`Request::OpenWindow`]'s.
    NewTab {
        /// The window.
        window: WindowId,
        /// The tab's place among the window's tabs, from the first.
        index: Option<usize>,
        /// The folder of its pane.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        directory: Option<String>,
        /// Its pane's environment variables.
        #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
        environment: crate::host::Variables,
    },
    /// Splits a pane's part along `direction`, with a new pane on `side`,
    /// whose program starts as a new pane's does, beside the pane: the host
    /// answers with the new pane's id, and splits as the call returns. The
    /// tab's keyboard stays where it was, and its zoom ends.
    Split {
        /// The pane.
        pane: PaneId,
        /// How the two parts lie.
        direction: Direction,
        /// The new pane's part.
        side: Side,
        /// The folder of the new pane, a path absolute or from `~`, or the
        /// folder of a file there; the split pane's otherwise.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        directory: Option<String>,
        /// The new pane's environment variables, as
        /// [`Request::OpenWindow`]'s.
        #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
        environment: crate::host::Variables,
    },
    /// Closes a tab, with its panes, whose programs are hung up; its window
    /// shows the tab after it, or before it, and closes with its last tab.
    /// With `ask`, the host asks the user first, as it asks for a window,
    /// while a program other than a shell runs in one of its panes, and
    /// closes it once the user confirms. Of `keep` seconds, the host keeps
    /// it for them, its panes' programs running, which
    /// [`Request::ReopenTab`] gives back,
    /// [`MOST_CLOSED_TABS`](crate::host::MOST_CLOSED_TABS) at most, the
    /// oldest closing for good past them; but a window's last tab, which
    /// closes its window, and a tab whose close the user confirmed, which
    /// ends its program, as the question says.
    CloseTab {
        /// The tab.
        tab: TabId,
        /// Whether the host asks the user first.
        #[serde(default)]
        ask: bool,
        /// How many seconds the host keeps it to give back, 0 for none, a
        /// day at most.
        #[serde(default)]
        keep: u32,
    },
    /// Gives back the tab closed last that the host keeps, at its place in
    /// its window, or in `window` once its own closed or hides with its
    /// session, which shows it, as a tab opened anew, of its panes, tells;
    /// nothing of none kept.
    ReopenTab(WindowId),
    /// Closes a pane, whose program is hung up: its room goes to its
    /// sibling, and its tab closes with its last pane. With `ask`, the
    /// host asks the user first, as [`Request::CloseTab`] says.
    ClosePane {
        /// The pane.
        pane: PaneId,
        /// Whether the host asks the user first.
        #[serde(default)]
        ask: bool,
    },
    /// Gives a tab a title of its own, in place of its active pane's
    /// program's, which `None` gives back.
    SetTabTitle {
        /// The tab.
        tab: TabId,
        /// Its title.
        title: Option<String>,
    },
    /// Gives a tab a color of its own, an RGB one, in place of its
    /// program's, which `None` gives back.
    SetTabColor {
        /// The tab.
        tab: TabId,
        /// Its color.
        color: Option<Color>,
    },
    /// Pins a tab, which goes to its window's start, after the tabs pinned
    /// before it, where the tabs moved and opened later leave it; or
    /// unpins it, which goes right after them.
    SetTabPinned {
        /// The tab.
        tab: TabId,
        /// Whether it is pinned.
        pinned: bool,
    },
    /// Makes a group of tabs of one window, none pinned, of `name` and
    /// `color`, its tabs next to one another at the first's place in their
    /// order, each out of the group that it was in: the group's id, given
    /// at once, which the call's later writes take.
    NewGroup {
        /// Its tabs, one at least.
        tabs: Vec<TabId>,
        /// Its name, empty for none,
        /// [`MOST_GROUP_NAME`](crate::host::MOST_GROUP_NAME) characters at
        /// most.
        #[serde(default)]
        name: String,
        /// Its color, an RGB one.
        #[serde(default)]
        color: Option<Color>,
    },
    /// Puts a tab, not pinned, into a group, at the end of its tabs, in its
    /// window, out of the group that it was in.
    AddToGroup {
        /// The tab.
        tab: TabId,
        /// The group.
        group: GroupId,
    },
    /// Takes a tab out of its group, right after the group's tabs; a
    /// group that it leaves of none goes.
    RemoveFromGroup(TabId),
    /// Gives a group a name, empty for none.
    RenameGroup {
        /// The group.
        group: GroupId,
        /// Its name, [`MOST_GROUP_NAME`](crate::host::MOST_GROUP_NAME)
        /// characters at most.
        name: String,
    },
    /// Gives a group a color, an RGB one, or none.
    SetGroupColor {
        /// The group.
        group: GroupId,
        /// Its color.
        color: Option<Color>,
    },
    /// Folds a group, its tabs hidden behind its name in the bar, or
    /// unfolds it: a window that shows one of its tabs shows the tab after
    /// the group, or before it, and a group of the window's every tab
    /// folds not; showing one of its tabs unfolds it.
    FoldGroup {
        /// The group.
        group: GroupId,
        /// Whether it is folded.
        folded: bool,
    },
    /// Takes a group apart, its tabs staying where they are.
    Ungroup(GroupId),
    /// The sessions, in the order of their use, the active one first and
    /// the one before it second.
    Sessions,
    /// Makes a session of `name` and switches to it, the windows of the
    /// session left hidden, their programs running, then opens its first
    /// window, its pane in `directory`, a path absolute or from `~`, if
    /// given: the session's id, given at once, which the call's later
    /// writes take. A session that a switch leaves of no window goes, as
    /// a second one made in the same call leaves the first, whose window
    /// opens not.
    NewSession {
        /// Its name, empty for none,
        /// [`MOST_SESSION_NAME`](crate::host::MOST_SESSION_NAME) characters
        /// at most.
        #[serde(default)]
        name: String,
        /// The folder of its first window's pane.
        #[serde(default)]
        directory: Option<String>,
    },
    /// Switches to a session: the active one's windows hidden, their
    /// programs running, and this one's shown.
    SwitchSession(SessionId),
    /// A window's broadcast of the typed input: where the keys, the input
    /// method's text and the user's pastes go beside the pane that has its
    /// keyboard, and its panes left out.
    Broadcast(WindowId),
    /// A tab's panes that float over its split panes, and whether they
    /// show.
    FloatingPanes(TabId),
    /// Opens a popup over the active tab of `window`, of the window that
    /// has the focus for none: a floating pane in the tab's middle, of
    /// `width` and `height`, shares of its room,
    /// [`POPUP_WIDTH`](crate::host::POPUP_WIDTH) and
    /// [`POPUP_HEIGHT`](crate::host::POPUP_HEIGHT) by default, whose
    /// program is the user's login shell running `command`, in `folder`, a
    /// path absolute or from `~`, the focused pane's for none. It shows of
    /// its own, whether the tab's floating panes do, and closes as the
    /// command exits with 0 or an interrupt ends it, keeping its screen
    /// otherwise until a key; [`Event::PopupClosed`] tells its close to the
    /// plugin alone. Its header names the plugin first, as does the one of
    /// the app's `pane.popup` that the plugin runs; while the user types,
    /// composes or pastes, or the pane with the keyboard hides its input,
    /// it takes the keyboard once the user pauses, or clicks it, and at
    /// once of a key or a menu item that the user chose, but while the
    /// input hides; [`Request::FocusPane`] gives it none meanwhile. The
    /// popup's pane, of an id given at once, which the call's later writes
    /// take.
    OpenPopup {
        /// The window, the one that has the focus for none.
        #[serde(default)]
        window: Option<WindowId>,
        /// The command, which the login shell runs as its `-c` takes one.
        command: String,
        /// The folder that it runs in.
        #[serde(default)]
        folder: Option<String>,
        /// Its share of the tab's room across.
        #[serde(default)]
        width: Option<f64>,
        /// Its share of the tab's room down.
        #[serde(default)]
        height: Option<f64>,
    },
    /// Sends a window's typed input to `to`, beside the pane that has its
    /// keyboard, or to that pane alone, of [`BroadcastTo::Off`]: each key
    /// encoded of each pane's own terminal's modes.
    SetBroadcast {
        /// The window.
        window: WindowId,
        /// Where its input goes.
        to: crate::host::BroadcastTo,
    },
    /// Leaves a pane out of its window's broadcast, of `left_out`, which
    /// takes its own input alone then, or takes it back in.
    SetPaneBroadcast {
        /// The pane.
        pane: PaneId,
        /// Whether it is left out.
        left_out: bool,
    },
    /// Pastes text as the user pastes into a pane: into it, and into the
    /// other panes that its window broadcasts the input to, each bracketed
    /// as its program asks, of one question for all where one is asked.
    PasteBroadcast {
        /// The pane.
        pane: PaneId,
        /// The text.
        text: String,
    },
    /// Sends text as the user's keys reach a pane: to it, and to the other
    /// panes that its window broadcasts the input to, as it is, its
    /// control characters too, as [`Request::SendText`] sends it to one.
    SendTextBroadcast {
        /// The pane.
        pane: PaneId,
        /// The text.
        text: String,
    },
    /// Puts the plugin's view of the status bar on `side`, in place of its
    /// manifest's side, or of the one asked before, until the plugin stops;
    /// no capability, as it moves the plugin's own view within the bar.
    SetStatusBarSide(crate::host::StatusBarSide),
    /// Puts the plugin's tab bar at `place` in the windows that show it, a
    /// column's width from [`COLUMN_WIDTHS`](crate::host::COLUMN_WIDTHS)'s
    /// narrowest to its widest, in
    /// place of the place before, as its config says: a plugin that fills
    /// no tab bar puts it nowhere.
    SetTabBarPlace(BarPlace),
    /// Fades the panes that have not their tab's keyboard, of a tab of more
    /// than one, toward their background by `dim`, a share from 0, none, to
    /// 1: their text's colors, their lines and their cells' own
    /// backgrounds, while the plugin runs; the most that the plugins ask
    /// for.
    SetInactiveDim(f32),
    /// Shows the panes of a tab of more than one as `look` says, while the
    /// plugin runs: as cards unless a plugin asks for them plain.
    SetPaneLook(crate::host::PaneLook),
    /// Gives the host the plugin's own icons of programs, `program` to
    /// `icon`, by the programs' names in lowercase, over the built-in ones,
    /// [`PROGRAM_ICONS`](crate::host::PROGRAM_ICONS), for the headers of the
    /// panes that it draws, a floating pane's, while the plugin runs: each
    /// one of the host's icons, [`MOST_PROGRAM_ICONS`](crate::host::MOST_PROGRAM_ICONS)
    /// at most; the last that it gives.
    SetProgramIcons(BTreeMap<String, String>),
    /// Gives the keyboard to the pane of a tab that the pointer comes over,
    /// while the plugin runs, as any plugin asks it.
    SetFocusFollowsMouse(bool),
    /// Draws the commands' blocks of every pane so, while the plugin runs:
    /// each look that any plugin asks for.
    SetBlockLooks(crate::host::BlockLooks),
    /// Selects the block of a pane's command, by its id, as the keyboard
    /// selects one, or none: the host tints its rows, of the theme's
    /// `blocks.selected.bg`, and the keys' context holds `<namespace>.selected`
    /// while the pane has the keyboard, until the plugin selects another or
    /// none, or a key that the pane's program takes, a text typed into the
    /// pane or a click in it ends it; of a command that the pane keeps.
    SelectBlock {
        /// The pane.
        pane: PaneId,
        /// The command's id, or none.
        command: Option<u64>,
    },
    /// The command whose block the plugin selected in a pane, as a read of
    /// the commands gives it, while the selection lasts and the pane keeps
    /// the command.
    SelectedBlock(PaneId),
    /// Puts the plugin's tab bar of `window` at `place`, over the place of
    /// its bar in every window, as a window of a single tab shows its title
    /// in its titlebar, [`BarPlace::Title`]; `None` gives it that place
    /// again.
    SetWindowTabBarPlace {
        /// The window.
        window: WindowId,
        /// Its own place, or none.
        place: Option<BarPlace>,
    },
    /// The plugin's tab bar's place, a column's width as the user's drag
    /// of its edge left it, as its view lays its tabs out across or down.
    TabBarPlace,
    /// The keys that run `command` with `args`, one key that no later
    /// binding takes, as a menu's item would show them, written as the
    /// platform writes them, as `⌘1`: none without a binding, as a tab bar
    /// shows each tab's keys; [`Event::KeysChanged`] tells as the bindings
    /// change.
    KeysOf {
        /// The command.
        command: String,
        /// Its arguments, none if not given.
        #[serde(default)]
        args: Args,
    },
    /// The text of `id`, a message of the plugin's catalogs, of `args`, its
    /// placeables', a text or a number each, in the language that the app
    /// shows, or English's where that one lacks it, as a view shows its
    /// texts, labels and tooltips: none of a message that the catalogs
    /// lack.
    Message {
        /// The message.
        id: String,
        /// Its arguments, by their names, none if not given.
        #[serde(default)]
        args: BTreeMap<String, Data>,
    },
    /// Asks the user for a text, in an alert of `message` and `detail` on
    /// `window`, or on the focused window without one, in a field that
    /// holds `text` as it opens: the host answers with the question's id,
    /// and the user's answer comes as [`Event::Answered`] to the plugin
    /// alone, the text given, or none as the user cancels. The message and
    /// the detail are messages of the plugin's catalogs, which the host
    /// shows in the language shown, or the texts themselves where the
    /// catalogs lack them, bounded and cleaned of the characters that hide
    /// the text around them: [`check_question`](crate::host::check_question).
    /// The alert names a plugin that does not hold `config`; a plugin asks
    /// one question at a time.
    AskText {
        /// The window.
        window: Option<WindowId>,
        /// What the alert asks, in a line, or its message's id.
        message: String,
        /// What it explains under the message, or its message's id.
        detail: String,
        /// The field's text as it opens.
        text: String,
    },
    /// Asks the user a question of `buttons`, in an alert of `message` and
    /// `detail` on `window`, or on the focused window without one, the
    /// first button the default: the host answers with the question's id,
    /// and the button chosen comes as [`Event::Chosen`] to the plugin alone,
    /// or none as the question's window closes. The message, the detail and
    /// the buttons are messages of the plugin's catalogs, or the texts
    /// themselves where the catalogs lack them; from one to
    /// [`MOST_BUTTONS`] buttons, each of a text. The settings window takes
    /// the questions of Lokyr's own plugins alone, of `config`. Its texts,
    /// its alert and its one at a time are as [`Request::AskText`]'s.
    AskChoice {
        /// The window.
        window: Option<WindowId>,
        /// What the alert asks, in a line, or its message's id.
        message: String,
        /// What it explains under the message, or its message's id.
        detail: String,
        /// The buttons' titles, or their messages' ids, the first the
        /// default.
        buttons: Vec<String>,
    },
    /// Has a tab's window show it. Of a plugin other than Lokyr's own, as
    /// the user types into the window with the focus, or its pane hides
    /// its input, the user's pane keeps the keyboard, and the tab shows as
    /// the user pauses.
    ActivateTab(TabId),
    /// Gives a pane its tab's keyboard; of a plugin other than Lokyr's own,
    /// at the user's pause, as [`Request::ActivateTab`] tells.
    FocusPane(PaneId),
    /// Moves a tab to `index` of a window's tabs, its own or another's, or
    /// to their end past them.
    MoveTab {
        /// The tab.
        tab: TabId,
        /// The window.
        window: WindowId,
        /// Its place among the window's tabs, from the first.
        index: usize,
    },
    /// Moves the panes of a tab beside a pane of another tab, at its `edge`,
    /// the tab's layout whole in that half of the pane's part, half and
    /// half, as a tab dropped on a pane: the tab goes, its programs running
    /// on, its window closing if it has none left; the pane's tab shows,
    /// its keyboard at the moved tab's pane that had it.
    TabIntoPane {
        /// The tab.
        tab: TabId,
        /// The pane of another tab.
        pane: PaneId,
        /// The pane's edge where the tab goes.
        edge: Edge,
    },
    /// Moves a tab out of its window into a window of its own, whose
    /// content's top left corner goes at `at` on the screens, as a tab
    /// dropped outside every window, or where the platform places a new
    /// window without it; a tab alone in its window stays there, its
    /// window moving to `at`.
    TabToNewWindow {
        /// The tab.
        tab: TabId,
        /// Where its window goes.
        #[serde(default)]
        at: Option<ScreenPoint>,
    },
    /// Moves a pane out of its tab into a tab of its own, at `index` of a
    /// window's tabs, or at their end past them; a pane alone in its tab
    /// moves with it.
    PaneToNewTab {
        /// The pane.
        pane: PaneId,
        /// The window.
        window: WindowId,
        /// The tab's place among the window's tabs, from the first.
        index: usize,
    },
    /// Moves a pane out of its tab into a window of its own; a pane alone
    /// in its tab moves with it.
    PaneToNewWindow(PaneId),
    /// Moves an edge of a pane by `by`, a share of the room of the split
    /// whose divider the edge is, from -1 to 1: a positive one toward the
    /// right or the bottom.
    ResizePane {
        /// The pane.
        pane: PaneId,
        /// The edge, whose split's divider moves.
        edge: Edge,
        /// How far.
        by: f64,
    },
    /// Gives a split of a tab's layout, by the parts that lead to it from
    /// the layout's top, the share of its first part, from 0 to 1, or,
    /// with `None`, its panes' share.
    SetRatio {
        /// The tab.
        tab: TabId,
        /// The parts from the top to the split, none for the top's.
        path: Vec<Side>,
        /// The first part's share.
        ratio: Option<f64>,
    },
    /// Shares each split of a tab's layout by its panes again, the ratios
    /// that the drags gave dropped.
    Equalize(TabId),
    /// The grid of a pane, its columns and its rows, as its window last
    /// laid it out, as a resize by cells reads it.
    PaneGrid(PaneId),
    /// The title of a pane, as its header shows it: its program's, or, to
    /// a plugin of `process-read`, its folder and its program; none without
    /// either, as [`Response::Text`].
    PaneTitle(PaneId),
    /// The title of a pane of its parts, as [`Response::PaneLabel`]: its
    /// program's name, its program's own title and its folder, each none
    /// where the host knows it not.
    PaneLabel(PaneId),
    /// Swaps two panes of a tab's layout, each taking the other's room,
    /// their programs running on, the tab's keyboard staying with its pane.
    SwapPanes {
        /// The pane.
        pane: PaneId,
        /// The other, of the same tab.
        with: PaneId,
    },
    /// Has a pane of a tab take its whole room, or, with `None`, ends the
    /// tab's zoom.
    Zoom {
        /// The tab.
        tab: TabId,
        /// The pane.
        pane: Option<PaneId>,
    },
    /// Asks the host for a render of one of the plugin's views, once the
    /// call returns.
    RequestRender(ViewId),
    /// Sets the text of a field of one of the plugin's views, by its key,
    /// cut to the field's 10 000 characters, its caret at its end, and no
    /// `input-changed`: of the revision of the `input-changed` that the
    /// text answers, which the host sets over no keys typed since, or the
    /// field's last revision that the plugin knows.
    SetText {
        /// The view.
        view: ViewId,
        /// The field's key.
        key: Key,
        /// The text.
        text: String,
        /// The revision of the field's text that it answers.
        revision: u64,
    },
    /// Gives the keyboard's focus to a node of one of the plugin's views,
    /// by its key, which tells it `focus`: a field selects all of its
    /// text, as macOS's does as it becomes the first responder, so that
    /// typing replaces it.
    FocusNode {
        /// The view.
        view: ViewId,
        /// The node's key.
        key: Key,
    },
    /// Moves the selection of a list of one of the plugin's views, by its
    /// key, to an item, which the list scrolls to.
    Select {
        /// The view.
        view: ViewId,
        /// The list's key.
        key: Key,
        /// The item's index.
        item: usize,
    },
    /// Scrolls the nearest scroll area around a node of one of the plugin's
    /// views, by its key, as little as shows the whole node, once the view
    /// shows it, as a tab bar shows its active tab: the node of a render
    /// that the view has yet to show too.
    Reveal {
        /// The view.
        view: ViewId,
        /// The node's key.
        key: Key,
    },
    /// Opens a panel of the plugin's, of an id that none of its open panels
    /// has, `already-registered` otherwise, as the call returns, and asks
    /// for its render: over its window, at its anchor.
    OpenPanel {
        /// Its id.
        id: PanelId,
        /// Its anchor, its role and what closes it.
        options: PanelOptions,
    },
    /// Closes a panel of the plugin's, as the call returns.
    ClosePanel(PanelId),
    /// The plugin's config: the values of its section of the config file,
    /// `[plugins.<namespace>]`, as its schema checked them, with the
    /// defaults of the keys that it leaves out, as a map; an empty map of
    /// a plugin without a schema.
    Config,
    /// The plugin's state, which it kept for the app's next runs: what it
    /// last wrote, or nothing.
    State,
    /// Keeps a value as the plugin's state, 1 MiB at most as JSON, written
    /// whole as the call returns.
    SetState(Data),
    /// Starts a timer of the plugin's, of the host's time, which fires once
    /// `delay` passed, and again at each `delay` after, if it repeats: its
    /// id, and its event, [`Event::Timer`], comes to the plugin alone, once
    /// however many times it fired since the plugin last heard of it. The
    /// delay is in milliseconds, [`LEAST_DELAY`](crate::host::LEAST_DELAY)
    /// at least, which a shorter one takes, and a day at most; a plugin has
    /// [`MOST_TIMERS`](crate::host::MOST_TIMERS) at most. Its timers end as
    /// it stops.
    StartTimer {
        /// How long it waits, in milliseconds.
        delay: u64,
        /// Whether it fires again at each delay after.
        repeats: bool,
    },
    /// Cancels a timer of the plugin's, at once: its event comes no more,
    /// nor the one that it owes, if it fired; one that is not there stays
    /// so.
    CancelTimer(u64),
    /// Hears the double tap of a modifier, from any app, in place of the
    /// one before, or of none: [`Event::DoubleTapped`] comes to the plugin
    /// alone as the modifier is pressed and let go of alone twice within
    /// the system's double-click interval. It takes effect at once, and
    /// ends as the plugin stops. The platform may need the user's leave to
    /// see the modifiers in other apps, which the host asks for and tells.
    WatchDoubleTap(Option<crate::host::Modifier>),
}

/// What a request is to the host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Effect {
    /// It reads the host's state, which it answers at once.
    Read,
    /// It changes the kernel's state, which the host applies as the call
    /// returns.
    Write,
    /// It asks the app, which acts once the call returns.
    App,
    /// It declares the plugin's commands, its keys, the events that it
    /// subscribes to or its timers, which take effect at once.
    Declaration,
}

impl Request {
    /// The capabilities that the request needs, which the host checks
    /// against the plugin's: all of them, none for most.
    pub fn capabilities(&self) -> Vec<Capability> {
        match self {
            // A subscription takes those of the events that it names.
            Self::Subscribe(names) => {
                let mut needed = Vec::new();
                if names
                    .iter()
                    .any(|name| name == COMMAND_STARTED || name == COMMAND_ENDED)
                {
                    // The commands that the shell ran, as their events tell
                    // them.
                    needed.push(Capability::HistoryRead);
                }
                // The commands that Lokyr keeps for the plugin.
                if names.iter().any(|name| name == PAST_COMMANDS)
                    && !needed.contains(&Capability::HistoryRead)
                {
                    needed.push(Capability::HistoryRead);
                }
                if names
                    .iter()
                    .any(|name| name == POINTER || name == CLICK || name == PROMPT_ROWS_MENU)
                {
                    needed.push(Capability::PointerRead);
                }
                // The text typed at the prompt, as its read tells it.
                if names.iter().any(|name| name == LINE_CHANGED) {
                    needed.push(Capability::TerminalRead);
                }
                // The plugins, as their read of `packages` tells them.
                if names.iter().any(|name| name == PLUGINS_CHANGED) {
                    needed.push(Capability::Packages);
                }
                // The settings, as their read of `config` tells them.
                if names.iter().any(|name| name == SETTINGS_CHANGED) {
                    needed.push(Capability::Config);
                }
                needed
            }
            // The workspace's state, of where the typed input goes, to the
            // programs of other panes; and a popup, a pane of a command that
            // the shell runs.
            Self::SetBroadcast { .. } | Self::SetPaneBroadcast { .. } | Self::OpenPopup { .. } => {
                vec![Capability::WorkspaceWrite, Capability::PtyWrite]
            }
            // The line typed at the prompt, and what the folder of the
            // pane's shell holds; and the key that asks the shell itself,
            // whose completion functions run.
            Self::Completions { shell, .. } => {
                let mut needed = vec![Capability::TerminalRead, Capability::ProcessRead];
                if *shell != AskShell::Never {
                    needed.push(Capability::PtyWrite);
                }
                needed
            }
            // A key as the user presses it, whose binding runs a command.
            Self::PressKey { .. } => vec![Capability::UserCommands, Capability::PtyWrite],
            // A new pane of environment variables, which can run a command
            // in its shell, as `PROMPT_COMMAND` does.
            Self::OpenWindow { environment, .. }
            | Self::NewTab { environment, .. }
            | Self::Split { environment, .. }
                if !environment.is_empty() =>
            {
                vec![Capability::WorkspaceWrite, Capability::PtyWrite]
            }
            // A file opened, of the host that the pane's process names.
            Self::OpensRemote(_) | Self::OpenRemoteAt { .. } => {
                vec![Capability::Open, Capability::ProcessRead]
            }
            _ => self.capability().into_iter().collect(),
        }
    }

    /// The first of the capabilities that the request needs that `granted`
    /// lacks, as the host refuses the request for it; none of a request
    /// that `granted` allows. A subscription to the commands' starts and
    /// ends takes `history-read` or `process-read`: a plugin that reads the
    /// processes hears as a command starts and ends, as a folder's branch
    /// may change then, of no exit status.
    pub fn lacking(&self, granted: &[Capability]) -> Option<Capability> {
        let commands = matches!(
            self,
            Self::Subscribe(names)
                if names.iter().any(|name| name == COMMAND_STARTED || name == COMMAND_ENDED)
        ) && crate::command::grants(granted, &Capability::ProcessRead);
        self.capabilities()
            .into_iter()
            .filter(|needed| !(commands && *needed == Capability::HistoryRead))
            .find(|needed| !crate::command::grants(granted, needed))
    }

    /// The one capability that a request other than a subscription needs,
    /// if it needs one.
    fn capability(&self) -> Option<Capability> {
        match self {
            Self::ClipboardText => Some(Capability::ClipboardRead),
            Self::SetClipboardText(_) | Self::SetClipboardImage(_) => {
                Some(Capability::ClipboardWrite)
            }
            Self::KeepAwake(_) => Some(Capability::KeepAwake),
            // The items that run the plugins' commands of their arguments,
            // and the keys bound to them.
            Self::MenuBarItems => Some(Capability::UserCommands),
            Self::Packages(_)
            | Self::CancelPackages(_)
            | Self::Plugins
            | Self::SetPluginEnabled { .. } => Some(Capability::Packages),
            Self::AnswerAutomation { .. } => Some(Capability::Automation),
            // The config's keys, and the themes' files of the user's folder.
            Self::Settings
            | Self::SetSetting { .. }
            | Self::CopyTheme(_)
            | Self::NewTheme(_)
            | Self::ConvertTheme(_)
            | Self::RenameTheme(_)
            | Self::SetThemeValue { .. }
            | Self::PreviewThemeValue { .. } => Some(Capability::Config),
            Self::SelectionText(_)
            | Self::LineText { .. }
            | Self::LinkAt { .. }
            | Self::ReadLines { .. }
            | Self::Search { .. }
            | Self::SearchMatches { .. }
            | Self::CurrentMatch(_)
            | Self::Styles { .. }
            | Self::SelectionCells(_)
            | Self::ScreenCells(_)
            | Self::RowCells { .. }
            | Self::EditedLine(_)
            | Self::TypedLine(_)
            | Self::Completions { .. } => Some(Capability::TerminalRead),
            Self::WorkingDirectory(_)
            | Self::Agents
            | Self::SessionFolders
            | Self::PaneLabel(_)
            | Self::GitBranch { .. } => Some(Capability::ProcessRead),
            Self::TailnetHosts => Some(Capability::TailnetRead),
            Self::SshHosts => Some(Capability::FsRead(crate::host::SSH_CONFIG.to_owned())),
            // The commands that the shell ran, as their marks tell them.
            Self::ShellCommands { .. }
            | Self::CommandLine { .. }
            | Self::ShellCommand { .. }
            | Self::CommandAt { .. }
            | Self::PastCommands { .. }
            | Self::SelectedBlock(_) => Some(Capability::HistoryRead),
            Self::OpenQuickWindow { .. } | Self::ShowQuickWindow { .. } => {
                Some(Capability::GlobalHotkey)
            }
            // The theme that the user sees, and the config's `[theme]` that
            // a choice writes, as the palette's picker shows and sets them.
            Self::PreviewTheme(_)
            | Self::SetTheme { .. }
            | Self::PreviewFont(_)
            | Self::PreviewFontStyle { .. }
            | Self::SetFont(_) => Some(Capability::AppearanceWrite),
            // A key taken from every app.
            Self::Bind(binding) if binding.keys.starts_with(crate::keys::GLOBAL) => {
                Some(Capability::GlobalHotkey)
            }
            Self::Open(_)
            | Self::OpenAt { .. }
            | Self::RevealFile(_)
            | Self::QuickLook(_)
            | Self::Opens(_)
            | Self::OpensRemote(_)
            | Self::OpenRemoteAt { .. } => Some(Capability::Open),
            Self::Paste { .. }
            | Self::PasteBroadcast { .. }
            | Self::SendTextBroadcast { .. }
            | Self::SendText { .. }
            | Self::SendKey { .. }
            | Self::SendMouse { .. }
            | Self::PressKey { .. }
            | Self::CompleteLine { .. }
            | Self::RunLine { .. } => Some(Capability::PtyWrite),
            // The windows, the tabs and the panes, and where the keys go.
            Self::OpenWindow { .. }
            | Self::CloseWindow(_)
            | Self::Quit
            | Self::NewTab { .. }
            | Self::Split { .. }
            | Self::CloseTab { .. }
            | Self::ClosePane { .. }
            | Self::ActivateTab(_)
            | Self::FocusPane(_)
            | Self::MoveTab { .. }
            | Self::TabIntoPane { .. }
            | Self::TabToNewWindow { .. }
            | Self::PaneToNewTab { .. }
            | Self::PaneToNewWindow(_)
            | Self::ResizePane { .. }
            | Self::SetRatio { .. }
            | Self::Equalize(_)
            | Self::SwapPanes { .. }
            | Self::Zoom { .. }
            | Self::SetTabPinned { .. }
            | Self::NewGroup { .. }
            | Self::AddToGroup { .. }
            | Self::RemoveFromGroup(_)
            | Self::RenameGroup { .. }
            | Self::SetGroupColor { .. }
            | Self::FoldGroup { .. }
            | Self::Ungroup(_)
            | Self::NewSession { .. }
            | Self::SwitchSession(_)
            | Self::ReopenTab(_)
            | Self::SetBroadcast { .. }
            | Self::SetPaneBroadcast { .. } => Some(Capability::WorkspaceWrite),
            // What the panes show and how, and the tabs' looks.
            Self::SelectCells { .. }
            | Self::Deselect(_)
            | Self::SelectAll(_)
            | Self::ClearScrollback(_)
            | Self::Clear(_)
            | Self::Scroll { .. }
            | Self::SetFontSize(_)
            | Self::SetTabTitle { .. }
            | Self::SetTabColor { .. }
            | Self::SetTabBarPlace(_)
            | Self::SetWindowTabBarPlace { .. }
            | Self::SetInactiveDim(_)
            | Self::SetPaneLook(_)
            | Self::SetProgramIcons(_)
            | Self::SetFocusFollowsMouse(_)
            | Self::SetBlockLooks(_)
            | Self::SelectBlock { .. }
            | Self::FilterMatches { .. } => Some(Capability::PaneView),
            // What a plugin draws over a pane.
            Self::Decorate { .. }
            | Self::Undecorate { .. }
            | Self::MarkGutter { .. }
            | Self::UnmarkGutter { .. }
            | Self::SuggestLine { .. }
            | Self::ReplaceShellSuggestions(_)
            | Self::ShowMatches { .. }
            | Self::ShowCursor { .. } => Some(Capability::Decorate),
            // The reads of the workspace, the plugin's own UI, its
            // declarations, its config and its state.
            Self::RegisterCommand(_)
            | Self::Bind(_)
            | Self::Unbind(_)
            | Self::Subscribe(_)
            | Self::Emit { .. }
            | Self::RunCommand { .. }
            | Self::FocusedWindow
            | Self::FocusedPane
            | Self::EndSearch(_)
            | Self::CursorCell(_)
            | Self::FontSize
            | Self::Windows
            | Self::Tabs(_)
            | Self::RecentTabs(_)
            | Self::Groups(_)
            | Self::Sessions
            | Self::Layout(_)
            | Self::PaneGrid(_)
            | Self::PaneTitle(_)
            | Self::Viewport(_)
            | Self::AskText { .. }
            | Self::AskChoice { .. }
            | Self::TabBarPlace
            | Self::KeysOf { .. }
            | Self::Message { .. }
            | Self::RequestRender(_)
            | Self::SetText { .. }
            | Self::Select { .. }
            | Self::FocusNode { .. }
            | Self::Reveal { .. }
            | Self::OpenPanel { .. }
            | Self::ClosePanel(_)
            | Self::Config
            | Self::State
            | Self::SetState(_)
            | Self::Commands
            | Self::Themes
            | Self::ThemeTokens(_)
            | Self::Fonts
            | Self::FontStyles(_)
            | Self::Day
            | Self::Now
            | Self::NoticeShows
            | Self::KeepsState
            | Self::TempFile { .. }
            | Self::SetStatusBarSide(_)
            | Self::RenderImage(_)
            | Self::DropImage(_)
            | Self::ShowColorPanel { .. }
            | Self::CloseColorPanel
            | Self::SaveFile { .. }
            | Self::ChooseFolder { .. }
            | Self::ChooseFile { .. }
            | Self::Notify { .. }
            | Self::AddMenuItem(_)
            | Self::StartTimer { .. }
            | Self::CancelTimer(_)
            | Self::ShowPage(_)
            | Self::Broadcast(_)
            | Self::FloatingPanes(_)
            | Self::OpenPopup { .. } => None,
            Self::WatchDoubleTap(_) => Some(Capability::GlobalHotkey),
        }
    }

    /// What the request is to the host: a read, a write, a request of the
    /// app's, or a declaration.
    pub fn effect(&self) -> Effect {
        match self {
            Self::ClipboardText
            | Self::FocusedWindow
            | Self::FocusedPane
            | Self::SelectionText(_)
            | Self::LineText { .. }
            | Self::LinkAt { .. }
            | Self::WorkingDirectory(_)
            | Self::ReadLines { .. }
            | Self::Search { .. }
            | Self::EndSearch(_)
            | Self::SearchMatches { .. }
            | Self::CurrentMatch(_)
            | Self::ShellCommands { .. }
            | Self::CommandLine { .. }
            | Self::ShellCommand { .. }
            | Self::CommandAt { .. }
            | Self::EditedLine(_)
            | Self::TypedLine(_)
            | Self::PastCommands { .. }
            | Self::Completions { .. }
            | Self::SelectedBlock(_)
            | Self::Viewport(_)
            | Self::CursorCell(_)
            | Self::Styles { .. }
            | Self::Opens(_)
            | Self::OpensRemote(_)
            | Self::FontSize
            | Self::Windows
            | Self::Tabs(_)
            | Self::RecentTabs(_)
            | Self::Groups(_)
            | Self::Sessions
            | Self::Broadcast(_)
            | Self::FloatingPanes(_)
            | Self::Layout(_)
            | Self::PaneGrid(_)
            | Self::PaneTitle(_)
            | Self::PaneLabel(_)
            | Self::Config
            | Self::State
            | Self::TabBarPlace
            | Self::KeysOf { .. }
            | Self::Message { .. }
            | Self::Commands
            | Self::MenuBarItems
            | Self::Themes
            | Self::ThemeTokens(_)
            | Self::Fonts
            | Self::Day
            | Self::Now
            | Self::NoticeShows
            | Self::KeepsState
            | Self::TempFile { .. }
            | Self::GitBranch { .. }
            | Self::Agents
            | Self::SessionFolders
            | Self::TailnetHosts
            | Self::SshHosts
            | Self::Plugins
            | Self::Settings
            | Self::FontStyles(_)
            | Self::RenderImage(_)
            | Self::SelectionCells(_)
            | Self::ScreenCells(_)
            | Self::RowCells { .. } => Effect::Read,
            Self::SetClipboardText(_)
            | Self::SetClipboardImage(_)
            | Self::KeepAwake(_)
            | Self::DropImage(_)
            | Self::SelectCells { .. }
            | Self::Deselect(_)
            | Self::ShowCursor { .. }
            | Self::ShowMatches { .. }
            | Self::FilterMatches { .. }
            | Self::SelectAll(_)
            | Self::ClearScrollback(_)
            | Self::Clear(_)
            | Self::Paste { .. }
            | Self::SendText { .. }
            | Self::SendKey { .. }
            | Self::SendMouse { .. }
            | Self::RunLine { .. }
            | Self::Scroll { .. }
            | Self::Decorate { .. }
            | Self::Undecorate { .. }
            | Self::MarkGutter { .. }
            | Self::UnmarkGutter { .. }
            | Self::Emit { .. }
            | Self::NewTab { .. }
            | Self::Split { .. }
            | Self::OpenPopup { .. }
            | Self::CloseTab { .. }
            | Self::ClosePane { .. }
            | Self::SetTabTitle { .. }
            | Self::SetTabColor { .. }
            | Self::SetTabPinned { .. }
            | Self::NewGroup { .. }
            | Self::AddToGroup { .. }
            | Self::RemoveFromGroup(_)
            | Self::RenameGroup { .. }
            | Self::SetGroupColor { .. }
            | Self::FoldGroup { .. }
            | Self::Ungroup(_)
            | Self::NewSession { .. }
            | Self::SwitchSession(_)
            | Self::SetBroadcast { .. }
            | Self::SetPaneBroadcast { .. }
            | Self::PasteBroadcast { .. }
            | Self::SendTextBroadcast { .. }
            | Self::ReopenTab(_)
            | Self::SetStatusBarSide(_)
            | Self::SetTabBarPlace(_)
            | Self::SetWindowTabBarPlace { .. }
            | Self::SetInactiveDim(_)
            | Self::SetPaneLook(_)
            | Self::SetProgramIcons(_)
            | Self::SetFocusFollowsMouse(_)
            | Self::SetBlockLooks(_)
            | Self::SelectBlock { .. }
            | Self::SuggestLine { .. }
            | Self::ReplaceShellSuggestions(_)
            | Self::ActivateTab(_)
            | Self::FocusPane(_)
            | Self::MoveTab { .. }
            | Self::TabIntoPane { .. }
            | Self::TabToNewWindow { .. }
            | Self::PaneToNewTab { .. }
            | Self::PaneToNewWindow(_)
            | Self::ResizePane { .. }
            | Self::SetRatio { .. }
            | Self::Equalize(_)
            | Self::SwapPanes { .. }
            | Self::Zoom { .. }
            | Self::RequestRender(_)
            | Self::SetState(_) => Effect::Write,
            Self::RunCommand { .. }
            | Self::Open(_)
            | Self::OpenAt { .. }
            | Self::OpenRemoteAt { .. }
            | Self::RevealFile(_)
            | Self::QuickLook(_)
            | Self::SetFontSize(_)
            | Self::OpenWindow { .. }
            | Self::OpenQuickWindow { .. }
            | Self::ShowQuickWindow { .. }
            | Self::CloseWindow(_)
            | Self::Quit
            | Self::SetText { .. }
            | Self::Select { .. }
            | Self::FocusNode { .. }
            | Self::Reveal { .. }
            | Self::OpenPanel { .. }
            | Self::ClosePanel(_)
            | Self::AskText { .. }
            | Self::AskChoice { .. }
            | Self::CopyTheme(_)
            | Self::NewTheme(_)
            | Self::ConvertTheme(_)
            | Self::RenameTheme(_)
            | Self::SetThemeValue { .. }
            | Self::PreviewThemeValue { .. }
            | Self::ShowColorPanel { .. }
            | Self::CloseColorPanel
            | Self::SaveFile { .. }
            | Self::ChooseFolder { .. }
            | Self::ChooseFile { .. }
            | Self::Notify { .. }
            | Self::PressKey { .. }
            | Self::CompleteLine { .. }
            | Self::AnswerAutomation { .. }
            | Self::Packages(_)
            | Self::CancelPackages(_)
            | Self::SetPluginEnabled { .. }
            | Self::SetSetting { .. }
            | Self::ShowPage(_)
            | Self::PreviewTheme(_)
            | Self::SetTheme { .. }
            | Self::PreviewFont(_)
            | Self::PreviewFontStyle { .. }
            | Self::SetFont(_) => Effect::App,
            Self::RegisterCommand(_)
            | Self::Bind(_)
            | Self::Unbind(_)
            | Self::Subscribe(_)
            | Self::AddMenuItem(_)
            | Self::StartTimer { .. }
            | Self::CancelTimer(_)
            | Self::WatchDoubleTap(_) => Effect::Declaration,
        }
    }
}

/// The host's answer to a request.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Response {
    /// A write queued, a request of the app's taken, or a declaration
    /// taken.
    Done,
    /// A window, or none.
    Window(Option<WindowId>),
    /// A pane, or none.
    Pane(Option<PaneId>),
    /// A text, or none.
    Text(Option<String>),
    /// A line's text, or none.
    Line(Option<LineText>),
    /// Whether it holds.
    Boolean(bool),
    /// The text's size, in points.
    FontSize(f32),
    /// A read's id, whose rows, or whose commands, come as an event.
    Reading(u64),
    /// A search's id, whose matches come as events.
    Searching(u64),
    /// Matches of a search, as a read of them gives them.
    Matches(Found),
    /// A search's current match, as a read of it gives it.
    Current(Current),
    /// The registered commands.
    Commands(Vec<CommandInfo>),
    /// The items that the plugins added to the menu bar.
    MenuBarItems(Vec<crate::host::MenuBarItem>),
    /// The themes that the app can show.
    Themes(crate::host::Themes),
    /// A theme's tokens, as they resolve; none of a name of no theme.
    ThemeTokens(Option<crate::host::ThemeTokens>),
    /// The system's monospaced font families.
    Fonts(crate::host::Fonts),
    /// A font family's styles, from the lightest.
    FontStyles(Vec<String>),
    /// A day of the system's clock, in days since 1970-01-01.
    Day(u64),
    /// The time of the system's clock and the local time zone's offset.
    Now(crate::host::LocalTime),
    /// The AI agents that run in the panes.
    Agents(Vec<crate::host::AgentInfo>),
    /// The folders that the sessions' switcher lists.
    SessionFolders(crate::host::SessionFolders),
    /// The tailnet's hosts.
    TailnetHosts(Box<crate::host::Tailnet>),
    /// The hosts that the user's ssh config names.
    SshHosts(Vec<String>),
    /// A pane's title of its parts.
    PaneLabel(Box<crate::host::PaneLabel>),
    /// The plugins, built in and installed.
    Plugins(Vec<crate::host::PluginInfo>),
    /// The settings, of their sections and keys.
    Settings(crate::host::Settings),
    /// An image that the host rendered.
    Image(crate::image::Image),
    /// Rows of cells, as an image draws them, or none.
    Cells(Option<Vec<crate::image::CellRow>>),
    /// A question's id, whose answer comes as an event.
    Asking(u64),
    /// A timer's id, whose firings come as events.
    Timer(u64),
    /// A tab bar's place.
    TabBarPlace(BarPlace),
    /// A pane's commands, as a read of them gives them.
    ShellCommands(Vec<ShellCommand>),
    /// A pane's command, or none, boxed, as it is larger than the other
    /// answers.
    ShellCommand(Option<Box<ShellCommand>>),
    /// The line that a pane's shell edits, or none, boxed as a command is.
    TypedLine(Option<Box<TypedLine>>),
    /// A pane's view.
    Viewport(Viewport),
    /// A cell, by its column and its row's number, or none.
    Cell(Option<(u16, i64)>),
    /// A row's styles, or none of a row that the pane does not hold.
    Styles(Option<Vec<StyleRun>>),
    /// A decoration's id, or a mark's of a pane's gutter.
    Decoration(u64),
    /// The windows.
    Windows(Vec<WindowInfo>),
    /// A window's tabs.
    Tabs(Vec<TabInfo>),
    /// A tab's layout.
    Layout(Layout),
    /// A pane's grid.
    Grid {
        /// Its columns.
        columns: u16,
        /// Its rows.
        rows: u16,
    },
    /// A plain value, as the plugin's config or its state.
    Data(Data),
    /// A tab that opens as the call returns, and its pane.
    Tab {
        /// The tab.
        tab: TabId,
        /// Its pane.
        pane: PaneId,
    },
    /// A group that is made as the call returns.
    Group(GroupId),
    /// A window's groups of tabs.
    Groups(Vec<GroupInfo>),
    /// A session that is made as the call returns.
    Session(SessionId),
    /// The sessions.
    Sessions(Vec<SessionInfo>),
    /// A window's broadcast of the typed input.
    Broadcast(crate::host::Broadcast),
    /// A tab's floating panes.
    FloatingPanes(crate::host::FloatingPanes),
    /// The request failed, and did nothing.
    Failed(Error),
}

/// The name of [`Event::Pointer`], as plugins subscribe to it.
pub const POINTER: &str = "pointer";

/// The name of [`Event::Click`], as plugins subscribe to it.
pub const CLICK: &str = "click";

/// The name of [`Event::PromptRowsMenu`], as plugins subscribe to it.
pub const PROMPT_ROWS_MENU: &str = "prompt-rows-menu";

/// The name of [`Event::KeysChanged`], as a plugin subscribes to it.
pub const KEYS_CHANGED: &str = "keys-changed";

/// The name of [`Event::WindowFocus`], as a plugin subscribes to it.
pub const WINDOW_FOCUS: &str = "window-focus";

/// The name of [`Event::ViewportChanged`], as a plugin subscribes to it.
pub const VIEWPORT_CHANGED: &str = "viewport-changed";

/// The name of [`Event::LineChanged`], as a plugin subscribes to it.
pub const LINE_CHANGED: &str = "line-changed";

/// The name of [`Event::PastCommands`], as a plugin subscribes to it, for
/// which Lokyr keeps the commands that the panes' shells run.
pub const PAST_COMMANDS: &str = "past-commands";

/// The name of [`Event::CommandStarted`], as a plugin subscribes to it.
pub const COMMAND_STARTED: &str = "command-started";

/// The name of [`Event::CommandEnded`], as a plugin subscribes to it.
pub const COMMAND_ENDED: &str = "command-ended";

/// The name of [`Event::PluginsChanged`], as a plugin subscribes to it.
pub const PLUGINS_CHANGED: &str = "plugins-changed";

/// The name of [`Event::SettingsChanged`], as a plugin subscribes to it.
pub const SETTINGS_CHANGED: &str = "settings-changed";

/// The name of [`Event::ThemesChanged`], as a plugin subscribes to it.
pub const THEMES_CHANGED: &str = "themes-changed";

/// How many buttons a question of [`Request::AskChoice`] has at most.
pub const MOST_BUTTONS: usize = 4;

/// The name of [`Event::ThemeChanged`], as a plugin subscribes to it.
pub const THEME_CHANGED: &str = "theme-changed";

/// Whether a plugin can subscribe to the events of `name`: one of the
/// workspace's, the host's own that every plugin hears of, or a plugin's
/// own, `namespace.event`.
pub fn is_event_name(name: &str) -> bool {
    WorkspaceEvent::NAMES.contains(&name)
        || [
            POINTER,
            CLICK,
            PROMPT_ROWS_MENU,
            KEYS_CHANGED,
            WINDOW_FOCUS,
            VIEWPORT_CHANGED,
            LINE_CHANGED,
            PAST_COMMANDS,
            COMMAND_STARTED,
            COMMAND_ENDED,
            PLUGINS_CHANGED,
            SETTINGS_CHANGED,
            THEMES_CHANGED,
            THEME_CHANGED,
        ]
        .contains(&name)
        || crate::command::is_name(name)
}

/// The modifiers held.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Mods {
    /// Shift.
    pub shift: bool,
    /// Control.
    pub control: bool,
    /// Option, or Alt.
    pub option: bool,
    /// Command, or Super.
    pub command: bool,
}

/// What the host tells a plugin.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Event {
    /// A change of the workspace's windows, tabs, layouts or panes.
    Workspace(WorkspaceEvent),
    /// The pointer went over another cell of a pane, or out of it, or the
    /// modifiers held changed over it, or the text under it changed: the
    /// cell, by its column and its row's number, or none out of the pane's
    /// cells. The host tells it as the pointer moves, as a modifier goes
    /// down or up with the pointer still, and again at its cell as a frame
    /// changes the text of its row or scrolls its pane's rows under it;
    /// while Command is up, it tells moves only as the system gives them,
    /// as a program that tracks the mouse asks.
    Pointer {
        /// The pane.
        pane: PaneId,
        /// The cell under the pointer, if one is.
        at: Option<(u16, i64)>,
        /// The modifiers held.
        mods: Mods,
    },
    /// A click of the left button on a pane's cell that the terminal kept:
    /// one click, of no modifier, that dragged over no cell, and that no
    /// binding nor program took, as the button went up; the cell, by its
    /// column and its row's number, as the drawn frame showed it.
    Click {
        /// The pane.
        pane: PaneId,
        /// The cell clicked.
        at: (u16, i64),
    },
    /// The secondary button pressed over the prompt rows of a block that
    /// the host pins at a pane's top, as a plugin's block looks ask, or
    /// the primary one with Control, which opens a context menu: the
    /// command of the rows, and the window, at whose pointer the plugin's
    /// menu opens; the press goes no further, neither to the terminal nor
    /// to the program.
    PromptRowsMenu {
        /// The pane.
        pane: PaneId,
        /// Its window.
        window: WindowId,
        /// The command of the pinned rows, by its id.
        command: u64,
    },
    /// The rows of a read that the plugin asked for, to it alone: all
    /// that it asked for, of those that the pane holds, unless `complete`
    /// is false, as a resize renumbered the rows, or the pane closed, in
    /// the middle.
    Lines {
        /// The read's id.
        id: u64,
        /// The pane.
        pane: PaneId,
        /// The rows, oldest first.
        lines: Vec<Line>,
        /// Whether the read went to its end.
        complete: bool,
    },
    /// Matches of a search that the plugin asked for, to it alone: a
    /// part's, of its rows, the nearest to the view first, as their cells
    /// were found; how many the search found so far, those past
    /// [`MOST_MATCHES`](crate::host::MOST_MATCHES) too; and whether it went
    /// to its end, of its last part, or of a pane that closed or a resize
    /// that renumbered its rows in the middle, as it stops.
    Searched {
        /// The search's id.
        id: u64,
        /// The pane.
        pane: PaneId,
        /// The part's matches, in its rows' order.
        matches: Vec<SearchMatch>,
        /// How many matches it found so far.
        count: usize,
        /// Whether it went to its end.
        done: bool,
    },
    /// A panel of the plugin's closed, as a click outside it, Escape, the
    /// app or the plugin closed it, or a menu shown as the platform's own
    /// closed with a choice or without one, to it alone.
    PanelClosed(PanelId),
    /// A page of the plugin's of the settings' window shows, as the window
    /// shows it, to it alone.
    PageShown(String),
    /// A page of the plugin's of the settings' window no longer shows, as
    /// another page shows or the window closes, to it alone.
    PageHidden(String),
    /// The keymap's bindings changed, as the config's `[keys]` or a
    /// plugin's: the keys of [`Request::KeysOf`] may be others.
    KeysChanged,
    /// A window took the keyboard's focus, or lost it, as the user clicks
    /// another app or another window; not as a question of the app's on it
    /// takes it.
    WindowFocus {
        /// The window.
        window: WindowId,
        /// Whether it has the focus now.
        focused: bool,
    },
    /// A pane's view changed, as a frame showed it: its first row, as the
    /// user or output scrolled it, its rows, the screen's first row, as
    /// output scrolled the screen under a view above it, the oldest row, as
    /// the scrollback's limit took rows away, or the epoch or the screen
    /// shown. The host tells it once a frame of the pane at most, as the
    /// frame shows the change; a pane that does not show tells it as it
    /// shows again.
    ViewportChanged {
        /// The pane.
        pane: PaneId,
        /// Its view.
        viewport: Viewport,
    },
    /// The line typed at a pane's prompt changed, the cursor moved in it,
    /// or the prompt moved to other rows, as Control-L clears the screen, as
    /// a frame showed it: once a frame at most, of the panes that show, to a
    /// plugin of `terminal-read`.
    LineChanged {
        /// The pane.
        pane: PaneId,
        /// The line, as [`Request::TypedLine`] gives it; none once the
        /// shell edits none, as a command runs.
        line: Option<TypedLine>,
    },
    /// The commands run before that the plugin asked for, to it alone,
    /// whether it subscribed to them or not, as
    /// [`Request::PastCommands`] tells them. Lokyr keeps the commands that
    /// the panes' shells run, for this run and the next ones, while a
    /// plugin that runs subscribes to this event: of none, a plugin finds
    /// those that it kept before, and those of the shell's own history.
    PastCommands {
        /// The ask's id.
        id: u64,
        /// The pane.
        pane: PaneId,
        /// The commands, the first the one to suggest.
        commands: Vec<PastCommand>,
    },
    /// What completes the word before the cursor that the plugin asked for,
    /// to it alone, whether it subscribed to them or not, as
    /// [`Request::Completions`] tells them.
    Completions {
        /// The ask's id.
        id: u64,
        /// The pane.
        pane: PaneId,
        /// The line's text before the cursor as the host looked, which they
        /// go on from: once the line is another, they are of it no more.
        line: String,
        /// Whether the word stands for a command's name, rather than one of
        /// its parameters.
        command: bool,
        /// How many characters of the line come before the name that they
        /// complete, which starts there: after its folders and the quote
        /// that is open.
        start: usize,
        /// The cell where that name starts, by its column and its row's
        /// number, which a popup of them goes below; none of a pane that
        /// shows no prompt that they complete.
        #[serde(default)]
        cell: Option<(u16, i64)>,
        /// The completions.
        completions: Vec<Completion>,
        /// Whether they are all there are: not past the ask's limit, nor
        /// of a folder too large to be looked through.
        complete: bool,
        /// Whether the pane's shell, which was asked, has still to tell its
        /// own, which come in their place, of the same id.
        #[serde(default)]
        pending: bool,
    },
    /// A command that the shell marked started in a pane, as its output's
    /// mark came, of its id among the pane's commands, as a read of them
    /// gives it, to a plugin of `history-read` or `process-read`.
    CommandStarted {
        /// The pane.
        pane: PaneId,
        /// The command's id.
        command: u64,
    },
    /// A command that started ended, as its end's mark came, of the exit
    /// status that the shell told, if it told one, to a plugin of
    /// `history-read`, or of none to a plugin of `process-read` alone; or
    /// as its pane let go of it before its end, as a reset or a screen
    /// cleared under it does, of none. A shell that marks no end tells
    /// none.
    CommandEnded {
        /// The pane.
        pane: PaneId,
        /// The command's id.
        command: u64,
        /// Its exit status.
        status: Option<i32>,
    },
    /// The user's drag of the edge of the plugin's tab bar's column ended,
    /// to it alone: the column's width, in points, in force since, which
    /// the plugin keeps, as for its next start.
    TabBarResized {
        /// The column's width.
        width: f32,
    },
    /// The user's answer to a question that the plugin asked, to it alone:
    /// the text given, or none as the user cancelled, or the question's
    /// window closed.
    Answered {
        /// The question's id.
        id: u64,
        /// The text.
        text: Option<String>,
    },
    /// The user's answer to a question of buttons that the plugin asked,
    /// to it alone: the button chosen, from the first, or none as the
    /// question's window closed.
    Chosen {
        /// The question's id.
        id: u64,
        /// The button, from the first.
        button: Option<u32>,
    },
    /// A color that the user chose in the color panel that the plugin
    /// showed, as it moves, to it alone.
    ColorPicked {
        /// The color, `#rrggbb` or `#rrggbbaa`.
        color: crate::theme::ThemeColor,
    },
    /// The user closed the color panel that the plugin showed, to it alone.
    ColorPanelClosed,
    /// The end of a save that the plugin asked, to it alone: the path of
    /// the file that the host wrote where the user chose; none as the user
    /// cancelled, or the panel's window closed; or the error of a write
    /// that failed.
    Saved {
        /// The question's id.
        id: u64,
        /// The file's path, absolute.
        path: Option<String>,
        /// What failed, if the write did.
        error: Option<String>,
    },
    /// The end of a folder's choice that the plugin asked, to it alone: the
    /// path of the folder that the user chose; none as the user cancelled,
    /// or the panel's window closed; or what kept the panel from showing.
    FolderChosen {
        /// The question's id.
        id: u64,
        /// The folder's path, absolute.
        path: Option<String>,
        /// What failed, if the panel could not show.
        error: Option<String>,
    },
    /// The end of a file's choice that the plugin asked, to it alone: the
    /// path of the file that the user chose; none as the user cancelled, or
    /// the panel's window closed; or what kept the panel from showing.
    FileChosen {
        /// The question's id.
        id: u64,
        /// The file's path, absolute.
        path: Option<String>,
        /// What failed, if the panel could not show.
        error: Option<String>,
    },
    /// A popup that the plugin opened closed, to it alone: as its command
    /// ended, a key after it failed, or the user or a plugin closed it, its
    /// tab or its window. The status of its command, of 128 and a signal's
    /// number for a signal, as shells give it; none while it ran still.
    PopupClosed {
        /// The popup's pane.
        pane: PaneId,
        /// Its command's status.
        status: Option<i32>,
    },
    /// A line of a job of the packages' service, to its plugin alone:
    /// Sleip's event, an object of its `event`, as `installed`, and its
    /// fields, as Sleip's guide writes them down of each command.
    Package {
        /// The job's id.
        id: u64,
        /// The event.
        line: Data,
    },
    /// A request of a script or a shortcut from outside the app, to the
    /// plugin of the capability `automation` alone, which answers it by
    /// [`Request::AnswerAutomation`] of its `id`: `client`, the app that
    /// asks, by its bundle's identifier or its name, as the system tells
    /// it, which a question about it names.
    Automation {
        /// The request's id.
        id: u64,
        /// Who asks.
        client: crate::automation::AutomationClient,
        /// What it asks.
        request: crate::automation::AutomationRequest,
        /// The window in front: the one with the focus, or, while Lokyr is
        /// behind the app that asks, the last that had it; none of no
        /// window.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        front: Option<WindowId>,
    },
    /// A job of the packages' service ended, to its plugin alone: whether
    /// Sleip's command succeeded, as of a job cancelled or of a Sleip not
    /// found, whose `error` line came before.
    PackagesEnded {
        /// The job's id.
        id: u64,
        /// Whether the command succeeded.
        ok: bool,
    },
    /// The plugins changed, as a read of them would tell: one installed,
    /// removed, turned off or on, activated, faulted, or a capability's
    /// decision; or the installed plugins were taken anew, as their
    /// lockfile changed, whatever the read tells, as of a package that the
    /// host refused; to a plugin of `packages` that subscribes to it.
    PluginsChanged,
    /// The settings changed, as the config applied anew, to a plugin of
    /// `config` that subscribes to it: its read of the settings tells the
    /// new values.
    SettingsChanged,
    /// The themes that the app can show changed, as a read of them tells:
    /// their list read, as the app reads it off its main thread, a theme
    /// added, removed or changed, to a plugin that subscribes to it.
    ThemesChanged,
    /// The theme in force resolved anew, of other colors: another theme
    /// named, its file saved, the appearance changed; or the theme that a
    /// view's part names did, [`Kind::Themed`](crate::view::Kind::Themed);
    /// to a plugin that subscribes to it, whose read of a theme's tokens
    /// tells the new ones.
    ThemeChanged,
    /// The plugin's config changed, as the config file reloaded, to it
    /// alone: its request of [`Request::Config`] reads the new one.
    ConfigChanged,
    /// A timer of the plugin's fired, to it alone, once however many times
    /// it fired since the plugin last heard of it: one of a thread of its
    /// own hears of it once the thread is free, so that a timer that it
    /// cancels meanwhile tells it nothing.
    Timer {
        /// The timer's id.
        id: u64,
    },
    /// The modifier that the plugin watches, of
    /// [`Request::WatchDoubleTap`], was tapped twice, to it alone.
    DoubleTapped {
        /// The modifier.
        modifier: crate::host::Modifier,
    },
    /// An event of a plugin's own.
    Custom {
        /// Its name, `namespace.event`, of the plugin's namespace.
        name: String,
        /// The id of its value's schema.
        schema: String,
        /// Its value.
        value: Data,
    },
}

impl Event {
    /// Whether the event is the user's act toward its plugin, of which a
    /// save panel may show, as a command run by hand: an answer to its
    /// question, a text given or a button chosen, rather than one
    /// cancelled or of a window that closed. A script's or a shortcut's
    /// request is none, nor the answers that the plugin of the capability
    /// `automation` hears, which serve the scripts.
    #[must_use]
    pub fn is_act(&self) -> bool {
        matches!(
            self,
            Self::Answered { text: Some(_), .. }
                | Self::Chosen {
                    button: Some(_),
                    ..
                }
        )
    }

    /// The event as a plugin of no `history-read` hears it: a command's
    /// end of no exit status, which tells what the command did.
    pub fn without_history(self) -> Self {
        match self {
            Self::CommandEnded { pane, command, .. } => Self::CommandEnded {
                pane,
                command,
                status: None,
            },
            other => other,
        }
    }

    /// The event's name, as a plugin subscribes to it.
    pub fn name(&self) -> &str {
        match self {
            Self::Workspace(event) => event.name(),
            Self::Pointer { .. } => POINTER,
            Self::Click { .. } => CLICK,
            Self::PromptRowsMenu { .. } => PROMPT_ROWS_MENU,
            Self::Lines { .. } => "lines",
            Self::Searched { .. } => "searched",
            Self::PanelClosed(_) => "panel-closed",
            Self::PageShown(_) => "page-shown",
            Self::PageHidden(_) => "page-hidden",
            Self::Answered { .. } => "answered",
            Self::Chosen { .. } => "chosen",
            Self::ColorPicked { .. } => "color-picked",
            Self::ColorPanelClosed => "color-panel-closed",
            Self::Saved { .. } => "saved",
            Self::FolderChosen { .. } => "folder-chosen",
            Self::FileChosen { .. } => "file-chosen",
            Self::PopupClosed { .. } => "popup-closed",
            Self::Package { .. } => "package",
            Self::PackagesEnded { .. } => "packages-ended",
            Self::Automation { .. } => "automation",
            Self::PluginsChanged => PLUGINS_CHANGED,
            Self::SettingsChanged => SETTINGS_CHANGED,
            Self::ThemesChanged => THEMES_CHANGED,
            Self::ThemeChanged => THEME_CHANGED,
            Self::TabBarResized { .. } => "tab-bar-resized",
            Self::KeysChanged => KEYS_CHANGED,
            Self::WindowFocus { .. } => WINDOW_FOCUS,
            Self::ViewportChanged { .. } => VIEWPORT_CHANGED,
            Self::LineChanged { .. } => LINE_CHANGED,
            Self::PastCommands { .. } => PAST_COMMANDS,
            Self::Completions { .. } => "completions",
            Self::CommandStarted { .. } => COMMAND_STARTED,
            Self::CommandEnded { .. } => COMMAND_ENDED,
            Self::ConfigChanged => "config-changed",
            Self::Timer { .. } => "timer",
            Self::DoubleTapped { .. } => "double-tapped",
            Self::Custom { name, .. } => name,
        }
    }
}

/// A plain value, as an event of a plugin's carries: text, numbers, true
/// or false, and lists and maps of them, as a Luau table is.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Data {
    /// Nothing.
    Nil,
    /// True or false.
    Boolean(bool),
    /// A whole number.
    Integer(i64),
    /// A number.
    Number(f64),
    /// Text.
    Text(String),
    /// Values in their order.
    List(Vec<Data>),
    /// Values by their keys.
    Map(BTreeMap<String, Data>),
}

impl Data {
    /// The most levels that a value nests, of its lists and its maps, which
    /// the host takes: a deeper one it refuses, as it walks the values that
    /// it takes recursively, on the main thread.
    pub const DEEPEST: usize = 64;

    /// Whether the value nests [`Data::DEEPEST`] levels at most, which it
    /// tells without recursion, of a value of any depth.
    pub fn nests_within_deepest(&self) -> bool {
        let mut left = vec![(self, 0)];
        while let Some((value, depth)) = left.pop() {
            let inner: Box<dyn Iterator<Item = &Data>> = match value {
                Self::List(items) => Box::new(items.iter()),
                Self::Map(map) => Box::new(map.values()),
                _ => continue,
            };
            if depth == Self::DEEPEST {
                return false;
            }
            left.extend(inner.map(|item| (item, depth + 1)));
        }
        true
    }

    /// Whether every number of the value is finite, as JSON holds them, no
    /// NaN nor infinity, which it tells without recursion.
    pub fn is_finite(&self) -> bool {
        let mut left = vec![self];
        while let Some(value) = left.pop() {
            match value {
                Self::Number(number) if !number.is_finite() => return false,
                Self::List(items) => left.extend(items),
                Self::Map(map) => left.extend(map.values()),
                _ => {}
            }
        }
        true
    }
}

impl Request {
    /// The variant of [`Response`] that answers the request, by serde's
    /// name of it, as `line` or `done`, unless the request fails: what a
    /// front end of another language answers of it.
    pub fn answer(&self) -> &'static str {
        match self {
            Self::RegisterCommand { .. }
            | Self::Bind { .. }
            | Self::Unbind(_)
            | Self::Subscribe { .. }
            | Self::WatchDoubleTap { .. }
            | Self::Emit { .. }
            | Self::PreviewTheme { .. }
            | Self::SetTheme { .. }
            | Self::SetThemeValue { .. }
            | Self::PreviewThemeValue { .. }
            | Self::ShowColorPanel { .. }
            | Self::CloseColorPanel
            | Self::PreviewFont { .. }
            | Self::PreviewFontStyle { .. }
            | Self::SetFont { .. }
            | Self::AddMenuItem { .. }
            | Self::RunCommand { .. }
            | Self::SetClipboardText { .. }
            | Self::SetClipboardImage { .. }
            | Self::KeepAwake { .. }
            | Self::CancelPackages { .. }
            | Self::SetPluginEnabled { .. }
            | Self::SetSetting { .. }
            | Self::Notify { .. }
            | Self::AnswerAutomation { .. }
            | Self::ShowPage { .. }
            | Self::DropImage { .. }
            | Self::EndSearch { .. }
            | Self::SelectCells { .. }
            | Self::Deselect { .. }
            | Self::ShowCursor { .. }
            | Self::ShowMatches { .. }
            | Self::FilterMatches { .. }
            | Self::Undecorate { .. }
            | Self::UnmarkGutter { .. }
            | Self::Open { .. }
            | Self::OpenAt { .. }
            | Self::OpenRemoteAt { .. }
            | Self::RevealFile(_)
            | Self::QuickLook(_)
            | Self::SelectAll { .. }
            | Self::ClearScrollback { .. }
            | Self::Clear { .. }
            | Self::Paste { .. }
            | Self::SendText { .. }
            | Self::SendKey { .. }
            | Self::SendMouse { .. }
            | Self::PressKey { .. }
            | Self::CompleteLine { .. }
            | Self::RunLine { .. }
            | Self::Scroll { .. }
            | Self::SetFontSize { .. }
            | Self::OpenWindow { .. }
            | Self::ShowQuickWindow { .. }
            | Self::CloseWindow { .. }
            | Self::Quit { .. }
            | Self::CloseTab { .. }
            | Self::ClosePane { .. }
            | Self::SetTabTitle { .. }
            | Self::SetTabColor { .. }
            | Self::SetTabPinned { .. }
            | Self::AddToGroup { .. }
            | Self::RemoveFromGroup { .. }
            | Self::RenameGroup { .. }
            | Self::SetGroupColor { .. }
            | Self::FoldGroup { .. }
            | Self::Ungroup { .. }
            | Self::SwitchSession { .. }
            | Self::SetBroadcast { .. }
            | Self::SetPaneBroadcast { .. }
            | Self::PasteBroadcast { .. }
            | Self::SendTextBroadcast { .. }
            | Self::ReopenTab(_)
            | Self::SetStatusBarSide { .. }
            | Self::SetTabBarPlace { .. }
            | Self::SetInactiveDim { .. }
            | Self::SetPaneLook { .. }
            | Self::SetProgramIcons { .. }
            | Self::SetFocusFollowsMouse { .. }
            | Self::SetBlockLooks { .. }
            | Self::SelectBlock { .. }
            | Self::SuggestLine { .. }
            | Self::ReplaceShellSuggestions { .. }
            | Self::SetWindowTabBarPlace { .. }
            | Self::ActivateTab { .. }
            | Self::FocusPane { .. }
            | Self::MoveTab { .. }
            | Self::TabIntoPane { .. }
            | Self::TabToNewWindow { .. }
            | Self::PaneToNewTab { .. }
            | Self::PaneToNewWindow { .. }
            | Self::ResizePane { .. }
            | Self::SetRatio { .. }
            | Self::Equalize { .. }
            | Self::SwapPanes { .. }
            | Self::Zoom { .. }
            | Self::RequestRender { .. }
            | Self::SetText { .. }
            | Self::FocusNode { .. }
            | Self::Select { .. }
            | Self::Reveal { .. }
            | Self::OpenPanel { .. }
            | Self::ClosePanel { .. }
            | Self::SetState { .. }
            | Self::CancelTimer { .. } => "done",
            Self::Commands { .. } => "commands",
            Self::MenuBarItems { .. } => "menu-bar-items",
            Self::Themes { .. } => "themes",
            Self::ThemeTokens { .. } => "theme-tokens",
            Self::Fonts { .. } => "fonts",
            Self::FontStyles { .. } => "font-styles",
            Self::Day { .. } => "day",
            Self::Now { .. } => "now",
            Self::Agents { .. } => "agents",
            Self::SessionFolders => "session-folders",
            Self::TypedLine { .. } => "typed-line",
            Self::TailnetHosts => "tailnet-hosts",
            Self::SshHosts => "ssh-hosts",
            Self::PaneLabel { .. } => "pane-label",
            Self::Plugins { .. } => "plugins",
            Self::Settings { .. } => "settings",
            Self::ClipboardText { .. }
            | Self::SelectionText { .. }
            | Self::LinkAt { .. }
            | Self::WorkingDirectory { .. }
            | Self::CommandLine { .. }
            | Self::EditedLine { .. }
            | Self::KeysOf { .. }
            | Self::Message { .. }
            | Self::PaneTitle { .. }
            | Self::TempFile { .. }
            | Self::GitBranch { .. } => "text",
            Self::FocusedWindow { .. } | Self::OpenQuickWindow { .. } => "window",
            Self::FocusedPane { .. } | Self::Split { .. } | Self::OpenPopup { .. } => "pane",
            Self::LineText { .. } => "line",
            Self::ReadLines { .. } | Self::PastCommands { .. } | Self::Completions { .. } => {
                "reading"
            }
            Self::Search { .. } => "searching",
            Self::CursorCell { .. } => "cell",
            Self::SearchMatches { .. } => "matches",
            Self::CurrentMatch { .. } => "current",
            Self::ShellCommands { .. } => "shell-commands",
            Self::ShellCommand { .. } | Self::CommandAt { .. } | Self::SelectedBlock { .. } => {
                "shell-command"
            }
            Self::Viewport { .. } => "viewport",
            Self::Styles { .. } => "styles",
            Self::RenderImage { .. } => "image",
            Self::SelectionCells { .. } | Self::ScreenCells { .. } | Self::RowCells { .. } => {
                "cells"
            }
            Self::Decorate { .. } | Self::MarkGutter { .. } => "decoration",
            Self::Opens { .. } | Self::OpensRemote(_) | Self::NoticeShows | Self::KeepsState => {
                "boolean"
            }
            Self::FontSize { .. } => "font-size",
            Self::Windows { .. } => "windows",
            Self::Tabs { .. } | Self::RecentTabs { .. } => "tabs",
            Self::Groups { .. } => "groups",
            Self::NewGroup { .. } => "group",
            Self::Sessions => "sessions",
            Self::Broadcast(_) => "broadcast",
            Self::FloatingPanes(_) => "floating-panes",
            Self::NewSession { .. } => "session",
            Self::Layout { .. } => "layout",
            Self::NewTab { .. } => "tab",
            Self::TabBarPlace { .. } => "tab-bar-place",
            Self::AskText { .. }
            | Self::AskChoice { .. }
            | Self::CopyTheme { .. }
            | Self::NewTheme { .. }
            | Self::ConvertTheme { .. }
            | Self::RenameTheme { .. }
            | Self::SaveFile { .. }
            | Self::ChooseFolder { .. }
            | Self::ChooseFile { .. }
            | Self::Packages { .. } => "asking",
            Self::StartTimer { .. } => "timer",
            Self::PaneGrid { .. } => "grid",
            Self::Config { .. } | Self::State { .. } => "data",
        }
    }
}

/// Drops `data` a level at a time, without recursion, as a value too deep
/// for a recursive drop.
pub fn dismantle(data: Data) {
    let mut left = vec![data];
    while let Some(value) = left.pop() {
        match value {
            Data::List(items) => left.extend(items),
            Data::Map(map) => left.extend(map.into_values()),
            _ => {}
        }
    }
}

impl Request {
    /// Takes the data that the request carries away, a state's or an
    /// event's value, `Nil` in its place.
    fn take_data(&mut self) -> Option<Data> {
        match self {
            Self::SetState(value) | Self::Emit { value, .. } => {
                Some(std::mem::replace(value, Data::Nil))
            }
            _ => None,
        }
    }

    /// The data that the request carries, a state's or an event's value.
    fn data(&self) -> Option<&Data> {
        match self {
            Self::SetState(value) | Self::Emit { value, .. } => Some(value),
            _ => None,
        }
    }

    /// The numbers that the request carries of its own, a window's point, a
    /// share, a size, a fade, or an image's room and scale.
    fn numbers(&self) -> Vec<f64> {
        match self {
            Self::TabToNewWindow { at: Some(at), .. } => vec![at.x, at.y],
            Self::ResizePane { by, .. } => vec![*by],
            Self::SetRatio {
                ratio: Some(ratio), ..
            } => vec![*ratio],
            Self::SetFontSize(Some(size)) => vec![f64::from(*size)],
            Self::SetInactiveDim(dim) => vec![f64::from(*dim)],
            Self::RenderImage(image) => image.numbers(),
            Self::OpenPopup { width, height, .. } => {
                [*width, *height].into_iter().flatten().collect()
            }
            _ => Vec::new(),
        }
    }

    /// The arguments of a command's call that the request carries, as a
    /// run's, a binding's or a menu item's.
    fn args(&self) -> Option<&crate::command::Args> {
        match self {
            Self::RunCommand { args, .. } => Some(args),
            Self::Bind(binding) => Some(&binding.args),
            Self::AddMenuItem(item) => Some(&item.args),
            _ => None,
        }
    }
}

/// `request`, if the data that it carries nests [`Data::DEEPEST`] levels at
/// most, as the host takes it, and its numbers, and its arguments', are
/// finite, as JSON holds them; `failed` otherwise, its data dropped
/// without recursion, where it is checked, on the plugin's own thread.
pub fn within_depth(mut request: Request) -> Result<Request, crate::command::Error> {
    if request.data().is_none_or(Data::nests_within_deepest) {
        let finite = request.data().is_none_or(Data::is_finite)
            && request.numbers().iter().all(|number| number.is_finite())
            && request.args().is_none_or(|args| {
                args.values().all(|value| match value {
                    crate::command::Value::Number(number) => number.is_finite(),
                    _ => true,
                })
            });
        if !finite {
            return Err(crate::command::Error::new(
                crate::command::Code::WrongKind,
                "a plugin's numbers are finite, as JSON holds them, not NaN nor an infinity",
            ));
        }
        return Ok(request);
    }
    if let Some(data) = request.take_data() {
        dismantle(data);
    }
    Err(crate::command::Error::new(
        crate::command::Code::Failed,
        format!("a plugin's value nests {} levels at most", Data::DEEPEST),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_answer_given_is_the_user_s_act_and_a_cancel_or_a_script_s_request_none() {
        assert!(
            Event::Answered {
                id: 1,
                text: Some(String::new()),
            }
            .is_act()
        );
        assert!(
            Event::Chosen {
                id: 1,
                button: Some(0),
            }
            .is_act()
        );
        assert!(!Event::Answered { id: 1, text: None }.is_act());
        assert!(
            !Event::Chosen {
                id: 1,
                button: None
            }
            .is_act()
        );
        let script = Event::Automation {
            id: 1,
            client: crate::automation::AutomationClient {
                id: "shortcuts".to_owned(),
                name: "Shortcuts".to_owned(),
                terminal: false,
                waits: true,
                fleeting: false,
            },
            request: crate::automation::AutomationRequest::Workspace,
            front: None,
        };
        assert!(!script.is_act());
        assert!(!Event::Timer { id: 1 }.is_act());
    }

    #[test]
    fn completions_of_the_shell_itself_take_the_ptys_writes_too() {
        let asks = |shell: AskShell| {
            Request::Completions {
                pane: PaneId(1),
                limit: 10,
                shell,
            }
            .capabilities()
        };
        let reads = [Capability::TerminalRead, Capability::ProcessRead];
        assert_eq!(asks(AskShell::Never), reads);
        for shell in [AskShell::Now, AskShell::Again, AskShell::Alone] {
            let writes = [&reads[..], &[Capability::PtyWrite]].concat();
            assert_eq!(asks(shell), writes, "{shell:?}");
        }
    }

    #[test]
    fn a_new_pane_of_variables_takes_the_ptys_writes_too() {
        let tab = |environment: crate::host::Variables| Request::NewTab {
            window: WindowId(1),
            index: None,
            directory: None,
            environment,
        };
        assert_eq!(
            tab(crate::host::Variables::new()).capabilities(),
            [Capability::WorkspaceWrite]
        );
        let variables = crate::host::Variables::from([("EDITOR".to_owned(), "vim".to_owned())]);
        assert_eq!(
            tab(variables.clone()).capabilities(),
            [Capability::WorkspaceWrite, Capability::PtyWrite]
        );
        assert_eq!(
            tab(variables).lacking(&[Capability::WorkspaceWrite]),
            Some(Capability::PtyWrite)
        );
    }

    /// A value of lists nested `depth` levels deep, made without recursion.
    fn nested(depth: usize) -> Data {
        let mut value = Data::Nil;
        for _ in 0..depth {
            value = Data::List(vec![value]);
        }
        value
    }

    #[test]
    fn a_value_nests_within_its_depth_and_one_too_deep_drops_without_recursion() {
        assert!(nested(Data::DEEPEST).nests_within_deepest());
        assert!(!nested(Data::DEEPEST + 1).nests_within_deepest());
        let mut map = Data::Nil;
        for _ in 0..=Data::DEEPEST {
            map = Data::Map([("x".to_owned(), map)].into());
        }
        assert!(!map.nests_within_deepest());
        // Far deeper than a recursive walk or drop takes, refused, and
        // dropped a level at a time.
        let deep = Request::SetState(nested(1_000_000));
        assert_eq!(within_depth(deep).unwrap_err().code, Code::Failed);
        let kept = Request::SetState(nested(3));
        assert_eq!(within_depth(kept.clone()), Ok(kept));
        // A NaN or an infinity, which JSON does not hold, in a value or an
        // argument, is refused; a finite number crosses.
        for number in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let state = Request::SetState(Data::List(vec![Data::Map(
                [("x".to_owned(), Data::Number(number))].into(),
            )]));
            assert_eq!(within_depth(state).unwrap_err().code, Code::WrongKind);
            let run = Request::RunCommand {
                name: "x.go".to_owned(),
                args: Args::from([("n".to_owned(), crate::command::Value::Number(number))]),
            };
            assert_eq!(within_depth(run).unwrap_err().code, Code::WrongKind);
        }
        let finite = Request::SetState(Data::Number(2.5));
        assert_eq!(within_depth(finite.clone()), Ok(finite));
        // A window's point, a share, a size or a fade of no number, too.
        let at = |x: f64| Request::TabToNewWindow {
            tab: crate::host::TabId(1),
            at: Some(ScreenPoint { x, y: 10.0 }),
        };
        for request in [
            at(f64::NAN),
            at(f64::INFINITY),
            Request::SetRatio {
                tab: crate::host::TabId(1),
                path: Vec::new(),
                ratio: Some(f64::NAN),
            },
            Request::SetFontSize(Some(f32::NAN)),
            Request::SetInactiveDim(f32::INFINITY),
            Request::RenderImage(crate::image::ImageSpec {
                padding: f32::NAN,
                ..crate::image::ImageSpec::default()
            }),
            Request::RenderImage(crate::image::ImageSpec {
                scale: Some(f32::INFINITY),
                ..crate::image::ImageSpec::default()
            }),
        ] {
            assert_eq!(within_depth(request).unwrap_err().code, Code::WrongKind);
        }
        assert_eq!(within_depth(at(120.0)), Ok(at(120.0)));
    }
    use crate::command::{Category, Code, Value};

    #[test]
    fn the_messages_cross_as_data_and_come_back_the_same() {
        let calls = [
            Request::RegisterCommand(Command {
                name: "x.y".to_owned(),
                title: "Y".to_owned(),
                category: Category::View,
                capabilities: vec![Capability::Net("lokyr.dev".to_owned())],
                params: Vec::new(),
                when: None,
            }),
            Request::RunCommand {
                name: "x.y".to_owned(),
                args: Args::from([("n".to_owned(), Value::Integer(3))]),
            },
            Request::LineText {
                pane: PaneId(4),
                row: -2,
                reach: 32,
            },
            Request::Scroll {
                pane: PaneId(4),
                scroll: Scroll::Up(3),
            },
            Request::SetFontSize(None),
            Request::RenderImage(crate::image::ImageSpec {
                rows: vec![crate::image::CellRow {
                    text: "ls".to_owned(),
                    runs: vec![StyleRun {
                        first: 0,
                        last: 1,
                        style: crate::host::TextStyle {
                            bold: true,
                            ..crate::host::TextStyle::default()
                        },
                    }],
                }],
                title: Some("zsh".to_owned()),
                buttons: true,
                background: crate::image::ImageBackground::Rgb(1, 2, 3),
                scale: Some(2.0),
                ..crate::image::ImageSpec::default()
            }),
            Request::Quit,
        ]
        .map(|request| Call {
            caller: "links".to_owned(),
            request,
        });
        for call in calls {
            let text = serde_json::to_string(&call).unwrap();
            assert_eq!(serde_json::from_str::<Call>(&text).unwrap(), call, "{text}");
        }
        let responses = [
            Response::Done,
            Response::Line(Some(LineText {
                text: "日".to_owned(),
                cells: vec![(0, 7)],
            })),
            Response::Failed(Error::new(Code::NotFound, "there is no pane 4")),
            Response::Image(crate::image::Image::blank(2.0)),
        ];
        for response in responses {
            let text = serde_json::to_string(&response).unwrap();
            assert_eq!(serde_json::from_str::<Response>(&text).unwrap(), response);
        }
        let event = Event::Workspace(WorkspaceEvent::LayoutChanged {
            tab: crate::host::TabId(9),
        });
        let text = serde_json::to_string(&event).unwrap();
        assert_eq!(text, r#"{"workspace":{"layout-changed":{"tab":9}}}"#);
        assert_eq!(serde_json::from_str::<Event>(&text).unwrap(), event);
        assert_eq!(event.name(), "layout-changed");
        let custom = Event::Custom {
            name: "search.progress".to_owned(),
            schema: "search.progress/1".to_owned(),
            value: Data::Map(BTreeMap::from([
                ("matches".to_owned(), Data::Integer(12)),
                ("done".to_owned(), Data::Boolean(false)),
                (
                    "panes".to_owned(),
                    Data::List(vec![
                        Data::Integer(4),
                        Data::Nil,
                        Data::Text("x".to_owned()),
                    ]),
                ),
            ])),
        };
        let text = serde_json::to_string(&custom).unwrap();
        assert_eq!(serde_json::from_str::<Event>(&text).unwrap(), custom);
        assert_eq!(custom.name(), "search.progress");
        let fired = Event::Timer { id: 7 };
        let text = serde_json::to_string(&fired).unwrap();
        assert_eq!(text, r#"{"timer":{"id":7}}"#);
        assert_eq!(serde_json::from_str::<Event>(&text).unwrap(), fired);
        assert_eq!(fired.name(), "timer");
    }

    #[test]
    fn the_images_messages_tell_their_bounds() {
        assert!(IMAGES_BOUND.contains(&format!(" {} ", crate::image::MOST_IMAGES)));
    }

    #[test]
    fn the_timers_messages_tell_their_bounds() {
        assert!(TIMERS_BOUND.contains(&format!(" {} ", crate::host::MOST_TIMERS)));
        assert!(DELAY_RANGE.contains(&format!(" {} ms", crate::host::MOST_DELAY)));
        assert_eq!(crate::host::MOST_DELAY, 86_400_000);
    }

    #[test]
    fn each_request_needs_its_capability_and_has_its_effect() {
        let pane = PaneId(1);
        assert_eq!(
            Request::ClipboardText.capabilities(),
            [Capability::ClipboardRead]
        );
        assert_eq!(
            Request::SendText {
                pane,
                text: String::new()
            }
            .capabilities(),
            [Capability::PtyWrite]
        );
        // The workspace's writes, the panes' views, what a plugin draws
        // over a pane, and the pointer's events.
        assert_eq!(
            Request::CloseTab {
                tab: crate::host::TabId(1),
                ask: false,
                keep: 0
            }
            .capabilities(),
            [Capability::WorkspaceWrite]
        );
        assert_eq!(Request::Quit.capabilities(), [Capability::WorkspaceWrite]);
        assert_eq!(
            Request::FocusPane(pane).capabilities(),
            [Capability::WorkspaceWrite]
        );
        assert_eq!(
            Request::SelectAll(pane).capabilities(),
            [Capability::PaneView]
        );
        assert_eq!(
            Request::ClearScrollback(pane).capabilities(),
            [Capability::PaneView]
        );
        assert_eq!(
            Request::SetTabTitle {
                tab: crate::host::TabId(1),
                title: None
            }
            .capabilities(),
            [Capability::PaneView]
        );
        assert_eq!(
            Request::Undecorate { pane, id: 1 }.capabilities(),
            [Capability::Decorate]
        );
        assert_eq!(
            Request::Subscribe(vec![POINTER.to_owned()]).capabilities(),
            [Capability::PointerRead]
        );
        assert_eq!(
            Request::Subscribe(vec![POINTER.to_owned(), COMMAND_ENDED.to_owned()]).capabilities(),
            [Capability::HistoryRead, Capability::PointerRead]
        );
        assert!(
            Request::Subscribe(vec!["tab-changed".to_owned()])
                .capabilities()
                .is_empty()
        );
        // The commands' events of `history-read` or `process-read`, the
        // others' capabilities still needed.
        let commands = Request::Subscribe(vec![COMMAND_ENDED.to_owned()]);
        assert_eq!(commands.lacking(&[]), Some(Capability::HistoryRead));
        assert_eq!(commands.lacking(&[Capability::HistoryRead]), None);
        assert_eq!(commands.lacking(&[Capability::ProcessRead]), None);
        let pointed = Request::Subscribe(vec![POINTER.to_owned(), COMMAND_ENDED.to_owned()]);
        assert_eq!(
            pointed.lacking(&[Capability::ProcessRead]),
            Some(Capability::PointerRead)
        );
        assert_eq!(
            Request::ClipboardText.lacking(&[Capability::ProcessRead]),
            Some(Capability::ClipboardRead)
        );
        // Of no `history-read`, a command's end of no status.
        let ended = Event::CommandEnded {
            pane: PaneId(1),
            command: 2,
            status: Some(1),
        };
        assert!(matches!(
            ended.without_history(),
            Event::CommandEnded {
                status: None,
                command: 2,
                ..
            }
        ));
        // A modifier's double tap, from any app, of `global-hotkey`, a
        // declaration.
        let tap = Request::WatchDoubleTap(Some(crate::host::Modifier::Alt));
        assert_eq!(tap.capabilities(), [Capability::GlobalHotkey]);
        assert_eq!(tap.effect(), Effect::Declaration);
        assert_eq!(tap.answer(), "done");
        assert_eq!(
            serde_json::to_string(&tap).unwrap(),
            r#"{"watch-double-tap":"alt"}"#
        );
        let tapped = Event::DoubleTapped {
            modifier: crate::host::Modifier::Cmd,
        };
        assert_eq!(tapped.name(), "double-tapped");
        // The reads of the workspace and the plugin's own UI take none.
        assert!(Request::Windows.capabilities().is_empty());
        assert!(Request::PaneTitle(pane).capabilities().is_empty());
        // A pane's label of its parts, of `process-read`; the panes' look,
        // of `pane-view`.
        assert_eq!(
            Request::PaneLabel(pane).capabilities(),
            [Capability::ProcessRead]
        );
        let look = Request::SetPaneLook(crate::host::PaneLook::Plain);
        assert_eq!(look.capabilities(), [Capability::PaneView]);
        assert_eq!((look.effect(), look.answer()), (Effect::Write, "done"));
        assert_eq!(Request::PaneLabel(pane).answer(), "pane-label");
        assert_eq!(
            serde_json::to_string(&look).unwrap(),
            r#"{"set-pane-look":"plain"}"#
        );
        // A remote file opened in the editor, of `open` and of
        // `process-read`, as its host is the one that the pane's process
        // names: a read of whether it opens, and the app's opening.
        let opens = Request::OpensRemote(pane);
        assert_eq!(
            opens.capabilities(),
            [Capability::Open, Capability::ProcessRead]
        );
        assert_eq!((opens.effect(), opens.answer()), (Effect::Read, "boolean"));
        let open = Request::OpenRemoteAt {
            pane,
            path: "/srv/a.rs".to_owned(),
            line: 3,
            column: None,
        };
        assert_eq!(
            open.capabilities(),
            [Capability::Open, Capability::ProcessRead]
        );
        assert_eq!((open.effect(), open.answer()), (Effect::App, "done"));
        assert_eq!(
            open.lacking(&[Capability::Open]),
            Some(Capability::ProcessRead)
        );
        assert_eq!(
            open.lacking(&[Capability::ProcessRead]),
            Some(Capability::Open)
        );
        assert_eq!(
            serde_json::from_str::<Request>(
                r#"{"open-remote-at":{"pane":7,"path":"/srv/a.rs","line":3}}"#
            )
            .unwrap(),
            Request::OpenRemoteAt {
                pane: PaneId(7),
                path: "/srv/a.rs".to_owned(),
                line: 3,
                column: None,
            }
        );
        // The programs' icons of a plugin's own, of `pane-view`.
        let icons = Request::SetProgramIcons(BTreeMap::from([(
            "lazydocker".to_owned(),
            "docker".to_owned(),
        )]));
        assert_eq!(icons.capabilities(), [Capability::PaneView]);
        assert_eq!((icons.effect(), icons.answer()), (Effect::Write, "done"));
        assert_eq!(
            serde_json::to_string(&icons).unwrap(),
            r#"{"set-program-icons":{"lazydocker":"docker"}}"#
        );
        assert!(Request::Config.capabilities().is_empty());
        // The cells of a pane, of `terminal-read`; an image on the
        // clipboard, of `clipboard-write`; a save of none, as the user
        // chooses the place.
        let rows = Request::RowCells {
            pane,
            first: 0,
            count: 3,
        };
        for read in [
            Request::SelectionCells(pane),
            Request::ScreenCells(pane),
            rows,
        ] {
            assert_eq!(read.capabilities(), [Capability::TerminalRead]);
            assert_eq!(read.effect(), Effect::Read);
            assert_eq!(read.answer(), "cells");
        }
        let awake = Request::KeepAwake(crate::host::Awake::Display);
        assert_eq!(awake.capabilities(), [Capability::KeepAwake]);
        assert_eq!((awake.effect(), awake.answer()), (Effect::Write, "done"));
        let dropped = Request::DropImage(3);
        assert!(dropped.capabilities().is_empty());
        assert_eq!(
            (dropped.effect(), dropped.answer()),
            (Effect::Write, "done")
        );
        let copy = Request::SetClipboardImage(Bytes(Vec::new()));
        assert_eq!(copy.capabilities(), [Capability::ClipboardWrite]);
        assert_eq!((copy.effect(), copy.answer()), (Effect::Write, "done"));
        let save = Request::SaveFile {
            window: None,
            name: "x.png".to_owned(),
            bytes: Bytes(Vec::new()),
        };
        assert!(save.capabilities().is_empty());
        assert_eq!((save.effect(), save.answer()), (Effect::App, "asking"));
        assert_eq!(
            Event::Saved {
                id: 1,
                path: None,
                error: None
            }
            .name(),
            "saved"
        );
        let choose = Request::ChooseFolder {
            window: None,
            start: Some("~/src".to_owned()),
        };
        assert!(choose.capabilities().is_empty());
        assert_eq!((choose.effect(), choose.answer()), (Effect::App, "asking"));
        assert_eq!(
            Event::FolderChosen {
                id: 1,
                path: None,
                error: None
            }
            .name(),
            "folder-chosen"
        );
        let choose = Request::ChooseFile {
            window: None,
            start: None,
            extensions: vec!["png".to_owned()],
        };
        assert!(choose.capabilities().is_empty());
        assert_eq!((choose.effect(), choose.answer()), (Effect::App, "asking"));
        assert_eq!(
            Event::FileChosen {
                id: 1,
                path: None,
                error: None
            }
            .name(),
            "file-chosen"
        );
        // A temporary file of the plugin's own, a read of none, its path
        // the answer; a folder's branch, of `process-read`.
        let temporary = Request::TempFile {
            name: "x.txt".to_owned(),
            bytes: Bytes(Vec::new()),
        };
        assert!(temporary.capabilities().is_empty());
        assert_eq!(
            (temporary.effect(), temporary.answer()),
            (Effect::Read, "text")
        );
        let branch = Request::GitBranch {
            folder: "/".to_owned(),
        };
        assert_eq!(branch.capabilities(), [Capability::ProcessRead]);
        assert_eq!((branch.effect(), branch.answer()), (Effect::Read, "text"));
        // An image of the plugin's own cells, a read of none.
        let image = Request::RenderImage(crate::image::ImageSpec::default());
        assert!(image.capabilities().is_empty());
        assert_eq!(image.effect(), Effect::Read);
        assert_eq!(image.answer(), "image");
        // Timers, every plugin's, as declarations.
        let timer = Request::StartTimer {
            delay: 500,
            repeats: true,
        };
        assert!(timer.capabilities().is_empty());
        assert_eq!(timer.effect(), Effect::Declaration);
        assert_eq!(timer.answer(), "timer");
        assert!(Request::CancelTimer(1).capabilities().is_empty());
        assert_eq!(Request::CancelTimer(1).effect(), Effect::Declaration);
        assert_eq!(Request::CancelTimer(1).answer(), "done");
        assert_eq!(Request::SelectionText(pane).effect(), Effect::Read);
        assert_eq!(
            Request::SetClipboardText(String::new()).effect(),
            Effect::Write
        );
        assert_eq!(Request::Open(String::new()).effect(), Effect::App);
        assert_eq!(
            Request::Bind(Binding {
                keys: "cmd+c".to_owned(),
                command: "x.y".to_owned(),
                args: Args::new(),
                when: None,
            })
            .effect(),
            Effect::Declaration
        );
    }
}
