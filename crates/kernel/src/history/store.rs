//! The commands that the app keeps itself, in memory and in their file, and
//! the look through them.
//!
//! A command is written as it ends, a line of JSON added to the file, which
//! is written anew once it holds twice the commands kept: so that a file
//! that two copies of the app write to loses nothing of the other's, what
//! is written anew starts from what the file holds. The commands that the
//! user forgot are kept as the SHA-256 of their lines, never as their text,
//! for the shell's own history not to bring them back.

use std::collections::{BTreeSet, HashSet, VecDeque};
use std::fs::{self, File, OpenOptions};
use std::io::{self, Read as _, Seek as _, SeekFrom, Write as _};
use std::path::{Path, PathBuf};

use lokyr_pkg_model::store::Digest;
use lokyr_plugin_sdk::host::PastCommand;
use serde::{Deserialize, Serialize};

use super::shell::Lines;
use super::{MOST_COMMANDS, MOST_FOLDER, Machine, Place, Run, Started, failed, is_kept, seconds};

/// The most bytes of the commands kept, past which the oldest go.
pub(super) const MOST_KEPT: usize = 8 << 20;

/// The most bytes of the file that are read, its last.
const MOST_READ: u64 = 16 << 20;

/// How many lines more than twice its commands the file holds before it is
/// written anew.
const SPARE: usize = 1000;

/// A command kept.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Kept {
    /// Which it is, while it runs.
    run: Option<Run>,
    line: String,
    folder: Option<String>,
    machine: Option<Machine>,
    status: Option<i32>,
    /// When it started, in seconds since 1970-01-01.
    time: u64,
}

impl Kept {
    /// About how many bytes it takes.
    fn bytes(&self) -> usize {
        self.line.len() + self.folder.as_ref().map_or(0, String::len) + 64
    }

    /// What two runs of a command share for the last alone to be kept: its
    /// line, its folder, its machine, and whether it failed.
    fn key(&self) -> (&str, Option<&str>, Option<&Machine>, bool) {
        (
            &self.line,
            self.folder.as_deref(),
            self.machine.as_ref(),
            failed(self.status),
        )
    }
}

/// A line of the file: a command, or the digest of one that was forgotten.
/// Any field that it lacks reads as none, and one that it does not know is
/// left aside.
#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct Written {
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    folder: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    ssh: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    host: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    status: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    time: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    forgotten: Option<String>,
}

impl Written {
    fn of(kept: &Kept) -> Self {
        Self {
            line: Some(kept.line.clone()),
            folder: kept.folder.clone(),
            ssh: kept.machine.as_ref().and_then(|away| away.ssh.clone()),
            host: kept.machine.as_ref().and_then(|away| away.host.clone()),
            status: kept.status,
            time: Some(kept.time),
            forgotten: None,
        }
    }

    /// The command that it tells, if it tells one to keep.
    fn kept(self) -> Option<Kept> {
        let line = self.line.filter(|line| is_kept(line))?;
        Some(Kept {
            run: None,
            line,
            folder: self.folder.filter(|folder| folder.len() <= MOST_FOLDER),
            machine: (self.ssh.is_some() || self.host.is_some()).then_some(Machine {
                ssh: self.ssh,
                host: self.host,
            }),
            status: self.status,
            time: self.time.unwrap_or_default(),
        })
    }

    /// Its line of the file.
    fn text(&self) -> io::Result<Vec<u8>> {
        let mut text = serde_json::to_vec(self).map_err(io::Error::other)?;
        text.push(b'\n');
        Ok(text)
    }
}

/// What the file holds.
#[derive(Debug, Default)]
struct Held {
    /// The commands, the oldest first, one of each key.
    commands: VecDeque<Kept>,
    /// The digests of those forgotten that were not run since.
    forgotten: BTreeSet<Digest>,
    /// How many lines it has.
    lines: usize,
    /// Whether its last line has no end, as of a write cut short.
    cut: bool,
}

