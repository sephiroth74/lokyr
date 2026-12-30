//! The host's side: what carries a plugin's calls to the host, the
//! handles of the windows, the tabs and the panes that it reaches, and the
//! types that the requests carry.
//!
//! Only data crosses, never references into the host's state. What
//! changes, the kernel's state or the app, comes once the plugin's call
//! returns, as the host never calls into a plugin that is running.

use serde::de;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::command::{Args, Category, Code, Error, Param};
use crate::message::{Call, Data, Response};

mod programs;

pub use programs::{
    AGENT_ICON, LONGEST_PROGRAM_NAME, MOST_PROGRAM_ICONS, PROGRAM_ICONS, TERMINAL_ICON,
    check_program_icons, own_program_icon, program_icon,
};

/// A window, by the host's id, which no other window, tab or pane of the
/// process has had.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct WindowId(pub u64);

/// A tab, by the host's id, likewise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct TabId(pub u64);

/// A pane, by the host's id, likewise.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct PaneId(pub u64);

/// A group of a window's tabs, by the host's id, which no other group of
/// the process has had.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct GroupId(pub u64);

/// The most characters of a group's name.
pub const MOST_GROUP_NAME: usize = 256;

/// A session of windows, by the host's id, which no other session of the
/// process has had.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct SessionId(pub u64);

/// The most characters of a session's name.
pub const MOST_SESSION_NAME: usize = 256;

/// Whether `name` is a session's: of [`MOST_SESSION_NAME`] characters at
/// most and of no control character; why not otherwise.
pub fn check_session_name(name: &str) -> Result<(), String> {
    let length = name.chars().count();
    if length > MOST_SESSION_NAME {
        return Err(format!(
            "a session's name is {MOST_SESSION_NAME} characters at most, not {length}"
        ));
    }
    if name.chars().any(char::is_control) {
        return Err("a session's name holds no control character".to_owned());
    }
    Ok(())
}

/// The most steps of the wheel of a mouse event that a plugin sends a pane.
pub const MOST_MOUSE_STEPS: u16 = 100;

/// What a mouse event that a plugin sends a pane does.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MouseDoes {
    /// A button goes down.
    Press,
    /// A button goes up.
    Release,
    /// The pointer moves to the cell, a button held or none.
    Move,
    /// The wheel turns up, toward the content's top.
    ScrollUp,
    /// The wheel turns down.
    ScrollDown,
    /// The wheel tilts left.
    ScrollLeft,
    /// The wheel tilts right.
    ScrollRight,
}

/// A button of the mouse.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MouseButton {
    /// The left one, the primary.
    #[default]
    Left,
    /// The middle one, the wheel's.
    Middle,
    /// The right one, the secondary.
    Right,
}

/// A mouse event that a plugin sends a pane, as the pointer over a cell of
/// its screen makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MouseInput {
    /// What it does.
    pub action: MouseDoes,
    /// Its button: of a press or a release, the left one for none; of a
    /// move, the one held, if any.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub button: Option<MouseButton>,
    /// The cell's column on the screen, from 0.
    pub column: u16,
    /// The cell's row on the screen, from 0.
    pub row: u16,
    /// Whether Shift is held.
    #[serde(default)]
    pub shift: bool,
    /// Whether Control is held.
    #[serde(default)]
    pub control: bool,
    /// Whether Option is held, which a report tells as Meta.
    #[serde(default)]
    pub alt: bool,
    /// The wheel's steps of a scroll, each a row: 1 for none,
    /// [`MOST_MOUSE_STEPS`] at most.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub steps: Option<u16>,
}

impl MouseInput {
    /// Whether it is an event over a cell of a screen of `columns` by
    /// `rows`, of steps from 1 to [`MOST_MOUSE_STEPS`]; why not otherwise.
    pub fn check(&self, columns: u16, rows: u16) -> Result<(), String> {
        if self.column >= columns || self.row >= rows {
            return Err(format!(
                "the cell at column {} and row {} is not on the pane's screen",
                self.column, self.row
            ));
        }
        if self
            .steps
            .is_some_and(|steps| steps == 0 || steps > MOST_MOUSE_STEPS)
        {
            return Err(format!(
                "a mouse's scroll is of 1 to {MOST_MOUSE_STEPS} steps"
            ));
        }
        Ok(())
    }
}

/// A new pane's environment variables, by their names, which its program
/// takes over the terminal's own, the shells' integration keeping its
/// own.
pub type Variables = std::collections::BTreeMap<String, String>;

/// The most variables of a new pane's environment.
pub const MOST_VARIABLES: usize = 64;

/// The most bytes of a variable's name.
pub const LONGEST_VARIABLE_NAME: usize = 256;

/// The most bytes of a variable's value.
pub const LONGEST_VARIABLE_VALUE: usize = 32 * 1024;

/// Whether `variables` are a new pane's: [`MOST_VARIABLES`] at most, each
/// name of [`LONGEST_VARIABLE_NAME`] bytes at most, not empty, of no `=`
/// nor NUL, each value of [`LONGEST_VARIABLE_VALUE`] bytes at most and no
/// NUL; why not otherwise.
pub fn check_variables(variables: &Variables) -> Result<(), String> {
    if variables.len() > MOST_VARIABLES {
        return Err(format!(
            "a new pane takes {MOST_VARIABLES} environment variables at most, not {}",
            variables.len()
        ));
    }
    for (name, value) in variables {
        if name.is_empty() || name.contains(['=', '\0']) {
            return Err(format!(
                "`{}` is no environment variable's name, which is not empty and holds no `=` nor NUL",
                name.escape_debug()
            ));
        }
        if name.len() > LONGEST_VARIABLE_NAME {
            return Err(format!(
                "an environment variable's name is {LONGEST_VARIABLE_NAME} bytes at most, not {}",
                name.len()
            ));
        }
        if value.contains('\0') {
            return Err(format!(
                "the value of the environment variable `{name}` holds a NUL"
            ));
        }
        if value.len() > LONGEST_VARIABLE_VALUE {
            return Err(format!(
                "the value of the environment variable `{name}` is {LONGEST_VARIABLE_VALUE} bytes at most, not {}",
                value.len()
            ));
        }
    }
    Ok(())
}

/// The most bytes of a session's folder.
pub const MOST_SESSION_DIRECTORY: usize = 1024;

/// Whether `directory` is a session's folder: a path absolute or from `~`,
/// of [`MOST_SESSION_DIRECTORY`] bytes at most and no control character;
/// why not otherwise.
pub fn check_session_directory(directory: &str) -> Result<(), String> {
    check_directory(directory)?;
    if directory.len() > MOST_SESSION_DIRECTORY {
        return Err(format!(
            "a session's folder is {MOST_SESSION_DIRECTORY} bytes at most, not {}",
            directory.len()
        ));
    }
    if directory.chars().any(char::is_control) {
        return Err("a session's folder holds no control character".to_owned());
    }
    Ok(())
}

/// The most bytes of a popup's command.
pub const MOST_POPUP_COMMAND: usize = 4096;

/// The most bytes of a popup's folder.
pub const MOST_POPUP_FOLDER: usize = 1024;

/// The share of its tab's room that a popup takes across, of a request
/// that asks for none.
pub const POPUP_WIDTH: f64 = 0.8;

/// The share of its tab's room that a popup takes down, of a request that
/// asks for none.
pub const POPUP_HEIGHT: f64 = 0.7;

/// Whether a popup can run `command` in `folder`, if given, of `width`
/// and `height`, shares of its tab's room, if given: a command of
/// something past blanks, of [`MOST_POPUP_COMMAND`] bytes at most and no
/// NUL; a folder absolute or from `~`, of [`MOST_POPUP_FOLDER`] bytes at
/// most and no control character; shares past 0 and 1 at most. Why not
/// otherwise.
pub fn check_popup(
    command: &str,
    folder: Option<&str>,
    width: Option<f64>,
    height: Option<f64>,
) -> Result<(), String> {
    if command.trim().is_empty() {
        return Err("a popup's command is something past blanks".to_owned());
    }
    if command.len() > MOST_POPUP_COMMAND {
        return Err(format!(
            "a popup's command is {MOST_POPUP_COMMAND} bytes at most, not {}",
            command.len()
        ));
    }
    if command.contains('\0') {
        return Err("a popup's command holds no NUL".to_owned());
    }
    if let Some(folder) = folder {
        check_directory(folder)?;
        if folder.len() > MOST_POPUP_FOLDER {
            return Err(format!(
                "a popup's folder is {MOST_POPUP_FOLDER} bytes at most, not {}",
                folder.len()
            ));
        }
        if folder.chars().any(char::is_control) {
            return Err("a popup's folder holds no control character".to_owned());
        }
    }
    for share in [width, height].into_iter().flatten() {
        if !(share > 0.0 && share <= 1.0) {
            return Err(format!(
                "a popup's width and height are shares of its tab's room, past 0 and 1 at most, not {share}"
            ));
        }
    }
    Ok(())
}

/// Whether a popup's `folder`, a path absolute or from `~`, is a folder
/// that is there, as a popup runs its command there or not at all; why not
/// otherwise.
pub fn check_popup_folder(folder: &str) -> Result<(), String> {
    if std::path::Path::new(&home_expanded(folder)).is_dir() {
        Ok(())
    } else {
        Err(format!("a popup's folder `{folder}` is not there"))
    }
}

/// The folders that the switcher lists, `configured` then `recent`, as
/// they are named, each once and none of `sessions`, the folders that
/// sessions were opened in, as their real paths tell, which the system
/// resolves of their links, as `/tmp` of `/private/tmp` on macOS: a recent
/// folder that is a configured one, or a session's, by another path, goes.
pub fn without_sessions(
    configured: Vec<String>,
    recent: Vec<String>,
    sessions: &[&str],
) -> (Vec<String>, Vec<String>) {
    without_sessions_of(configured, recent, sessions, |folder| {
        std::fs::canonicalize(folder).unwrap_or_else(|_| std::path::PathBuf::from(folder))
    })
}

/// [`without_sessions`], of the real path of each folder as `real` tells
/// it, as of a folder of a volume that may not answer, which its own path
/// stands for.
pub fn without_sessions_of(
    configured: Vec<String>,
    recent: Vec<String>,
    sessions: &[&str],
    real: impl Fn(&str) -> std::path::PathBuf,
) -> (Vec<String>, Vec<String>) {
    let mut seen: Vec<std::path::PathBuf> = sessions.iter().map(|folder| real(folder)).collect();
    let mut keep = |folders: Vec<String>| -> Vec<String> {
        folders
            .into_iter()
            .filter(|folder| {
                let path = real(folder);
                let fresh = !seen.contains(&path);
                if fresh {
                    seen.push(path);
                }
                fresh
            })
            .collect()
    };
    let configured = keep(configured);
    let recent = keep(recent);
    (configured, recent)
}

/// `path`, a path absolute or from `~`, of the home directory for `~`, as
/// a session opened in a folder keeps it; as it is without a home
/// directory.
pub fn home_expanded(path: &str) -> String {
    let rest = match path.strip_prefix('~') {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => rest,
        _ => return path.to_owned(),
    };
    match std::env::home_dir() {
        Some(home) => format!("{}{rest}", home.to_string_lossy()),
        None => path.to_owned(),
    }
}

/// `path`, an absolute path, from `~` where it is in the home directory,
/// as people write it in the config; as it is otherwise, or without a home
/// directory.
pub fn home_abbreviated(path: &str) -> String {
    let home = std::env::home_dir()
        .map(|home| home.to_string_lossy().trim_end_matches('/').to_owned())
        .filter(|home| !home.is_empty());
    match home.and_then(|home| path.strip_prefix(home.as_str()).map(str::to_owned)) {
        Some(rest) if rest.is_empty() || rest.starts_with('/') => format!("~{rest}"),
        _ => path.to_owned(),
    }
}

/// Where a window's typed input goes beside the pane that has its
/// keyboard: the keys, the input method's text and the user's pastes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BroadcastTo {
    /// To that pane alone.
    #[default]
    Off,
    /// To every pane of its tab.
    Tab,
    /// To every pane of the window, of all its tabs.
    Window,
}

/// A pane that floats over its tab's split panes, as a read of the tab's
/// floating panes gives it: its frame's top left corner and its size, each
/// a share of the tab's room, from 0 to 1.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct FloatingPane {
    /// The pane.
    pub pane: PaneId,
    /// Its corner's share across the room.
    pub x: f64,
    /// Its corner's share down the room.
    pub y: f64,
    /// Its share across.
    pub width: f64,
    /// Its share down.
    pub height: f64,
}

/// A tab's floating panes, as a read of them gives them: whether they
/// show, which they do or not together, and each, from the one at the back
/// to the one in front.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct FloatingPanes {
    /// Whether they show.
    pub shown: bool,
    /// The panes, from the back to the front.
    #[serde(default)]
    pub panes: Vec<FloatingPane>,
}

/// A window's broadcast of the typed input, as a read of it gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Broadcast {
    /// Where the input goes.
    pub to: BroadcastTo,
    /// The window's panes left out of it, which take their own input alone,
    /// in the order of their ids.
    #[serde(default)]
    pub left_out: Vec<PaneId>,
}

/// A session, as a read of the sessions gives it: a group of windows, of
/// which the active session's show and the others' are hidden, their
/// programs running.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionInfo {
    /// The session.
    pub id: SessionId,
    /// Its name, empty for none.
    pub name: String,
    /// Whether it is the active one, whose windows show.
    #[serde(default)]
    pub active: bool,
    /// Its windows, in the order they opened; none of a session whose
    /// first window has yet to open.
    pub windows: Vec<WindowId>,
    /// The folder that it was opened in, an absolute path, as the
    /// sessions' switcher opens one of a folder, to a plugin that reads the
    /// processes (`process-read`); none of another.
    #[serde(default)]
    pub folder: Option<String>,
}

/// The folders that the sessions' switcher lists, each an absolute path:
/// those of the config's `[sessions] folders`, in their order, and those
/// that the panes' shells told last, the latest first, of this machine and
/// there still; each once, and none that a session was opened in, as
/// their real paths tell, whatever the path that names them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SessionFolders {
    /// The config's.
    pub configured: Vec<String>,
    /// The recent ones.
    pub recent: Vec<String>,
    /// The home directory, which a switcher shows the folders under as of
    /// `~`, if there is one.
    #[serde(default)]
    pub home: Option<String>,
    /// The names of the layouts, sessions saved to files, each opening as
    /// a new session of the app's command `window.open-layout`.
    #[serde(default)]
    pub layouts: Vec<String>,
}

/// The user's ssh config, as a path from `~`, which `fs-read` of it or of
/// its folder lets a plugin read the hosts of.
pub const SSH_CONFIG: &str = "~/.ssh/config";

/// The tailnet's hosts, as Tailscale's command line tells them: its state
/// on this machine, this machine's own node, and the others, online first,
/// then by their names.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tailnet {
    /// Tailscale's state on this machine; no host but where it runs.
    #[serde(default)]
    pub state: TailnetState,
    /// This machine's own node, while Tailscale runs.
    #[serde(default)]
    pub this: Option<TailnetHost>,
    /// The tailnet's other hosts.
    #[serde(default)]
    pub hosts: Vec<TailnetHost>,
}

/// Tailscale's state on this machine, as its command line tells it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TailnetState {
    /// Not looked at yet: the host looks, and a later ask has the hosts.
    #[default]
    Unknown,
    /// It runs, logged in.
    Running,
    /// No command line of Tailscale's found: it is not installed.
    Missing,
    /// It is installed, and stopped.
    Stopped,
    /// It runs logged out, or was never logged in.
    LoggedOut,
    /// Its command line failed, as of a daemon that does not answer or
    /// that starts.
    Failed,
}

/// A host of the tailnet, as Tailscale's command line tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TailnetHost {
    /// Its name, as the machine calls itself.
    pub name: String,
    /// Its MagicDNS name, of no dot at its end, as `box.tail1234.ts.net`,
    /// where the tailnet has one.
    #[serde(default)]
    pub dns_name: Option<String>,
    /// Its Tailscale addresses, as `100.64.0.2`.
    #[serde(default)]
    pub addresses: Vec<String>,
    /// Its operating system, as `linux` or `macOS`.
    #[serde(default)]
    pub os: Option<String>,
    /// Whether it is online.
    #[serde(default)]
    pub online: bool,
    /// When it was seen last, in milliseconds since 1970-01-01 in UTC, of
    /// one that is offline, if it ever was online.
    #[serde(default)]
    pub last_seen: Option<u64>,
    /// Whether it runs Tailscale SSH, as it tells its SSH host keys.
    #[serde(default)]
    pub ssh: bool,
    /// Its tags, as `tag:server`.
    #[serde(default)]
    pub tags: Vec<String>,
}

/// Whether a group's `name` and `color` are a group's: a name of
/// [`MOST_GROUP_NAME`] characters at most and of no control character, and
/// an RGB color; why not otherwise.
pub fn check_group(name: &str, color: Option<Color>) -> Result<(), String> {
    let length = name.chars().count();
    if length > MOST_GROUP_NAME {
        return Err(format!(
            "a group's name is {MOST_GROUP_NAME} characters at most, not {length}"
        ));
    }
    if name.chars().any(char::is_control) {
        return Err("a group's name holds no control character".to_owned());
    }
    if name.chars().any(crate::text::is_hidden) {
        return Err(
            "a group's name holds no character that hides or moves the text around it".to_owned(),
        );
    }
    if matches!(color, Some(Color::Palette(_))) {
        return Err("a group's color is an RGB one, not one of the palette's".to_owned());
    }
    Ok(())
}

