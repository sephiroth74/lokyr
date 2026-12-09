//! The ssh sessions of the panes, and the hosts that hold the terminal's
//! integration. A host lacks the terminal's own `TERM`, `xterm-lokyr`,
//! until its terminfo entry is installed there, and its shells the marks
//! of commands until their integration is, which nothing does but on the
//! user's ask: [`install`] puts both on a host, the entry of `tic` there
//! and the shells' files in the user's folder, which a line of each
//! shell's startup files loads, and fish's in its own `conf.d`, over a
//! connection of its own, and the host is remembered in the state's folder
//! with what it took; [`remove`] takes both away again, the user's own
//! lines of the startup files as they were. The shells' `ssh` asks `lokyr +ssh-term` the `TERM`
//! of its session, which [`term`] tells of that file alone, of no
//! connection: the terminal's own toward a host that holds the entry,
//! `xterm-256color`, which every host knows, toward any other, and a host
//! that the file has no line of is one to tell its user of, once: [`tell`]
//! keeps it for the app by the session's terminal, which the app takes as
//! it finds that session's `ssh` in the pane of that terminal, and tells
//! in a notice. An ssh of another `TERM`, or of no terminal, as of a
//! remote command that asks for none, goes as it is.
//!
//! [`seen`] tells the session of the `ssh` in a pane's foreground, of its
//! arguments alone, which a pane holds as a [`Seen`] while that ssh runs.
//! The app runs no ssh of what it sees there: ssh's config, which may run
//! commands, is read where the user asked for it, in the shell's `ssh`
//! and in an install. [`config::hosts`] reads the names of its `Host`
//! lines alone, of no line run.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, SystemTime};

use lokyr_pty::host_integration;
use lokyr_vt_core::TERMINFO_SOURCE;
use lokyr_vt_core::unicode::Widths;

use crate::config::TerminalConfig;

pub mod config;

/// The terminal's own `TERM`s, the names of its entry, which a host needs.
pub const OWN_TERMS: [&str; 2] = ["xterm-lokyr", "lokyr"];

/// The `TERM` of a session of a host that lacks the terminal's own entry.
pub const FALLBACK_TERM: &str = "xterm-256color";

/// The file of the hosts, in the state's folder, a line each: what the
/// host took, as [`Kept`]'s words write it, and the host's
/// [`Target::key`].
pub const HOSTS_FILE: &str = "ssh-hosts";

/// The number of what an install puts on a host, which a host's line
/// keeps: raised as the entry or the shells' integration changes, so that
/// a host of a lower number is one to update.
pub const INTEGRATION: u32 = 5;

/// The number of an install of the entry alone, which a host whose shells'
/// integration did not go in whole is kept at, so that the next install
/// tries it again.
pub const ENTRY_ALONE: u32 = 1;

/// The most hosts that the file keeps, past which the oldest go.
const MOST_HOSTS: usize = 4096;

/// The command of the install's connection, and the removal's, which the
/// user's shell on the host runs, whatever it is: `sh`, which reads the
/// install's script, as [`install_script`] gives it, or the removal's, on
/// its standard input.
pub const INSTALL_COMMAND: &str = "sh";

/// The install's script, of its parts' places: the entry's source, and
/// zsh's, bash's and fish's integration on a host.
const INSTALL_SCRIPT: &str = include_str!("ssh/install.sh");

/// The places in [`INSTALL_SCRIPT`] of what it carries, each a line of
/// its own within a here-document, and the line that ends it.
const CARRIED: [(&str, &str); 4] = [
    ("@TERMINFO@", "LOKYR_TERMINFO_END"),
    ("@ZSH@", "LOKYR_ZSH_END"),
    ("@BASH@", "LOKYR_BASH_END"),
    ("@FISH@", "LOKYR_FISH_END"),
];

/// The first word of the lines that the install's script tells what it
/// did of; any other line of its output, as of a startup file of the
/// host's that prints, is left out.
const REPORT: &str = "lokyr-install ";

/// The removal's script, which the host's `sh` reads, as the install's.
const REMOVE_SCRIPT: &str = include_str!("ssh/remove.sh");

/// The first word of the lines that the removal's script tells what it
/// did of.
const REMOVE_REPORT: &str = "lokyr-remove ";

/// The most bytes of the install's or the removal's output that it reads,
/// past which it reads no more.
const MOST_REPORT: u64 = 64 * 1024;

/// The most startup files of the install's that it keeps, and the most
/// bytes of a path of the host's in its output.
const MOST_STARTUPS: usize = 8;
const MOST_PATH: usize = 4096;

/// ssh's exit status of a connection that failed, or of an error of its own.
pub const CONNECTION_FAILED: i32 = 255;

/// The `ssh` that the system finds, by its name.
pub const SSH: &str = "ssh";

/// ssh's options that take an argument, as OpenSSH's have them.
const WITH_ARGUMENT: &str = "BbcDEeFIiJLlmOoPpQRSWw";

/// ssh's options that ask for a terminal (`-t`) or forward the agent
/// (`-A`) or the display (`-X`, `-Y`): a session's, which an install of
/// its host leaves out, as the last of them would win over its own.
const TERMINAL_AND_FORWARDS: &str = "tAXY";

/// ssh's options of no interactive session: no command (`-N`), no terminal
/// (`-T`), a forward of the standard streams (`-W`), the config printed
/// (`-G`), the version (`-V`), a control command (`-O`), the background
/// (`-f`), an input of nothing (`-n`), of which ssh asks the host for no
/// terminal, a subsystem (`-s`) and a query (`-Q`).
const NO_SESSION: &str = "NTWGVOfnsQ";

/// The most characters of a session's command, as [`shown`] gives it, that
/// an install asks of, whatever the terminal's size: a line that a person
/// reads whole.
pub const MOST_SHOWN: usize = 1000;

/// What a shell's `ssh` does.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    /// ssh as it is.
    Plain,
    /// ssh of [`FALLBACK_TERM`].
    Fallback,
    /// ssh of [`FALLBACK_TERM`], toward a host that the file of the hosts
    /// has no line of, whose key this is: one to tell its user of.
    Unknown(String),
}

/// What the file of the hosts keeps of a host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kept {
    /// The host took the integration of this number.
    Installed(u32),
    /// The host could not take it, as of no `tic` or no folder to write.
    Failed,
    /// The host has none, and its user was told so.
    Told,
}

impl Kept {
    /// Whether the host holds the terminal's entry, of any number.
    pub fn holds_entry(self) -> bool {
        matches!(self, Self::Installed(_))
    }

