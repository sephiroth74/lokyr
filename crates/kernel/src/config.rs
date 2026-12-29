//! The config file: where it is, and its sections, read whole or not at all.
//!
//! ```toml
//! config_version = 1   # the version of the file's format
//!
//! [font]
//! family = "CaskaydiaCove NFM"
//! style = "SemiBold"
//! size = 22
//!
//! [text]
//! bold = true
//!
//! [cursor]
//! shape = "bar"
//!
//! [window]
//! columns = 100             # a new window's size, in cells
//! rows = 30
//! remember-frame = true     # the first window where the last one was
//! close-on-exit = "clean"   # clean | always | never
//! padding-x = 4             # points, at the left and the right
//! padding-y = 4             # points, at the top and the bottom
//! gutter = true             # the marks at the panes' left, as a command's end
//! scrollbar = "system"      # system | always | never
//! background-opacity = 1    # from 0 to 1
//! background-blur = 0       # points
//! background-image = "~/Pictures/hills.jpg" # none when absent
//! background-image-fit = "cover" # cover | contain | tile | center
//! background-image-opacity = 0.3 # from 0 to 1
//! title-size = true         # the grid's size in the title
//! title-shortcut = true     # ⌥⌘1 at the titlebar's right
//! opaque-titlebar = false   # the titlebar opaque over a translucent window
//!
//! [terminal]
//! term = "xterm-256color"   # the TERM that programs see
//! unicode-widths = "current" # current | 8
//! ambiguous-width = 1       # 1 | 2
//! normalization = "none"    # none | nfc | nfd | hfs+
//!
//! [scrollback]
//! scroll-on-output = false  # whether output brings the view back down
//! limit = 10                # MiB of a window's scrollback
//! budget = 100              # MiB that the windows' scrollbacks share
//!
//! [keyboard]
//! option-as-meta = "none"   # none | left | right | both
//! press-and-hold = true     # a held letter's accents, or its repeats
//!
//! [clipboard]
//! read = "never"            # never | ask: a program's read of the clipboard
//!
//! [links]
//! urls = "ask"              # ask | open: a URL that a click opens
//! files = "ask"             # ask | open | reveal: a file that a click opens
//!
//! [bell]
//! sound = false             # the system's alert sound
//! flash = true              # a short flash of the window that has the focus
//! bounce = true             # the Dock's icon bounces for one in the background
//! mark-title = true         # 🔔 in its title, until it takes the focus
//!
//! [notifications]
//! long-command = 10         # seconds; a notification as one this long ends
//!
//! [app]
//! icon = "jormungandr"      # the icon's variant
//! appearance = "system"     # system | light | dark
//! quit-after-last-window-closed = false  # stays open without windows
//! restore-windows = "system"  # system | always | never
//! restore-scrollback = false  # true: the panes show again what they showed
//!
//! [keys]
//! "cmd+shift+]" = "tabs.next"                    # a command
//! "ctrl+a>c" = { command = "tabs.new", when = "pane.focused" }
//! "cmd+k" = false                                # takes a default away
//! ```
//!
//! Each section documents its keys: `[font]` is [`FontConfig`], `[text]`
//! [`TextConfig`], `[cursor]` [`CursorConfig`], `[window]` [`WindowConfig`],
//! `[interface]` [`InterfaceConfig`], `[slots]` [`SlotsConfig`], `[terminal]` [`TerminalConfig`], `[scrollback]` [`ScrollbackConfig`],
//! `[keyboard]` [`KeyboardConfig`],
//! `[clipboard]` [`ClipboardConfig`], `[links]` [`LinksConfig`], `[bell]`
//! [`BellConfig`], `[notifications]` [`NotificationsConfig`], `[theme]` [`ThemeConfig`], `[app]`
//! [`AppConfig`], `[updates]` [`UpdatesConfig`], `[keys]` [`KeysConfig`],
//! and the plugins' own, `[plugins.<namespace>]`, [`PluginsConfig`], which
//! their schemas check. Every key and every section can be
//! left out, for its default. An error, of the
//! syntax, of a key or of a value, tells its place in the file, and a key
//! that no section has tells the nearest that it has.

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fmt;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::Duration;

use lokyr_pkg_model::identity::Identity;
use lokyr_pkg_model::{link_target, write_whole};
use lokyr_text_core::FontConfig;
use lokyr_text_core::as_written;
use lokyr_ui_core::cursor::CursorConfig;
use lokyr_ui_core::interface::InterfaceConfig;
use lokyr_ui_core::text::TextConfig;
use lokyr_vt_core::unicode::{Normalization, Tables, Widths};
use serde::de::{self, Visitor};
use serde::{Deserialize, Serialize};
use toml_edit::{Document, DocumentMut, Item, TableLike};

mod plugins;
pub mod schema;
mod triggers;
mod written;

pub use plugins::{PluginSection, PluginsConfig};
pub use triggers::{HIGHLIGHT, Trigger, TriggerAction, TriggerCase, TriggersConfig};

/// The version of the file's format that the app reads.
pub const VERSION: i64 = 1;

/// The config file's name.
const FILE: &str = "config.toml";

/// The config: its sections, each with the defaults of what the file leaves
/// out.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    /// The version of the file's format, which can only be the app's.
    #[serde(rename = "config_version")]
    version: Version,
    /// The `[font]` section.
    pub font: FontConfig,
    /// The `[text]` section.
    pub text: TextConfig,
    /// The `[cursor]` section.
    pub cursor: CursorConfig,
    /// The `[window]` section.
    pub window: WindowConfig,
    /// The quick terminal's section before it was its plugin's,
    /// `[quick-terminal]`, whose keys the file's reading ignores, telling
    /// it in [`Config::moved`].
    #[serde(rename = "quick-terminal", skip_serializing)]
    old_quick_terminal: Ignored,
    /// The `[interface]` section.
    pub interface: InterfaceConfig,
    /// The `[slots]` section.
    pub slots: SlotsConfig,
    /// The `[terminal]` section.
    pub terminal: TerminalConfig,
    /// The `[scrollback]` section.
    pub scrollback: ScrollbackConfig,
    /// The `[keyboard]` section.
    pub keyboard: KeyboardConfig,
    /// The `[clipboard]` section.
    pub clipboard: ClipboardConfig,
    /// The `[links]` section.
    pub links: LinksConfig,
    /// The `[bell]` section.
    pub bell: BellConfig,
    /// The `[notifications]` section.
    pub notifications: NotificationsConfig,
    /// The `[agents]` section.
    pub agents: AgentsConfig,
    /// The `[sessions]` section.
    pub sessions: SessionsConfig,
    /// The `[theme]` section.
    pub theme: ThemeConfig,
    /// The `[app]` section.
    pub app: AppConfig,
    /// The `[updates]` section.
    pub updates: UpdatesConfig,
    /// The `[debug]` section.
    pub debug: DebugConfig,
    /// The `[keys]` section.
    pub keys: KeysConfig,
    /// The `[triggers]` section, a table of each trigger, which
    /// [`TriggersConfig::read`] reads with its places.
    #[serde(skip_serializing)]
    pub triggers: TriggersConfig,
    /// The plugins' sections, `[plugins.<namespace>]`, which their schemas
    /// check once the plugins are there.
    #[serde(skip_serializing)]
    pub plugins: PluginsConfig,
    /// The sections of the file that are plugins' now, each with the
    /// namespace of the plugin whose section it is, and what tells it, at
    /// its place: their keys are ignored.
    #[serde(skip)]
    pub moved: Vec<(String, Error)>,
    /// What the file's `[keys]` tells as it reads, at its places: two
    /// entries of the same keys written two ways, of which the later
    /// holds.
    #[serde(skip)]
    pub told: Vec<Error>,
    /// What refused each trigger of `[triggers]` that is wrong, at its
    /// place: the others hold.
    #[serde(skip)]
    pub triggers_told: Vec<Error>,
}

/// A section that the file's reading ignores, whatever it holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Ignored;

impl<'de> Deserialize<'de> for Ignored {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        serde::de::IgnoredAny::deserialize(deserializer)?;
        Ok(Self)
    }
}

/// The sections that are the built-in plugins' now, each with the
/// namespace of its plugin.
const MOVED: [(&str, &str); 1] = [("quick-terminal", "quick-terminal")];

/// The `[keys]` section: bindings of keys to commands over the defaults, by
/// their keys, as [`crate::keymap`] writes them.
#[derive(Clone, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(transparent)]
pub struct KeysConfig {
    /// The bindings, by their keys.
    pub bindings: BTreeMap<String, KeyValue>,
}

/// What keys take: a command, a binding, several in their contexts, or
/// `false`, which takes the defaults of the keys away.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum KeyValue {
    /// A command, without arguments, in every context.
    Command(String),
    /// `false`: the keys take nothing.
    Unbound(bool),
    /// A command, with its arguments and its context.
    Binding(KeyBinding),
    /// Bindings in their contexts, of which the last that holds wins.
    Bindings(Vec<KeyBinding>),
}

/// A binding of keys: its command, its arguments and its context.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct KeyBinding {
    /// The command's name.
    pub command: String,
    /// Its arguments.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub args: BTreeMap<String, ArgValue>,
    /// The context in which it holds, as `pane.focused && !selection`.
    #[serde(default)]
    pub when: Option<String>,
}

/// An argument's value, as TOML writes it.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(untagged)]
pub enum ArgValue {
    /// True or false.
    Boolean(bool),
    /// A whole number.
    Integer(i64),
    /// A number.
    Number(f64),
    /// Text.
    String(String),
}

/// The `[app]` section: the application's own looks and language, whether
/// it quits as its last window closes, and whether its windows open again
/// as it starts.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct AppConfig {
    /// The variant of the icon that shows while the app runs, by its name
    /// without `lokyr-`, which the app looks for among its icons.
    pub icon: String,
    /// The language of the texts that the app shows: `system`, the first
    /// of the system's preferred languages that the app has, or one, as
    /// `en` or `it`.
    pub language: String,
    /// The appearance of the app and of its theme: the system's, or light
    /// or dark, whatever the system's is.
    pub appearance: AppearanceMode,
    /// Whether the app quits as its last window closes, the hidden quick
    /// terminal's aside, which goes with it: otherwise it stays open
    /// without windows, until its icon in the Dock or a command opens one.
    pub quit_after_last_window_closed: bool,
    /// Whether the windows open again as the app starts, as they were as
    /// it quit: their frames, tabs, splits and directories.
    pub restore_windows: RestoreWindows,
    /// Whether the panes that open again show what they showed as the app
    /// quit, their scrollback kept within `[scrollback] limit`, while the
    /// windows open again.
    pub restore_scrollback: bool,
}

/// Whether the windows that were open as the app quit open again as it
/// starts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum RestoreWindows {
    /// As the system restores an app's windows, as its settings say.
    #[default]
    System,
    /// Always.
    Always,
    /// Never.
    Never,
}

impl RestoreWindows {
    /// Whether the windows open again, of `system`, whether the system's
    /// settings restore an app's windows.
    pub fn restores(self, system: bool) -> bool {
        match self {
            Self::System => system,
            Self::Always => true,
            Self::Never => false,
        }
    }
}

/// The appearance that the app takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum AppearanceMode {
    /// The system's, as it changes.
    #[default]
    System,
    /// Light.
    Light,
    /// Dark.
    Dark,
}

impl AppearanceMode {
    /// Its value in the config file.
    pub fn name(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
        }
    }
}

impl AppConfig {
    /// The icon's variant that the app shows when the config names none,
    /// which is the bundle's own.
    pub const DEFAULT_ICON: &str = "jormungandr";
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            icon: Self::DEFAULT_ICON.to_owned(),
            language: "system".to_owned(),
            appearance: AppearanceMode::System,
            quit_after_last_window_closed: false,
            restore_windows: RestoreWindows::System,
            restore_scrollback: false,
        }
    }
}

/// The `[terminal]` section: what programs are told of the terminal, and
/// how it counts and keeps their text, which must match how they count it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct TerminalConfig {
    /// The `TERM` that programs see, which changes only what they are
    /// told, never the emulation, which stays xterm's.
    pub term: Term,
    /// Which width tables the terminal counts characters by.
    pub unicode_widths: UnicodeWidths,
    /// The cells of an East Asian Ambiguous character.
    pub ambiguous_width: AmbiguousWidth,
    /// The normal form that printed text takes.
    pub normalization: TextNormalization,
    /// Whether the user's shell, zsh, bash or fish, loads the shells'
    /// integration, which tells the prompts' marks and the folder.
    pub shell_integration: bool,
    /// Whether the shells' integration picks the `TERM` of an interactive
    /// ssh session of `xterm-lokyr`: the terminal's own toward a host that
    /// holds its terminfo entry, `xterm-256color` toward any other.
    pub ssh_integration: bool,
    /// The hosts whose sessions of `xterm-lokyr` always go of
    /// `xterm-256color`, whatever they hold, by patterns of `*` and `?`.
    pub ssh_hosts_ignored: Vec<String>,
    /// Whether `tmux -CC` shows tmux's windows as tabs; off, the next
    /// control mode that starts is detached, its pane telling it.
    pub tmux_integration: bool,
    /// The memory that a pane's inline images take at most, none showing
    /// of 0.
    pub image_memory: ImageMemory,
}

/// The memory that a pane's inline images take at most, in MiB, from 0,
/// which shows none, to 1,024, whole or not; 64 by default.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct ImageMemory(usize);

impl ImageMemory {
    /// The most, in MiB.
    pub const MAX: f64 = 1024.0;

    /// The memory in bytes.
    pub fn bytes(self) -> usize {
        self.0
    }
}

impl Default for ImageMemory {
    fn default() -> Self {
        Self(64 * MIB)
    }
}

/// In MiB, as the file writes it.
impl From<ImageMemory> for f64 {
    fn from(memory: ImageMemory) -> Self {
        memory.0 as f64 / MIB as f64
    }
}

impl TryFrom<f64> for ImageMemory {
    type Error = String;

    fn try_from(mebibytes: f64) -> Result<Self, Self::Error> {
        if (0.0..=Self::MAX).contains(&mebibytes) {
            Ok(Self((mebibytes * MIB as f64) as usize))
        } else {
            Err(format!(
                "the inline images' memory, in MiB, is from 0 to {}, not {mebibytes}",
                Self::MAX
            ))
        }
    }
}

impl Default for TerminalConfig {
    fn default() -> Self {
        Self {
            term: Term::default(),
            unicode_widths: UnicodeWidths::default(),
            ambiguous_width: AmbiguousWidth::default(),
            normalization: TextNormalization::default(),
            shell_integration: true,
            ssh_integration: true,
            ssh_hosts_ignored: Vec::new(),
            tmux_integration: true,
            image_memory: ImageMemory::default(),
        }
    }
}

impl TerminalConfig {
    /// The terminal's widths, by clusters as programs start with.
    pub fn widths(&self) -> Widths {
        Widths {
            tables: self.unicode_widths.tables(),
            ambiguous_wide: self.ambiguous_width.is_wide(),
            ..Widths::default()
        }
    }
}

/// A `TERM`: letters, digits, `.`, `_`, `+` and `-`, 64 at most, as
/// terminfo names entries.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct Term(String);

impl From<Term> for String {
    fn from(term: Term) -> Self {
        term.0
    }
}

impl Term {
    /// The name.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl Default for Term {
    fn default() -> Self {
        Self("xterm-256color".to_owned())
    }
}

impl TryFrom<String> for Term {
    type Error = String;

    fn try_from(term: String) -> Result<Self, Self::Error> {
        let named =
            |character: char| character.is_ascii_alphanumeric() || "._+-".contains(character);
        if (1..=64).contains(&term.len()) && term.chars().all(named) {
            Ok(Self(term))
        } else {
            Err(format!(
                "`{term}` is no TERM: letters, digits, `.`, `_`, `+` and `-`, 64 at most"
            ))
        }
    }
}

/// Which width tables the terminal counts characters by.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum UnicodeWidths {
    /// Those of the Unicode version of the terminal's tables.
    #[default]
    #[serde(rename = "current")]
    Current,
    /// Those of Unicode 8, for programs that predate Unicode 9, which gave
    /// most emoji two cells.
    #[serde(rename = "8")]
    Unicode8,
}

impl UnicodeWidths {
    /// The terminal's tables.
    pub fn tables(self) -> Tables {
        match self {
            Self::Current => Tables::Current,
            Self::Unicode8 => Tables::Unicode8,
        }
    }
}

/// The cells of an East Asian Ambiguous character, as `α` and `→`: 1, as
/// most programs count them, or 2, as some fonts and locales of East Asia
/// draw them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "i64", into = "i64")]
pub struct AmbiguousWidth(u8);

impl From<AmbiguousWidth> for i64 {
    fn from(width: AmbiguousWidth) -> Self {
        i64::from(width.0)
    }
}

impl AmbiguousWidth {
    /// Whether they take two cells.
    pub fn is_wide(self) -> bool {
        self.0 == 2
    }
}

impl Default for AmbiguousWidth {
    fn default() -> Self {
        Self(1)
    }
}

impl TryFrom<i64> for AmbiguousWidth {
    type Error = String;

    fn try_from(cells: i64) -> Result<Self, Self::Error> {
        match cells {
            1 => Ok(Self(1)),
            2 => Ok(Self(2)),
            _ => Err(format!(
                "an ambiguous character takes 1 or 2 cells, not {cells}"
            )),
        }
    }
}

/// The normal form that printed text takes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub enum TextNormalization {
    /// As programs write it.
    #[default]
    #[serde(rename = "none")]
    None,
    /// Composed: `e` and U+0301 become `é`.
    #[serde(rename = "nfc")]
    Nfc,
    /// Decomposed, the reverse.
    #[serde(rename = "nfd")]
    Nfd,
    /// Decomposed as Apple's HFS+ keeps file names.
    #[serde(rename = "hfs+")]
    HfsPlus,
}

impl TextNormalization {
    /// The terminal's form.
    pub fn form(self) -> Normalization {
        match self {
            Self::None => Normalization::None,
            Self::Nfc => Normalization::Nfc,
            Self::Nfd => Normalization::Nfd,
            Self::HfsPlus => Normalization::HfsPlus,
        }
    }
}

/// The `[scrollback]` section: the rows above the screen, the view that
/// scrolls through them, and the memory that they take.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct ScrollbackConfig {
    /// Whether a program's output brings a view scrolled up back down to
    /// the screen, as typing always does.
    pub scroll_on_output: bool,
    /// The memory of a window's scrollback, its screen's included.
    pub limit: Memory<10>,
    /// The memory that the windows' scrollbacks share: a window that needs
    /// more gives back its own oldest rows.
    pub budget: Memory<100>,
}

/// An amount of memory, in MiB, from 1 to 16,384, whole or not, by default
/// `DEFAULT`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Memory<const DEFAULT: u32>(usize);

/// In MiB, as the file writes it.
impl<const DEFAULT: u32> From<Memory<DEFAULT>> for f64 {
    fn from(memory: Memory<DEFAULT>) -> Self {
        // Fewer bytes than an `f64` holds exactly.
        memory.0 as f64 / MIB as f64
    }
}

impl<const DEFAULT: u32> Memory<DEFAULT> {
    /// The most, in MiB.
    pub const MAX: f64 = 16_384.0;

    /// The memory in bytes.
    pub fn bytes(self) -> usize {
        self.0
    }
}

impl<const DEFAULT: u32> Default for Memory<DEFAULT> {
    fn default() -> Self {
        Self(DEFAULT as usize * MIB)
    }
}

impl<const DEFAULT: u32> TryFrom<f64> for Memory<DEFAULT> {
    type Error = String;

    fn try_from(mebibytes: f64) -> Result<Self, Self::Error> {
        if (1.0..=Self::MAX).contains(&mebibytes) {
            // Within the range, the bytes fit a `usize`.
            Ok(Self((mebibytes * MIB as f64) as usize))
        } else {
            Err(format!(
                "a scrollback's memory, in MiB, is from 1 to {}, not {mebibytes}",
                Self::MAX
            ))
        }
    }
}

/// The bytes of a MiB.
const MIB: usize = 1024 * 1024;

/// The `[keyboard]` section: how keys reach programs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct KeyboardConfig {
    /// Which Option keys act as Meta, sending an escape before the key,
    /// rather than typing the characters that the layout gives them.
    pub option_as_meta: OptionAsMeta,
    /// Whether a held letter offers its accents, as the system's press
    /// and hold does, rather than repeating; `false` makes every held key
    /// repeat.
    pub press_and_hold: bool,
}

impl Default for KeyboardConfig {
    fn default() -> Self {
        Self {
            option_as_meta: OptionAsMeta::default(),
            press_and_hold: true,
        }
    }
}

/// The `[clipboard]` section: what programs do with the clipboard, whose
/// writes, with OSC 52, always reach it, and when a paste asks first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct ClipboardConfig {
    /// Whether a program can read the clipboard, with OSC 52.
    pub read: ClipboardRead,
    /// When a paste with line breaks asks the user first.
    pub confirm_paste: ConfirmPaste,
    /// Whether a selection by the mouse copies its text as it ends.
    pub copy_on_select: bool,
}

/// When a paste with line breaks, which a program that does not ask for
/// bracketed paste takes as Return, asks the user first.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ConfirmPaste {
    /// When the program does not ask for bracketed paste and the text has
    /// several lines; a line with a line break after it pastes without it.
    #[default]
    Auto,
    /// Whenever the text has a line break.
    Always,
    /// Never.
    Never,
}

/// The `[links]` section: what a click on a link does, as the links'
/// plugin opens it, or another plugin; a directory always opens. And the
/// engine that searches the web for the selection.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct LinksConfig {
    /// What a URL does.
    pub urls: OpenUrl,
    /// What a file does.
    pub files: OpenFile,
    /// The engine that searches the web.
    pub search_engine: SearchEngine,
    /// The editor that a file's line opens in.
    pub editor: Editor,
}

/// The editor that a path's line, as `src/main.rs:42:7`, opens in, of its
/// own address: the system's application for the file, of no line, or one
/// of a name, or an address of one's own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum Editor {
    /// The file's application, as the Finder opens it, at no line.
    #[default]
    System,
    /// An editor of a name, of [`EDITORS`]' place.
    Named(usize),
    /// An address of one's own, of a scheme, whose `{path}`, `{line}` and
    /// `{column}` the file's take.
    Template(String),
}

/// The editors of a name, each of its address of the file's `{path}`, its
/// `{line}` and its `{column}`, as each editor documents it.
pub const EDITORS: [(&str, &str); 7] = [
    ("vscode", "vscode://file{path}:{line}:{column}"),
    (
        "vscode-insiders",
        "vscode-insiders://file{path}:{line}:{column}",
    ),
    ("cursor", "cursor://file{path}:{line}:{column}"),
    ("windsurf", "windsurf://file{path}:{line}:{column}"),
    ("zed", "zed://file{path}:{line}:{column}"),
    (
        "sublime",
        "subl://open?url=file://{path}&line={line}&column={column}",
    ),
    (
        "textmate",
        "txmt://open?url=file://{path}&line={line}&column={column}",
    ),
];

