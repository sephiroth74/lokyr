//! What may complete the word at a pane's cursor, as its shell edits a
//! line: the files and folders that its path starts the name of, folders
//! alone after `cd`, and the programs of the shell's `PATH` and its own
//! commands for a command's name; each with what is typed to complete the
//! word, quoted as the shell reads it. Where the shell is asked too, what
//! it completes the word with itself comes in their place, as [`Shell`]
//! asks for it.
//!
//! [`Completions`] looks at the disks on a thread of its own, which starts
//! at the first ask and waits for the next at rest, within a time and a
//! count of entries, and leaves alone a folder of a volume that may not
//! answer, as a network's.

use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, Instant, SystemTime};

use lokyr_plugin_sdk::host::{Completion, CompletionKind, MOST_COMPLETIONS};
use lokyr_plugin_sdk::text::is_hidden;
use lokyr_pty::Volumes;
use lokyr_vt_core::unicode::Widths;

use crate::asked::{Answer, asked};

mod shell;
mod word;

#[cfg(test)]
mod tests;

pub use shell::{KEY, Shell};
use shell::{Tells, Told};
use word::{End, Typed, Word};

/// The most entries of a folder that a look reads.
const MOST_ENTRIES: usize = 10_000;

/// The most folders of a `PATH` that a look goes through.
const MOST_FOLDERS: usize = 128;

/// How long a look takes at most, past which it gives what it found.
const LONGEST: Duration = Duration::from_millis(200);

/// How long ago a folder of the `PATH` changed at least for its time to tell
/// whether it changed again: a file system's times may be some milliseconds
/// apart, or seconds.
const SETTLED: Duration = Duration::from_secs(3);

/// Where a shell edits a line, for a look at what may complete it: of this
/// machine alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The line's text before the cursor.
    pub line: String,
    /// The folder that the shell told it is in, by the path that it took
    /// there.
    pub told: Option<PathBuf>,
    /// The folder that the system tells it is in, which holds where the two
    /// are not one.
    pub folder: Option<PathBuf>,
    /// The folders of the shell's programs, parted by colons.
    pub path: Option<String>,
    /// The shell's name, as `zsh`, if it is known.
    pub shell: Option<String>,
    /// The line's cursor in its terminal.
    pub cursor: Option<Cursor>,
    /// Whether its shell tells what completes the word, as a [`Shell`] asks
    /// it, and is at its prompt now.
    pub completes: bool,
}

/// A line's cursor in its terminal's cells.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cursor {
    /// Its cell, by its column and its row's number.
    pub cell: (u16, i64),
    /// The columns of the terminal, at whose end a line goes on to the row
    /// below.
    pub columns: u16,
    /// How the terminal counts the cells of text.
    pub widths: Widths,
}

impl Cursor {
    /// The cell where `text`, which ends at the cursor, starts.
    fn start_of(&self, text: &str) -> (u16, i64) {
        let cells: i64 = text
            .chars()
            .map(|c| i64::from(self.widths.char_width(c)))
            .sum();
        let columns = i64::from(self.columns.max(1));
        let at = i64::from(self.cell.0) - cells;
        let column = u16::try_from(at.rem_euclid(columns)).unwrap_or(0);
        (column, self.cell.1 + at.div_euclid(columns))
    }
}

/// What may complete a word.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// The line's text before the cursor, whose last word they complete.
    pub line: String,
    /// Whether the word stands for a command's name.
    pub command: bool,
    /// How many characters of the line come before the name that they
    /// complete.
    pub start: usize,
    /// The cell where that name starts.
    pub cell: Option<(u16, i64)>,
    /// The completions: in their names' order, or in the shell's of its own.
    pub completions: Vec<Completion>,
    /// Whether they are all there are.
    pub complete: bool,
    /// Whether the shell has still to tell its own, which come in their
    /// place.
    pub pending: bool,
}

/// What an ask waits for: dropped, the ask is taken back.
pub type Asked = crate::asked::Asked<Found>;

/// What wakes the main thread, once an answer waits for it.
type Wake = Arc<dyn Fn() + Send + Sync>;