    /// Whether the host holds what this build installs, or more.
    pub fn up_to_date(self) -> bool {
        matches!(self, Self::Installed(number) if number >= INTEGRATION)
    }

    /// Its line's words in the file of the hosts.
    fn words(self) -> String {
        match self {
            Self::Installed(number) => format!("installed {number}"),
            Self::Failed => "failed".to_owned(),
            Self::Told => "told".to_owned(),
        }
    }

    /// What a `line` of the file keeps, and of which host; none of a line
    /// of another form.
    fn of_line(line: &str) -> Option<(Self, &str)> {
        let (word, rest) = line.split_once(' ')?;
        let (kept, key) = match word {
            "installed" => {
                let (number, key) = rest.split_once(' ')?;
                (Self::Installed(number.parse().ok()?), key)
            }
            "failed" => (Self::Failed, rest),
            "told" => (Self::Told, rest),
            _ => return None,
        };
        (!key.is_empty()).then_some((kept, key))
    }
}

/// How an install on a host ended, of the terminal's entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    /// The file of the hosts keeps the host as up to date: nothing was
    /// asked of it.
    UpToDate,
    /// The host compiled the entry.
    Installed,
    /// The host could not compile it, and holds one already.
    ThereAlready,
    /// The host could not take it, or its install did not run to its end.
    Failed,
    /// ssh did not connect, which it told of, or was interrupted: nothing
    /// is known of the host.
    NoConnection,
}

impl Install {
    /// Whether the host holds the entry after it.
    pub fn holds_entry(self) -> bool {
        matches!(self, Self::UpToDate | Self::Installed | Self::ThereAlready)
    }
}

/// The shells whose integration an install puts on a host.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shell {
    /// zsh, of a line of its `.zshrc`.
    Zsh,
    /// bash, of a line of its `.bashrc` and of its login file.
    Bash,
    /// fish, of a file of its own in its `conf.d`, which it reads by
    /// itself.
    Fish,
}

impl Shell {
    /// Every shell, in the order that an install tells them.
    pub const ALL: [Self; 3] = [Self::Zsh, Self::Bash, Self::Fish];

    /// Its name, as the host's commands have it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Zsh => "zsh",
            Self::Bash => "bash",
            Self::Fish => "fish",
        }
    }

    /// The shell of `name`.
    fn of_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|shell| shell.name() == name)
    }
}

/// What an install did of a shell's startup file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sourcing {
    /// It added the line that loads the shell's integration, or wrote
    /// fish's file.
    Added,
    /// The file held that line already, of an earlier install.
    Already,
    /// The file held an earlier install's line of another form, which the
    /// line took the place of.
    Updated,
    /// The file could not be read or written.
    Unwritable,
    /// A file of the user's own stands where fish's goes, which the
    /// install left as it is.
    Theirs,
}

impl Sourcing {
    /// Whether the shell loads the integration of the file, as the install
    /// left it.
    pub fn loads(self) -> bool {
        matches!(self, Self::Added | Self::Already | Self::Updated)
    }
}

/// A shell's startup file on a host, or fish's own file, as an install
/// told it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Startup {
    /// The shell that reads it.
    pub shell: Shell,
    /// Its path on the host, as the host told it; none of one that holds a
    /// line feed, which the host does not tell.
    pub file: Option<String>,
    /// What the install did of it.
    pub sourcing: Sourcing,
}

/// What an install did of the shells' integration on a host.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Shells {
    /// The folder of the shells' files on the host, as the host told it;
    /// none of one that holds a line feed, which the host does not tell.
    pub folder: Option<String>,
    /// Whether the files were written there.
    pub written: bool,
    /// The startup files of the shells that the host has, a line added to
    /// each, and fish's own file, in the order that the host told them.
    pub startups: Vec<Startup>,
    /// The shells that the host lacks.
    pub absent: Vec<Shell>,
}

impl Shells {
    /// Whether the integration went in whole: its files, the line of each
    /// startup file of the shells that the host has, and fish's file.
    pub fn whole(&self) -> bool {
        self.written && self.startups.iter().all(|startup| startup.sourcing.loads())
    }
}

/// How an install on a host ended, of the entry and of the shells'
/// integration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ended {
    /// What the host holds of the entry, or that ssh did not connect.
    pub entry: Install,
    /// What the install did of the shells' integration; none of a host
    /// that was asked nothing or not reached, or whose install did not run
    /// to its end.
    pub shells: Option<Shells>,
}

impl Ended {
    /// The end of a host that the file keeps as up to date, of no
    /// connection.
    pub const UP_TO_DATE: Self = Self {
        entry: Install::UpToDate,
        shells: None,
    };

    /// The end of the install's ssh that ended of `status`, its exit code,
    /// or none of a signal, and wrote `output`: of the lines that the
    /// install's script tells, which end of a line of its end, of no
    /// connection where ssh tells it of its own code, and a host that
    /// cannot take the entry where the script did not run to its end.
    pub fn of(status: Option<i32>, output: &str) -> Self {
        if matches!(status, Some(CONNECTION_FAILED) | None) {
            return Self {
                entry: Install::NoConnection,
                shells: None,
            };
        }
        let (mut entry, mut shells, mut done) = (None, None::<Shells>, false);
        for (part, what, path) in reports(output, REPORT) {
            match (part, what) {
                (Some("done"), None) => done = true,
                (Some("entry"), Some(what)) if entry.is_none() => {
                    entry = match what {
                        "installed" => Some(Install::Installed),
                        "there" => Some(Install::ThereAlready),
                        _ => Some(Install::Failed),
                    };
                }
                (Some("files"), Some(what)) if shells.is_none() => {
                    shells = Some(Shells {
                        folder: path,
                        written: what == "written",
                        ..Shells::default()
                    });
                }
                (Some(name), Some(what)) => {
                    let (Some(shell), Some(shells)) = (Shell::of_name(name), shells.as_mut())
                    else {
                        continue;
                    };
                    let sourcing = match what {
                        "absent" => {
                            if !shells.absent.contains(&shell) {
                                shells.absent.push(shell);
                            }
                            continue;
                        }
                        "added" => Sourcing::Added,
                        "already" => Sourcing::Already,
                        "updated" => Sourcing::Updated,
                        "theirs" => Sourcing::Theirs,
                        _ => Sourcing::Unwritable,
                    };
                    if shells.startups.len() < MOST_STARTUPS {
                        shells.startups.push(Startup {
                            shell,
                            file: path,
                            sourcing,
                        });
                    }
                }
                _ => {}
            }
        }
        if !done {
            return Self {
                entry: Install::Failed,
                shells: None,
            };
        }
        Self {
            entry: entry.unwrap_or(Install::Failed),
            shells,
        }
    }