/// The editors of a name that open a file of another machine over ssh, of
/// an address of their own, as each documents it or is known to take it:
/// the host's `{destination}`, `[user@]host` as ssh's command line named
/// it, which the editor's own ssh connects to as the user's config tells,
/// and the file's `{path}`, `{line}` and `{column}`. The line is always
/// there, as the first four open a folder of an address of none.
pub const REMOTE_EDITORS: [(&str, &str); 4] = [
    (
        "vscode",
        "vscode://vscode-remote/ssh-remote+{destination}{path}:{line}:{column}",
    ),
    (
        "vscode-insiders",
        "vscode-insiders://vscode-remote/ssh-remote+{destination}{path}:{line}:{column}",
    ),
    (
        "cursor",
        "cursor://vscode-remote/ssh-remote+{destination}{path}:{line}:{column}",
    ),
    ("zed", "zed://ssh/{destination}{path}:{line}:{column}"),
];

impl Editor {
    /// The address that opens the file at the absolute `path` at its
    /// `line` and `column`, from 1, the first column of none; none of the
    /// system's application. The path's characters but letters, digits,
    /// `/` and `-._~` are escaped, as a URL's path takes them.
    pub fn url(&self, path: &str, line: u32, column: Option<u32>) -> Option<String> {
        let template = match self {
            Self::System => return None,
            Self::Named(at) => EDITORS.get(*at)?.1,
            Self::Template(template) => template.as_str(),
        };
        Some(filled(template, path, line, column))
    }

    /// Whether the editor opens a file of another machine, as one of
    /// [`REMOTE_EDITORS`] does.
    pub fn opens_remote(&self) -> bool {
        self.remote_template().is_some()
    }

    /// The address that opens the file at the absolute `path` of `host`,
    /// logged in as `user`, at its `line` and `column`, as
    /// [`url`](Self::url) escapes it, in an editor of [`REMOTE_EDITORS`];
    /// none of another editor, of a relative path, or of a host or a user
    /// that [`plain_name`](lokyr_plugin_sdk::host::plain_name) refuses, as
    /// an IPv6 address, or one that would read as an option of the
    /// editor's ssh.
    pub fn remote_url(
        &self,
        (user, host): (Option<&str>, &str),
        path: &str,
        line: u32,
        column: Option<u32>,
    ) -> Option<String> {
        let template = self.remote_template()?;
        let plain = lokyr_plugin_sdk::host::plain_name;
        if !path.starts_with('/') || !plain(host) || !user.is_none_or(plain) {
            return None;
        }
        let destination = match user {
            Some(user) => format!("{user}@{host}"),
            None => host.to_owned(),
        };
        Some(filled(
            &template.replace("{destination}", &destination),
            path,
            line,
            column,
        ))
    }

    /// The remote address's template of the editor, of
    /// [`REMOTE_EDITORS`]; none of another one.
    fn remote_template(&self) -> Option<&'static str> {
        let Self::Named(at) = self else {
            return None;
        };
        let (name, _) = EDITORS.get(*at)?;
        REMOTE_EDITORS
            .iter()
            .find(|(remote, _)| remote == name)
            .map(|(_, template)| *template)
    }
}

/// `template` of the file's `path`, escaped as a URL's path takes it, its
/// `line` and its `column`, the first of none.
fn filled(template: &str, path: &str, line: u32, column: Option<u32>) -> String {
    let mut escaped = String::new();
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            escaped.push(char::from(byte));
        } else {
            escaped.push_str(&format!("%{byte:02X}"));
        }
    }
    template
        .replace("{path}", &escaped)
        .replace("{line}", &line.to_string())
        .replace("{column}", &column.unwrap_or(1).to_string())
}

impl From<Editor> for String {
    fn from(editor: Editor) -> Self {
        match editor {
            Editor::System => "system".to_owned(),
            Editor::Named(at) => EDITORS
                .get(at)
                .map_or_else(String::new, |(name, _)| (*name).to_owned()),
            Editor::Template(template) => template,
        }
    }
}

impl TryFrom<String> for Editor {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text == "system" {
            return Ok(Self::System);
        }
        if let Some(at) = EDITORS.iter().position(|(name, _)| *name == text) {
            return Ok(Self::Named(at));
        }
        let scheme = text
            .split_once(':')
            .map(|(scheme, _)| scheme)
            .filter(|scheme| {
                scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                    && scheme
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
            });
        // An address of the `file` scheme opens a file, which would run a
        // program's path that Lokyr otherwise refuses to run.
        if scheme.is_some_and(|scheme| scheme.eq_ignore_ascii_case("file")) {
            return Err(format!(
                "`{text}` opens a file rather than an editor: an address of an editor's scheme \
                 holds `{{path}}`"
            ));
        }
        if scheme.is_some() && text.contains("{path}") && !text.chars().any(char::is_control) {
            return Ok(Self::Template(text));
        }
        let names: Vec<String> = std::iter::once("system")
            .chain(EDITORS.iter().map(|(name, _)| *name))
            .map(|name| format!("`\"{name}\"`"))
            .collect();
        Err(format!(
            "`{text}` is no editor: {}, or an address of a scheme that holds `{{path}}`",
            names.join(", ")
        ))
    }
}

/// The engine that searches the web for a text: one of a name, or a URL
/// of its own.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum SearchEngine {
    /// Google's, `google`.
    #[default]
    Google,
    /// DuckDuckGo's, `duckduckgo`.
    DuckDuckGo,
    /// Bing's, `bing`.
    Bing,
    /// Ecosia's, `ecosia`.
    Ecosia,
    /// Kagi's, `kagi`.
    Kagi,
    /// Startpage's, `startpage`.
    Startpage,
    /// A URL from `https://` or `http://`, whose `{query}` the text takes.
    Url(String),
}

/// The engines of a name, each with its URL of the text's `{query}`.
const SEARCH_ENGINES: [(&str, &str); 6] = [
    ("google", "https://www.google.com/search?q={query}"),
    ("duckduckgo", "https://duckduckgo.com/?q={query}"),
    ("bing", "https://www.bing.com/search?q={query}"),
    ("ecosia", "https://www.ecosia.org/search?q={query}"),
    ("kagi", "https://kagi.com/search?q={query}"),
    ("startpage", "https://www.startpage.com/do/search?q={query}"),
];

impl SearchEngine {
    /// The engines of a name, in the order of [`SEARCH_ENGINES`].
    const NAMED: [Self; 6] = [
        Self::Google,
        Self::DuckDuckGo,
        Self::Bing,
        Self::Ecosia,
        Self::Kagi,
        Self::Startpage,
    ];

    /// The URL that searches for `text`, its characters but letters,
    /// digits and `-._~` escaped, as a URL's query takes them.
    pub fn url(&self, text: &str) -> String {
        let template = match self {
            Self::Url(url) => url.as_str(),
            named => Self::NAMED
                .iter()
                .position(|engine| engine == named)
                .map_or(SEARCH_ENGINES[0].1, |at| SEARCH_ENGINES[at].1),
        };
        let mut query = String::new();
        for byte in text.bytes() {
            if byte.is_ascii_alphanumeric() || b"-._~".contains(&byte) {
                query.push(char::from(byte));
            } else {
                query.push_str(&format!("%{byte:02X}"));
            }
        }
        template.replace("{query}", &query)
    }
}

impl From<SearchEngine> for String {
    fn from(engine: SearchEngine) -> Self {
        match engine {
            SearchEngine::Url(url) => url,
            named => SearchEngine::NAMED
                .iter()
                .position(|engine| *engine == named)
                .map_or_else(String::new, |at| SEARCH_ENGINES[at].0.to_owned()),
        }
    }
}

impl TryFrom<String> for SearchEngine {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if let Some(at) = SEARCH_ENGINES.iter().position(|(name, _)| *name == text) {
            return Ok(Self::NAMED[at].clone());
        }
        let web = text.starts_with("https://") || text.starts_with("http://");
        if web && text.contains("{query}") {
            return Ok(Self::Url(text));
        }
        let names: Vec<String> = SEARCH_ENGINES
            .iter()
            .map(|(name, _)| format!("`\"{name}\"`"))
            .collect();
        Err(format!(
            "`{text}` is no search engine: {}, or a URL from `https://` or `http://` that holds `{{query}}`",
            names.join(", ")
        ))
    }
}

/// What opening a URL does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OpenUrl {
    /// It asks the user first, showing the URL.
    #[default]
    Ask,
    /// It opens.
    Open,
}

/// What opening a file does; a file that would run, rather than open,
/// shows in the file manager.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OpenFile {
    /// It asks the user first, showing the path, whether to open the file
    /// or show it in the file manager.
    #[default]
    Ask,
    /// It opens in its application.
    Open,
    /// It shows in the file manager, selected.
    Reveal,
}

/// Whether a program can read the clipboard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ClipboardRead {
    /// Never: a read gets no answer, as a program that runs elsewhere, over
    /// ssh, could read what the user copied.
    #[default]
    Never,
    /// Each read asks the user first.
    Ask,
}

/// The `[bell]` section: what a program's bell does, BEL, as the agents
/// that run in the terminal ring it when they wait for the user.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct BellConfig {
    /// Whether it plays the system's alert sound.
    pub sound: bool,
    /// Whether the window, when it has the focus, flashes.
    pub flash: bool,
    /// Whether the Dock's icon bounces once, for a window without the
    /// focus, while Lokyr is not the active application.
    pub bounce: bool,
    /// Whether a window without the focus shows 🔔 before its title, until
    /// it takes the focus.
    pub mark_title: bool,
}

impl Default for BellConfig {
    fn default() -> Self {
        Self {
            sound: false,
            flash: true,
            bounce: true,
            mark_title: true,
        }
    }
}

/// The `[notifications]` section: the notifications that the app shows of
/// its own, as the system's, while a window has no focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct NotificationsConfig {
    /// How long a command that the shell marks runs, at least, for a
    /// notification as it ends.
    pub long_command: LongCommand,
}

/// How long a command runs, at least, in seconds, for a notification as it
/// ends, from 1 to a day; 0 for none.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "u32", into = "u32")]
pub struct LongCommand(u32);

impl LongCommand {
    /// The most seconds, a day's.
    pub const MAX: u32 = 86_400;

    /// How long a command runs, at least, for a notification; `None` for
    /// none.
    pub fn duration(self) -> Option<Duration> {
        (self.0 > 0).then(|| Duration::from_secs(u64::from(self.0)))
    }
}

impl Default for LongCommand {
    fn default() -> Self {
        Self(10)
    }
}

impl From<LongCommand> for u32 {
    fn from(seconds: LongCommand) -> Self {
        seconds.0
    }
}

impl TryFrom<u32> for LongCommand {
    type Error = String;

    fn try_from(seconds: u32) -> Result<Self, Self::Error> {
        if seconds <= Self::MAX {
            Ok(Self(seconds))
        } else {
            Err(format!(
                "a long command's time, in seconds, is from 0 to {}, not {seconds}",
                Self::MAX
            ))
        }
    }
}

/// The `[agents]` section: the AI agents that run in the panes, by their
/// programs' names, which their tabs mark of their states, and what the
/// app tells of them.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct AgentsConfig {
    /// The names of the agents' programs, as the foreground's processes
    /// go by them.
    pub programs: Vec<String>,
    /// How long after its last sign of work an agent is done.
    pub done_after: DoneAfter,
    /// Whether an agent that waits for the user, or is done, tells it in a
    /// notification while its window has no focus.
    pub notify: bool,
    /// Whether the Dock's icon counts the agents that wait for the user.
    pub dock_badge: bool,
}

impl AgentsConfig {
    /// The agents' programs that Lokyr knows by default.
    pub const PROGRAMS: [&str; 12] = [
        "claude",
        "codex",
        "gemini",
        "opencode",
        "aider",
        "cursor-agent",
        "copilot",
        "amp",
        "goose",
        "qwen",
        "crush",
        "droid",
    ];

    /// The agent's program among `names`, those that the foreground's
    /// processes go by, the first that the list holds.
    pub fn agent_of<'n>(&self, names: &'n [String]) -> Option<&'n str> {
        names
            .iter()
            .map(String::as_str)
            .find(|name| self.programs.iter().any(|program| program == name))
    }
}

impl Default for AgentsConfig {
    fn default() -> Self {
        Self {
            programs: Self::PROGRAMS.map(str::to_owned).to_vec(),
            done_after: DoneAfter::default(),
            notify: true,
            dock_badge: true,
        }
    }
}

/// The `[sessions]` section: the folders that the sessions' switcher lists,
/// beside the sessions open and the recent folders, each starting a
/// session there.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct SessionsConfig {
    /// The folders, each a path from `/` or `~`, or of a last part `*`, the
    /// folders in it.
    pub folders: Vec<String>,
}

/// How long after its last sign of work an agent is done, in seconds, from
/// half a second to a minute.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct DoneAfter(f32);

impl DoneAfter {
    /// The least, in seconds.
    pub const MIN: f32 = 0.5;
    /// The most, in seconds.
    pub const MAX: f32 = 60.0;

    /// The time.
    pub fn duration(self) -> Duration {
        Duration::from_secs_f32(self.0)
    }
}

impl Default for DoneAfter {
    fn default() -> Self {
        Self(3.0)
    }
}

impl From<DoneAfter> for f64 {
    fn from(value: DoneAfter) -> Self {
        as_written(value.0)
    }
}

impl TryFrom<f64> for DoneAfter {
    type Error = String;

    fn try_from(seconds: f64) -> Result<Self, Self::Error> {
        if (f64::from(Self::MIN)..=f64::from(Self::MAX)).contains(&seconds) {
            // Within the range, the value fits an `f32`.
            Ok(Self(seconds as f32))
        } else {
            Err(format!(
                "an agent's time before it is done, in seconds, is from {} to {}, not {seconds}",
                Self::MIN,
                Self::MAX
            ))
        }
    }
}

/// The `[theme]` section: the themes of the light and the dark appearance,
/// by their names, a file's of the themes' folder or a built-in one's, and
/// the least contrast of the terminal's text to its background.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct ThemeConfig {
    /// The light appearance's theme.
    pub light: String,
    /// The dark appearance's theme.
    pub dark: String,
    /// The least contrast ratio of the terminal's text to its background.
    pub minimum_contrast: Contrast,
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            light: crate::themes::LIGHT.to_owned(),
            dark: crate::themes::DARK.to_owned(),
            minimum_contrast: Contrast::default(),
        }
    }
}

/// A contrast ratio, as WCAG 2 defines it, from 1, none, to 21, black on
/// white.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Contrast(f32);

impl Contrast {
    /// The ratio.
    pub fn value(self) -> f32 {
        self.0
    }
}

impl Default for Contrast {
    fn default() -> Self {
        Self(1.0)
    }
}

impl From<Contrast> for f64 {
    fn from(value: Contrast) -> Self {
        as_written(value.0)
    }
}

impl TryFrom<f64> for Contrast {
    type Error = String;

    fn try_from(ratio: f64) -> Result<Self, Self::Error> {
        if (1.0..=21.0).contains(&ratio) {
            // Within the range, the value fits an `f32`.
            Ok(Self(ratio as f32))
        } else {
            Err(format!("a contrast ratio is from 1 to 21, not {ratio}"))
        }
    }
}

/// The `[slots]` section: the plugin whose view fills each slot of one
/// plugin's, by its name, as `lokyr/tabs`; without one, or of a plugin that
/// does not fill it, the first of those that fill it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct SlotsConfig {
    /// The tab bar's.
    pub tab_bar: Option<String>,
    /// The panes' headers'.
    pub pane_header: Option<String>,
}

/// The `[updates]` section: the app's own updates, where it can update
/// itself, as its bundle holds an updater on the Mac.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct UpdatesConfig {
    /// Whether the app checks for a newer version now and then, a day
    /// apart at least; the menu's item checks whatever it says.
    pub check: bool,
}

impl Default for UpdatesConfig {
    fn default() -> Self {
        Self { check: true }
    }
}

/// The `[debug]` section: what Lokyr shows of its own work.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct DebugConfig {
    /// Whether a panel of the performance shows over each window.
    pub performance_overlay: bool,
    /// The window's corner that the panel takes.
    pub performance_corner: Corner,
}

/// A corner of a window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Corner {
    /// The top right one, under the titlebar.
    #[default]
    TopRight,
    /// The top left one, under the titlebar.
    TopLeft,
    /// The bottom right one.
    BottomRight,
    /// The bottom left one.
    BottomLeft,
}

/// Which Option keys act as Meta.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum OptionAsMeta {
    /// Neither, as Option types `@ # [ ] { } ~` on many layouts, the
    /// Italian one among them.
    #[default]
    None,
    /// The left one.
    Left,
    /// The right one.
    Right,
    /// Both.
    Both,
}

impl OptionAsMeta {
    /// Whether the left Option, and the right one, act as Meta.
    pub fn sides(self) -> (bool, bool) {
        match self {
            Self::None => (false, false),
            Self::Left => (true, false),
            Self::Right => (false, true),
            Self::Both => (true, true),
        }
    }
}

/// The `[window]` section: what a window does, the directory that its shell
/// starts in, the room around its grid, how much of what is behind it shows
/// through, and its titlebar.
#[derive(Clone, Debug, PartialEq, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct WindowConfig {
    /// A new window's columns.
    pub columns: Cells,
    /// A new window's rows.
    pub rows: Cells,
    /// Whether the first window, as the app starts, opens where the last
    /// window that the user moved or resized was, of its size.
    pub remember_frame: bool,
    /// What a window does when its program ends.
    pub close_on_exit: CloseOnExit,
    /// The directory that the first window's shell starts in, as the app
    /// starts.
    pub start_directory: StartDirectory,
    /// The directory that a new window's shell starts in.
    pub new_directory: NewDirectory,
    /// The room between the grid and the window's left and right edges.
    pub padding_x: Padding,
    /// The room between the grid and the window's top and bottom edges.
    pub padding_y: Padding,
    /// Whether each pane shows a gutter at the left of its cells, of the
    /// marks of its commands' ends and the plugins' marks, in its padding,
    /// which it widens as far as it needs.
    pub gutter: bool,
    /// When each pane shows its scroll bar, over its right edge.
    pub scrollbar: Scrollbar,
    /// Whether a trackpad, a mouse's wheel and the scroll bar scroll the
    /// panes by pixels, rather than by whole rows.
    pub smooth_scroll: bool,
    /// Whether the panes animate as they come and go, and the chrome's
    /// views slide and fade: `false`, as the system's reduced motion, ends
    /// every animation at once.
    pub animations: bool,
    /// The opacity of the default background.
    pub background_opacity: Opacity,
    /// The blur of what shows through the default background.
    pub background_blur: Blur,
    /// The file of the image that shows over the window's background,
    /// under the cells; none by default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub background_image: Option<ImagePath>,
    /// How the image fits the window.
    pub background_image_fit: ImageFit,
    /// How much of the image shows over the background.
    pub background_image_opacity: ImageOpacity,
    /// Whether the title ends with the grid's size, as `100×33`.
    pub title_size: bool,
    /// Whether the titlebar shows the keys that bring the window forward,
    /// as `⌥⌘1`, at its right.
    pub title_shortcut: bool,
    /// Whether the titlebar stays opaque over a translucent window, in the
    /// default background's color.
    pub opaque_titlebar: bool,
}

impl Default for WindowConfig {
    fn default() -> Self {
        Self {
            columns: Cells(100),
            rows: Cells(30),
            remember_frame: true,
            close_on_exit: CloseOnExit::default(),
            start_directory: StartDirectory::default(),
            new_directory: NewDirectory::default(),
            padding_x: Padding::default(),
            padding_y: Padding::default(),
            gutter: true,
            scrollbar: Scrollbar::default(),
            smooth_scroll: false,
            animations: true,
            background_opacity: Opacity::default(),
            background_blur: Blur::default(),
            background_image: None,
            background_image_fit: ImageFit::default(),
            background_image_opacity: ImageOpacity::default(),
            title_size: true,
            title_shortcut: true,
            opaque_titlebar: false,
        }
    }
}

/// The opacity of the window's default background, from 0, clear, to 1,
/// opaque: what is behind the window shows through. The cells whose
/// background a program colors stay opaque, as does the text.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Opacity(f32);

impl From<Opacity> for f64 {
    fn from(value: Opacity) -> Self {
        as_written(value.0)
    }
}

impl Opacity {
    /// The opacity, from 0 to 1.
    pub fn value(self) -> f32 {
        self.0
    }

    /// Whether the background lets what is behind it show.
    pub fn is_translucent(self) -> bool {
        self.0 < 1.0
    }
}

impl Default for Opacity {
    fn default() -> Self {
        Self(1.0)
    }
}

impl TryFrom<f64> for Opacity {
    type Error = String;

    fn try_from(opacity: f64) -> Result<Self, Self::Error> {
        if (0.0..=1.0).contains(&opacity) {
            // Within the range, the value fits an `f32`.
            Ok(Self(opacity as f32))
        } else {
            Err(format!(
                "the window's background opacity is from 0 to 1, not {opacity}"
            ))
        }
    }
}

/// The path of an image's file, as the config writes it, from `/` or from
/// `~`.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub struct ImagePath(String);

impl ImagePath {
    /// The path as the config writes it.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The path of the file, of the home directory `home`; `None` from `~`
    /// without one.
    pub fn file(&self, home: Option<&Path>) -> Option<PathBuf> {
        expanded(&self.0, home)
    }
}

impl From<ImagePath> for String {
    fn from(path: ImagePath) -> Self {
        path.0
    }
}

impl TryFrom<String> for ImagePath {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        if text.starts_with('/') || text.starts_with("~/") {
            Ok(Self(text))
        } else {
            Err(format!(
                "`{text}` is no image's file: a path from `/` or `~/`"
            ))
        }
    }
}

/// How the window's background image fits the window.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum ImageFit {
    /// As small as it covers the whole window, its sides or its top and
    /// bottom cut alike.
    #[default]
    Cover,
    /// As large as it shows whole, in the middle.
    Contain,
    /// Of its own size, again and again from the top left corner.
    Tile,
    /// Of its own size, once, in the middle.
    Center,
}

/// How much of the window's background image shows over the background's
/// color, from 0, none, to 1, the image alone.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct ImageOpacity(f32);

impl From<ImageOpacity> for f64 {
    fn from(value: ImageOpacity) -> Self {
        as_written(value.0)
    }
}

impl ImageOpacity {
    /// The opacity, from 0 to 1.
    pub fn value(self) -> f32 {
        self.0
    }
}