/// What the thread takes.
enum Job {
    /// An ask.
    Ask(Ask),
    /// What a shell told.
    #[cfg_attr(not(unix), expect(dead_code))]
    Told(Told),
}

/// An ask, and what answers it.
struct Ask {
    place: Option<Place>,
    limit: usize,
    /// The shell to ask too, if one is.
    shell: Option<Shell>,
    answer: Answer<Found>,
}

/// The looks at what may complete a word, on a thread of their own, as the
/// module tells.
#[derive(Default)]
pub struct Completions {
    wake: Option<Wake>,
    /// What sends the thread its jobs, once it started.
    jobs: Mutex<Option<mpsc::Sender<Job>>>,
    /// The socket that the shells tell theirs by, if they have one.
    #[cfg(unix)]
    socket: Mutex<Option<shell::Socket>>,
}

impl std::fmt::Debug for Completions {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Completions").finish_non_exhaustive()
    }
}

impl Completions {
    /// Gives it what wakes the main thread, as an answer waits for it:
    /// before the first ask, which starts its thread.
    pub fn set_wake(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        self.wake = Some(Arc::new(wake));
    }

    /// Has the shells tell what they complete a word with by a socket in
    /// `folder`, which is there from the first ask of one, and gives its
    /// path, for their environment: none of a system that has none, or of a
    /// path too long for one.
    pub fn set_shells(&mut self, folder: PathBuf) -> Option<PathBuf> {
        #[cfg(unix)]
        {
            let socket = shell::Socket::of(folder)?;
            let path = socket.path().to_owned();
            self.socket = Mutex::new(Some(socket));
            Some(path)
        }
        #[cfg(not(unix))]
        {
            let _ = folder;
            None
        }
    }

    /// Takes the shells' socket away, as the app quits: none is asked from
    /// then on.
    pub fn end_shells(&self) {
        #[cfg(unix)]
        self.socket
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
    }

    /// Looks for what may complete the last word of the line of `place`,
    /// `limit` at most, [`MOST_COMPLETIONS`] at most, and wakes the main
    /// thread once it is found: nothing of no place. With `shell`, the pane's
    /// own shell is asked too, and what it tells is given in place of what
    /// the look finds: that comes first where the shell takes longer than a
    /// moment, as [`Found::pending`] tells, and alone where it tells nothing.
    pub fn ask(&self, place: Option<Place>, limit: usize, shell: Option<Shell>) -> Asked {
        let (asked, answer) = asked();
        let mut jobs = self.jobs.lock().unwrap_or_else(PoisonError::into_inner);
        let sender = jobs.get_or_insert_with(|| {
            let (sender, receiver) = mpsc::channel();
            let wake = self.wake.clone();
            let _ = std::thread::Builder::new()
                .name("lokyr-completions".to_owned())
                .spawn(move || Server::new(wake).serve(&receiver));
            sender
        });
        let shell = shell.filter(|_| place.is_some() && self.listens(sender));
        // A thread that did not start, or that broke, drops the answer, of
        // which the ask finds nothing.
        let _ = sender.send(Job::Ask(Ask {
            place,
            limit: limit.min(MOST_COMPLETIONS),
            shell,
            answer,
        }));
        asked
    }

    /// Whether the shells' socket listens, for `jobs` to take what they
    /// tell.
    fn listens(&self, jobs: &mpsc::Sender<Job>) -> bool {
        #[cfg(unix)]
        {
            let jobs = jobs.clone();
            self.socket
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_mut()
                .is_some_and(|socket| {
                    socket.listen(move |told| {
                        let _ = jobs.send(Job::Told(told));
                    })
                })
        }
        #[cfg(not(unix))]
        {
            let _ = jobs;
            false
        }
    }
}

/// How long a shell may take before what the look found shows in the place
/// of what it will tell.
const PATIENCE: Duration = Duration::from_millis(300);

/// How long a shell is waited for: past the time that its copy gives itself.
const LATEST: Duration = Duration::from_millis(5500);