    /// Whether the shells' integration went in whole, as [`Shells::whole`]
    /// tells; not where the install told nothing of it.
    pub fn shells_whole(&self) -> bool {
        self.shells.as_ref().is_some_and(Shells::whole)
    }

    /// What the file of the hosts keeps of it: a host that holds the entry
    /// of this build's number where the shells' integration went in whole,
    /// of [`ENTRY_ALONE`]'s otherwise, so that the next install tries it
    /// again; nothing new of a host that was up to date, nor of no
    /// connection.
    pub fn kept(&self) -> Option<Kept> {
        match self.entry {
            Install::Installed | Install::ThereAlready => {
                let number = if self.shells_whole() {
                    INTEGRATION
                } else {
                    ENTRY_ALONE
                };
                Some(Kept::Installed(number))
            }
            Install::Failed => Some(Kept::Failed),
            Install::UpToDate | Install::NoConnection => None,
        }
    }

    /// The exit status of the command that ran it: 0 of a host that holds
    /// the entry and took the shells' integration whole, 1 of one that
    /// took either in part or not at all, ssh's own of no connection.
    pub fn status(&self) -> u8 {
        match self.entry {
            Install::UpToDate => 0,
            Install::Installed | Install::ThereAlready if self.shells_whole() => 0,
            Install::Installed | Install::ThereAlready | Install::Failed => 1,
            Install::NoConnection => 255,
        }
    }
}

/// The lines of `output` that a host's script told what it did of, which
/// begin with `report`, its first word: of each, the part, what it did of
/// it, and the file, of [`MOST_PATH`] bytes at most.
fn reports<'a>(
    output: &'a str,
    report: &'a str,
) -> impl Iterator<Item = (Option<&'a str>, Option<&'a str>, Option<String>)> + 'a {
    output.lines().filter_map(move |line| {
        let mut words = line.strip_prefix(report)?.splitn(3, ' ');
        let (part, what, path) = (words.next(), words.next(), words.next());
        let path = path
            .filter(|path| path.len() <= MOST_PATH)
            .map(str::to_owned);
        Some((part, what, path))
    })
}

/// What a removal did of a part of the integration on a host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Removal {
    /// The host held none of it.
    #[default]
    Absent,
    /// It took it away.
    Removed,
    /// It could not take it all away; of the entry, the host holds one
    /// still, as of a folder of the system's.
    Failed,
}

/// What a removal did of a startup file, or of fish's file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unload {
    /// Its line, or fish's file, is gone.
    Removed,
    /// It stays as it was: its user may not write it, or fish's file could
    /// not go.
    Kept,
    /// Its write failed, which may have cut it: its lines, without the one
    /// that loads the integration, are whole in the file beside it that
    /// [`Unloaded::file`] names.
    Cut,
}

/// A shell's startup file on a host that held the line that loads the
/// integration, or fish's own file, as a removal told it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unloaded {
    /// The shell that read it.
    pub shell: Shell,
    /// Its path on the host, as the host told it, or that of the file that
    /// holds its lines whole, of one cut; none of one that holds a line
    /// feed, which the host does not tell.
    pub file: Option<String>,
    /// What the removal did of it.
    pub end: Unload,
}

/// What a removal took away of a host, as its script ran to its end.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Taken {
    /// The terminal's entry, of the user's own folders.
    pub entry: Removal,
    /// The folder of the shells' files on the host, as the host told it;
    /// none of one that holds a line feed.
    pub folder: Option<String>,
    /// The shells' files there.
    pub files: Removal,
    /// The startup files that held a line of the integration, and fish's
    /// file, in the order that the host told them.
    pub startups: Vec<Unloaded>,
}

impl Taken {
    /// Whether the host held nothing of the integration.
    pub fn nothing(&self) -> bool {
        self.entry == Removal::Absent && self.files == Removal::Absent && self.startups.is_empty()
    }

    /// Whether nothing of it is left on the host.
    pub fn whole(&self) -> bool {
        self.entry != Removal::Failed
            && self.files != Removal::Failed
            && self
                .startups
                .iter()
                .all(|startup| startup.end == Unload::Removed)
    }
}

/// How a removal of the integration from a host ended.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Removed {
    /// Its script ran to its end, of what it took away.
    Ran(Taken),
    /// Its script did not run to its end, or found no home on the host,
    /// which no absolute path names: what the host holds is not known.
    Failed,
    /// ssh did not connect, which it told of, or was interrupted: nothing
    /// is known of the host.
    NoConnection,
}

impl Removed {
    /// The end of the removal's ssh that ended of `status`, its exit code,
    /// or none of a signal, and wrote `output`, as [`Ended::of`] reads an
    /// install's.
    pub fn of(status: Option<i32>, output: &str) -> Self {
        if matches!(status, Some(CONNECTION_FAILED) | None) {
            return Self::NoConnection;
        }
        let (mut taken, mut told, mut done) = (Taken::default(), [false; 2], false);
        let removal = |what: &str| match what {
            "removed" => Removal::Removed,
            "absent" => Removal::Absent,
            _ => Removal::Failed,
        };
        for (part, what, path) in reports(output, REMOVE_REPORT) {
            match (part, what) {
                (Some("done"), None) => done = true,
                (Some("home"), Some(_)) => return Self::Failed,
                (Some("entry"), Some(what)) if !told[0] => {
                    told[0] = true;
                    taken.entry = removal(what);
                }
                (Some("files"), Some(what)) if !told[1] => {
                    told[1] = true;
                    taken.files = removal(what);
                    taken.folder = path;
                }
                (Some(name), Some(what)) => {
                    let Some(shell) = Shell::of_name(name) else {
                        continue;
                    };
                    if taken.startups.len() < MOST_STARTUPS {
                        taken.startups.push(Unloaded {
                            shell,
                            file: path,
                            end: match what {
                                "removed" => Unload::Removed,
                                "cut" => Unload::Cut,
                                _ => Unload::Kept,
                            },
                        });
                    }
                }
                _ => {}
            }
        }
        if done && told == [true; 2] {
            Self::Ran(taken)
        } else {
            Self::Failed
        }
    }

    /// What the file of the hosts keeps of it: a host of the entry alone
    /// where the entry is still there, so that the next install puts the
    /// rest back; one of none, whose user knows it, otherwise, so that its
    /// sessions get the `TERM` that every host knows, and no one is told
    /// of it again; nothing new of no connection.
    pub fn kept(&self) -> Option<Kept> {
        match self {
            Self::Ran(taken) if taken.entry == Removal::Failed => {
                Some(Kept::Installed(ENTRY_ALONE))
            }
            Self::Ran(_) | Self::Failed => Some(Kept::Told),
            Self::NoConnection => None,
        }
    }

