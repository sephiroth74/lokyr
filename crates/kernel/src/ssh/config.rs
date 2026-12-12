//! The hosts that the user's ssh config names, as `ssh_config(5)` reads
//! its lines: each `Host` line's names but its patterns, of the files that
//! its `Include`s name too, read as ssh reads them, under the config's own
//! folder alone, `~/.ssh`, which a plugin's `fs-read` of the config covers.
//!
//! Reading them reads the disk, which a config linked into a cloud's
//! folder and not on the Mac, or a home on a network's volume, makes slow:
//! [`Cache`] reads them on a thread of its own, and an ask takes its last
//! read at once.

use std::fmt;
use std::io::Read as _;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex, PoisonError};
use std::time::{Duration, Instant};

#[cfg(test)]
mod tests;

/// The most bytes of a file that a read takes, past which it reads none of
/// it: a config's of thousands of hosts.
const MOST_BYTES: u64 = 1 << 20;

/// The most files that a read takes, the config and its includes, as ssh
/// stops at 16 levels of them.
const MOST_FILES: usize = 64;
const MOST_DEPTH: usize = 16;

/// How long a read holds before an ask of the same folder reads anew.
const FRESH: Duration = Duration::from_secs(2);

/// How long an ask waits for the read that it starts before it takes the
/// last read.
const WAIT: Duration = Duration::from_millis(30);

/// The most hosts that a read gives, and the most characters of one,
/// past which it is left out.
pub const MOST_HOSTS: usize = 1000;
const MOST_NAME: usize = 255;

/// The hosts that `folder/config` names, `folder` the user's `~/.ssh`: each
/// `Host` line's names, in the files' order, but those of a pattern (`*`,
/// `?`) or a negation (`!`), of a control character, or too long; those of
/// its `Include`s too, each file that one names under `folder` read where
/// it stands, in its glob's order; each name once, whatever its case, the
/// first as written. None of a config that is not there.
pub fn hosts(folder: &Path) -> Vec<String> {
    let mut read = Read {
        folder,
        files: 0,
        hosts: Vec::new(),
    };
    read.file(&folder.join("config"), 0);
    read.hosts
}

/// A read under way: the user's ssh folder, the files that it read, and
/// the hosts that it found.
struct Read<'a> {
    folder: &'a Path,
    files: usize,
    hosts: Vec<String>,
}

impl Read<'_> {
    /// Reads `path`'s lines, at `depth` of includes.
    fn file(&mut self, path: &Path, depth: usize) {
        if depth > MOST_DEPTH || self.files >= MOST_FILES || self.hosts.len() >= MOST_HOSTS {
            return;
        }
        self.files += 1;
        if !path.metadata().is_ok_and(|metadata| metadata.is_file()) {
            return;
        }
        // Read to the bound alone, whatever the file's size said before:
        // one that grows meanwhile is read no further.
        let mut bytes = Vec::new();
        let read = std::fs::File::open(path)
            .and_then(|file| file.take(MOST_BYTES + 1).read_to_end(&mut bytes));
        if read.is_err() || bytes.len() as u64 > MOST_BYTES {
            return;
        }
        let text = String::from_utf8_lossy(&bytes);
        for line in text.lines() {
            let Some((keyword, arguments)) = line_of(line) else {
                continue;
            };
            if keyword.eq_ignore_ascii_case("Host") {
                for name in arguments {
                    self.host(name);
                }
            } else if keyword.eq_ignore_ascii_case("Include") {
                for pattern in arguments {
                    for included in self.included(&pattern) {
                        self.file(&included, depth + 1);
                    }
                }
            }
        }
    }

    /// Takes the `Host` line's name `name`, unless it is a pattern, a
    /// negation, of a control character, too long, or taken already.
    fn host(&mut self, name: String) {
        if self.hosts.len() >= MOST_HOSTS
            || name.is_empty()
            || name.chars().count() > MOST_NAME
            || name.contains(['*', '?', '!'])
            || name.chars().any(char::is_control)
            || self
                .hosts
                .iter()
                .any(|taken| taken.eq_ignore_ascii_case(&name))
        {
            return;
        }
        self.hosts.push(name);
    }

    /// The files that an `Include`'s `pattern` names, as ssh's glob gives
    /// them, in their order: of `~` for the home, the folder that holds
    /// the user's ssh folder, a path of no `/` at its start from the ssh
    /// folder; none past it nor of `..`.
    fn included(&self, pattern: &str) -> Vec<PathBuf> {
        // An absolute path joins as itself.
        let path = match pattern.strip_prefix("~/") {
            Some(rest) => match self.folder.parent() {
                Some(home) => home.join(rest),
                None => return Vec::new(),
            },
            None => self.folder.join(pattern),
        };
        let Ok(rest) = path.strip_prefix(self.folder) else {
            return Vec::new();
        };
        if rest
            .components()
            .any(|component| !matches!(component, Component::Normal(_)))
        {
            return Vec::new();
        }
        let mut found = vec![self.folder.to_path_buf()];
        for component in rest.components() {
            let part = component.as_os_str().to_string_lossy();
            if !part.contains(['*', '?']) {
                found = found.into_iter().map(|at| at.join(&*part)).collect();
                continue;
            }
            let mut matched = Vec::new();
            for at in found {
                let Ok(entries) = std::fs::read_dir(&at) else {
                    continue;
                };
                let mut names: Vec<String> = entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.file_name().to_string_lossy().into_owned())
                    // As glob, a hidden name of none but a pattern of a dot.
                    .filter(|name| !name.starts_with('.') || part.starts_with('.'))
                    .filter(|name| wildcard(&part, name))
                    .collect();
                names.sort();
                matched.extend(names.into_iter().map(|name| at.join(name)));
            }
            found = matched;
        }
        found
    }
}