impl Default for ImageOpacity {
    fn default() -> Self {
        // Faint enough for the text of any theme to read over a photo.
        Self(0.3)
    }
}

impl TryFrom<f64> for ImageOpacity {
    type Error = String;

    fn try_from(opacity: f64) -> Result<Self, Self::Error> {
        if (0.0..=1.0).contains(&opacity) {
            // Within the range, the value fits an `f32`.
            Ok(Self(opacity as f32))
        } else {
            Err(format!(
                "the background image's opacity is from 0 to 1, not {opacity}"
            ))
        }
    }
}

/// A count of a new window's cells, its columns or its rows, from 1 to
/// [`Cells::MAX`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "i64", into = "i64")]
pub struct Cells(u16);

impl From<Cells> for i64 {
    fn from(value: Cells) -> Self {
        value.0.into()
    }
}

impl Cells {
    /// The most.
    pub const MAX: u16 = 1000;

    /// The count.
    pub fn count(self) -> u16 {
        self.0
    }
}

impl TryFrom<i64> for Cells {
    type Error = String;

    fn try_from(count: i64) -> Result<Self, Self::Error> {
        u16::try_from(count)
            .ok()
            .filter(|count| (1..=Self::MAX).contains(count))
            .map(Self)
            .ok_or_else(|| {
                format!(
                    "a window's columns and rows are from 1 to {}, not {count}",
                    Self::MAX
                )
            })
    }
}

/// The radius of the blur of what shows through the window's background,
/// in points; 0 for none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Blur(f32);

impl From<Blur> for f64 {
    fn from(value: Blur) -> Self {
        as_written(value.0)
    }
}

impl Blur {
    /// The most.
    pub const MAX: f32 = 100.0;

    /// The radius in points.
    pub fn points(self) -> f32 {
        self.0
    }
}

impl TryFrom<f64> for Blur {
    type Error = String;

    fn try_from(points: f64) -> Result<Self, Self::Error> {
        if (0.0..=f64::from(Self::MAX)).contains(&points) {
            // Within the range, the value fits an `f32`.
            Ok(Self(points as f32))
        } else {
            Err(format!(
                "the window's background blur, in points, is from 0 to {}, not {points}",
                Self::MAX
            ))
        }
    }
}

/// The room between the grid and two edges of the window, each, in points,
/// so that it keeps its look on a Retina display. The pixels that the cells
/// leave over go to the right and the bottom, so that the grid stays where
/// it is as the window's size changes.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct Padding(f32);

impl From<Padding> for f64 {
    fn from(value: Padding) -> Self {
        as_written(value.0)
    }
}

impl Padding {
    /// The least.
    pub const MIN: f32 = 0.0;
    /// The most.
    pub const MAX: f32 = 100.0;

    /// The padding in points.
    pub fn points(self) -> f32 {
        self.0
    }

    /// The padding in whole pixels, on a display of `scale`.
    pub fn pixels(self, scale: f64) -> u32 {
        // A cast from a float saturates.
        (f64::from(self.0) * scale).round() as u32
    }
}

impl Default for Padding {
    fn default() -> Self {
        Self(4.0)
    }
}

impl TryFrom<f64> for Padding {
    type Error = String;

    fn try_from(points: f64) -> Result<Self, Self::Error> {
        if (f64::from(Self::MIN)..=f64::from(Self::MAX)).contains(&points) {
            // Within the range, the value fits an `f32`.
            Ok(Self(points as f32))
        } else {
            Err(format!(
                "the window's padding, in points, is from {} to {}, not {points}",
                Self::MIN,
                Self::MAX
            ))
        }
    }
}

/// The directory that the first window's shell starts in, as the app
/// starts.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum StartDirectory {
    /// The home directory.
    #[default]
    Home,
    /// The directory of the last window that closed, as the app keeps it.
    Last,
    /// A directory, as the file writes it, from `/` or from `~`.
    Path(String),
}

impl From<StartDirectory> for String {
    fn from(directory: StartDirectory) -> Self {
        match directory {
            StartDirectory::Home => "home".to_owned(),
            StartDirectory::Last => "last".to_owned(),
            StartDirectory::Path(path) => path,
        }
    }
}

impl TryFrom<String> for StartDirectory {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        match text.as_str() {
            "home" => Ok(Self::Home),
            "last" => Ok(Self::Last),
            _ if is_directory_path(&text) => Ok(Self::Path(text)),
            _ => Err(format!(
                "`{text}` is no start directory: `\"home\"`, `\"last\"`, or a path from `/` or `~`"
            )),
        }
    }
}

/// The directory that a new window's shell starts in.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(try_from = "String", into = "String")]
pub enum NewDirectory {
    /// The directory of the program in the window that has the focus.
    #[default]
    Inherit,
    /// The home directory.
    Home,
    /// A directory, as the file writes it, from `/` or from `~`.
    Path(String),
}

impl From<NewDirectory> for String {
    fn from(directory: NewDirectory) -> Self {
        match directory {
            NewDirectory::Inherit => "inherit".to_owned(),
            NewDirectory::Home => "home".to_owned(),
            NewDirectory::Path(path) => path,
        }
    }
}

impl TryFrom<String> for NewDirectory {
    type Error = String;

    fn try_from(text: String) -> Result<Self, Self::Error> {
        match text.as_str() {
            "inherit" => Ok(Self::Inherit),
            "home" => Ok(Self::Home),
            _ if is_directory_path(&text) => Ok(Self::Path(text)),
            _ => Err(format!(
                "`{text}` is no new directory: `\"inherit\"`, `\"home\"`, or a path from `/` or `~`"
            )),
        }
    }
}

/// Whether `text` is a path that a directory's key takes: from `/`, or
/// from `~`, the home directory.
fn is_directory_path(text: &str) -> bool {
    text.starts_with('/') || text == "~" || text.starts_with("~/")
}

/// The directory that `path`, of a directory's key, names: from `~`, of
/// `home`; `None` from `~` without a home directory.
pub fn expanded(path: &str, home: Option<&Path>) -> Option<PathBuf> {
    let Some(rest) = path.strip_prefix('~') else {
        return Some(PathBuf::from(path));
    };
    let (home, rest) = (home?, rest.trim_start_matches('/'));
    Some(if rest.is_empty() {
        home.to_owned()
    } else {
        home.join(rest)
    })
}

/// When a pane's scroll bar shows, over its right edge, of a view that has
/// a scrollback to move through: it never takes a column of the grid.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scrollbar {
    /// As the system shows its own: as the view scrolls and as the pointer
    /// comes over it, or always, as its settings say.
    #[default]
    System,
    /// Always.
    Always,
    /// Never.
    Never,
}

/// What a window does when its program ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum CloseOnExit {
    /// It closes when the program exits with 0, and otherwise keeps its
    /// screen, with a line that tells how the program ended, until a key
    /// closes it.
    #[default]
    Clean,
    /// It closes.
    Always,
    /// It keeps its screen, with the line, until a key closes it.
    Never,
}

/// The version of the file's format: [`VERSION`], the only one so far.
#[derive(Clone, Copy, Debug, Default, PartialEq, Deserialize, Serialize)]
#[serde(try_from = "i64", into = "i64")]
struct Version;

impl From<Version> for i64 {
    fn from(_: Version) -> Self {
        VERSION
    }
}

impl TryFrom<i64> for Version {
    type Error = String;

    fn try_from(version: i64) -> Result<Self, Self::Error> {
        if version == VERSION {
            Ok(Self)
        } else {
            Err(format!(
                "the config's version is {version}, and the app reads version {VERSION}"
            ))
        }
    }
}

impl Config {
    /// The defaults, every plugin off, whatever its manifest says: the
    /// app's own work alone, of none of the plugins' views nor frames.
    pub fn without_plugins() -> Self {
        Self {
            plugins: PluginsConfig::all_off(),
            ..Self::default()
        }
    }

    /// Reads the config file at `path`; the defaults when there is none.
    pub fn read(path: &Path) -> Result<Self, Error> {
        let bytes = match fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(error) => {
                return Err(Error {
                    path: path.to_owned(),
                    position: None,
                    message: format!("it cannot be read: {error}"),
                });
            }
        };
        let text = String::from_utf8(bytes).map_err(|error| {
            let valid = &error.as_bytes()[..error.utf8_error().valid_up_to()];
            let valid = std::str::from_utf8(valid).expect("the bytes before the error are valid");
            Error {
                path: path.to_owned(),
                position: Some(Position::at(valid, valid.len())),
                message: "the file is not UTF-8 text".to_owned(),
            }
        })?;
        Self::parse(&text, path)
    }

    /// Reads the text of a config file, which `path` names in its errors.
    pub fn parse(text: &str, path: &Path) -> Result<Self, Error> {
        let error = |span: Option<std::ops::Range<usize>>, message: &str| Error {
            path: path.to_owned(),
            position: span.map(|span| Position::at(text, span.start)),
            message: message.to_owned(),
        };
        let document = Document::parse(text).map_err(|e| error(e.span(), e.message()))?;
        check_keys(document.as_table()).map_err(|(span, message)| error(span, &message))?;
        let twice =
            check_bindings(document.as_table()).map_err(|(span, message)| error(span, &message))?;
        schema::check_lengths(document.as_table())
            .map_err(|(span, message)| error(span, &message))?;
        let plugins = PluginsConfig::read(document.as_table(), text, path)
            .map_err(|(span, message)| error(span, &message))?;
        let (triggers, triggers_told) = TriggersConfig::read(document.as_table(), text, path);
        let moved: Vec<(String, Error)> = MOVED
            .iter()
            .filter_map(|&(section, namespace)| {
                let key = document.as_table().key(section)?;
                let message = format!(
                    "`[{section}]` is now `[plugins.{namespace}]`, its plugin's section: move its keys there; here they are ignored"
                );
                Some((namespace.to_owned(), error(key.span(), &message)))
            })
            .collect();
        let mut config = Self::deserialize(toml_edit::de::Deserializer::from(document))
            .map_err(|e| error(e.span(), e.message()))?;
        config.plugins = plugins;
        config.triggers = triggers;
        config.triggers_told = triggers_told;
        config.moved = moved;
        // Of two entries of the same keys, the later of the file holds.
        for (span, message, earlier) in twice {
            config.keys.bindings.remove(&earlier);
            config.told.push(error(span, &message));
        }
        Ok(config)
    }
}

/// The config file's path: in `$XDG_CONFIG_HOME` when it is set, or else in
/// `~/.config`, on macOS too, in the build's identity's folder, `lokyr` of a
/// release and `lokyr-dev` of a development; `None` without a home
/// directory.
pub fn path() -> Option<PathBuf> {
    path_in(
        Identity::of_build(),
        std::env::var_os("XDG_CONFIG_HOME"),
        std::env::home_dir(),
    )
}

fn path_in(
    identity: Identity,
    config_home: Option<OsString>,
    home: Option<PathBuf>,
) -> Option<PathBuf> {
    // The XDG Base Directory Specification ignores a path that is not
    // absolute: https://specifications.freedesktop.org/basedir-spec/latest/
    let absolute = |path: &PathBuf| path.is_absolute();
    let base = config_home
        .map(PathBuf::from)
        .filter(absolute)
        .or_else(|| home.filter(absolute).map(|home| home.join(".config")))?;
    Some(base.join(identity.folder()).join(FILE))
}

/// Sets the key `key` of the section `[section]` of the config file at
/// `path` to the string `value`, keeping the rest of the file, its
/// comments too: in the file that a link points to, which stays a link, or
/// in a new file, with its directory, when there is none. A section that
/// the file lacks goes at its end, after its last comments, as those of a
/// file whose keys are all commented out. A file that does not read as a
/// config is left as it is, and its error returned.
pub fn set_string(path: &Path, section: &str, key: &str, value: &str) -> Result<(), Error> {
    set_string_hiding(path, section, (key, value), &[])
}

/// Sets the key of the section `[section]` of the config file at `path` to
/// its string, as [`set_string`] does, and comments out the section's keys
/// `hidden`, each where its line was, its comments above it kept, as `#
/// style = "Medium"`: a font family chosen in place of the config's
/// leaves the styles that it lacks so, for the user to take back.
pub fn set_string_hiding(
    path: &Path,
    section: &str,
    (key, value): (&str, &str),
    hidden: &[&str],
) -> Result<(), Error> {
    write_hiding(path, section, (key, Some(value)), hidden)
}

/// Takes the key `key` of the section `[section]` of the config file at
/// `path` away, back to its default, and comments out the section's keys
/// `hidden`, as [`set_string_hiding`] does: a font family taken back to the
/// default one leaves the styles that it lacks so.
pub fn unset_hiding(path: &Path, section: &str, key: &str, hidden: &[&str]) -> Result<(), Error> {
    write_hiding(path, section, (key, None), hidden)
}

/// Sets the key of the section `[section]` of the config file at `path` to
/// its string, or takes it away of none, and comments out the section's
/// keys `hidden`, as [`set_string_hiding`] tells.
fn write_hiding(
    path: &Path,
    section: &str,
    (key, value): (&str, Option<&str>),
    hidden: &[&str],
) -> Result<(), Error> {
    let failed = |path: &Path, message: String| Error {
        path: path.to_owned(),
        position: None,
        message,
    };
    let target = link_target(path);
    let text = match fs::read_to_string(&target) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            format!("config_version = {VERSION}\n")
        }
        Err(error) => return Err(failed(&target, format!("it cannot be read: {error}"))),
    };
    Config::parse(&text, &target)?;
    let mut document: DocumentMut = text
        .parse()
        .map_err(|error: toml_edit::TomlError| failed(&target, error.message().to_owned()))?;
    // The comments and the blank lines after the last section are the
    // document's, which a new section would come before.
    let after = (!document.contains_key(section))
        .then(|| document.trailing().as_str().map(str::to_owned))
        .flatten()
        .filter(|after| !after.is_empty());
    if let Some(after) = after {
        document.set_trailing("");
        let comments = after.trim_end();
        let mut table = toml_edit::Table::new();
        table.decor_mut().set_prefix(if comments.is_empty() {
            "\n".to_owned()
        } else {
            format!("{comments}\n\n")
        });
        document.insert(section, toml_edit::Item::Table(table));
    }
    let table = document
        .entry(section)
        .or_insert_with(toml_edit::table)
        .as_table_like_mut()
        .ok_or_else(|| failed(&target, format!("`{section}` is a section, not a value")))?;
    // Each key hidden, a comment of its line in its place: before the next
    // key, of the comments above it, or after the section.
    let mut after_section = String::new();
    for &name in hidden {
        let Some(shown) = table.get(name).and_then(toml_edit::Item::as_value) else {
            continue;
        };
        let mut shown = shown.clone();
        shown.decor_mut().clear();
        let above = table
            .key(name)
            .and_then(|key| key.leaf_decor().prefix())
            .and_then(toml_edit::RawString::as_str)
            .unwrap_or("")
            .to_owned();
        let line = format!("{above}# {name} = {shown}\n");
        let order: Vec<String> = table.iter().map(|(name, _)| name.to_owned()).collect();
        let next = order
            .iter()
            .position(|other| other == name)
            .and_then(|at| order.get(at + 1))
            .cloned();
        table.remove(name);
        match next.and_then(|next| table.key_mut(&next)) {
            Some(mut next) => {
                let before = next
                    .leaf_decor()
                    .prefix()
                    .and_then(toml_edit::RawString::as_str)
                    .unwrap_or("")
                    .to_owned();
                next.leaf_decor_mut().set_prefix(format!("{line}{before}"));
            }
            None => after_section.push_str(&line),
        }
    }
    // A key that the file has keeps its comments, those above its line,
    // which are the key's, and the one after its value, which is the
    // value's.
    match (table.get_mut(key), value) {
        (Some(toml_edit::Item::Value(old)), Some(value)) => {
            let decor = old.decor().clone();
            *old = toml_edit::Value::from(value);
            *old.decor_mut() = decor;
        }
        (_, Some(value)) => {
            table.insert(key, toml_edit::value(value));
        }
        (_, None) => {
            table.remove(key);
        }
    }
    if !after_section.is_empty() {
        hide_after(&mut document, section, &after_section);
    }
    // The file as it would be, which the parser takes or refuses whole, as
    // of a value past its bound: a refused one is not written.
    let written = document.to_string();
    Config::parse(&written, &target)?;
    write_whole(&target, &written)
        .map_err(|error| failed(&target, format!("it cannot be written: {error}")))
}

/// Turns the plugin of `namespace`, which runs of no key if `default`, on
/// or off in the config file at `path`, keeping the rest of the file, its
/// comments too, as [`set_string`] does: other than its default, its
/// section's key `[plugins.<namespace>] enabled`, `false` or `true`, a
/// section that the file lacks going at its end, after its last comments;
/// its default, that key taken away, and the section with it if nothing
/// else is left of it, no key nor comment of its own, so that no section
/// stays of a plugin removed since; a file of no such section is left as
/// it is.
pub fn set_plugin_enabled(
    path: &Path,
    namespace: &str,
    enabled: bool,
    default: bool,
) -> Result<(), Error> {
    let value = (enabled != default).then(|| toml_edit::Value::from(enabled));
    set_value(path, &["plugins", namespace], "enabled", value)
}

/// Sets the key `key` of the section at `section` of the config file at
/// `path`, `["font"]` of the app's `[font]` or `["plugins", "tabs"]` of
/// `[plugins.tabs]`, or of the file's root of none, as the triggers' table
/// is, to `value`, keeping the rest of the file, its comments too, as
/// [`set_string`] does: a value in place of the key's own keeps the
/// comment after it; a section that the file lacks goes at its end, after
/// its last comments, or after the last of its siblings where they come
/// earlier, the comments staying at the end. Of no value, the key goes, its
/// default in force: the comments above it stay, on the next key or after
/// the section's header, and the section goes if nothing else is left of
/// it, no key nor comment of its own; a file of no such key is left as it
/// is. The file as it would be is read first, and a value that the parser
/// refuses, past its bound or not one of its key's values, is not written;
/// nor is anything over a file that does not read.
pub fn set_value(
    path: &Path,
    section: &[&str],
    key: &str,
    value: Option<toml_edit::Value>,
) -> Result<(), Error> {
    let failed = |path: &Path, message: String| Error {
        path: path.to_owned(),
        position: None,
        message,
    };
    let target = link_target(path);
    let Some((leaf, parents)) = section.split_last() else {
        return set_root_value(&target, key, value);
    };
    let first = &section[0];
    let text = match fs::read_to_string(&target) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            format!("config_version = {VERSION}\n")
        }
        Err(error) => return Err(failed(&target, format!("it cannot be read: {error}"))),
    };
    Config::parse(&text, &target)?;
    let mut document: DocumentMut = text
        .parse()
        .map_err(|error: toml_edit::TomlError| failed(&target, error.message().to_owned()))?;
    let named = section.join(".");
    let not_a_section = |name: &str| failed(&target, format!("`{name}` is a section, not a value"));
    let held = {
        let mut item = document.get(first);
        for name in &section[1..] {
            item = item.and_then(|item| item.get(name));
        }
        item.is_some()
    };
    let Some(value) = value else {
        if !held {
            return Ok(());
        }
        let parent = table_like_at(&mut document, parents).ok_or_else(|| not_a_section(&named))?;
        // The comments before the section's header are its own.
        let commented = parent
            .get(leaf)
            .and_then(toml_edit::Item::as_table)
            .and_then(|table| table.decor().prefix())
            .and_then(toml_edit::RawString::as_str)
            .is_some_and(|prefix| prefix.contains('#'));
        let table = parent
            .get_mut(leaf)
            .and_then(toml_edit::Item::as_table_like_mut)
            .ok_or_else(|| not_a_section(&named))?;
        // The comments above the key stay, on the next key, or after the
        // section's header, which then stays.
        let next = {
            let order: Vec<String> = table.iter().map(|(name, _)| name.to_owned()).collect();
            order
                .iter()
                .position(|name| name == key)
                .and_then(|at| order.get(at + 1))
                .cloned()
        };
        let above = table
            .key(key)
            .and_then(|key| key.leaf_decor().prefix())
            .and_then(toml_edit::RawString::as_str)
            .filter(|above| above.contains('#'))
            .map(str::to_owned);
        if table.remove(key).is_none() {
            return Ok(());
        }
        let mut kept_after = None;
        if let Some(above) = above {
            match next.and_then(|next| table.key_mut(&next)) {
                Some(mut next) => {
                    let before = next
                        .leaf_decor()
                        .prefix()
                        .and_then(toml_edit::RawString::as_str)
                        .unwrap_or("")
                        .to_owned();
                    next.leaf_decor_mut().set_prefix(format!("{above}{before}"));
                }
                None => kept_after = Some(above),
            }
        }
        let empty = table.is_empty();
        // The section goes of nothing else: no key, no comment above its
        // header, none of the removed key's, and none after it that is its
        // own, before the next section's own comments.
        let position = parent
            .get(leaf)
            .and_then(toml_edit::Item::as_table)
            .and_then(toml_edit::Table::position);
        let followed = position.is_some_and(|at| own_comments_after(&document, at));
        let parent = table_like_at(&mut document, parents).ok_or_else(|| not_a_section(&named))?;
        if empty && !commented && kept_after.is_none() && !followed {
            parent.remove(leaf);
        } else if let (Some(kept), Some(at)) = (kept_after, position) {
            put_after_header(&mut document, at, &kept);
        }
        let written = document.to_string();
        Config::parse(&written, &target)?;
        return write_whole(&target, &written)
            .map_err(|error| failed(&target, format!("it cannot be written: {error}")));
    };
    // The comments and the blank lines after the last section are the
    // document's, which a new section comes before, where it comes last:
    // a new section of the app's always does, a plugin's where the plugins'
    // sections come last, as it goes after the last of them.
    let last = parents.is_empty() || plugins_come_last(&document);
    let after = (!held && last)
        .then(|| document.trailing().as_str().map(str::to_owned))
        .flatten()
        .filter(|after| !after.is_empty());
    // The section's parents, of no header of their own, as `[plugins]`.
    let mut table: &mut dyn toml_edit::TableLike = document.as_table_mut();
    for name in parents {
        table = table
            .entry(name)
            .or_insert_with(|| {
                let mut table = toml_edit::Table::new();
                table.set_implicit(true);
                toml_edit::Item::Table(table)
            })
            .as_table_like_mut()
            .ok_or_else(|| not_a_section(name))?;
    }
    if !held {
        let mut new = toml_edit::Table::new();
        if let Some(after) = &after {
            let comments = after.trim_end();
            new.decor_mut().set_prefix(if comments.is_empty() {
                "\n".to_owned()
            } else {
                format!("{comments}\n\n")
            });
        }
        table.insert(leaf, toml_edit::Item::Table(new));
    }
    let table = table
        .get_mut(leaf)
        .and_then(toml_edit::Item::as_table_like_mut)
        .ok_or_else(|| not_a_section(&named))?;
    match (table.get_mut(key), entries_of(&value)) {
        // A table of entries written inline stays inline, merged as a
        // table of tables is.
        (Some(toml_edit::Item::Value(toml_edit::Value::InlineTable(old))), Some(entries)) => {
            merge_entries(old, entries, EntryForm::Inline, &[]);
        }
        (Some(toml_edit::Item::Value(old)), _) => {
            let decor = old.decor().clone();
            *old = value;
            *old.decor_mut() = decor;
        }
        // A table of entries, each a table of its fields, as the hints'
        // patterns: each entry a table of its own, of its header, as a
        // file writes them, those there changed in place.
        (Some(toml_edit::Item::Table(old)), Some(entries)) => {
            merge_entries(old, entries, EntryForm::Header, &[]);
        }
        (None, Some(entries)) if !entries.is_empty() => {
            let mut new = toml_edit::Table::new();
            new.set_implicit(true);
            merge_entries(&mut new, entries, EntryForm::Header, &[]);
            table.insert(key, toml_edit::Item::Table(new));
        }
        _ => {
            table.insert(key, toml_edit::Item::Value(value));
        }
    }
    if after.is_some() {
        document.set_trailing("");
    }
    let written = document.to_string();
    Config::parse(&written, &target)?;
    write_whole(&target, &written)
        .map_err(|error| failed(&target, format!("it cannot be written: {error}")))
}

