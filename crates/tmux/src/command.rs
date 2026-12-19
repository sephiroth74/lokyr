//! The commands that a client sends tmux, a line each, of their arguments
//! quoted as tmux's command parser reads them, and their replies' parse.

use std::fmt::Write as _;

use crate::MOST_SIZE;
use crate::escape::unescape;
use crate::id::{PaneId, WindowId, number};
use crate::layout::{Direction, Layout};

/// A command, one line of no line feed, never empty, as an empty line ends
/// the control mode.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    line: String,
}

/// A text that no argument may hold: a control character, which would end
/// the command's line or reach tmux's parser as one; or an environment
/// variable's name that is empty or holds `=`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadText;

impl std::fmt::Display for BadText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the text holds a control character, or a variable's name is not one")
    }
}

impl std::error::Error for BadText {}

/// The name of the client's subscription to its panes' programs, which
/// `%subscription-changed` tells.
pub const PROGRAMS: &str = "lokyr-programs";

/// The name of the client's subscription to its panes' terminals, the
/// paths of their devices, which `%subscription-changed` tells.
pub const TTYS: &str = "lokyr-ttys";

/// Where and how the program of a new window or a new pane starts: in a
/// folder, of environment variables of their own.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Start {
    /// The folder that it starts in, a path, whose `~` tmux takes for the
    /// home folder.
    pub folder: Option<String>,
    /// Whether it starts, of no `folder`, in the folder of the pane that
    /// it splits, or of a new window, of the active pane of the session's
    /// current window, as tmux 3.8a reads the format there, rather than in
    /// the session's.
    pub beside: bool,
    /// Its environment variables, each a name and its value, over the
    /// session's.
    pub environment: Vec<(String, String)>,
}

impl Start {
    /// Its arguments, each after a space: `-c` of the folder, whose `#`
    /// tmux would read as a format's start written as `##`, or of the
    /// format of the pane's folder, and `-e` of each variable.
    fn arguments(&self) -> Result<String, BadText> {
        let mut arguments = String::new();
        if let Some(folder) = &self.folder {
            let _ = write!(arguments, " -c {}", quote(&folder.replace('#', "##"))?);
        } else if self.beside {
            let _ = write!(arguments, " -c {}", quoted("#{pane_current_path}"));
        }
        for (name, value) in &self.environment {
            if name.is_empty() || name.contains('=') {
                return Err(BadText);
            }
            let _ = write!(arguments, " -e {}", quote(&format!("{name}={value}"))?);
        }
        Ok(arguments)
    }
}

/// The format of `new-window`'s and `split-window`'s replies.
const NEW_WINDOW_FORMAT: &str = "#{window_id} #{pane_id}";
const NEW_PANE_FORMAT: &str = "#{pane_id}";
/// The format of `list-windows`' lines: the name last, as it may hold
/// spaces.
const WINDOWS_FORMAT: &str = "#{window_id} #{window_index} #{window_active} #{window_width} #{window_height} #{window_layout} #{window_name}";
/// The format of `list-panes`' lines.
const PANES_FORMAT: &str = "#{window_id} #{pane_id} #{pane_active} #{window_zoomed_flag}";
/// Each pane's line of [`Command::pane_sizes`]: its number, its columns and
/// its rows.
const SIZES_FORMAT: &str = "#{pane_id} #{pane_width} #{pane_height}";

impl Command {
    /// The most bytes that one `send-keys` carries, so that its line stays
    /// short.
    pub const KEYS_A_LINE: usize = 128;

    /// Its line, of no line feed.
    pub fn line(&self) -> &str {
        &self.line
    }

    /// Its line and a line feed, as the client writes it.
    pub fn bytes(&self) -> Vec<u8> {
        let mut bytes = Vec::with_capacity(self.line.len() + 1);
        bytes.extend_from_slice(self.line.as_bytes());
        bytes.push(b'\n');
        bytes
    }

    /// `send-keys -H`: `bytes` to `pane`'s program as the terminal would
    /// write them, each as two hexadecimal digits, in a command of
    /// [`Command::KEYS_A_LINE`] bytes at most each.
    pub fn send_keys(pane: PaneId, bytes: &[u8]) -> Vec<Self> {
        bytes
            .chunks(Self::KEYS_A_LINE)
            .map(|chunk| {
                let mut line = format!("send-keys -H -t {pane}");
                for byte in chunk {
                    let _ = write!(line, " {byte:02x}");
                }
                Self { line }
            })
            .collect()
    }

    /// `new-window`: a window after the session's current one, its reply
    /// read by [`new_window_of`].
    pub fn new_window() -> Self {
        Self {
            line: format!("new-window -P -F {}", quoted(NEW_WINDOW_FORMAT)),
        }
    }

    /// `split-window`: `pane` split, the new pane right of it or below it,
    /// its reply read by [`new_pane_of`].
    pub fn split_window(pane: PaneId, direction: Direction) -> Self {
        let side = match direction {
            Direction::Horizontal => "-h",
            Direction::Vertical => "-v",
        };
        Self {
            line: format!(
                "split-window {side} -t {pane} -P -F {}",
                quoted(NEW_PANE_FORMAT)
            ),
        }
    }

    /// `new-window`: a window beside `window`, before it or after it,
    /// which becomes the session's current window, its program started as
    /// `start` tells, its reply read by [`new_window_of`].
    pub fn new_window_beside(
        window: WindowId,
        before: bool,
        start: &Start,
    ) -> Result<Self, BadText> {
        let side = if before { "-b" } else { "-a" };
        Ok(Self {
            line: format!(
                "new-window {side} -t {window}{} -P -F {}",
                start.arguments()?,
                quoted(NEW_WINDOW_FORMAT)
            ),
        })
    }

