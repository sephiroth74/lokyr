//! The commands that a client sends tmux, a line each, of their arguments
//! quoted as tmux's command parser reads them, and their replies' parse.

use std::fmt::Write as _;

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
/// the command's line or reach tmux's parser as one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BadText;

impl std::fmt::Display for BadText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("the text holds a control character")
    }
}

impl std::error::Error for BadText {}

/// The format of `new-window`'s and `split-window`'s replies.
const NEW_WINDOW_FORMAT: &str = "#{window_id} #{pane_id}";
const NEW_PANE_FORMAT: &str = "#{pane_id}";
/// The format of `list-windows`' lines: the name last, as it may hold
/// spaces.
const WINDOWS_FORMAT: &str = "#{window_id} #{window_index} #{window_active} #{window_width} #{window_height} #{window_layout} #{window_name}";
/// The format of `list-panes`' lines.
const PANES_FORMAT: &str = "#{window_id} #{pane_id} #{pane_active} #{window_zoomed_flag}";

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

    /// `capture-pane`: `pane`'s screen and the `history` rows above it, of
    /// their colors and attributes as escape sequences, wrapped lines
    /// joined, its reply read by [`captured_of`].
    pub fn capture_pane(pane: PaneId, history: u32) -> Self {
        Self {
            line: format!("capture-pane -p -e -C -J -t {pane} -S -{history}"),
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

    /// `detach-client`: the client detached, the session's programs
    /// running on; tmux ends the control mode of `%exit`.
    pub fn detach_client() -> Self {
        Self {
            line: "detach-client".to_owned(),
        }
    }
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
            let width = number(words.next()?)?;
            let height = number(words.next()?)?;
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

#[cfg(test)]
mod tests {
    use super::*;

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
            Command::capture_pane(PaneId(0), 2000).line(),
            "capture-pane -p -e -C -J -t %0 -S -2000"
        );
        assert_eq!(Command::detach_client().line(), "detach-client");
        assert_eq!(Command::kill_pane(PaneId(4)).bytes(), b"kill-pane -t %4\n");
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