    /// The exit status of the command that ran it: 0 of a host that holds
    /// nothing of the integration after it, 1 of one that still holds a
    /// part, or that is not known, ssh's own of no connection.
    pub fn status(&self) -> u8 {
        match self {
            Self::Ran(taken) if taken.whole() => 0,
            Self::Ran(_) | Self::Failed => 1,
            Self::NoConnection => 255,
        }
    }
}

/// A host as ssh's config resolves it: its name, its user and its port,
/// and what the config reaches it through or knows it by, which tells two
/// hosts of one address apart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Target {
    /// The host's name, as `HostName` gives it.
    pub hostname: String,
    /// The user on the host.
    pub user: String,
    /// The port.
    pub port: String,
    /// The hosts that ssh jumps through to reach it, as `ProxyJump` or
    /// `-J` names them, if any.
    pub jump: Option<String>,
    /// The command that connects to it, as `ProxyCommand` gives it, if
    /// any; none of a host that ssh jumps to.
    pub proxy: Option<String>,
    /// The name that its key is kept by, as `HostKeyAlias` gives it, if
    /// any: the config's own way to tell a host from another of its
    /// address.
    pub alias: Option<String>,
}

impl Target {
    /// The key that the file of the hosts keeps it by, and that names it
    /// to its user: `user@host:port`, and after it, where the config sets
    /// them, by ssh's own keywords, ` HostKeyAlias=` its key's alias,
    /// ` ProxyJump=` the hosts that ssh jumps through and
    /// ` ProxyCommand=#` a digest of its proxy command, which may hold
    /// what its user would not have shown, nor kept in another file; so
    /// that two hosts of one address behind two jumps are two hosts, and
    /// a host that ssh reaches by itself is kept as it always was. A line
    /// of no character that a terminal draws nothing of, or the line's
    /// direction by, nor any blank within a part, as [`escaped`] gives
    /// them, so that no part reads as another.
    pub fn key(&self) -> String {
        use std::fmt::Write as _;
        let mut key = format!(
            "{}@{}:{}",
            escaped(&self.user),
            escaped(&self.hostname),
            escaped(&self.port)
        );
        if let Some(alias) = &self.alias {
            let _ = write!(key, " HostKeyAlias={}", escaped(alias));
        }
        if let Some(jump) = &self.jump {
            let _ = write!(key, " ProxyJump={}", escaped(jump));
        }
        if let Some(proxy) = &self.proxy {
            let _ = write!(key, " ProxyCommand=#{:016x}", digest(proxy.as_bytes()));
        }
        key
    }

    /// The host of the printed config of `ssh -G`, `output`: its
    /// `hostname`, `user` and `port` lines, and its `proxyjump`,
    /// `proxycommand` and `hostkeyalias` ones, which ssh prints where the
    /// config sets them; none of an output that lacks one of the first
    /// three.
    pub fn of_config(output: &str) -> Option<Self> {
        let value = |name: &str| {
            output
                .lines()
                .find_map(|line| {
                    let (key, value) = line.split_once(' ')?;
                    (key == name).then(|| value.trim().to_owned())
                })
                .filter(|value| !value.is_empty())
        };
        Some(Self {
            hostname: value("hostname")?,
            user: value("user")?,
            port: value("port")?,
            jump: value("proxyjump"),
            proxy: value("proxycommand"),
            alias: value("hostkeyalias"),
        })
    }
}

/// `text` as a host's key holds it, in a line that a terminal draws as it
/// is: its control characters, those that a terminal draws nothing of or
/// the line's direction by, and its blanks, the space too, as escapes,
/// its backslashes doubled, so that two texts never read alike.
fn escaped(text: &str) -> String {
    use std::fmt::Write as _;
    let mut escaped = String::new();
    for c in text.chars() {
        if blank(c) || c == ' ' {
            let _ = write!(escaped, "\\u{{{:x}}}", u32::from(c));
        } else if c == '"' || c == '\'' {
            escaped.push(c);
        } else {
            escaped.extend(c.escape_debug());
        }
    }
    escaped
}

/// A digest of `bytes` that is the same in every build, FNV-1a of 64
/// bits: it tells two texts apart, of no secret kept by it.
fn digest(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0000_0100_0000_01b3)
    })
}

/// The ssh session in a terminal's foreground, as the system tells its
/// process: what an install on its host runs again, on the user's ask.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    /// The ssh that runs it, by its executable's path, or [`SSH`] where
    /// the system does not tell it.
    pub program: PathBuf,
    /// ssh's arguments, past its name.
    pub args: Vec<String>,
    /// The folder that ssh runs in, which the relative paths among its
    /// arguments are of.
    pub directory: Option<PathBuf>,
}

/// ssh's command line, as far as it tells a session.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Line {
    /// The index of its destination among the arguments.
    destination: usize,
    /// Whether a remote command follows the destination.
    command: bool,
    /// Whether `-T` is among its options.
    no_terminal: bool,
    /// Whether its options ask the host for a terminal, as ssh settles
    /// them, in their order: `-t` asks for one and `-T` for none, wherever
    /// they stand, the last of them; a `RequestTTY` of `-o` counts where
    /// none of them nor another one came before it. None of a line that
    /// says nothing of it.
    terminal: Option<bool>,
    /// The user that its first `-l`, or `User` of `-o`, names, and whether
    /// it came before the destination, as ssh takes the first of them and
    /// of the destination's own.
    login: Option<(String, bool)>,
}