/// A group of a window's tabs, as a read of a window's groups gives it:
/// its tabs next to one another, of no pinned tab.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GroupInfo {
    /// The group.
    pub id: GroupId,
    /// Its window.
    pub window: WindowId,
    /// Its name, empty for none.
    pub name: String,
    /// Its color, an RGB one; `None` for none.
    #[serde(default)]
    pub color: Option<Color>,
    /// Whether it is folded, its tabs hidden behind its name in the bar.
    #[serde(default)]
    pub folded: bool,
    /// Its tabs, in their order, one at least.
    pub tabs: Vec<TabId>,
}

/// A point on the screens, in points, from the top left corner of the menu
/// bar's screen, rightwards and downwards, as the screens lie on one plane.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct ScreenPoint {
    /// From the left, rightwards.
    pub x: f64,
    /// From the top, downwards.
    pub y: f64,
}

/// A window, as a read of the windows gives it: its tabs, in their order,
/// the one that it shows, and its number with the keys that select it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowInfo {
    /// The window.
    pub id: WindowId,
    /// Its tabs, from the first.
    pub tabs: Vec<TabId>,
    /// The tab that it shows.
    pub active: TabId,
    /// Its number, from 1, the lowest that no other open window had as it
    /// opened; `None` for a window of none, as the quick terminal's.
    #[serde(default)]
    pub number: Option<u32>,
    /// The keys that bring it forward, as the platform writes them, as
    /// `⌥⌘1`, for its titlebar to show, a bar of tabs there too; `None`
    /// while no binding has them, or while the config hides them from the
    /// titlebar.
    #[serde(default)]
    pub keys: Option<String>,
    /// Whether its bell rang while it had not the focus, until it takes
    /// it, as `[bell] mark-title` marks its title: of a window whose title
    /// a plugin draws, as a single tab's, to draw.
    #[serde(default)]
    pub bell: bool,
    /// Its title as the system's titlebar shows it, of none of the app's
    /// marks: its name, the program in its foreground and, as `[window]
    /// title-size` says, its grid's size, as `lokyr — zsh — 120×30`; of a
    /// window whose title a plugin draws, as a single tab's, to draw. To a
    /// plugin without `process-read`, its shown tab's title, as a read of
    /// its tabs tells it, of no folder nor program.
    #[serde(default)]
    pub title: String,
    /// Whether it is a quick window, which slides in over every app's
    /// windows, as a global key shows it.
    #[serde(default)]
    pub quick: bool,
    /// Whether it is hidden, as a quick window hides.
    #[serde(default)]
    pub hidden: bool,
}

/// Where a quick window comes from: an edge of its screen, which it slides
/// in from, or its centre, where it fades in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuickEdge {
    /// The top edge.
    #[default]
    Top,
    /// The bottom edge.
    Bottom,
    /// The left edge.
    Left,
    /// The right edge.
    Right,
    /// The centre.
    Center,
}

/// A length of a quick window, of its screen's area for windows.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuickLength {
    /// A percentage of the screen's, above 0 and at most 100.
    Percent(f32),
    /// Points, as macOS lays windows out, from 1 to 100 000.
    Points(f32),
}

impl QuickLength {
    /// Whether it is one that a host takes, within its limits.
    fn holds(self) -> bool {
        match self {
            Self::Percent(percent) => percent > 0.0 && percent <= 100.0,
            Self::Points(points) => (1.0..=100_000.0).contains(&points),
        }
    }
}

/// The screen that a quick window shows on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum QuickScreen {
    /// The system's main screen, of the window in front.
    #[default]
    Main,
    /// The screen that the pointer is on.
    Pointer,
    /// The screen of the menu bar.
    MenuBar,
}

/// The longest slide of a quick window, in milliseconds.
pub const MOST_QUICK_ANIMATION: u32 = 2000;

/// Where a quick window shows, and how it slides in and out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct QuickPlace {
    /// The edge that it comes from, or the centre.
    pub edge: QuickEdge,
    /// How far it reaches into its screen from its edge: its height at the
    /// top or the bottom, its width at the left, the right or the centre.
    pub primary: QuickLength,
    /// Its length along its edge, its width at the top or the bottom, its
    /// height elsewhere; `None` for the screen's whole, or, at the centre,
    /// `primary`'s share of the screen's height.
    #[serde(default)]
    pub secondary: Option<QuickLength>,
    /// Its screen.
    #[serde(default)]
    pub screen: QuickScreen,
    /// How long it slides, or fades, in milliseconds; 0 for at once.
    pub animation: u32,
    /// Whether it shows on every Space, the one in front, rather than on the
    /// one that it showed on.
    pub every_space: bool,
}

impl Default for QuickPlace {
    fn default() -> Self {
        Self {
            edge: QuickEdge::Top,
            primary: QuickLength::Percent(50.0),
            secondary: None,
            screen: QuickScreen::Main,
            animation: 200,
            every_space: true,
        }
    }
}

impl QuickPlace {
    /// Checks it as a host takes it: its lengths within their limits, and
    /// its slide of [`MOST_QUICK_ANIMATION`] milliseconds at most.
    pub fn check(&self) -> Result<(), String> {
        if !self.primary.holds() || self.secondary.is_some_and(|length| !length.holds()) {
            return Err(
                "a quick window's length is a percentage above 0 and at most 100, or from 1 to 100000 points"
                    .to_owned(),
            );
        }
        if self.animation > MOST_QUICK_ANIMATION {
            return Err(format!(
                "a quick window slides from 0 to {MOST_QUICK_ANIMATION} milliseconds, not {}",
                self.animation
            ));
        }
        Ok(())
    }
}

/// A tab, as a read of a window's tabs gives it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct TabInfo {
    /// The tab.
    pub id: TabId,
    /// Its window.
    pub window: WindowId,
    /// What it holds: panes, as a terminal's tab, or the settings' pages,
    /// as the settings' tab, alone in a window of its own, of no pane, whose
    /// `panes` are none and whose `focused` is no pane's.
    #[serde(default)]
    pub kind: TabKind,
    /// Its title: its own, as a plugin gave it, or its split pane's
    /// program's, or, to a plugin of `process-read`, its split pane's
    /// folder and program in the foreground, as `src — vim`; empty for
    /// none. Its split pane is the pane of its layout that had the keyboard
    /// last, which its floating panes float over: a floating pane that has
    /// the keyboard leaves the tab's title, color and marks as they were.
    pub title: String,
    /// Its color, its own as a plugin gave it, or its split pane's
    /// program's, an RGB one; `None` for none.
    #[serde(default)]
    pub color: Option<Color>,
    /// Whether its window shows it.
    pub active: bool,
    /// Its panes, in its layout's order: a split's first part before its
    /// second.
    pub panes: Vec<PaneId>,
    /// The pane that has its keyboard.
    pub focused: PaneId,
    /// The pane that takes its whole room, if one does.
    pub zoomed: Option<PaneId>,
    /// Whether output came in it since its window last showed it, while it
    /// did not show.
    #[serde(default)]
    pub activity: bool,
    /// Whether its bell rang while it did not show, or while its window had
    /// not the focus, since it last showed or its window last took the
    /// focus.
    #[serde(default)]
    pub bell: bool,
    /// The progress that a program of its panes tells, OSC 9;4's: its
    /// active pane's, or another's.
    #[serde(default)]
    pub progress: Option<TabProgress>,
    /// Whether the program of its split pane, other than a shell, as
    /// `running` tells, prints of its own: output that came within the last
    /// few seconds, apart from the echo of the user's input and the redraw
    /// of a new size, as a build's or a download's, rather than ssh, a REPL
    /// or an agent waiting for the user; to a plugin of `process-read`,
    /// `false` to the others.
    #[serde(default)]
    pub printing: bool,
    /// Whether a program other than a shell at its prompt runs in the
    /// foreground of one of its panes, a shell's script too, whichever has
    /// the keyboard, to a plugin of `process-read`; `false` to the others.
    #[serde(default)]
    pub running: bool,
    /// Whether the program of its split pane shows the alternate screen,
    /// as a full-screen one, vim or htop, does, to a plugin of
    /// `process-read`; `false` to the others.
    #[serde(default)]
    pub alternate: bool,
    /// Whether the keyboard's protected input is on for it, as Secure
    /// Keyboard Entry: while its window has the focus and shows it.
    #[serde(default)]
    pub secure: bool,
    /// The state of an AI agent that runs in one of its panes, the most
    /// urgent of its panes', if one does, to a plugin of `process-read`, as
    /// it tells the program that runs; `None` to the others.
    #[serde(default)]
    pub agent: Option<AgentState>,
    /// The message of the notification by which an AI agent of its panes
    /// that waits asked for the user, as "Claude needs your permission to
    /// use Bash", 200 characters at most, to a plugin of `process-read`;
    /// `None` to the others, and of an agent that rang its bell alone.
    #[serde(default)]
    pub agent_message: Option<String>,
    /// The status that a program of its panes tells of its session, as
    /// iTerm2's OSC 21337 does: its active pane's, or another's, to a
    /// plugin of `process-read`; `None` to the others.
    #[serde(default)]
    pub status: Option<TabStatus>,
    /// Whether it is pinned, at its window's start.
    #[serde(default)]
    pub pinned: bool,
    /// The group that it is in, if it is in one.
    #[serde(default)]
    pub group: Option<GroupId>,
    /// Whether its panes take its window's broadcast of the typed input:
    /// every tab's of a broadcast to the window's panes, the active one's
    /// of a broadcast to the tab's.
    #[serde(default)]
    pub broadcast: bool,
    /// Its panes that are read-only, whose programs take no input of the
    /// keyboard, the mouse, a paste nor a plugin.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub read_only: Vec<PaneId>,
    /// Whether it shows a window of tmux's, of a pane in tmux's control
    /// mode, its panes tmux's: it and its panes move to no other window,
    /// nor a tab or a pane of another's into its window, and it takes no
    /// floating pane.
    #[serde(default)]
    pub tmux: bool,
}

/// The status that a program tells of its session, as iTerm2's OSC 21337
/// does: each part none until it tells it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TabStatus {
    /// A short text of it, as "Working" or "Waiting", 256 bytes at most.
    #[serde(default)]
    pub text: Option<String>,
    /// The color of the dot that marks it, an RGB one.
    #[serde(default)]
    pub indicator: Option<Color>,
    /// The color of its text, an RGB one.
    #[serde(default)]
    pub color: Option<Color>,
    /// A line of what the program does, 1024 bytes at most.
    #[serde(default)]
    pub detail: Option<String>,
}

/// What a tab holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TabKind {
    /// Panes, each a terminal.
    #[default]
    Terminal,
    /// The settings' pages, of no pane: one such tab at most in the app.
    Settings,
}

/// The progress of a task that a program tells, as OSC 9;4 does.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TabProgress {
    /// Its state.
    pub state: crate::view::ProgressState,
    /// How far along, from 0 to 1, if it tells: none of an indeterminate
    /// one, nor of a failed or a paused one that tells no value.
    #[serde(default)]
    pub value: Option<f32>,
}

/// The state of an AI agent that runs in a tab, as its notifications tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentState {
    /// At work.
    Working,
    /// Waiting for the user.
    Waiting,
    /// Done with what it was asked.
    Done,
    /// Stopped by an error, as its service's, which its hooks tell.
    Error,
}

/// What an AI agent that waits for the user asks for, as its program tells
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AgentKind {
    /// A permission, as to run a command.
    Permission,
    /// An answer to a question.
    Question,
    /// A login.
    Auth,
}

/// An AI agent that runs in a pane, as a read of the agents tells it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AgentInfo {
    /// Its pane.
    pub pane: PaneId,
    /// Its pane's tab.
    pub tab: TabId,
    /// Its tab's window.
    pub window: WindowId,
    /// Its program's name, as `[agents] programs` lists it, or as the
    /// program tells it of its status.
    pub name: String,
    /// Its state, none before it works or asks, and once what it did or
    /// asked was seen.
    #[serde(default)]
    pub state: Option<AgentState>,
    /// The message of the notification by which it asked for the user,
    /// while it waits, or the line that its status tells of what it does,
    /// waits for or ended with, 200 characters at most.
    #[serde(default)]
    pub message: Option<String>,
    /// What it asks for while it waits, if its status tells it.
    #[serde(default)]
    pub kind: Option<AgentKind>,
    /// How long it has been in its state, in milliseconds.
    #[serde(default)]
    pub since: u64,
}

/// How a split lays its two parts out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Direction {
    /// Side by side: the first part on the left, the second on the right.
    Horizontal,
    /// One over the other: the first part above, the second below.
    Vertical,
}

/// A part of a split.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Side {
    /// The first: the left one, or the top one.
    First,
    /// The second: the right one, or the bottom one.
    Second,
}

/// An edge of a pane, which a resize moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Edge {
    /// Its left edge.
    Left,
    /// Its right edge.
    Right,
    /// Its top edge.
    Top,
    /// Its bottom edge.
    Bottom,
}

/// A tab's layout: a pane, or a split of two layouts.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Layout {
    /// A pane, which takes the whole of its part.
    Pane(PaneId),
    /// Two parts that share the room.
    Split {
        /// How the parts lie.
        direction: Direction,
        /// The share of the first part, from 0 to 1, as a divider's drag
        /// gave it; `None` shares the room by the parts' panes along the
        /// direction.
        ratio: Option<f64>,
        /// The left or top part.
        first: Box<Layout>,
        /// The right or bottom part.
        second: Box<Layout>,
    },
}

/// A binding of keys to a command, as a plugin asks for it. The user's
/// bindings, in the config, come after the plugins', and win over them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Binding {
    /// The keys, as the config writes them: `cmd+c`, or a sequence, as
    /// `ctrl+a>c`.
    pub keys: String,
    /// The command's name.
    pub command: String,
    /// Its arguments, none if not given.
    #[serde(default)]
    pub args: Args,
    /// The context in which it holds, as `pane.focused && !selection`;
    /// every context without one. Keys that start without `cmd`, which a
    /// pane would take, `ctrl+c` too, of a plugin that is not one of
    /// Lokyr's own, need one that holds only while one of the plugin's own
    /// panels has the keyboard, as `namespace.focused`.
    pub when: Option<String>,
}

impl Binding {
    /// What the binding counts for against [`MOST_DECLARED_BYTES`].
    pub fn declared_bytes(&self) -> usize {
        use crate::command::{declared, declared_args};
        // Each key of a sequence is one of the host's.
        let keys = self.keys.split('>').map(declared).sum::<usize>();
        keys + declared(&self.command)
            + declared_args(&self.args)
            + self.when.as_deref().map_or(0, declared)
    }
}

/// The text of a logical line of a pane's view, its rows that soft-wrap
/// joined, with the cell of each of its characters.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineText {
    /// The text: a cell without a character is a space.
    pub text: String,
    /// The cell of each of the text's characters, in order: its column,
    /// and its row's number.
    pub cells: Vec<(u16, i64)>,
}

/// The most rows before a row and after it that a read of its logical line
/// takes, so that a line of many rows costs no more.
pub const MOST_REACH: usize = 256;

/// The most rows that a read of rows takes.
pub const MOST_LINES: usize = 100_000;

/// The most writes of a call, which wait for its end, past which another
/// fails, as a call of a plugin's thread that never returned would keep
/// them all; its requests of the app's count with them.
pub const MOST_WRITES: usize = 10_000;

/// The most searches that one call starts, each of a thread: as many panes
/// as a window commonly shows, and more.
pub const MOST_SEARCHES: usize = 16;

/// How long after the user's act a save panel that it began may show: a
/// command's call that ran its work, not one that the user forgot, as the
/// panel takes the keys that the user types next.
pub const SAVE_WITHIN: std::time::Duration = std::time::Duration::from_secs(2);

/// The most panes that one call opens, by new tabs, splits, popups,
/// windows and sessions together, past which another fails: each pane's
/// shell is a process that the app forks, so that one call could otherwise
/// fork thousands and freeze the app.
pub const MOST_PANES_A_CALL: usize = 16;

/// The most panes that a plugin opens within a second of the host's time,
/// of its calls together, past which another fails: above a held key's
/// repeat, as a held ⌘T opens a tab of each, below a burst that a plugin's
/// timer would make.
pub const MOST_PANES_A_SECOND: usize = 64;

/// The most commands, keys and menu items that a plugin declares, past
/// which another is refused: the default keymap's plugin declares some
/// 130.
pub const MOST_DECLARED: usize = 4096;

/// The most bytes that a plugin's declarations hold together, the texts of
/// its commands, its keys, its menu items and the events that it subscribes
/// to, past which another is refused: the host keeps them as long as the
/// plugin runs, whatever the call that made them.
pub const MOST_DECLARED_BYTES: usize = 1024 * 1024;

/// The message of the error of a declaration past [`MOST_DECLARED_BYTES`],
/// which every host gives alike.
pub const DECLARED_BYTES_BOUND: &str =
    "a plugin's commands, keys, menu items and subscriptions hold 1 MiB at most together";

/// What a subscription to the events of `name` counts for against
/// [`MOST_DECLARED_BYTES`].
pub fn subscription_bytes(name: &str) -> usize {
    crate::command::declared(name)
}