    /// `split-window`: `pane` split, the new pane right of it or below it,
    /// or left of it or above it `before`, which takes its window's
    /// keyboard, its program started as `start` tells, its reply read by
    /// [`new_pane_of`].
    pub fn split_window_beside(
        pane: PaneId,
        direction: Direction,
        before: bool,
        start: &Start,
    ) -> Result<Self, BadText> {
        let side = match direction {
            Direction::Horizontal => "-h",
            Direction::Vertical => "-v",
        };
        let before = if before { " -b" } else { "" };
        Ok(Self {
            line: format!(
                "split-window {side}{before} -t {pane}{} -P -F {}",
                start.arguments()?,
                quoted(NEW_PANE_FORMAT)
            ),
        })
    }

    /// `kill-pane`: `pane` closed, and its window with its last pane.
    pub fn kill_pane(pane: PaneId) -> Self {
        Self {
            line: format!("kill-pane -t {pane}"),
        }
    }

    /// `kill-window`: `window` closed.
    pub fn kill_window(window: WindowId) -> Self {
        Self {
            line: format!("kill-window -t {window}"),
        }
    }

    /// `select-pane`: `pane` its window's active pane.
    pub fn select_pane(pane: PaneId) -> Self {
        Self {
            line: format!("select-pane -t {pane}"),
        }
    }

    /// `select-window`: `window` its session's current window.
    pub fn select_window(window: WindowId) -> Self {
        Self {
            line: format!("select-window -t {window}"),
        }
    }

    /// `rename-window`: `window` named `name`, whose `#` tmux would read as
    /// a format's start written as `##`.
    pub fn rename_window(window: WindowId, name: &str) -> Result<Self, BadText> {
        Ok(Self {
            line: format!(
                "rename-window -t {window} {}",
                quote(&name.replace('#', "##"))?
            ),
        })
    }

    /// `resize-pane`: `pane` of `width` columns and `height` rows.
    pub fn resize_pane(pane: PaneId, width: u32, height: u32) -> Self {
        Self {
            line: format!("resize-pane -t {pane} -x {width} -y {height}"),
        }
    }

    /// `resize-pane -x`: `pane` of `width` columns, which moves the edge
    /// between its part of its window's nearest row of parts and the next,
    /// or the one before of the row's last.
    pub fn resize_pane_width(pane: PaneId, width: u32) -> Self {
        Self {
            line: format!("resize-pane -t {pane} -x {width}"),
        }
    }

    /// `resize-pane -y`: `pane` of `height` rows, as
    /// [`Command::resize_pane_width`] of its window's nearest column.
    pub fn resize_pane_height(pane: PaneId, height: u32) -> Self {
        Self {
            line: format!("resize-pane -t {pane} -y {height}"),
        }
    }

    /// `resize-pane -Z`: `pane`'s window zoomed on it, or, zoomed, no
    /// longer.
    pub fn zoom_pane(pane: PaneId) -> Self {
        Self {
            line: format!("resize-pane -Z -t {pane}"),
        }
    }

    /// `swap-pane`: `pane` and `with` each in the other's place, the
    /// window's keyboard staying in its place, on the pane that comes
    /// there.
    pub fn swap_pane(pane: PaneId, with: PaneId) -> Self {
        Self {
            line: format!("swap-pane -s {pane} -t {with}"),
        }
    }

    /// `move-window`: `window` moved before `beside` or after it, in one
    /// session, the windows after it moving on; the session's current
    /// window staying as it is, `window` itself if `current` tells that it
    /// is that window: tmux 3.8a makes the window current before it current
    /// again as it moves the current window of `-d`, and the moved window
    /// current as it moves another of none.
    pub fn move_window(window: WindowId, beside: WindowId, before: bool, current: bool) -> Self {
        let side = if before { "-b" } else { "-a" };
        let stays = if current { "" } else { "-d " };
        Self {
            line: format!("move-window {stays}{side} -s {window} -t {beside}"),
        }
    }

    /// `break-pane`: `pane` out of its window into a window of its own
    /// after `after`, which becomes the session's current window, its
    /// reply read by [`new_window_of`].
    pub fn break_pane(pane: PaneId, after: WindowId) -> Self {
        Self {
            line: format!(
                "break-pane -a -s {pane} -t {after} -P -F {}",
                quoted(NEW_WINDOW_FORMAT)
            ),
        }
    }

    /// `set-option -w automatic-rename on`: `window` named of its active
    /// pane's program again, rather than of the name that it was given.
    pub fn automatic_rename(window: WindowId) -> Self {
        Self {
            line: format!("set-option -w -t {window} automatic-rename on"),
        }
    }

    /// `refresh-client -B`: a subscription of the client, of
    /// [`PROGRAMS`], to the program in the foreground of each pane of the
    /// session, which `%subscription-changed` tells as it changes, at most
    /// once a second. The name of printable ASCII alone, as tmux writes a
    /// subscription's value as it is, which a program chooses, such as its
    /// `argv[0]` that tmux reads on Linux: a newline in it would end the
    /// line, and what follows would read as tmux's own. A range rather
    /// than a class, `[:cntrl:]`, whose colons end a modifier in every
    /// tmux, and whose escape, `#:`, tmux 3.4 has not.
    pub fn subscribe_programs() -> Self {
        Self {
            line: format!(
                "refresh-client -B {}",
                quoted(&format!(
                    "{PROGRAMS}:%*:#{{s/[^ -~]//:pane_current_command}}"
                ))
            ),
        }
    }