/// What ssh's `args` tell of a session: one destination, after or among
/// the options, of no option of [`NO_SESSION`] but `-T`, which it tells;
/// none of any other ssh. An option of [`WITH_ARGUMENT`] takes the rest of
/// its word, or the next one, and none of a line that ends without it;
/// `--` ends the options, and so does the first word of a remote command,
/// whose own words are no options of ssh's.
fn line(args: &[String]) -> Option<Line> {
    let mut destination = None;
    let mut command = false;
    let mut no_terminal = false;
    let mut terminal = None;
    let mut login = None;
    let mut options = true;
    let mut at = 0;
    while at < args.len() {
        let arg = &args[at];
        at += 1;
        if options && arg == "--" {
            options = false;
            continue;
        }
        if let Some(flags) = arg
            .strip_prefix('-')
            .filter(|flags| options && !flags.is_empty())
        {
            for (place, flag) in flags.char_indices() {
                match flag {
                    't' => terminal = Some(true),
                    'T' => {
                        no_terminal = true;
                        terminal = Some(false);
                    }
                    _ if NO_SESSION.contains(flag) => return None,
                    _ if WITH_ARGUMENT.contains(flag) => {
                        // Its argument, the rest of its word or the next.
                        let rest = &flags[place + flag.len_utf8()..];
                        // One that lacks it is ssh's error, no session.
                        let value = if rest.is_empty() {
                            at += 1;
                            args.get(at - 1)?.as_str()
                        } else {
                            rest
                        };
                        if flag == 'o' && terminal.is_none() {
                            terminal = request_tty(value);
                        }
                        let user = match flag {
                            'l' => Some(value),
                            'o' => config_value(value, "User"),
                            _ => None,
                        };
                        if login.is_none()
                            && let Some(user) = user
                        {
                            login = Some((user.to_owned(), destination.is_none()));
                        }
                        break;
                    }
                    _ => {}
                }
            }
            continue;
        }
        // A second word past the options starts a remote command.
        if destination.is_some() {
            command = true;
            break;
        }
        destination = Some(at - 1);
    }
    let destination = destination.filter(|&at| !args[at].is_empty())?;
    Some(Line {
        destination,
        command,
        no_terminal,
        terminal,
        login,
    })
}

/// Whether the config line `text`, an `-o` option's, asks the host for a
/// terminal: a `RequestTTY` of `yes`, `true` or `force`; not, of `no`,
/// `false` or `auto`, which asks for one of no remote command alone; none
/// of another keyword. As ssh reads a config's line: the keyword and its
/// value of any case, blanks or one `=` between them, the value in quotes
/// or not.
fn request_tty(text: &str) -> Option<bool> {
    match config_value(text, "RequestTTY")?
        .to_ascii_lowercase()
        .as_str()
    {
        "yes" | "true" | "force" => Some(true),
        "no" | "false" | "auto" => Some(false),
        _ => None,
    }
}

/// The value of the config line `text`, an `-o` option's, where its
/// keyword is `keyword`: as ssh reads a config's line, the keyword of any
/// case, blanks or one `=` between it and the value, the value in quotes
/// or not; none of another keyword.
fn config_value<'a>(text: &'a str, keyword: &str) -> Option<&'a str> {
    let text = text.trim_start();
    let end = text
        .find(|c: char| c.is_whitespace() || c == '=')
        .unwrap_or(text.len());
    let (named, rest) = text.split_at(end);
    if !named.eq_ignore_ascii_case(keyword) {
        return None;
    }
    let rest = rest.trim_start();
    let value = rest.strip_prefix('=').unwrap_or(rest).trim();
    Some(
        value
            .strip_prefix('"')
            .and_then(|value| value.strip_suffix('"'))
            .unwrap_or(value),
    )
}

/// The most bytes of a host's name as [`destination`] gives it, past which
/// it gives none: an alias or a name longer than any that ssh resolves.
const MOST_HOST: usize = 1024;

/// The host of an ssh session as its command line names it, of no config
/// read nor ssh run: what a profile of a host matches, beside the name
/// that a shell on the host tells.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Destination {
    /// The user that it logs in as, where the line names one: the first of
    /// `-l` and `-o User=` before the destination, else the destination's
    /// `user@`, else the first of them after it, as ssh takes them.
    pub user: Option<String>,
    /// The host as typed: an alias of ssh's config as it is, a name or an
    /// address, of no user, no port of a URI and no brackets.
    pub host: String,
}

/// The host of the session of ssh's `args`, as [`Destination`] tells it:
/// the destination, `[user@]host` or `ssh://[user@]host[:port]`, past the
/// options and their values, whether a remote command follows or not;
/// none of a line of no session, as [`NO_SESSION`]'s options are, nor of a
/// host of no name, of a control character or longer than [`MOST_HOST`].
pub fn destination(args: &[String]) -> Option<Destination> {
    let line = line(args)?;
    let typed = args[line.destination].as_str();
    let (user, host) = match typed.strip_prefix("ssh://") {
        Some(uri) => {
            let (user, place) = uri
                .rsplit_once('@')
                .map_or((None, uri), |(user, place)| (Some(user), place));
            let place = place.strip_suffix('/').unwrap_or(place);
            let host = match place.strip_prefix('[') {
                Some(bracketed) => bracketed.split_once(']')?.0,
                None => place.split(':').next().unwrap_or(place),
            };
            (user, host)
        }
        None => {
            let (user, host) = typed
                .rsplit_once('@')
                .map_or((None, typed), |(user, host)| (Some(user), host));
            // An `@` that names no user is ssh's error, no session.
            if user == Some("") {
                return None;
            }
            let host = host
                .strip_prefix('[')
                .and_then(|host| host.strip_suffix(']'))
                .unwrap_or(host);
            (user, host)
        }
    };
    if host.is_empty() || host.len() > MOST_HOST || host.chars().any(char::is_control) {
        return None;
    }
    let user = match line.login {
        Some((login, true)) => Some(login),
        later => user.map(str::to_owned).or(later.map(|(login, _)| login)),
    };
    Some(Destination {
        user: user.filter(|user| !user.is_empty() && !user.chars().any(char::is_control)),
        host: host.to_owned(),
    })
}

/// The index in ssh's `args` of the destination of an interactive session,
/// which a terminal shows: one destination, after or among the options, of
/// no remote command after it nor any of [`NO_SESSION`]; none of any other
/// ssh. An option of [`WITH_ARGUMENT`] takes the rest of its word, or the
/// next one; `--` ends the options.
pub fn session(args: &[String]) -> Option<usize> {
    line(args)
        .filter(|line| !line.command && !line.no_terminal)
        .map(|line| line.destination)
}

/// The index in ssh's `args` of the destination of a session whose host
/// gives it a terminal, where the host's programs read its `TERM`: an
/// interactive one, as [`session`] tells, or one of a remote command that
/// its options ask a terminal for, as `ssh -t host vim notes`, of `-t` or
/// of a `RequestTTY` of `-o`. What ssh's config file says of a remote
/// command's terminal is not looked at: no ssh runs to tell it.
pub fn terminal_session(args: &[String]) -> Option<usize> {
    let line = line(args)?;
    let shows = if line.command {
        line.terminal == Some(true)
    } else {
        !line.no_terminal
    };
    shows.then_some(line.destination)
}