/// How many times a shell is asked for an answer: again where what it told
/// is of another line, as of one typed on since.
const MOST_ASKS: usize = 2;

/// An ask that waits for its shell.
struct Waiting {
    place: Place,
    command: bool,
    limit: usize,
    shell: Shell,
    /// How many times the shell was asked for it.
    asks: usize,
    /// What the look found.
    own: Found,
    /// Whether that was given.
    given: bool,
    answer: Answer<Found>,
}

/// A shell that was asked, and has not told yet.
struct Under {
    token: String,
    /// The line that it was asked for.
    line: String,
    since: Instant,
}

/// The thread's state between its jobs.
struct Server {
    wake: Option<Wake>,
    home: Option<PathBuf>,
    programs: Programs,
    waiting: Vec<Waiting>,
    under: Vec<Under>,
    /// What a shell told last, for the words typed on.
    told: Option<Told>,
}

impl Server {
    fn new(wake: Option<Wake>) -> Self {
        Self {
            wake,
            home: std::env::home_dir(),
            programs: Programs::default(),
            waiting: Vec::new(),
            under: Vec::new(),
            told: None,
        }
    }

    /// Takes the jobs that come through `jobs`, in their order, until the
    /// completions go: at rest, it waits for the next, and while a shell was
    /// asked, for its answer no longer than it may take.
    fn serve(mut self, jobs: &mpsc::Receiver<Job>) {
        loop {
            let job = match self.settle(Instant::now()) {
                None => jobs
                    .recv()
                    .map_err(|_| mpsc::RecvTimeoutError::Disconnected),
                Some(at) => jobs.recv_timeout(at.saturating_duration_since(Instant::now())),
            };
            match job {
                Ok(Job::Ask(ask)) => self.ask(ask),
                Ok(Job::Told(told)) => self.tell(told),
                Err(mpsc::RecvTimeoutError::Timeout) => {}
                Err(mpsc::RecvTimeoutError::Disconnected) => return,
            }
        }
    }

    /// Answers `ask`, or has it wait for the shell that it asks.
    fn ask(&mut self, ask: Ask) {
        let Ask {
            place,
            limit,
            shell,
            answer,
        } = ask;
        if answer.is_cancelled() {
            return;
        }
        let Some(place) = place else {
            let nothing = Found {
                complete: true,
                ..Found::default()
            };
            self.give(&answer, nothing);
            return;
        };
        // Every command there is completes a line of nothing.
        let empty = place.line.trim().is_empty();
        if empty && shell.as_ref().is_some_and(|shell| shell.alone) {
            let nothing = Found {
                line: place.line,
                command: true,
                complete: true,
                ..Found::default()
            };
            self.give(&answer, nothing);
            return;
        }
        let Some(shell) = shell.filter(|_| !empty) else {
            let found = self.look(place, limit, &answer);
            self.give(&answer, found);
            return;
        };
        let home = self.home.as_deref().and_then(Path::to_str);
        let command = word::at_end(&place.line, home).command;
        let mut asks = 0;
        if shell.anew {
            self.send(&shell, &place.line);
            asks += 1;
        } else {
            let told = self.told.as_ref().filter(|told| told.token == shell.token);
            match told.map(|told| told.found(&place, command, limit)) {
                Some(Tells::Names(found)) => {
                    self.give(&answer, found);
                    return;
                }
                // It may be told still, of a line that this one goes on from.
                Some(Tells::Nothing | Tells::Another) | None => {
                    let waits = self.under.iter().any(|under| {
                        under.token == shell.token && place.line.starts_with(&under.line)
                    });
                    if !waits {
                        self.send(&shell, &place.line);
                        asks += 1;
                    }
                }
            }
        }
        // While the shell looks, but for what it alone tells.
        let own = if shell.alone {
            Found {
                line: place.line.clone(),
                command,
                complete: true,
                ..Found::default()
            }
        } else {
            self.look(place.clone(), limit, &answer)
        };
        self.waiting.push(Waiting {
            place,
            command,
            limit,
            shell,
            asks,
            own,
            given: false,
            answer,
        });
    }