/// Sets the key `key` of the root of the config file at `target`, the file
/// that a link points to, to `value`, a table of entries written as a table
/// of each, its header of its name, as `[triggers.errors]`, those there
/// changed in place, their comments kept; of none, the key goes, and its
/// tables.
fn set_root_value(target: &Path, key: &str, value: Option<toml_edit::Value>) -> Result<(), Error> {
    let failed = |message: String| Error {
        path: target.to_owned(),
        position: None,
        message,
    };
    let text = match fs::read_to_string(target) {
        Ok(text) => text,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            format!("config_version = {VERSION}\n")
        }
        Err(error) => return Err(failed(format!("it cannot be read: {error}"))),
    };
    let read = Config::parse(&text, target)?;
    let mut document: DocumentMut = text
        .parse()
        .map_err(|error: toml_edit::TomlError| failed(error.message().to_owned()))?;
    // The triggers that the file holds and the config refused, as a typo
    // or a pattern that does not read, which the settings never showed:
    // a write keeps them as they are, of their comments.
    let refused: Vec<String> = match (
        key,
        document.get(key).and_then(toml_edit::Item::as_table_like),
    ) {
        (schema::TRIGGERS, Some(table)) => table
            .iter()
            .map(|(name, _)| name.to_owned())
            .filter(|name| read.triggers.iter().all(|(known, _)| known != name))
            .collect(),
        _ => Vec::new(),
    };
    // A field at its default, which the file's entry lacks, stays out of
    // it, as the settings give every field of each entry.
    let value = value.map(|value| match (value, document.get(key)) {
        (toml_edit::Value::InlineTable(mut entries), Some(own)) => {
            for (name, fields) in entries.iter_mut() {
                let own = own.get(name.get()).and_then(toml_edit::Item::as_table_like);
                if let Some(fields) = fields.as_inline_table_mut() {
                    fields.retain(|field, value| {
                        own.is_some_and(|own| own.contains_key(field))
                            || !schema::is_entry_default(key, field, value)
                    });
                }
            }
            toml_edit::Value::InlineTable(entries)
        }
        (toml_edit::Value::InlineTable(mut entries), None) => {
            for (_, fields) in entries.iter_mut() {
                if let Some(fields) = fields.as_inline_table_mut() {
                    fields.retain(|field, value| !schema::is_entry_default(key, field, value));
                }
            }
            toml_edit::Value::InlineTable(entries)
        }
        (value, _) => value,
    });
    // None of the triggers that the settings show, the refused ones kept.
    let value = match value {
        None if !refused.is_empty() => {
            Some(toml_edit::Value::InlineTable(toml_edit::InlineTable::new()))
        }
        value => value,
    };
    match value.as_ref().and_then(entries_of) {
        None if value.is_none() => {
            if document.remove(key).is_none() {
                return Ok(());
            }
        }
        None => {
            document.insert(
                key,
                toml_edit::Item::Value(value.unwrap_or_else(|| false.into())),
            );
        }
        Some(entries) => match document.get_mut(key) {
            Some(toml_edit::Item::Table(old)) => {
                merge_entries(old, entries, EntryForm::Header, &refused);
            }
            // A table that the file writes inline, `triggers = { … }`, of
            // its form and its refused entries.
            Some(toml_edit::Item::Value(toml_edit::Value::InlineTable(old))) => {
                merge_entries(old, entries, EntryForm::Inline, &refused);
            }
            _ => {
                let mut new = toml_edit::Table::new();
                new.set_implicit(true);
                merge_entries(&mut new, entries, EntryForm::Header, &[]);
                // The comments and the blank lines after the last section
                // stay the document's, after the new tables.
                document.insert(key, toml_edit::Item::Table(new));
            }
        },
    }
    let written = document.to_string();
    Config::parse(&written, target)?;
    write_whole(target, &written).map_err(|error| failed(format!("it cannot be written: {error}")))
}

/// The entries of `value`, a table whose every value is a table, as the
/// hints' patterns; none of another value.
fn entries_of(value: &toml_edit::Value) -> Option<&toml_edit::InlineTable> {
    let table = value.as_inline_table()?;
    table
        .iter()
        .all(|(_, entry)| entry.is_inline_table())
        .then_some(table)
}

/// The form of an entry of a table of entries, as a file writes it: a
/// table of its own header, a table of dotted keys, or an inline table.
#[derive(Clone, Copy)]
enum EntryForm {
    Header,
    Dotted,
    Inline,
}

/// Makes `table`'s entries `entries`, each a table of its fields: an entry
/// that `entries` lacks goes, with its comments, but those of `kept`,
/// which stay as they are; one there keeps its place, its comments and
/// those of its fields, inline or not, its fields made `entries`' own; a
/// new one goes after the others, in the form of the last of them, or
/// `form` of none; a single one gone and a single one new, a rename, the
/// entry renamed at its place, of its comments.
fn merge_entries(
    table: &mut dyn toml_edit::TableLike,
    entries: &toml_edit::InlineTable,
    form: EntryForm,
    kept: &[String],
) {
    let form = table.iter().last().map_or(form, |(_, item)| match item {
        toml_edit::Item::Table(own) if own.is_dotted() => EntryForm::Dotted,
        toml_edit::Item::Table(_) => EntryForm::Header,
        _ => EntryForm::Inline,
    });
    let gone: Vec<String> = table
        .iter()
        .map(|(name, _)| name.to_owned())
        .filter(|name| !entries.contains_key(name) && !kept.contains(name))
        .collect();
    let new: Vec<&str> = entries
        .iter()
        .map(|(name, _)| name)
        .filter(|name| !table.contains_key(name))
        .collect();
    if let ([old], [new]) = (gone.as_slice(), new.as_slice()) {
        rename_in_place(table, old, new);
    } else {
        for name in &gone {
            table.remove(name);
        }
    }
    for (name, fields) in entries {
        let Some(fields) = fields.as_inline_table() else {
            continue;
        };
        match table.get_mut(name) {
            Some(toml_edit::Item::Table(own)) => merge_fields(own, fields),
            Some(toml_edit::Item::Value(toml_edit::Value::InlineTable(own))) => {
                merge_fields(own, fields);
            }
            _ => {
                let item = match form {
                    EntryForm::Inline => {
                        let mut own = toml_edit::InlineTable::new();
                        merge_fields(&mut own, fields);
                        toml_edit::Item::Value(own.into())
                    }
                    EntryForm::Header | EntryForm::Dotted => {
                        let mut own = toml_edit::Table::new();
                        own.set_dotted(matches!(form, EntryForm::Dotted));
                        merge_fields(&mut own, fields);
                        toml_edit::Item::Table(own)
                    }
                };
                table.insert(name, item);
            }
        }
    }
}

/// Renames the entry `old` of `table` `new`, at its place among the
/// others, its key's comments and its value as they were.
fn rename_in_place(table: &mut dyn toml_edit::TableLike, old: &str, new: &str) {
    let names: Vec<String> = table.iter().map(|(name, _)| name.to_owned()).collect();
    let mut kept = Vec::new();
    for name in &names {
        let key = table.key(name).cloned();
        if let (Some(key), Some(item)) = (key, table.remove(name)) {
            kept.push((key, item));
        }
    }
    for (key, item) in kept {
        let key = if key.get() == old {
            toml_edit::Key::new(new)
                .with_leaf_decor(key.leaf_decor().clone())
                .with_dotted_decor(key.dotted_decor().clone())
        } else {
            key
        };
        if let toml_edit::Entry::Vacant(entry) = table.entry_format(&key) {
            entry.insert(item);
        }
    }
}

/// Makes the fields of `table` `fields`: those that `fields` lacks go, and
/// each of `fields` takes its value, keeping its comments where it was
/// there.
fn merge_fields(table: &mut dyn toml_edit::TableLike, fields: &toml_edit::InlineTable) {
    let gone: Vec<String> = table
        .iter()
        .map(|(name, _)| name.to_owned())
        .filter(|name| !fields.contains_key(name))
        .collect();
    for name in gone {
        table.remove(&name);
    }
    for (name, value) in fields {
        match table.get_mut(name) {
            // The same value keeps its text too, as a string of single
            // quotes.
            Some(toml_edit::Item::Value(old)) if same_value(old, value) => {}
            Some(toml_edit::Item::Value(old)) => {
                let decor = old.decor().clone();
                *old = value.clone();
                *old.decor_mut() = decor;
            }
            _ => {
                let mut value = value.clone();
                value.decor_mut().clear();
                table.insert(name, toml_edit::Item::Value(value));
            }
        }
    }
}

/// Whether `a` and `b` are the same value, whatever their texts write.
fn same_value(a: &toml_edit::Value, b: &toml_edit::Value) -> bool {
    let bare = |value: &toml_edit::Value| {
        let mut value = value.clone();
        value.decor_mut().clear();
        value.to_string()
    };
    match (a, b) {
        (toml_edit::Value::String(a), toml_edit::Value::String(b)) => a.value() == b.value(),
        (toml_edit::Value::Integer(a), toml_edit::Value::Integer(b)) => a.value() == b.value(),
        (toml_edit::Value::Float(a), toml_edit::Value::Float(b)) => a.value() == b.value(),
        (toml_edit::Value::Boolean(a), toml_edit::Value::Boolean(b)) => a.value() == b.value(),
        _ => bare(a) == bare(b),
    }
}

/// The table of `document` at `path`, its root of none, to change, inline
/// or not.
fn table_like_at<'d>(
    document: &'d mut DocumentMut,
    path: &[&str],
) -> Option<&'d mut dyn toml_edit::TableLike> {
    let mut table: &mut dyn toml_edit::TableLike = document.as_table_mut();
    for name in path {
        table = table.get_mut(name)?.as_table_like_mut()?;
    }
    Some(table)
}

/// The tables of `document` that its text writes, each of its path and
/// its place, in their order, as `toml_edit` writes them.
fn tables_of(document: &DocumentMut) -> Vec<(Vec<String>, Option<isize>)> {
    fn visit(
        table: &toml_edit::Table,
        path: &mut Vec<String>,
        found: &mut Vec<(Vec<String>, Option<isize>)>,
    ) {
        if !table.is_dotted() && !path.is_empty() {
            found.push((path.clone(), table.position()));
        }
        for (key, item) in table {
            if let toml_edit::Item::Table(inner) = item {
                path.push(key.to_owned());
                visit(inner, path, found);
                path.pop();
            }
        }
    }
    let mut found = Vec::new();
    visit(document.as_table(), &mut Vec::new(), &mut found);
    found
}

/// Whether a new section of `[plugins]` comes last in `document`'s text:
/// no plugins' section there, or none after the last of them.
fn plugins_come_last(document: &DocumentMut) -> bool {
    let tables = tables_of(document);
    let last = tables.iter().filter_map(|(_, at)| *at).max();
    let plugins = tables
        .iter()
        .filter(|(path, _)| path.first().is_some_and(|first| first == "plugins"))
        .filter_map(|(_, at)| *at)
        .max();
    plugins.is_none_or(|plugins| Some(plugins) == last)
}

/// The table of `document` at `path`, to change.
fn table_at<'d>(
    document: &'d mut DocumentMut,
    path: &[String],
) -> Option<&'d mut toml_edit::Table> {
    let mut table = document.as_table_mut();
    for key in path {
        table = table.get_mut(key)?.as_table_mut()?;
    }
    Some(table)
}

/// The path of the section that comes right after the one at `at` in
/// `document`'s text, if one does.
fn next_section(document: &DocumentMut, at: isize) -> Option<Vec<String>> {
    tables_of(document)
        .into_iter()
        .filter_map(|(path, position)| Some((position?, path)))
        .filter(|(position, _)| *position > at)
        .min()
        .map(|(_, path)| path)
}

/// The part of `text`, the comments and blank lines after a section's
/// last line, that the section owns: the lines right after it, up to the
/// first blank line; of none, the whole text at the file's end, `last`,
/// but none before the next section's header, whose own they are.
fn owned_after(text: &str, last: bool) -> &str {
    if text.starts_with('\n') {
        return "";
    }
    match text.find("\n\n") {
        Some(end) => &text[..end],
        None if last => text,
        None => "",
    }
}

/// Whether comments follow the section at `at` of `document` that are its
/// own, before the next section's own or at the file's end.
fn own_comments_after(document: &DocumentMut, at: isize) -> bool {
    let after = match next_section(document, at) {
        Some(path) => {
            let mut table = document.as_table();
            for key in &path {
                match table.get(key).and_then(toml_edit::Item::as_table) {
                    Some(inner) => table = inner,
                    None => return false,
                }
            }
            owned_after(
                table
                    .decor()
                    .prefix()
                    .and_then(toml_edit::RawString::as_str)
                    .unwrap_or(""),
                false,
            )
            .to_owned()
        }
        None => owned_after(document.trailing().as_str().unwrap_or(""), true).to_owned(),
    };
    after.contains('#')
}

/// Puts `comments` right after the header of the section at `at` of
/// `document`, which has no key: before the next section's text, or at the
/// file's end.
fn put_after_header(document: &mut DocumentMut, at: isize, comments: &str) {
    match next_section(document, at) {
        Some(path) => {
            if let Some(next) = table_at(document, &path) {
                let before = next
                    .decor()
                    .prefix()
                    .and_then(toml_edit::RawString::as_str)
                    .unwrap_or("")
                    .to_owned();
                next.decor_mut().set_prefix(format!("{comments}{before}"));
            }
        }
        None => {
            let before = document.trailing().as_str().unwrap_or("").to_owned();
            document.set_trailing(format!("{comments}{before}"));
        }
    }
}

/// Puts `lines`, comments, right after the section `[section]` of
/// `document`: before the next section's header, or at the file's end.
fn hide_after(document: &mut DocumentMut, section: &str, lines: &str) {
    let at = document
        .get(section)
        .and_then(toml_edit::Item::as_table)
        .and_then(toml_edit::Table::position);
    let next = document
        .iter()
        .filter_map(|(name, item)| {
            let position = item.as_table()?.position()?;
            (at.is_some_and(|at| position > at)).then(|| (position, name.to_owned()))
        })
        .min();
    match next.and_then(|(_, name)| document.get_mut(&name)?.as_table_mut()) {
        Some(table) => {
            let before = table
                .decor()
                .prefix()
                .and_then(toml_edit::RawString::as_str)
                .unwrap_or("")
                .to_owned();
            table.decor_mut().set_prefix(format!("{lines}{before}"));
        }
        None => {
            let trailing = document.trailing().as_str().unwrap_or("").to_owned();
            document.set_trailing(format!("{lines}{trailing}"));
        }
    }
}

/// Makes the config file at `path`, in the file that a link points to,
/// which stays a link, with its directory, when there is none: of the
/// [`Config::template`], every key commented out. Whether it made one; a
/// file that is there stays as it is.
pub fn make(path: &Path) -> Result<bool, Error> {
    let target = link_target(path);
    if fs::symlink_metadata(&target).is_ok() {
        return Ok(false);
    }
    write_whole(&target, &Config::template()).map_err(|error| Error {
        path: target.clone(),
        position: None,
        message: format!("it cannot be written: {error}"),
    })?;
    Ok(true)
}

/// An error of the config file, at its place in the file when it has one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Error {
    /// The file.
    pub path: PathBuf,
    /// Where the error is in the file.
    pub position: Option<Position>,
    /// What is wrong.
    pub message: String,
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.path.display())?;
        if let Some(Position { line, column }) = self.position {
            write!(f, ":{line}:{column}")?;
        }
        write!(f, ": {}", self.message)
    }
}

impl std::error::Error for Error {}

impl From<lokyr_themes::Error> for Error {
    fn from(error: lokyr_themes::Error) -> Self {
        Self {
            path: error.path,
            position: error.position.map(|at| Position {
                line: at.line,
                column: at.column,
            }),
            message: error.message,
        }
    }
}

/// A place in a file: its line and its column, in characters, both from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    /// The line.
    pub line: usize,
    /// The column, in characters.
    pub column: usize,
}

impl Position {
    /// The place of the byte at `offset` in `text`.
    pub(crate) fn at(text: &str, offset: usize) -> Self {
        let mut offset = offset.min(text.len());
        while !text.is_char_boundary(offset) {
            offset -= 1;
        }
        let before = &text[..offset];
        let start = before.rfind('\n').map_or(0, |newline| newline + 1);
        Self {
            line: before.matches('\n').count() + 1,
            column: before[start..].chars().count() + 1,
        }
    }
}

/// The sections of the file, with the keys of each.
fn sections() -> [(&'static str, &'static [&'static str]); 19] {
    [
        ("font", keys::<FontConfig>()),
        ("text", keys::<TextConfig>()),
        ("cursor", keys::<CursorConfig>()),
        ("window", keys::<WindowConfig>()),
        ("interface", keys::<InterfaceConfig>()),
        ("slots", keys::<SlotsConfig>()),
        ("terminal", keys::<TerminalConfig>()),
        ("scrollback", keys::<ScrollbackConfig>()),
        ("keyboard", keys::<KeyboardConfig>()),
        ("clipboard", keys::<ClipboardConfig>()),
        ("links", keys::<LinksConfig>()),
        ("bell", keys::<BellConfig>()),
        ("notifications", keys::<NotificationsConfig>()),
        ("agents", keys::<AgentsConfig>()),
        ("sessions", keys::<SessionsConfig>()),
        ("theme", keys::<ThemeConfig>()),
        ("app", keys::<AppConfig>()),
        ("updates", keys::<UpdatesConfig>()),
        ("debug", keys::<DebugConfig>()),
    ]
}

/// A span of the config's text, which tells an error's line.
type Span = Option<std::ops::Range<usize>>;

/// The entries of `[keys]` of the same keys as an earlier one's: each at its
/// place, of its notice and of the earlier's keys, which it takes the place
/// of.
type Twice = Vec<(Span, String, String)>;

/// Fails at the first binding of `[keys]` that is not one, at its own line:
/// keys that are not a combination or a sequence; a command's name that is
/// not one, `true`, a binding without its command or with another field,
/// arguments that are not plain values, and a `when` that is not an
/// expression of the contexts; and a global key that is not one, or that
/// takes a `when`, `false` or several bindings. Two entries of the same keys
/// written two ways, as `opt+x` and `alt+x`, read: each pair's notice at the
/// later's place, of the earlier's keys, which the later's take the place
/// of.
fn check_bindings(root: &dyn TableLike) -> Result<Twice, (Span, String)> {
    let mut twice = Vec::new();
    let Some(item) = root.get("keys") else {
        return Ok(twice);
    };
    let Some(table) = item.as_table_like() else {
        return Err((item.span(), "`keys` is a section, not a value".to_owned()));
    };
    let mut named: Vec<(bool, Vec<crate::keymap::Combo>, &str)> = Vec::new();
    for (keys, value) in table.iter() {
        let span = table.key(keys).and_then(toml_edit::Key::span);
        let global = keys.strip_prefix(crate::keymap::GLOBAL);
        let combos = match global {
            Some(global) => crate::keymap::parse_global(global).map(|combo| vec![combo]),
            None => crate::keymap::parse_keys(keys),
        }
        .map_err(|message| (span.clone(), message))?;
        // The same keys of another spelling: told, the later holding, as
        // a config of 1.1 named `cmd+shift+=` and `cmd++` apart.
        if let Some(at) = named.iter().position(|(of_all, named, _)| {
            *of_all == global.is_some() && crate::keymap::same_keys(named, &combos)
        }) {
            let other = named[at].2;
            twice.push((
                span.clone(),
                format!(
                    "`{other}` and `{keys}` are the same keys, of which the later, `{keys}`, holds"
                ),
                other.to_owned(),
            ));
            named.remove(at);
        }
        named.push((global.is_some(), combos, keys));
        let at = value.span().or(span.clone());
        let fail = |message: String| (at.clone(), message);
        if global.is_some() {
            if let Some(command) = value.as_str() {
                check_command(command).map_err(fail)?;
            } else if let Some(binding) = value.as_table_like() {
                if binding.get("when").is_some() {
                    return Err(fail(format!(
                        "`{keys}` holds in every app, without a `when`"
                    )));
                }
                check_binding(binding, at)?;
            } else {
                return Err(fail(format!(
                    "`{keys}` takes a command or a binding: a global key has no default to take away, nor contexts"
                )));
            }
            continue;
        }
        if let Some(command) = value.as_str() {
            check_command(command).map_err(fail)?;
        } else if let Some(bound) = value.as_bool() {
            if bound {
                return Err(fail(format!(
                    "`{keys}` takes a command, a binding or `false`, not `true`"
                )));
            }
        } else if let Some(binding) = value.as_table_like() {
            check_binding(binding, at)?;
        } else if let Some(bindings) = value.as_array() {
            for binding in bindings {
                let Some(binding) = binding.as_inline_table() else {
                    let at = binding.span().or(at);
                    return Err((at, format!("the bindings of `{keys}` are tables")));
                };
                check_binding(binding, binding.span().or(at.clone()))?;
            }
        } else if let Some(bindings) = value.as_array_of_tables() {
            for binding in bindings {
                check_binding(binding, binding.span().or(at.clone()))?;
            }
        } else {
            return Err(fail(format!(
                "`{keys}` takes a command, a binding or `false`"
            )));
        }
    }
    Ok(twice)
}

/// Fails for a command's name that is not one.
fn check_command(command: &str) -> Result<(), String> {
    if crate::commands::is_name(command) {
        Ok(())
    } else {
        Err(format!(
            "`{command}` is not a command's name, `namespace.action`"
        ))
    }
}

/// Fails for a binding without its command, with another field, with
/// arguments that are not plain values, or with a `when` that is not one:
/// at the field's line, or at `at`, the binding's.
fn check_binding(binding: &dyn TableLike, at: Span) -> Result<(), (Span, String)> {
    for (field, value) in binding.iter() {
        let here = value
            .span()
            .or_else(|| binding.key(field).and_then(toml_edit::Key::span))
            .or(at.clone());
        check_field(field, value).map_err(|message| (here, message))?;
    }
    if binding.get("command").is_none() {
        return Err((at, "a binding needs its `command`".to_owned()));
    }
    Ok(())
}

/// Fails for a field of a binding that is not one.
fn check_field(field: &str, value: &toml_edit::Item) -> Result<(), String> {
    match field {
        "command" => match value.as_str() {
            Some(command) => check_command(command),
            None => Err("a binding's `command` is a command's name".to_owned()),
        },
        "args" => {
            let Some(args) = value.as_table_like() else {
                return Err("a binding's `args` are a table".to_owned());
            };
            for (name, value) in args.iter() {
                let plain = value.as_str().is_some()
                    || value.as_integer().is_some()
                    || value.as_float().is_some()
                    || value.as_bool().is_some();
                if !plain {
                    return Err(format!(
                        "the argument `{name}` is a string, an integer, a number or a boolean"
                    ));
                }
            }
            Ok(())
        }
        "when" => match value.as_str() {
            Some(when) => crate::keymap::When::parse(when).map(|_| ()),
            None => Err("a binding's `when` is an expression, in a string".to_owned()),
        },
        other => Err(format!(
            "a binding has `command`, `args` and `when`, not `{other}`"
        )),
    }
}

/// Fails at the first key that the file's sections do not have, with the
/// nearest that they have, or at a section given as a value.
fn check_keys(root: &dyn TableLike) -> Result<(), (Option<std::ops::Range<usize>>, String)> {
    let top = keys::<Config>();
    let sections = sections();
    for (name, item) in root.iter() {
        let key = root.key(name).expect("a key of the table");
        if !top.contains(&name) {
            let message = if matches!(item, Item::Table(_)) {
                format!("unknown section `[{name}]`{}", nearest(name, top, "[", "]"))
            } else {
                format!("unknown key `{name}`{}", nearest(name, top, "", ""))
            };
            return Err((key.span(), message));
        }
        let Some((_, known)) = sections.iter().find(|(section, _)| *section == name) else {
            continue;
        };
        let Some(section) = item.as_table_like() else {
            return Err((item.span(), format!("`{name}` is a section, not a value")));
        };
        for (inner, _) in section.iter() {
            if !known.contains(&inner) {
                let key = section.key(inner).expect("a key of the table");
                let message = format!(
                    "unknown key `{inner}` in `[{name}]`{}",
                    nearest(inner, known, "", "")
                );
                return Err((key.span(), message));
            }
        }
    }
    Ok(())
}

/// `; did you mean …?`, with the known name nearest to `name`, when one is
/// near enough to be a typing error; nothing otherwise.
pub(crate) fn nearest(name: &str, known: &[&str], open: &str, close: &str) -> String {
    let limit = (name.chars().count() / 3).max(2);
    known
        .iter()
        .map(|candidate| (distance(name, candidate), candidate))
        .filter(|&(distance, _)| distance <= limit)
        .min_by_key(|&(distance, _)| distance)
        .map_or_default(|(_, candidate)| format!("; did you mean `{open}{candidate}{close}`?"))
}

/// The edit distance of `a` and `b`, in characters: Levenshtein's.
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, a) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, &b) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(a != b))
                .min(above + 1)
                .min(row[j] + 1);
            diagonal = above;
        }
    }
    row[b.len()]
}

