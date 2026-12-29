//! The commands that the panes' shells ran, for a plugin that suggests them
//! again: each with the folder it ran in, the machine, its status and its
//! time, kept in a file of the state's folder that the account alone
//! reads, from a run of the app to the next; and the history that the shell
//! keeps itself, read beside them and never written.
//!
//! [`History`] does everything on a thread of its own, which starts at the
//! first command or the first ask and waits for the next at rest: the main
//! thread waits for no file, nor for a look through the commands, but as
//! the app quits, a moment at most, for the last ones to be written.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, PoisonError, mpsc};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use lokyr_plugin_sdk::host::{MOST_PAST_COMMANDS, PastCommand};

use crate::asked::{Answer, asked};

mod shell;
mod store;

#[cfg(test)]
mod tests;

pub use shell::{ShellFile, ShellKind};

/// The file of the commands kept, in the state's folder: a line of JSON
/// each.
pub const FILE: &str = "command-history.jsonl";

/// The most commands kept, past which the oldest go.
pub const MOST_COMMANDS: usize = 10_000;

/// The most bytes of a command's line, past which it is not kept, and of
/// the folder that it ran in, past which it is kept of none.
const MOST_LINE: usize = 2048;
const MOST_FOLDER: usize = 4096;

/// The statuses of the commands that a signal ended from outside, which
/// failed at nothing: of a terminal that went (SIGHUP), of Control-C
/// (SIGINT), of a pager that was quit before the end of what it shows
/// (SIGPIPE), as `git log`'s, and of a `kill` (SIGTERM).
const ENDED: [i32; 4] = [129, 130, 141, 143];

/// A machine other than this one, as a pane reaches it over `ssh`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct Machine {
    /// The host of `ssh`'s destination, as typed.
    pub ssh: Option<String>,
    /// The name that its shell told, of OSC 7.
    pub host: Option<String>,
}

/// Where a shell shows its prompt, which an ask looks for the commands of.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Place {
    /// The machine, none of this one.
    pub machine: Option<Machine>,
    /// The folder that the shell told, of OSC 7.
    pub folder: Option<String>,
    /// The file where the shell keeps its own history, of this machine
    /// alone.
    pub shell: Option<ShellFile>,
}

/// A command of a pane: the pane's number, and the command's among the
/// pane's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Run {
    /// The pane's number.
    pub pane: u64,
    /// The command's id.
    pub command: u64,
}

/// A command that started in a pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Started {
    /// Which it is, as its end tells it again.
    pub run: Run,
    /// Its line, as it was typed, the spaces before it too, of which it is
    /// not kept.
    pub line: String,
    /// The folder that it started in, as its shell told it.
    pub folder: Option<String>,
    /// The machine that it runs on, none of this one.
    pub machine: Option<Machine>,
    /// When it started.
    pub time: SystemTime,
}

/// What wakes the main thread, once an answer waits for it.
type Wake = Arc<dyn Fn() + Send + Sync>;

/// What the thread does next.
enum Job {
    Started(Started),
    Ended(Run, Option<i32>),
    PaneClosed(u64),
    Ask {
        place: Option<Place>,
        start: String,
        limit: usize,
        answer: Answer<Vec<PastCommand>>,
    },
    Forget(String),
    Clear,
    Finish(mpsc::Sender<()>),
}

/// The commands run before, on a thread of their own, as the module tells.
#[derive(Default)]
pub struct History {
    /// The state's folder, whose [`FILE`] keeps them; none keeps them in
    /// memory alone.
    state: Option<PathBuf>,
    wake: Option<Wake>,
    /// What sends the thread its jobs, once it started.
    jobs: Mutex<Option<mpsc::Sender<Job>>>,
    /// Why the file was not written, for [`History::take_fault`].
    fault: Arc<Mutex<Option<String>>>,
}

impl std::fmt::Debug for History {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("History")
            .field("state", &self.state)
            .finish_non_exhaustive()
    }
}

/// The commands that an ask waits for: dropped, the ask is taken back.
pub type Asked = crate::asked::Asked<Vec<PastCommand>>;

impl History {
    /// The commands kept in the state's folder `state`, or in memory alone
    /// of none: nothing is read before the first command or ask.
    pub fn new(state: Option<&Path>) -> Self {
        Self {
            state: state.map(Path::to_owned),
            ..Self::default()
        }
    }

    /// Gives it what wakes the main thread, as an ask's answer waits for
    /// it: before the first command or ask, which start its thread.
    pub fn set_wake(&mut self, wake: impl Fn() + Send + Sync + 'static) {
        self.wake = Some(Arc::new(wake));
    }

    /// Keeps a command that started, which an ask finds from now on: none
    /// typed after a space, which the shells leave out of their histories
    /// too, nor of several lines, of a control character, or longer than
    /// 2048 bytes.
    pub fn started(&self, started: Started) {
        if is_kept(&started.line) {
            self.send(Job::Started(started));
        }
    }

    /// Notes that a command of a pane ended, of `status`, if its shell told
    /// it.
    pub fn ended(&self, run: Run, status: Option<i32>) {
        if self.runs() {
            self.send(Job::Ended(run, status));
        }
    }