    /// Asks `shell` for what completes the last word of `line`, in place of
    /// what it told before, which may be of another folder.
    fn send(&mut self, shell: &Shell, line: &str) {
        self.told.take_if(|told| told.token == shell.token);
        self.under.retain(|under| under.token != shell.token);
        self.under.push(Under {
            token: shell.token.clone(),
            line: line.to_owned(),
            since: Instant::now(),
        });
        (shell.ask)();
    }

    /// Takes what a shell told, of one that was asked alone, for those that
    /// wait for it.
    fn tell(&mut self, told: Told) {
        let Some(at) = self
            .under
            .iter()
            .position(|under| under.token == told.token)
        else {
            return;
        };
        let under = self.under.remove(at);
        let mut ahead = false;
        for mut waiting in std::mem::take(&mut self.waiting) {
            if waiting.answer.is_cancelled() {
                continue;
            }
            if waiting.shell.token != told.token {
                self.waiting.push(waiting);
                continue;
            }
            let found = match told.found(&waiting.place, waiting.command, waiting.limit) {
                Tells::Names(found) => found,
                Tells::Nothing => waiting.own,
                // The keys that the shell took are on their way to the
                // terminal, whose line is asked for then.
                Tells::Another if told.is_ahead_of(&waiting.place.line) => {
                    ahead = true;
                    self.waiting.push(waiting);
                    continue;
                }
                Tells::Another if waiting.asks < MOST_ASKS => {
                    self.send(&waiting.shell, &waiting.place.line);
                    waiting.asks += 1;
                    self.waiting.push(waiting);
                    continue;
                }
                Tells::Another => waiting.own,
            };
            self.give(&waiting.answer, found);
        }
        if ahead {
            self.under.push(under);
        }
        self.told = Some(told);
    }

    /// Gives those that wait for a shell that takes its time what the look
    /// found, and lets go of those that nobody waits for, or whose shell
    /// tells nothing any more; when it is to look again, if it is.
    fn settle(&mut self, now: Instant) -> Option<Instant> {
        self.under
            .retain(|under| now.saturating_duration_since(under.since) < LATEST);
        let mut next: Option<Instant> = None;
        for mut waiting in std::mem::take(&mut self.waiting) {
            if waiting.answer.is_cancelled() {
                continue;
            }
            let under = self
                .under
                .iter()
                .find(|under| under.token == waiting.shell.token);
            let Some(since) = under.map(|under| under.since) else {
                self.give(&waiting.answer, waiting.own);
                continue;
            };
            let mut at = since + LATEST;
            if !waiting.given && !waiting.own.completions.is_empty() {
                if since + PATIENCE <= now {
                    waiting.given = true;
                    let own = Found {
                        pending: true,
                        ..waiting.own.clone()
                    };
                    self.give(&waiting.answer, own);
                } else {
                    at = since + PATIENCE;
                }
            }
            next = Some(next.map_or(at, |next| next.min(at)));
            self.waiting.push(waiting);
        }
        next
    }

    /// Looks for what may complete the last word of the line of `place`, for
    /// `answer`.
    fn look(&mut self, place: Place, limit: usize, answer: &Answer<Found>) -> Found {
        let mut look = Look {
            volumes: Volumes::now(),
            home: self.home.as_deref(),
            limit,
            entries: MOST_ENTRIES,
            until: Instant::now() + LONGEST,
            cancelled: &|| answer.is_cancelled(),
            complete: true,
        };
        look.at(place, &mut self.programs)
    }

    /// Gives `answer` what was `found`, and wakes the main thread for it.
    fn give(&self, answer: &Answer<Found>, found: Found) {
        if answer.give(found)
            && let Some(wake) = &self.wake
        {
            wake();
        }
    }
}

/// A look at the disks, and its bounds.
struct Look<'a> {
    volumes: Volumes,
    home: Option<&'a Path>,
    /// The most completions that it gives.
    limit: usize,
    /// The most entries of a folder that it reads.
    entries: usize,
    /// When it ends, of what it found.
    until: Instant,
    /// Whether nobody waits for it any more.
    cancelled: &'a dyn Fn() -> bool,
    /// Whether it went through all that there is.
    complete: bool,
}