/// The keys of a section, as serde names them: the fields that a derived
/// `Deserialize` hands to `deserialize_struct`.
fn keys<T: for<'de> Deserialize<'de>>() -> &'static [&'static str] {
    struct Fields<'a>(&'a mut &'static [&'static str]);

    impl<'de> de::Deserializer<'de> for Fields<'_> {
        type Error = de::value::Error;

        fn deserialize_any<V: Visitor<'de>>(self, _: V) -> Result<V::Value, Self::Error> {
            Err(de::Error::custom("not a struct"))
        }

        fn deserialize_struct<V: Visitor<'de>>(
            self,
            _: &'static str,
            fields: &'static [&'static str],
            _: V,
        ) -> Result<V::Value, Self::Error> {
            *self.0 = fields;
            Err(de::Error::custom("only its fields"))
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string bytes
            byte_buf option unit unit_struct newtype_struct seq tuple tuple_struct map
            enum identifier ignored_any
        }
    }

    let mut fields: &'static [&'static str] = &[];
    let _ = T::deserialize(Fields(&mut fields));
    fields
}

#[cfg(test)]
mod tests {
    use lokyr_text_core::{Factor, Name, Size};
    use lokyr_ui_core::cursor::{Shape, Thickness};

    use super::*;

    fn parse(text: &str) -> Result<Config, Error> {
        Config::parse(text, Path::new("config.toml"))
    }

    #[test]
    fn the_window_animates_unless_its_key_turns_the_animations_off() {
        // On by default, and of a file that tells nothing of them.
        assert!(Config::default().window.animations);
        assert!(parse("[window]\ncolumns = 80\n").unwrap().window.animations);
        // Off as the key says, the section's other keys as they were.
        let off = parse("[window]\nanimations = false\n").unwrap();
        assert!(!off.window.animations);
        assert_eq!(
            WindowConfig {
                animations: true,
                ..off.window
            },
            WindowConfig::default()
        );
        assert!(
            parse("[window]\nanimations = true\n")
                .unwrap()
                .window
                .animations
        );
        // A boolean alone, told at the value's place.
        let error = parse("[window]\nanimations = \"off\"\n").unwrap_err();
        assert!(error.to_string().contains("2:14"), "{error}");
        assert!(error.to_string().contains("expected a boolean"), "{error}");
        // A config of no plugins keeps them on, as the defaults.
        assert!(Config::without_plugins().window.animations);
    }

    /// The error of `text`, with its line and column, and its message.
    fn error(text: &str) -> (Option<(usize, usize)>, String) {
        let error = parse(text).expect_err("an invalid config");
        let position = error
            .position
            .map(|position| (position.line, position.column));
        (position, error.message)
    }

    fn name(name: &str) -> Option<Name> {
        Some(Name::try_from(name.to_owned()).unwrap())
    }

    #[test]
    fn the_quick_terminal_s_old_section_is_ignored_and_told_at_its_line() {
        let config =
            parse("[font]\nsize = 14\n\n[quick-terminal]\nposition = \"left\"\nwhatever = 1\n")
                .unwrap();
        assert_eq!(config.font.size.points(), 14.0);
        let [(namespace, told)] = &config.moved[..] else {
            panic!("{:?}", config.moved);
        };
        assert_eq!(namespace, "quick-terminal");
        assert_eq!(told.position.map(|at| at.line), Some(4));
        assert!(
            told.message
                .contains("`[quick-terminal]` is now `[plugins.quick-terminal]`"),
            "{}",
            told.message
        );
        // A config without it tells nothing.
        assert!(parse("[font]\nsize = 14\n").unwrap().moved.is_empty());
    }

    #[test]
    fn a_window_s_directories_take_their_words_or_a_path() {
        let window = |text: &str| parse(&format!("[window]\n{text}\n")).unwrap().window;
        let read = window("start-directory = \"last\"\nnew-directory = \"home\"");
        assert_eq!(
            (read.start_directory, read.new_directory),
            (StartDirectory::Last, NewDirectory::Home)
        );
        let read = window("start-directory = \"~/a b\"\nnew-directory = \"/tmp\"");
        assert_eq!(
            read.start_directory,
            StartDirectory::Path("~/a b".to_owned())
        );
        assert_eq!(read.new_directory, NewDirectory::Path("/tmp".to_owned()));
        let default = WindowConfig::default();
        assert_eq!(
            (default.start_directory, default.new_directory),
            (StartDirectory::Home, NewDirectory::Inherit)
        );
        // A relative path is no directory's, nor another word.
        let (at, message) = error("[window]\nstart-directory = \"Projects\"\n");
        assert_eq!(at, Some((2, 19)));
        assert!(
            message.contains("`Projects` is no start directory"),
            "{message}"
        );
        let (_, message) = error("[window]\nnew-directory = \"last\"\n");
        assert!(message.contains("`last` is no new directory"), "{message}");
        // `~` is the home directory.
        let home = Path::new("/Users/me");
        assert_eq!(expanded("~", Some(home)), Some(home.to_owned()));
        assert_eq!(expanded("~/a", Some(home)), Some(home.join("a")));
        assert_eq!(expanded("/tmp", None), Some(PathBuf::from("/tmp")));
        assert_eq!(expanded("~/a", None), None);
    }

    #[test]
    fn the_web_s_search_engine_is_a_name_or_a_url_of_the_query() {
        let links = |text: &str| parse(&format!("[links]\n{text}\n")).map(|config| config.links);
        assert_eq!(
            links("").unwrap().search_engine.url("a b"),
            "https://www.google.com/search?q=a%20b"
        );
        let engine = links("search-engine = \"duckduckgo\"")
            .unwrap()
            .search_engine;
        assert_eq!(engine, SearchEngine::DuckDuckGo);
        // Every byte but a letter's, a digit's and `-._~`, escaped.
        assert_eq!(
            engine.url("ß & c++/x?~"),
            "https://duckduckgo.com/?q=%C3%9F%20%26%20c%2B%2B%2Fx%3F~"
        );
        for (name, engine) in ["google", "bing", "ecosia", "kagi", "startpage"]
            .into_iter()
            .zip(
                SearchEngine::NAMED
                    .into_iter()
                    .filter(|e| *e != SearchEngine::DuckDuckGo),
            )
        {
            let read = links(&format!("search-engine = \"{name}\"")).unwrap();
            assert_eq!(read.search_engine, engine);
            assert_eq!(String::from(engine), name);
        }
        let own = "https://example.org/find?q={query}&safe=1";
        let read = links(&format!("search-engine = \"{own}\"")).unwrap();
        assert_eq!(
            read.search_engine.url("x y"),
            "https://example.org/find?q=x%20y&safe=1"
        );
        assert_eq!(String::from(read.search_engine), own);
        // A URL without its query, of another scheme, and another word.
        for wrong in ["https://example.org/", "ftp://x/{query}", "yahoo"] {
            let (at, message) = error(&format!("[links]\nsearch-engine = \"{wrong}\"\n"));
            assert_eq!(at.map(|(line, _)| line), Some(2));
            assert!(message.contains("is no search engine"), "{message}");
        }
    }

    #[test]
    fn a_file_s_line_opens_in_an_editor_of_a_name_or_an_address_of_one_s_own() {
        let links = |text: &str| parse(&format!("[links]\n{text}\n")).map(|config| config.links);
        // The system's application by default, of no address.
        let system = links("").unwrap().editor;
        assert_eq!(system, Editor::System);
        assert_eq!(system.url("/a/b.rs", 4, Some(2)), None);
        assert_eq!(String::from(system), "system");
        // Each editor of a name, read and written back.
        for (name, template) in EDITORS {
            let editor = links(&format!("editor = \"{name}\"")).unwrap().editor;
            assert_eq!(String::from(editor.clone()), name);
            let url = editor.url("/My Files/ß.rs", 12, None).unwrap();
            assert!(url.contains("/My%20Files/%C3%9F.rs"), "{url}");
            assert!(url.contains("12"), "{url}");
            assert_eq!(url.split(':').next(), template.split(':').next());
        }
        assert_eq!(
            links("editor = \"vscode\"")
                .unwrap()
                .editor
                .url("/a/b.rs", 4, Some(2)),
            Some("vscode://file/a/b.rs:4:2".to_owned())
        );
        // An address of one's own, of a scheme and its path.
        let own = "jetbrains://idea/navigate?path={path}&line={line}";
        let read = links(&format!("editor = \"{own}\"")).unwrap().editor;
        assert_eq!(
            read.url("/x.rs", 7, None),
            Some("jetbrains://idea/navigate?path=/x.rs&line=7".to_owned())
        );
        assert_eq!(String::from(read), own);
        // Of no path, of no scheme, and another word.
        for wrong in ["vscode://file", "{path}:{line}", "notepad"] {
            let (at, message) = error(&format!("[links]\neditor = \"{wrong}\"\n"));
            assert_eq!(at.map(|(line, _)| line), Some(2));
            assert!(message.contains("is no editor"), "{message}");
        }
        // An address of the `file` scheme, which would open a program's path
        // as a program, whatever its case.
        for file in ["file://{path}", "FILE:{path}"] {
            let (at, message) = error(&format!("[links]\neditor = \"{file}\"\n"));
            assert_eq!(at.map(|(line, _)| line), Some(2));
            assert!(message.contains("opens a file"), "{message}");
        }
    }

    #[test]
    fn a_remote_file_s_line_opens_in_an_editor_that_opens_one_over_ssh() {
        let editor = |text: &str| {
            parse(&format!("[links]\neditor = \"{text}\"\n"))
                .unwrap()
                .links
                .editor
        };
        let at = |editor: &Editor, destination: (Option<&str>, &str)| {
            editor.remote_url(destination, "/srv/My App/ß.rs", 42, Some(7))
        };
        // Each editor of its address, the host's destination of its user, the
        // path escaped as a local file's.
        let opened = [
            (
                "vscode",
                "vscode://vscode-remote/ssh-remote+me@build/srv/My%20App/%C3%9F.rs:42:7",
            ),
            (
                "vscode-insiders",
                "vscode-insiders://vscode-remote/ssh-remote+me@build/srv/My%20App/%C3%9F.rs:42:7",
            ),
            (
                "cursor",
                "cursor://vscode-remote/ssh-remote+me@build/srv/My%20App/%C3%9F.rs:42:7",
            ),
            ("zed", "zed://ssh/me@build/srv/My%20App/%C3%9F.rs:42:7"),
        ];
        for (name, url) in opened {
            let editor = editor(name);
            assert!(editor.opens_remote(), "{name}");
            assert_eq!(at(&editor, (Some("me"), "build")).as_deref(), Some(url));
        }
        assert_eq!(opened.len(), REMOTE_EDITORS.len());
        // Of no user, the host alone, as the editor's ssh takes the config's;
        // of no column, the first.
        let vscode = editor("vscode");
        assert_eq!(
            vscode
                .remote_url((None, "build-01.example.org"), "/a.rs", 3, None)
                .as_deref(),
            Some("vscode://vscode-remote/ssh-remote+build-01.example.org/a.rs:3:1")
        );
        assert_eq!(
            vscode.remote_url((Some("deploy_bot"), "10.0.0.7"), "/a.rs", 3, None),
            Some("vscode://vscode-remote/ssh-remote+deploy_bot@10.0.0.7/a.rs:3:1".to_owned())
        );
        // The editors that open none, of their own address or of none.
        for other in [
            "system",
            "windsurf",
            "sublime",
            "textmate",
            "jetbrains://idea/navigate?path={path}&line={line}",
        ] {
            let editor = editor(other);
            assert!(!editor.opens_remote(), "{other}");
            assert_eq!(at(&editor, (Some("me"), "build")), None, "{other}");
        }
        // A relative path, and the names that are not plain: an option, an
        // IPv6 address, a space, a slash, a `+`, an `@` of more, a name
        // longer than an address takes, and none.
        assert_eq!(
            vscode.remote_url((None, "build"), "src/a.rs", 3, None),
            None
        );
        let long = "a".repeat(256);
        for (user, host) in [
            (None, "-oProxyCommand=x"),
            (Some("-l"), "build"),
            (None, "fe80::1"),
            (None, "build host"),
            (None, "build/x"),
            (None, "a+b"),
            (Some("me@x"), "build"),
            (None, ".build"),
            (Some("_me"), "build"),
            (None, long.as_str()),
            (Some(long.as_str()), "build"),
            (None, ""),
            (Some(""), "build"),
            (None, "bü"),
        ] {
            assert_eq!(at(&vscode, (user, host)), None, "{user:?} {host}");
        }
        assert!(at(&vscode, (None, &"a".repeat(255))).is_some());
    }

    #[test]
    fn the_inline_images_memory_is_from_none_to_a_gib() {
        let memory = |text: &str| {
            parse(&format!("[terminal]\n{text}\n")).map(|config| config.terminal.image_memory)
        };
        assert_eq!(memory("").unwrap().bytes(), 64 * MIB);
        assert_eq!(memory("image-memory = 0").unwrap().bytes(), 0);
        assert_eq!(memory("image-memory = 1.5").unwrap().bytes(), MIB * 3 / 2);
        assert_eq!(f64::from(memory("image-memory = 256").unwrap()), 256.0);
        for wrong in ["-1", "1025"] {
            let (at, message) = error(&format!("[terminal]\nimage-memory = {wrong}\n"));
            assert_eq!(at.map(|(line, _)| line), Some(2));
            assert!(message.contains("the inline images' memory"), "{message}");
        }
    }

    #[test]
    fn an_empty_file_is_the_defaults() {
        assert_eq!(parse(""), Ok(Config::default()));
        assert_eq!(parse("# nothing\n\n[font]\n"), Ok(Config::default()));
    }

    #[test]
    fn a_full_config_reads() {
        let config = parse(
            r#"
            config_version = 1

            [font]
            family = "CaskaydiaCove NFM"
            size = 22
            style = "SemiBold"
            bold-style = "Bold"
            italic-style = "Italic"
            bold-italic-style = "Bold Italic"
            non-ascii-family = "Hiragino Sans"
            line-height = 1.2
            cell-width = 1.05
            ligatures = false

            [cursor]
            shape = "bar"
            blink = false
            thickness = 1.5

            [window]
            columns = 80
            rows = 24
            remember-frame = false
            close-on-exit = "never"
            padding-x = 10
            padding-y = 2.5
            gutter = false
            scrollbar = "never"
            background-opacity = 0.85
            background-blur = 20
            background-image = "~/Pictures/hills.jpg"
            background-image-fit = "tile"
            background-image-opacity = 0.75
            title-size = false
            title-shortcut = false
            opaque-titlebar = true

            [interface]
            font-family = "Helvetica Neue"
            font-size = 15

            [terminal]
            term = "xterm-lokyr"
            unicode-widths = "8"
            ambiguous-width = 2
            normalization = "hfs+"

            [scrollback]
            scroll-on-output = true
            limit = 2.5
            budget = 64

            [keyboard]
            option-as-meta = "left"
            press-and-hold = false

            [clipboard]
            read = "ask"

            [bell]
            sound = true
            mark-title = false

            [notifications]
            long-command = 30

            [app]
            icon = "laguz"
            language = "it"
            appearance = "dark"
            quit-after-last-window-closed = true
            restore-windows = "always"
            "#,
        )
        .unwrap();
        assert_eq!(config.clipboard.read, ClipboardRead::Ask);
        assert_eq!(config.interface.font_family, name("Helvetica Neue"));
        assert_eq!(config.interface.font_size, Size::try_from(15.0).unwrap());
        assert_eq!(Config::default().interface.font_family, None);
        assert_eq!(Config::default().interface.font_size, Size::DEFAULT);
        let message = error("[interface]\nfont-size = 300\n").1;
        assert!(message.contains("from 4 to 200, not 300"), "{message}");
        // The slots' plugins, by their names, or none for the first.
        let slots = parse("[slots]\ntab-bar = \"lokyr/tabs\"\n").unwrap().slots;
        assert_eq!(slots.tab_bar.as_deref(), Some("lokyr/tabs"));
        assert_eq!(slots.pane_header, None);
        assert_eq!(Config::default().slots, SlotsConfig::default());
        let message = error("[slots]\ntab-bars = \"lokyr/tabs\"\n").1;
        assert!(message.contains("tab-bar"), "{message}");
        let terminal = &config.terminal;
        assert_eq!(terminal.term.as_str(), "xterm-lokyr");
        assert_eq!(
            (terminal.widths().tables, terminal.widths().ambiguous_wide),
            (Tables::Unicode8, true)
        );
        assert_eq!(terminal.normalization.form(), Normalization::HfsPlus);
        assert_eq!(config.scrollback.limit.bytes(), 5 * MIB / 2);
        assert_eq!(config.scrollback.budget.bytes(), 64 * MIB);
        let defaults = Config::default();
        assert_eq!(defaults.terminal.term.as_str(), "xterm-256color");
        assert_eq!(defaults.terminal.widths(), Widths::default());
        assert_eq!(defaults.terminal.normalization.form(), Normalization::None);
        assert_eq!(
            (
                defaults.scrollback.limit.bytes(),
                defaults.scrollback.budget.bytes()
            ),
            (10 * MIB, 100 * MIB)
        );
        assert_eq!(
            config.bell,
            BellConfig {
                sound: true,
                flash: true,
                bounce: true,
                mark_title: false,
            }
        );
        let bell = Config::default().bell;
        assert!(!bell.sound && bell.flash && bell.bounce && bell.mark_title);
        // A long command's time, of 0 for none.
        assert_eq!(
            config.notifications.long_command.duration(),
            Some(std::time::Duration::from_secs(30))
        );
        assert_eq!(
            Config::default().notifications.long_command.duration(),
            Some(std::time::Duration::from_secs(10))
        );
        let none = parse(
            "[notifications]
long-command = 0
",
        )
        .unwrap();
        assert_eq!(none.notifications.long_command.duration(), None);
        for (text, wanted) in [
            ("long-command = 86401", "from 0 to 86400, not 86401"),
            ("long-command = -1", "-1"),
            ("long-commands = 5", "long-command"),
        ] {
            let message = error(&format!("[notifications]\n{text}\n")).1;
            assert!(message.contains(wanted), "{text}: {message}");
        }
        assert_eq!(Config::default().clipboard.read, ClipboardRead::Never);
        assert_eq!(config.app.language, "it");
        assert_eq!(Config::default().app.language, "system");
        assert_eq!(config.app.appearance, AppearanceMode::Dark);
        assert_eq!(Config::default().app.appearance, AppearanceMode::System);
        assert!(config.app.quit_after_last_window_closed);
        assert!(!Config::default().app.quit_after_last_window_closed);
        assert_eq!(config.app.restore_windows, RestoreWindows::Always);
        assert_eq!(
            Config::default().app.restore_windows,
            RestoreWindows::System
        );
        for system in [false, true] {
            assert_eq!(RestoreWindows::System.restores(system), system);
            assert!(RestoreWindows::Always.restores(system));
            assert!(!RestoreWindows::Never.restores(system));
        }
        for mode in [
            AppearanceMode::System,
            AppearanceMode::Light,
            AppearanceMode::Dark,
        ] {
            let text = format!("[app]\nappearance = \"{}\"\n", mode.name());
            let read = Config::parse(&text, Path::new("config.toml")).unwrap();
            assert_eq!(read.app.appearance, mode);
        }
        assert!(config.scrollback.scroll_on_output);
        assert!(!Config::default().scrollback.scroll_on_output);
        assert_eq!(config.app.icon, "laguz");
        assert_eq!(Config::default().app.icon, AppConfig::DEFAULT_ICON);
        assert_eq!(config.window.close_on_exit, CloseOnExit::Never);
        assert_eq!(config.window.padding_x.points(), 10.0);
        assert_eq!(config.window.padding_y.points(), 2.5);
        assert_eq!(config.window.background_opacity.value(), 0.85);
        assert_eq!(config.window.background_blur.points(), 20.0);
        let image = config.window.background_image.as_ref().unwrap();
        assert_eq!(image.as_str(), "~/Pictures/hills.jpg");
        assert_eq!(config.window.background_image_fit, ImageFit::Tile);
        assert_eq!(config.window.background_image_opacity.value(), 0.75);
        assert!(!config.window.title_size && config.window.opaque_titlebar);
        assert!(!config.window.title_shortcut && !config.window.gutter);
        assert_eq!(config.window.scrollbar, Scrollbar::Never);
        assert_eq!(
            (config.window.columns.count(), config.window.rows.count()),
            (80, 24)
        );
        assert!(!config.window.remember_frame);
        let window = Config::default().window;
        assert!(window.title_size && window.title_shortcut && !window.opaque_titlebar);
        assert!(window.gutter);
        assert_eq!(window.scrollbar, Scrollbar::System);
        assert_eq!((window.columns.count(), window.rows.count()), (100, 30));
        assert!(window.remember_frame);
        for (text, wanted) in [
            ("columns = 0", "from 1 to 1000, not 0"),
            ("rows = 1001", "from 1 to 1000, not 1001"),
            ("columns = -3", "from 1 to 1000, not -3"),
        ] {
            let message = error(&format!("[window]\n{text}\n")).1;
            assert!(message.contains(wanted), "{text}: {message}");
        }
        // The blink's keys, out of their ranges and of their names.
        for (text, wanted) in [
            ("blink-interval = 50", "from 100 to 5000, not 50"),
            ("blink-timeout = 4000", "from 0 to 3600, not 4000"),
            ("fade-in = 20000", "from 0 to 10000, not 20000"),
            ("smooth-blink = \"pulse\"", "pulse"),
            ("fade-out-curve = \"bounce\"", "bounce"),
        ] {
            let message = error(&format!("[cursor]\n{text}\n")).1;
            assert!(message.contains(wanted), "{text}: {message}");
        }
        assert_eq!(config.keyboard.option_as_meta.sides(), (true, false));
        assert!(!config.keyboard.press_and_hold);
        assert!(Config::default().keyboard.press_and_hold);
        // A section of the other key alone keeps press and hold.
        assert!(
            parse("[keyboard]\noption-as-meta = \"both\"\n")
                .unwrap()
                .keyboard
                .press_and_hold
        );
        assert_eq!(
            config.cursor,
            CursorConfig {
                shape: Shape::Bar,
                blink: false,
                thickness: Some(Thickness::try_from(1.5).unwrap()),
                ..CursorConfig::default()
            }
        );
        let font = config.font;
        assert_eq!(font.family, name("CaskaydiaCove NFM"));
        assert_eq!(font.size, Size::try_from(22.0).unwrap());
        assert_eq!(font.style, name("SemiBold"));
        assert_eq!(font.bold_style, name("Bold"));
        assert_eq!(font.italic_style, name("Italic"));
        assert_eq!(font.bold_italic_style, name("Bold Italic"));
        assert_eq!(font.non_ascii_family, name("Hiragino Sans"));
        assert_eq!(font.line_height, Factor::try_from(1.2).unwrap());
        assert_eq!(font.cell_width, Factor::try_from(1.05).unwrap());
        assert!(!font.ligatures);
    }

