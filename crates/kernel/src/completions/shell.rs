//! What a pane's own shell completes a word with, as zsh's completion
//! functions find it, options, arguments and descriptions: asked by a key of
//! Lokyr's own, which the shells' integration binds, and told by a copy of
//! the shell to a socket of the app's, in a folder that its account alone
//! reads.
//!
//! What it tells is checked as any other program's output would be: it is of
//! the token of a shell that was asked, within a size and a time, and holds
//! nothing that would run or hide once it is typed.

use std::path::{Path, PathBuf};

use lokyr_plugin_sdk::host::{Completion, CompletionKind};
use lokyr_plugin_sdk::text::is_hidden;

use super::{Found, Place, shown};

#[cfg(all(test, unix))]
mod tests;

/// The key that asks a shell for what completes the word at its cursor, as
/// the integration binds it: one of no keyboard.
pub const KEY: &[u8] = b"\x1b[133~";

/// The most characters of a description that are kept, past any row.
const MOST_DESCRIPTION: usize = 200;

/// How a shell is asked: by the key above, written to its terminal.
pub struct Shell {
    /// Its token, which it tells with its answer.
    pub token: String,
    /// Whether it is asked anew, rather than where what it told last tells
    /// nothing of the line.
    pub anew: bool,
    /// Whether what it tells is all that the ask takes, none of what the
    /// look finds.
    pub alone: bool,
    /// Writes the key.
    pub ask: Box<dyn Fn() + Send>,
}

/// What a shell told.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Told {
    pub(super) token: String,
    /// The line's text before the cursor, whose last word they complete.
    pub(super) line: String,
    /// That word, as it was typed.
    word: String,
    /// Whether they are all there are.
    all: bool,
    names: Vec<Name>,
}

/// A name that completes a word, as a shell told it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Name {
    /// The call that added it, by its number, whether it keeps its order,
    /// and its place in it.
    call: u32,
    ordered: bool,
    kind: Kind,
    /// Whether the word ends with it, so that a space may follow.
    ends: bool,
    /// The word as it is typed, whole, and how much of it comes before the
    /// name, in bytes.
    word: String,
    lead: usize,
    name: String,
    description: Option<String>,
}

/// What a name is, as the shell tells it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Kind {
    Folder,
    File,
    #[default]
    Word,
}

/// What a shell's answer tells of a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Tells {
    /// These names; empty of a word that is whole.
    Names(Found),
    /// That nothing completes it.
    Nothing,
    /// Nothing, as it is of another word.
    Another,
}

impl Told {
    /// Reads what a shell wrote, as its integration's file of the
    /// completions tells it; none of anything else, nor of one cut short.
    pub(super) fn read(bytes: &[u8]) -> Option<Self> {
        let mut fields = bytes.strip_suffix(b"\0")?.split(|&byte| byte == 0);
        let mut text = || Some(str::from_utf8(fields.next()?));
        let (token, line, word) = (text()?.ok()?, text()?.ok()?, text()?.ok()?);
        let mut told = Self {
            token: token.to_owned(),
            line: line.to_owned(),
            word: word.to_owned(),
            all: text()?.ok()? == "1",
            names: Vec::new(),
        };
        loop {
            // An empty field, where the next one's call would be, ends them.
            let call = text()?.ok()?;
            if call.is_empty() {
                return Some(told);
            }
            let (ordered, kind, ends) = (text()?, text()?, text()?);
            let (lead, rest, name, display) = (text()?, text()?, text()?, text()?);
            // A name that is no text cannot be typed.
            let (Ok(lead), Ok(rest), Ok(name)) = (lead, rest, name) else {
                continue;
            };
            let word = [lead, rest].concat();
            if word.chars().any(|c| c.is_control() || is_hidden(c)) {
                continue;
            }
            told.names.push(Name {
                call: call.parse().ok()?,
                ordered: ordered == Ok("1"),
                kind: match kind {
                    Ok("d") => Kind::Folder,
                    Ok("f") => Kind::File,
                    _ => Kind::Word,
                },
                ends: ends == Ok("1"),
                word,
                lead: lead.len(),
                description: display.ok().and_then(|shown| description(name, shown)),
                name: name.to_owned(),
            });
        }
    }

    /// Whether the shell was ahead of `line`, of keys that its terminal has
    /// not shown yet.
    pub(super) fn is_ahead_of(&self, line: &str) -> bool {
        self.line.len() > line.len() && self.line.starts_with(line)
    }