/// The most bytes of a plugin's state, as JSON.
pub const MOST_STATE: usize = 1024 * 1024;

/// The most matches of a search that the host keeps, past which it counts
/// them alone.
pub const MOST_MATCHES: usize = 100_000;

/// The most timers that a plugin has at once, past which another is
/// refused until one fires or is cancelled.
pub const MOST_TIMERS: usize = 64;

/// The least delay of a timer, in milliseconds, which a shorter one takes,
/// so that a timer that repeats, or one started again at each of its
/// events, wakes the app 100 times a second at most.
pub const LEAST_DELAY: u64 = 10;

/// The most delay of a timer, in milliseconds: a day.
pub const MOST_DELAY: u64 = 24 * 60 * 60 * 1000;

/// The most closed tabs that the host keeps to give back, each of its
/// programs running and its scrollback: past them, the oldest closes for
/// good.
pub const MOST_CLOSED_TABS: usize = 16;

/// The most seconds that the host keeps a closed tab to give back: a day.
pub const MOST_KEEP: u32 = 24 * 60 * 60;

/// What a search of a pane's terminal looks for, through its scrollback
/// too: the text of each logical line, its soft-wrapped rows joined, of
/// spaces for the cells without a character, without the spaces that end
/// it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct SearchQuery {
    /// The text, as it is, or the regex, of the syntax of Rust's `regex`.
    pub text: String,
    /// Whether the text is a regex.
    #[serde(default)]
    pub regex: bool,
    /// Whether case counts.
    #[serde(default)]
    pub case: SearchCase,
    /// Whether a match takes whole words alone: the cells right before it
    /// and right after it start with neither a letter, a digit nor `_`.
    #[serde(default)]
    pub whole_word: bool,
}

/// Whether case counts in a search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SearchCase {
    /// Case counts of a text of a capital letter, and not otherwise: of a
    /// regex, a capital letter of its own, a class's too, not an escape's,
    /// as `\S` or `\P{Greek}`.
    #[default]
    Smart,
    /// `a` finds `a` alone.
    Sensitive,
    /// `a` finds `a` and `A`, of Unicode's simple case.
    Insensitive,
}

/// A match of a search: its first cell and its last, by their columns and
/// their rows' numbers, the last of a wide character its first half.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchMatch {
    /// The first cell.
    pub first: (u16, i64),
    /// The last cell.
    pub last: (u16, i64),
}

/// Matches of a search, as a read of them gives them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Found {
    /// The matches read, in the rows' order, as their cells are now.
    pub matches: Vec<SearchMatch>,
    /// How many matches the search found, those past [`MOST_MATCHES`] too.
    pub count: usize,
    /// Whether the search went to its end, and the read again of what was
    /// printed since that a step started too.
    pub done: bool,
}

/// The most commands that a pane keeps of those that the shell marked, its
/// oldest going first.
pub const MOST_COMMANDS: usize = 10_000;

/// The line that a pane's shell edits at its prompt, as its cells show it,
/// around the cursor: what a suggestion follows, and what a completion
/// takes the word of. Of the line's first line alone, whose cursor is in it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TypedLine {
    /// Its text before the cursor, the spaces before it too; empty of
    /// nothing typed.
    pub before: String,
    /// Its text from the cursor on, without the spaces that end it, but one
    /// where zsh tells that spaces alone follow: of the line, or of a
    /// suggestion that the shell shows after it.
    pub after: String,
    /// Whether that text is such a suggestion, none of it typed, as zsh
    /// tells it of zsh-autosuggestions'.
    #[serde(default)]
    pub suggested: bool,
    /// Whether the shell shows more lines under it: a completions' list, a
    /// search of its history, or the rest of a command of several lines.
    pub below: bool,
    /// The machine that the shell runs on, as over `ssh`, by its name; none
    /// of this one.
    #[serde(default)]
    pub host: Option<String>,
}

impl TypedLine {
    /// Whether the cursor is at the line's end, whatever the shell suggests
    /// after it.
    pub fn at_end(&self) -> bool {
        self.after.is_empty() || self.suggested
    }
}

/// Whether a pane whose shell edits `line`, or none, keeps the line that a
/// plugin suggested before: not once the line ended or was emptied, as
/// what was suggested was for the one before.
pub fn keeps_suggestion(line: Option<&TypedLine>) -> bool {
    line.is_some_and(|line| !line.before.is_empty())
}

/// The most commands that a read of the commands run before gives.
pub const MOST_PAST_COMMANDS: usize = 256;

/// A command that was run before, of this run of Lokyr's or of an earlier
/// one, or that the shell's own history holds: a line to run again.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PastCommand {
    /// Its line, of no line break nor control character.
    pub line: String,
    /// Whether it ran in the folder that the pane's shell is in; false of
    /// the shell's own history, which tells no folder.
    #[serde(default)]
    pub here: bool,
    /// When it started last, in seconds since 1970-01-01, in UTC; none of
    /// the shell's own history.
    #[serde(default)]
    pub time: Option<u64>,
}

/// The most completions that a read of them gives.
pub const MOST_COMPLETIONS: usize = 256;

/// What completes the word at the cursor of a pane's prompt.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Completion {
    /// What it is.
    pub kind: CompletionKind,
    /// Its name, as a person reads it: of a file or a folder, without those
    /// that hold it; a control character, or one that hides, by its code.
    pub name: String,
    /// How many of the characters before the cursor go, erased one at a
    /// time, as where the name is of another case than what was typed: none
    /// for most.
    #[serde(default)]
    pub erase: usize,
    /// What is typed after, as the shell reads it, quoted, of the quote
    /// that was open: a folder's ends with a `/`, its quote open still. It
    /// holds no control character, nor one that hides.
    pub insert: String,
    /// Whether the word goes on after it, of no space: a folder's, or that
    /// of an option that takes a value, as `--color=`.
    #[serde(default)]
    pub goes_on: bool,
    /// What the shell tells of it, as an option's use, in a line; none of
    /// the host's own.
    #[serde(default)]
    pub description: Option<String>,
}

/// Whether a read of the completions asks the pane's own shell too, as its
/// key does: zsh, of the shells' integration, whose completion functions
/// know what a command takes, and may run programs to find it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AskShell {
    /// It does not: what the host finds alone, as while the user types.
    #[default]
    Never,
    /// It asks now, as the user's key asks for the completions.
    Now,
    /// It narrows what the shell told last, as the user typed on, and asks
    /// again where that tells nothing of the line, as of its next word.
    Again,
    /// It asks now, for what the shell alone tells: none of the host's own
    /// where it tells nothing, and one answer, once it told. As for a key
    /// that goes to the shell where nothing completes the word.
    Alone,
}

/// What completes a line typed at a prompt, as
/// [`Request::CompleteLine`](crate::message::Request::CompleteLine) asks
/// for it: the text before the cursor that it was found for, and, as a
/// [`Completion`] has them, the characters erased of it and the text typed
/// after.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineCompletion<'a> {
    /// The text before the cursor.
    pub line: &'a str,
    /// How many of its last characters go.
    pub erase: usize,
    /// What is typed after.
    pub insert: &'a str,
}

impl LineCompletion<'_> {
    /// Whether the host takes it; why not otherwise, as both hosts tell it:
    /// what is typed for the user holds nothing that runs the line or that
    /// the pane does not show.
    pub fn check(&self) -> Result<(), String> {
        if self.insert.len() > MOST_SUGGESTION || self.line.len() > MOST_SUGGESTION {
            return Err(format!(
                "a completed line, and what completes it, are of {MOST_SUGGESTION} bytes at most"
            ));
        }
        if self.erase > self.line.chars().count() {
            return Err(format!(
                "a line of {} characters loses no {}",
                self.line.chars().count(),
                self.erase
            ));
        }
        if self
            .insert
            .chars()
            .any(|c| c.is_control() || crate::text::is_hidden(c))
        {
            return Err(
                "what completes a line holds no control character, nor one that hides".to_owned(),
            );
        }
        Ok(())
    }

    /// What is typed where the text before the cursor is `typed` now: the
    /// characters to erase, and the text after; of a line that the user
    /// typed on, or erased of, toward the completed one, what it lacks of
    /// it. None of any other, nor of one that lacks nothing.
    pub fn left(&self, typed: &str) -> Option<(usize, String)> {
        let kept = match self.erase {
            0 => self.line,
            erase => {
                let (at, _) = self.line.char_indices().rev().nth(erase - 1)?;
                &self.line[..at]
            }
        };
        if typed == self.line {
            let types = self.erase > 0 || !self.insert.is_empty();
            return types.then(|| (self.erase, self.insert.to_owned()));
        }
        let rest = typed.strip_prefix(kept)?;
        let lacks = self.insert.strip_prefix(rest)?;
        (!lacks.is_empty()).then(|| (0, lacks.to_owned()))
    }
}

/// Whether `pane`, whose prompt holds `typed`, as a read of the typed line
/// tells it, takes `completion`; why not otherwise, as both hosts tell it.
pub fn check_completion(
    pane: PaneId,
    typed: Option<&TypedLine>,
    completion: &LineCompletion<'_>,
) -> Result<(), String> {
    let Some(typed) = typed else {
        return Err(format!(
            "the shell of the pane {} is not at its prompt",
            pane.0
        ));
    };
    // What was typed may not show yet, as over a slow connection.
    if completion.left(&typed.before).is_none() && !completion.line.starts_with(&typed.before) {
        return Err(format!(
            "the command line of the pane {} is another now",
            pane.0
        ));
    }
    Ok(())
}

/// What a completion is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CompletionKind {
    /// A command: a program of the shell's `PATH`, or the shell's own.
    Command,
    /// A folder.
    Folder,
    /// Any other file.
    File,
    /// An option of a command, as `--all`.
    Option,
    /// Anything else that a command takes, as a git branch.
    Argument,
}

/// A command line that a plugin suggests for the one being typed at a
/// pane's prompt, of which the host draws what the typed text lacks after
/// the cursor, faint, until the user takes it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Suggestion {
    /// The whole line, the text already typed too, as
    /// [`TypedLine::before`] has it: of one line, with no control character
    /// nor one that hides, [`MOST_SUGGESTION`] bytes at most.
    pub line: String,
    /// Whether the key that takes it shows after it, whose click opens its
    /// menu, by default.
    #[serde(default = "shows")]
    pub key_cap: bool,
}

/// What a suggestion's key cap does, by default.
fn shows() -> bool {
    true
}

impl Suggestion {
    /// A suggestion of `line`, whose key cap shows.
    pub fn new(line: impl Into<String>) -> Self {
        Self {
            line: line.into(),
            key_cap: true,
        }
    }

    /// Whether the host takes it; why not otherwise, as both hosts tell it:
    /// what the user takes is typed for them, so that it holds nothing that
    /// runs the line or that the pane does not show.
    pub fn check(&self) -> Result<(), String> {
        if self.line.is_empty() || self.line.len() > MOST_SUGGESTION {
            return Err(format!(
                "a suggested line is of 1 to {MOST_SUGGESTION} bytes, not {}",
                self.line.len()
            ));
        }
        if self
            .line
            .chars()
            .any(|c| c.is_control() || crate::text::is_hidden(c))
        {
            return Err(
                "a suggested line holds no control character, nor one that hides".to_owned(),
            );
        }
        Ok(())
    }
}

/// The most bytes of a suggested line.
pub const MOST_SUGGESTION: usize = 4096;

/// A command that the shell marked, as its integration tells it (OSC 133),
/// as a read of a pane's commands gives it: its id, the cell of each of its
/// marks, by its column and its row's number, if its row is in the pane
/// still, its exit status, if it ended and the shell told it, the times of
/// its start and its end, and the folder where it started, as the shell
/// told it (OSC 7).
///
/// Its prompt starts at `prompt`, the input that the user typed at
/// `input`, its output at `output`, and it ended at `end`: its output is
/// the cells from `output` to before `end`, in reading order, which a read
/// of rows reads.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShellCommand {
    /// Its id, of the pane's commands from 1 in their prompts' order, as
    /// `command-started` and `command-ended` tell it.
    pub id: u64,
    /// Where its prompt starts.
    pub prompt: Option<(u16, i64)>,
    /// Where the input that the user typed starts, past the prompt.
    pub input: Option<(u16, i64)>,
    /// Where its output starts.
    pub output: Option<(u16, i64)>,
    /// Where it ended.
    pub end: Option<(u16, i64)>,
    /// Its exit status.
    pub status: Option<i32>,
    /// The time of the system's clock as it started, at its output's mark,
    /// in milliseconds since 1970-01-01 in UTC, if it started.
    #[serde(default)]
    pub started: Option<u64>,
    /// The time of the system's clock as it ended, at its end's mark, in
    /// milliseconds since 1970-01-01 in UTC, if it ended after its start.
    #[serde(default)]
    pub ended: Option<u64>,
    /// The folder where it started, the working directory that the shell
    /// told last before its start, if it told one, to a plugin that reads
    /// the processes (`process-read`).
    #[serde(default)]
    pub folder: Option<String>,
    /// The machine of its folder, as the shell told it, of a machine other
    /// than this one, as a shell's over ssh; none of this one.
    #[serde(default)]
    pub host: Option<String>,
    /// Whether it may have run on another machine, whose line would run
    /// something else on this one, or may not be the user's: of a
    /// [`ShellCommand::host`], or as the pane's own shell was not in its
    /// terminal's foreground as its prompt came, as a remote shell's over
    /// ssh that tells no machine, or its prompt came while another command
    /// ran, or its marks lack the token that the pane's own shell tells in
    /// each of its marks once it told it, as a nested shell's or a file's
    /// that `cat` shows. A plugin that runs a command's line again runs no
    /// such line: at most, it pastes it at the prompt, for the user to read
    /// before Return. Told to every plugin that reads the commands, of no
    /// machine's name.
    #[serde(default)]
    pub remote: bool,
}

/// The message of a request of input or a clear of `pane`, which is
/// read-only, as both hosts tell it.
pub fn read_only_pane(pane: PaneId) -> String {
    format!("the pane {} is read-only", pane.0)
}

/// The message of a request of a command that `pane` keeps not, by its id
/// `command`, as both hosts tell it.
pub fn no_command(pane: PaneId, command: u64) -> String {
    format!("the pane {} keeps no command {command}", pane.0)
}

/// Whether `pane`, whose shell edits `edited` at its prompt, as a read of
/// the edited line tells it, runs `line`: while the shell edits an empty
/// command line, of a line of other than spaces; why not otherwise, as
/// both hosts tell it.
pub fn check_run_line(pane: PaneId, edited: Option<&str>, line: &str) -> Result<(), String> {
    if line.trim().is_empty() {
        return Err("an empty command line runs nothing".to_owned());
    }
    match edited {
        None => Err(format!(
            "the shell of the pane {} is not at its prompt",
            pane.0
        )),
        Some(text) if !text.is_empty() => Err(format!(
            "the command line of the pane {} holds text",
            pane.0
        )),
        Some(_) => Ok(()),
    }
}

impl ShellCommand {
    /// The command, of no folder nor machine, as a plugin that does not
    /// read the processes, whose working directories they are, reads it.
    #[must_use]
    pub fn without_folder(self) -> Self {
        Self {
            folder: None,
            host: None,
            ..self
        }
    }
}

/// How the panes of a tab of more than one show, as a plugin of panes asks
/// the host while it runs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PaneLook {
    /// Each a card of rounded corners, the window's background between
    /// them and round them.
    #[default]
    Cards,
    /// Edge to edge, a line between two.
    Plain,
}

/// A pane's title of its parts, each none where the host knows it not: the
/// name of its program, the title that its program gave it, and its
/// folder.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PaneLabel {
    /// The name of the program in its terminal's foreground, as `vim`.
    #[serde(default)]
    pub program: Option<String>,
    /// The title that its program gave it, of OSC 0 or 2.
    #[serde(default)]
    pub title: Option<String>,
    /// Its folder: the one that its shell told last, of OSC 7, of this
    /// machine, or else the one that the system tells that its program
    /// works in; its home's part as `~`. Of a shell on another machine, as
    /// over `ssh`, the folder that it told, its whole path there.
    #[serde(default)]
    pub folder: Option<String>,
    /// The other machine that its folder is on, by its name, as its shell
    /// there told it, of OSC 7, while a program other than a shell runs
    /// here, as `ssh`; none of this machine's.
    #[serde(default)]
    pub host: Option<String>,
    /// The host that the `ssh` in its terminal's foreground connects to,
    /// its destination as typed: an alias of ssh's config as it is, of no
    /// user; none of no ssh's session. A shell there may tell another
    /// name, `host`, of nested sessions another machine.
    #[serde(default)]
    pub ssh_host: Option<String>,
}

impl PaneLabel {
    /// Its folder as a card's header shows it, as [`short_folder`] gives
    /// it, after the name of the other machine that it is on, as
    /// `box: /…/src`; none of no folder.
    pub fn shown_folder(&self) -> Option<String> {
        let folder = short_folder(self.folder.as_deref()?);
        Some(match &self.host {
            Some(host) => format!("{host}: {folder}"),
            None => folder,
        })
    }
}

/// `folder`, an absolute path, as a pane's label shows it: its part of
/// `home`, the home directory, as `~`.
pub fn folder_label(folder: &str, home: Option<&str>) -> String {
    let home = home
        .map(|home| home.trim_end_matches('/'))
        .filter(|home| !home.is_empty());
    match home.and_then(|home| folder.strip_prefix(home)) {
        Some("") => "~".to_owned(),
        Some(rest) if rest.starts_with('/') => format!("~{rest}"),
        _ => folder.to_owned(),
    }
}