impl Held {
    /// Forgets no more the line of `kept`, which was run on this machine
    /// since: the shell's own history may give it again.
    fn run_again(&mut self, kept: &Kept) {
        if !self.forgotten.is_empty() && kept.machine.is_none() {
            self.forgotten.remove(&digest(&kept.line));
        }
    }
}

/// The commands kept, in memory and in their file.
#[derive(Debug, Default)]
pub(super) struct Store {
    file: Option<PathBuf>,
    held: Held,
    bytes: usize,
}

impl Store {
    /// The commands of `file`, none of one that is not there or that does
    /// not read, and in memory alone of none.
    pub fn load(file: Option<PathBuf>) -> Self {
        let held = file
            .as_deref()
            .and_then(|file| read(file).ok())
            .unwrap_or_default();
        let bytes = held.commands.iter().map(Kept::bytes).sum();
        Self { file, held, bytes }
    }

    /// How many commands it keeps.
    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.held.commands.len()
    }

    /// Keeps a command that started, found from now on, and written as it
    /// ends.
    pub fn started(&mut self, started: Started) {
        let kept = Kept {
            run: Some(started.run),
            line: started.line,
            folder: started
                .folder
                .filter(|folder| !folder.is_empty() && folder.len() <= MOST_FOLDER),
            machine: started.machine,
            status: None,
            time: seconds(started.time),
        };
        self.bytes += kept.bytes();
        self.held.commands.push_back(kept);
        while self.held.commands.len() > MOST_COMMANDS || self.bytes > MOST_KEPT {
            let Some(gone) = self.held.commands.pop_front() else {
                break;
            };
            self.bytes = self.bytes.saturating_sub(gone.bytes());
        }
    }

    /// Notes the end of `run`, of `status`, and writes it, the one before
    /// it of the same key going.
    pub fn ended(&mut self, run: Run, status: Option<i32>) -> io::Result<()> {
        let Some(at) = self
            .held
            .commands
            .iter()
            .rposition(|kept| kept.run == Some(run))
        else {
            return Ok(());
        };
        self.end(at, status)
    }

    /// Notes the end of the commands that run in the pane of the number
    /// `pane`, of no status, and writes them.
    pub fn pane_closed(&mut self, pane: u64) -> io::Result<()> {
        self.end_all(|run| run.pane == pane)
    }

    /// Writes the commands that still run, of no status.
    pub fn finish(&mut self) -> io::Result<()> {
        self.end_all(|_| true)
    }

    /// Ends those that run which `ends` takes, of no status.
    fn end_all(&mut self, ends: impl Fn(Run) -> bool) -> io::Result<()> {
        let mut written = Ok(());
        while let Some(at) = self
            .held
            .commands
            .iter()
            .position(|kept| kept.run.is_some_and(&ends))
        {
            let ended = self.end(at, None);
            written = written.and(ended);
        }
        written
    }

    /// Ends the command at `at`, of `status`, and writes it.
    fn end(&mut self, at: usize, status: Option<i32>) -> io::Result<()> {
        let kept = &mut self.held.commands[at];
        kept.run = None;
        kept.status = status;
        let kept = kept.clone();
        self.held.run_again(&kept);
        let older = self
            .held
            .commands
            .iter()
            .take(at)
            .position(|older| older.run.is_none() && older.key() == kept.key());
        if let Some(older) = older
            && let Some(gone) = self.held.commands.remove(older)
        {
            self.bytes = self.bytes.saturating_sub(gone.bytes());
        }
        self.append(&Written::of(&kept))?;
        if self.held.lines > self.held.commands.len() * 2 + SPARE {
            self.rewrite(|_| {})?;
        }
        Ok(())
    }

    /// Forgets the commands of `line`, and keeps its digest, so that the
    /// shell's own history does not bring it back.
    pub fn forget(&mut self, line: &str) -> io::Result<()> {
        let forget = |held: &mut Held| {
            held.commands.retain(|kept| kept.line != line);
            held.forgotten.insert(digest(line));
        };
        forget(&mut self.held);
        self.rewrite(forget)
    }

    /// Forgets every command, of those that run too.
    pub fn clear(&mut self) -> io::Result<()> {
        self.held.commands.clear();
        self.rewrite(|held| held.commands.clear())
    }

    /// The commands of `place` that start with `start` and go on after it,
    /// `limit` at most: those of its folder, then the others of its
    /// machine, then those of `shell`, the shell's own history, that none
    /// of the first tells to have failed each time, the latest first in
    /// each, each once.
    pub fn find(
        &self,
        place: &Place,
        start: &str,
        limit: usize,
        shell: Option<&Lines>,
    ) -> Vec<PastCommand> {
        let mut found = Vec::new();
        let mut seen = HashSet::new();
        let mut broken = HashSet::new();
        let goes_on = |line: &str| line.len() > start.len() && line.starts_with(start);
        for here in [true, false] {
            for kept in self.held.commands.iter().rev() {
                if found.len() >= limit {
                    return found;
                }
                if kept.machine != place.machine
                    || (kept.folder.is_some() && kept.folder == place.folder) != here
                    || !goes_on(&kept.line)
                {
                    continue;
                }
                if failed(kept.status) {
                    broken.insert(kept.line.as_str());
                } else if seen.insert(kept.line.as_str()) {
                    found.push(PastCommand {
                        line: kept.line.clone(),
                        here,
                        time: Some(kept.time),
                    });
                }
            }
        }
        for line in shell.into_iter().flat_map(Lines::latest) {
            if found.len() >= limit {
                break;
            }
            if goes_on(line)
                && !broken.contains(line)
                && !(seen.contains(line) || self.is_forgotten(line))
            {
                seen.insert(line);
                found.push(PastCommand {
                    line: line.to_owned(),
                    here: false,
                    time: None,
                });
            }
        }
        found
    }

    /// Whether the user forgot `line`, and did not run it since.
    fn is_forgotten(&self, line: &str) -> bool {
        !self.held.forgotten.is_empty() && self.held.forgotten.contains(&digest(line))
    }

    /// Adds `written` to the file, which it makes, of its owner alone, in
    /// one write.
    fn append(&mut self, written: &Written) -> io::Result<()> {
        let Some(path) = &self.file else {
            return Ok(());
        };
        let mut text = written.text()?;
        if self.held.cut {
            text.insert(0, b'\n');
        }
        let open = || private(OpenOptions::new().append(true).create(true)).open(path);
        let mut file = match open() {
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
                open()?
            }
            opened => opened?,
        };
        if !file.metadata()?.is_file() {
            return Err(io::Error::other("it is not a file"));
        }
        // One cut short, as of a full disk, leaves a line of no end.
        self.held.cut = true;
        file.write_all(&text)?;
        self.held.cut = false;
        self.held.lines += 1;
        Ok(())
    }

    /// Writes the file anew, whole, of what it holds after `change`, and
    /// takes the commands that another copy of the app added to it, beside
    /// those that run here.
    fn rewrite(&mut self, change: impl FnOnce(&mut Held)) -> io::Result<()> {
        let Some(path) = &self.file else {
            return Ok(());
        };
        let mut held = match read(path) {
            Err(error) if error.kind() == io::ErrorKind::NotFound => Held::default(),
            held => held?,
        };
        change(&mut held);
        if held.commands.is_empty() && held.forgotten.is_empty() {
            match fs::remove_file(path) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        } else {
            let mut text = Vec::new();
            for digest in &held.forgotten {
                let forgotten = Some(digest.hex());
                text.extend(
                    Written {
                        forgotten,
                        ..Written::default()
                    }
                    .text()?,
                );
            }
            for kept in &held.commands {
                text.extend(Written::of(kept).text()?);
            }
            write_whole(path, &text)?;
        }
        held.lines = held.commands.len() + held.forgotten.len();
        held.cut = false;
        // Those that run are in no file yet, and are the latest.
        let running = std::mem::take(&mut self.held.commands)
            .into_iter()
            .filter(|kept| kept.run.is_some());
        held.commands.extend(running);
        self.bytes = held.commands.iter().map(Kept::bytes).sum();
        self.held = held;
        Ok(())
    }
}