    /// What it tells of the line of `place`, `limit` names at most, whose
    /// word is a command's name or not: of the line that it was asked for,
    /// or of one that goes on in the same word.
    pub(super) fn found(&self, place: &Place, command: bool, limit: usize) -> Tells {
        let typed = self
            .line
            .strip_suffix(self.word.as_str())
            .and_then(|before| place.line.strip_prefix(before));
        let Some((typed, more)) =
            typed.and_then(|typed| Some((typed, typed.strip_prefix(self.word.as_str())?)))
        else {
            return Tells::Another;
        };
        let narrowed = !more.is_empty();
        if narrowed && !self.all {
            return Tells::Another;
        }
        let mut names: Vec<(&Name, usize, String)> = self
            .names
            .iter()
            .filter(|name| !narrowed || goes_on(&name.word, typed))
            .filter_map(|name| {
                let (erase, insert) = completed(&name.word, typed)?;
                Some((name, erase, insert))
            })
            .collect();
        // One that is whole already, of a word that goes on after it, as a
        // folder that was typed: what comes next is of another ask.
        let whole = |(name, erase, insert): &(&Name, usize, String)| {
            (*erase == 0 && insert.is_empty()).then_some(name.ends)
        };
        names.retain(|name| whole(name) != Some(false));
        if names.is_empty() {
            return if narrowed {
                Tells::Another
            } else {
                Tells::Nothing
            };
        }
        let ends = names.iter().all(|name| whole(name).is_some());
        if ends {
            names.clear();
        }
        // The calls in their order, which is the shell's own of what matters
        // most, each of its names in theirs, unless it keeps its own: the
        // one that is whole first, then those that go on as typed.
        names.sort_by_cached_key(|entry| {
            let (name, erase, _) = entry;
            let of_name = (!name.ordered).then(|| (*erase, name.name.to_lowercase(), &name.name));
            (whole(entry).is_none(), name.call, of_name)
        });
        let mut found: Vec<Completion> = Vec::new();
        let mut complete = self.all;
        let lead = names.first().map_or(0, |(name, _, _)| {
            let lead = &name.word[..name.lead];
            if typed.starts_with(lead) {
                name.lead
            } else {
                0
            }
        });
        let mut kept = std::collections::HashMap::new();
        for (name, erase, insert) in names {
            // Two calls may add one word, of which one alone tells what it
            // is.
            if let Some(&at) = kept.get(name.word.as_str()) {
                let kept: &mut Completion = &mut found[at];
                if kept.description.is_none() {
                    kept.description.clone_from(&name.description);
                }
                continue;
            }
            if found.len() >= limit {
                complete = false;
                break;
            }
            kept.insert(name.word.as_str(), found.len());
            found.push(Completion {
                kind: match name.kind {
                    Kind::Folder => CompletionKind::Folder,
                    Kind::File => CompletionKind::File,
                    Kind::Word if name.name.starts_with('-') => CompletionKind::Option,
                    Kind::Word if command => CompletionKind::Command,
                    Kind::Word => CompletionKind::Argument,
                },
                name: shown(&name.name),
                erase,
                insert,
                goes_on: !name.ends,
                description: name.description.clone(),
            });
        }
        let start = place.line.len() - typed.len() + lead;
        let (before, name) = place.line.split_at(start);
        Tells::Names(Found {
            command,
            start: before.chars().count(),
            cell: place.cursor.map(|cursor| cursor.start_of(name)),
            line: place.line.clone(),
            completions: found,
            complete,
            pending: false,
        })
    }
}

/// Whether `word` goes on from `typed`, whatever the case of its small
/// letters.
fn goes_on(word: &str, typed: &str) -> bool {
    let mut of_word = word.chars();
    typed.chars().all(|typed| {
        of_word.next().is_some_and(|c| {
            c == typed || typed.is_lowercase() && c.to_lowercase().eq(std::iter::once(typed))
        })
    })
}

/// What completes `typed` into `word`: the characters to erase at the
/// line's end, and the text to type after; none of one whose erased part
/// holds more than ASCII, of which a shell may erase otherwise than a
/// character a time.
fn completed(word: &str, typed: &str) -> Option<(usize, String)> {
    let same: usize = word
        .chars()
        .zip(typed.chars())
        .take_while(|(word, typed)| word == typed)
        .map(|(word, _)| word.len_utf8())
        .sum();
    let erased = &typed[same..];
    erased
        .is_ascii()
        .then(|| (erased.len(), word[same..].to_owned()))
}

/// What a shell shows of `name`, `display`, past its name, as `--all  -- do
/// not ignore entries starting with .`, or past the names of one option,
/// `--all  -a  -- `; none of no more than the name.
fn description(name: &str, display: &str) -> Option<String> {
    let ends = |rest: &&str| rest.is_empty() || rest.starts_with(char::is_whitespace);
    let display = display.trim();
    let rest = match display.strip_prefix(name).filter(ends) {
        Some(rest) => {
            let rest = rest.trim_start();
            rest.strip_prefix("--").filter(ends).unwrap_or(rest)
        }
        None => display
            .split_once(" -- ")
            .filter(|(names, _)| names.split_whitespace().any(|one| one == name))
            .map_or(display, |(_, rest)| rest),
    };
    let cut: String = rest.trim().chars().take(MOST_DESCRIPTION).collect();
    (!cut.is_empty()).then(|| shown(&cut))
}