/// Whether `text` matches `pattern`, of `*` for any characters and `?` for
/// one, whatever their case, as a host's name is.
pub fn matches(pattern: &str, text: &str) -> bool {
    let pattern: Vec<char> = pattern.to_lowercase().chars().collect();
    let text: Vec<char> = text.to_lowercase().chars().collect();
    // The last `*` met, and the text's place it took from, which a
    // mismatch takes one character further.
    let (mut p, mut t) = (0, 0);
    let mut star: Option<(usize, usize)> = None;
    while t < text.len() {
        match pattern.get(p) {
            Some('*') => {
                star = Some((p, t));
                p += 1;
            }
            Some(&c) if c == '?' || c == text[t] => {
                p += 1;
                t += 1;
            }
            _ => match star {
                Some((at, from)) => {
                    p = at + 1;
                    t = from + 1;
                    star = Some((at, from + 1));
                }
                None => return false,
            },
        }
    }
    pattern[p..].iter().all(|&c| c == '*')
}

/// The session of the `ssh` in a terminal's foreground: its arguments
/// past its name, where the foreground's `program` is `ssh` and its
/// `arguments`, which start with that name, a path's too, open an
/// interactive session, as [`session`] tells; none of any other program
/// nor ssh, nor of the arguments of another program, which a look that the
/// foreground changed under reads.
pub fn seen(program: &str, arguments: &[String]) -> Option<Vec<String>> {
    let (name, args) = arguments.split_first()?;
    let named = Path::new(name).file_name().is_some_and(|name| name == SSH);
    (program == SSH && named && session(args).is_some()).then(|| args.to_vec())
}

/// What a shell's `ssh` of `args` does, of the `TERM` that its session
/// has, `term`, and the config's `terminal`: as it is, unless the
/// integration is on, `term` is one of [`OWN_TERMS`] and `args` open a
/// session of a terminal, as [`terminal_session`] tells, an interactive
/// one or a remote command's; then as it is toward a host that holds the
/// entry, as `kept` tells of its key, and of [`FALLBACK_TERM`] toward any
/// other: one that `resolve` does not resolve, that `ssh-hosts-ignored`
/// names, by the destination as typed or its host's name, or that the
/// file keeps no entry of; a host that the file has no line of is
/// [`Plan::Unknown`].
pub fn plan(
    args: &[String],
    term: &str,
    terminal: &TerminalConfig,
    kept: impl Fn(&str) -> Option<Kept>,
    resolve: impl FnOnce(&[String]) -> Option<Target>,
) -> Plan {
    if !terminal.ssh_integration || !OWN_TERMS.contains(&term) {
        return Plan::Plain;
    }
    let Some(destination) = terminal_session(args) else {
        return Plan::Plain;
    };
    let Some(target) = resolve(args) else {
        return Plan::Fallback;
    };
    let typed = &args[destination];
    let typed_host = typed
        .rsplit_once('@')
        .map_or(typed.as_str(), |(_, host)| host);
    let ignored = terminal
        .ssh_hosts_ignored
        .iter()
        .any(|pattern| matches(pattern, typed_host) || matches(pattern, &target.hostname));
    if ignored {
        return Plan::Fallback;
    }
    let key = target.key();
    match kept(&key) {
        Some(kept) if kept.holds_entry() => Plan::Plain,
        Some(_) => Plan::Fallback,
        None => Plan::Unknown(key),
    }
}

/// What the sessions to a host that holds the entry get, as the config
/// has it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Next {
    /// The config's `term`, one of the terminal's own.
    Own,
    /// [`FALLBACK_TERM`], as `ssh-hosts-ignored` names the host.
    Ignored,
    /// The config's `term`, none of the terminal's own, which no host's
    /// entry changes.
    OtherTerm,
}

/// What the sessions of `args` get once their host, `target`, holds the
/// entry, of the config's `terminal`: what an install tells its user to
/// expect, which [`plan`] gives of a host that the file keeps as holding
/// it.
pub fn next(args: &[String], terminal: &TerminalConfig, target: &Target) -> Next {
    let term = terminal.term.as_str();
    if !OWN_TERMS.contains(&term) {
        return Next::OtherTerm;
    }
    let held = |_: &str| Some(Kept::Installed(INTEGRATION));
    match plan(args, term, terminal, held, |_| Some(target.clone())) {
        Plan::Plain => Next::Own,
        Plan::Fallback | Plan::Unknown(_) => Next::Ignored,
    }
}

/// How a terminal shows the command of a session, of the ssh at `program`
/// and its `args`, in a line: each word as it is where it holds letters,
/// digits and the marks of a path, a host or an option alone, and any
/// other in quotes, of its control characters and of those that a
/// terminal draws nothing of, or the line's direction by, as escapes; so
/// that the line draws nothing but itself, and reads as what runs, each
/// of its characters a cell or two that show.
pub fn shown(program: &Path, args: &[String]) -> String {
    use std::fmt::Write as _;
    let word = |text: &str| {
        let plain = !text.is_empty()
            && text
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "_-./=:@,+%".contains(c));
        if plain {
            return text.to_owned();
        }
        // What the quoted word leaves as it is, and a terminal draws blank.
        let mut word = String::new();
        for c in format!("{text:?}").chars() {
            if blank(c) {
                let _ = write!(word, "\\u{{{:x}}}", u32::from(c));
            } else {
                word.push(c);
            }
        }
        word
    };
    std::iter::once(word(&program.to_string_lossy()))
        .chain(args.iter().map(|arg| word(arg)))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Whether a terminal draws nothing of `c`, a character that prints: one
/// of no cell of its own, which joins the one before it, as a vowel of a
/// Hangul syllable; or one that shows blank in its cells, as the Hangul
/// fillers, the braille pattern of no dot, the object's replacement and
/// the note head of nothing.
fn blank(c: char) -> bool {
    Widths::default().char_width(c) == 0
        || matches!(
            c,
            '\u{115f}'
                | '\u{1160}'
                | '\u{2800}'
                | '\u{3164}'
                | '\u{ffa0}'
                | '\u{fffc}'
                | '\u{1d159}'
        )
}

/// The rows that `text` takes in a terminal of `columns`, of the terminal's
/// `widths`, the row that the cursor is left on among them: each line
/// wraps as it fills the columns, a character of two cells that finds one
/// left going to the next row whole. It counts each character on its own,
/// so that it never counts less than the terminal draws: an emoji's
/// selector as the cell that it may widen its character by.
pub fn rows(text: &str, columns: u16, widths: Widths) -> usize {
    let columns = usize::from(columns.max(1));
    let line = |line: &str| {
        let (mut rows, mut column) = (1, 0);
        for c in line.chars() {
            let cells = match widths.char_width(c) {
                0 if c == '\u{fe0f}' => 1,
                cells => usize::from(cells),
            };
            if column + cells > columns {
                rows += 1;
                column = cells;
            } else {
                column += cells;
            }
        }
        rows
    };
    text.split('\n').map(line).sum()
}