/// `folder`, as a card's header shows it: the home, `~`, and a folder of
/// one part under it or under the root as they are; a deeper one as its
/// first part and its last, `~/…/lokyr`.
pub fn short_folder(folder: &str) -> String {
    let (start, rest) = match folder.strip_prefix('~') {
        Some(rest) => ("~", rest),
        None => ("", folder),
    };
    let parts: Vec<&str> = rest.split('/').filter(|part| !part.is_empty()).collect();
    match parts.as_slice() {
        [] if start.is_empty() => "/".to_owned(),
        [] => start.to_owned(),
        [only] => format!("{start}/{only}"),
        [.., last] => format!("{start}/…/{last}"),
    }
}

/// How the host draws the blocks of the commands that the shells mark, as
/// a plugin of blocks asks, in every pane, while it runs: each of the
/// commands' blocks of the view, from its prompt to its output's end.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct BlockLooks {
    /// The gutter's bar of a command along its block's rows, in place of
    /// its prompt's row alone.
    #[serde(default)]
    pub bars: bool,
    /// A hairline at the top of each block's first row, across the pane,
    /// of the theme's token `blocks.divider`, or through the middle of the
    /// blank row before it, of `spacing`.
    #[serde(default)]
    pub dividers: bool,
    /// The rows of a block whose command failed tinted, across the pane, of
    /// the theme's token `blocks.failed`.
    #[serde(default)]
    pub failed_tint: bool,
    /// The prompt rows of the block whose rows the view's top shows, its
    /// prompt's and its command's line, three at most, pinned over the
    /// view's first rows once the prompt's first row leaves the view's top,
    /// as a sticky header, which the block's end pushes up, a line of the
    /// theme's `blocks.divider` under them; a click on them scrolls to the
    /// prompt.
    #[serde(default)]
    pub prompt_rows: bool,
    /// A blank row before each prompt that follows a command that ended,
    /// which the terminal puts there as the prompt's mark comes, as room
    /// between the blocks, the divider through its middle and the blocks'
    /// tints meeting there; none before the first prompt nor at the
    /// screen's top, as a clear leaves it. The rows that it put stay as the
    /// look goes.
    #[serde(default)]
    pub spacing: bool,
    /// While a block's command runs and the view shows the screen, whether
    /// its prompt rows stay pinned, of `prompt_rows`.
    #[serde(default)]
    pub header_while_running: HeaderWhileRunning,
}

/// Whether a running command's prompt rows stay pinned at the view's top
/// while the view shows the screen, where its program draws.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum HeaderWhileRunning {
    /// They stay as its output scrolls past its prompt, as a build's, and
    /// go once its program draws at the screen's top, under them, as a
    /// pager or a remote shell's `clear` does.
    #[default]
    Auto,
    /// They stay, over what its program draws at the screen's top too.
    Always,
    /// They go while it runs.
    Never,
}

impl BlockLooks {
    /// The looks of `self` and of `other` together, as several plugins ask
    /// for them: of the header while a command runs, `other`'s where it is
    /// not the default.
    #[must_use]
    pub fn with(self, other: Self) -> Self {
        Self {
            bars: self.bars || other.bars,
            dividers: self.dividers || other.dividers,
            failed_tint: self.failed_tint || other.failed_tint,
            prompt_rows: self.prompt_rows || other.prompt_rows,
            spacing: self.spacing || other.spacing,
            header_while_running: if other.header_while_running == HeaderWhileRunning::Auto {
                self.header_while_running
            } else {
                other.header_while_running
            },
        }
    }
}

/// The time of the system's clock and the local time zone's offset from
/// UTC, as a read of the time gives them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LocalTime {
    /// The time, in milliseconds since 1970-01-01 at midnight in UTC.
    pub time: u64,
    /// The local time zone's offset from UTC, in seconds east of it, as
    /// 3600 of Central European Time.
    pub offset: i32,
}

/// A date and a time of day of the Gregorian calendar.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct CivilTime {
    /// The year.
    pub year: i64,
    /// The month, from 1.
    pub month: u8,
    /// The day of the month, from 1.
    pub day: u8,
    /// The hour, from 0 to 23.
    pub hour: u8,
    /// The minute.
    pub minute: u8,
    /// The second.
    pub second: u8,
}

impl LocalTime {
    /// The local date and time of day of `time`, in milliseconds since
    /// 1970-01-01 in UTC, of the time zone's offset.
    pub fn civil(&self, time: u64) -> CivilTime {
        let seconds = i64::try_from(time / 1000)
            .unwrap_or(i64::MAX)
            .saturating_add(i64::from(self.offset));
        let (days, rest) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
        // The civil date of the days since 1970-01-01, after Howard
        // Hinnant's `civil_from_days`
        // (https://howardhinnant.github.io/date_algorithms.html).
        let days = days + 719_468;
        let era = days.div_euclid(146_097);
        let of_era = days.rem_euclid(146_097);
        let year_of_era = (of_era - of_era / 1460 + of_era / 36_524 - of_era / 146_096) / 365;
        let of_year = of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let shifted_month = (5 * of_year + 2) / 153;
        let day = of_year - (153 * shifted_month + 2) / 5 + 1;
        let month = if shifted_month < 10 {
            shifted_month + 3
        } else {
            shifted_month - 9
        };
        let small = |value: i64| u8::try_from(value).unwrap_or(0);
        CivilTime {
            year: year_of_era + era * 400 + i64::from(month <= 2),
            month: small(month),
            day: small(day),
            hour: small(rest / 3600),
            minute: small(rest % 3600 / 60),
            second: small(rest % 60),
        }
    }
}

/// What a selection of cells takes, from its first cell to its last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SelectionKind {
    /// The cells in reading order, as text runs from row to row, as a drag
    /// selects.
    #[default]
    Cells,
    /// The words that the two are in, and those between, as a double
    /// click's drag selects.
    Words,
    /// The logical lines that the two are in, and those between, their
    /// soft-wrapped rows whole, as a triple click's drag selects.
    Lines,
    /// The rectangle of the columns from the first's to the last's, on each
    /// row from the first's to the last's, as a drag with Option selects.
    Block,
}

/// A fold of a pane's view: a command's output, or its whole block, which
/// the view shows as one row, its placeholder, by its command's id, whether
/// it hides the whole block, and the numbers of its first row and its last.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ViewFold {
    /// The command's id.
    pub command: u64,
    /// Whether it hides the whole block, the command's prompt and line too.
    pub whole: bool,
    /// The number of its first row.
    pub first: i64,
    /// The number of its last row.
    pub last: i64,
}

/// A pane's view: the rows that it shows, of its screen or of the
/// scrollback above it, by their numbers, as its last frame showed them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Viewport {
    /// The number of its first row.
    pub top: i64,
    /// How many rows it shows, its grid's.
    pub rows: u16,
    /// The number of the screen's first row: the view shows the screen
    /// with a `top` of it, and the scrollback above with a `top` less.
    pub screen: i64,
    /// The number of the pane's oldest row, the scrollback's first, or the
    /// screen's of none, which the scrollback's limit raises as the oldest
    /// rows go.
    pub oldest: i64,
    /// The epoch of the rows' numbers, which a resize changes, as it
    /// numbers the rows anew.
    pub epoch: u64,
    /// Whether the alternate screen shows, as a program such as vim shows
    /// its own: rows of its own, of no scrollback nor commands.
    pub alternate: bool,
    /// The folds that it shows, from its top, each one of its rows, so
    /// that it shows the rows past `top + rows` too: none of no fold.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folds: Vec<ViewFold>,
}

impl Viewport {
    /// The numbers of the rows that it shows, from its top: each fold's
    /// rows left out, its placeholder's row taking one of its `rows`.
    pub fn shown_rows(&self) -> Vec<i64> {
        let mut shown = Vec::with_capacity(usize::from(self.rows));
        let mut row = self.top;
        let mut folds = self.folds.iter().peekable();
        for _ in 0..self.rows {
            match folds.peek() {
                Some(fold) if fold.first <= row => {
                    row = fold.last.saturating_add(1);
                    folds.next();
                }
                _ => {
                    shown.push(row);
                    row = row.saturating_add(1);
                }
            }
        }
        shown
    }

    /// Whether it shows the screen's last row, as a view that follows the
    /// screen does: of no fold, whether its `top` is the screen's.
    pub fn at_screen(&self) -> bool {
        let last = self.screen.saturating_add(i64::from(self.rows)) - 1;
        self.view_row(last).is_some()
    }

    /// The runs of rows that it shows, from its top, each from its first
    /// row's number to past its last's, the folds between them: one run of
    /// `top` to `top + rows` of no fold.
    pub fn shown_runs(&self) -> Vec<(i64, i64)> {
        let mut runs: Vec<(i64, i64)> = Vec::new();
        for row in self.shown_rows() {
            match runs.last_mut() {
                Some((_, past)) if *past == row => *past = row + 1,
                _ => runs.push((row, row + 1)),
            }
        }
        runs
    }

    /// The row of the view that shows the row numbered `row`, its own or
    /// its fold's placeholder; none of a row above the view or past it.
    pub fn view_row(&self, row: i64) -> Option<u16> {
        if row < self.top {
            return None;
        }
        let mut at = self.top;
        let mut y = 0;
        for fold in &self.folds {
            if row < fold.first {
                break;
            }
            // The rows before the fold, then its placeholder.
            y += fold.first - at;
            if row <= fold.last {
                return u16::try_from(y).ok().filter(|&y| y < self.rows);
            }
            y += 1;
            at = fold.last + 1;
        }
        u16::try_from(y + (row - at))
            .ok()
            .filter(|&y| y < self.rows)
    }
}

/// A command, as a read of the registry gives it: its name, its title, in
/// the language that the app shows, its category and its parameters, to
/// every plugin; and, to a plugin of `user-commands` alone, as its own
/// commands' too, the plugin that registered it, its keys, its context, and
/// whether the menus enable it now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CommandInfo {
    /// Its name, `namespace.action`.
    pub name: String,
    /// Its title, as the menus show it.
    pub title: String,
    /// Its category.
    pub category: Category,
    /// Its parameters, in their order.
    pub params: Vec<Param>,
    /// The plugin that registered it, by its name; `None` of the app's own,
    /// or to a plugin without `user-commands`.
    pub plugin: Option<String>,
    /// The keys that run it of no arguments, as the platform writes them,
    /// as `⌘T`; `None` without a binding, or to a plugin without
    /// `user-commands`.
    pub keys: Option<String>,
    /// The context in which it can run, as a binding's `when` writes it;
    /// `None` of every context, or to a plugin without `user-commands`.
    pub when: Option<String>,
    /// Whether the menus enable it now, as its context and the focused pane
    /// say; `None` to a plugin without `user-commands`.
    pub enabled: Option<bool>,
}

/// An item that the plugins added to the menu bar, as a read of them
/// gives it to a plugin of `user-commands`: its command of its arguments,
/// its title and its submenu's, in the language that the app shows, its
/// menu, its keys, and whether the menu bar enables it and ticks it now.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuBarItem {
    /// The command's name, `namespace.action`.
    pub command: String,
    /// Its arguments.
    #[serde(default)]
    pub args: Args,
    /// Its title, as the menu bar shows it: its own, or its command's.
    pub title: String,
    /// The title of the submenu that it goes into, if it goes into one.
    #[serde(default)]
    pub submenu: Option<String>,
    /// The category of the menu that holds it.
    pub menu: Category,
    /// The keys bound to its command of its arguments, as the platform
    /// writes them, as `⌘D`; `None` without a binding.
    #[serde(default)]
    pub keys: Option<String>,
    /// Whether the menu bar enables it now, as its command's context and
    /// the focused pane say.
    pub enabled: bool,
    /// Whether the menu bar shows it ticked.
    #[serde(default)]
    pub ticked: bool,
    /// The plugin that added it, by its name.
    pub plugin: String,
}

/// Where a plugin's menu item goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MenuPlace {
    /// The menu bar's menu of a category, after its commands.
    Bar(Category),
    /// The pane's context menu, in the plugins' group, after the
    /// editing's.
    PaneContext,
}

/// A plugin's menu item: a command of its arguments, in a menu, as a
/// command that needs an argument has no item of its own, as a split's of
/// its direction; the keys bound to the same call show beside it in the
/// menu bar, and the command's context, and its plugin in the context
/// menu, dim it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MenuItem {
    /// The menu.
    pub place: MenuPlace,
    /// The command's name.
    pub command: String,
    /// Its arguments.
    #[serde(default)]
    pub args: Args,
    /// The message of its title in the plugin's catalogs, as
    /// `menu-split-right`, or its text where they lack it; the command's
    /// title without one.
    #[serde(default)]
    pub title: Option<String>,
    /// The message of the title of a submenu of the menu, in the plugin's
    /// catalogs, or its text where they lack it, which the item goes into
    /// with the plugin's other items of the same submenu, in their order,
    /// the submenu where the first of them would be; in the menu itself
    /// without one.
    #[serde(default)]
    pub submenu: Option<String>,
    /// Whether the menu bar shows it ticked, as a state in force that the
    /// plugin keeps: the same item added again of another tick changes it.
    #[serde(default)]
    pub ticked: bool,
}

impl MenuItem {
    /// What the item counts for against [`MOST_DECLARED_BYTES`].
    pub fn declared_bytes(&self) -> usize {
        use crate::command::{declared, declared_args};
        let texts = [&self.title, &self.submenu]
            .into_iter()
            .flatten()
            .map(|text| declared(text));
        declared(&self.command) + declared_args(&self.args) + texts.sum::<usize>()
    }

    /// Checks the item as the host declares it: its title and its
    /// submenu's are labels, as [`crate::text::check_label`] tells.
    pub fn check(&self) -> Result<(), crate::command::Error> {
        if let Some(title) = &self.title {
            crate::text::check_label(title, "a menu item's title")?;
        }
        if let Some(submenu) = &self.submenu {
            crate::text::check_label(submenu, "a menu item's submenu")?;
        }
        Ok(())
    }

    /// Whether it is `other`'s item, whatever their ticks.
    pub fn same_as(&self, other: &MenuItem) -> bool {
        self.place == other.place
            && self.command == other.command
            && self.args == other.args
            && self.title == other.title
            && self.submenu == other.submenu
    }
}

/// Where a theme comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeOrigin {
    /// A file of the user's themes' folder.
    Folder,
    /// One that the app holds.
    Held,
    /// One built into the app.
    BuiltIn,
}

/// The format of a theme's file.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum ThemeFormat {
    /// Lokyr's own, of TOML, as the held and the built-in themes are.
    #[default]
    Lokyr,
    /// iTerm2's `.itermcolors`, read as iTerm2 reads it.
    Itermcolors,
}

/// A theme that the app can show: its name, as `[theme]` names it, its
/// variant, where it comes from, and the format of its file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeInfo {
    /// Its name.
    pub name: String,
    /// Whether it is of the light appearance or of the dark one.
    pub variant: crate::theme::ThemeVariant,
    /// Where it comes from.
    pub origin: ThemeOrigin,
    /// The format of its file, Lokyr's of one of no file.
    #[serde(default)]
    pub format: ThemeFormat,
    /// The theme that it extends, or that one of those extends, by its
    /// name, where the app has none of that name: until it does, this one
    /// cannot be used, nor its preview drawn.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lacks: Option<String>,
}

impl ThemeInfo {
    /// Whether it is read-only: a theme that the app holds or builds in,
    /// which a copy of the user's folder edits, never one of that folder.
    pub fn is_read_only(&self) -> bool {
        self.origin != ThemeOrigin::Folder
    }
}

/// Where a theme's token comes from, as a read of its tokens tells.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum TokenOrigin {
    /// A theme's file, of the theme itself or of one that it extends: the
    /// file's path, its line from 1, and the theme's name.
    File {
        /// The file's path.
        path: String,
        /// Its line, from 1; 0 of no place.
        line: u32,
        /// The theme of the file, its name.
        theme: String,
    },
    /// A theme of no file: a built-in one, or an `.itermcolors` file's,
    /// by its name.
    Theme {
        /// The theme's name.
        theme: String,
    },
    /// Its rule, of the theme's variant, which a theme left it to.
    Rule {
        /// The rule's text, as `accent / 60%`.
        text: String,
    },
}

/// A token of a theme, as it resolves.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeToken {
    /// Its name, as `focus.ring`.
    pub name: String,
    /// Its color, `#rrggbb` or `#rrggbbaa`.
    pub color: crate::theme::ThemeColor,
    /// Where it comes from.
    pub origin: TokenOrigin,
    /// Its value as the theme gives it, of its file or of a theme that it
    /// extends: a color, or a token's expression, as `accent / 60%`; none
    /// of a rule's or of a default's.
    #[serde(default)]
    pub value: Option<String>,
}

