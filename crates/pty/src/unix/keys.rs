//! The keys of the standard input, one at a time, for a command that asks
//! its user something in the terminal that runs it.

use std::fmt;
use std::io;

/// The standard input, read a key at a time. Of a terminal, each key comes
/// as it is typed, of no echo, the keys of the signals as any other, and
/// what was typed before is forgotten; the terminal's settings go back as
/// this drops. Of anything else, as a pipe, its bytes come as they are.
pub struct Keys {
    /// The terminal's settings as they were; none of an input that is no
    /// terminal, or whose settings did not change.
    saved: Option<libc::termios>,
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
        // SAFETY: the struct is plain data, which zeros make valid.
        let mut settings: libc::termios = unsafe { std::mem::zeroed() };
        // SAFETY: the standard input's descriptor, and a struct that
        // `tcgetattr` fills in; it fails of an input that is no terminal.
        if unsafe { libc::tcgetattr(libc::STDIN_FILENO, &raw mut settings) } != 0 {
            return Self { saved: None };
        }
        let saved = settings;
        settings.c_lflag &= !(libc::ICANON | libc::ECHO | libc::ISIG);
        settings.c_cc[libc::VMIN] = 1;
        settings.c_cc[libc::VTIME] = 0;
        // SAFETY: the same descriptor, and settings that `tcgetattr` gave,
        // of other flags; the input typed so far goes with the change.
        let set =
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSAFLUSH, &raw const settings) };
        Self {
            saved: (set == 0).then_some(saved),
        }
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

impl Drop for Keys {
    fn drop(&mut self) {
        if let Some(saved) = &self.saved {
            // SAFETY: the standard input's descriptor, and the settings
            // that `tcgetattr` gave of it.
            unsafe { libc::tcsetattr(libc::STDIN_FILENO, libc::TCSANOW, saved) };
        }
    }
}
