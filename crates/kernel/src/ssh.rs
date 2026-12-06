//! The ssh sessions of the panes, and the hosts that hold the terminal's
//! integration. A host lacks the terminal's own `TERM`, `xterm-lokyr`,
//! until its terminfo entry is installed there, which nothing does but on
//! the user's ask: [`install`] puts it on a host, of `tic` there, over a
//! connection of its own, and the host is remembered in the state's folder
//! with what it took. The shells' `ssh` asks `lokyr +ssh-term` the `TERM`
//! of its session, which [`term`] tells of that file alone, of no
//! connection: the terminal's own toward a host that holds the entry,
//! `xterm-256color`, which every host knows, toward any other, and a host
//! that the file has no line of is one to tell its user of, once. An ssh
//! of another `TERM`, or of no terminal, as of a remote command that
//! asks for none, goes as it is.
//!
//! [`seen`] tells the session of the `ssh` in a pane's foreground, of its
//! arguments alone, which a pane holds as a [`Seen`] while that ssh runs.
//! The app runs no ssh of what it sees there: ssh's config, which may run
//! commands, is read where the user asked for it, in the shell's `ssh`
//! and in an install.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use lokyr_vt_core::TERMINFO_SOURCE;
use lokyr_vt_core::unicode::Widths;

use crate::config::TerminalConfig;

/// The terminal's own `TERM`s, the names of its entry, which a host needs.
pub const OWN_TERMS: [&str; 2] = ["xterm-lokyr", "lokyr"];

/// The `TERM` of a session of a host that lacks the terminal's own entry.
pub const FALLBACK_TERM: &str = "xterm-256color";

/// The file of the hosts, in the state's folder, a line each: what the
/// host took, as [`Kept`]'s words write it, and the host's
/// [`Target::key`].
pub const HOSTS_FILE: &str = "ssh-hosts";

/// The number of what an install puts on a host, which a host's line
/// keeps: raised as the entry changes, so that a host of a lower number is
/// one to update.
pub const INTEGRATION: u32 = 1;

/// The most hosts that the file keeps, past which the oldest go.
const MOST_HOSTS: usize = 4096;

/// The command that installs the entry on a host, of its source on the
/// standard input, run by `sh` whatever the user's shell there: `tic` of
/// its extended capabilities, into the user's own `~/.terminfo` where the
/// system's folder is not theirs, and `infocmp` after it, which finds the
/// entry where the host's programs look for it, as a `tic` that exits of 0
/// may have written nothing, of an input that it did not take whole;
/// where `tic` is not there or fails, a host that holds the entry already
/// tells it of [`THERE_ALREADY`].
pub const INSTALL_COMMAND: &str = "sh -c 'tic -x - >/dev/null 2>&1 && \
     infocmp xterm-lokyr >/dev/null 2>&1 && exit 0; \
     infocmp xterm-lokyr >/dev/null 2>&1 && exit 10; exit 1'";

/// The install's exit status of a host that could not compile the entry
/// and holds one already.
const THERE_ALREADY: i32 = 10;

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

/// How an install on a host ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Install {
    /// The file of the hosts keeps the host as up to date: nothing was
    /// asked of it.
    UpToDate,
    /// The host compiled the entry.
    Installed,
    /// The host could not compile it, and holds one already.
    ThereAlready,
    /// The host could not take it.
    Failed,
    /// ssh did not connect, which it told of, or was interrupted: nothing
    /// is known of the host.
    NoConnection,
}

impl Install {
    /// The end of the install's ssh that ended of `status`, its exit code,
    /// or none of a signal.
    pub fn of_status(status: Option<i32>) -> Self {
        match status {
            Some(0) => Self::Installed,
            Some(THERE_ALREADY) => Self::ThereAlready,
            Some(CONNECTION_FAILED) | None => Self::NoConnection,
            Some(_) => Self::Failed,
        }
    }