/// Every color of a theme, as a read of them gives them: the theme's
/// name, its variant, its terminal's colors, and its tokens, Lokyr's in
/// their rules' order, then a plugin's.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeTokens {
    /// The theme's name.
    pub theme: String,
    /// Its variant.
    pub variant: crate::theme::ThemeVariant,
    /// Its terminal's colors, by the names of its `[terminal]` keys:
    /// `background`, `foreground`, `bold`, `link`, `selection`,
    /// `selection-text`, `cursor`, `cursor-text` and `underline`, then the
    /// 16 colors, `black` to `bright-white`; one that the theme leaves out
    /// of the color that it takes then, its origin a rule's of its default.
    #[serde(default)]
    pub terminal: Vec<ThemeToken>,
    /// Its tokens.
    pub tokens: Vec<ThemeToken>,
}

impl ThemeTokens {
    /// The tokens of each file's name alone, of no folder, as a plugin that
    /// does not hold `config` reads them, which the paths of the user's
    /// files are not to tell.
    #[must_use]
    pub fn without_folders(mut self) -> Self {
        for token in self.terminal.iter_mut().chain(&mut self.tokens) {
            if let TokenOrigin::File { path, .. } = &mut token.origin
                && let Some(name) = std::path::Path::new(path.as_str()).file_name()
            {
                *path = name.to_string_lossy().into_owned();
            }
        }
        self
    }
}

/// The themes that the app can show, as a read of them gives them: the
/// appearance in force, the theme in force for it as `[theme]` names it,
/// and every theme, by name, a file of the user's folder before one of its
/// name that the app holds or builds in.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Themes {
    /// The appearance in force.
    pub appearance: crate::theme::ThemeVariant,
    /// The name of its theme, as `[theme]` gives it.
    pub current: String,
    /// The themes.
    pub themes: Vec<ThemeInfo>,
    /// Whether the app still reads the themes' list, off its main thread,
    /// which a `themes-changed` tells the end of: the built-in themes
    /// alone meanwhile.
    #[serde(default)]
    pub loading: bool,
}

impl Themes {
    /// Whether `name` is a theme among them, of either appearance, as
    /// `[theme]` names one for an appearance, a light one for the dark one
    /// too; or the error that tells it is not, which a choice that the
    /// config would keep refuses.
    pub fn check(&self, name: &str) -> Result<(), String> {
        if self.themes.iter().any(|theme| theme.name == name) {
            return Ok(());
        }
        Err(format!("there is no theme `{name}`"))
    }
}

/// How many characters a question's button's title has at most.
pub const MOST_BUTTON_CHARS: usize = 64;

/// Whether `buttons` can be a question's: from one to
/// [`MOST_BUTTONS`](crate::message::MOST_BUTTONS), each of a text of
/// [`MOST_BUTTON_CHARS`] characters at most; or the error that tells why
/// not.
pub fn check_buttons(buttons: &[String]) -> Result<(), crate::command::Error> {
    use crate::command::{Code, Error};
    let most = crate::message::MOST_BUTTONS;
    if buttons.is_empty() || buttons.len() > most {
        return Err(Error::new(
            Code::Failed,
            format!(
                "a question has from 1 to {most} buttons, not {}",
                buttons.len()
            ),
        ));
    }
    if let Some(button) = buttons.iter().find(|button| {
        button.trim().is_empty()
            || button.chars().count() > MOST_BUTTON_CHARS
            || button
                .chars()
                .any(|c| c.is_control() || crate::text::is_hidden(c))
    }) {
        return Err(Error::new(
            Code::Failed,
            format!(
                "a button's title is a text of 1 to {MOST_BUTTON_CHARS} characters, of no control \
                 character nor one that hides the text around it, not `{}`",
                button.escape_debug()
            ),
        ));
    }
    Ok(())
}

/// How many characters a question's message has at most.
pub const LONGEST_QUESTION: usize = 256;

/// Whether `message` and `detail` can be a question's, which its alert
/// shows: a message of 1 to [`LONGEST_QUESTION`] characters and a detail of
/// [`LONGEST_NOTICE`] at most, as a notice's text, of no control character
/// but the detail's line breaks nor one that hides the text around it; or
/// the error that tells why not.
pub fn check_question(message: &str, detail: &str) -> Result<(), crate::command::Error> {
    let shows = |text: &str, (least, most): (usize, usize), lines: bool| {
        let count = text.chars().count();
        (least..=most).contains(&count)
            && !text
                .chars()
                .any(|c| (c.is_control() && !(lines && c == '\n')) || crate::text::is_hidden(c))
    };
    if shows(message, (1, LONGEST_QUESTION), false) && shows(detail, (0, LONGEST_NOTICE), true) {
        return Ok(());
    }
    Err(crate::command::Error::new(
        crate::command::Code::Failed,
        format!(
            "a question's message has 1 to {LONGEST_QUESTION} characters and its detail \
             {LONGEST_NOTICE} at most, of no control character but the detail's line breaks nor \
             one that hides the text around it"
        ),
    ))
}

/// The error of a question asked while the plugin's last one waits for its
/// answer: a plugin asks one at a time.
pub const QUESTION_OPEN: &str =
    "the plugin's last question waits for its answer: a plugin asks one at a time";

/// Whether a copy can be made of the theme `name` of `themes`: one that is
/// there, or the error that tells it is not.
pub fn copied_theme(themes: &Themes, name: &str) -> Result<(), crate::command::Error> {
    if themes.themes.iter().any(|theme| theme.name == name) {
        return Ok(());
    }
    Err(crate::command::Error::new(
        crate::command::Code::NotFound,
        format!("there is no theme `{name}`"),
    ))
}

/// Whether the theme `name` of `themes` can be converted to Lokyr's
/// format: an `.itermcolors` one of the user's folder, or the error that
/// tells it is not.
pub fn converted_theme(themes: &Themes, name: &str) -> Result<(), crate::command::Error> {
    let Some(theme) = themes.themes.iter().find(|theme| theme.name == name) else {
        return Err(crate::command::Error::new(
            crate::command::Code::NotFound,
            format!("there is no theme `{name}`"),
        ));
    };
    if theme.origin != ThemeOrigin::Folder || theme.format != ThemeFormat::Itermcolors {
        return Err(crate::command::Error::new(
            crate::command::Code::Failed,
            format!("`{name}` is no `.itermcolors` theme of the themes folder"),
        ));
    }
    Ok(())
}

/// Whether the theme `name` of `themes` can be renamed: one of the user's
/// folder, or the error that tells it is not.
pub fn renamed_theme(themes: &Themes, name: &str) -> Result<(), crate::command::Error> {
    let Some(theme) = themes.themes.iter().find(|theme| theme.name == name) else {
        return Err(crate::command::Error::new(
            crate::command::Code::NotFound,
            format!("there is no theme `{name}`"),
        ));
    };
    if theme.is_read_only() {
        return Err(crate::command::Error::new(
            crate::command::Code::Failed,
            format!("`{name}` is no theme of the themes folder, whose themes alone are renamed"),
        ));
    }
    Ok(())
}

/// Whether the color `name` of the theme `theme` of `themes` can be set to
/// `value`, or taken away of none, in the theme's file, or the error that
/// tells why not: a theme of Lokyr's format of the user's folder; a key of
/// `[terminal]` or a color of its palette, a color, a palette's never taken
/// away alone; or a token's name, a color or an expression that reads.
/// Whether an expression's names resolve is the host's to tell.
pub fn check_theme_value(
    themes: &Themes,
    theme: &str,
    name: &str,
    value: Option<&str>,
) -> Result<(), crate::command::Error> {
    use crate::command::{Code, Error};
    let Some(info) = themes.themes.iter().find(|info| info.name == theme) else {
        return Err(Error::new(
            Code::NotFound,
            format!("there is no theme `{theme}`"),
        ));
    };
    if info.is_read_only() {
        return Err(Error::new(
            Code::Failed,
            format!("`{theme}` is read-only: a copy of it is edited"),
        ));
    }
    if info.format != ThemeFormat::Lokyr {
        return Err(Error::new(
            Code::Failed,
            format!("`{theme}` is an `.itermcolors` theme: converted, it is edited"),
        ));
    }
    let palette = crate::theme::rules::PALETTE.contains(&name);
    if crate::theme::is_terminal_color(name) {
        return match value {
            Some(value) => value
                .parse::<crate::theme::ThemeColor>()
                .map(|_| ())
                .map_err(|e| Error::new(Code::Failed, format!("`{name}` is a color: {e}"))),
            None if palette => Err(Error::new(
                Code::Failed,
                format!(
                    "`{name}` is a color of the palette, which holds the 16 whole: none is taken away alone"
                ),
            )),
            None => Ok(()),
        };
    }
    let named = !name.is_empty()
        && !name.starts_with('.')
        && !name.ends_with('.')
        && !name.contains("..")
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '.' || c == '-');
    if !named {
        return Err(Error::new(
            Code::InvalidName,
            format!("`{name}` is no color's name of a theme"),
        ));
    }
    match value {
        Some(value) => value
            .parse::<crate::theme::TokenValue>()
            .map(|_| ())
            .map_err(|e| Error::new(Code::Failed, format!("`{name}` is left out, as {e}"))),
        None => Ok(()),
    }
}

/// The system's monospaced font families, as a picker lists them, and the
/// family in force, the config's or the default one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fonts {
    /// The family in force, by its name.
    pub current: String,
    /// The monospaced families, by their names, in their names' order,
    /// their case aside.
    pub families: Vec<String>,
    /// Every family, monospaced or not, by its name, in the names' order,
    /// as a family of the text past ASCII or of the interface takes.
    #[serde(default)]
    pub all: Vec<String>,
}

/// A face of the terminal's text, of the config's `[font]` styles: the
/// regular one's `style`, `bold-style`, `italic-style` and
/// `bold-italic-style`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum FontFace {
    /// The regular text's.
    Regular,
    /// Bold text's.
    Bold,
    /// Italic text's.
    Italic,
    /// Bold italic text's.
    BoldItalic,
}

/// Whether `style` is one of `styles`, the styles of the family in force,
/// `family`, or the error that tells it is not, which a preview refuses.
pub fn check_style(family: &str, styles: &[String], style: &str) -> Result<(), String> {
    if styles.iter().any(|own| own == style) {
        return Ok(());
    }
    Err(format!("the font family `{family}` has no style `{style}`"))
}

impl Fonts {
    /// Whether `name` is one of the families, its case aside, or the error
    /// that tells it is not, which a preview and a choice refuse.
    pub fn check(&self, name: &str) -> Result<(), String> {
        if self
            .families
            .iter()
            .any(|family| family.eq_ignore_ascii_case(name))
        {
            return Ok(());
        }
        Err(format!("there is no monospaced font family `{name}`"))
    }
}

/// The current match of a search, as a read of it gives it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Current {
    /// The current match, as its cells are now, and its place among the
    /// search's matches now, from 0, those that left the scrollback not
    /// counted; `None` of none, or of one that left the scrollback.
    pub current: Option<(usize, SearchMatch)>,
    /// How many of the search's matches the host keeps now, those that
    /// left the scrollback not counted.
    pub kept: usize,
}

/// A row's text, as a read of rows gives it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Line {
    /// The row's number.
    pub row: i64,
    /// Its text: a cell without a character a space, a cluster whole, a
    /// wide character once; without the spaces that end it, but where it
    /// wraps into the next.
    pub text: String,
    /// Whether it soft-wraps into the next row, its logical line going on
    /// there.
    pub wrapped: bool,
}

/// Where a plugin's tab bar goes in the windows that show it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum BarPlace {
    /// In the titlebar, past the window's buttons.
    #[default]
    Titlebar,
    /// Under a titlebar of the window's title, across the window.
    BelowTitlebar,
    /// Across the window's bottom, below the status bar.
    Bottom,
    /// Down a column at the window's left, from below the titlebar to the
    /// window's bottom.
    Left {
        /// The column's width, in points.
        width: f32,
    },
    /// Down a column at the window's right, likewise.
    Right {
        /// The column's width, in points.
        width: f32,
    },
    /// Down a column at the window's left from its top, through the
    /// titlebar, as macOS's sidebars: the window's buttons over the
    /// column's top, which leaves them its room of
    /// [`Length::Titlebar`](crate::view::Length::Titlebar) and
    /// [`Length::Buttons`](crate::view::Length::Buttons), and the panes
    /// beside it below the titlebar, the window's title hidden.
    Sidebar {
        /// The column's width, in points.
        width: f32,
    },
    /// Across the whole titlebar, of its height, in place of the window's
    /// own title, which the window keeps for its menu and the system's
    /// lists of windows, as a window of a single tab shows its title and
    /// its marks: the titlebar's presses stay the window's; none in full
    /// screen, where the window has no titlebar.
    Title,
}

/// The narrowest and the widest that a tab bar's column is, in points.
pub const COLUMN_WIDTHS: (f32, f32) = (60.0, 600.0);

/// Whether `host`, of a `file` URL, is this machine, whose name is `name`:
/// none, `localhost`, or its name, with or without the domain that one of
/// the two has, of any case.
pub fn is_local_host(host: &str, name: &str) -> bool {
    let short = |name: &str| name.split('.').next().unwrap_or_default().to_owned();
    host.is_empty()
        || host.eq_ignore_ascii_case("localhost")
        || (!name.is_empty()
            && (host.eq_ignore_ascii_case(name)
                || host.eq_ignore_ascii_case(&short(name))
                || short(host).eq_ignore_ascii_case(name)))
}

/// The schemes of the URLs that a plugin can open: none that starts another
/// application on the user's behalf.
pub const OPEN_SCHEMES: [&str; 4] = ["http", "https", "mailto", "file"];

/// The scheme of the URL `target`, before its first `:`, of RFC 3986's
/// syntax: a letter, then letters, digits, `+`, `-` and `.`; `None` when
/// it has none.
pub fn url_scheme(target: &str) -> Option<&str> {
    target
        .split_once(':')
        .map(|(scheme, _)| scheme)
        .filter(|scheme| {
            scheme.starts_with(|c: char| c.is_ascii_alphabetic())
                && scheme
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
        })
}

/// Whether a URL of `scheme` opens, as [`OPEN_SCHEMES`] says, whatever
/// its case.
pub fn scheme_opens(scheme: &str) -> bool {
    OPEN_SCHEMES
        .iter()
        .any(|opens| opens.eq_ignore_ascii_case(scheme))
}

/// The host of `target`, if it is a `file` URL: what comes between its
/// `//` and its path, empty of none, as `file:///tmp` has.
pub fn file_host(target: &str) -> Option<&str> {
    let rest = target
        .get(..5)
        .filter(|scheme| scheme.eq_ignore_ascii_case("file:"))
        .map(|_| &target[5..])?;
    Some(
        rest.strip_prefix("//")
            .map_or("", |rest| rest.find('/').map_or(rest, |end| &rest[..end])),
    )
}

/// Whether `target` names a file, or a folder: a path, absolute or from `~`,
/// or a `file` URL, of whatever host.
pub fn is_file_target(target: &str) -> bool {
    target.starts_with('/')
        || target == "~"
        || target.starts_with("~/")
        || file_host(target).is_some()
}

/// Whether the system's preview shows `target`: a file or a folder, as
/// [`is_file_target`] tells, or the page of a URL of `http` or `https`.
pub fn is_previewed(target: &str) -> bool {
    is_file_target(target)
        || url_scheme(target).is_some_and(|scheme| {
            ["http", "https"]
                .iter()
                .any(|shows| shows.eq_ignore_ascii_case(scheme))
        })
}

/// Checks that a plugin may show `target` in the system's preview, as a
/// host takes it: one of Lokyr's own, where `own`, of a target that the
/// preview shows.
pub fn check_quick_look(target: &str, own: bool) -> Result<(), Error> {
    if !own {
        return Err(Error::new(
            Code::MissingCapability,
            "Lokyr's own plugins alone show a preview, as a page's loads from the network",
        ));
    }
    if !is_previewed(target) {
        return Err(Error::new(
            Code::Failed,
            format!("`{target}` has no preview: it is neither a file nor an `http` or `https` URL"),
        ));
    }
    Ok(())
}

/// Checks `directory`, the folder that a new tab's or a new window's pane
/// starts in, as a host takes it: a path, absolute or from `~`. As the pane
/// starts, a file's path gives the folder that holds it, and a path that is
/// not there the folder that a new pane takes otherwise.
pub fn check_directory(directory: &str) -> Result<(), String> {
    if directory.starts_with('/') || directory == "~" || directory.starts_with("~/") {
        Ok(())
    } else {
        Err(format!(
            "`{directory}` is not a path that is absolute or from `~`"
        ))
    }
}

/// The longest path of a file on another machine that a host opens.
pub const MOST_REMOTE_PATH: usize = 4096;

/// The longest user's or host's name of an ssh destination that a host
/// opens a file of.
pub const MOST_REMOTE_NAME: usize = 255;

/// Checks the file `path` of another machine and its `line`, which an
/// editor opens there, as a host takes them: an absolute path, of
/// [`MOST_REMOTE_PATH`] bytes at most and of no control character, at a
/// line from 1.
pub fn check_remote_file(path: &str, line: u32) -> Result<(), String> {
    if !path.starts_with('/') || path.len() > MOST_REMOTE_PATH || path.chars().any(char::is_control)
    {
        return Err(format!(
            "a remote file's path is absolute, of {MOST_REMOTE_PATH} bytes at most and of no \
             control character"
        ));
    }
    if line == 0 {
        return Err("a remote file's line counts from 1".to_owned());
    }
    Ok(())
}