    #[test]
    fn the_keys_read_as_bindings() {
        let config = parse(
            r#"
            [keys]
            "cmd+shift+]" = "tabs.next"
            "cmd+1" = { command = "tabs.goto", args = { index = 1, wrap = true, speed = 1.5, label = "one" } }
            "ctrl+a>c" = { command = "tabs.new", when = "pane.focused" }
            "cmd+k" = false
            "cmd+d" = [
                { command = "panes.split", when = "!alternate-screen" },
                { command = "view.clear", when = "alternate-screen" },
            ]
            "#,
        )
        .unwrap();
        let bindings = &config.keys.bindings;
        assert_eq!(bindings.len(), 5);
        assert_eq!(
            bindings["cmd+shift+]"],
            KeyValue::Command("tabs.next".to_owned())
        );
        assert_eq!(bindings["cmd+k"], KeyValue::Unbound(false));
        let KeyValue::Binding(goto) = &bindings["cmd+1"] else {
            panic!("a binding: {:?}", bindings["cmd+1"]);
        };
        assert_eq!(goto.args["index"], ArgValue::Integer(1));
        assert_eq!(goto.args["wrap"], ArgValue::Boolean(true));
        assert_eq!(goto.args["speed"], ArgValue::Number(1.5));
        assert_eq!(goto.args["label"], ArgValue::String("one".to_owned()));
        let KeyValue::Bindings(split) = &bindings["cmd+d"] else {
            panic!("bindings: {:?}", bindings["cmd+d"]);
        };
        assert_eq!(split.len(), 2);
    }

    #[test]
    fn a_binding_that_is_not_one_tells_its_place() {
        let cases = [
            (
                "[keys]\n\"cmd+foo\" = \"tabs.new\"\n",
                2,
                "`foo` is not a key",
            ),
            ("[keys]\n\"cmd+t\" = \"new\"\n", 2, "not a command's name"),
            ("[keys]\n\"cmd+t\" = true\n", 2, "not `true`"),
            ("[keys]\n\"cmd+t\" = 3\n", 2, "takes a command"),
            (
                "[keys]\n\"cmd+t\" = { when = \"selection\" }\n",
                2,
                "needs its `command`",
            ),
            (
                "[keys]\n\"cmd+t\" = { command = \"tabs.new\", key = 1 }\n",
                2,
                "not `key`",
            ),
            (
                "[keys]\n\"cmd+t\" = { command = \"tabs.new\", when = \"focus\" }\n",
                2,
                "no context",
            ),
            (
                "[keys]\n\"cmd+t\" = { command = \"tabs.new\", args = { a = [1] } }\n",
                2,
                "the argument `a`",
            ),
            (
                "[keys]\n\"ctrl+a>wheel-up\" = \"font.increase\"\n",
                2,
                "takes no sequence",
            ),
            ("keys = 3\n", 1, "is a section"),
            // A binding over several lines tells the line of what is wrong
            // in it: an array's element, a field of a table of its own, of
            // dotted keys, and of an array of tables.
            (
                "[keys]\n\"cmd+d\" = [\n  { command = \"pane.split\" },\n  { command = \"split\" },\n]\n",
                4,
                "not a command's name",
            ),
            (
                "[keys]\n\"cmd+d\" = [\n  \"pane.split\",\n]\n",
                3,
                "are tables",
            ),
            (
                "[keys]\n\"cmd+d\" = [\n  { command = \"pane.split\" },\n  { when = \"selection\" },\n]\n",
                4,
                "needs its `command`",
            ),
            (
                "[keys.\"cmd+d\"]\ncommand = \"pane.split\"\nwhen = \"focus\"\n",
                3,
                "no context",
            ),
            (
                "[keys]\n\"cmd+d\".command = \"pane.split\"\n\"cmd+d\".args = { a = [1] }\n",
                3,
                "the argument `a`",
            ),
            (
                "[[keys.\"cmd+d\"]]\ncommand = \"pane.split\"\n[[keys.\"cmd+d\"]]\nwhen = \"selection\"\n",
                3,
                "needs its `command`",
            ),
            // A global key of one key with a modifier, of a command alone.
            (
                "[keys]\n\"global:a\" = \"window.toggle-quick-terminal\"\n",
                2,
                "takes `cmd`, `ctrl` or `alt`",
            ),
            (
                "[keys]\n\"global:ctrl+a>b\" = \"window.toggle-quick-terminal\"\n",
                2,
                "is not a key",
            ),
            (
                "[keys]\n\"global:ctrl+~\" = \"window.toggle-quick-terminal\"\n",
                2,
                "takes Shift on the US layout",
            ),
            (
                "[keys]\n\"global:ctrl+`\" = false\n",
                2,
                "no default to take away",
            ),
            (
                "[keys]\n\"global:ctrl+`\" = { command = \"window.new\", when = \"selection\" }\n",
                2,
                "without a `when`",
            ),
        ];
        for (text, line, message) in cases {
            let (position, error) = error(text);
            assert_eq!(
                position.map(|(line, _)| line),
                Some(line),
                "{text}: {error}"
            );
            assert!(error.contains(message), "{text}: {error}");
        }
    }

    #[test]
    fn dotted_keys_and_inline_tables_read_as_sections() {
        let mut expected = Config::default();
        expected.font.size = Size::try_from(15.0).unwrap();
        assert_eq!(parse("font.size = 15"), Ok(expected.clone()));
        assert_eq!(parse("font = { size = 15 }"), Ok(expected));
    }

    #[test]
    fn a_syntax_error_tells_its_place() {
        let (position, _) = error("[font]\nsize = = 3\n");
        assert_eq!(position, Some((2, 8)));
        let (position, _) = error("[font\n");
        assert_eq!(position.map(|(line, _)| line), Some(1));
    }

    #[test]
    fn an_unknown_key_tells_the_nearest_known_one() {
        assert_eq!(
            error("[font]\nfamily = \"Menlo\"\n  sise = 3\n"),
            (
                Some((3, 3)),
                "unknown key `sise` in `[font]`; did you mean `size`?".to_owned()
            )
        );
        assert_eq!(
            error("[font]\nbold_style = \"Bold\"\n").1,
            "unknown key `bold_style` in `[font]`; did you mean `bold-style`?"
        );
        assert_eq!(
            error("[font]\nweight = 600\n").1,
            "unknown key `weight` in `[font]`"
        );
        assert_eq!(
            error("[fonts]\nsize = 3\n"),
            (
                Some((1, 2)),
                "unknown section `[fonts]`; did you mean `[font]`?".to_owned()
            )
        );
        assert_eq!(
            error("config-version = 1\n").1,
            "unknown key `config-version`; did you mean `config_version`?"
        );
        // In a dotted key and in an inline table.
        assert_eq!(
            error("font.sise = 3\n"),
            (
                Some((1, 6)),
                "unknown key `sise` in `[font]`; did you mean `size`?".to_owned()
            )
        );
        assert_eq!(error("font = { sise = 3 }\n").0, Some((1, 10)));
    }

    #[test]
    fn a_wrong_value_tells_its_place() {
        assert_eq!(
            error("[font]\nsize = 3.5\n"),
            (
                Some((2, 8)),
                "the size, in points, is from 4 to 200, not 3.5".to_owned()
            )
        );
        let (position, message) = error("[font]\nsize = \"big\"\n");
        assert_eq!(position, Some((2, 8)));
        assert!(message.contains("string"), "{message}");
        let (position, _) = error("[font]\nfamily = \"  \"\n");
        assert_eq!(position, Some((2, 10)));
        assert_eq!(
            error("font = 3\n"),
            (Some((1, 8)), "`font` is a section, not a value".to_owned())
        );
    }

    #[test]
    fn the_cursor_s_shape_is_one_of_four() {
        for (name, shape) in [
            ("block", Shape::Block),
            ("bar", Shape::Bar),
            ("underline", Shape::Underline),
            ("hollow", Shape::Hollow),
        ] {
            let config = parse(&format!("[cursor]\nshape = \"{name}\"")).unwrap();
            assert_eq!(config.cursor.shape, shape);
        }
        let (position, message) = error("[cursor]\nshape = \"beam\"\n");
        assert_eq!(position, Some((2, 9)));
        assert!(message.contains("`block`, `bar`, `underline`"), "{message}");
        assert_eq!(
            error("[cursor]\nthickness = 30\n"),
            (
                Some((2, 13)),
                "the cursor's thickness, in points, is from 0.5 to 20, not 30".to_owned()
            )
        );
        assert_eq!(
            parse("[cursor]\nlength = 0.6\n")
                .unwrap()
                .cursor
                .length
                .value(),
            0.6
        );
        assert_eq!(CursorConfig::default().length.value(), 1.0);
        // Its bounds, as the guide writes them.
        for (written, value) in [("0.1", 0.1_f32), ("1", 1.0), ("1.0", 1.0)] {
            assert_eq!(
                parse(&format!("[cursor]\nlength = {written}\n"))
                    .unwrap()
                    .cursor
                    .length
                    .value(),
                value,
                "{written}"
            );
        }
        assert_eq!(
            error("[cursor]\nlength = 0\n"),
            (
                Some((2, 10)),
                "the cursor's length, a share of the cell, is from 0.1 to 1, not 0".to_owned()
            )
        );
        assert!(
            error("[cursor]\nlength = 1.5\n")
                .1
                .contains("is from 0.1 to 1, not 1.5")
        );
        assert_eq!(
            error("[cursor]\nblnk = true\n").1,
            "unknown key `blnk` in `[cursor]`; did you mean `blink`?"
        );
    }

    #[test]
    fn the_background_s_opacity_and_blur_are_within_their_ranges() {
        let window = Config::default().window;
        assert_eq!(window.background_opacity.value(), 1.0);
        assert!(!window.background_opacity.is_translucent());
        assert_eq!(window.background_blur.points(), 0.0);
        let config = parse("[window]\nbackground-opacity = 0\nbackground-blur = 100\n").unwrap();
        assert!(config.window.background_opacity.is_translucent());
        assert_eq!(config.window.background_blur.points(), 100.0);
        assert_eq!(
            error("[window]\nbackground-opacity = 1.5\n"),
            (
                Some((2, 22)),
                "the window's background opacity is from 0 to 1, not 1.5".to_owned()
            )
        );
        assert_eq!(
            error("[window]\nbackground-blur = -2\n").1,
            "the window's background blur, in points, is from 0 to 100, not -2"
        );
        assert!(Opacity::try_from(f64::NAN).is_err());
        assert!(Blur::try_from(f64::NAN).is_err());
    }

    #[test]
    fn the_background_s_image_is_a_file_of_its_fit_and_opacity() {
        let window = Config::default().window;
        assert_eq!(window.background_image, None);
        assert_eq!(window.background_image_fit, ImageFit::Cover);
        assert_eq!(window.background_image_opacity.value(), 0.3);
        for (name, fit) in [
            ("cover", ImageFit::Cover),
            ("contain", ImageFit::Contain),
            ("tile", ImageFit::Tile),
            ("center", ImageFit::Center),
        ] {
            let config = parse(&format!("[window]\nbackground-image-fit = \"{name}\"\n"));
            assert_eq!(config.unwrap().window.background_image_fit, fit);
        }
        let home = Path::new("/Users/me");
        for (path, file) in [
            ("/tmp/a.png", Some("/tmp/a.png")),
            ("~/a b.png", Some("/Users/me/a b.png")),
        ] {
            let config = parse(&format!("[window]\nbackground-image = \"{path}\"\n")).unwrap();
            let image = config.window.background_image.unwrap();
            assert_eq!(image.file(Some(home)), file.map(PathBuf::from));
        }
        assert_eq!(ImagePath("~/a.png".to_owned()).file(None), None);
        for path in ["", "a.png", "./a.png", "~", "~me/a.png", "file:///a.png"] {
            assert_eq!(
                error(&format!("[window]\nbackground-image = \"{path}\"\n")).1,
                format!("`{path}` is no image's file: a path from `/` or `~/`")
            );
        }
        assert_eq!(
            error("[window]\nbackground-image-opacity = 1.5\n").1,
            "the background image's opacity is from 0 to 1, not 1.5"
        );
        assert!(ImageOpacity::try_from(f64::NAN).is_err());
    }

    #[test]
    fn the_terminal_s_values_are_within_their_ranges() {
        for (text, message) in [
            ("[terminal]\nterm = \"\"\n", "is no TERM"),
            ("[terminal]\nterm = \"xterm 256\"\n", "is no TERM"),
            ("[terminal]\nterm = \"a/b\"\n", "is no TERM"),
            ("[terminal]\nunicode-widths = \"9\"\n", "unknown variant"),
            ("[terminal]\nambiguous-width = 3\n", "1 or 2 cells, not 3"),
            ("[terminal]\nnormalization = \"nfkc\"\n", "unknown variant"),
            ("[scrollback]\nlimit = 0.5\n", "from 1 to 16384, not 0.5"),
            (
                "[scrollback]\nbudget = 20000\n",
                "from 1 to 16384, not 20000",
            ),
        ] {
            let (position, error) = error(text);
            assert_eq!(position.map(|(line, _)| line), Some(2), "{text}");
            assert!(error.contains(message), "{text}: {error}");
        }
        assert!(Term::try_from("x".repeat(65)).is_err());
        assert!(Term::try_from("xterm-256color".to_owned()).is_ok());
        assert!(Memory::<1>::try_from(f64::NAN).is_err());
    }

    #[test]
    fn tmux_s_integration_is_on_by_default_and_turns_off() {
        assert!(Config::default().terminal.tmux_integration);
        let config = parse("[terminal]\ntmux-integration = false\n").unwrap();
        assert!(!config.terminal.tmux_integration);
        assert_eq!(
            error("[terminal]\ntmux-integration = \"off\"\n")
                .0
                .map(|(line, _)| line),
            Some(2)
        );
    }

    #[test]
    fn the_padding_is_in_points_within_its_range() {
        assert_eq!(Config::default().window.padding_x.points(), 4.0);
        let config = parse("[window]\npadding-x = 0\npadding-y = 100\n").unwrap();
        assert_eq!(config.window.padding_x.pixels(2.0), 0);
        assert_eq!(config.window.padding_y.pixels(2.0), 200);
        assert_eq!(Padding::try_from(2.3).unwrap().pixels(2.0), 5);
        assert_eq!(
            error("[window]\npadding-y = -1\n"),
            (
                Some((2, 13)),
                "the window's padding, in points, is from 0 to 100, not -1".to_owned()
            )
        );
        assert!(Padding::try_from(100.5).is_err());
        assert!(Padding::try_from(f64::NAN).is_err());
        assert_eq!(
            error("[window]\npading-x = 2\n").1,
            "unknown key `pading-x` in `[window]`; did you mean `padding-x`?"
        );
    }

    #[test]
    fn only_the_app_s_version_reads() {
        assert_eq!(parse("config_version = 1"), Ok(Config::default()));
        assert_eq!(
            error("\nconfig_version = 2\n"),
            (
                Some((2, 18)),
                "the config's version is 2, and the app reads version 1".to_owned()
            )
        );
    }

    #[test]
    fn columns_count_characters() {
        let (position, _) = error("[font]\nfamily = \"Écrire\" size = 3\n");
        assert_eq!(position, Some((2, 19)));
    }

    #[test]
    fn a_missing_file_is_the_defaults_and_an_unreadable_one_an_error() {
        let directory = std::env::temp_dir().join(format!("lokyr-config-{}", std::process::id()));
        fs::create_dir_all(&directory).unwrap();
        assert_eq!(
            Config::read(&directory.join("missing.toml")),
            Ok(Config::default())
        );
        // A directory cannot be read as a file.
        let error = Config::read(&directory).unwrap_err();
        assert_eq!(error.position, None);
        assert!(error.message.starts_with("it cannot be read"));

        let file = directory.join("config.toml");
        fs::write(&file, b"[font]\nfamily = \"a\xffb\"\n").unwrap();
        let error = Config::read(&file).unwrap_err();
        assert_eq!(error.path, file);
        assert_eq!(
            error.position,
            Some(Position {
                line: 2,
                column: 12
            })
        );
        assert_eq!(error.message, "the file is not UTF-8 text");
        assert_eq!(
            error.to_string(),
            format!("{}:2:12: the file is not UTF-8 text", file.display())
        );

        fs::write(&file, "[font]\nsize = 18\n").unwrap();
        assert_eq!(
            Config::read(&file).unwrap().font.size,
            Size::try_from(18.0).unwrap()
        );
        fs::remove_dir_all(&directory).unwrap();
    }

    #[test]
    fn the_file_is_in_the_xdg_config_home_or_in_dot_config() {
        let home = Some(PathBuf::from("/Users/me"));
        for (identity, folder) in [
            (Identity::Release, "lokyr"),
            (Identity::Development, "lokyr-dev"),
        ] {
            let path_in =
                |config_home: Option<OsString>, home| path_in(identity, config_home, home);
            assert_eq!(
                path_in(None, home.clone()),
                Some(PathBuf::from(format!(
                    "/Users/me/.config/{folder}/config.toml"
                )))
            );
            assert_eq!(
                path_in(Some("/tmp/xdg".into()), home.clone()),
                Some(PathBuf::from(format!("/tmp/xdg/{folder}/config.toml")))
            );
            // A relative or empty one is ignored.
            assert_eq!(
                path_in(Some("xdg".into()), home.clone()),
                path_in(None, home.clone())
            );
            assert_eq!(
                path_in(Some("".into()), home.clone()),
                path_in(None, home.clone())
            );
            assert_eq!(path_in(None, None), None);
            assert_eq!(path_in(None, Some(PathBuf::new())), None);
        }
    }

    #[test]
    fn the_plugins_sections_read_with_their_places_and_write_back() {
        let text = "[font]\nsize = 14\n\n[plugins.tabs]\nposition = \"top\"\ncolors = { active = \"red\", sizes = [1, 2.5] }\nwhen = 1979-05-27\n\n[plugins.links.look]\nunderline = true\n\n[[plugins.other.rows]]\nname = \"a\"\n";
        let config = parse(text).unwrap();
        let sections: Vec<(&str, serde_json::Value)> = config
            .plugins
            .sections()
            .map(|(namespace, section)| {
                (
                    namespace,
                    serde_json::Value::Object(section.values().clone()),
                )
            })
            .collect();
        assert_eq!(
            sections,
            [
                (
                    "links",
                    serde_json::json!({ "look": { "underline": true } })
                ),
                ("other", serde_json::json!({ "rows": [{ "name": "a" }] })),
                (
                    "tabs",
                    serde_json::json!({
                        "position": "top",
                        "colors": { "active": "red", "sizes": [1, 2.5] },
                        "when": "1979-05-27",
                    })
                ),
            ]
        );
        let tabs = config.plugins.get("tabs").unwrap();
        let place = |path: &[&str]| {
            let path: Vec<String> = path.iter().map(|&key| key.to_owned()).collect();
            tabs.place(&path).map(|place| (place.line, place.column))
        };
        assert_eq!(place(&[]), Some((4, 1)));
        assert_eq!(place(&["position"]), Some((5, 1)));
        assert_eq!(place(&["colors", "active"]), Some((6, 12)));
        assert_eq!(place(&["colors", "sizes", "1"]), Some((6, 40)));
        // A value without a place of its own tells its nearest key's.
        assert_eq!(place(&["colors", "missing"]), Some((6, 1)));
        assert_eq!(tabs.at(&["position".to_owned()]), "config.toml:5:1");
        // Written whole, the sections read back as the same, of other
        // places.
        let written = config.written(false);
        assert!(written.ends_with("\n[plugins.tabs]\ncolors = { active = \"red\", sizes = [1, 2.5] }\nposition = \"top\"\nwhen = \"1979-05-27\"\n"), "{written}");
        let again = parse(&written).unwrap();
        assert_eq!(again, config);
        assert_ne!(
            again.plugins.get("tabs").unwrap().place(&[]),
            tabs.place(&[])
        );
    }