    /// What the file of the hosts keeps of it; nothing new of a host that
    /// was up to date, nor of no connection.
    pub fn kept(self) -> Option<Kept> {
        match self {
            Self::Installed | Self::ThereAlready => Some(Kept::Installed(INTEGRATION)),
            Self::Failed => Some(Kept::Failed),
            Self::UpToDate | Self::NoConnection => None,
        }
    }

    /// The exit status of the command that ran it: 0 of a host that holds
    /// the entry, 1 of one that cannot take it, ssh's own of no connection.
    pub fn status(self) -> u8 {
        match self {
            Self::UpToDate | Self::Installed | Self::ThereAlready => 0,
            Self::Failed => 1,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    })
}

/// Whether the config line `text`, an `-o` option's, asks the host for a
/// terminal: a `RequestTTY` of `yes`, `true` or `force`; not, of `no`,
/// `false` or `auto`, which asks for one of no remote command alone; none
/// of another keyword. As ssh reads a config's line: the keyword and its
/// value of any case, blanks or one `=` between them, the value in quotes
/// or not.
fn request_tty(text: &str) -> Option<bool> {
    let text = text.trim_start();
    let end = text
        .find(|c: char| c.is_whitespace() || c == '=')
        .unwrap_or(text.len());
    let (keyword, rest) = text.split_at(end);
    if !keyword.eq_ignore_ascii_case("RequestTTY") {
        return None;
    }
    let rest = rest.trim_start();
    let value = rest.strip_prefix('=').unwrap_or(rest).trim();
    let value = value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(value);
    match value.to_ascii_lowercase().as_str() {
        "yes" | "true" | "force" => Some(true),
        "no" | "false" | "auto" => Some(false),
        _ => None,
    }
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

/// The arguments of the ssh that installs the entry, of the session's
/// `args`: a session whatever the session's own options make of it, of an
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

/// The `TERM` of the session of ssh's `args`, of the `TERM` that the shell
/// has, `term`, the config's `terminal` and the file of the hosts, `hosts`:
/// `term`, or [`FALLBACK_TERM`], as [`plan`] tells. It connects to no
/// host: ssh prints the config of a session of the terminal's own `TERM`,
/// and nothing runs of any other. With it, the key of a host to tell its
/// user of, that it lacks the entry: one that the file had no line of, and
/// keeps as told from now on, so that each host is told once; none where
/// the file does not take its line.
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
            let told =
                keeps(&key) && hosts.is_some_and(|path| remember(path, &key, Kept::Told).is_ok());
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

/// Installs the terminal's entry on the host of the session of `args`,
/// whose key is `key`, of the ssh at `ssh`, over one connection of its
/// own, where ssh asks on the terminal what a session's would; what the
/// host took is remembered in the file `hosts`, nothing of a connection
/// that failed. A host that the file keeps as up to date is asked
/// nothing, of no connection. ssh's errors go to the terminal, its output
/// nowhere.
pub fn install(ssh: &Path, args: &[String], key: &str, hosts: Option<&Path>) -> Install {
    let known = hosts.and_then(|path| kept(path, key));
    if known.is_some_and(Kept::up_to_date) {
        return Install::UpToDate;
    }
    let end = Install::of_status(install_status(ssh, args, TERMINFO_SOURCE));
    if let (Some(path), Some(kept)) = (hosts, end.kept()) {
        // A file that cannot be written leaves the host to install again.
        let _ = remember(path, key, kept);
    }
    end
}

/// The exit code of the ssh at `ssh` that installs the entry of `source`
/// on the host of `args`, none of a signal, or the connection's failure of
/// an ssh that does not start.
fn install_status(ssh: &Path, args: &[String], source: &str) -> Option<i32> {
    let child = Command::new(ssh)
        .args(install_args(args))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn();
    let Ok(mut child) = child else {
        return Some(CONNECTION_FAILED);
    };
    if let Some(mut input) = child.stdin.take() {
        // A host that closes its input early tells it by the exit code.
        let _ = input.write_all(source.as_bytes());
    }
    child
        .wait()
        .map_or(Some(CONNECTION_FAILED), |status| status.code())
}

#[cfg(test)]
mod tests;