/// Whether `name`, a user's or a host's of an ssh destination, is one that
/// an editor's address of a file there takes: of letters, digits and `.`,
/// `_` and `-`, of ASCII, that start with a letter or a digit, of
/// [`MOST_REMOTE_NAME`] at most; no IPv6 address, nor one that the
/// editor's ssh would read as an option.
pub fn plain_name(name: &str) -> bool {
    name.len() <= MOST_REMOTE_NAME
        && name.starts_with(|c: char| c.is_ascii_alphanumeric())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"._-".contains(&byte))
}

impl BarPlace {
    /// Whether the place is one that a host takes: a column's width from
    /// [`COLUMN_WIDTHS`]'s narrowest to its widest; why not otherwise.
    pub fn check(self) -> Result<(), String> {
        let (narrowest, widest) = COLUMN_WIDTHS;
        match self {
            Self::Left { width } | Self::Right { width } | Self::Sidebar { width }
                if !(narrowest..=widest).contains(&width) =>
            {
                Err(format!(
                    "a tab bar's column is from {narrowest} to {widest} points wide, not {width}"
                ))
            }
            _ => Ok(()),
        }
    }

    /// The column's width, in points, of a place on a side.
    pub fn width(self) -> Option<f32> {
        match self {
            Self::Left { width } | Self::Right { width } | Self::Sidebar { width } => Some(width),
            _ => None,
        }
    }
}

/// A color: one of the 256's palette, or an RGB one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Color {
    /// An entry of the 256-color palette.
    Palette(u8),
    /// Red, green and blue.
    Rgb(u8, u8, u8),
}

/// A kind of underline.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Underline {
    /// One line.
    Single,
    /// Two lines.
    Double,
    /// A wave.
    Curly,
    /// Dots.
    Dotted,
    /// Dashes.
    Dashed,
}

/// The style of a run of cells, as the program gave it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct TextStyle {
    /// The text's color; the default one without.
    pub foreground: Option<Color>,
    /// The background; the default one without.
    pub background: Option<Color>,
    /// The underline, if any.
    pub underline: Option<Underline>,
    /// The underline's color; the text's without.
    pub underline_color: Option<Color>,
    /// Bold.
    pub bold: bool,
    /// Faint.
    pub faint: bool,
    /// Italic.
    pub italic: bool,
    /// Blinking.
    pub blink: bool,
    /// The text's and the background's colors swapped.
    pub inverse: bool,
    /// Hidden.
    pub invisible: bool,
    /// Struck through.
    pub strikethrough: bool,
    /// Overlined.
    pub overline: bool,
}

/// The cells of a row from a column to another, both included, of one
/// style.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StyleRun {
    /// The first column.
    pub first: u16,
    /// The last column.
    pub last: u16,
    /// Their style.
    pub style: TextStyle,
}

/// How a decoration looks over its cells.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DecorationLook {
    /// The line under the cells, if any.
    pub underline: Option<Underline>,
    /// The underline's color, red, green and blue; the text's without.
    pub underline_color: Option<(u8, u8, u8)>,
    /// The cells' background, in place of the text's, if any.
    pub background: Option<(u8, u8, u8)>,
    /// Whether the pointer over the cells is a pointing hand, as over a
    /// link that a click opens.
    #[serde(default)]
    pub pointing: bool,
    /// A label that the host draws over its first cells, in place of their
    /// text, as a hint's letters, of the theme's colors for labels: from
    /// one to [`MOST_LABEL`] ASCII letters and digits.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// The most characters of a decoration's label.
pub const MOST_LABEL: usize = 3;

/// Whether `label` is a decoration's label: from one to [`MOST_LABEL`]
/// ASCII letters and digits; why not otherwise.
pub fn check_label(label: &str) -> Result<(), String> {
    let fine = !label.is_empty()
        && label.len() <= MOST_LABEL
        && label.bytes().all(|byte| byte.is_ascii_alphanumeric());
    if fine {
        Ok(())
    } else {
        Err(format!(
            "a decoration's label is of 1 to {MOST_LABEL} ASCII letters and digits, not `{label}`"
        ))
    }
}

/// How a pane's view scrolls through its scrollback.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Scroll {
    /// Up into the scrollback, by rows.
    Up(u32),
    /// Down toward the screen, by rows.
    Down(u32),
    /// Up by the screen's rows.
    PageUp,
    /// Down by the screen's rows.
    PageDown,
    /// To the scrollback's first row.
    Top,
    /// To the screen, which the view then follows.
    Bottom,
    /// To the prompt above the view's first row, of the commands that the
    /// shell marked, at the view's top.
    PreviousPrompt,
    /// To the prompt below the view's first row, at the view's top, or to
    /// the screen past the scrollback's last.
    NextPrompt,
    /// To the row of this number, at the view's top, as far as the
    /// scrollback's first row and the screen let it, as the terminal is
    /// when the write applies: a row that the pane does not hold, to its
    /// nearer end.
    Row(i64),
}

/// What a plugin keeps from idle sleep, which the host holds as a power
/// assertion of the platform's, for every plugin together, the strongest
/// that one asks.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum Awake {
    /// Nothing: the system's rules of sleep.
    #[default]
    Off,
    /// The system, which sleeps not while idle; the display may.
    System,
    /// The system and the display, which neither sleeps while idle, nor
    /// the screen locks.
    Display,
}

/// A modifier key whose double tap a plugin hears, as it presses and lets
/// go of it alone twice within the system's double-click interval, from
/// any app.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Modifier {
    /// Control.
    Ctrl,
    /// Alt, Option on the Mac.
    Alt,
    /// Command on the Mac, Super elsewhere.
    Cmd,
    /// Shift.
    Shift,
}

/// How much a plugin's notice matters, which its icon and its color tell,
/// and how long it shows before it goes by itself.
#[derive(
    Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
)]
#[serde(rename_all = "kebab-case")]
pub enum NoticeLevel {
    /// Something to know, of the icon `info` in the accent's color.
    #[default]
    Info,
    /// Something done, of the icon `check` in the theme's green.
    Success,
    /// Something to look at, of the icon `warning` in the theme's yellow.
    Warning,
    /// Something that failed, of the icon `error` in the theme's red.
    Error,
}

/// A plugin's notice as the host shows it: its level, its title, the
/// plugin's namespace where it gave none, and its text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Notice {
    /// How much it matters.
    pub level: NoticeLevel,
    /// Its title.
    pub title: String,
    /// What it tells.
    pub text: String,
}

/// The most characters of a plugin's notice's text.
pub const LONGEST_NOTICE: usize = 1024;

/// The most characters of a plugin's notice's title.
pub const LONGEST_NOTICE_TITLE: usize = 100;

/// The least time between two notices of a plugin, in milliseconds of the
/// host's time: a second one within it is refused.
pub const NOTICE_PAUSE: u64 = 1000;

/// Whether `text` and `title` make a plugin's notice: a text of 1 to
/// [`LONGEST_NOTICE`] characters, a title of 1 to
/// [`LONGEST_NOTICE_TITLE`], neither of a control character nor one that
/// hides the text around it; the error that tells it is not.
pub fn check_notice(text: &str, title: Option<&str>) -> Result<(), crate::command::Error> {
    let shows = |text: &str, most: usize| {
        let count = text.chars().count();
        (1..=most).contains(&count)
            && !text
                .chars()
                .any(|c| c.is_control() || crate::text::is_hidden(c))
    };
    if shows(text, LONGEST_NOTICE) && title.is_none_or(|title| shows(title, LONGEST_NOTICE_TITLE)) {
        return Ok(());
    }
    Err(crate::command::Error::new(
        crate::command::Code::Failed,
        format!(
            "a notice's text has 1 to {LONGEST_NOTICE} characters and its title 1 to \
             {LONGEST_NOTICE_TITLE}, of no control character nor one that hides the text around it"
        ),
    ))
}

/// A plugin, as a read of the plugins tells it, for the user's plugin
/// manager.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PluginInfo {
    /// Its name, as `lokyr/tabs` or `sephiroth74/snap`.
    pub name: String,
    /// The namespace of its commands, and of its section of the config,
    /// `[plugins.<namespace>]`.
    pub namespace: String,
    /// Its version, of its manifest, if it has one.
    #[serde(default)]
    pub version: Option<String>,
    /// What it does, of its manifest, if it tells.
    #[serde(default)]
    pub description: Option<String>,
    /// Whether it is one of Lokyr's own, built in, rather than installed.
    pub built_in: bool,
    /// Where it is in its life.
    pub state: PluginState,
    /// What stopped it, as it faulted.
    #[serde(default)]
    pub fault: Option<String>,
    /// The plugin that replaces it, by its name, while it is replaced.
    #[serde(default)]
    pub replaced_by: Option<String>,
    /// The capabilities that its manifest asks for, each of the user's
    /// decision, as its manifest writes them.
    #[serde(default)]
    pub capabilities: Vec<CapabilityDecision>,
}

/// The settings that a read of them tells, of the capability `config`:
/// the app's sections of its config's schema, in its order, then each
/// plugin's of a config schema, in the plugins' order, each key of its
/// value in force; the config's bindings of keys; and what is wrong with
/// the config file, where it does not read.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Settings {
    /// The sections, in their order.
    pub sections: Vec<SettingsSection>,
    /// The bindings of the config's `[keys]`, in their keys' order.
    #[serde(default)]
    pub keys: Vec<SettingBinding>,
    /// What is wrong with the config file, where it does not read: the
    /// settings are those that applied last, and none is written until it
    /// reads.
    #[serde(default)]
    pub error: Option<ConfigProblem>,
}

/// A binding of keys in force, a default or the config's, or keys that the
/// config takes away, as a read of the settings tells it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingBinding {
    /// Its keys, as the config writes them, as `cmd+shift+n`.
    pub keys: String,
    /// The command that they run, by its name; none of keys that the
    /// config takes away, `false`.
    #[serde(default)]
    pub command: Option<String>,
    /// The command's title, as the menus show it, of one that the app has;
    /// of keys that the config takes away, the title of the default's
    /// command that it took them from.
    #[serde(default)]
    pub title: Option<String>,
    /// The command's category, as the menus and the palette group it; of
    /// keys that the config takes away, the default's.
    #[serde(default)]
    pub category: Option<Category>,
    /// The command's arguments.
    #[serde(default)]
    pub args: Args,
    /// The context in which it holds, as the config writes it, as
    /// `pane.focused && !selection`; none in every context.
    #[serde(default)]
    pub when: Option<String>,
    /// Whether it is more than its command: of its arguments, of a context
    /// of its own or of several commands, which the file tells.
    #[serde(default)]
    pub detailed: bool,
    /// Whether it is a default, a plugin's, which the config leaves as it
    /// is; else the config's own, of its `[keys]`.
    #[serde(default)]
    pub default: bool,
    /// Whether it is macOS's own, a default of its app menu, as Quit's
    /// `cmd+q`, which the settings neither change nor take away.
    #[serde(default)]
    pub system: bool,
}

/// What is wrong with the config file: why it does not read, and where.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConfigProblem {
    /// Why.
    pub message: String,
    /// The line, from 1, if the error has one.
    #[serde(default)]
    pub line: Option<u32>,
    /// The column, from 1, if the error has one.
    #[serde(default)]
    pub column: Option<u32>,
}

/// A section of the settings: the app's, as `[font]`, or a plugin's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingsSection {
    /// Its name: the config's section, as `font`, or the plugin's
    /// namespace.
    pub name: String,
    /// The plugin whose section it is, by its name; none of the app's.
    #[serde(default)]
    pub plugin: Option<String>,
    /// The plugin that replaces its plugin, by its name, while it is
    /// replaced: its keys apply once that one is off.
    #[serde(default)]
    pub replaced_by: Option<String>,
    /// Whether its plugin runs as the config says: its section's
    /// `enabled`, or, of none, the plugin's own default, which a write of
    /// the key `enabled` turns; none of the app's sections.
    #[serde(default)]
    pub enabled: Option<bool>,
    /// What it holds, of its schema's description.
    #[serde(default)]
    pub description: String,
    /// Its keys, in their order.
    pub keys: Vec<SettingKey>,
}

/// A key of the settings, as its schema has it, of its value in force.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingKey {
    /// Its name, as the config writes it.
    pub name: String,
    /// What it does, of its schema's description.
    #[serde(default)]
    pub description: String,
    /// The platforms where it applies, as `macos`.
    #[serde(default)]
    pub platforms: Vec<String>,
    /// The values that it takes.
    pub kind: SettingKind,
    /// Its control where its kind does not tell it, as `font-family`.
    #[serde(default)]
    pub control: Option<String>,
    /// Its default, if it has one.
    #[serde(default)]
    pub default: Option<Data>,
    /// Its value in force, of the file's or its default; none of a key
    /// that the file leaves out and that has no default.
    #[serde(default)]
    pub value: Option<Data>,
    /// The address of its text in the config guide, of the version
    /// installed, which a browser opens; none of a key that the guide
    /// lacks, as a plugin's that is not Lokyr's own.
    #[serde(default)]
    pub guide: Option<String>,
    /// The address of the documentation's page that tells its topic, of
    /// its section, which a browser opens; none of a key of no such page.
    #[serde(default)]
    pub docs: Option<String>,
    /// The other key's value that it applies of alone, of its section,
    /// whose page shows it dimmed while that key has another; none of a key
    /// that always applies.
    #[serde(default)]
    pub applies_when: Option<AppliesWhen>,
}

/// The value of another key of its section that a key of the settings
/// applies of alone, as a pill's colors apply while the header is a pill.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AppliesWhen {
    /// The other key's name.
    pub key: String,
    /// The values of it that the key applies of, any of them.
    pub values: Vec<Data>,
}

impl AppliesWhen {
    /// Whether the key applies of `value`, the other key's value in force.
    pub fn holds(&self, value: Option<&Data>) -> bool {
        value.is_some_and(|value| self.values.contains(value))
    }
}

/// The values that a key of the settings takes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SettingKind {
    /// `true` or `false`.
    Boolean,
    /// A number of its range, of the step of its control.
    Number {
        /// Its least value.
        #[serde(default)]
        minimum: Option<f64>,
        /// Its greatest value.
        #[serde(default)]
        maximum: Option<f64>,
        /// The step of its control.
        #[serde(default)]
        step: Option<f64>,
        /// Whether it takes whole numbers alone.
        #[serde(default)]
        integer: bool,
    },
    /// A text, of its most characters, and of the values that it suggests.
    Text {
        /// Its fewest characters, as an empty one may be refused.
        #[serde(default)]
        min_length: Option<u64>,
        /// Its most characters.
        #[serde(default)]
        max_length: Option<u64>,
        /// The values that it suggests, of no others refused.
        #[serde(default)]
        examples: Vec<String>,
    },
    /// One of its choices.
    Choice {
        /// Its choices.
        choices: Vec<Data>,
    },
    /// A list of texts, each of its most characters.
    List {
        /// The most characters of each text.
        #[serde(default)]
        max_length: Option<u64>,
    },
    /// A table of entries, each of a name of the user's choice and of its
    /// fields, as the patterns of `[plugins.links] hints`, each a table of
    /// its `pattern` and its `url`.
    Map {
        /// The fields of each entry, in the schema's order.
        fields: Vec<SettingField>,
    },
    /// Another value, which the page shows as it is.
    Other,
}

/// A field of each entry of a [`SettingKind::Map`].
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct SettingField {
    /// Its name, as the config writes it.
    pub name: String,
    /// What it does, as the schema tells it.
    #[serde(default)]
    pub description: String,
    /// The values that it takes: `true` or `false`, a number, a text, one
    /// of its choices or a list of texts.
    pub kind: SettingKind,
    /// Whether every entry has it.
    #[serde(default)]
    pub required: bool,
    /// Its value where an entry leaves it out, if it has one.
    #[serde(default)]
    pub default: Option<Data>,
}

/// The most characters of the name of an entry of a [`SettingKind::Map`].
pub const MOST_ENTRY_NAME: usize = 256;

/// Where a plugin is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum PluginState {
    /// Not activated yet: it activates as its command first runs, or as
    /// what it waits for comes, or once the user answers for its
    /// capabilities.
    Waiting,
    /// Activated: its commands run, its keys are bound, its views show.
    Active,
    /// Turned off by its section of the config, `enabled = false`.
    Off,
    /// Stopped by a fault of its own, or as the user revoked a capability
    /// that it held.
    Faulted,
    /// Off while a plugin that replaces it runs, its `replaced_by`, as
    /// both show in the same place: on again as that one goes.
    Replaced,
}

/// A capability of a plugin's manifest, and the user's decision of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CapabilityDecision {
    /// The capability, as the manifest writes it, as `fs-read:~/Notes`.
    pub capability: String,
    /// What the user decided.
    pub decision: Decision,
}

/// What the user decided of a plugin's capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Decision {
    /// Granted, as Lokyr's own plugins hold theirs.
    Granted,
    /// Refused: the plugin runs without it.
    Refused,
    /// Not decided yet: the plugin's activation asks for it.
    Undecided,
}

