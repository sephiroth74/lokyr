//! The keys of the standard input, one at a time, the size of the standard
//! output's terminal, and what that terminal replies to a question, for a
//! command that shows or asks something in the terminal that runs it.

use std::fmt;
use std::io::{self, IsTerminal, Write};
use std::time::{Duration, Instant};

/// The standard input, read a key at a time. Of a terminal, each key comes
/// as it is typed, of no echo, the keys of the signals as any other, and
/// what was typed before is forgotten; the terminal's settings go back as
/// this drops. Of anything else, as a pipe, its bytes come as they are.
pub struct Keys {
    /// The terminal's settings as they were; none of an input that is no
    /// terminal, or whose settings did not change.
    saved: Option<libc::termios>,
    /// Whether what no one read goes as the settings go back.
    forgets: bool,
}

impl fmt::Debug for Keys {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Keys")
            .field("terminal", &self.saved.is_some())
            .finish()
    }
}

impl Keys {
    /// The keys of the standard input, from now on.
    pub fn of_input() -> Self {
        Self::of_bytes((1, 0), libc::TCSAFLUSH)
    }

    /// The bytes of the standard input from now on, a read of which waits
    /// for `minimum` of them, or for `tenths` of a second of none, the
    /// settings changed as `when` tells.
    fn of_bytes((minimum, tenths): (u8, u8), when: libc::c_int) -> Self {
        // SAFETY: the struct is plain data, which zeros make valid.
        let mut settings: libc::termios = unsafe { std::mem::zeroed() };
        // SAFETY: the standard input's descriptor, and a struct that
        // `tcgetattr` fills in; it fails of an input that is no terminal.
        if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &raw mut settings) } != 0 {
            return Self {
                saved: None,
                forgets: false,
            };
        }
        let saved = settings;
        settings.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        settings.c_cc[libc::VMIN] = minimum;
        settings.c_cc[libc::VTIME] = tenths;
        // SAFETY: the same descriptor, and settings that `tcgetattr` gave,
        // of other flags; the input typed so far goes with a change that
        // flushes it.
        let set = unsafe { libc::tcsetattr(libc::STDIN_FILENO, when, &raw const settings) };
        Self {
            saved: (set == 0).then_some(saved),
            forgets: false,
        }
    }

    /// The next byte of those typed already, without a wait; none of none.
    pub fn waiting(&mut self) -> Option<u8> {
        let mut count: libc::c_int = 0;
        // SAFETY: the standard input's descriptor, and a number that the
        // request fills in.
        let told = unsafe { libc::ioctl(libc::STDIN_FILENO, libc::FIONREAD, &raw mut count) };
        if told != 0 || count < 1 {
            return None;
        }
        self.next()
    }
}

impl Iterator for Keys {
    type Item = u8;

    /// The next byte typed; none at the input's end, or of an input that
    /// does not read.
    fn next(&mut self) -> Option<u8> {
        let mut byte = 0_u8;
        loop {
            // SAFETY: a read of one byte into a byte of this frame, of the
            // standard input's descriptor.
            let read = unsafe { libc::read(libc::STDIN_FILENO, (&raw mut byte).cast(), 1) };
            match read {
                1 => return Some(byte),
                -1 if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => {}
                _ => return None,
            }
        }
    }
}

/// What the terminal of the standard output replies to `question`, control
/// sequences that ask it about itself: its bytes, up to where `whole` tells
/// that they hold every reply, or as many as came `within` that time, of no
/// echo. None where the standard input or output is no terminal, or where
/// the terminal is another job's, as of a command run in the background,
/// which a change of its settings stops. What the user types meanwhile
/// comes among the replies; [`INTERRUPT`] ends the wait at once.
pub fn ask_terminal(
    question: &str,
    within: Duration,
    mut whole: impl FnMut(&[u8]) -> bool,
) -> Option<Vec<u8>> {
    let mut out = io::stdout();
    if !out.is_terminal() {
        return None;
    }
    // SAFETY: calls that take a descriptor or nothing, and tell a number:
    // -1, no group's, of an input that is no terminal.
    let front = unsafe { libc::tcgetpgrp(libc::STDIN_FILENO) == libc::getpgrp() };
    if !front {
        return None;
    }
    // A read waits a tenth of a second at most.
    let mut keys = Keys::of_bytes((0, 1), libc::TCSADRAIN);
    keys.saved?;
    let deadline = Instant::now() + within;
    out.write_all(question.as_bytes()).ok()?;
    out.flush().ok()?;
    let mut replies = Vec::new();
    while !whole(&replies) && !replies.contains(&INTERRUPT) && Instant::now() < deadline {
        let mut bytes = [0_u8; 256];
        // SAFETY: a read into the array, of its length at most, of the
        // standard input's descriptor.
        let read =
            unsafe { libc::read(libc::STDIN_FILENO, bytes.as_mut_ptr().cast(), bytes.len()) };
        match usize::try_from(read) {
            Ok(read) => replies.extend_from_slice(&bytes[..read]),
            Err(_) if io::Error::last_os_error().kind() == io::ErrorKind::Interrupted => {}
            Err(_) => break,
        }
    }
    // What the terminal still replies is no key of the shell's.
    keys.forgets = !whole(&replies);
    Some(replies)
}

/// The byte of ⌃C, which the user interrupts a command with.
pub const INTERRUPT: u8 = 0x03;

/// The size of the terminal that the standard output writes to, its
/// columns and its rows, as a command that asks its user something
/// measures what it shows; none of an output that is no terminal, or of a
/// terminal that tells no size.
pub fn output_size() -> Option<(u16, u16)> {
    // SAFETY: the struct is plain data, which zeros make valid.
    let mut size: libc::winsize = unsafe { std::mem::zeroed() };
    // SAFETY: the standard output's descriptor, and a struct that the
    // request fills in; it fails of an output that is no terminal.
    let told = unsafe { libc::ioctl(libc::STDOUT_FILENO, libc::TIOCGWINSZ, &raw mut size) };
    (told == 0 && size.ws_col > 0 && size.ws_row > 0).then_some((size.ws_col, size.ws_row))
}

impl Drop for Keys {
    fn drop(&mut self) {
        if let Some(saved) = &self.saved {
            let when = if self.forgets {
                libc::TCSAFLUSH
            } else {
                libc::TCSANOW
            };
            // SAFETY: the standard input's descriptor, and the settings
            // that `tcgetattr` gave of it.
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, when, saved) };
        }
    }
}