    /// `refresh-client -B`: a subscription of the client, of [`TTYS`], to
    /// the path of each pane's terminal device, which
    /// `%subscription-changed` tells as a pane comes, at most once a
    /// second, read by [`tty_of`].
    pub fn subscribe_ttys() -> Self {
        Self {
            line: format!(
                "refresh-client -B {}",
                quoted(&format!("{TTYS}:%*:#{{pane_tty}}"))
            ),
        }
    }

    /// `refresh-client -C`: the client's size, `width` columns by `height`
    /// rows, which tmux lays the session's windows out within.
    pub fn refresh_client_size(width: u32, height: u32) -> Self {
        Self {
            line: format!("refresh-client -C {width}x{height}"),
        }
    }

    /// `refresh-client -C @<window>:`: the client's size of `window`,
    /// `width` columns by `height` rows, which tmux lays that window out
    /// within, whatever the client's own size.
    pub fn refresh_window_size(window: WindowId, width: u32, height: u32) -> Self {
        Self {
            line: format!("refresh-client -C {window}:{width}x{height}"),
        }
    }

    /// `display -p`: `pane`'s size, history and alternate screen, its
    /// cursor, its scroll region and the modes that its program set, its
    /// reply read by [`PaneState::of`](crate::PaneState::of).
    pub fn pane_state(pane: PaneId) -> Self {
        Self {
            line: format!(
                "display -p -t {pane} {}",
                quoted(crate::capture::STATE_FORMAT)
            ),
        }
    }

    /// `capture-pane`: the `rows` rows of `pane`'s history, at most, the
    /// newest last, of their colors and attributes as escape sequences,
    /// wrapped lines joined, its reply read by [`captured_of`]. tmux 3.8a
    /// gives the screen's first row of a pane of no history.
    pub fn capture_history(pane: PaneId, rows: u32) -> Self {
        Self {
            line: format!(
                "capture-pane -p -e -C -J -t {pane} -S -{} -E -1",
                rows.max(1)
            ),
        }
    }

    /// `capture-pane -a`: `pane`'s screen that its alternate screen hides,
    /// a row a line, as [`Command::capture_history`] gives them, none of
    /// no alternate screen.
    pub fn capture_saved_screen(pane: PaneId) -> Self {
        Self {
            line: format!("capture-pane -p -e -C -a -q -t {pane}"),
        }
    }

    /// `capture-pane`: `pane`'s screen, the alternate one where it shows, a
    /// row a line, as [`Command::capture_history`] gives them.
    pub fn capture_screen(pane: PaneId) -> Self {
        Self {
            line: format!("capture-pane -p -e -C -t {pane}"),
        }
    }

    /// `list-windows`: the session's windows, its reply read by
    /// [`windows_of`].
    pub fn list_windows() -> Self {
        Self {
            line: format!("list-windows -F {}", quoted(WINDOWS_FORMAT)),
        }
    }

    /// `list-panes -s`: the panes of the session's windows, which of each
    /// window is its active one, its reply read by [`panes_of`].
    pub fn list_panes() -> Self {
        Self {
            line: format!("list-panes -s -F {}", quoted(PANES_FORMAT)),
        }
    }

    /// `list-panes -t`: the size of each pane of `window`, its reply read
    /// by [`pane_sizes_of`]: tmux's own, which its pane options can make
    /// smaller than its layout's cell, such as a border's status line or
    /// a scroll bar.
    pub fn pane_sizes(window: WindowId) -> Self {
        Self {
            line: format!("list-panes -t {window} -F {}", quoted(SIZES_FORMAT)),
        }
    }

    /// `display -p -t`: the size of `pane`, its reply read by
    /// [`pane_sizes_of`], as [`Command::pane_sizes`] tells each pane's.
    pub fn pane_size(pane: PaneId) -> Self {
        Self {
            line: format!("display -p -t {pane} {}", quoted(SIZES_FORMAT)),
        }
    }

    /// `detach-client`: the client detached, the session's programs
    /// running on; tmux ends the control mode of `%exit`.
    pub fn detach_client() -> Self {
        Self {
            line: "detach-client".to_owned(),
        }
    }

    /// `display -p`: tmux's version, its reply read by [`version_of`].
    pub fn version() -> Self {
        Self {
            line: format!("display -p {}", quoted("#{version}")),
        }
    }

    /// `display -p`: the process id of the client, the `tmux -CC` that
    /// runs in the pane, its reply read by [`client_pid_of`].
    pub fn client_pid() -> Self {
        Self {
            line: format!("display -p {}", quoted("#{client_pid}")),
        }
    }

    /// `display -p`: the path of the socket of tmux's server, its reply
    /// read by [`socket_path_of`], which another client attaches through.
    pub fn socket_path() -> Self {
        Self {
            line: format!("display -p {}", quoted("#{socket_path}")),
        }
    }

    /// `refresh-client -f pause-after=`: tmux pauses a pane whose output
    /// the client reads more than `seconds` after tmux had it, telling
    /// `%pause` and its output after as `%extended-output`, so that a pane
    /// that the client falls behind holds the others no longer.
    pub fn pause_after(seconds: u32) -> Self {
        Self {
            line: format!("refresh-client -f pause-after={seconds}"),
        }
    }

