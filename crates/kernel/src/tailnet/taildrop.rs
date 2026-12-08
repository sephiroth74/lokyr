//! Taildrop: files sent to a tailnet host by Tailscale's command line,
//! `tailscale file cp`, one at a time, each of its bytes given through the
//! command's input, so that how far the send went is known to the byte,
//! as the command shows its own progress on a terminal alone. A thread of
//! its own runs it, on the user's ask alone, and a stop ends it whole.

use std::fs::File;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use lokyr_plugin_sdk::host::TailnetHost;

#[cfg(test)]
mod tests;

/// The most bytes of the command's errors that a failure keeps, its last.
const MOST_ERRORS: usize = 4096;

/// The most characters of a failure's reason.
const MOST_REASON: usize = 300;

/// The bytes read of a file at a time, as they go to the command.
const CHUNK: usize = 64 * 1024;

/// How often the end of a file's command is looked at, once its input
/// ended.
const WAIT: std::time::Duration = std::time::Duration::from_millis(20);

/// How long the errors that a file's command wrote are read past its end
/// at most: what it wrote waits in the pipe, which another process may
/// hold open, as one that the app started meanwhile, while its descriptor
/// was not yet closed on exec.
const ERRORS_WAIT: std::time::Duration = std::time::Duration::from_millis(500);

/// The address that `tailscale file cp` sends to `peer` of: its first IPv4
/// address, else its first IPv6 address in brackets, as the command takes
/// one, else its MagicDNS name, else its name; none of a peer of none.
pub fn target(peer: &TailnetHost) -> Option<String> {
    let plain = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '.' | '-' | '_' | ':'))
    };
    let addresses = peer.addresses.iter().filter(|address| plain(address));
    let v4 = addresses.clone().find(|address| !address.contains(':'));
    let v6 = addresses.clone().find(|address| address.contains(':'));
    v4.cloned()
        .or_else(|| v6.map(|address| format!("[{address}]")))
        .or_else(|| {
            [peer.dns_name.as_deref(), Some(peer.name.as_str())]
                .into_iter()
                .flatten()
                .find(|name| plain(name) && !name.contains(':'))
                .map(str::to_owned)
        })
}

/// How a send ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum End {
    /// Every file went.
    Sent,
    /// A stop ended it, of the user's.
    Stopped,
    /// A file did not go: why, as the command or the file told it. The
    /// files before it went.
    Failed(String),
}

/// How far a send went: the bytes given to the command so far, of every
/// file, and those of every file, as they were before it started; its end,
/// none while it runs.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Sent {
    /// The bytes given so far.
    pub bytes: u64,
    /// The bytes of every file.
    pub total: u64,
    /// How it ended, once it did.
    pub end: Option<End>,
}

impl Sent {
    /// How far it went, in hundredths, from 0 to 100.
    pub fn percent(&self) -> u8 {
        if self.total == 0 {
            return if self.end.is_some() { 100 } else { 0 };
        }
        let percent = u128::from(self.bytes.min(self.total)) * 100 / u128::from(self.total);
        u8::try_from(percent).unwrap_or(100)
    }
}

/// A send under way, which its thread runs: how far it went, and its stop.
#[derive(Clone, Debug, Default)]
pub struct Sending {
    shared: Arc<Mutex<Shared>>,
}

/// What a send's thread and its asks share: how far it went, the process
/// group of the command that runs now, and whether a stop came.
#[derive(Debug, Default)]
struct Shared {
    sent: Sent,
    running: Option<u32>,
    stopping: bool,
    /// The commands that it started.
    #[cfg(test)]
    commands: usize,
    /// What a test does between a file's end and the next file's start.
    #[cfg(test)]
    between: Option<fn(&Sending)>,
}

impl Sending {
    /// A send that failed before it started, of `why`.
    pub fn failed(why: &str) -> Self {
        let sending = Self::default();
        sending.lock().sent.end = Some(End::Failed(reason(why)));
        sending
    }

    /// How far it went, now.
    pub fn sent(&self) -> Sent {
        self.lock().sent.clone()
    }