/// What a name is taken for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Takes {
    /// Any file or folder.
    Anything,
    /// A folder.
    Folders,
    /// A folder, or a file that runs.
    Programs,
}

impl Look<'_> {
    /// What may complete the last word of the line of `place`.
    fn at(&mut self, place: Place, programs: &mut Programs) -> Found {
        let home = self.home.and_then(Path::to_str);
        let Word {
            command,
            folders,
            text,
        } = word::at_end(&place.line, home);
        let mut completions = Vec::new();
        let mut start = place.line.len();
        if let Some(text) = &text {
            for typed in text.paths() {
                start = typed.starts_at().unwrap_or(place.line.len());
                if typed.is_option() {
                    continue;
                }
                completions = if command && typed.folder().is_empty() {
                    self.commands(&place, &typed, programs)
                } else {
                    let takes = match (command, folders) {
                        (true, _) => Takes::Programs,
                        (false, true) => Takes::Folders,
                        (false, false) => Takes::Anything,
                    };
                    self.files(&place, &typed, takes)
                };
                if !completions.is_empty() {
                    break;
                }
            }
        }
        let (before, name) = place.line.split_at(start);
        Found {
            command,
            start: before.chars().count(),
            cell: place.cursor.map(|cursor| cursor.start_of(name)),
            line: place.line,
            completions,
            complete: self.complete,
            pending: false,
        }
    }

    /// Whether the look goes on: not past its time, nor once nobody waits
    /// for it.
    fn goes_on(&mut self) -> bool {
        let goes_on = Instant::now() < self.until && !(self.cancelled)();
        self.complete &= goes_on;
        goes_on
    }

    /// The completions of `names`, which `typed` starts, at most as many as
    /// the look gives, each of what `kind` takes it for, in their order:
    /// those that start as it was typed before those of another case.
    fn chosen(
        &mut self,
        line: &str,
        typed: &Typed<'_>,
        mut names: Vec<&str>,
        mut kind: impl FnMut(&mut Self, &str) -> Option<CompletionKind>,
    ) -> Vec<Completion> {
        let start = typed.name();
        names.sort_by_cached_key(|name| {
            let other_case = !name.starts_with(&start);
            (other_case, name.to_lowercase(), (*name).to_owned())
        });
        names.dedup();
        let mut found = Vec::new();
        for (at, name) in names.into_iter().enumerate() {
            if at % 64 == 0 && !self.goes_on() {
                break;
            }
            let Some(kind) = kind(self, name) else {
                continue;
            };
            let end = match kind {
                CompletionKind::Folder => End::Folder,
                _ => End::Name,
            };
            let Some((erase, insert)) = typed.completed(line, name, end) else {
                continue;
            };
            if erase == 0 && insert.is_empty() {
                continue;
            }
            if found.len() >= self.limit {
                self.complete = false;
                break;
            }
            found.push(Completion {
                kind,
                name: shown(name),
                erase,
                insert,
                goes_on: kind == CompletionKind::Folder,
                description: None,
            });
        }
        found
    }

    /// The entries of the folder of `typed` that it starts the names of.
    fn files(&mut self, place: &Place, typed: &Typed<'_>, takes: Takes) -> Vec<Completion> {
        let Some(folder) = self.folder(place, &typed.folder(), takes == Takes::Folders) else {
            return Vec::new();
        };
        let Ok(entries) = fs::read_dir(&folder) else {
            return Vec::new();
        };
        let start = typed.name();
        let hidden = start.starts_with('.');
        let mut kinds: Vec<(String, Option<fs::FileType>)> = Vec::new();
        for (at, entry) in entries.enumerate() {
            if at >= self.entries {
                self.complete = false;
                break;
            }
            if at % 256 == 0 && !self.goes_on() {
                break;
            }
            let Ok(entry) = entry else {
                continue;
            };
            // A name that is no text cannot be typed.
            let Ok(name) = entry.file_name().into_string() else {
                continue;
            };
            if hidden == name.starts_with('.')
                && typed.completed(&place.line, &name, End::Name).is_some()
            {
                kinds.push((name, entry.file_type().ok()));
            }
        }
        kinds.sort_by(|one, other| one.0.cmp(&other.0));
        let names = kinds.iter().map(|(name, _)| name.as_str()).collect();
        self.chosen(&place.line, typed, names, |look, name| {
            let at = kinds
                .binary_search_by(|(kept, _)| kept.as_str().cmp(name))
                .ok()?;
            look.kind(&folder, name, kinds[at].1?, takes)
        })
    }

    /// What the entry `name` of `folder` is, of its `kind` as the folder
    /// tells it, if it is one that `takes`: a link is what it leads to, and
    /// one to a volume that may not answer what a command takes, unlooked
    /// at.
    fn kind(
        &self,
        folder: &Path,
        name: &str,
        kind: fs::FileType,
        takes: Takes,
    ) -> Option<CompletionKind> {
        let mut path = folder.join(name);
        let mut is_folder = kind.is_dir();
        if kind.is_symlink() {
            match self.volumes.reached(&path) {
                Some(there) => {
                    is_folder = there.is_dir();
                    path = there;
                }
                None if takes == Takes::Folders => is_folder = true,
                None => return Some(CompletionKind::File),
            }
        }
        match takes {
            _ if is_folder => Some(CompletionKind::Folder),
            Takes::Anything => Some(CompletionKind::File),
            Takes::Folders => None,
            Takes::Programs => runs(&path).then_some(CompletionKind::File),
        }
    }

    /// The folder that `typed`, the folders of a path as typed, names from
    /// the shell's, of no volume that may not answer. `cd` takes `..` for
    /// the folder that the path taken there names, whatever links it goes
    /// through, and other commands for the one that holds the folder.
    fn folder(&self, place: &Place, typed: &str, by_path: bool) -> Option<PathBuf> {
        let typed = Path::new(typed);
        let mut path = PathBuf::new();
        if typed.is_relative() {
            path = self.shell_folder(place)?;
        }
        path.push(typed);
        if by_path {
            let mut taken = PathBuf::new();
            for part in path.components() {
                match part {
                    Component::ParentDir => {
                        taken.pop();
                    }
                    Component::CurDir => {}
                    part => taken.push(part),
                }
            }
            path = taken;
        }
        self.volumes.reached(&path)
    }

    /// The folder that the shell of `place` is in, by the path that it told
    /// where that leads to the one that the system tells.
    fn shell_folder(&self, place: &Place) -> Option<PathBuf> {
        let told = place.told.as_deref().filter(|told| told.is_absolute());
        let Some(folder) = place.folder.as_deref() else {
            return told.map(Path::to_owned);
        };
        let is_it = told
            .and_then(|told| self.volumes.reached(told))
            .is_some_and(|told| self.volumes.reached(folder).as_ref() == Some(&told));
        told.filter(|_| is_it).or(Some(folder)).map(Path::to_owned)
    }

    /// The commands whose name `typed` starts: the programs of the shell's
    /// `PATH`, and the shell's own; none of no letter typed, as they are
    /// thousands.
    fn commands(
        &mut self,
        place: &Place,
        typed: &Typed<'_>,
        programs: &mut Programs,
    ) -> Vec<Completion> {
        if typed.name().is_empty() {
            return Vec::new();
        }
        let path = place.path.as_deref().unwrap_or_default();
        let folders: Vec<PathBuf> = path
            .split(':')
            .filter(|folder| folder.starts_with('/'))
            .take(MOST_FOLDERS)
            .filter_map(|folder| self.volumes.reached(Path::new(folder)))
            .collect();
        programs.read(&folders, self);
        let own = own_commands(place.shell.as_deref());
        let starts = |name: &&str| typed.completed(&place.line, name, End::Name).is_some();
        let names = programs.names().chain(own.clone()).filter(starts).collect();
        self.chosen(&place.line, typed, names, |_, name| {
            let is_own = own.clone().any(|own| own == name);
            let runs = || folders.iter().any(|folder| runs(&folder.join(name)));
            (is_own || runs()).then_some(CompletionKind::Command)
        })
    }
}