    #[test]
    fn the_plugins_sections_are_tables_of_values_that_json_holds() {
        assert_eq!(
            parse("plugins = 1\n").unwrap_err().to_string(),
            "config.toml:1:11: `plugins` is a section, not a value"
        );
        // A value in a plugin's section's place, as a guess at turning it
        // off, refuses that section alone, at its place; the file reads,
        // and so do the other sections, an inline table among them.
        let config =
            parse("[font]\nsize = 14\n[plugins]\ntabs = false\nlinks = { underline = true }\n")
                .unwrap();
        assert_eq!(config.font.size.points(), 14.0);
        let tabs = config.plugins.get("tabs").unwrap();
        let (path, message) = tabs.unread().unwrap();
        assert_eq!(
            message,
            "`tabs = false` is a value, where a plugin's section is a table of its keys: `enabled = false` turns the plugin off"
        );
        assert_eq!(tabs.at(path), "config.toml:4:8");
        assert!(tabs.values().is_empty());
        let links = config.plugins.get("links").unwrap();
        assert!(links.unread().is_none());
        assert_eq!(links.values()["underline"], serde_json::Value::Bool(true));
        // A value that JSON does not hold refuses its section alone, as
        // the plugin's check tells at its place; the file reads, and so do
        // the other sections.
        let config = parse(
            "[font]\nsize = 14\n[plugins.tabs]\nfade = nan\nsizes = [1, inf]\n[plugins.other]\nx = 1\n",
        )
        .unwrap();
        assert_eq!(config.font.size.points(), 14.0);
        let tabs = config.plugins.get("tabs").unwrap();
        let (path, message) = tabs.unread().unwrap();
        assert_eq!(message, "`fade` is not a finite number");
        assert_eq!(tabs.at(path), "config.toml:4:1");
        assert!(config.plugins.get("other").unwrap().unread().is_none());
        // An array of sections in a plugin's section's place, named so.
        let config = parse("[[plugins.tabs]]\nx = 1\n").unwrap();
        let (_, message) = config.plugins.get("tabs").unwrap().unread().unwrap();
        assert!(
            message.starts_with("`[[plugins.tabs]]` is an array of sections, where"),
            "{message}"
        );
    }

    #[test]
    fn the_agents_are_known_by_their_programs_names_and_done_after_a_while() {
        let config =
            parse("[agents]\nprograms = [\"claude\", \"my-agent\"]\ndone-after = 1.5\n").unwrap();
        let names = |list: &[&str]| list.iter().map(|&name| name.to_owned()).collect::<Vec<_>>();
        // The first of the foreground's names that the list holds.
        assert_eq!(
            config.agents.agent_of(&names(&["node", "my-agent"])),
            Some("my-agent")
        );
        assert_eq!(config.agents.agent_of(&names(&["claude"])), Some("claude"));
        assert_eq!(config.agents.agent_of(&names(&["codex", "zsh"])), None);
        assert_eq!(
            config.agents.done_after.duration(),
            Duration::from_millis(1500)
        );
        assert!(config.agents.notify && config.agents.dock_badge);
        // The defaults, and a time out of its bounds.
        let default = AgentsConfig::default();
        assert_eq!(default.agent_of(&names(&["gemini"])), Some("gemini"));
        assert_eq!(default.done_after.duration(), Duration::from_secs(3));
        for wrong in ["0.1", "61", "nan"] {
            let error = parse(&format!("[agents]\ndone-after = {wrong}\n"))
                .unwrap_err()
                .to_string();
            assert!(error.contains("done"), "{wrong}: {error}");
        }
    }

    #[test]
    fn the_sections_keys_are_serde_s() {
        assert_eq!(
            keys::<Config>(),
            [
                "config_version",
                "font",
                "text",
                "cursor",
                "window",
                "quick-terminal",
                "interface",
                "slots",
                "terminal",
                "scrollback",
                "keyboard",
                "clipboard",
                "links",
                "bell",
                "notifications",
                "agents",
                "sessions",
                "theme",
                "app",
                "updates",
                "debug",
                "keys",
                "triggers",
                "plugins"
            ]
        );
        assert_eq!(
            keys::<AgentsConfig>(),
            ["programs", "done-after", "notify", "dock-badge"]
        );
        assert_eq!(keys::<ThemeConfig>(), ["light", "dark", "minimum-contrast"]);
        assert_eq!(
            keys::<LinksConfig>(),
            ["urls", "files", "search-engine", "editor"]
        );
        assert_eq!(
            keys::<ScrollbackConfig>(),
            ["scroll-on-output", "limit", "budget"]
        );
        assert_eq!(
            keys::<TerminalConfig>(),
            [
                "term",
                "unicode-widths",
                "ambiguous-width",
                "normalization",
                "shell-integration",
                "ssh-integration",
                "ssh-hosts-ignored",
                "tmux-integration",
                "image-memory"
            ]
        );
        assert_eq!(
            keys::<ClipboardConfig>(),
            ["read", "confirm-paste", "copy-on-select"]
        );
        assert_eq!(
            keys::<BellConfig>(),
            ["sound", "flash", "bounce", "mark-title"]
        );
        assert_eq!(keys::<NotificationsConfig>(), ["long-command"]);
        assert_eq!(
            keys::<KeyboardConfig>(),
            ["option-as-meta", "press-and-hold"]
        );
        assert_eq!(
            keys::<AppConfig>(),
            [
                "icon",
                "language",
                "appearance",
                "quit-after-last-window-closed",
                "restore-windows",
                "restore-scrollback"
            ]
        );
        assert_eq!(OptionAsMeta::default().sides(), (false, false));
        assert_eq!(OptionAsMeta::Both.sides(), (true, true));
        assert_eq!(
            keys::<WindowConfig>(),
            [
                "columns",
                "rows",
                "remember-frame",
                "close-on-exit",
                "start-directory",
                "new-directory",
                "padding-x",
                "padding-y",
                "gutter",
                "scrollbar",
                "smooth-scroll",
                "animations",
                "background-opacity",
                "background-blur",
                "background-image",
                "background-image-fit",
                "background-image-opacity",
                "title-size",
                "title-shortcut",
                "opaque-titlebar"
            ]
        );
        assert_eq!(
            keys::<CursorConfig>(),
            [
                "shape",
                "blink",
                "thickness",
                "length",
                "blink-interval",
                "blink-timeout",
                "smooth-blink",
                "fade-in",
                "fade-in-curve",
                "visible",
                "fade-out",
                "fade-out-curve",
                "hidden",
                "movement",
                "trail",
                "guide",
                "hdr",
                "hdr-brightness",
                "click-to-move"
            ]
        );
        let font = keys::<FontConfig>();
        assert_eq!(font.len(), 15);
        assert_eq!(
            keys::<TextConfig>(),
            [
                "bold",
                "italic",
                "ansi-colors",
                "bold-is-bright",
                "blink",
                "faint-opacity"
            ]
        );
        assert_eq!(keys::<InterfaceConfig>(), ["font-family", "font-size"]);
        assert!(font.contains(&"bold-italic-style"));
        assert!(font.contains(&"non-ascii-family"));
        assert!(font.contains(&"builtin-powerline"));
        assert!(font.contains(&"system-weight"));
    }

    /// The complete example of the configuration's guide reads, and holds
    /// every key that the file can have, so that the example keeps up with
    /// the keys.
    #[test]
    fn the_guide_s_complete_example_reads_and_has_every_key() {
        let guide = include_str!("../../../docs/CONFIGURATION.md");
        let example = guide
            .split_once("### A complete example")
            .and_then(|(_, rest)| rest.split_once("```toml\n"))
            .and_then(|(_, rest)| rest.split_once("```"))
            .map(|(example, _)| example)
            .expect("the guide has a complete example");
        parse(example).expect("the complete example reads");
        let document: Document<String> = example.parse().unwrap();
        let root = document.as_table();
        // The plugins' sections hold their plugins' keys, which no built-in
        // plugin has yet: the example shows their form in a comment.
        // The sections that are plugins' now, which the example has in
        // theirs.
        let moved = |key: &str| MOVED.iter().any(|(section, _)| *section == key);
        for key in keys::<Config>()
            .iter()
            .filter(|key| **key != "plugins" && !moved(key))
        {
            assert!(root.contains_key(key), "`{key}` is in the complete example");
        }
        assert!(example.contains("\n# [plugins.<namespace>]\n"));
        for (section, keys) in sections() {
            let table = root[section].as_table().expect("a section");
            for key in keys {
                assert!(
                    table.contains_key(key),
                    "`{key}` of `[{section}]` is in the complete example"
                );
            }
        }
    }