#[cfg(unix)]
pub(super) use socket::Socket;

/// The socket that the shells tell by.
#[cfg(unix)]
mod socket {
    use std::io::Read as _;
    use std::os::unix::ffi::OsStrExt as _;
    use std::os::unix::fs::DirBuilderExt as _;
    use std::os::unix::net::{UnixListener, UnixStream};
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::time::{Duration, Instant};

    use super::{Path, PathBuf, Told};

    /// The most bytes of a socket's path, its last NUL's too, as macOS has
    /// it, whose are fewer than Linux's.
    const MOST_PATH: usize = 104;

    /// The most bytes of an answer that are read, and for how long.
    const MOST_BYTES: usize = 8 * 1024 * 1024;
    const LONGEST: Duration = Duration::from_secs(2);

    /// A socket in a folder of its own, which the first ask makes, and which
    /// goes with it.
    #[derive(Debug)]
    pub(in super::super) struct Socket {
        folder: PathBuf,
        path: PathBuf,
        /// Whether the thread that listens ends, once one was started.
        ended: Option<Arc<AtomicBool>>,
    }

    impl Socket {
        /// The socket of `folder`, which nothing is made of yet; none of a
        /// path too long for one.
        pub(in super::super) fn of(folder: PathBuf) -> Option<Self> {
            let path = folder.join("zsh");
            (path.is_absolute() && path.as_os_str().as_bytes().len() < MOST_PATH).then_some(Self {
                folder,
                path,
                ended: None,
            })
        }

        /// Its path, which the shells take.
        pub(in super::super) fn path(&self) -> &Path {
            &self.path
        }

        /// Listens at its path, unless it does, on a thread that waits
        /// there at rest and gives `told` what the shells tell; whether it
        /// does. A folder that the system took away, as it does of its
        /// temporary ones that are of no use for days, is made again.
        pub(in super::super) fn listen(&mut self, told: impl Fn(Told) + Send + 'static) -> bool {
            if self.ended.is_some() && self.path.symlink_metadata().is_ok() {
                return true;
            }
            self.end();
            // One that is there is not of this account's making.
            let made = std::fs::DirBuilder::new().mode(0o700).create(&self.folder);
            if made.is_err() {
                return false;
            }
            let Ok(listener) = UnixListener::bind(&self.path) else {
                let _ = std::fs::remove_dir(&self.folder);
                return false;
            };
            let ended = Arc::new(AtomicBool::new(false));
            let ends = Arc::clone(&ended);
            let started = std::thread::Builder::new()
                .name("lokyr-shell-completions".to_owned())
                .spawn(move || {
                    for stream in listener.incoming() {
                        if ends.load(Ordering::Acquire) {
                            return;
                        }
                        match stream {
                            Ok(stream) => {
                                if let Some(answer) = read(stream) {
                                    told(answer);
                                }
                            }
                            // As of no descriptor left: a moment later.
                            Err(_) => std::thread::sleep(Duration::from_millis(100)),
                        }
                    }
                });
            self.ended = Some(ended);
            started.is_ok()
        }

        /// Ends the thread, and takes the socket and its folder away.
        fn end(&mut self) {
            if let Some(ended) = self.ended.take() {
                ended.store(true, Ordering::Release);
                let _ = UnixStream::connect(&self.path);
                // The dump of the functions that a shell of no completion
                // system of its own leaves there goes with it.
                let _ = std::fs::remove_dir_all(&self.folder);
            }
        }
    }

    impl Drop for Socket {
        fn drop(&mut self) {
            self.end();
        }
    }

    /// Reads an answer from `stream`, whole, within its bounds.
    fn read(mut stream: UnixStream) -> Option<Told> {
        let until = Instant::now() + LONGEST;
        let mut bytes = Vec::new();
        let mut part = vec![0; 64 * 1024];
        loop {
            let left = until.checked_duration_since(Instant::now())?;
            // macOS takes no time for a socket whose other end has gone,
            // whose reads wait for nothing.
            let _ = stream.set_read_timeout(Some(left.max(Duration::from_millis(1))));
            match stream.read(&mut part) {
                Ok(0) => return Told::read(&bytes),
                Ok(read) => bytes.extend_from_slice(&part[..read]),
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
                Err(_) => return None,
            }
            if bytes.len() > MOST_BYTES {
                return None;
            }
        }
    }
}