/// The keyword of a config's `line` and its arguments, as ssh splits them:
/// the keyword of any case, blanks or one `=` after it, each argument
/// apart by blanks, in double or single quotes to hold blanks; none of a
/// blank line or a comment.
fn line_of(line: &str) -> Option<(String, Vec<String>)> {
    let line = line.trim_start();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let end = line
        .find(|c: char| c.is_whitespace() || c == '=')
        .unwrap_or(line.len());
    let (keyword, rest) = line.split_at(end);
    let rest = rest.trim_start();
    let rest = rest.strip_prefix('=').unwrap_or(rest);
    Some((keyword.to_owned(), arguments(rest)))
}

/// `text`'s arguments, apart by blanks, a pair of double or single quotes
/// holding blanks, a backslash outside single quotes taking the character
/// after it as it is; the line's rest past a `#` at an argument's start
/// a comment.
fn arguments(text: &str) -> Vec<String> {
    let mut arguments = Vec::new();
    let mut chars = text.chars().peekable();
    loop {
        while chars.next_if(|c| c.is_whitespace()).is_some() {}
        match chars.peek() {
            None | Some('#') => return arguments,
            Some(_) => {}
        }
        let mut argument = String::new();
        let mut quote = None;
        while let Some(c) = chars.next() {
            match (quote, c) {
                (None, c) if c.is_whitespace() => break,
                (None, '"' | '\'') => quote = Some(c),
                (Some(open), c) if c == open => quote = None,
                (Some('\''), c) => argument.push(c),
                (_, '\\') => argument.extend(chars.next()),
                (_, c) => argument.push(c),
            }
        }
        arguments.push(argument);
    }
}

/// Whether `name` matches `pattern`, whose `*` stands for any characters,
/// none too, and `?` for one.
fn wildcard(pattern: &str, name: &str) -> bool {
    let (pattern, name): (Vec<char>, Vec<char>) =
        (pattern.chars().collect(), name.chars().collect());
    // The last `*`'s place in each, to go back to as a later match fails.
    let (mut p, mut n, mut star, mut taken) = (0, 0, None, 0);
    while n < name.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some(p);
                taken = n;
                p += 1;
            }
            Some(&c) if c == '?' || c == name[n] => {
                p += 1;
                n += 1;
            }
            _ => match star {
                Some(at) => {
                    p = at + 1;
                    taken += 1;
                    n = taken;
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

/// The ssh config's hosts as a thread of their own reads them, which an
/// ask takes at once of the last read.
#[derive(Clone)]
pub struct Cache {
    shared: Arc<(Mutex<Reading>, Condvar)>,
    reader: Arc<Reader>,
    /// How long a read holds, and how long an ask of another folder waits.
    fresh: Duration,
    wait: Duration,
}

/// What reads a folder's config's hosts: [`hosts`], or a test's own.
type Reader = dyn Fn(&Path) -> Vec<String> + Send + Sync;

/// The last read and its folder, as it ended, and whether a read runs.
#[derive(Default)]
struct Reading {
    folder: Option<PathBuf>,
    hosts: Vec<String>,
    ended: Option<Instant>,
    running: bool,
}

impl Default for Cache {
    fn default() -> Self {
        Self::with_reader(hosts)
    }
}

impl fmt::Debug for Cache {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Cache").finish_non_exhaustive()
    }
}

impl Cache {
    /// A cache whose reads are `reader`'s, as [`hosts`] reads.
    pub fn with_reader(reader: impl Fn(&Path) -> Vec<String> + Send + Sync + 'static) -> Self {
        Self {
            shared: Arc::new((Mutex::new(Reading::default()), Condvar::new())),
            reader: Arc::new(reader),
            fresh: FRESH,
            wait: WAIT,
        }
    }

    /// The hosts of the config in `folder`, at once: the last read's. Where
    /// no read runs, and the last is of another folder, of none, or older
    /// than two seconds, a read of `folder` starts on a thread of its own,
    /// which the ask waits for 30 ms at most: past it, the last read's
    /// hosts, or none of a first read, which the next asks take as it
    /// ends.
    pub fn hosts(&self, folder: &Path) -> Vec<String> {
        let (lock, ended) = &*self.shared;
        let mut reading = lock.lock().unwrap_or_else(PoisonError::into_inner);
        let same = reading.folder.as_deref() == Some(folder);
        let fresh = same && reading.ended.is_some_and(|at| at.elapsed() < self.fresh);
        if !reading.running && !fresh {
            let shared = Arc::clone(&self.shared);
            let reader = Arc::clone(&self.reader);
            let asked = folder.to_owned();
            let started = std::thread::Builder::new()
                .name("lokyr-ssh-hosts".to_owned())
                .spawn(move || {
                    let hosts = reader(&asked);
                    let (lock, ended) = &*shared;
                    *lock.lock().unwrap_or_else(PoisonError::into_inner) = Reading {
                        folder: Some(asked),
                        hosts,
                        ended: Some(Instant::now()),
                        running: false,
                    };
                    ended.notify_all();
                });
            reading.running = started.is_ok();
            // Waited for, the last read's of another folder, or stale, so
            // that a config that reads quickly answers as it is now.
            let until = Instant::now() + self.wait;
            while reading.running {
                let left = until.saturating_duration_since(Instant::now());
                if left.is_zero() {
                    break;
                }
                reading = ended
                    .wait_timeout(reading, left)
                    .unwrap_or_else(PoisonError::into_inner)
                    .0;
            }
        }
        // The last read of another folder names none of this one's hosts.
        if reading.folder.as_deref() == Some(folder) {
            reading.hosts.clone()
        } else {
            Vec::new()
        }
    }
}