    /// `refresh-client -A`: `pane`, which tmux paused, goes on, from
    /// what its program prints next; tmux tells `%continue`.
    pub fn continue_pane(pane: PaneId) -> Self {
        Self {
            line: format!("refresh-client -A {}", quoted(&format!("{pane}:continue"))),
        }
    }
}

/// The oldest tmux whose control mode Lokyr takes, its major and minor
/// numbers: 3.2, which brought the sizes of each window, the
/// subscriptions and the pauses.
pub const OLDEST_VERSION: (u32, u32) = (3, 2);

/// tmux's version of [`Command::version`]'s reply, as tmux tells it, as
/// `3.8a`: empty of a tmux that has no version's format, which is older
/// than any that tells one.
pub fn version_of(lines: &[Vec<u8>]) -> String {
    lines.first().map_or_else(String::new, |line| {
        String::from_utf8_lossy(line).trim().to_owned()
    })
}

/// The most bytes of a socket's path that [`socket_path_of`] takes, as a
/// path of the system's at most.
pub const MOST_SOCKET_PATH: usize = 1024;

/// The path of tmux's socket of [`Command::socket_path`]'s reply: an
/// absolute path of no control character, within [`MOST_SOCKET_PATH`]
/// bytes; none of another reply.
pub fn socket_path_of(lines: &[Vec<u8>]) -> Option<String> {
    let [line] = lines else { return None };
    let path = std::str::from_utf8(line).ok()?.trim_end_matches('\r');
    let fits = path.starts_with('/')
        && path.len() <= MOST_SOCKET_PATH
        && !path.chars().any(char::is_control);
    fits.then(|| path.to_owned())
}

/// The process id of [`Command::client_pid`]'s reply: none of another
/// reply, nor of 0.
pub fn client_pid_of(lines: &[Vec<u8>]) -> Option<u32> {
    let [line] = lines else { return None };
    std::str::from_utf8(line)
        .ok()?
        .trim_end_matches('\r')
        .parse()
        .ok()
        .filter(|&pid| pid > 0)
}

/// The path of a pane's terminal device of a [`TTYS`] subscription's value:
/// `/dev/` followed by letters, digits and slashes, as `/dev/ttys004` or
/// `/dev/pts/3`, of 32 bytes at most; none of another value.
pub fn tty_of(value: &str) -> Option<String> {
    let rest = value.strip_prefix("/dev/")?;
    let fits = !rest.is_empty()
        && value.len() <= 32
        && !rest.split('/').any(str::is_empty)
        && rest
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'/');
    fits.then(|| value.to_owned())
}

/// The most bytes of a session's name that [`attach_line`] takes.
pub const MOST_SESSION_NAME: usize = 256;

/// The command line, as a shell reads it, that attaches the session named
/// `session` in control mode, of the server of the socket `socket`: `tmux
/// -CC attach -t '=<session>'`, the `=` of the name alone and not its
/// start, and `-S <socket>` of a socket whose name is not `default`, of a
/// server that `tmux -L` or `-S` started; each word quoted where a shell
/// would read it otherwise. None of an empty name, one longer than
/// [`MOST_SESSION_NAME`] or of a control character, nor of a socket's path
/// that [`socket_path_of`] would not take; none of a name or a path of a
/// backslash or a single quote, which shells quote each their own way,
/// fish reading a backslash in single quotes.
pub fn attach_line(session: &str, socket: Option<&str>) -> Option<String> {
    let quotes_alike = |text: &str| !text.contains(['\\', '\'']);
    let name_fits = !session.is_empty()
        && session.len() <= MOST_SESSION_NAME
        && !session.chars().any(char::is_control)
        && quotes_alike(session);
    if !name_fits {
        return None;
    }
    let mut line = "tmux".to_owned();
    if let Some(socket) = socket {
        socket_path_of(&[socket.as_bytes().to_vec()])?;
        if !quotes_alike(socket) {
            return None;
        }
        if socket.rsplit('/').next() != Some("default") {
            line.push_str(" -S ");
            line.push_str(&shell_word(socket));
        }
    }
    line.push_str(" -CC attach -t ");
    line.push_str(&shell_word(&format!("={session}")));
    Some(line)
}

/// `text` as one word of a shell's: as it is where each character is one
/// that no shell reads otherwise, in single quotes else, a single quote of
/// its own written `'\''`. A word that starts with `=`, which zsh expands
/// to a command's path, is quoted.
fn shell_word(text: &str) -> String {
    let plain = |c: char| c.is_ascii_alphanumeric() || "_@%+:,./-".contains(c);
    if !text.is_empty() && text.chars().all(plain) {
        text.to_owned()
    } else {
        quoted(text)
    }
}

/// Whether Lokyr takes the control mode of the tmux of `version`, as
/// [`version_of`] read it: not of an empty one, nor of one whose first
/// numbers, as `3.1` of `3.1c`, are older than [`OLDEST_VERSION`]; of one
/// of no numbers, as a build of tmux's latest source tells, it takes it.
pub fn takes_version(version: &str) -> bool {
    if version.is_empty() {
        return false;
    }
    // The first numbers, of `next-3.6` or `openbsd-7.4` too.
    let Some(start) = version.find(|c: char| c.is_ascii_digit()) else {
        return true;
    };
    let mut numbers = version[start..]
        .split(|c: char| !c.is_ascii_digit())
        .map(str::parse::<u32>);
    let major = numbers.next().and_then(Result::ok).unwrap_or(0);
    let minor = numbers.next().and_then(Result::ok).unwrap_or(0);
    (major, minor) >= OLDEST_VERSION
}