/// The session's `args` that an install on its host runs ssh of, and
/// shows: the session's own, of none of the options of
/// [`TERMINAL_AND_FORWARDS`], which would win over the install's own as
/// the last of each does, a word of several options keeping the others,
/// and an option's argument as it is; the remote command's words and those
/// past `--` as they are.
pub fn for_install(args: &[String]) -> Vec<String> {
    let mut kept = Vec::with_capacity(args.len());
    let (mut options, mut destination) = (true, false);
    let mut words = args.iter();
    while let Some(arg) = words.next() {
        let flags = arg
            .strip_prefix('-')
            .filter(|flags| options && !flags.is_empty() && arg != "--");
        let Some(flags) = flags else {
            // `--`, or the remote command's first word, past which no word
            // is an option; or the destination.
            if (options && arg == "--") || destination {
                options = false;
            } else {
                destination = true;
            }
            kept.push(arg.clone());
            continue;
        };
        let mut word = String::from("-");
        let mut takes_next = false;
        for (place, flag) in flags.char_indices() {
            if WITH_ARGUMENT.contains(flag) {
                word.push_str(&flags[place..]);
                takes_next = place + flag.len_utf8() == flags.len();
                break;
            }
            if !TERMINAL_AND_FORWARDS.contains(flag) {
                word.push(flag);
            }
        }
        if word.len() > 1 {
            kept.push(word);
        }
        if takes_next && let Some(value) = words.next() {
            kept.push(value.clone());
        }
    }
    kept
}

/// The arguments of the ssh that installs the integration, or removes it,
/// of the session's `args`: a session whatever the session's own options make of it, of an
/// input, in front and of a command (`-n`, `-f` and `-N` of `-o`); no
/// terminal, no forwarding of the config's nor of the arguments', which
/// the session holds already, none of the config's remote commands; the
/// session's own of [`for_install`], and [`INSTALL_COMMAND`] as its
/// command. The options before the session's win, as ssh takes the first
/// value of each.
pub fn install_args(args: &[String]) -> Vec<String> {
    let mut install: Vec<String> = [
        "-o",
        "StdinNull=no",
        "-o",
        "ForkAfterAuthentication=no",
        "-o",
        "SessionType=default",
        "-T",
        "-a",
        "-x",
        "-o",
        "RemoteCommand=none",
        "-o",
        "ClearAllForwardings=yes",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    install.extend(for_install(args));
    install.push(INSTALL_COMMAND.to_owned());
    install
}

/// The hosts of the file `path`, each of what it keeps, in the file's
/// order; none of a file that does not read, and no line of another form.
pub fn hosts(path: &Path) -> Vec<(Kept, String)> {
    let Ok(text) = std::fs::read_to_string(path) else {
        return Vec::new();
    };
    text.lines()
        .filter_map(|line| {
            let (kept, key) = Kept::of_line(line)?;
            Some((kept, key.to_owned()))
        })
        .collect()
}

/// What the file `path` keeps of the host of `key`.
pub fn kept(path: &Path, key: &str) -> Option<Kept> {
    hosts(path)
        .into_iter()
        .find_map(|(kept, host)| (host == key).then_some(kept))
}

/// Whether the file of the hosts keeps a line of `key`: one of a
/// character at least, of no line break.
fn keeps(key: &str) -> bool {
    !key.is_empty() && !key.contains(['\n', '\r'])
}

/// Remembers `kept` of the host of `key` in the file `path`, its folder
/// made, written whole: in place of what it kept of that host, of a key
/// that the file [`keeps`], [`MOST_HOSTS`] at most, the oldest going.
pub fn remember(path: &Path, key: &str, kept: Kept) -> std::io::Result<()> {
    if !keeps(key) {
        return Ok(());
    }
    let mut hosts = hosts(path);
    hosts.retain(|(_, host)| host != key);
    hosts.push((kept, key.to_owned()));
    let from = hosts.len().saturating_sub(MOST_HOSTS);
    let text: String = hosts[from..]
        .iter()
        .map(|(kept, key)| format!("{} {key}\n", kept.words()))
        .collect();
    crate::state::write_whole(path, text.as_bytes())
}

/// The folder of the state's folder where [`tell`] keeps the hosts to
/// tell the user of, a file of each session's terminal.
pub const TOLD_FOLDER: &str = "ssh-told";

/// How long what [`tell`] keeps waits for the app: older, it is of a
/// session that the app never found, as of an ssh that ended at once.
pub const TOLD_WAITS: Duration = Duration::from_secs(60);

/// The most bytes of a file of [`tell`]'s that [`take_told`] reads.
const MOST_TOLD: u64 = 2048;

/// Keeps `host`, as the session's arguments name it, and its `key`, for
/// the app to tell the user that it lacks the terminal's entry, in the
/// folder `folder`, of the session's terminal, the device `device`: in
/// place of what it kept of that terminal, written whole; nothing of a
/// host or a key of a line break. The app takes it by [`take_told`] as it
/// finds the session's `ssh` in the pane of that terminal, so that no
/// output of a program, which any host may send, tells it.
pub fn tell(folder: &Path, device: u64, host: &str, key: &str) -> std::io::Result<()> {
    if !keeps(host) || !keeps(key) {
        return Ok(());
    }
    let text = format!("{host}\n{key}\n");
    crate::state::write_whole(&folder.join(device.to_string()), text.as_bytes())
}

/// The key of the host that [`tell`] kept as `host` in the folder `folder`
/// of the terminal `device` less than [`TOLD_WAITS`] before `now`, read
/// whole. What it kept of that terminal goes, whatever host it names: of a
/// session that the app found, the one that it was kept for or another.
pub fn take_told(folder: &Path, device: u64, host: &str, now: SystemTime) -> Option<String> {
    let path = folder.join(device.to_string());
    let file = std::fs::File::open(&path).ok()?;
    let _ = std::fs::remove_file(&path);
    let fresh = file
        .metadata()
        .and_then(|metadata| metadata.modified())
        .is_ok_and(|modified| {
            now.duration_since(modified)
                .ok()
                .is_none_or(|age| age < TOLD_WAITS)
        });
    let mut text = String::new();
    file.take(MOST_TOLD).read_to_string(&mut text).ok()?;
    let mut lines = text.split('\n');
    let (told, key) = (lines.next()?, lines.next()?);
    let whole = lines.next() == Some("") && lines.next().is_none();
    (fresh && whole && told == host && keeps(key)).then(|| key.to_owned())
}

/// Remembers the host of `key` as told in the file of the hosts `path`,
/// as the app shows its notice: whether the file kept no line of it and
/// keeps that it was told from now on, so that each host's notice shows
/// once, and none where nothing would remember that it did.
pub fn remember_told(path: &Path, key: &str) -> bool {
    keeps(key) && kept(path, key).is_none() && remember(path, key, Kept::Told).is_ok()
}

/// The `TERM` of the session of ssh's `args`, of the `TERM` that the shell
/// has, `term`, the config's `terminal` and the file of the hosts, `hosts`:
/// `term`, or [`FALLBACK_TERM`], as [`plan`] tells. It connects to no
/// host: ssh prints the config of a session of the terminal's own `TERM`,
/// and nothing runs of any other. With it, the key of a host to tell its
/// user of, that it lacks the entry: one that the file has no line of,
/// which stays so until the app shows the notice, as [`remember_told`]
/// keeps, so that a session that ends before the app finds it tells the
/// host at the next; none of no file of the hosts, nor of a remote
/// command's session, which the app finds not in its pane: the host's
/// first interactive session tells it.
pub fn term(
    args: &[String],
    term: &str,
    terminal: &TerminalConfig,
    hosts: Option<&Path>,
) -> (String, Option<String>) {
    term_of(args, term, terminal, hosts, |args| {
        target(Path::new(SSH), args)
    })
}

/// What [`term`] tells, of the host that `resolve` gives of ssh's
/// arguments.
fn term_of(
    args: &[String],
    term: &str,
    terminal: &TerminalConfig,
    hosts: Option<&Path>,
    resolve: impl FnOnce(&[String]) -> Option<Target>,
) -> (String, Option<String>) {
    let plan = plan(
        args,
        term,
        terminal,
        |key| hosts.and_then(|path| kept(path, key)),
        resolve,
    );
    match plan {
        Plan::Plain => (term.to_owned(), None),
        Plan::Fallback => (FALLBACK_TERM.to_owned(), None),
        Plan::Unknown(key) => {
            let told = session(args).is_some() && keeps(&key) && hosts.is_some();
            (FALLBACK_TERM.to_owned(), told.then_some(key))
        }
    }
}

/// The host of ssh's `args`, as `ssh -G` prints its config, of the ssh at
/// `ssh`, of no connection; none of an ssh that refuses them, which prints
/// no config. ssh's config may run commands as it is read: this is for the
/// shell's `ssh` and an install, which the user asked for, never for the
/// arguments of a program that the app found running.
pub fn target(ssh: &Path, args: &[String]) -> Option<Target> {
    let output = Command::new(ssh)
        .arg("-G")
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    Target::of_config(&String::from_utf8_lossy(&output.stdout))
}

/// The install's script, which the host's `sh` reads, of what it carries:
/// the terminal's entry and the shells' integration on a host, each in a
/// here-document of its own.
pub fn install_script() -> String {
    let carried = [
        TERMINFO_SOURCE.to_owned(),
        host_integration::zsh(),
        host_integration::bash(),
        host_integration::fish(),
    ];
    let mut script = INSTALL_SCRIPT.to_owned();
    for ((place, _), text) in CARRIED.iter().zip(carried) {
        let mut text = text;
        if !text.ends_with('\n') {
            text.push('\n');
        }
        script = script.replace(&format!("{place}\n"), &text);
    }
    script
}

/// The removal's script, which the host's `sh` reads.
pub fn remove_script() -> &'static str {
    REMOVE_SCRIPT
}