/// A call of the packages' service, which the host runs as Sleip's
/// command of `--json`, of the user's plugins: each line that the command
/// tells comes as an event, then its end.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Packages {
    /// The installed plugins, `sleip list`.
    List,
    /// The registry's plugins whose names, descriptions or keywords hold
    /// `query`, `sleip search`; every one of an empty `query`.
    Search {
        /// What to look for; empty for every plugin.
        query: String,
    },
    /// A plugin of the registry and its versions, `sleip info`.
    Info {
        /// The plugin, as `owner/name`.
        plugin: String,
    },
    /// Installs a plugin of the registry, `sleip add`: of the versions of
    /// `constraint`, as `^0.2`, or the newest that Lokyr takes.
    Add {
        /// The plugin, as `owner/name`.
        plugin: String,
        /// Its versions' constraint, of Cargo's grammar.
        #[serde(default)]
        constraint: Option<String>,
    },
    /// Updates a plugin, or every one, `sleip update`.
    Update {
        /// The plugin, as `owner/name`; every one without it.
        #[serde(default)]
        plugin: Option<String>,
    },
    /// Removes a plugin, `sleip remove`.
    Remove {
        /// The plugin, as `owner/name`.
        plugin: String,
    },
}

/// The longest text that a search of the packages' service looks for,
/// or a constraint of a version, in bytes.
pub const LONGEST_PACKAGES_TEXT: usize = 256;

impl Packages {
    /// Whether its names are plugins' names and its texts within
    /// [`LONGEST_PACKAGES_TEXT`], of no control character, neither
    /// starting with `-`, which Sleip would take for an option; the error
    /// that tells why otherwise.
    pub fn check(&self) -> Result<(), crate::command::Error> {
        use crate::command::{Code, Error};
        let named = |plugin: &str| {
            if is_plugin_name(plugin) {
                Ok(())
            } else {
                Err(Error::new(
                    Code::InvalidName,
                    format!("`{plugin}` is not a plugin's name, `owner/name`"),
                ))
            }
        };
        let text = |what: &str, text: &str| {
            let fine = !text.is_empty()
                && text.len() <= LONGEST_PACKAGES_TEXT
                && !text.starts_with('-')
                && !text.chars().any(char::is_control);
            if fine {
                Ok(())
            } else {
                Err(Error::new(
                    Code::WrongKind,
                    format!(
                        "a {what} is a text of {LONGEST_PACKAGES_TEXT} bytes at most, of no control character, not starting with `-`"
                    ),
                ))
            }
        };
        match self {
            Self::List | Self::Update { plugin: None } => Ok(()),
            // Of no word, every plugin of the registry.
            Self::Search { query } if query.is_empty() => Ok(()),
            Self::Search { query } => text("search", query),
            Self::Info { plugin }
            | Self::Remove { plugin }
            | Self::Update {
                plugin: Some(plugin),
            } => named(plugin),
            Self::Add { plugin, constraint } => {
                named(plugin)?;
                match constraint {
                    Some(constraint) => text("constraint", constraint),
                    None => Ok(()),
                }
            }
        }
    }

    /// The arguments of Sleip's command of the call, of `--json`, as
    /// `["add", "--json", "acme/hello@^0.2"]`.
    pub fn args(&self) -> Vec<String> {
        let mut args = vec![self.command().to_owned(), "--json".to_owned()];
        match self {
            Self::List | Self::Update { plugin: None } => {}
            Self::Search { query } if query.is_empty() => {}
            Self::Search { query } => args.push(query.clone()),
            Self::Info { plugin }
            | Self::Remove { plugin }
            | Self::Update {
                plugin: Some(plugin),
            } => {
                args.push(plugin.clone());
            }
            Self::Add { plugin, constraint } => args.push(match constraint {
                Some(constraint) => format!("{plugin}@{constraint}"),
                None => plugin.clone(),
            }),
        }
        args
    }

    /// The name of Sleip's command of the call, as `add`.
    pub fn command(&self) -> &'static str {
        match self {
            Self::List => "list",
            Self::Search { .. } => "search",
            Self::Info { .. } => "info",
            Self::Add { .. } => "add",
            Self::Update { .. } => "update",
            Self::Remove { .. } => "remove",
        }
    }
}

/// Whether `name` is a plugin's name, `owner/name`, each part of lowercase
/// letters, digits and `-`, from a letter.
pub fn is_plugin_name(name: &str) -> bool {
    let part = |part: &str| {
        let mut bytes = part.bytes();
        bytes.next().is_some_and(|first| first.is_ascii_lowercase())
            && bytes.all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || byte == b'-')
    };
    name.split_once('/')
        .is_some_and(|(owner, rest)| part(owner) && part(rest))
}

/// The most bytes that a plugin gives the host at once, of a file to save
/// or of an image for the clipboard.
pub const MOST_BYTES: usize = 256 * 1024 * 1024;

/// The most bytes of a file's name.
pub const LONGEST_FILE_NAME: usize = 255;

/// The first bytes of every PNG.
const PNG_SIGNATURE: [u8; 8] = *b"\x89PNG\r\n\x1a\n";

impl Bytes {
    /// Whether they are within [`MOST_BYTES`], or the error that tells
    /// they are not.
    pub fn check(&self) -> Result<(), crate::command::Error> {
        if self.0.len() > MOST_BYTES {
            return Err(crate::command::Error::new(
                crate::command::Code::Failed,
                format!("a plugin gives {MOST_BYTES} bytes at most at once"),
            ));
        }
        Ok(())
    }

    /// Whether they are a PNG, of its signature, within [`MOST_BYTES`]; the
    /// error that tells they are not.
    pub fn check_png(&self) -> Result<(), crate::command::Error> {
        self.check()?;
        if !self.0.starts_with(&PNG_SIGNATURE) {
            return Err(crate::command::Error::new(
                crate::command::Code::Failed,
                "an image is a PNG, of its signature",
            ));
        }
        Ok(())
    }
}

/// Whether `name` is a file's name that a save panel can suggest: of a
/// character at least and [`LONGEST_FILE_NAME`] bytes at most, not `.` nor
/// `..`, of no `/` nor `:`, which macOS's Finder shows as one another, nor
/// control character, nor one that hides or moves the text around it, as
/// [`crate::text::is_hidden`] tells, nor a mark of direction, which would
/// show the name's end, its extension, otherwise than it is; the error that
/// tells it is not.
pub fn check_file_name(name: &str) -> Result<(), crate::command::Error> {
    let fine = !name.is_empty()
        && name.len() <= LONGEST_FILE_NAME
        && name != "."
        && name != ".."
        && !name.chars().any(|c| {
            c == '/'
                || c == ':'
                || c.is_control()
                || crate::text::is_hidden(c)
                || matches!(c, '\u{200E}' | '\u{200F}' | '\u{061C}')
        });
    if fine {
        return Ok(());
    }
    Err(crate::command::Error::new(
        crate::command::Code::Failed,
        format!(
            "a file's name has 1 to {LONGEST_FILE_NAME} bytes, is not `.` nor `..`, and has no \
             `/`, `:`, control character, hidden character nor mark of direction"
        ),
    ))
}

/// The most bytes of the folder that an open panel shows first.
pub const MOST_PATH: usize = 1024;

/// Checks `start`, the folder that an open panel shows first, as a host
/// takes it: a path absolute or from `~`, of [`MOST_PATH`] bytes at most
/// and no control character; `failed` otherwise.
pub fn check_start_folder(start: &str) -> Result<(), crate::command::Error> {
    let failed = |message: String| {
        Err(crate::command::Error::new(
            crate::command::Code::Failed,
            message,
        ))
    };
    if let Err(message) = check_directory(start) {
        return failed(message);
    }
    if start.len() > MOST_PATH {
        return failed(format!(
            "an open panel's first folder is {MOST_PATH} bytes at most, not {}",
            start.len()
        ));
    }
    if start.chars().any(char::is_control) {
        return failed("an open panel's first folder holds no control character".to_owned());
    }
    Ok(())
}

/// The most extensions of the files that an open panel lets the user choose.
pub const MOST_EXTENSIONS: usize = 32;

/// The most characters of such an extension.
pub const LONGEST_EXTENSION: usize = 16;

/// Checks `extensions`, of the files that an open panel lets the user
/// choose, as a host takes them: [`MOST_EXTENSIONS`] at most, each of 1 to
/// [`LONGEST_EXTENSION`] letters and digits of ASCII, without its dot;
/// `failed` otherwise.
pub fn check_extensions(extensions: &[String]) -> Result<(), crate::command::Error> {
    let fine = extensions.len() <= MOST_EXTENSIONS
        && extensions.iter().all(|extension| {
            (1..=LONGEST_EXTENSION).contains(&extension.len())
                && extension.bytes().all(|byte| byte.is_ascii_alphanumeric())
        });
    if fine {
        return Ok(());
    }
    Err(crate::command::Error::new(
        crate::command::Code::Failed,
        format!(
            "an open panel takes {MOST_EXTENSIONS} extensions at most, each of 1 to \
             {LONGEST_EXTENSION} letters and digits, without its dot"
        ),
    ))
}

/// Where a plugin's view goes along the status bar, as the interface reads,
/// from left to right in every language that Lokyr has: from the bar's
/// start edge, the plugins' first nearest it; together in its middle; or
/// from its end edge, the first nearest it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum StatusBarSide {
    /// From the bar's start edge, the left one.
    #[default]
    Start,
    /// In its middle.
    Center,
    /// From its end edge, the right one.
    End,
}

/// The most bytes of a plugin's temporary file.
pub const MOST_TEMPORARY_BYTES: usize = 8 * 1024 * 1024;

/// The most temporary files that a plugin keeps at once.
pub const MOST_TEMPORARY_FILES: usize = 16;

/// The most bytes of a plugin's temporary files together.
pub const MOST_TEMPORARY_TOTAL: usize = 32 * 1024 * 1024;

/// The bytes of a plugin's budget of temporary files' writes at once, each
/// write's cost its bytes, [`TEMPORARY_LEAST_COST`] at least: a plugin
/// that writes faster than [`TEMPORARY_RATE`] waits.
pub const TEMPORARY_BUDGET: u64 = 32 * 1024 * 1024;

/// The bytes a second given back to a plugin's budget of temporary files.
pub const TEMPORARY_RATE: u64 = 8 * 1024 * 1024;

/// The least cost of a temporary file's write, however few its bytes.
pub const TEMPORARY_LEAST_COST: u64 = 256 * 1024;

/// The extensions of a temporary file's name, whatever their case: texts'
/// alone, which no app runs as a program nor loads as a page.
pub const TEMPORARY_EXTENSIONS: [&str; 9] = [
    "txt", "log", "md", "json", "yaml", "yml", "toml", "diff", "patch",
];

/// The message of the error of a temporary file past the plugin's budget of
/// writes.
pub const TEMPORARY_BUSY: &str =
    "a plugin's temporary files wait a moment, as it wrote too many too fast";

/// The message of the error of a temporary file asked of a host that keeps
/// none, as without a state's folder.
pub const NO_TEMPORARY_FOLDER: &str = "the host keeps no temporary files without a state's folder";

/// The message of the error of a temporary file asked by a call that only
/// looks, as `applies`.
pub const LOOKING_WRITES_NOTHING: &str = "a call that only looks, as `applies`, writes no file";

/// A plugin's temporary files, as a host keeps them for it in a folder of
/// its own, which it empties at the quit and at the start: the bytes of
/// each by its name, which a new file's bounds count, and what its budget
/// of writes has left, below zero of a plugin that owes it.
#[derive(Clone, Debug, PartialEq)]
pub struct TemporaryFiles {
    sizes: std::collections::BTreeMap<String, usize>,
    left: f64,
}

impl Default for TemporaryFiles {
    fn default() -> Self {
        Self {
            sizes: std::collections::BTreeMap::new(),
            left: TEMPORARY_BUDGET as f64,
        }
    }
}

impl TemporaryFiles {
    /// Gives back the budget of `elapsed`, up to the whole budget.
    pub fn refill(&mut self, elapsed: std::time::Duration) {
        self.left = (self.left + elapsed.as_secs_f64() * TEMPORARY_RATE as f64)
            .min(TEMPORARY_BUDGET as f64);
    }

    /// Whether a file of `name` and of `bytes` fits: its name as
    /// [`check_file_name`] takes it, of an extension of
    /// [`TEMPORARY_EXTENSIONS`], its bytes [`MOST_TEMPORARY_BYTES`] at
    /// most, and, with the others, [`MOST_TEMPORARY_FILES`] files and
    /// [`MOST_TEMPORARY_TOTAL`] bytes at most, a file of the same name in
    /// place of the old one, of a budget of writes left; the error that
    /// tells it does not.
    pub fn check(&self, name: &str, bytes: usize) -> Result<(), crate::command::Error> {
        check_file_name(name)?;
        let failed = |message: String| {
            Err(crate::command::Error::new(
                crate::command::Code::Failed,
                message,
            ))
        };
        let text = name.rsplit_once('.').is_some_and(|(_, extension)| {
            TEMPORARY_EXTENSIONS
                .iter()
                .any(|known| known.eq_ignore_ascii_case(extension))
        });
        if !text {
            return failed(format!(
                "a temporary file's name ends in one of .{}",
                TEMPORARY_EXTENSIONS.join(", .")
            ));
        }
        if bytes > MOST_TEMPORARY_BYTES {
            return failed(format!(
                "a temporary file has {MOST_TEMPORARY_BYTES} bytes at most"
            ));
        }
        let old = self.sizes.get(name).copied();
        if old.is_none() && self.sizes.len() >= MOST_TEMPORARY_FILES {
            return failed(format!(
                "a plugin keeps {MOST_TEMPORARY_FILES} temporary files at most"
            ));
        }
        let others: usize = self.sizes.values().sum::<usize>() - old.unwrap_or(0);
        if others + bytes > MOST_TEMPORARY_TOTAL {
            return failed(format!(
                "a plugin's temporary files have {MOST_TEMPORARY_TOTAL} bytes at most together"
            ));
        }
        if self.left <= 0.0 {
            return failed(TEMPORARY_BUSY.to_owned());
        }
        Ok(())
    }

    /// Notes the file `name`, of `bytes`, written, its cost taken from the
    /// budget.
    pub fn insert(&mut self, name: &str, bytes: usize) {
        self.sizes.insert(name.to_owned(), bytes);
        self.left -= (bytes as u64).max(TEMPORARY_LEAST_COST) as f64;
    }
}

/// The path of the temporary file `name` of the plugin of `namespace`, in
/// the host's folder of temporary files `folder`: in a folder of the
/// plugin's own.
pub fn temporary_path(folder: &std::path::Path, namespace: &str, name: &str) -> std::path::PathBuf {
    folder.join(namespace).join(name)
}

/// Whether `folder` is a folder's absolute path, as a plugin asks of it;
/// the error that tells it is not.
pub fn check_absolute_folder(folder: &str) -> Result<(), crate::command::Error> {
    if std::path::Path::new(folder).is_absolute() && !folder.contains('\0') {
        return Ok(());
    }
    Err(crate::command::Error::new(
        crate::command::Code::Failed,
        format!("`{folder}` is not a folder's absolute path"),
    ))
}

/// Bytes, as a PNG's or a file's, which serde carries as bytes, a string of
/// Luau's, rather than as a list of numbers.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Bytes(pub Vec<u8>);

impl std::fmt::Debug for Bytes {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "Bytes({})", self.0.len())
    }
}

impl Serialize for Bytes {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_bytes(&self.0)
    }
}

impl<'de> Deserialize<'de> for Bytes {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_byte_buf(ByteVisitor).map(Bytes)
    }
}

/// What reads bytes: of bytes, of a text as a string of Luau's, or of a
/// list of numbers, as JSON writes bytes.
struct ByteVisitor;

impl<'de> de::Visitor<'de> for ByteVisitor {
    type Value = Vec<u8>;

    fn expecting(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str("bytes")
    }

    fn visit_bytes<E: de::Error>(self, bytes: &[u8]) -> Result<Self::Value, E> {
        Ok(bytes.to_vec())
    }

    fn visit_byte_buf<E: de::Error>(self, bytes: Vec<u8>) -> Result<Self::Value, E> {
        Ok(bytes)
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Self::Value, E> {
        Ok(text.as_bytes().to_vec())
    }

    fn visit_seq<A: de::SeqAccess<'de>>(self, mut items: A) -> Result<Self::Value, A::Error> {
        let mut bytes = Vec::with_capacity(items.size_hint().unwrap_or(0).min(1 << 16));
        while let Some(byte) = items.next_element::<u8>()? {
            bytes.push(byte);
        }
        Ok(bytes)
    }
}

/// What carries a plugin's calls to the host, and the host's answers
/// back: the host itself, for a plugin on the main thread, or a channel's
/// end, for one on a thread of its own or in a VM, whose calls cross as
/// data.
pub trait Host {
    /// Answers `call`: a read with the host's state as it handles the call,
    /// a write once it queued it, which it applies as the plugin's call
    /// returns, a request that the caller may not make, or of a window, a
    /// tab or a pane that is not there, with its error.
    fn handle(&mut self, call: Call) -> Response;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_open_panel_s_first_folder_is_a_path_of_its_bound() {
        for start in ["/", "~", "~/src", "/Volumes/Work Disk"] {
            assert_eq!(check_start_folder(start), Ok(()), "{start}");
        }
        for start in ["", "src", "~user", "/a\nb", "/a\0b"] {
            assert!(check_start_folder(start).is_err(), "{start:?}");
        }
        let long = format!("/{}", "x".repeat(MOST_PATH));
        assert!(check_start_folder(&long).is_err());
    }