/// `text` as one argument of tmux's command parser: in single quotes, which
/// take every byte as it is, a single quote of its own written `'\''`.
pub fn quote(text: &str) -> Result<String, BadText> {
    if text.chars().any(char::is_control) {
        return Err(BadText);
    }
    Ok(quoted(text))
}

fn quoted(text: &str) -> String {
    format!("'{}'", text.replace('\'', r"'\''"))
}

/// The window and its pane of `new-window`'s reply.
pub fn new_window_of(lines: &[Vec<u8>]) -> Option<(WindowId, PaneId)> {
    let [line] = lines else { return None };
    let mut words = line.split(|&byte| byte == b' ');
    let window = WindowId::parse(words.next()?)?;
    let pane = PaneId::parse(words.next()?)?;
    words.next().is_none().then_some((window, pane))
}

/// The pane of `split-window`'s reply.
pub fn new_pane_of(lines: &[Vec<u8>]) -> Option<PaneId> {
    let [line] = lines else { return None };
    PaneId::parse(line)
}

/// The rows of `capture-pane`'s reply, of their escapes undone: each row's
/// text and its escape sequences, as a terminal would take them.
pub fn captured_of(lines: &[Vec<u8>]) -> Vec<Vec<u8>> {
    lines.iter().map(|line| unescape(line)).collect()
}

/// A window of `list-windows`' reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WindowInfo {
    /// Its id.
    pub window: WindowId,
    /// Its index in the session.
    pub index: u32,
    /// Whether it is the session's current window.
    pub active: bool,
    /// Its columns.
    pub width: u32,
    /// Its rows.
    pub height: u32,
    /// Its panes' layout.
    pub layout: Layout,
    /// Its name.
    pub name: String,
}

/// The windows of `list-windows`' reply; `None` if a line is not one.
pub fn windows_of(lines: &[Vec<u8>]) -> Option<Vec<WindowInfo>> {
    lines
        .iter()
        .map(|line| {
            let mut words = line.splitn(7, |&byte| byte == b' ');
            let window = WindowId::parse(words.next()?)?;
            let index = number(words.next()?)?;
            let active = match words.next()? {
                b"1" => true,
                b"0" => false,
                _ => return None,
            };
            let width = number(words.next()?).filter(|&width| width <= crate::MOST_SIZE)?;
            let height = number(words.next()?).filter(|&height| height <= crate::MOST_SIZE)?;
            let layout = Layout::parse(std::str::from_utf8(words.next()?).ok()?).ok()?;
            let name = String::from_utf8_lossy(words.next()?).into_owned();
            Some(WindowInfo {
                window,
                index,
                active,
                width,
                height,
                layout,
                name,
            })
        })
        .collect()
}

/// A flag of a format, `1` or `0`.
fn flag(word: &[u8]) -> Option<bool> {
    match word {
        b"1" => Some(true),
        b"0" => Some(false),
        _ => None,
    }
}

/// A pane of `list-panes`' reply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PaneInfo {
    /// Its window.
    pub window: WindowId,
    /// Its id.
    pub pane: PaneId,
    /// Whether it is its window's active pane.
    pub active: bool,
    /// Whether its window is zoomed, its active pane alone showing.
    pub zoomed: bool,
}

/// The panes of `list-panes`' reply; `None` if a line is not one.
pub fn panes_of(lines: &[Vec<u8>]) -> Option<Vec<PaneInfo>> {
    lines
        .iter()
        .map(|line| {
            let mut words = line.split(|&byte| byte == b' ');
            let window = WindowId::parse(words.next()?)?;
            let pane = PaneId::parse(words.next()?)?;
            let active = flag(words.next()?)?;
            let zoomed = flag(words.next()?)?;
            words.next().is_none().then_some(PaneInfo {
                window,
                pane,
                active,
                zoomed,
            })
        })
        .collect()
}