/// Installs the terminal's entry and the shells' integration on the host
/// of the session of `args`, whose key is `key`, of the ssh at `ssh`, over
/// one connection of its own, where ssh asks on the terminal what a
/// session's would; what the host took is remembered in the file `hosts`,
/// nothing of a connection that failed. A host that the file keeps as up
/// to date is asked nothing, of no connection. ssh's errors go to the
/// terminal, and what the host's script tells is read of its output.
pub fn install(ssh: &Path, args: &[String], key: &str, hosts: Option<&Path>) -> Ended {
    let known = hosts.and_then(|path| kept(path, key));
    if known.is_some_and(Kept::up_to_date) {
        return Ended::UP_TO_DATE;
    }
    let (status, output) = host_run(ssh, args, &install_script());
    let end = Ended::of(status, &output);
    if let (Some(path), Some(kept)) = (hosts, end.kept()) {
        // A file that cannot be written leaves the host to install again.
        let _ = remember(path, key, kept);
    }
    end
}

/// Takes the terminal's entry and the shells' integration away from the
/// host of the session of `args`, whose key is `key`, of the ssh at `ssh`,
/// over one connection of its own, as [`install`] puts them there: the
/// entry of the user's own folders, the shells' files, fish's file, and
/// the lines of the startup files that an install added, the others as
/// they were. The file `hosts` keeps what the host holds after it, as
/// [`Removed::kept`] tells, nothing new of a connection that failed. The
/// host is asked whatever the file keeps of it, as it may hold an install
/// of another Mac's.
pub fn remove(ssh: &Path, args: &[String], key: &str, hosts: Option<&Path>) -> Removed {
    let (status, output) = host_run(ssh, args, REMOVE_SCRIPT);
    let end = Removed::of(status, &output);
    if let (Some(path), Some(kept)) = (hosts, end.kept()) {
        // A file that cannot be written keeps what it kept.
        let _ = remember(path, key, kept);
    }
    end
}

/// The exit code of the ssh at `ssh` that runs the install's or the
/// removal's `script` on the host of `args`, none of a signal, or the
/// connection's failure of an ssh that does not start; and its output, of
/// [`MOST_REPORT`] bytes at most, which the script is written beside, so
/// that neither waits on the other.
fn host_run(ssh: &Path, args: &[String], script: &str) -> (Option<i32>, String) {
    let child = Command::new(ssh)
        .args(install_args(args))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn();
    let Ok(mut child) = child else {
        return (Some(CONNECTION_FAILED), String::new());
    };
    let (input, output) = (child.stdin.take(), child.stdout.take());
    let told = std::thread::scope(|scope| {
        scope.spawn(move || {
            if let Some(mut input) = input {
                // A host that closes its input early tells it by its output.
                let _ = input.write_all(script.as_bytes());
            }
        });
        let mut told = Vec::new();
        if let Some(output) = output {
            // The output closed past it, so that an ssh whose host tells
            // more, as a startup file may print without end, ends of it.
            let _ = output.take(MOST_REPORT).read_to_end(&mut told);
        }
        told
    });
    let status = child
        .wait()
        .map_or(Some(CONNECTION_FAILED), |status| status.code());
    (status, String::from_utf8_lossy(&told).into_owned())
}

#[cfg(test)]
mod tests;
