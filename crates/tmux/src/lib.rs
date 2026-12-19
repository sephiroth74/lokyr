//! tmux's control mode, of no I/O.
//!
//! A program that starts `tmux -CC` (or `-C`) speaks to tmux in lines: it
//! writes a command a line, and tmux writes back each command's reply
//! between a `%begin` and an `%end` or `%error` of the same numbers, and,
//! outside them, notifications of what changes, as `%output` of a pane's
//! output and `%layout-change` of a window's panes. This crate reads those
//! lines and builds those commands; the bytes are its caller's to carry.
//!
//! - [`Client`]: the commands sent, each of a tag, and tmux's bytes read
//!   into [`Event`]s, each reply given to its command's tag in order.
//! - [`Command`]: the commands, quoted as tmux's parser reads them, and the
//!   parse of their replies ([`new_window_of`], [`windows_of`], …).
//! - [`Notification`]: the notifications.
//! - [`Layout`]: a window's layout, of its checksum, and its [`Split`]s.
//! - [`capture_commands`] and [`drawn`]: a pane's history, screen, cursor
//!   and modes, captured as a client attaches, drawn again; [`caught_up`]:
//!   its screens drawn again once tmux paused it.
//!
//! The control mode is described at
//! <https://github.com/tmux/tmux/wiki/Control-Mode>.

/// The most columns or rows of a tmux window or pane, tmux's own bound:
/// a size past it, which no tmux tells, is refused, as a terminal of it
/// would take gigabytes.
pub const MOST_SIZE: u32 = 10_000;

mod capture;
mod client;
mod command;
mod escape;
mod id;
mod layout;
mod lines;
mod notification;
mod parser;

pub use capture::{
    CAPTURE_COMMANDS, CursorShape, PaneState, capture_commands, caught_up, draw, drawn,
};
pub use client::{Client, Event};
pub use command::{
    BadText, Command, MOST_SESSION_NAME, MOST_SOCKET_PATH, OLDEST_VERSION, PROGRAMS, PaneInfo,
    Start, TTYS, WindowInfo, attach_line, captured_of, client_pid_of, new_pane_of, new_window_of,
    pane_sizes_of, panes_of, quote, socket_path_of, takes_version, tty_of, version_of, windows_of,
};
pub use escape::unescape;
pub use id::{PaneId, SessionId, WindowId};
pub use layout::{Cell, Direction, Kind, Layout, LayoutError, Split, checksum};
pub use lines::{Line, Lines};
pub use notification::{Malformed, Notification};
pub use parser::{Guard, Parser, Reply};