/// The digest of `line`, as the file keeps a forgotten one's.
fn digest(line: &str) -> Digest {
    Digest::of_bytes(line.as_bytes())
}

/// `options` of a file that its owner alone reads and writes, where it is
/// made, and that never waits for the other end of a pipe.
fn private(options: &mut OpenOptions) -> &mut OpenOptions {
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600).custom_flags(libc::O_NONBLOCK);
    }
    options
}

/// Writes `text` to the file at `path`, of its owner alone, whole: into a
/// file of its own beside it, renamed over it.
fn write_whole(path: &Path, text: &[u8]) -> io::Result<()> {
    let folder = path.parent().unwrap_or(Path::new("."));
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let temporary = folder.join(format!(".{name}.{}.new", std::process::id()));
    // One that a write cut short left.
    let _ = fs::remove_file(&temporary);
    let written = private(OpenOptions::new().write(true).create_new(true))
        .open(&temporary)
        .and_then(|mut file| file.write_all(text))
        .and_then(|()| fs::rename(&temporary, path));
    if written.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    written
}

/// What the file at `path` holds, its last [`MOST_READ`] bytes, which it
/// makes its owner's alone where others could read it: a line that does not
/// read, or whose command is none to keep, is left aside.
fn read(path: &Path) -> io::Result<Held> {
    let text = tail(path, MOST_READ, true)?;
    let mut held = Held {
        cut: !text.is_empty() && !text.ends_with(b"\n"),
        ..Held::default()
    };
    let mut commands: Vec<Kept> = Vec::new();
    for line in text.split(|&byte| byte == b'\n') {
        if line.is_empty() {
            continue;
        }
        held.lines += 1;
        let Ok(written) = serde_json::from_slice::<Written>(line) else {
            continue;
        };
        if let Some(forgotten) = &written.forgotten {
            held.forgotten.extend(Digest::of_hex(forgotten));
        } else if let Some(kept) = written.kept() {
            held.run_again(&kept);
            commands.push(kept);
        }
    }
    // The last of each key, as they started, up to the most.
    commands.sort_by_key(|kept| kept.time);
    let mut keys = HashSet::new();
    let (mut kept, mut bytes) = (Vec::new(), 0);
    for (at, command) in commands.iter().enumerate().rev() {
        if kept.len() >= MOST_COMMANDS || bytes + command.bytes() > MOST_KEPT {
            break;
        }
        if keys.insert(command.key()) {
            bytes += command.bytes();
            kept.push(at);
        }
    }
    drop(keys);
    let mut kept = kept.into_iter().rev().peekable();
    held.commands = commands
        .into_iter()
        .enumerate()
        .filter_map(|(at, command)| kept.next_if_eq(&at).map(|_| command))
        .collect();
    Ok(held)
}

/// The last `most` bytes of the file at `path`, from the first line that is
/// whole among them; an error of anything but a file. `own` makes it its
/// owner's alone, where others could read it.
pub(super) fn tail(path: &Path, most: u64, own: bool) -> io::Result<Vec<u8>> {
    let mut file: File = private(OpenOptions::new().read(true)).open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() {
        return Err(io::Error::other("it is not a file"));
    }
    #[cfg(unix)]
    if own {
        use std::os::unix::fs::PermissionsExt;
        if metadata.permissions().mode() & 0o077 != 0 {
            file.set_permissions(fs::Permissions::from_mode(0o600))?;
        }
    }
    let skipped = metadata.len().saturating_sub(most);
    if skipped > 0 {
        file.seek(SeekFrom::Start(skipped))?;
    }
    let mut text = Vec::new();
    file.take(most).read_to_end(&mut text)?;
    if skipped > 0 {
        let first = text.iter().position(|&byte| byte == b'\n');
        text.drain(..first.map_or(text.len(), |at| at + 1));
    }
    Ok(text)
}