/// The panes' sizes of [`Command::pane_sizes`]' reply, each pane's
/// columns and rows, those of tmux's sizes alone; a line that is not one
/// left out.
pub fn pane_sizes_of(lines: &[Vec<u8>]) -> Vec<(PaneId, u32, u32)> {
    lines
        .iter()
        .filter_map(|line| {
            let mut words = line.split(|&byte| byte == b' ');
            let pane = PaneId::parse(words.next()?)?;
            let width = number(words.next()?)?;
            let height = number(words.next()?)?;
            let sizes = 1..=MOST_SIZE;
            (words.next().is_none() && sizes.contains(&width) && sizes.contains(&height))
                .then_some((pane, width, height))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_window_s_pane_sizes_are_asked_and_read_within_tmux_s_bounds() {
        assert_eq!(
            Command::pane_sizes(WindowId(2)).line(),
            "list-panes -t @2 -F '#{pane_id} #{pane_width} #{pane_height}'"
        );
        assert_eq!(
            Command::pane_size(PaneId(4)).line(),
            "display -p -t %4 '#{pane_id} #{pane_width} #{pane_height}'"
        );
        let lines: Vec<Vec<u8>> = [
            "%0 40 23",
            "%1 39 11",
            "%2 0 5",
            "%3 10001 5",
            "%4 3",
            "%5 3 4 5",
            "x 3 4",
            "%6 4294967296 4",
        ]
        .iter()
        .map(|line| line.as_bytes().to_vec())
        .collect();
        assert_eq!(
            pane_sizes_of(&lines),
            [(PaneId(0), 40, 23), (PaneId(1), 39, 11)]
        );
    }

    #[test]
    fn keys_go_as_hexadecimal_bytes_in_short_lines() {
        assert_eq!(
            Command::send_keys(PaneId(0), "a é\r".as_bytes())
                .iter()
                .map(Command::line)
                .collect::<Vec<_>>(),
            ["send-keys -H -t %0 61 20 c3 a9 0d"]
        );
        let many = Command::send_keys(PaneId(3), &[0x1b; Command::KEYS_A_LINE * 2 + 1]);
        assert_eq!(many.len(), 3);
        assert_eq!(many[2].line(), "send-keys -H -t %3 1b");
        assert!(Command::send_keys(PaneId(0), b"").is_empty());
    }

    #[test]
    fn commands_are_of_one_line_each() {
        assert_eq!(
            Command::new_window().line(),
            "new-window -P -F '#{window_id} #{pane_id}'"
        );
        assert_eq!(
            Command::split_window(PaneId(1), Direction::Horizontal).line(),
            "split-window -h -t %1 -P -F '#{pane_id}'"
        );
        assert_eq!(
            Command::split_window(PaneId(2), Direction::Vertical).line(),
            "split-window -v -t %2 -P -F '#{pane_id}'"
        );
        assert_eq!(Command::kill_pane(PaneId(4)).line(), "kill-pane -t %4");
        assert_eq!(
            Command::kill_window(WindowId(4)).line(),
            "kill-window -t @4"
        );
        assert_eq!(Command::select_pane(PaneId(1)).line(), "select-pane -t %1");
        assert_eq!(
            Command::select_window(WindowId(1)).line(),
            "select-window -t @1"
        );
        assert_eq!(
            Command::resize_pane(PaneId(1), 30, 12).line(),
            "resize-pane -t %1 -x 30 -y 12"
        );
        assert_eq!(
            Command::refresh_client_size(100, 30).line(),
            "refresh-client -C 100x30"
        );
        assert_eq!(
            Command::refresh_window_size(WindowId(3), 120, 40).line(),
            "refresh-client -C @3:120x40"
        );
        assert_eq!(
            Command::capture_history(PaneId(0), 2000).line(),
            "capture-pane -p -e -C -J -t %0 -S -2000 -E -1"
        );
        assert_eq!(
            Command::capture_history(PaneId(0), 0).line(),
            "capture-pane -p -e -C -J -t %0 -S -1 -E -1"
        );
        assert_eq!(
            Command::capture_saved_screen(PaneId(0)).line(),
            "capture-pane -p -e -C -a -q -t %0"
        );
        assert_eq!(
            Command::capture_screen(PaneId(0)).line(),
            "capture-pane -p -e -C -t %0"
        );
        assert!(
            Command::pane_state(PaneId(0))
                .line()
                .starts_with("display -p -t %0 '#{pane_width} ")
        );
        assert_eq!(Command::detach_client().line(), "detach-client");
        assert_eq!(Command::kill_pane(PaneId(4)).bytes(), b"kill-pane -t %4\n");
        assert_eq!(Command::version().line(), "display -p '#{version}'");
        assert_eq!(
            Command::pause_after(5).line(),
            "refresh-client -f pause-after=5"
        );
        assert_eq!(
            Command::continue_pane(PaneId(1)).line(),
            "refresh-client -A '%1:continue'"
        );
    }

    #[test]
    fn a_socket_s_path_is_an_absolute_one_of_no_control_character() {
        assert_eq!(Command::socket_path().line(), "display -p '#{socket_path}'");
        let of = |line: &[u8]| socket_path_of(&[line.to_vec()]);
        assert_eq!(
            of(b"/private/tmp/tmux-501/default").as_deref(),
            Some("/private/tmp/tmux-501/default")
        );
        assert_eq!(
            of(b"/tmp/a socket's place/x").as_deref(),
            Some("/tmp/a socket's place/x")
        );
        assert_eq!(of(b"default"), None, "relative");
        assert_eq!(of(b""), None);
        assert_eq!(of(b"/tmp/a\x1b[2Jb"), None, "a control character");
        assert_eq!(of(b"/tmp/\xff"), None, "not text");
        assert_eq!(of(&[b'/'; MOST_SOCKET_PATH + 1]), None);
        assert!(of(&[b'/'; MOST_SOCKET_PATH]).is_some());
        assert_eq!(socket_path_of(&[]), None);
        assert_eq!(socket_path_of(&[b"/a".to_vec(), b"/b".to_vec()]), None);
    }

    #[test]
    fn an_attach_line_names_the_session_alone_and_a_socket_not_the_default() {
        assert_eq!(
            attach_line("prova", Some("/private/tmp/tmux-501/default")).as_deref(),
            Some("tmux -CC attach -t '=prova'")
        );
        assert_eq!(
            attach_line("prova", None).as_deref(),
            Some("tmux -CC attach -t '=prova'")
        );
        assert_eq!(
            attach_line("work", Some("/private/tmp/tmux-501/lokyr-f5b62")).as_deref(),
            Some("tmux -S /private/tmp/tmux-501/lokyr-f5b62 -CC attach -t '=work'")
        );
        assert_eq!(
            attach_line("mine", Some("/tmp/a socket/x")).as_deref(),
            Some("tmux -S '/tmp/a socket/x' -CC attach -t '=mine'")
        );
        assert_eq!(
            attach_line("$(rm)", Some("/tmp/x;y")).as_deref(),
            Some("tmux -S '/tmp/x;y' -CC attach -t '=$(rm)'")
        );
        // A backslash or a single quote, which shells quote each their own
        // way: fish reads `\'` in single quotes as a quote.
        assert_eq!(attach_line(r"x\';cmd #", None), None);
        assert_eq!(attach_line("it's mine", None), None);
        assert_eq!(attach_line("work", Some(r"/tmp/a\b")), None);
        assert_eq!(attach_line("work", Some("/tmp/it's")), None);
        assert_eq!(attach_line("", None), None);
        assert_eq!(attach_line("a\nb", None), None);
        assert_eq!(attach_line(&"s".repeat(MOST_SESSION_NAME + 1), None), None);
        assert!(attach_line(&"s".repeat(MOST_SESSION_NAME), None).is_some());
        assert_eq!(attach_line("prova", Some("default")), None, "relative");
        assert_eq!(attach_line("prova", Some("/tmp/a\x1bb")), None);
    }

    #[test]
    fn a_version_from_3_2_is_taken_and_one_before_or_of_none_refused() {
        assert_eq!(version_of(&[b"3.8a".to_vec()]), "3.8a");
        assert_eq!(version_of(&[b"".to_vec()]), "");
        assert_eq!(version_of(&[]), "");
        for taken in [
            "3.2",
            "3.2a",
            "3.8a",
            "4.0",
            "next-3.6",
            "openbsd-7.4",
            "master",
        ] {
            assert!(takes_version(taken), "{taken}");
        }
        for refused in ["", "3.1", "3.1c", "2.9a", "3", "next-3.1"] {
            assert!(!takes_version(refused), "{refused}");
        }
    }

    #[test]
    fn lokyr_s_acts_are_of_one_line_each() {
        let start = Start::default();
        assert_eq!(
            Command::new_window_beside(WindowId(2), false, &start)
                .unwrap()
                .line(),
            "new-window -a -t @2 -P -F '#{window_id} #{pane_id}'"
        );
        assert_eq!(
            Command::new_window_beside(WindowId(0), true, &start)
                .unwrap()
                .line(),
            "new-window -b -t @0 -P -F '#{window_id} #{pane_id}'"
        );
        assert_eq!(
            Command::split_window_beside(PaneId(1), Direction::Horizontal, true, &start)
                .unwrap()
                .line(),
            "split-window -h -b -t %1 -P -F '#{pane_id}'"
        );
        assert_eq!(
            Command::split_window_beside(PaneId(1), Direction::Vertical, false, &start)
                .unwrap()
                .line(),
            "split-window -v -t %1 -P -F '#{pane_id}'"
        );
        assert_eq!(
            Command::resize_pane_width(PaneId(3), 20).line(),
            "resize-pane -t %3 -x 20"
        );
        assert_eq!(
            Command::resize_pane_height(PaneId(3), 7).line(),
            "resize-pane -t %3 -y 7"
        );
        assert_eq!(Command::zoom_pane(PaneId(3)).line(), "resize-pane -Z -t %3");
        assert_eq!(
            Command::swap_pane(PaneId(0), PaneId(3)).line(),
            "swap-pane -s %0 -t %3"
        );
        assert_eq!(
            Command::move_window(WindowId(0), WindowId(2), false, false).line(),
            "move-window -d -a -s @0 -t @2"
        );
        assert_eq!(
            Command::move_window(WindowId(2), WindowId(0), true, true).line(),
            "move-window -b -s @2 -t @0"
        );
        assert_eq!(
            Command::break_pane(PaneId(3), WindowId(0)).line(),
            "break-pane -a -s %3 -t @0 -P -F '#{window_id} #{pane_id}'"
        );
        assert_eq!(
            Command::automatic_rename(WindowId(1)).line(),
            "set-option -w -t @1 automatic-rename on"
        );
        assert_eq!(
            Command::subscribe_programs().line(),
            "refresh-client -B 'lokyr-programs:%*:#{s/[^ -~]//:pane_current_command}'"
        );
        assert_eq!(
            Command::subscribe_ttys().line(),
            "refresh-client -B 'lokyr-ttys:%*:#{pane_tty}'"
        );
        assert_eq!(Command::client_pid().line(), "display -p '#{client_pid}'");
    }

    #[test]
    fn a_client_s_pid_and_a_pane_s_terminal_are_read_of_their_own_shapes() {
        let lines = |lines: &[&str]| -> Vec<Vec<u8>> {
            lines.iter().map(|line| line.as_bytes().to_vec()).collect()
        };
        assert_eq!(client_pid_of(&lines(&["4321"])), Some(4321));
        assert_eq!(client_pid_of(&lines(&["4321\r"])), Some(4321));
        for wrong in [&[][..], &["0"], &["-1"], &["43 21"], &["4321", "1"], &["x"]] {
            assert_eq!(client_pid_of(&lines(wrong)), None, "{wrong:?}");
        }
        assert_eq!(tty_of("/dev/ttys004").as_deref(), Some("/dev/ttys004"));
        assert_eq!(tty_of("/dev/pts/3").as_deref(), Some("/dev/pts/3"));
        for wrong in [
            "",
            "/dev/",
            "/dev//ttys004",
            "/dev/pts/",
            "/dev/../etc/passwd",
            "/dev/ttys004 ",
            "/dev/tty\u{1b}",
            "/tmp/ttys004",
            "/dev/ttys00000000000000000000000004",
        ] {
            assert_eq!(tty_of(wrong), None, "{wrong:?}");
        }
    }

    #[test]
    fn a_start_s_folder_and_variables_are_quoted() {
        let start = Start {
            folder: Some("/tmp/it's #1".to_owned()),
            beside: true,
            environment: vec![
                ("A".to_owned(), "b c".to_owned()),
                ("EMPTY".to_owned(), String::new()),
            ],
        };
        assert_eq!(
            Command::split_window_beside(PaneId(0), Direction::Horizontal, false, &start)
                .unwrap()
                .line(),
            r"split-window -h -t %0 -c '/tmp/it'\''s ##1' -e 'A=b c' -e 'EMPTY=' -P -F '#{pane_id}'"
        );
        let beside = Start {
            beside: true,
            ..Start::default()
        };
        assert_eq!(
            Command::new_window_beside(WindowId(1), false, &beside)
                .unwrap()
                .line(),
            "new-window -a -t @1 -c '#{pane_current_path}' -P -F '#{window_id} #{pane_id}'"
        );
        let bad = |environment: Vec<(String, String)>, folder: Option<&str>| {
            let start = Start {
                folder: folder.map(str::to_owned),
                environment,
                ..Start::default()
            };
            Command::new_window_beside(WindowId(0), false, &start)
        };
        assert_eq!(bad(vec![(String::new(), "x".into())], None), Err(BadText));
        assert_eq!(bad(vec![("A=B".into(), "x".into())], None), Err(BadText));
        assert_eq!(bad(vec![("A".into(), "x\ny".into())], None), Err(BadText));
        assert_eq!(bad(Vec::new(), Some("/tmp/a\nb")), Err(BadText));
    }

    #[test]
    fn a_name_is_quoted_of_its_quotes_and_formats() {
        assert_eq!(
            Command::rename_window(WindowId(1), "it's #1; $HOME ~ {x}")
                .unwrap()
                .line(),
            r"rename-window -t @1 'it'\''s ##1; $HOME ~ {x}'"
        );
        assert_eq!(
            Command::rename_window(WindowId(1), "").unwrap().line(),
            "rename-window -t @1 ''"
        );
        assert_eq!(Command::rename_window(WindowId(1), "a\nb"), Err(BadText));
        assert_eq!(quote("\u{1b}[1m"), Err(BadText));
        assert_eq!(quote("\u{9b}"), Err(BadText));
        assert_eq!(quote("é ✔"), Ok("'é ✔'".into()));
    }

    #[test]
    fn replies_read_their_ids() {
        assert_eq!(
            new_window_of(&[b"@1 %1".to_vec()]),
            Some((WindowId(1), PaneId(1)))
        );
        assert_eq!(new_window_of(&[b"@1 %1 x".to_vec()]), None);
        assert_eq!(new_window_of(&[]), None);
        assert_eq!(new_pane_of(&[b"%2".to_vec()]), Some(PaneId(2)));
        assert_eq!(new_pane_of(&[b"%2".to_vec(), b"%3".to_vec()]), None);
    }

    #[test]
    fn a_capture_undoes_its_escapes() {
        assert_eq!(
            captured_of(&[b"\t\\033[1mb\\033[0m\\\\".to_vec(), Vec::new()]),
            [b"\t\x1b[1mb\x1b[0m\\".to_vec(), Vec::new()]
        );
    }

    #[test]
    fn windows_read_their_layouts_and_names() {
        let windows = windows_of(&[
            b"@0 0 0 100 30 a87d,100x30,0,0,0 bash".to_vec(),
            b"@1 1 1 100 30 eb8f,100x30,0,0{50x30,0,0,1,49x30,51,0,2} two words".to_vec(),
        ])
        .unwrap();
        assert_eq!(windows.len(), 2);
        assert_eq!(windows[1].window, WindowId(1));
        assert!(windows[1].active);
        assert_eq!(windows[1].layout.panes(), [PaneId(1), PaneId(2)]);
        assert_eq!(windows[1].name, "two words");
        assert_eq!(
            windows_of(&[b"@0 0 2 100 30 a87d,100x30,0,0,0 bash".to_vec()]),
            None
        );
        assert_eq!(
            windows_of(&[b"@0 0 0 100 30 a87e,100x30,0,0,0 bash".to_vec()]),
            None
        );
        // A window past tmux's sizes is none.
        assert_eq!(
            windows_of(&[b"@0 0 0 65535 30 a87d,100x30,0,0,0 bash".to_vec()]),
            None
        );
        assert_eq!(windows_of(&[]), Some(Vec::new()));
    }

    #[test]
    fn panes_read_their_windows_and_which_is_active() {
        // As tmux 3.8a answers in its control mode.
        assert_eq!(
            Command::list_panes().line(),
            "list-panes -s -F '#{window_id} #{pane_id} #{pane_active} #{window_zoomed_flag}'"
        );
        let panes = panes_of(&[
            b"@0 %0 0 1".to_vec(),
            b"@0 %1 1 1".to_vec(),
            b"@1 %2 1 0".to_vec(),
        ])
        .unwrap();
        let pane = |window, pane, active, zoomed| PaneInfo {
            window: WindowId(window),
            pane: PaneId(pane),
            active,
            zoomed,
        };
        assert_eq!(
            panes,
            [
                pane(0, 0, false, true),
                pane(0, 1, true, true),
                pane(1, 2, true, false)
            ]
        );
        assert_eq!(panes_of(&[b"@0 %0 2 0".to_vec()]), None);
        assert_eq!(panes_of(&[b"@0 %0 1 0 more".to_vec()]), None);
        assert_eq!(panes_of(&[b"@0 %0 1".to_vec()]), None);
        assert_eq!(panes_of(&[b"%0 @0 1 0".to_vec()]), None);
        assert_eq!(panes_of(&[]), Some(Vec::new()));
    }
}