/// `name` as it is shown: a control character, or one that hides, by its
/// code.
fn shown(name: &str) -> String {
    let mut shown = String::with_capacity(name.len());
    for c in name.chars() {
        if c.is_control() || is_hidden(c) {
            shown.extend(c.escape_default());
        } else {
            shown.push(c);
        }
    }
    shown
}

/// Whether the file at `path`, or that it links to, is one that runs.
fn runs(path: &Path) -> bool {
    #[cfg(unix)]
    let is_let = |metadata: &fs::Metadata| {
        use std::os::unix::fs::PermissionsExt;
        metadata.permissions().mode() & 0o111 != 0
    };
    #[cfg(not(unix))]
    let is_let = |_: &fs::Metadata| true;
    fs::metadata(path).is_ok_and(|metadata| metadata.is_file() && is_let(&metadata))
}

/// The names of the entries of a `PATH`'s folders, each folder read again
/// only where it changed, or had just changed as it was read.
#[derive(Debug, Default)]
struct Programs {
    folders: Vec<(PathBuf, Option<SystemTime>, Vec<String>)>,
}

impl Programs {
    /// Reads those of `folders` that changed since they were read, within
    /// the bounds of `look`, and lets go of the others.
    fn read(&mut self, folders: &[PathBuf], look: &mut Look<'_>) {
        self.folders
            .retain(|(folder, _, _)| folders.contains(folder));
        for folder in folders {
            if !look.goes_on() {
                return;
            }
            let changed = fs::metadata(folder)
                .and_then(|metadata| metadata.modified())
                .ok()
                .filter(|changed| changed.elapsed().is_ok_and(|since| since > SETTLED));
            let held = self.folders.iter().position(|(held, _, _)| held == folder);
            if let Some(at) = held {
                if changed.is_some() && self.folders[at].1 == changed {
                    continue;
                }
                self.folders.remove(at);
            }
            let Ok(entries) = fs::read_dir(folder) else {
                continue;
            };
            let names = entries
                .take(look.entries)
                .flatten()
                .filter_map(|entry| entry.file_name().into_string().ok())
                .collect();
            self.folders.push((folder.clone(), changed, names));
        }
    }

