//! The histories that the shells keep themselves, read and never written:
//! zsh's file, of its plain lines or of its times too, whose bytes past
//! ASCII it writes its own way, and bash's, of times or of none.

use std::fs;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use super::is_kept;
use super::store::tail;

/// The most bytes of a shell's file that are read, its last.
pub(super) const MOST_READ: u64 = 4 << 20;

/// The most files whose lines are held.
const MOST_FILES: usize = 4;

/// The most links from the file that a shell names to the one it is.
const MOST_LINKS: usize = 8;

/// A shell's own history file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShellFile {
    /// Where it is.
    pub path: PathBuf,
    /// The shell that writes it.
    pub kind: ShellKind,
}

/// A shell whose history file the app reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShellKind {
    /// zsh.
    Zsh,
    /// bash.
    Bash,
}

impl ShellKind {
    /// The shell of `name`, if the app reads its file.
    pub fn of_name(name: &str) -> Option<Self> {
        match name {
            "zsh" => Some(Self::Zsh),
            "bash" => Some(Self::Bash),
            _ => None,
        }
    }
}

/// A shell's command lines, the oldest first, one after the other.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Lines {
    text: String,
    /// Where each ends in the text.
    ends: Vec<u32>,
}

impl Lines {
    /// Its lines, the latest first.
    pub fn latest(&self) -> impl Iterator<Item = &str> {
        (0..self.ends.len()).rev().map(|at| {
            let start = at.checked_sub(1).map_or(0, |before| self.ends[before]);
            &self.text[start as usize..self.ends[at] as usize]
        })
    }

    /// Takes `line` at its end, without the spaces after it but one that a
    /// backslash escapes; none that is no line to keep.
    fn take(&mut self, line: &str) {
        let trimmed = line.trim_end();
        let line = if trimmed.ends_with('\\') {
            line
        } else {
            trimmed
        };
        if !is_kept(line) {
            return;
        }
        self.text.push_str(line);
        self.ends
            .push(u32::try_from(self.text.len()).unwrap_or(u32::MAX));
    }
}

/// What tells that a file changed since it was read.
type Stamp = (u64, Option<SystemTime>);

/// The shells' files that were read, the last read last.
#[derive(Debug, Default)]
pub(super) struct Shells {
    files: Vec<(ShellFile, Stamp, Lines)>,
}

impl Shells {
    /// The lines of `file`, read again only where it changed; none of a path
    /// that is not absolute, of anything but a file, or of one on a volume
    /// that may not answer, such as a share of the network.
    pub fn lines(&mut self, file: &ShellFile) -> Option<&Lines> {
        let place = resolved(&file.path)?;
        let metadata = fs::metadata(&place).ok().filter(fs::Metadata::is_file)?;
        let stamp = (metadata.len(), metadata.modified().ok());
        let held = self.files.iter().position(|(held, _, _)| held == file);
        let read = match held.map(|at| self.files.remove(at)) {
            Some(held) if held.1 == stamp => held,
            _ => {
                let bytes = tail(&place, MOST_READ, false).ok()?;
                (file.clone(), stamp, parse(&bytes, file.kind))
            }
        };
        if self.files.len() >= MOST_FILES {
            self.files.remove(0);
        }
        self.files.push(read);
        self.files.last().map(|(_, _, lines)| lines)
    }
}

/// The file that `path`, absolute, is or links to, of no look at a volume
/// that may not answer.
fn resolved(path: &Path) -> Option<PathBuf> {
    let mut path = path.to_owned();
    let volumes = lokyr_pty::Volumes::now();
    for _ in 0..MOST_LINKS {
        if !path.is_absolute() || volumes.may_wait(&path) {
            return None;
        }
        match fs::read_link(&path) {
            Ok(target) => path = path.parent()?.join(target),
            Err(_) => return Some(path),
        }
    }
    None
}

/// The command lines of `bytes`, a file of `kind`.
pub(super) fn parse(bytes: &[u8], kind: ShellKind) -> Lines {
    let mut lines = Lines::default();
    lines.text.reserve(bytes.len());
    match kind {
        ShellKind::Zsh => zsh(bytes, &mut lines),
        ShellKind::Bash => bash(bytes, &mut lines),
    }
    lines.text.shrink_to_fit();
    lines
}

/// zsh's: a command a line, after `: time:duration;` where it keeps the
/// times, the line breaks of one of several lines each after a backslash,
/// and the bytes that its own text marks, some of UTF-8's among them, each
/// after 0x83 and of its sixth bit turned.
fn zsh(bytes: &[u8], lines: &mut Lines) {
    let mut goes_on = false;
    for row in bytes.split(|&byte| byte == b'\n') {
        let (within, ends) = (goes_on, row.last() != Some(&b'\\'));
        goes_on = !ends;
        if within || !ends {
            continue;
        }
        let row = untimed(row);
        if row.contains(&0x83) {
            let mut plain = Vec::with_capacity(row.len());
            let mut rest = row.iter();
            while let Some(&byte) = rest.next() {
                if byte == 0x83 {
                    plain.extend(rest.next().map(|&marked| marked ^ 0x20));
                } else {
                    plain.push(byte);
                }
            }
            if let Ok(line) = std::str::from_utf8(&plain) {
                lines.take(line);
            }
        } else if let Ok(line) = std::str::from_utf8(row) {
            lines.take(line);
        }
    }
}

/// `row` of zsh's file without the `: time:duration;` before its command.
fn untimed(row: &[u8]) -> &[u8] {
    let digits = |text: &[u8]| text.iter().take_while(|byte| byte.is_ascii_digit()).count();
    let after = |text| {
        let rest = <[u8]>::strip_prefix(text, b": ")?;
        let rest = rest.trim_ascii_start();
        let time = digits(rest);
        let rest = rest[time..].strip_prefix(b":").filter(|_| time > 0)?;
        let took = digits(rest);
        rest[took..].strip_prefix(b";").filter(|_| took > 0)
    };
    after(row).unwrap_or(row)
}

/// bash's: a command a line, or, where it keeps the times, each after a
/// line of `#` and its time, of all the lines up to the next.
fn bash(bytes: &[u8], lines: &mut Lines) {
    let is_time = |row: &[u8]| {
        row.strip_prefix(b"#")
            .is_some_and(|time| !time.is_empty() && time.iter().all(u8::is_ascii_digit))
    };
    let mut rows = bytes
        .split(|&byte| byte == b'\n')
        .filter(|row| !row.is_empty())
        .peekable();
    let mut timed = false;
    while let Some(row) = rows.next() {
        if is_time(row) {
            timed = true;
            continue;
        }
        // Of a time, what comes before the next is the rest of the command.
        let mut whole = true;
        while timed && rows.next_if(|row| !is_time(row)).is_some() {
            whole = false;
        }
        if whole && let Ok(line) = std::str::from_utf8(row) {
            lines.take(line);
        }
    }
}