    /// Stops it, the command that runs and the files after it: the file
    /// that went part of the way goes no further, so that no file arrives
    /// cut short.
    pub fn stop(&self) {
        let mut shared = self.lock();
        shared.stopping = true;
        if let Some(group) = shared.running {
            stop_group(group);
        }
    }

    fn lock(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Sends `files` to the host at `target`, as [`target`] gives it, by the
/// command line `cli`, on a thread of its own, one file after the other,
/// each by its name alone: what the send went to, which [`Sending::sent`]
/// tells as it goes. A file that does not read fails the send before the
/// command takes it, its size first.
pub fn send(cli: &Path, target: &str, files: &[PathBuf]) -> Sending {
    start(Sending::default(), cli, target, files)
}

/// Starts `sending` of `files`, as [`send`] does.
fn start(sending: Sending, cli: &Path, target: &str, files: &[PathBuf]) -> Sending {
    let sizes: Result<Vec<u64>, String> = files
        .iter()
        .map(|file| {
            file.metadata()
                .map(|metadata| metadata.len())
                .map_err(|error| reason(&format!("{}: {error}", named(file))))
        })
        .collect();
    let sizes = match sizes {
        Ok(sizes) => sizes,
        Err(why) => {
            sending.lock().sent.end = Some(End::Failed(why));
            return sending;
        }
    };
    sending.lock().sent.total = sizes.iter().sum();
    let (cli, target, files) = (cli.to_owned(), target.to_owned(), files.to_vec());
    let shared = sending.clone();
    let started = std::thread::Builder::new()
        .name("lokyr-taildrop".to_owned())
        .spawn(move || {
            let mut end = End::Sent;
            for file in &files {
                if let Err(ended) = send_one(&cli, &target, file, &shared) {
                    end = ended;
                    break;
                }
                #[cfg(test)]
                {
                    let between = shared.lock().between;
                    if let Some(between) = between {
                        between(&shared);
                    }
                }
            }
            let mut ended = shared.lock();
            if ended.stopping {
                end = End::Stopped;
            }
            ended.sent.end = Some(end);
        });
    if let Err(error) = started {
        sending.lock().sent.end = Some(End::Failed(reason(&error.to_string())));
    }
    sending
}

/// Sends `file` to `target` by `cli`, its bytes counted into `sending` as
/// they go: how it ended, where it did not go.
fn send_one(cli: &Path, target: &str, file: &Path, sending: &Sending) -> Result<(), End> {
    let failed = |why: &str| End::Failed(reason(why));
    let name = named(file);
    let mut source = File::open(file).map_err(|error| failed(&format!("{name}: {error}")))?;
    let mut command = Command::new(cli);
    command
        .args([
            "file",
            "cp",
            &format!("--name={name}"),
            "-",
            &format!("{target}:"),
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    // A group of its own, which a stop ends whole.
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut command, 0);
    // Started under the lock that a stop takes, once no stop came: a stop
    // before it starts none, and one after it ends it.
    let mut child = {
        let mut shared = sending.lock();
        if shared.stopping {
            return Err(End::Stopped);
        }
        let child = command
            .spawn()
            .map_err(|error| failed(&format!("{}: {error}", cli.display())))?;
        shared.running = Some(child.id());
        #[cfg(test)]
        {
            shared.commands += 1;
        }
        child
    };
    // Kept as they come, the last of them, so that the send's end waits
    // for no end of the pipe.
    let kept = Arc::new(Mutex::new(Vec::new()));
    let errors = child.stderr.take().map(|mut stderr| {
        let kept = Arc::clone(&kept);
        std::thread::Builder::new()
            .name("lokyr-taildrop-errors".to_owned())
            .spawn(move || {
                let mut chunk = [0; 1024];
                while let Ok(read) = stderr.read(&mut chunk) {
                    if read == 0 {
                        break;
                    }
                    let mut kept = kept.lock().unwrap_or_else(PoisonError::into_inner);
                    kept.extend_from_slice(&chunk[..read]);
                    let past = kept.len().saturating_sub(MOST_ERRORS);
                    kept.drain(..past);
                }
            })
    });
    let reading = match errors.transpose() {
        Ok(reading) => reading,
        Err(error) => {
            // Stopped before its input ends, which it would take for the
            // file's end.
            stop_group(child.id());
            drop(child.stdin.take());
            let _ = reap(&mut child, sending);
            return Err(failed(&format!("{name}: {error}")));
        }
    };
    let mut input = child.stdin.take();
    let mut chunk = vec![0; CHUNK];
    let mut unread = None;
    while let Some(writing) = input.as_mut() {
        match source.read(&mut chunk) {
            Ok(0) => break,
            Ok(read) => {
                if writing.write_all(&chunk[..read]).is_err() {
                    // The command ended: its status tells why.
                    break;
                }
                sending.lock().sent.bytes += read as u64;
            }
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => {}
            Err(error) => {
                // The command would take an end of its input for the
                // file's: stopped first, so that no file goes cut short.
                stop_group(child.id());
                unread = Some(format!("{name}: {error}"));
                break;
            }
        }
    }
    drop(input.take());
    let status = reap(&mut child, sending);
    if let Some(reading) = reading {
        let ended = std::time::Instant::now();
        while !reading.is_finished() && ended.elapsed() < ERRORS_WAIT {
            std::thread::sleep(WAIT);
        }
        if reading.is_finished() {
            let _ = reading.join();
        }
    }
    let errors = std::mem::take(&mut *kept.lock().unwrap_or_else(PoisonError::into_inner));
    if sending.lock().stopping {
        return Err(End::Stopped);
    }
    if let Some(unread) = unread {
        return Err(failed(&unread));
    }
    match status {
        Ok(Some(status)) if status.success() => Ok(()),
        Ok(Some(status)) => {
            let told = last_line(&errors);
            Err(failed(&told.unwrap_or_else(|| format!("{name}: {status}"))))
        }
        Ok(None) => Err(failed(&name)),
        Err(error) => Err(failed(&format!("{name}: {error}"))),
    }
}

/// Waits for `child`'s end, reaped under the lock that a stop takes, so
/// that no stop signals a group whose number another took since.
fn reap(
    child: &mut std::process::Child,
    sending: &Sending,
) -> std::io::Result<Option<std::process::ExitStatus>> {
    loop {
        let mut shared = sending.lock();
        match child.try_wait() {
            Ok(None) => {}
            ended => {
                shared.running = None;
                break ended;
            }
        }
        drop(shared);
        std::thread::sleep(WAIT);
    }
}

/// The name that `file` goes by: its last part.
fn named(file: &Path) -> String {
    file.file_name().map_or_else(
        || file.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    )
}

/// The last line of `errors` that tells something, of its terminal's
/// sequences and control characters taken away.
fn last_line(errors: &[u8]) -> Option<String> {
    let text = String::from_utf8_lossy(errors);
    text.split(['\n', '\r'])
        .map(cleaned)
        .rfind(|line| !line.trim().is_empty())
        .map(|line| line.trim().to_owned())
}

/// `text` of no escape sequence nor control character.
fn cleaned(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // A CSI's parameters and its final byte, or the one after.
            if chars.next_if_eq(&'[').is_some() {
                while chars.next_if(|c| !('@'..='~').contains(c)).is_some() {}
            }
            chars.next();
            continue;
        }
        if !c.is_control() && !lokyr_plugin_sdk::text::is_hidden(c) {
            out.push(c);
        }
    }
    out
}

/// `why` as a failure tells it: cleaned, of [`MOST_REASON`] characters at
/// most.
fn reason(why: &str) -> String {
    let why = cleaned(why);
    match why.char_indices().nth(MOST_REASON) {
        Some((at, _)) => format!("{}…", why[..at].trim_end()),
        None => why,
    }
}

/// Stops the process group `group`, a send's command and its children.
fn stop_group(group: u32) {
    #[cfg(unix)]
    lokyr_pty::stop_group(group);
    #[cfg(not(unix))]
    let _ = group;
}