    #[test]
    fn a_family_set_comments_out_the_styles_that_it_lacks_where_they_were() {
        let root = std::env::temp_dir().join(format!("lokyr-hide-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        let text = concat!(
            "[font]\n",
            "family = \"GohuFont 11 Nerd Font Mono\"\n",
            "# non-ascii-family = \"Hiragino Sans\"\n",
            "style = \"Medium\"\n",
            "# bold-style = \"Bold\"\n",
            "size = 18\n",
            "italic-style = \"Oblique\"\n",
            "\n",
            "[window]\n",
            "padding-x = 4\n",
        );
        fs::write(&file, text).unwrap();
        set_string_hiding(
            &file,
            "font",
            ("family", "Menlo"),
            &["style", "italic-style", "bold-style"],
        )
        .unwrap();
        let written = fs::read_to_string(&file).unwrap();
        assert_eq!(
            written,
            concat!(
                "[font]\n",
                "family = \"Menlo\"\n",
                "# non-ascii-family = \"Hiragino Sans\"\n",
                "# style = \"Medium\"\n",
                "# bold-style = \"Bold\"\n",
                "size = 18\n",
                "# italic-style = \"Oblique\"\n",
                "\n",
                "[window]\n",
                "padding-x = 4\n",
            )
        );
        let config = Config::read(&file).unwrap();
        assert_eq!(config.font.family.unwrap().as_str(), "Menlo");
        assert_eq!(config.font.style, None);
        // The last section's last key, at the file's end.
        fs::write(&file, "[font]\nfamily = \"A\"\nstyle = \"Medium\"\n").unwrap();
        set_string_hiding(&file, "font", ("family", "B"), &["style"]).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "[font]\nfamily = \"B\"\n# style = \"Medium\"\n"
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn a_key_set_in_the_file_keeps_the_rest_of_it() {
        let root = std::env::temp_dir().join(format!("lokyr-set-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        // Into a section that the file has, its comments kept.
        let file = root.join("config.toml");
        let text = "# mine\n[clipboard]\nread = \"ask\"   # asks\n\n[font]\nsize = 14\n";
        fs::write(&file, text).unwrap();
        set_string(&file, "clipboard", "confirm-paste", "never").unwrap();
        let written = fs::read_to_string(&file).unwrap();
        assert!(
            written.starts_with("# mine\n[clipboard]\nread = \"ask\"   # asks\n"),
            "{written}"
        );
        let config = Config::read(&file).unwrap();
        assert_eq!(config.clipboard.confirm_paste, ConfirmPaste::Never);
        assert_eq!(config.font.size.points(), 14.0);
        // Again, in place.
        set_string(&file, "clipboard", "confirm-paste", "always").unwrap();
        assert_eq!(
            fs::read_to_string(&file)
                .unwrap()
                .matches("confirm-paste")
                .count(),
            1
        );
        // Into a section that it lacks, after the comments at its end, and
        // an inline one.
        for (text, written) in [
            ("# mine\n", "# mine\n\n[links]\nurls = \"open\"\n"),
            (
                "[font]\nsize = 14\n\n# [bell]\n# sound = true\n",
                "[font]\nsize = 14\n\n# [bell]\n# sound = true\n\n[links]\nurls = \"open\"\n",
            ),
            ("\n\n", "\n[links]\nurls = \"open\"\n"),
            (
                "[font]\nsize = 14\n\n\n",
                "[font]\nsize = 14\n\n[links]\nurls = \"open\"\n",
            ),
        ] {
            fs::write(&file, text).unwrap();
            set_string(&file, "links", "urls", "open").unwrap();
            assert_eq!(fs::read_to_string(&file).unwrap(), written, "{text:?}");
        }
        fs::write(&file, "[font]\nsize = 14\n").unwrap();
        set_string(&file, "clipboard", "confirm-paste", "never").unwrap();
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .ends_with("[clipboard]\nconfirm-paste = \"never\"\n")
        );
        fs::write(&file, "clipboard = { read = \"ask\" }\n").unwrap();
        set_string(&file, "clipboard", "confirm-paste", "never").unwrap();
        let config = Config::read(&file).unwrap();
        assert_eq!(
            (config.clipboard.read, config.clipboard.confirm_paste),
            (ClipboardRead::Ask, ConfirmPaste::Never)
        );
        // A file that is not there, with its directory.
        let new = root.join("dir").join("config.toml");
        set_string(&new, "clipboard", "confirm-paste", "never").unwrap();
        assert_eq!(
            fs::read_to_string(&new).unwrap(),
            "config_version = 1\n\n[clipboard]\nconfirm-paste = \"never\"\n"
        );
        // Through a link, which stays one.
        let target = root.join("dotfiles.toml");
        fs::write(&target, "[font]\nsize = 14\n").unwrap();
        let link = root.join("linked.toml");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        set_string(&link, "clipboard", "confirm-paste", "never").unwrap();
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert!(
            fs::read_to_string(&target)
                .unwrap()
                .contains("confirm-paste")
        );
        // The permissions of the file are kept.
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&target, fs::Permissions::from_mode(0o600)).unwrap();
        set_string(&link, "clipboard", "read", "ask").unwrap();
        assert_eq!(
            fs::metadata(&target).unwrap().permissions().mode() & 0o777,
            0o600
        );
        // A file with an error is left as it is.
        fs::write(&file, "[font]\nsise = 14\n").unwrap();
        let error = set_string(&file, "clipboard", "confirm-paste", "never").unwrap_err();
        assert_eq!(error.position, Some(Position { line: 2, column: 1 }));
        assert_eq!(fs::read_to_string(&file).unwrap(), "[font]\nsise = 14\n");
        // So is a value that the parser refuses, past its bound or not one
        // of its key's values.
        fs::write(&file, "[font]\nsize = 14\n").unwrap();
        let long = "M".repeat(257);
        let error = set_string(&file, "font", "family", &long).unwrap_err();
        assert!(
            error.message.contains("256 characters at most"),
            "{error:?}"
        );
        assert!(set_string(&file, "clipboard", "confirm-paste", "sometimes").is_err());
        assert!(set_string(&file, "font", "family", "").is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "[font]\nsize = 14\n");
        // And no file of its own is left beside it.
        let left: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .filter_map(|entry| {
                let name = entry.ok()?.file_name().into_string().ok()?;
                name.ends_with(".new").then_some(name)
            })
            .collect();
        assert!(left.is_empty(), "{left:?}");
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_key_set_again_keeps_its_comments() {
        let root = std::env::temp_dir().join(format!("lokyr-set-kept-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        // The comments above the key, and the one after its value, as the
        // guide's example and the written config's documents have them.
        let text = concat!(
            "[clipboard]\n",
            "# Whether a paste with line breaks asks first.\n",
            "# auto | always | never\n",
            "confirm-paste = \"always\"   # I want to see them\n",
            "read = \"ask\"\n",
        );
        fs::write(&file, text).unwrap();
        set_string(&file, "clipboard", "confirm-paste", "never").unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            text.replace("\"always\"", "\"never\"")
        );
        // In an inline table too.
        fs::write(
            &file,
            "clipboard = { read = \"ask\", confirm-paste = \"auto\" }\n",
        )
        .unwrap();
        set_string(&file, "clipboard", "confirm-paste", "never").unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "clipboard = { read = \"ask\", confirm-paste = \"never\" }\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_plugin_turned_off_and_on_in_the_file_keeps_the_rest_of_it() {
        let root = std::env::temp_dir().join(format!("lokyr-enabled-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        // Into the plugin's section, its comments and its other keys kept.
        let text = concat!(
            "# mine\n",
            "[font]\nsize = 14\n\n",
            "[plugins.tabs]\n",
            "# The bar's look.\n",
            "style = \"unified\"   # mine\n",
        );
        fs::write(&file, text).unwrap();
        set_plugin_enabled(&file, "tabs", false, true).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            format!("{text}enabled = false\n")
        );
        let config = Config::read(&file).unwrap();
        assert_eq!(config.font.size.points(), 14.0);
        // On again: the key goes, as on is its default, and its section
        // with it, of nothing else; of other keys or comments of its own,
        // the section stays.
        for (text, written) in [
            (
                "[font]\nsize = 14\n\n[plugins.tabs]\nenabled = false   # for now\n",
                "[font]\nsize = 14\n",
            ),
            (
                "[plugins.tabs]\nstyle = \"unified\"\nenabled = true\n",
                "[plugins.tabs]\nstyle = \"unified\"\n",
            ),
            (
                "# The bar.\n[plugins.tabs]\nenabled = false\n",
                "# The bar.\n[plugins.tabs]\n",
            ),
            ("[font]\nsize = 14\n", "[font]\nsize = 14\n"),
            (
                "[plugins.tabs]\nstyle = \"unified\"\n",
                "[plugins.tabs]\nstyle = \"unified\"\n",
            ),
        ] {
            fs::write(&file, text).unwrap();
            set_plugin_enabled(&file, "tabs", true, true).unwrap();
            assert_eq!(fs::read_to_string(&file).unwrap(), written, "{text:?}");
            Config::read(&file).unwrap();
        }
        // A plugin off of no key: on, its key `true`; off, the key gone.
        fs::write(&file, "[font]\nsize = 14\n").unwrap();
        set_plugin_enabled(&file, "blocks", true, false).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "[font]\nsize = 14\n\n[plugins.blocks]\nenabled = true\n"
        );
        set_plugin_enabled(&file, "blocks", false, false).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "[font]\nsize = 14\n");
        // A section that the file lacks goes at its end, after its last
        // comments, beside another plugin's.
        for (text, written) in [
            ("# mine\n", "# mine\n\n[plugins.snap]\nenabled = false\n"),
            (
                "[plugins.tabs]\nstyle = \"unified\"\n\n# [bell]\n# sound = true\n",
                "[plugins.tabs]\nstyle = \"unified\"\n\n# [bell]\n# sound = true\n\n[plugins.snap]\nenabled = false\n",
            ),
            ("", "[plugins.snap]\nenabled = false\n"),
        ] {
            fs::write(&file, text).unwrap();
            set_plugin_enabled(&file, "snap", false, true).unwrap();
            assert_eq!(fs::read_to_string(&file).unwrap(), written, "{text:?}");
        }
        // Where the plugins' sections come earlier, a new one goes after
        // the last of them, the file's last comments staying at its end.
        fs::write(
            &file,
            "[plugins.tabs]\nstyle = \"unified\"\n\n[window]\npadding-x = 4\n\n# the end\n",
        )
        .unwrap();
        set_plugin_enabled(&file, "snap", false, true).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "[plugins.tabs]\nstyle = \"unified\"\n\n[plugins.snap]\nenabled = false\n\n[window]\npadding-x = 4\n\n# the end\n"
        );
        // On again, the key's comments stay: on its next key, or after the
        // header, which stays; and so does a section of a commented key
        // after it, but not the next section's own comments nor the file's
        // last ones, a blank line apart.
        for (text, written) in [
            (
                "[plugins.tabs]\n# off for now\nenabled = false\nstyle = \"unified\"\n",
                "[plugins.tabs]\n# off for now\nstyle = \"unified\"\n",
            ),
            (
                "[plugins.tabs]\n# off for now\nenabled = false\n\n[window]\npadding-x = 4\n",
                "[plugins.tabs]\n# off for now\n\n[window]\npadding-x = 4\n",
            ),
            (
                "[plugins.tabs]\n# off for now\nenabled = false\n",
                "[plugins.tabs]\n# off for now\n",
            ),
            (
                "[plugins.tabs]\nenabled = false\n# style = \"unified\"\n\n[window]\npadding-x = 4\n",
                "[plugins.tabs]\n# style = \"unified\"\n\n[window]\npadding-x = 4\n",
            ),
            (
                "[plugins.tabs]\nenabled = false\n# style = \"unified\"\n",
                "[plugins.tabs]\n# style = \"unified\"\n",
            ),
            (
                "[font]\nsize = 14\n\n[plugins.tabs]\nenabled = false\n\n# The window.\n[window]\npadding-x = 4\n",
                "[font]\nsize = 14\n\n# The window.\n[window]\npadding-x = 4\n",
            ),
            (
                "[font]\nsize = 14\n\n[plugins.tabs]\nenabled = false\n\n# the end\n",
                "[font]\nsize = 14\n\n# the end\n",
            ),
        ] {
            fs::write(&file, text).unwrap();
            set_plugin_enabled(&file, "tabs", true, true).unwrap();
            assert_eq!(fs::read_to_string(&file).unwrap(), written, "{text:?}");
            Config::read(&file).unwrap();
        }
        // In an inline table too.
        fs::write(&file, "plugins = { snap = { enabled = true } }\n").unwrap();
        set_plugin_enabled(&file, "snap", false, true).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "plugins = { snap = { enabled = false } }\n"
        );
        set_plugin_enabled(&file, "snap", true, true).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "plugins = {}\n");
        fs::write(&file, "plugins = { snap = { enabled = true } }\n").unwrap();
        set_plugin_enabled(&file, "snap", false, true).unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "plugins = { snap = { enabled = false } }\n"
        );
        // A file that does not read is left as it is.
        fs::write(&file, "[font]\nsize = \"big\"\n").unwrap();
        assert!(set_plugin_enabled(&file, "snap", false, true).is_err());
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            "[font]\nsize = \"big\"\n"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_key_of_any_section_is_written_and_taken_away_of_the_file_s_comments_kept() {
        let root = std::env::temp_dir().join(format!("lokyr-set-value-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        let text = concat!(
            "# mine\n",
            "[font]\n",
            "# The size.\n",
            "size = 14   # big enough\n",
            "\n",
            "[plugins.tabs]\n",
            "style = \"unified\"\n",
            "\n",
            "# the end\n",
        );
        fs::write(&file, text).unwrap();
        // A key of its own, of its comments; a boolean of a section that
        // the file lacks, at its end, before its last comments.
        set_value(&file, &["font"], "size", Some(toml_edit::Value::from(16))).unwrap();
        set_value(
            &file,
            &["window"],
            "opaque-titlebar",
            Some(toml_edit::Value::from(true)),
        )
        .unwrap();
        // A plugin's key, beside its own; a number of a fraction.
        set_value(
            &file,
            &["plugins", "tabs"],
            "column-width",
            Some(toml_edit::Value::from(240)),
        )
        .unwrap();
        set_value(
            &file,
            &["font"],
            "line-height",
            Some(toml_edit::Value::from(1.2)),
        )
        .unwrap();
        assert_eq!(
            fs::read_to_string(&file).unwrap(),
            concat!(
                "# mine\n",
                "[font]\n",
                "# The size.\n",
                "size = 16   # big enough\n",
                "line-height = 1.2\n",
                "\n",
                "[plugins.tabs]\n",
                "style = \"unified\"\n",
                "column-width = 240\n",
                "\n",
                "# the end\n",
                "\n",
                "[window]\n",
                "opaque-titlebar = true\n",
            )
        );
        let config = Config::read(&file).unwrap();
        assert_eq!(config.font.size.points(), 16.0);
        // Taken away, back to its default: its comments on the next key.
        set_value(&file, &["font"], "size", None).unwrap();
        assert!(
            fs::read_to_string(&file)
                .unwrap()
                .contains("[font]\n# The size.\nline-height = 1.2\n"),
            "{}",
            fs::read_to_string(&file).unwrap()
        );
        // A key not there leaves the file as it is; a value that the parser
        // refuses is not written.
        let before = fs::read_to_string(&file).unwrap();
        set_value(&file, &["font"], "size", None).unwrap();
        assert!(set_value(&file, &["font"], "size", Some(toml_edit::Value::from(1000))).is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), before);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn the_triggers_table_is_written_at_the_file_s_root_of_a_table_each() {
        let root = std::env::temp_dir().join(format!("lokyr-set-triggers-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        fs::write(
            &file,
            concat!(
                "[font]\n",
                "size = 14\n",
                "\n",
                "# A build's errors.\n",
                "[triggers.errors]\n",
                "pattern = 'error:'   # the compiler's\n",
                "action = \"highlight\"\n",
                "\n",
                "[triggers.answer]\n",
                "pattern = 'Continue\\?'\n",
                "action = \"command\"\n",
                "command = \"pane.send-text\"\n",
                "args = { text = \"n\" }\n",
                "\n",
                "# the end\n",
            ),
        )
        .unwrap();
        let fields = |pairs: &[(&str, toml_edit::Value)]| {
            let mut fields = toml_edit::InlineTable::new();
            for (name, value) in pairs {
                fields.insert(*name, value.clone());
            }
            toml_edit::Value::InlineTable(fields)
        };
        let write = |entries: &[(&str, toml_edit::Value)]| {
            let value = (!entries.is_empty()).then(|| fields(entries));
            set_value(&file, &[], "triggers", value).unwrap();
            fs::read_to_string(&file).unwrap()
        };
        let mut args = toml_edit::InlineTable::new();
        args.insert("text", "n".into());
        let answer = fields(&[
            ("pattern", "Continue\\?".into()),
            ("action", "command".into()),
            ("command", "pane.send-text".into()),
            ("args", toml_edit::Value::InlineTable(args)),
        ]);
        // A field changed in place, its comment and the entry's kept, the
        // other's arguments kept; a new trigger, a table of its own.
        let text = write(&[
            (
                "errors",
                fields(&[("pattern", "error:".into()), ("action", "mark".into())]),
            ),
            ("answer", answer.clone()),
            (
                "done",
                fields(&[("pattern", "^Done".into()), ("action", "notify".into())]),
            ),
        ]);
        assert!(text.contains("# A build's errors.\n[triggers.errors]\npattern = 'error:'   # the compiler's\naction = \"mark\"\n"), "{text}");
        assert!(text.contains("args = { text = \"n\" }"), "{text}");
        assert!(
            text.contains("\n[triggers.done]\npattern = \"^Done\"\naction = \"notify\"\n"),
            "{text}"
        );
        assert!(text.starts_with("[font]\nsize = 14\n"), "{text}");
        let config = Config::parse(&text, &file).unwrap();
        let names: Vec<&str> = config.triggers.iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["answer", "done", "errors"]);
        // A trigger removed, then one renamed in place, as the page does
        // one at a time.
        let errors = fields(&[("pattern", "error:".into()), ("action", "mark".into())]);
        let text = write(&[("errors", errors.clone()), ("answer", answer.clone())]);
        assert!(!text.contains("[triggers.done]"), "{text}");
        let text = write(&[("failures", errors), ("answer", answer.clone())]);
        assert!(
            text.contains("# A build's errors.\n[triggers.failures]\n"),
            "{text}"
        );
        // None: the triggers go, the rest stays.
        let text = write(&[]);
        assert!(!text.contains("[triggers"), "{text}");
        assert!(text.starts_with("[font]\nsize = 14\n"), "{text}");
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_write_of_the_triggers_of_an_inline_table_keeps_its_refused_ones() {
        let root = std::env::temp_dir().join(format!("lokyr-set-inline-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        // A refused trigger, whose pattern does not read, and one that
        // holds, in a table that the file writes inline.
        fs::write(
            &file,
            "triggers = { bad = { pattern = '(', action = \"highlight\" }, ok = { pattern = 'error:', action = \"highlight\" } }\n",
        )
        .unwrap();
        let config = Config::parse(&fs::read_to_string(&file).unwrap(), &file).unwrap();
        let names: Vec<&str> = config.triggers.iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["ok"]);
        let mut ok = toml_edit::InlineTable::new();
        ok.insert("pattern", "error:".into());
        ok.insert("action", "highlight".into());
        ok.insert("enabled", false.into());
        let mut entries = toml_edit::InlineTable::new();
        entries.insert("ok", ok.into());
        set_value(&file, &[], "triggers", Some(entries.into())).unwrap();
        let text = fs::read_to_string(&file).unwrap();
        // The refused one kept as it was, the other changed, inline still.
        assert!(
            text.starts_with(
                "triggers = { bad = { pattern = '(', action = \"highlight\" }, ok = {"
            ),
            "{text}"
        );
        assert!(text.contains("enabled = false"), "{text}");
        let config = Config::parse(&text, &file).unwrap();
        assert!(!config.triggers.iter().any(|(_, trigger)| trigger.enabled));
        assert_eq!(config.triggers_told.len(), 1, "{:?}", config.triggers_told);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_write_of_the_triggers_keeps_the_refused_ones_and_adds_no_default() {
        let root = std::env::temp_dir().join(format!("lokyr-set-refused-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        // A trigger whose pattern does not read, refused, of its comment;
        // and one that holds.
        let refused = "# Half typed.\n[triggers.bad]\npattern = '('\naction = \"highlight\"\n";
        fs::write(
            &file,
            format!("{refused}\n[triggers.ok]\npattern = 'error:'\naction = \"highlight\"\n"),
        )
        .unwrap();
        let config = Config::parse(&fs::read_to_string(&file).unwrap(), &file).unwrap();
        let names: Vec<&str> = config.triggers.iter().map(|(name, _)| name).collect();
        assert_eq!(names, ["ok"]);
        let fields = |pairs: &[(&str, toml_edit::Value)]| {
            let mut fields = toml_edit::InlineTable::new();
            for (name, value) in pairs {
                fields.insert(*name, value.clone());
            }
            toml_edit::Value::InlineTable(fields)
        };
        let write = |entries: &[(&str, toml_edit::Value)]| {
            let value = (!entries.is_empty()).then(|| fields(entries));
            set_value(&file, &[], "triggers", value).unwrap();
            fs::read_to_string(&file).unwrap()
        };
        // As the settings give it: every field, the defaults too.
        let ok = |enabled: bool| {
            fields(&[
                ("pattern", "error:".into()),
                ("action", "highlight".into()),
                ("case", "smart".into()),
                ("enabled", enabled.into()),
                ("color", "trigger.highlight".into()),
            ])
        };
        // A toggle of the other: the refused one kept, of its comment; the
        // defaults that the entry lacked left out, the changed one written.
        let text = write(&[("ok", ok(false))]);
        assert!(text.starts_with(refused), "{text}");
        assert!(
            text.ends_with(
                "[triggers.ok]\npattern = 'error:'\naction = \"highlight\"\nenabled = false\n"
            ),
            "{text}"
        );
        // The default again, which the entry holds now, in place.
        let text = write(&[("ok", ok(true))]);
        assert!(text.contains("enabled = true\n"), "{text}");
        // A new one beside a single refused: no rename in place of it.
        let new = fields(&[("pattern", "^Done".into()), ("action", "notify".into())]);
        let text = write(&[("ok", ok(true)), ("done", new)]);
        assert!(text.starts_with(refused), "{text}");
        assert!(text.contains("[triggers.done]\n"), "{text}");
        // None that the settings show: the refused one stays alone.
        let text = write(&[]);
        assert_eq!(text, refused);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn a_table_of_entries_is_written_entry_by_entry_in_the_file_s_form() {
        let root = std::env::temp_dir().join(format!("lokyr-set-entries-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        let file = root.join("config.toml");
        fs::write(
            &file,
            concat!(
                "[plugins.links]\n",
                "alphabet = \"asdf\"\n",
                "\n",
                "# Jira's tickets.\n",
                "[plugins.links.hints.jira]\n",
                "pattern = 'TVUI-\\d+'   # the ticket\n",
                "url = \"https://jira.example.com/browse/$0\"\n",
                "\n",
                "[plugins.links.hints.uuids]\n",
                "pattern = '[0-9a-f]{8}'\n",
                "\n",
                "# the end\n",
            ),
        )
        .unwrap();
        let entry = |pattern: &str, url: Option<&str>| {
            let mut fields = toml_edit::InlineTable::new();
            fields.insert("pattern", pattern.into());
            if let Some(url) = url {
                fields.insert("url", url.into());
            }
            toml_edit::Value::InlineTable(fields)
        };
        let write = |entries: &[(&str, toml_edit::Value)]| {
            let mut table = toml_edit::InlineTable::new();
            for (name, fields) in entries {
                table.insert(*name, fields.clone());
            }
            set_value(
                &file,
                &["plugins", "links"],
                "hints",
                Some(toml_edit::Value::InlineTable(table)),
            )
            .unwrap();
            fs::read_to_string(&file).unwrap()
        };
        let jira = entry(r"TVUI-\d+", Some("https://jira.example.com/browse/$0"));
        // A field changed in place, its comment and the entry's kept; a new
        // entry after the others, before the file's last comments.
        let text = write(&[
            ("jira", jira.clone()),
            (
                "uuids",
                entry("[0-9a-f]{8}", Some("https://example.com/$0")),
            ),
            ("editor", entry(r"PROJ-\d+", None)),
        ]);
        assert_eq!(
            text,
            concat!(
                "[plugins.links]\n",
                "alphabet = \"asdf\"\n",
                "\n",
                "# Jira's tickets.\n",
                "[plugins.links.hints.jira]\n",
                "pattern = 'TVUI-\\d+'   # the ticket\n",
                "url = \"https://jira.example.com/browse/$0\"\n",
                "\n",
                "[plugins.links.hints.uuids]\n",
                "pattern = '[0-9a-f]{8}'\n",
                "url = \"https://example.com/$0\"\n",
                "\n",
                "[plugins.links.hints.editor]\n",
                "pattern = 'PROJ-\\d+'\n",
                "\n",
                "# the end\n",
            ),
            "{text}"
        );
        // An entry renamed keeps its place and its comments; one taken
        // away goes with its table.
        let text = write(&[
            ("tickets", jira.clone()),
            ("editor", entry(r"PROJ-\d+", None)),
            (
                "uuids",
                entry("[0-9a-f]{8}", Some("https://example.com/$0")),
            ),
        ]);
        assert!(
            text.starts_with(concat!(
                "[plugins.links]\n",
                "alphabet = \"asdf\"\n",
                "\n",
                "# Jira's tickets.\n",
                "[plugins.links.hints.tickets]\n",
                "pattern = 'TVUI-\\d+'   # the ticket\n",
            )),
            "{text}"
        );
        let text = write(&[("tickets", jira.clone())]);
        assert!(
            !text.contains("uuids") && !text.contains("editor"),
            "{text}"
        );
        assert!(text.ends_with("\n# the end\n"), "{text}");
        let config = Config::read(&file).unwrap();
        let hints = config
            .plugins
            .get("links")
            .and_then(|links| links.values().get("hints").cloned());
        assert_eq!(
            hints,
            Some(serde_json::json!({
                "tickets": { "pattern": r"TVUI-\d+", "url": "https://jira.example.com/browse/$0" }
            }))
        );
        // An inline table stays inline.
        fs::write(
            &file,
            "[plugins.links]\nhints = { jira = { pattern = 'A-\\d+' } }\n",
        )
        .unwrap();
        let text = write(&[("jira", entry(r"A-\d+", Some("https://a.example/$0")))]);
        assert!(text.starts_with("[plugins.links]\nhints = {"), "{text}");
        assert!(text.contains("https://a.example/$0"), "{text}");
        // An inline table of several lines merged, its comments and its
        // values' texts kept.
        fs::write(
            &file,
            concat!(
                "[plugins.links]\n",
                "hints = {\n",
                "  # jira's\n",
                "  jira = { pattern = 'A-\\d+' },\n",
                "  uu = { pattern = 'U' }, # the uuids\n",
                "}\n",
            ),
        )
        .unwrap();
        let text = write(&[
            ("jira", entry(r"A-\d+", None)),
            ("uu", entry("U", None)),
            ("zz", entry("Z", None)),
        ]);
        assert!(
            text.contains("  # jira's\n  jira = { pattern = 'A-\\d+' },"),
            "{text}"
        );
        assert!(text.contains("uu = { pattern = 'U' }"), "{text}");
        assert!(text.contains("# the uuids"), "{text}");
        assert!(text.contains("zz = { pattern = \"Z\" }"), "{text}");
        // Inline entries under a header: a rename at its place, its comment
        // kept; a new entry inline too.
        fs::write(
            &file,
            concat!(
                "[plugins.links.hints]\n",
                "# jira's\n",
                "jira = { pattern = 'A' } # c\n",
                "# uu's\n",
                "uu = { pattern = 'U' }\n",
            ),
        )
        .unwrap();
        let text = write(&[("tickets", entry("A", None)), ("uu", entry("U", None))]);
        assert_eq!(
            text,
            concat!(
                "[plugins.links.hints]\n",
                "# jira's\n",
                "tickets = { pattern = 'A' } # c\n",
                "# uu's\n",
                "uu = { pattern = 'U' }\n",
            )
        );
        let text = write(&[
            ("tickets", entry("A", None)),
            ("uu", entry("U", None)),
            ("zz", entry("Z", None)),
        ]);
        assert!(
            text.ends_with("uu = { pattern = 'U' }\nzz = { pattern = \"Z\" }\n"),
            "{text}"
        );
        // Dotted entries: a rename at its place, a new entry dotted too.
        fs::write(
            &file,
            concat!(
                "[plugins.links]\n",
                "hints.jira.pattern = 'A'   # mine\n",
                "hints.uu.pattern = 'U'\n",
            ),
        )
        .unwrap();
        write(&[("tickets", entry("A", None)), ("uu", entry("U", None))]);
        let text = write(&[
            ("tickets", entry("A", None)),
            ("uu", entry("U", None)),
            ("zz", entry("Z", None)),
        ]);
        assert_eq!(
            text,
            concat!(
                "[plugins.links]\n",
                "hints.tickets.pattern = 'A'   # mine\n",
                "hints.uu.pattern = 'U'\n",
                "hints.zz.pattern = \"Z\"\n",
            ),
            "{text}"
        );
        // A file of no such section takes each entry as a table of its own.
        fs::write(&file, "config_version = 1\n").unwrap();
        let text = write(&[("jira", jira)]);
        assert!(
            text.contains("[plugins.links.hints.jira]\npattern = "),
            "{text}"
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_link_to_a_config_not_there_yet_stays_a_link() {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join(format!("lokyr-set-link-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(&root).unwrap();
        // An absolute link, and a relative one, to a file of a directory
        // that does not exist yet, as dotfiles not cloned yet.
        let absolute = root.join("absolute.toml");
        symlink(root.join("dotfiles/lokyr/config.toml"), &absolute).unwrap();
        let relative = root.join("relative.toml");
        symlink("other/config.toml", &relative).unwrap();
        for (link, target) in [
            (&absolute, root.join("dotfiles/lokyr/config.toml")),
            (&relative, root.join("other/config.toml")),
        ] {
            set_string(link, "links", "urls", "open").unwrap();
            assert!(fs::symlink_metadata(link).unwrap().file_type().is_symlink());
            assert!(
                fs::read_to_string(&target)
                    .unwrap()
                    .contains("urls = \"open\"")
            );
        }
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_config_is_made_of_the_template_where_there_is_none() {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join(format!("lokyr-make-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        // With its directory, which is not there yet.
        let path = root.join("lokyr/config.toml");
        assert_eq!(make(&path), Ok(true));
        assert_eq!(fs::read_to_string(&path).unwrap(), Config::template());
        // A file that is there stays as it is.
        fs::write(&path, "[font]\nsize = 14\n").unwrap();
        assert_eq!(make(&path), Ok(false));
        assert_eq!(fs::read_to_string(&path).unwrap(), "[font]\nsize = 14\n");
        // Through a link to a file not there yet, which stays a link.
        let link = root.join("linked.toml");
        symlink(root.join("dotfiles/config.toml"), &link).unwrap();
        assert_eq!(make(&link), Ok(true));
        assert!(
            fs::symlink_metadata(&link)
                .unwrap()
                .file_type()
                .is_symlink()
        );
        assert_eq!(
            fs::read_to_string(root.join("dotfiles/config.toml")).unwrap(),
            Config::template()
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn a_write_that_fails_leaves_no_file_of_its_own() {
        let root = std::env::temp_dir().join(format!("lokyr-set-fail-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        // A directory with a file in it, which no file can be renamed
        // over.
        fs::create_dir_all(root.join("config.toml")).unwrap();
        fs::write(root.join("config.toml/inside"), "").unwrap();
        assert!(write_whole(&root.join("config.toml"), "x").is_err());
        let names: Vec<_> = fs::read_dir(&root)
            .unwrap()
            .map(|entry| entry.unwrap().file_name())
            .collect();
        assert_eq!(names, ["config.toml"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn links_read_what_a_url_and_a_file_do() {
        for (urls, url) in [("ask", OpenUrl::Ask), ("open", OpenUrl::Open)] {
            for (files, file) in [
                ("ask", OpenFile::Ask),
                ("open", OpenFile::Open),
                ("reveal", OpenFile::Reveal),
            ] {
                let config = parse(&format!(
                    "[links]\nurls = \"{urls}\"\nfiles = \"{files}\"\n"
                ))
                .unwrap();
                assert_eq!((config.links.urls, config.links.files), (url, file));
            }
        }
        let links = Config::default().links;
        assert_eq!((links.urls, links.files), (OpenUrl::Ask, OpenFile::Ask));
        let error = parse("[links]\nurls = \"reveal\"\n").unwrap_err();
        assert_eq!(error.position, Some(Position { line: 2, column: 8 }));
    }

    #[test]
    fn confirm_paste_reads_its_three_values() {
        for (value, confirm) in [
            ("auto", ConfirmPaste::Auto),
            ("always", ConfirmPaste::Always),
            ("never", ConfirmPaste::Never),
        ] {
            let config = parse(&format!("[clipboard]\nconfirm-paste = \"{value}\"\n")).unwrap();
            assert_eq!(config.clipboard.confirm_paste, confirm);
        }
        assert_eq!(
            Config::default().clipboard.confirm_paste,
            ConfirmPaste::Auto
        );
        let error = parse("[clipboard]\nconfirm-paste = \"ask\"\n").unwrap_err();
        assert_eq!(
            error.position,
            Some(Position {
                line: 2,
                column: 17
            })
        );
    }

    #[test]
    fn the_nearest_name_is_near_enough() {
        assert_eq!(distance("sise", "size"), 1);
        assert_eq!(distance("", "abc"), 3);
        assert_eq!(distance("kitten", "sitting"), 3);
        assert_eq!(
            nearest("fmaily", &["family", "size"], "", ""),
            "; did you mean `family`?"
        );
        assert_eq!(nearest("colour", &["family", "size"], "", ""), "");
    }

    #[test]
    fn two_spellings_of_the_same_keys_read_the_later_holding_and_told() {
        // As 1.1 needed to take both defaults of a key away; a global key's
        // two spellings alike.
        let global =
            parse("[keys]\n\"global:alt+x\" = \"tabs.new\"\n\"global:opt+x\" = \"tabs.next\"\n")
                .unwrap();
        assert_eq!(global.told.len(), 1);
        assert!(global.keys.bindings.contains_key("global:opt+x"));
        let config = parse("[keys]\n\"cmd+shift+=\" = false\n\"cmd++\" = false\n").unwrap();
        assert_eq!(config.keys.bindings.keys().collect::<Vec<_>>(), ["cmd++"]);
        let [told] = &config.told[..] else {
            panic!("{:?}", config.told);
        };
        assert_eq!(told.position.map(|at| at.line), Some(3));
        assert!(told.message.contains("`cmd+shift+=` and `cmd++`"), "{told}");
        // Two values: the later of the file, whatever their keys' order;
        // three spellings, two notices, the last holding.
        let config = parse(
            "[keys]\n\"shift+cmd+n\" = \"tabs.new\"\n\"cmd+shift+n\" = \"window.new\"\n\"opt+x\" = \"tabs.next\"\n\"alt+x\" = false\n\"option+x\" = \"tabs.prev\"\n",
        )
        .unwrap();
        let bindings = &config.keys.bindings;
        assert_eq!(
            bindings.get("cmd+shift+n"),
            Some(&KeyValue::Command("window.new".to_owned()))
        );
        assert!(!bindings.contains_key("shift+cmd+n"));
        assert_eq!(
            bindings.get("option+x"),
            Some(&KeyValue::Command("tabs.prev".to_owned()))
        );
        assert!(!bindings.contains_key("opt+x") && !bindings.contains_key("alt+x"));
        assert_eq!(config.told.len(), 3);
        // None of a config of one spelling each.
        assert!(
            parse("[keys]\n\"cmd+=\" = false\n")
                .unwrap()
                .told
                .is_empty()
        );
    }
}