    /// Notes that the pane of the number `pane` closed: the command that
    /// ran in it ended, of no status.
    pub fn pane_closed(&self, pane: u64) {
        if self.runs() {
            self.send(Job::PaneClosed(pane));
        }
    }

    /// Looks for the commands of `place` that start with `start` and go on
    /// after it, `limit` at most, [`MOST_PAST_COMMANDS`] at most, in the
    /// order that [`Request::PastCommands`] tells, and wakes the main
    /// thread once they are found: none of no place.
    ///
    /// [`Request::PastCommands`]: lokyr_plugin_sdk::message::Request::PastCommands
    pub fn ask(&self, place: Option<Place>, start: &str, limit: usize) -> Asked {
        let (asked, answer) = asked();
        self.send(Job::Ask {
            place,
            start: start.to_owned(),
            limit: limit.min(MOST_PAST_COMMANDS),
            answer,
        });
        asked
    }

    /// Forgets the command of `line`, wherever it ran, and leaves it out of
    /// the shell's own history, which no ask gives it from again until it
    /// is run once more: the shell's file stays as it is.
    pub fn forget(&self, line: &str) {
        self.send(Job::Forget(line.to_owned()));
    }

    /// Forgets every command that it keeps; the shell's own history stays.
    pub fn clear(&self) {
        self.send(Job::Clear);
    }

    /// Writes the commands that still run, of no status, as the app quits,
    /// and waits for `wait` at most until every one is written.
    pub fn finish(&self, wait: Duration) {
        if !self.runs() {
            return;
        }
        let (sender, done) = mpsc::channel();
        self.send(Job::Finish(sender));
        let _ = done.recv_timeout(wait);
    }

    /// Why its file could not be written, once, for the user to know, and
    /// again for a command that they forget and a history that they clear;
    /// the main thread wakes for it.
    pub fn take_fault(&self) -> Option<String> {
        self.fault
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take()
    }

    /// Whether its thread started, as of a command or an ask.
    fn runs(&self) -> bool {
        self.jobs
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .is_some()
    }

    /// Gives the thread `job`, which starts it at the first: one that does
    /// not start, or that broke, takes none, and an ask of it finds none.
    fn send(&self, job: Job) {
        let mut jobs = self.jobs.lock().unwrap_or_else(PoisonError::into_inner);
        let sender = jobs.get_or_insert_with(|| {
            let (sender, receiver) = mpsc::channel();
            let file = self.state.as_ref().map(|state| state.join(FILE));
            let wake = self.wake.clone();
            let fault = Arc::clone(&self.fault);
            let _ = std::thread::Builder::new()
                .name("lokyr-history".to_owned())
                .spawn(move || serve(&receiver, file, wake.as_ref(), &fault));
            sender
        });
        let _ = sender.send(job);
    }
}

/// Does the jobs that come through `jobs`, in their order, until the
/// history goes.
fn serve(
    jobs: &mpsc::Receiver<Job>,
    file: Option<PathBuf>,
    wake: Option<&Wake>,
    fault: &Mutex<Option<String>>,
) {
    let mut store = store::Store::load(file);
    let mut shells = shell::Shells::default();
    // The error told last: the same one, at each command's end, tells no
    // more, but for what the user asked to forget.
    let mut told = None;
    let wake = || {
        if let Some(wake) = wake {
            wake();
        }
    };
    while let Ok(job) = jobs.recv() {
        let asked = matches!(job, Job::Forget(_) | Job::Clear);
        let written = match job {
            Job::Started(started) => {
                store.started(started);
                Ok(())
            }
            Job::Ended(run, status) => store.ended(run, status),
            Job::PaneClosed(pane) => store.pane_closed(pane),
            Job::Forget(line) => store.forget(&line),
            Job::Clear => store.clear(),
            Job::Ask {
                place,
                start,
                limit,
                answer,
            } => {
                if !answer.is_cancelled() {
                    let found = place.map_or_default(|place| {
                        let shell = place
                            .shell
                            .as_ref()
                            .filter(|_| place.machine.is_none())
                            .and_then(|file| shells.lines(file));
                        store.find(&place, &start, limit, shell)
                    });
                    if answer.give(found) {
                        wake();
                    }
                }
                Ok(())
            }
            Job::Finish(done) => {
                let written = store.finish();
                let _ = done.send(());
                written
            }
        };
        if let Err(error) = written {
            let error = Some(error.to_string());
            if asked || error != told {
                fault
                    .lock()
                    .unwrap_or_else(PoisonError::into_inner)
                    .clone_from(&error);
                told = error;
                wake();
            }
        }
    }
}

/// Whether the command of `line` is one to keep and to give again: a line
/// of one row's text that no space starts, within the most bytes.
fn is_kept(line: &str) -> bool {
    !line.is_empty()
        && line.len() <= MOST_LINE
        && !line.starts_with(char::is_whitespace)
        && !line.chars().any(char::is_control)
}

/// Whether a command that ended of `status` failed: of another than
/// success, those of [`ENDED`] aside; one of no status is not known to
/// have.
fn failed(status: Option<i32>) -> bool {
    status.is_some_and(|status| status != 0 && !ENDED.contains(&status))
}

/// `time` in seconds since 1970-01-01, in UTC.
fn seconds(time: SystemTime) -> u64 {
    time.duration_since(UNIX_EPOCH)
        .map_or(0, |since| since.as_secs())
}