    #[test]
    fn an_open_panel_s_extensions_are_few_short_words_without_their_dots() {
        let check = |extensions: &[&str]| {
            let extensions: Vec<String> = extensions.iter().map(|&own| own.to_owned()).collect();
            check_extensions(&extensions).is_ok()
        };
        // None is any file.
        assert!(check(&[]));
        assert!(check(&[
            "png",
            "JPG",
            "jp2",
            &"x".repeat(LONGEST_EXTENSION)
        ]));
        for wrong in [
            "",
            ".png",
            "tar.gz",
            "p g",
            "pñg",
            "a/b",
            &"x".repeat(LONGEST_EXTENSION + 1),
        ] {
            assert!(!check(&["png", wrong]), "{wrong:?}");
        }
        assert!(check(&["png"; MOST_EXTENSIONS]));
        assert!(!check(&["png"; MOST_EXTENSIONS + 1]));
    }

    #[test]
    fn a_path_in_the_home_folder_is_written_from_its_tilde() {
        let Some(home) = std::env::home_dir() else {
            return;
        };
        let home = home.to_string_lossy().trim_end_matches('/').to_owned();
        assert_eq!(home_abbreviated(&home), "~");
        assert_eq!(home_abbreviated(&format!("{home}/src")), "~/src");
        assert_eq!(
            home_abbreviated(&format!("{home}x/src")),
            format!("{home}x/src")
        );
        assert_eq!(home_abbreviated("/opt/src"), "/opt/src");
        assert_eq!(
            home_expanded(&home_abbreviated(&format!("{home}/a"))),
            format!("{home}/a")
        );
    }

    #[test]
    fn a_new_pane_s_variables_are_bounded_named_and_of_no_nul() {
        let of = |pairs: &[(&str, &str)]| -> Variables {
            pairs
                .iter()
                .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
                .collect()
        };
        assert!(check_variables(&of(&[("EDITOR", "vim"), ("EMPTY", "")])).is_ok());
        assert!(check_variables(&of(&[("", "x")])).is_err());
        assert!(check_variables(&of(&[("A=B", "x")])).is_err());
        assert!(check_variables(&of(&[("A\0", "x")])).is_err());
        assert!(check_variables(&of(&[("A", "x\0y")])).is_err());
        let long = "x".repeat(LONGEST_VARIABLE_VALUE + 1);
        assert!(check_variables(&of(&[("A", &long)])).is_err());
        let many: Variables = (0..=MOST_VARIABLES)
            .map(|at| (format!("V{at}"), String::new()))
            .collect();
        assert!(check_variables(&many).is_err());
    }

    #[test]
    fn a_view_of_folds_shows_the_rows_past_them_each_fold_one_row() {
        let fold = |first, last| ViewFold {
            command: 1,
            whole: false,
            first,
            last,
        };
        // Ten rows from 100, of the folds of 102 to 149 and 152 to 152.
        let view = Viewport {
            top: 100,
            rows: 10,
            screen: 140,
            folds: vec![fold(102, 149), fold(152, 152)],
            ..Viewport::default()
        };
        assert_eq!(view.shown_rows(), [100, 101, 150, 151, 153, 154, 155, 156]);
        assert_eq!(view.shown_runs(), [(100, 102), (150, 152), (153, 157)]);
        assert_eq!(view.view_row(101), Some(1));
        assert_eq!(view.view_row(120), Some(2));
        assert_eq!(view.view_row(150), Some(3));
        assert_eq!(view.view_row(152), Some(5));
        assert_eq!(view.view_row(156), Some(9));
        assert_eq!(view.view_row(157), None);
        assert_eq!(view.view_row(99), None);
        // The screen's last row, 149, in a fold.
        assert!(view.at_screen());
        // Of no fold, the rows from `top` alone.
        let plain = Viewport {
            top: 130,
            rows: 10,
            screen: 140,
            ..Viewport::default()
        };
        assert_eq!(plain.shown_runs(), [(130, 140)]);
        assert_eq!(plain.view_row(139), Some(9));
        assert!(!plain.at_screen());
        assert!(Viewport { top: 140, ..plain }.at_screen());
    }

    #[test]
    fn a_local_time_s_date_and_time_of_day_are_of_its_offset() {
        let at = |offset: i32, time: u64| LocalTime { time: 0, offset }.civil(time);
        let civil = |year, month, day, hour, minute, second| CivilTime {
            year,
            month,
            day,
            hour,
            minute,
            second,
        };
        assert_eq!(at(0, 0), civil(1970, 1, 1, 0, 0, 0));
        // 11 November 2026 at 23:30:15 in UTC, of its milliseconds.
        let late = (20_768 * 86_400 + 23 * 3600 + 30 * 60 + 15) * 1000 + 999;
        assert_eq!(at(0, late), civil(2026, 11, 11, 23, 30, 15));
        // An hour east is the next day; five hours west, the same evening.
        assert_eq!(at(3600, late), civil(2026, 11, 12, 0, 30, 15));
        assert_eq!(at(-5 * 3600, late), civil(2026, 11, 11, 18, 30, 15));
        // A leap day, and a time before 1970 of a west offset.
        let leap = 11_016 * 86_400 * 1000;
        assert_eq!(at(0, leap), civil(2000, 2, 29, 0, 0, 0));
        assert_eq!(at(-3600, 0), civil(1969, 12, 31, 23, 0, 0));
    }

    #[test]
    fn a_group_s_name_holds_no_control_nor_hidden_character() {
        assert_eq!(check_group("work", None), Ok(()));
        assert_eq!(check_group("عمل\u{200F}", None), Ok(()));
        for refused in ["w\nork", "w\u{202E}ork", "w\u{200B}ork", "w\u{2028}ork"] {
            assert!(check_group(refused, None).is_err(), "{refused:?}");
        }
    }

    #[test]
    fn a_label_is_of_one_to_three_letters_or_digits_and_written_as_its_text() {
        assert_eq!(check_label("ab"), Ok(()));
        for refused in ["", "abcd", "a b", "é", "a-"] {
            assert!(check_label(refused).is_err(), "{refused}");
        }
        let look = DecorationLook {
            label: Some("k2".to_owned()),
            ..DecorationLook::default()
        };
        let json = serde_json::to_string(&look).unwrap();
        assert!(json.contains(r#""label":"k2""#), "{json}");
        assert_eq!(serde_json::from_str::<DecorationLook>(&json).unwrap(), look);
        // Of none, nothing written.
        let plain = serde_json::to_string(&DecorationLook::default()).unwrap();
        assert!(!plain.contains("label"), "{plain}");
    }

    #[test]
    fn an_empty_search_is_every_plugin_of_the_registry_and_sleip_s_words_none() {
        let every = Packages::Search {
            query: String::new(),
        };
        assert_eq!(every.check(), Ok(()));
        assert_eq!(every.args(), ["search", "--json"]);
        let words = Packages::Search {
            query: "notes".to_owned(),
        };
        assert_eq!(words.args(), ["search", "--json", "notes"]);
        for wrong in ["-x", "a\u{7}"] {
            let call = Packages::Search {
                query: wrong.to_owned(),
            };
            assert!(call.check().is_err(), "{wrong:?}");
        }
    }

    #[test]
    fn bytes_are_bounded_a_png_is_of_its_signature_and_a_file_s_name_is_plain() {
        let png = Bytes(b"\x89PNG\r\n\x1a\nrest".to_vec());
        assert_eq!(png.check_png(), Ok(()));
        assert!(Bytes(b"GIF89a".to_vec()).check_png().is_err());
        assert!(Bytes(Vec::new()).check_png().is_err());
        assert_eq!(Bytes(vec![0; 16]).check(), Ok(()));
        let huge = Bytes(vec![0; MOST_BYTES + 1]);
        assert!(huge.check().unwrap_err().message.contains("bytes at most"));
        for name in [
            "Lokyr 2026-11-11 at 10.15.00.png",
            ".hidden",
            "日本.png",
            "a b",
            "👩\u{200D}💻.png",
        ] {
            assert_eq!(check_file_name(name), Ok(()), "{name}");
        }
        let long = "x".repeat(LONGEST_FILE_NAME + 1);
        for name in [
            "",
            ".",
            "..",
            "a/b.png",
            "a:b",
            "a\nb",
            "a\u{7}",
            &long,
            "snap\u{202E}gnp.sh",
            "shot\u{200B}.png",
            "shot\u{2066}.png",
            "shot\u{200F}.command",
            "a\u{2028}b",
        ] {
            assert!(check_file_name(name).is_err(), "{name:?}");
        }
        assert_eq!(check_file_name(&"x".repeat(LONGEST_FILE_NAME)), Ok(()));
    }

    #[test]
    fn a_menu_item_s_title_and_submenu_are_labels() {
        let item = |title: Option<&str>, submenu: Option<&str>| MenuItem {
            place: MenuPlace::PaneContext,
            command: "acme.go".to_owned(),
            args: crate::command::Args::new(),
            title: title.map(str::to_owned),
            submenu: submenu.map(str::to_owned),
            ticked: false,
        };
        assert_eq!(item(Some("menu-go"), Some("Awake")).check(), Ok(()));
        assert_eq!(item(None, None).check(), Ok(()));
        let huge = "x".repeat(7 * 1024 * 1024);
        assert!(item(Some(&huge), None).check().is_err());
        assert!(item(None, Some(&huge)).check().is_err());
        let error = item(Some("Co\u{200B}py"), None).check().unwrap_err();
        assert_eq!(error.code, crate::command::Code::InvalidSchema);
    }

    #[test]
    fn a_file_url_s_host_is_this_machine_s_of_none_localhost_or_its_name() {
        for (target, host) in [
            ("file:///tmp", Some("")),
            ("FILE://mac.local/a%20b", Some("mac.local")),
            ("file://localhost", Some("localhost")),
            ("file:/tmp", Some("")),
            ("https://lokyr.dev", None),
            ("fil", None),
        ] {
            assert_eq!(file_host(target), host, "{target}");
        }
        for host in ["", "localhost", "LOCALHOST", "mac", "MAC.local"] {
            assert!(is_local_host(host, "mac.local"), "{host}");
        }
        assert!(is_local_host("mac.example.com", "mac"));
        for host in ["other", "other.local", "mac.other"] {
            assert!(!is_local_host(host, "mac.local"), "{host}");
        }
        assert!(!is_local_host("mac", ""));
        // A folder's label, its home's part as `~`, a folder that only
        // starts as the home's name as it is.
        let home = Some("/Users/me");
        assert_eq!(folder_label("/Users/me", home), "~");
        assert_eq!(folder_label("/Users/me/src/lokyr", home), "~/src/lokyr");
        assert_eq!(folder_label("/Users/mean", home), "/Users/mean");
        assert_eq!(folder_label("/tmp", home), "/tmp");
        assert_eq!(folder_label("/Users/me/x", Some("/Users/me/")), "~/x");
        assert_eq!(folder_label("/Users/me", None), "/Users/me");
        // As a card's header shortens it.
        assert_eq!(short_folder("~/src/rust/lokyr"), "~/…/lokyr");
        assert_eq!(short_folder("~/src"), "~/src");
        assert_eq!(short_folder("~"), "~");
        assert_eq!(short_folder("/tmp"), "/tmp");
        assert_eq!(short_folder("/usr/local/bin"), "/…/bin");
        assert_eq!(short_folder("/"), "/");
        // A label's, after the other machine that it is on.
        let label = |folder: Option<&str>, host: Option<&str>| PaneLabel {
            folder: folder.map(str::to_owned),
            host: host.map(str::to_owned),
            ..PaneLabel::default()
        };
        let shown = |folder, host| label(folder, host).shown_folder();
        assert_eq!(shown(Some("~/src/rust"), None).as_deref(), Some("~/…/rust"));
        assert_eq!(
            shown(Some("/home/me/src"), Some("box")).as_deref(),
            Some("box: /…/src")
        );
        assert_eq!(shown(None, Some("box")), None);
    }

    #[test]
    fn a_temporary_file_is_a_text_s_of_a_budget_that_comes_back_in_time() {
        let mut files = TemporaryFiles::default();
        // Texts' extensions alone, whatever their case.
        for name in ["output.txt", "LOG.Log", "a.b.json", "x.patch"] {
            assert!(files.check(name, 1).is_ok(), "{name}");
        }
        for name in ["page.html", "run.command", "script.sh", "txt", "a.txt.app"] {
            let refused = files.check(name, 1).unwrap_err();
            assert!(
                refused.message.contains(".txt, .log"),
                "{name}: {refused:?}"
            );
        }
        // Four files of 8 MiB take the 32 MiB of the budget, then a write
        // waits.
        let most = TEMPORARY_RATE as usize;
        for _ in 0..4 {
            files.check("big.txt", most).unwrap();
            files.insert("big.txt", most);
        }
        assert_eq!(
            files.check("big.txt", 1).unwrap_err().message,
            TEMPORARY_BUSY
        );
        // A millisecond gives back a little, which a write takes and owes
        // the rest of: then a second, less a millisecond, owes still.
        files.refill(std::time::Duration::from_millis(1));
        files.check("big.txt", most).unwrap();
        files.insert("big.txt", most);
        files.refill(std::time::Duration::from_millis(999));
        assert!(files.check("big.txt", 1).is_err());
        files.refill(std::time::Duration::from_millis(1));
        assert!(files.check("big.txt", 1).is_ok());
        // Small writes cost the least cost each: 128 of the whole budget.
        let mut files = TemporaryFiles::default();
        for _ in 0..TEMPORARY_BUDGET / TEMPORARY_LEAST_COST {
            files.check("small.txt", 1).unwrap();
            files.insert("small.txt", 1);
        }
        assert!(files.check("small.txt", 1).is_err());
        // Never more than the whole budget, however long the wait.
        files.refill(std::time::Duration::from_secs(3600));
        assert_eq!(
            files,
            TemporaryFiles {
                left: TEMPORARY_BUDGET as f64,
                ..files.clone()
            }
        );
    }

    #[test]
    fn a_completion_types_what_the_line_lacks_of_it() {
        let left = |line, erase, insert, typed: &str| {
            LineCompletion {
                line,
                erase,
                insert,
            }
            .left(typed)
        };
        let some = |erase, insert: &str| Some((erase, insert.to_owned()));
        // The line as it was looked at.
        assert_eq!(left("ls ab", 0, "c/", "ls ab"), some(0, "c/"));
        assert_eq!(left("ls ab", 2, "ABC/", "ls ab"), some(2, "ABC/"));
        assert_eq!(left("ls ab", 1, "", "ls ab"), some(1, ""));
        // Typed on toward the completed one, or erased of it.
        assert_eq!(left("ls ab", 0, "c/", "ls abc"), some(0, "/"));
        assert_eq!(left("ls ab", 2, "ABC/", "ls "), some(0, "ABC/"));
        assert_eq!(left("ls ab", 2, "ABC/", "ls AB"), some(0, "C/"));
        // The completed one lacks nothing.
        assert_eq!(left("ls ab", 0, "c/", "ls abc/"), None);
        assert_eq!(left("ls ab", 0, "", "ls ab"), None);
        // Another, or one cut before what stays of it.
        assert_eq!(left("ls ab", 0, "c/", "ls abx"), None);
        assert_eq!(left("ls ab", 0, "c/", "ls abc/d"), None);
        assert_eq!(left("ls ab", 0, "c/", "ls a"), None);
        assert_eq!(left("ls ab", 2, "ABC/", "ls"), None);
        assert_eq!(left("ls ab", 0, "c/", "make"), None);
        // Characters, not bytes; and more of them than the line has.
        assert_eq!(
            left("ls \u{e9}\u{e8}", 1, "e", "ls \u{e9}\u{e8}"),
            some(1, "e")
        );
        assert_eq!(left("ls \u{e9}\u{e8}", 1, "e!", "ls \u{e9}e"), some(0, "!"));
        assert_eq!(left("ab", 3, "x", "ab x"), None);
    }

    #[test]
    fn a_completion_that_would_run_or_hide_something_is_refused() {
        let check = |line, erase, insert| {
            LineCompletion {
                line,
                erase,
                insert,
            }
            .check()
            .is_ok()
        };
        assert!(check("ls ab", 0, "c/"));
        assert!(check("ls ab", 5, "\u{e9} \u{6f22}"));
        assert!(!check("ls ab", 6, "c"));
        for insert in ["\n", "a\rb", "\u{1b}[A", "\u{7f}", "a\u{202e}b", "\t"] {
            assert!(!check("ls", 0, insert), "{insert:?}");
        }
        let long = "a".repeat(MOST_SUGGESTION);
        let longer = "a".repeat(MOST_SUGGESTION + 1);
        assert!(check(&long, 0, &long));
        assert!(!check("", 0, &longer));
        assert!(!check(&longer, 0, ""));
    }

    #[test]
    fn a_prompt_takes_the_completion_of_its_own_line_alone() {
        let completion = LineCompletion {
            line: "ls ab",
            erase: 0,
            insert: "c/",
        };
        let takes = |before: Option<&str>| {
            let typed = before.map(|before| TypedLine {
                before: before.to_owned(),
                ..TypedLine::default()
            });
            check_completion(PaneId(4), typed.as_ref(), &completion)
        };
        assert_eq!(takes(Some("ls ab")), Ok(()));
        assert_eq!(takes(Some("ls abc")), Ok(()));
        // One whose last keys do not show yet.
        assert_eq!(takes(Some("ls a")), Ok(()));
        assert_eq!(
            takes(Some("make")),
            Err("the command line of the pane 4 is another now".to_owned())
        );
        assert_eq!(
            takes(None),
            Err("the shell of the pane 4 is not at its prompt".to_owned())
        );
    }
}