    /// The names of the entries of the folders read last.
    fn names(&self) -> impl Iterator<Item = &str> {
        self.folders
            .iter()
            .flat_map(|(_, _, names)| names.iter().map(String::as_str))
    }
}

/// The commands of the shell of `name`, no program of its `PATH`: those of
/// zsh and bash both where it is not known.
fn own_commands<'a>(name: Option<&str>) -> impl Iterator<Item = &'a str> + Clone + use<'a> {
    const BOTH: [&str; 33] = [
        "alias", "bg", "break", "cd", "command", "continue", "declare", "dirs", "disown", "echo",
        "eval", "exec", "exit", "export", "false", "fc", "fg", "hash", "history", "jobs", "kill",
        "local", "popd", "printf", "pushd", "pwd", "read", "readonly", "return", "set", "shift",
        "source", "suspend",
    ];
    const BOTH_TOO: [&str; 13] = [
        "test", "times", "trap", "true", "type", "typeset", "ulimit", "umask", "unalias", "unset",
        "wait", "logout", "builtin",
    ];
    const ZSH: [&str; 10] = [
        "autoload", "bindkey", "compdef", "rehash", "setopt", "unsetopt", "vared", "whence",
        "where", "which",
    ];
    const BASH: [&str; 6] = ["bind", "complete", "compgen", "enable", "help", "shopt"];
    let (zsh, bash): (&[&str], &[&str]) = match name {
        Some("zsh") => (&ZSH, &[]),
        Some("bash") => (&[], &BASH),
        _ => (&[], &[]),
    };
    BOTH.iter().chain(&BOTH_TOO).chain(zsh).chain(bash).copied()
}
