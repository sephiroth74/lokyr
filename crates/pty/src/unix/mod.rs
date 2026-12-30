//! PTYs on Unix: a pseudo-terminal, and a child that leads its own session
//! with the PTY as its controlling terminal.

mod ahead;
mod closing;
mod held;
mod io;
mod keys;
mod script;
mod wake;

use std::collections::BTreeMap;
use std::ffi::{CStr, CString, OsStr, OsString};
use std::io::{Error as IoError, ErrorKind};
use std::os::fd::{AsRawFd, FromRawFd, OwnedFd};
use std::os::unix::ffi::{OsStrExt, OsStringExt};
use std::os::unix::process::{CommandExt, ExitStatusExt};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

pub use ahead::{Batch, Next, Origin, Pusher, ReadAhead, Waker};
pub use held::HeldFile;
pub use io::{PtyReader, PtyWriter};
pub use keys::{INTERRUPT, Keys, ask_terminal, output_size};
use script::Script;

use crate::{Error, Exit, Options, Program, Size};

/// A pseudo-terminal, with the program that runs in it.
///
/// Dropping it hangs the program up, as closing a terminal does, with
/// SIGHUP to the program and to the terminal's foreground process group,
/// the program's own too, and to the shell that `login` starts after it,
/// and ends the reads and writes of its readers and writers, so that the
/// terminal closes once they drop, even for a program that ignores SIGHUP;
/// a thread then waits for the program to go, so that it leaves no zombie
/// behind.
#[derive(Debug)]
pub struct Pty {
    master: OwnedFd,
    /// What readers and writers wait on, which becomes ready once
    /// `_closing` drops with the PTY.
    closed: Arc<OwnedFd>,
    _closing: closing::Closing,
    /// The program, until the drop hands it to the thread that waits for
    /// it.
    child: Option<Child>,
    pid: u32,
    /// Whether its first process starts the user's shell rather than being
    /// the program itself: a login shell's, as `login` runs it on macOS;
    /// elsewhere, the shell is the first process.
    login: bool,
    tty: PathBuf,
    /// The token of the user's shell, which the shells' integration tells
    /// in its marks, as [`Pty::shell_token`] gives it.
    shell_token: Option<String>,
    /// The program that a look at the terminal's processes found last in
    /// a login shell's group, which the next looks take again while it is
    /// still in that group: for as long as it is a program, or for
    /// [`FOUND_FOR`] while it is `login` or a shell.
    found: Mutex<Option<Found>>,
}

/// How long `login` or a shell, found among a login shell's processes as
/// no program runs below it yet, is taken again, while its group is in
/// the foreground and it is still in it, rather than the terminal's
/// processes looked at anew: a frame asks for it, some 60 times a second,
/// and a look is some hundreds of microseconds. A program found stays the
/// group's while it is in it, as the program of a command is the first
/// below the shells.
const FOUND_FOR: Duration = Duration::from_millis(250);

/// A program found among a login shell's processes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Found {
    /// The group in the foreground then.
    group: u32,
    /// The program's process.
    process: u32,
    /// When it was found.
    at: Instant,
}

impl Found {
    /// Whether it may be taken again for `group` at `now`, its process
    /// still in the group, as `login` or a shell where `starts`.
    fn again(&self, group: u32, starts: bool, now: Instant) -> bool {
        self.group == group && (!starts || now < self.at + FOUND_FOR)
    }
}

/// Opens a pseudo-terminal and starts the program of `options` in it.
pub fn spawn(options: &Options) -> Result<Pty, Error> {
    let (master, slave, tty) = open(options.size).map_err(Error::Open)?;
    // The account, read before the fork below, which must stay so on macOS:
    // see `Account::read`.
    let account = Account::current();
    let mut env = environment(options, std::env::vars_os());
    // A shell of the user's, which loads the shells' integration.
    let shell = match &options.program {
        Program::LoginShell => Some(account.shell.as_path()),
        Program::Command { program, args } if args.is_empty() => Some(program.as_path()),
        _ => None,
    };
    let injection = shell
        .zip(options.shell_integration.as_deref())
        .and_then(|(shell, dir)| integration(shell, dir, &env))
        .unwrap_or_default();
    env.extend(injection.env);
    // The shell's token, of the integration that it loads, by Lokyr or by
    // the user's own files.
    let shell_token = shell
        .filter(|_| options.shell_integration.is_some())
        .and_then(|_| shell_token());
    if let Some(token) = &shell_token {
        env.insert(SHELL_TOKEN.into(), token.into());
        // Each after the shell's own terminal, by which a shell of another
        // terminal inside this one, as tmux's, finds that it is none of its
        // own.
        let files = [
            (SHELL_SUGGESTIONS, &options.shell_suggestions),
            (SHELL_COMPLETIONS, &options.shell_completions),
        ];
        for (name, file) in files {
            if let Some(file) = file {
                let mut told = tty.clone().into_os_string();
                told.push(":");
                told.push(file);
                env.insert(name.into(), told);
            }
        }
    }
    let (program, args, arg0) = command_line(&options.program, &account, &injection.args);
    let spawn_error = |source| Error::Spawn {
        program: program.display().to_string(),
        source,
    };
    let working_directory = options.working_directory.as_ref().unwrap_or(&account.home);
    // The working directory, opened here rather than by the child, so that
    // it fails at once with an error of its own; and the program, looked for
    // here, so that the child's exec gets the path found and walks no `PATH`
    // between fork and exec.
    let dir = open_directory(working_directory).map_err(|source| Error::WorkingDirectory {
        path: working_directory.clone(),
        source,
    })?;
    let path = find_program(
        &program,
        env.get(OsStr::new("PATH")).map(OsString::as_os_str),
        working_directory,
    )
    .map_err(spawn_error)?;
    let mut command = Command::new(&path);
    command.args(&args);
    // The program's name, as it was given, rather than where it was found.
    command.arg0(arg0.as_deref().unwrap_or(program.as_os_str()));
    command.env_clear().envs(env);
    let dir_fd = dir.as_raw_fd();
    let descriptors = descriptor_limit();
    let mut listed = descriptor_list();
    for stdio in 0..3 {
        let slave = Stdio::from(slave.try_clone().map_err(spawn_error)?);
        match stdio {
            0 => command.stdin(slave),
            1 => command.stdout(slave),
            _ => command.stderr(slave),
        };
    }
    // SAFETY: the closure runs in the child between fork and exec, and calls
    // only functions that are async-signal-safe, without allocating; the
    // directory's descriptor stays open in the parent until the spawn ends.
    unsafe {
        command.pre_exec(move || {
            enter(dir_fd)?;
            lead_session()?;
            close_inherited(descriptors, &mut listed);
            Ok(())
        });
    }
    let (closed, closing) = closing::closing().map_err(Error::Open)?;
    // No lock keeps spawns apart. On macOS, `std` opens the pipe through
    // which a spawn learns that its child failed to exec, then marks it
    // closed on exec, so that a spawn on another thread in between gives
    // its child the pipe; that child marks it with its other descriptors,
    // and the pipe closes at its exec, rather than when its program ends.
    // That holds for the spawns of this crate alone: the child of a
    // `std::process::Command` elsewhere in the app marks nothing, and holds
    // the pipe until its program ends, which this spawn waits for, as it
    // would have with a lock. The app's other spawns go through this crate,
    // or have their children mark their descriptors as it does.
    let child = command.spawn().map_err(spawn_error)?;
    named_after_exec(child.id(), &path);
    // The child has its copies of the terminal's side; the parent keeps
    // none, so that the master reads the end when the program goes.
    drop(command);
    drop(slave);
    drop(dir);
    Ok(Pty {
        master,
        closed,
        _closing: closing,
        pid: child.id(),
        child: Some(child),
        login: cfg!(target_os = "macos")
            && matches!(
                options.program,
                Program::LoginShell | Program::LoginCommand { .. } | Program::LoginProgram { .. }
            ),
        tty,
        shell_token,
        found: Mutex::new(None),
    })
}

impl Pty {
    /// A reader of what the program writes. A read returns 0 once the
    /// program and its children have closed the terminal.
    pub fn reader(&self) -> std::io::Result<PtyReader> {
        Ok(PtyReader::new(
            self.master.try_clone()?,
            Arc::clone(&self.closed),
        ))
    }

    /// A look at the program in the terminal's foreground, apart from the
    /// PTY, of a descriptor of its own, as the thread that reads the output
    /// makes it.
    pub fn foreground(&self) -> std::io::Result<Foreground> {
        Ok(Foreground {
            master: self.master.try_clone()?,
            pid: self.pid,
            login: self.login,
            tty: self.tty.clone(),
            shell: None,
        })
    }

    /// The token of the user's shell, of 32 hexadecimal digits, random, of
    /// its environment's `LOKYR_SHELL_TOKEN`, which the shells' integration
    /// reads and tells in its marks of OSC 133, so that the terminal tells
    /// its own shell's marks from the output of the programs that it runs
    /// and of other machines' shells, which never learn it. It stays in the
    /// environment, so that a shell started again in the shell's place, as
    /// by `exec`, tells it too; the programs that the shell runs can read
    /// it, as they run as the user, and `ssh` sends it to no host. `None` of
    /// a program other than a shell, or where the shells' integration is
    /// off.
    pub fn shell_token(&self) -> Option<&str> {
        self.shell_token.as_deref()
    }

    /// A writer of what is typed for the program.
    pub fn writer(&self) -> std::io::Result<PtyWriter> {
        Ok(PtyWriter::new(
            self.master.try_clone()?,
            Arc::clone(&self.closed),
        ))
    }

    /// The path of the terminal's device, as `tty` prints it.
    pub fn tty_name(&self) -> &Path {
        &self.tty
    }

    /// The number of the terminal's device, as `stat` tells its `st_rdev`:
    /// what a program that the terminal runs finds of its own terminal,
    /// as of a `stat` of its error output. None where it does not read.
    pub fn terminal_device(&self) -> Option<u64> {
        use std::os::unix::fs::MetadataExt;
        std::fs::metadata(&self.tty)
            .ok()
            .map(|metadata| metadata.rdev())
    }

    /// The process id of the program.
    pub fn process_id(&self) -> u32 {
        self.pid
    }

    /// Gives the terminal `size`, in cells and in pixels; the program's
    /// foreground process group learns of it through SIGWINCH.
    pub fn resize(&self, size: Size) -> std::io::Result<()> {
        let window = winsize(size);
        // SAFETY: `TIOCSWINSZ` reads a `winsize`, which `window` is.
        let failed = unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCSWINSZ, &window) };
        if failed == -1 {
            return Err(IoError::last_os_error());
        }
        Ok(())
    }

    /// Tells the program's foreground process group, through SIGWINCH,
    /// that the terminal's size changed, without changing it: as when the
    /// terminal was resized and back since it was last told, which
    /// `TIOCSWINSZ` of the same size would not signal.
    pub fn signal_resize(&self) -> std::io::Result<()> {
        // SAFETY: the master's descriptor, which the PTY owns.
        let group = unsafe { libc::tcgetpgrp(self.master.as_raw_fd()) };
        if group <= 0 {
            return Err(IoError::last_os_error());
        }
        // SAFETY: a signal to a process group, which may be gone.
        if unsafe { libc::killpg(group, libc::SIGWINCH) } == -1 {
            return Err(IoError::last_os_error());
        }
        Ok(())
    }

    /// The terminal's size, in cells and in pixels.
    pub fn size(&self) -> std::io::Result<Size> {
        // SAFETY: an all-zero `winsize` is a valid value to overwrite.
        let mut window: libc::winsize = unsafe { std::mem::zeroed() };
        // SAFETY: `TIOCGWINSZ` writes a `winsize`, which `window` is.
        let failed = unsafe { libc::ioctl(self.master.as_raw_fd(), libc::TIOCGWINSZ, &mut window) };
        if failed == -1 {
            return Err(IoError::last_os_error());
        }
        Ok(Size {
            cols: window.ws_col,
            rows: window.ws_row,
            width: window.ws_xpixel,
            height: window.ws_ypixel,
        })
    }

    /// Waits for the program to end, as `waitpid` does, and tells how it
    /// did. The end that the master reads can come later, when processes
    /// that the program started still have the terminal open, or never.
    pub fn wait(&mut self) -> std::io::Result<Exit> {
        self.child().wait().map(exit)
    }

    /// How the program ended, if it has, without waiting.
    pub fn try_wait(&mut self) -> std::io::Result<Option<Exit>> {
        Ok(self.child().try_wait()?.map(exit))
    }

    fn child(&mut self) -> &mut Child {
        self.child.as_mut().expect("only the drop takes the child")
    }

    /// Whether the terminal hides what is typed, as a password's prompt
    /// does: its line discipline echoes nothing, in canonical mode, as
    /// `getpass` sets it. A program in raw mode, as vim, which echoes
    /// itself, does not.
    pub fn hides_input(&self) -> bool {
        // The master tells the terminal's settings, which its two sides
        // share.
        settings_hide_input(&self.master)
    }

    /// The process group in the terminal's foreground: the program's, or
    /// that of a job that it runs; none once the program's session has
    /// ended.
    pub fn foreground_process_group(&self) -> Option<u32> {
        // SAFETY: `tcgetpgrp` only reads the terminal's state, through a
        // descriptor that `self` owns.
        let group = unsafe { libc::tcgetpgrp(self.master.as_raw_fd()) };
        u32::try_from(group).ok().filter(|&group| group != 0)
    }

    /// The name of the program in the terminal's foreground, as `vim`: the
    /// file name of the executable of [`Pty::foreground_process`]; none
    /// without a group, or when that process has ended or cannot be looked
    /// at, as another user's.
    pub fn foreground_program(&self) -> Option<String> {
        program_name(self.foreground_process()?)
    }

    /// Whether the program in the terminal's foreground, of
    /// [`Pty::foreground_program`], is a shell that runs a script, or
    /// commands given with its arguments or its input, as `./build.sh`,
    /// `bash -c`, `curl … | sh` or `bash` of a here-document do, rather
    /// than one at its prompt, as the terminal's own or one that the user
    /// started in it; false of any other program. The commands of a shell
    /// in the group of the terminal's first process are how the terminal
    /// starts, as `login` starts the user's shell, and count for none; a
    /// script there does. A look at the process's arguments and its input,
    /// a few microseconds, at each call: the same process may be the other
    /// a moment later, as a script that ends of `exec bash` leaves a
    /// prompt.
    pub fn foreground_runs_script(&self) -> bool {
        let Some(process) = self.foreground_process() else {
            return false;
        };
        let Some(shell) = program_name(process).filter(|name| at_prompt(name)) else {
            return false;
        };
        let commands = match script::of_shell(&shell, &arguments_of(process, MOST_SHELL_ARGUMENTS))
        {
            Some(Script::File(_)) => return true,
            Some(Script::Commands) => true,
            None => !reads_terminal(process),
        };
        commands && self.foreground_process_group() != Some(self.pid)
    }

    /// The process of the program in the terminal's foreground: its process
    /// group's first process; of one that ended, as `curl` of
    /// `curl … | sh` does before its script, the first left of the group;
    /// or, where that is the terminal's first
    /// process of a login shell's, as `login` that runs a command of a
    /// shell of no job control, as a popup's, whose processes stay in its
    /// group, the first process down from it, through `login` and the
    /// shells, that is none of them, the program that the command runs, not
    /// one that it started; the last shell where none is. A look at the
    /// terminal's processes in those two cases alone, some hundreds of
    /// microseconds, whose program the next looks take again while it is
    /// still in the group, of a look at its process alone: while it is a
    /// program, and for [`FOUND_FOR`] while it is `login` or a shell.
    fn foreground_process(&self) -> Option<u32> {
        let group = self.foreground_process_group()?;
        let of_login = group == self.pid && self.login;
        if !of_login && is_there(group) {
            return Some(group);
        }
        let now = Instant::now();
        let mut found = self.found.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(kept) = *found
            && in_group(kept.process, group)
        {
            let starts = program_name(kept.process).is_none_or(|name| starts_programs(&name));
            if kept.again(group, starts, now) {
                return Some(kept.process);
            }
        }
        let processes = terminal_processes(&self.tty);
        let process = if of_login {
            program_of_group(&processes, group)
        } else {
            first_of_group(&processes, group)?
        };
        *found = Some(Found {
            group,
            process,
            at: now,
        });
        Some(process)
    }

    /// The names of the processes whose terminal this is, as the program's
    /// and the jobs' that it started, in the foreground, stopped or in the
    /// background: the foreground's group first, then by their ids. A
    /// process whose group cannot be read, as another user's, is in the
    /// foreground's when it leads it; a name that cannot be read is empty;
    /// a process that ended, whose parent has not looked at it yet, is left
    /// out.
    pub fn programs(&self) -> Vec<String> {
        let foreground = self.foreground_process_group();
        let mut processes = terminal_processes(&self.tty);
        // A process whose group cannot be read leads its group when its id
        // is the group's.
        processes.sort_by_key(|process| {
            let leads = Some(process.group) == foreground || Some(process.id) == foreground;
            (!leads, process.id)
        });
        processes.into_iter().map(|process| process.name).collect()
    }

    /// The working directory of the program in the terminal's foreground:
    /// [`Pty::foreground_process`]'s, as a shell's at its prompt, or a
    /// job's that it runs; none as [`Pty::foreground_program`] has none.
    pub fn foreground_directory(&self) -> Option<PathBuf> {
        working_directory(self.foreground_process()?)
    }

    /// The working directory of the terminal's shell, as the system tells
    /// it: its first process's, or, where that one's cannot be read, as a
    /// `login` of another user's, that of the shell that it runs, as
    /// [`shell_of`] finds it, past a wrapper that waits for it; none once
    /// they ended. A look at the terminal's processes, some microseconds.
    pub fn session_directory(&self) -> Option<PathBuf> {
        working_directory(self.pid)
            .or_else(|| working_directory(shell_of(&terminal_processes(&self.tty), self.pid)?))
    }

    /// The names that the programs in the terminal's foreground go by, as
    /// a program that runs under another's name is told apart: those of
    /// [`Pty::foreground_process_names`], each once.
    pub fn foreground_names(&self) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        for name in self.foreground_process_names().into_iter().flatten() {
            if !names.contains(&name) {
                names.push(name);
            }
        }
        names
    }

    /// The executable of the program in the terminal's foreground, by its
    /// path: [`Pty::foreground_process`]'s, as the system tells it, none
    /// where it does not, as of another user's.
    pub fn foreground_executable(&self) -> Option<PathBuf> {
        program_path(self.foreground_process()?)
    }

    /// The arguments of the program in the terminal's foreground, its name
    /// first, as it was started: [`Pty::foreground_process`]'s, whole, as
    /// those of an `ssh` tell its host. None of a program of more than
    /// [`MOST_FOREGROUND_ARGUMENTS`], whose rest would go unread, nor
    /// where [`Pty::foreground_program`] has none. Some microseconds: a
    /// look as the foreground's program changes, rather than at each
    /// output.
    pub fn foreground_arguments(&self) -> Vec<String> {
        let Some(process) = self.foreground_process() else {
            return Vec::new();
        };
        let arguments = arguments_of(process, MOST_FOREGROUND_ARGUMENTS + 1);
        if arguments.len() > MOST_FOREGROUND_ARGUMENTS {
            return Vec::new();
        }
        arguments
    }

    /// The names that each process of the terminal's foreground's group
    /// goes by, a list a process, the group's first first, then by their
    /// ids: its executable's file name, its first argument's, as a link
    /// names it, and, of an interpreter, its script's or its module's, as
    /// `node /opt/homebrew/bin/gemini` runs `gemini` and `python3 -m aider`
    /// runs `aider`, or of a shell, its script's, as `sh ~/bin/claude`; each once, empty ones left out, so that a process of
    /// no name that reads has none. The processes past [`MOST_NAMED`] have
    /// none either. It reads each process's arguments, which takes some
    /// microseconds a process: a look as the foreground's group changes,
    /// rather than at each output; none without a group.
    pub fn foreground_process_names(&self) -> Vec<Vec<String>> {
        let Some(group) = self.foreground_process_group() else {
            return Vec::new();
        };
        let mut processes: Vec<Process> = terminal_processes(&self.tty)
            .into_iter()
            .filter(|process| process.group == group || process.id == group)
            .collect();
        processes.sort_by_key(|process| (process.id != group, process.id));
        let mut named = Vec::with_capacity(processes.len());
        for (at, process) in processes.into_iter().enumerate() {
            let mut names: Vec<String> = Vec::new();
            if at < MOST_NAMED {
                let arguments = arguments(process.id);
                // An interpreter by its executable's name, or its first
                // argument's, as Python's framework runs `Python.app`'s
                // `Python`.
                let interpreter = is_interpreter(&process.name)
                    || arguments
                        .first()
                        .and_then(|first| file_name(first))
                        .is_some_and(|first| is_interpreter(&first));
                let script = if interpreter {
                    script_of(&arguments)
                } else if at_prompt(&process.name) {
                    match script::of_shell(&process.name, &arguments) {
                        Some(Script::File(path)) => Some(path),
                        _ => None,
                    }
                } else {
                    None
                };
                let candidates = [
                    Some(process.name.as_str()),
                    arguments.first().map(String::as_str),
                    script,
                ];
                for name in candidates.into_iter().flatten().filter_map(file_name) {
                    if !names.contains(&name) {
                        names.push(name);
                    }
                }
            }
            named.push(names);
        }
        named
    }
}

/// The most processes of the foreground's group whose names
/// [`Pty::foreground_process_names`] reads.
const MOST_NAMED: usize = 16;

/// The most arguments of a process that [`arguments`] reads: the program's
/// name, and those of an interpreter before its script's.
const MOST_ARGUMENTS: usize = 8;

/// The most arguments of a shell that [`Pty::foreground_runs_script`]
/// reads: its name, and its options before its script's.
const MOST_SHELL_ARGUMENTS: usize = 32;

/// The most arguments of a program that [`Pty::foreground_arguments`]
/// reads.
const MOST_FOREGROUND_ARGUMENTS: usize = 256;

/// The first arguments of the process `pid`, its program's name first, as
/// it was started, [`MOST_ARGUMENTS`] at most: none of another user's, or
/// one that ended.
fn arguments(pid: u32) -> Vec<String> {
    arguments_of(pid, MOST_ARGUMENTS)
}

/// The file name of `path`, a program's or a script's, as `gemini` of
/// `/opt/homebrew/bin/gemini`; none of an empty one.
fn file_name(path: &str) -> Option<String> {
    let name = Path::new(path).file_name()?.to_string_lossy().into_owned();
    (!name.is_empty()).then_some(name)
}

/// Whether the program `name` runs a script that names what runs, as
/// `node`, `python3.12` or `Python`, whatever its case.
fn is_interpreter(name: &str) -> bool {
    const INTERPRETERS: [&str; 7] = ["node", "nodejs", "bun", "deno", "python", "ruby", "perl"];
    let name = name.to_ascii_lowercase();
    INTERPRETERS.iter().any(|interpreter| {
        name.strip_prefix(interpreter).is_some_and(|rest| {
            rest.chars()
                .all(|character| character.is_ascii_digit() || character == '.')
        })
    })
}

/// The script, or the module after `-m`, that an interpreter's `arguments`
/// run, its own name first: the first argument that is not an option nor
/// an option's value, as `node -r dotenv/config agent.js` runs the last; a
/// runtime of subcommands, as `deno run` or `bun run`, the argument after
/// them; none of code given inline, as `python -c` takes.
fn script_of(arguments: &[String]) -> Option<&str> {
    // The options of the interpreters whose value follows them.
    const VALUED: [&str; 8] = [
        "-r",
        "--require",
        "--import",
        "--loader",
        "--experimental-loader",
        "--env-file",
        "-W",
        "-X",
    ];
    // Those of code given inline, of no script.
    const INLINE: [&str; 5] = ["-c", "-e", "--eval", "-p", "--print"];
    let mut rest = arguments.iter().skip(1).map(String::as_str);
    while let Some(argument) = rest.next() {
        match argument {
            "-m" => return rest.next(),
            "run" | "x" => continue,
            inline if INLINE.contains(&inline) => return None,
            valued if VALUED.contains(&valued) => {
                rest.next();
            }
            option if option.starts_with('-') => continue,
            script => return Some(script),
        }
    }
    None
}

/// The first arguments of the process `pid`, its program's name first, as
/// it was started, `most` at most: none of another user's, or one that
/// ended.
#[cfg(target_os = "macos")]
fn arguments_of(pid: u32, most: usize) -> Vec<String> {
    use std::sync::OnceLock;

    // The most bytes of a process's arguments and environment, which the
    // system bounds.
    static ROOM: OnceLock<usize> = OnceLock::new();
    let room = *ROOM.get_or_init(|| {
        let mut name = [libc::CTL_KERN, libc::KERN_ARGMAX];
        let mut most: libc::c_int = 0;
        let mut size = std::mem::size_of::<libc::c_int>();
        // SAFETY: `sysctl` writes at most `size` bytes into `most`, an
        // integer of that size.
        let read = unsafe {
            libc::sysctl(
                name.as_mut_ptr(),
                2,
                (&raw mut most).cast(),
                &raw mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        usize::try_from(most)
            .ok()
            .filter(|&most| read == 0 && most > 0)
            .unwrap_or(1 << 20)
    });
    let Ok(pid) = libc::c_int::try_from(pid) else {
        return Vec::new();
    };
    let mut name = [libc::CTL_KERN, libc::KERN_PROCARGS2, pid];
    let mut buffer = vec![0u8; room];
    let mut size = buffer.len();
    // SAFETY: `sysctl` writes at most `size` bytes into `buffer`, of that
    // size, and sets `size` to how many it wrote.
    let read = unsafe {
        libc::sysctl(
            name.as_mut_ptr(),
            3,
            buffer.as_mut_ptr().cast(),
            &raw mut size,
            std::ptr::null_mut(),
            0,
        )
    };
    if read != 0 {
        return Vec::new();
    }
    buffer.truncate(size);
    parse_procargs(&buffer, most)
}

/// The arguments of `KERN_PROCARGS2`'s `buffer`: their count, a native
/// integer, then the executable's path, the room after it of zeros, and
/// the arguments, each ended by a zero; `most` at most.
#[cfg(any(target_os = "macos", test))]
fn parse_procargs(buffer: &[u8], most: usize) -> Vec<String> {
    const COUNT: usize = std::mem::size_of::<libc::c_int>();
    let Some(count) = buffer
        .get(..COUNT)
        .and_then(|count| <[u8; COUNT]>::try_from(count).ok())
        .map(libc::c_int::from_ne_bytes)
        .and_then(|count| usize::try_from(count).ok())
    else {
        return Vec::new();
    };
    let rest = &buffer[COUNT..];
    // Past the executable's path and its zeros.
    let Some(path_end) = rest.iter().position(|&byte| byte == 0) else {
        return Vec::new();
    };
    let Some(start) = rest[path_end..].iter().position(|&byte| byte != 0) else {
        return Vec::new();
    };
    rest[path_end + start..]
        .split(|&byte| byte == 0)
        .take(count.min(most))
        .map(|argument| String::from_utf8_lossy(argument).into_owned())
        .collect()
}

/// The first arguments of the process `pid`, its program's name first, as
/// it was started, `most` at most, from `/proc`: none of one that ended.
#[cfg(not(target_os = "macos"))]
fn arguments_of(pid: u32, most: usize) -> Vec<String> {
    let Ok(line) = std::fs::read(format!("/proc/{pid}/cmdline")) else {
        return Vec::new();
    };
    // Each argument ends with a zero, an empty one too; a process of no
    // arguments, as one that ended, has none.
    let line = line.strip_suffix(&[0]).unwrap_or(&line);
    if line.is_empty() {
        return Vec::new();
    }
    line.split(|&byte| byte == 0)
        .take(most)
        .map(|argument| String::from_utf8_lossy(argument).into_owned())
        .collect()
}

/// A process of a terminal: its id, its group's and its name.
struct Process {
    id: u32,
    group: u32,
    /// Its parent's id; 0 where it cannot be read, as another user's.
    parent: u32,
    name: String,
}

/// The programs that run a program of a login shell's terminal of their
/// own, by their names, a login shell's `-` left out: `login`, and the
/// shells, which run the command of a popup.
const STARTERS: [&str; 17] = [
    "login", "bash", "sh", "zsh", "fish", "dash", "ksh", "mksh", "tcsh", "csh", "yash", "nu",
    "pwsh", "elvish", "xonsh", "osh", "ysh",
];

/// Whether `name`, a process's, is `login`'s or a shell's, which start the
/// program of a command, a login shell's `-` left out.
fn starts_programs(name: &str) -> bool {
    STARTERS.contains(&name.trim_start_matches('-'))
}

/// The process of the program that `processes` of the group `group` run,
/// from its first process, `group` itself, down from parent to child within
/// the group, past `login` and the shells, which start it, to the first
/// that is none of them, of the oldest child of each: the program that a
/// command of no job control runs, as `lazygit` of `zsh -c lazygit`, and
/// not a child of its own, as its `git fetch`; the last of them where none
/// is, as a shell that runs a command of its own.
fn program_of_group(processes: &[Process], group: u32) -> u32 {
    let mut at = group;
    // A chain of the group's processes, each once, as ids come round.
    for _ in 0..processes.len() {
        let starts = processes
            .iter()
            .find(|process| process.id == at)
            .is_none_or(|process| starts_programs(&process.name));
        if !starts {
            return at;
        }
        let Some(child) = processes
            .iter()
            .filter(|process| process.parent == at && process.group == group && process.id != at)
            .map(|process| process.id)
            .min()
        else {
            return at;
        };
        at = child;
    }
    at
}

/// The first of `processes` in the group `group`, whose first process
/// ended: of those that none of the group started, the oldest, as the ids
/// go; none of an empty group.
fn first_of_group(processes: &[Process], group: u32) -> Option<u32> {
    let within = |id: u32| {
        processes
            .iter()
            .any(|process| process.id == id && process.group == group)
    };
    processes
        .iter()
        .filter(|process| process.group == group && !within(process.parent))
        .map(|process| process.id)
        .min()
}

/// The shell of a terminal's `processes`, under its first process, `first`:
/// the first of the processes that lead their own groups, as a shell of
/// job control does, but `first`, whose parent leads none, as a job's
/// parent, the shell, or a nested shell's, does; by their ids, where more
/// than one.
fn shell_of(processes: &[Process], first: u32) -> Option<u32> {
    let leads = |id: u32| {
        id != first
            && processes
                .iter()
                .any(|process| process.id == id && process.group == id)
    };
    processes
        .iter()
        .filter(|process| leads(process.id) && !leads(process.parent))
        .map(|process| process.id)
        .min()
}

/// `proc_listpids`'s choice of the processes whose controlling terminal is
/// a device, which libc lacks: `PROC_TTY_ONLY` of `<sys/proc_info.h>`.
#[cfg(target_os = "macos")]
const PROC_TTY_ONLY: u32 = 3;

/// The most processes that a terminal's list takes.
const MOST_PROCESSES: usize = 4096;

/// The processes whose controlling terminal is `tty`, but those that
/// ended; none if the terminal is gone.
#[cfg(target_os = "macos")]
fn terminal_processes(tty: &Path) -> Vec<Process> {
    use std::os::unix::fs::MetadataExt;

    let Some(device) = std::fs::metadata(tty)
        .ok()
        .and_then(|metadata| u32::try_from(metadata.rdev()).ok())
    else {
        return Vec::new();
    };
    let mut ids: Vec<libc::c_int> = vec![0; 64];
    loop {
        let Ok(size) = libc::c_int::try_from(ids.len() * std::mem::size_of::<libc::c_int>()) else {
            return Vec::new();
        };
        // SAFETY: `proc_listpids` writes at most `size` bytes into `ids`,
        // a buffer of that size, and returns how many it wrote.
        let written =
            unsafe { libc::proc_listpids(PROC_TTY_ONLY, device, ids.as_mut_ptr().cast(), size) };
        let Ok(written) = usize::try_from(written) else {
            return Vec::new();
        };
        let count = written / std::mem::size_of::<libc::c_int>();
        // A full buffer may have left some out: a larger one, then.
        if count < ids.len() || ids.len() >= MOST_PROCESSES {
            ids.truncate(count);
            break;
        }
        ids.resize(ids.len() * 2, 0);
    }
    ids.into_iter()
        .filter_map(|id| u32::try_from(id).ok().filter(|&id| id != 0))
        .filter_map(|id| {
            // Another user's process tells its path alone; one that ended,
            // whose parent has not looked at it yet, tells neither.
            let (info, name) = (bsd_info(id), program_name(id));
            if info.is_none() && name.is_none() {
                return None;
            }
            Some(Process {
                id,
                group: info.map_or(0, |info| info.pbi_pgid),
                parent: info.map_or(0, |info| info.pbi_ppid),
                name: name.unwrap_or_default(),
            })
        })
        .collect()
}

/// `proc_listpids`'s choice of a process's children, which libc lacks:
/// `PROC_PPID_ONLY` of `<sys/proc_info.h>`.
#[cfg(target_os = "macos")]
const PROC_PPID_ONLY: u32 = 6;

/// The most processes that [`descendants`] looks at the children of.
#[cfg(target_os = "macos")]
const MOST_PARENTS: usize = 512;

/// The processes that the processes `of` started, and those that they
/// started in turn, whatever their terminals, `of` left out.
#[cfg(target_os = "macos")]
fn descendants(of: &[u32]) -> Vec<u32> {
    let mut found = of.to_vec();
    let mut at = 0;
    let mut children: Vec<libc::c_int> = vec![0; 1024];
    let size = std::mem::size_of_val(&children[..]) as libc::c_int;
    while at < found.len().min(MOST_PARENTS) {
        // SAFETY: `proc_listpids` writes at most `size` bytes into
        // `children`, a buffer of that size, and returns how many it wrote.
        let written = unsafe {
            libc::proc_listpids(
                PROC_PPID_ONLY,
                found[at],
                children.as_mut_ptr().cast(),
                size,
            )
        };
        let count = usize::try_from(written).unwrap_or(0) / std::mem::size_of::<libc::c_int>();
        for &child in &children[..count] {
            if let Ok(child) = u32::try_from(child)
                && child != 0
                && !found.contains(&child)
            {
                found.push(child);
            }
        }
        at += 1;
    }
    found.split_off(of.len())
}

/// The processes that the processes `of` started, and those that they
/// started in turn, whatever their terminals, `of` left out, from `/proc`.
#[cfg(not(target_os = "macos"))]
fn descendants(of: &[u32]) -> Vec<u32> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    let parents: Vec<(u32, u32)> = entries
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .filter_map(|id| {
            let stat = std::fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
            // The parent is the second field after the name, which can hold
            // spaces and brackets.
            let fields = &stat[stat.rfind(')')? + 1..];
            Some((id, fields.split_whitespace().nth(1)?.parse().ok()?))
        })
        .collect();
    let mut found = of.to_vec();
    let mut at = 0;
    while at < found.len() {
        for &(id, parent) in &parents {
            if parent == found[at] && !found.contains(&id) {
                found.push(id);
            }
        }
        at += 1;
    }
    found.split_off(of.len())
}

/// Whether the settings of the terminal of `descriptor` hide what is typed,
/// as [`Pty::hides_input`] tells: no echo of the line discipline, in
/// canonical mode.
fn settings_hide_input(descriptor: &impl AsRawFd) -> bool {
    // SAFETY: the struct is plain data, which zeros make valid.
    let mut settings: libc::termios = unsafe { std::mem::zeroed() };
    // SAFETY: a descriptor that the caller holds open through the call, and
    // a struct that `tcgetattr` fills in.
    if unsafe { libc::tcgetattr(descriptor.as_raw_fd(), &mut settings) } != 0 {
        return false;
    }
    settings.c_lflag & libc::ECHO == 0 && settings.c_lflag & libc::ICANON != 0
}

/// Whether `path` names a pseudo-terminal's device as the system names
/// them, `/dev/ttys<n>` on macOS, `/dev/pts/<n>` elsewhere, and no other
/// device, such as a serial line's, which an open may wait on or reset.
fn is_terminal_path(path: &Path) -> bool {
    let prefix = if cfg!(target_os = "macos") {
        "/dev/ttys"
    } else {
        "/dev/pts/"
    };
    path.to_str()
        .and_then(|path| path.strip_prefix(prefix))
        .is_some_and(|number| {
            (1..=6).contains(&number.len()) && number.bytes().all(|byte| byte.is_ascii_digit())
        })
}

/// Whether the terminal of the device at `path`, another program's such as
/// one of tmux's panes, hides what is typed, as [`Pty::hides_input`] tells
/// of a PTY's: the device opened for its settings alone, never made the
/// caller's controlling terminal, and closed at once, as a terminal that a
/// descriptor holds open does not end for its owner when its program does.
/// False of a path that is not a pseudo-terminal's device, of a device of
/// another user's, and of one that cannot be opened.
pub fn terminal_hides_input(path: &Path) -> bool {
    use std::os::unix::fs::{FileTypeExt, MetadataExt, OpenOptionsExt};

    if !is_terminal_path(path) {
        return false;
    }
    let Ok(file) = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK | libc::O_CLOEXEC)
        .open(path)
    else {
        return false;
    };
    // SAFETY: `getuid` reads the process's own user, and cannot fail.
    let user = unsafe { libc::getuid() };
    let own_terminal = file
        .metadata()
        .is_ok_and(|metadata| metadata.file_type().is_char_device() && metadata.uid() == user);
    // SAFETY: `isatty` only looks at a descriptor that `file` holds open.
    own_terminal && unsafe { libc::isatty(file.as_raw_fd()) } == 1 && settings_hide_input(&file)
}

/// The process group of the process `pid`: none of one that ended, or of
/// a number that is no process's.
pub fn process_group(pid: u32) -> Option<u32> {
    let pid = libc::pid_t::try_from(pid).ok().filter(|&pid| pid > 0)?;
    // SAFETY: `getpgid` only reads the process table.
    let group = unsafe { libc::getpgid(pid) };
    u32::try_from(group).ok().filter(|&group| group > 0)
}

/// Whether the process `pid` is still in the process group `group`.
#[cfg(target_os = "macos")]
fn in_group(pid: u32, group: u32) -> bool {
    bsd_info(pid).is_some_and(|info| info.pbi_pgid == group)
}

/// Whether the process `pid` is still in the process group `group`.
#[cfg(not(target_os = "macos"))]
fn in_group(pid: u32, group: u32) -> bool {
    process_group(pid) == Some(group)
}

/// Whether the process `pid` is there, another user's too: not one that
/// ended, once its parent looked at it.
fn is_there(pid: u32) -> bool {
    let Some(pid) = libc::pid_t::try_from(pid).ok().filter(|&pid| pid > 0) else {
        return false;
    };
    // SAFETY: `kill` of no signal sends nothing, and tells alone whether the
    // process is there.
    let told = unsafe { libc::kill(pid, 0) };
    told == 0 || IoError::last_os_error().raw_os_error() == Some(libc::EPERM)
}

/// Whether the process `pid` reads a terminal, or another device, as its
/// input, rather than a file, a pipe or a socket; so of one that cannot be
/// looked at, as another user's.
#[cfg(target_os = "macos")]
fn reads_terminal(pid: u32) -> bool {
    /// `PROC_PIDFDVNODEINFO` of `<sys/proc_info.h>`, and what it writes,
    /// `struct vnode_fdinfo`, which libc lacks: the fields of its `struct
    /// proc_fileinfo`, then its `struct vnode_info`.
    const PROC_PIDFDVNODEINFO: libc::c_int = 1;
    #[repr(C)]
    struct VnodeFdInfo {
        open_flags: u32,
        status: u32,
        offset: libc::off_t,
        kind: i32,
        guard_flags: u32,
        vnode: libc::vnode_info,
    }
    let Ok(pid) = libc::c_int::try_from(pid) else {
        return true;
    };
    // SAFETY: the struct is plain data, which zeros make valid.
    let mut info: VnodeFdInfo = unsafe { std::mem::zeroed() };
    let size = size_of::<VnodeFdInfo>();
    // SAFETY: `proc_pidfdinfo` writes at most `size` bytes into `info`, a
    // struct of that size, and returns how many it wrote.
    let written = unsafe {
        libc::proc_pidfdinfo(
            pid,
            0,
            PROC_PIDFDVNODEINFO,
            (&raw mut info).cast(),
            size as libc::c_int,
        )
    };
    if usize::try_from(written).is_ok_and(|written| written >= size) {
        return info.vnode.vi_stat.vst_mode & libc::S_IFMT == libc::S_IFCHR;
    }
    // A pipe or a socket is no file of a file system.
    matches!(
        IoError::last_os_error().raw_os_error(),
        Some(libc::EPERM | libc::ESRCH)
    )
}

/// Whether the process `pid` reads a terminal, or another device, as its
/// input, rather than a file, a pipe or a socket; so of one that cannot be
/// looked at, as another user's.
#[cfg(not(target_os = "macos"))]
fn reads_terminal(pid: u32) -> bool {
    use std::os::unix::fs::FileTypeExt;

    std::fs::metadata(format!("/proc/{pid}/fd/0"))
        .map_or(true, |input| input.file_type().is_char_device())
}

/// The BSD information of the process `pid`, as its group: none for
/// another user's process, or one that ended.
#[cfg(target_os = "macos")]
fn bsd_info(pid: u32) -> Option<libc::proc_bsdinfo> {
    let pid = libc::c_int::try_from(pid).ok()?;
    // SAFETY: the struct is plain data, which zeros make valid.
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_bsdinfo>();
    // SAFETY: `proc_pidinfo` writes at most `size` bytes into `info`, a
    // struct of that size, and returns how many it wrote.
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDTBSDINFO,
            0,
            (&raw mut info).cast(),
            libc::c_int::try_from(size).ok()?,
        )
    };
    (usize::try_from(written).ok()? >= size).then_some(info)
}

/// The processes whose controlling terminal is `tty`, but those that
/// ended, from `/proc`; none if the terminal is gone.
#[cfg(not(target_os = "macos"))]
fn terminal_processes(tty: &Path) -> Vec<Process> {
    use std::os::unix::fs::MetadataExt;

    let Ok(metadata) = std::fs::metadata(tty) else {
        return Vec::new();
    };
    // The terminal's device as `/proc/<pid>/stat` writes it, as the kernel
    // encodes a device's number.
    let (major, minor) = (libc::major(metadata.rdev()), libc::minor(metadata.rdev()));
    let device =
        u64::from(minor & 0xff) | (u64::from(major) << 8) | (u64::from(minor & !0xff) << 12);
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    entries
        .filter_map(|entry| entry.ok()?.file_name().to_str()?.parse::<u32>().ok())
        .filter_map(|id| {
            let stat = std::fs::read_to_string(format!("/proc/{id}/stat")).ok()?;
            // The fields after the name, which can hold spaces and brackets.
            let fields: Vec<&str> = stat[stat.rfind(')')? + 1..].split_whitespace().collect();
            let (state, parent, group, tty) = (
                fields.first()?,
                fields.get(1)?,
                fields.get(2)?,
                fields.get(4)?,
            );
            if *state == "Z" || tty.parse::<u64>().ok()? != device {
                return None;
            }
            Some(Process {
                id,
                group: group.parse().ok()?,
                parent: parent.parse().unwrap_or(0),
                name: program_name(id).unwrap_or_default(),
            })
        })
        .take(MOST_PROCESSES)
        .collect()
}

/// The working directory of the process `pid`.
#[cfg(target_os = "macos")]
fn working_directory(pid: u32) -> Option<PathBuf> {
    let pid = libc::c_int::try_from(pid).ok()?;
    // SAFETY: the struct is plain data, which zeros make valid.
    let mut info: libc::proc_vnodepathinfo = unsafe { std::mem::zeroed() };
    let size = std::mem::size_of::<libc::proc_vnodepathinfo>();
    // SAFETY: `proc_pidinfo` writes at most `size` bytes into `info`, a
    // struct of that size, and returns how many it wrote.
    let written = unsafe {
        libc::proc_pidinfo(
            pid,
            libc::PROC_PIDVNODEPATHINFO,
            0,
            (&raw mut info).cast(),
            libc::c_int::try_from(size).ok()?,
        )
    };
    if usize::try_from(written).ok()? < size {
        return None;
    }
    // The path, which ends at its first nul, in the rows that libc gives it.
    let path: Vec<u8> = info
        .pvi_cdir
        .vip_path
        .iter()
        .flatten()
        .map(|&byte| byte as u8)
        .take_while(|&byte| byte != 0)
        .collect();
    (!path.is_empty()).then(|| PathBuf::from(OsString::from_vec(path)))
}

/// The working directory of the process `pid`.
#[cfg(not(target_os = "macos"))]
fn working_directory(pid: u32) -> Option<PathBuf> {
    std::fs::read_link(format!("/proc/{pid}/cwd")).ok()
}

/// The path of the executable of the process `pid`.
#[cfg(target_os = "macos")]
fn program_path(pid: u32) -> Option<PathBuf> {
    let mut path = vec![0u8; libc::PROC_PIDPATHINFO_MAXSIZE as usize];
    let pid = libc::c_int::try_from(pid).ok()?;
    // SAFETY: `proc_pidpath` writes at most the buffer's size into it, and
    // returns how many bytes it wrote, or 0 on failure.
    let length = unsafe { libc::proc_pidpath(pid, path.as_mut_ptr().cast(), path.len() as u32) };
    path.truncate(usize::try_from(length).ok().filter(|&length| length > 0)?);
    Some(PathBuf::from(OsString::from_vec(path)))
}

/// The path of the executable of the process `pid`, none of one that
/// ended, of another user's, or whose file is gone.
#[cfg(not(target_os = "macos"))]
fn program_path(pid: u32) -> Option<PathBuf> {
    let path = std::fs::read_link(format!("/proc/{pid}/exe")).ok()?;
    // A file that was removed or replaced reads as its old path and a mark.
    (!path.as_os_str().as_bytes().ends_with(b" (deleted)")).then_some(path)
}

/// The file name of the executable of the process `pid`.
#[cfg(target_os = "macos")]
fn program_name(pid: u32) -> Option<String> {
    Some(
        program_path(pid)?
            .file_name()?
            .to_string_lossy()
            .into_owned(),
    )
}

/// The most that [`named_after_exec`] waits for the kernel to name a new
/// process of its program.
#[cfg(not(target_os = "macos"))]
const NAMED_WITHIN: Duration = Duration::from_millis(100);

/// Waits until the kernel names the process `pid`, which a spawn just
/// started, of the program at `path` that it runs: Linux closes the
/// descriptors marked closed on exec, which ends the spawn, before it gives
/// the process its new name, so that a look in between reads the name of
/// the thread that forked it, as a program other than a shell. Waits while
/// the process has the forking thread's name, as a program that runs
/// another at once, such as a shell's `-c` of one command, has neither
/// name by then; not at all where the program's file name, cut to 15 bytes
/// as the kernel cuts it, is that name. Of [`NAMED_WITHIN`] at most.
#[cfg(not(target_os = "macos"))]
fn named_after_exec(pid: u32, path: &Path) {
    fn trimmed(name: &[u8]) -> &[u8] {
        name.strip_suffix(b"\n").unwrap_or(name)
    }
    let Ok(forking) = std::fs::read("/proc/thread-self/comm") else {
        return;
    };
    let forking = trimmed(&forking);
    let program = path.file_name().map_or(&[][..], OsStr::as_bytes);
    if forking == &program[..program.len().min(15)] {
        return;
    }
    let deadline = Instant::now() + NAMED_WITHIN;
    while let Ok(name) = std::fs::read(format!("/proc/{pid}/comm"))
        && trimmed(&name) == forking
        && Instant::now() < deadline
    {
        std::thread::yield_now();
    }
}

/// On macOS, a look reads the process's executable's path, not a name
/// that the kernel keeps apart.
#[cfg(target_os = "macos")]
fn named_after_exec(_pid: u32, _path: &Path) {}

/// The name of the process `pid`, as the kernel keeps it: its executable's
/// file name, cut to 15 bytes, which an upgrade of the executable leaves as
/// it was.
#[cfg(not(target_os = "macos"))]
fn program_name(pid: u32) -> Option<String> {
    let name = std::fs::read_to_string(format!("/proc/{pid}/comm")).ok()?;
    Some(name.trim_end_matches('\n').to_owned())
}

impl Drop for Pty {
    fn drop(&mut self) {
        let Some(mut child) = self.child.take() else {
            return;
        };
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        // SAFETY: `getpgrp` only reads this process's group.
        let own = unsafe { libc::getpgrp() } as u32;
        let program = child.id();
        // The terminal's foreground: a job's own group, or the program's,
        // which also holds what the program runs without job control, such
        // as `login`'s shell as it starts or a popup's command; never this
        // process's own group, which a mistaken id would hang up.
        let foreground = self
            .foreground_process_group()
            .filter(|&group| group != own);
        let tty = self.tty.clone();
        let starting = hang_up(
            program,
            foreground,
            self.login,
            || past_login(&tty, program),
            |target| {
                // SAFETY: sending SIGHUP touches no memory. The program
                // has not been waited for, so its id, and its group's, are
                // still its own.
                unsafe { libc::kill(target, libc::SIGHUP) };
            },
        );
        let starting = starting.then_some(tty);
        // Without a thread, the program stays a zombie until the app ends.
        let _ = std::thread::Builder::new()
            .name("pty-wait".into())
            .spawn(move || {
                if let Some(tty) = starting {
                    hang_up_its_shell(&mut child, &tty);
                }
                child.wait()
            });
    }
}

/// Hangs up a dropped terminal's `program`, of `send`, which takes a
/// process's id or a group's negated, and the job in its foreground,
/// `foreground`. Whether `program`, `login` where `login` says so, still
/// starts the shell in its own group, as `past` tells: a look before the
/// signals, so that a shell that it starts between the look and the
/// signals takes them, and one that it starts after, the thread that
/// waits for it, while `login` keeps SIGHUP ignored as it starts.
fn hang_up(
    program: u32,
    foreground: Option<u32>,
    login: bool,
    past: impl FnOnce() -> bool,
    mut send: impl FnMut(libc::pid_t),
) -> bool {
    let starting = login && foreground == Some(program) && !past();
    match foreground {
        // The program's own group, the program in it: one signal each.
        Some(group) if group == program => send(-(group as libc::pid_t)),
        Some(job) => {
            send(program as libc::pid_t);
            send(-(job as libc::pid_t));
        }
        None => send(program as libc::pid_t),
    }
    starting
}

/// How long a dropped terminal's `login` is looked at for the shell that
/// it starts, at most.
const HANG_UP_WITHIN: Duration = Duration::from_secs(5);

/// How often `login` is looked at meanwhile.
const HANG_UP_EVERY: Duration = Duration::from_millis(20);

/// Hangs up, once, the shell that `login`, `child`, starts in its group
/// after the terminal `tty` closed, as it comes, until `login` ends, for
/// [`HANG_UP_WITHIN`] at most. Its process takes no hang-up before it runs
/// the shell, while `login` keeps SIGHUP ignored; one signal after, as a
/// terminal's close sends.
fn hang_up_its_shell(child: &mut Child, tty: &Path) {
    let program = child.id();
    let start = Instant::now();
    loop {
        std::thread::sleep(HANG_UP_EVERY);
        if !matches!(child.try_wait(), Ok(None)) {
            return;
        }
        if start.elapsed() >= HANG_UP_WITHIN {
            eprintln!(
                "lokyr: the login of a closed terminal, process {program}, started no shell \
                 within {} s; a shell that it starts later waits to open the terminal",
                HANG_UP_WITHIN.as_secs()
            );
            return;
        }
        if past_login(tty, program) {
            // SAFETY: sending SIGHUP touches no memory. `login`, which
            // leads the group, has not been waited for, so the group's id
            // is still its own.
            unsafe { libc::kill(-(program as libc::pid_t), libc::SIGHUP) };
            return;
        }
    }
}

/// Whether `login`, the process `program` of the terminal `tty`, runs its
/// shell: a process of its group but itself that runs another program than
/// `login`'s own.
fn past_login(tty: &Path, program: u32) -> bool {
    terminal_processes(tty)
        .iter()
        .any(|process| process.group == program && process.id != program && process.name != "login")
}

/// How a process that `status` describes ended.
fn exit(status: ExitStatus) -> Exit {
    match (status.code(), status.signal()) {
        (Some(code), _) => Exit::Code(code),
        (None, Some(signal)) => Exit::Signal(signal),
        (None, None) => unreachable!("a process that was waited for exited or was signalled"),
    }
}

/// The errno with which macOS's kernel asks itself to open a device again:
/// it reaches the caller of `open` at times when several processes open
/// `/dev/ptmx` at once, and opening again succeeds.
const EREDRIVEOPEN: i32 = -6;

/// How many times to open again when the kernel gives [`EREDRIVEOPEN`].
const REDRIVE_TRIES: usize = 1000;

/// How many times to open again, a millisecond apart, a device that the
/// system says is not configured, as a terminal's slave can be for a
/// moment while several processes open terminals at once.
const NOT_READY_TRIES: usize = 200;

/// The descriptor that `attempt` opens, trying again while the kernel asks
/// to, [`EREDRIVEOPEN`], at once, and while the device is not configured
/// yet, `ENXIO`, a millisecond later, each a bounded number of times; any
/// other error at once.
fn opened(mut attempt: impl FnMut() -> std::io::Result<OwnedFd>) -> std::io::Result<OwnedFd> {
    let (mut redrives, mut not_ready) = (0, 0);
    loop {
        let error = match attempt() {
            Ok(fd) => return Ok(fd),
            Err(error) => error,
        };
        match error.raw_os_error() {
            Some(EREDRIVEOPEN) if redrives < REDRIVE_TRIES => {
                redrives += 1;
                std::thread::yield_now();
            }
            Some(libc::ENXIO) if not_ready < NOT_READY_TRIES => {
                not_ready += 1;
                std::thread::sleep(std::time::Duration::from_millis(1));
            }
            _ => return Err(error),
        }
    }
}

/// Opens a pseudo-terminal of `size`, and returns its master, its slave,
/// neither inherited across exec, and the slave's path. The master does not
/// block, for its readers and writers to wait on it with `poll`; the slave
/// does, as programs expect of their standard input.
///
/// `openpty` would do it in one call, but it closes the descriptors on exec
/// only after opening them, so that a fork elsewhere in the meantime can
/// inherit them, and it gives up on [`EREDRIVEOPEN`] and on a slave that is
/// not ready. Each step here is safe to run on several threads at once.
fn open(size: Size) -> std::io::Result<(OwnedFd, OwnedFd, PathBuf)> {
    let flags = libc::O_RDWR | libc::O_NOCTTY | libc::O_CLOEXEC;
    let open = |path: &CStr, more: libc::c_int| {
        opened(|| {
            // SAFETY: `path` is a terminated string.
            let fd = unsafe { libc::open(path.as_ptr(), flags | more) };
            if fd == -1 {
                return Err(IoError::last_os_error());
            }
            // SAFETY: `open` returned a descriptor that belongs to no one
            // else.
            Ok(unsafe { OwnedFd::from_raw_fd(fd) })
        })
    };
    let master = open(c"/dev/ptmx", libc::O_NONBLOCK)?;
    // SAFETY: both act on the master, which `master` owns.
    unsafe {
        if libc::grantpt(master.as_raw_fd()) == -1 || libc::unlockpt(master.as_raw_fd()) == -1 {
            return Err(IoError::last_os_error());
        }
    }
    let tty = tty_name(&master)?;
    let path = CString::new(tty.as_os_str().as_bytes())
        .map_err(|_| IoError::from(ErrorKind::InvalidData))?;
    // Without O_NOCTTY, opening the slave would make it the app's own
    // controlling terminal, when the app leads a session without one.
    let slave = open(&path, 0)?;
    let window = winsize(size);
    // SAFETY: `TIOCSWINSZ` reads a `winsize`, which `window` is.
    if unsafe { libc::ioctl(master.as_raw_fd(), libc::TIOCSWINSZ, &window) } == -1 {
        return Err(IoError::last_os_error());
    }
    Ok((master, slave, tty))
}

fn winsize(size: Size) -> libc::winsize {
    libc::winsize {
        ws_row: size.rows,
        ws_col: size.cols,
        ws_xpixel: size.width,
        ws_ypixel: size.height,
    }
}

#[cfg(target_os = "macos")]
unsafe extern "C" {
    /// Writes the path of the slave of the pseudo-terminal whose master is
    /// `fd` to `buf`, `buflen` bytes at most: in macOS's libc since 10.13.4,
    /// though the `libc` crate does not declare it there.
    fn ptsname_r(fd: libc::c_int, buf: *mut libc::c_char, buflen: libc::size_t) -> libc::c_int;
}

#[cfg(not(target_os = "macos"))]
use libc::ptsname_r;

/// The path of the slave of the pseudo-terminal whose master is `master`.
fn tty_name(master: &OwnedFd) -> std::io::Result<PathBuf> {
    let mut name = [0 as libc::c_char; 128];
    // SAFETY: `ptsname_r` writes at most `name.len()` bytes, a terminated
    // string when it succeeds.
    let failed = unsafe { ptsname_r(master.as_raw_fd(), name.as_mut_ptr(), name.len()) };
    match failed {
        0 => {}
        // macOS returns -1 and sets errno; glibc returns the error.
        -1 => return Err(IoError::last_os_error()),
        error => return Err(IoError::from_raw_os_error(error)),
    }
    // SAFETY: `ptsname_r` succeeded, so `name` holds a terminated string.
    let name = unsafe { CStr::from_ptr(name.as_ptr()) };
    Ok(PathBuf::from(OsStr::from_bytes(name.to_bytes())))
}

/// The directories that `execvp` looks for a program in without a `PATH`:
/// the system's.
#[cfg(target_os = "macos")]
const DEFAULT_PATH: &str = "/usr/bin:/bin";
#[cfg(not(target_os = "macos"))]
const DEFAULT_PATH: &str = "/bin:/usr/bin";

/// Where `program` is: itself, if it names a path, as a name with a `/`
/// does; otherwise the first file of that name that this user can execute
/// in the directories of `path`, or of [`DEFAULT_PATH`] without one, as
/// `execvp` looks for it, those that are relative, the empty one included,
/// in the child's `working_directory`, made absolute, as the child runs the
/// program from there. It fails as `execvp` does: with `EACCES` if a file
/// of that name could not be executed, or, off macOS, a directory on the
/// way could not be searched, which macOS's `execvp` passes over; off
/// macOS, with the first error other than those that glibc's passes over,
/// as a loop of links; and with `ENOENT` otherwise.
fn find_program(
    program: &Path,
    path: Option<&OsStr>,
    working_directory: &Path,
) -> std::io::Result<PathBuf> {
    let name = program.as_os_str();
    if name.as_bytes().contains(&b'/') {
        return Ok(program.to_owned());
    }
    let mut denied = false;
    if !name.is_empty() {
        let working_directory = std::path::absolute(working_directory)?;
        for dir in std::env::split_paths(path.unwrap_or(OsStr::new(DEFAULT_PATH))) {
            let candidate = working_directory.join(dir).join(program);
            match std::fs::metadata(&candidate) {
                Ok(metadata) if metadata.is_file() && executable(&candidate, &metadata) => {
                    return Ok(candidate);
                }
                // A file that cannot be executed, or a directory, which
                // `execve` refuses with `EACCES`.
                Ok(_) => denied = true,
                // A directory on the way that cannot be searched: `EACCES`
                // with glibc's `execvp`, while macOS's tells it only of a
                // file that is there.
                Err(error) if error.kind() == ErrorKind::PermissionDenied => {
                    denied |= cfg!(not(target_os = "macos"));
                }
                // glibc's `execvp` goes on past these errors alone, and
                // stops at the others; macOS's passes over them all.
                Err(error)
                    if cfg!(not(target_os = "macos"))
                        && !matches!(
                            error.raw_os_error(),
                            Some(
                                libc::ENOENT
                                    | libc::ESTALE
                                    | libc::ENOTDIR
                                    | libc::ENODEV
                                    | libc::ETIMEDOUT
                            )
                        ) =>
                {
                    return Err(error);
                }
                Err(_) => {}
            }
        }
    }
    Err(IoError::from_raw_os_error(if denied {
        libc::EACCES
    } else {
        libc::ENOENT
    }))
}

/// Whether this user can execute the file at `path`, whose `metadata`
/// these are: it has an execute bit, which `execve` asks for whatever an
/// ACL grants, and `access` lets this user execute it.
fn executable(path: &Path, metadata: &std::fs::Metadata) -> bool {
    use std::os::unix::fs::PermissionsExt;
    let Ok(name) = CString::new(path.as_os_str().as_bytes()) else {
        return false;
    };
    // SAFETY: `name` is a C string that lives through the call, which only
    // looks at the file.
    metadata.permissions().mode() & 0o111 != 0
        && unsafe { libc::access(name.as_ptr(), libc::X_OK) == 0 }
}

/// How a working directory is opened: to be entered, not read, so that a
/// directory that can be searched but not listed is entered, as `chdir`
/// enters it, and a path that is not a directory fails at once, a FIFO's
/// too, rather than wait for a writer.
#[cfg(target_os = "macos")]
const SEARCH: libc::c_int = libc::O_SEARCH;
#[cfg(not(target_os = "macos"))]
const SEARCH: libc::c_int = libc::O_PATH | libc::O_DIRECTORY;

/// Opens the directory at `path`, for the child to enter.
fn open_directory(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(SEARCH)
        .open(path)
}

/// Enters the directory that `fd` holds open, in the child, between fork
/// and exec, as `fchdir` is async-signal-safe.
fn enter(fd: std::os::fd::RawFd) -> std::io::Result<()> {
    // SAFETY: `fchdir` changes only the process's working directory, to the
    // directory that `fd`, open in the parent too, holds.
    if unsafe { libc::fchdir(fd) } == -1 {
        return Err(IoError::last_os_error());
    }
    Ok(())
}

/// The descriptors that a process can have open, as its soft limit says,
/// 65 536 at most, read in the parent, as `getrlimit` is not
/// async-signal-safe.
fn descriptor_limit() -> libc::c_int {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes the limits into `limit`.
    if unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit) } == -1 {
        return 1024;
    }
    libc::c_int::try_from(limit.rlim_cur.min(1 << 16)).unwrap_or(1 << 16)
}

/// An entry of the list of the descriptors that the child has open: macOS
/// lists them, and Linux marks them in one call, with no list.
#[cfg(target_os = "macos")]
type Listed = libc::proc_fdinfo;
#[cfg(not(target_os = "macos"))]
type Listed = ();

/// Room for the list of the descriptors that the child has open, which it
/// asks for between fork and exec, where it cannot allocate. Without a
/// buffer, macOS tells the room for every slot of the process's table of
/// descriptors and 20 more, so for the open ones, which take a slot each;
/// the table grows with the highest descriptor opened, and does not shrink.
/// 64 more, as other threads can open some before the fork, and a list
/// that fills up falls back on marking each descriptor in turn.
#[cfg(target_os = "macos")]
fn descriptor_list() -> Vec<Listed> {
    // SAFETY: without a buffer, `proc_pidinfo` tells how many bytes the
    // list of the process's open descriptors may take, and writes nothing.
    let bytes = unsafe {
        libc::proc_pidinfo(
            libc::getpid(),
            libc::PROC_PIDLISTFDS,
            0,
            std::ptr::null_mut(),
            0,
        )
    };
    let slots = usize::try_from(bytes).unwrap_or(0) / size_of::<Listed>();
    let none = libc::proc_fdinfo {
        proc_fd: 0,
        proc_fdtype: 0,
    };
    vec![none; slots + 64]
}

/// No list: Linux marks the descriptors in one call.
#[cfg(not(target_os = "macos"))]
fn descriptor_list() -> Vec<Listed> {
    Vec::new()
}

/// Marks every descriptor from 3 on closed on exec, in the child between
/// fork and exec, so that the program inherits none that this process did
/// without the mark, as one that a launcher or a CI runner leaves open:
/// the program has the terminal alone. Marked rather than closed, so that
/// `std`'s pipe, which tells the parent that exec failed, works until the
/// exec. Linux marks them in one call, and macOS marks those that the
/// system lists into `listed`, so that a spawn costs no more with a soft
/// limit of millions; where the call fails, as on a kernel without it or
/// without `CLOSE_RANGE_CLOEXEC`, before 5.11, or under a filter that
/// denies it, or with more open than the list has room for, each
/// descriptor below `limit` is marked in turn.
///
/// It runs between fork and exec, so it calls only async-signal-safe
/// functions: `fcntl`, `getpid`, Linux's `close_range` system call and
/// macOS's `proc_pidinfo`, which only wraps a system call.
fn close_inherited(limit: libc::c_int, listed: &mut [Listed]) {
    #[cfg(target_os = "macos")]
    {
        let room = libc::c_int::try_from(size_of_val(listed)).unwrap_or(libc::c_int::MAX);
        // SAFETY: `proc_pidinfo` writes the list of the process's open
        // descriptors into `listed`, `proc_fdinfo` entries, as many as its
        // bytes have room for, and returns how many bytes it wrote, or 0
        // if it failed.
        let bytes = unsafe {
            libc::proc_pidinfo(
                libc::getpid(),
                libc::PROC_PIDLISTFDS,
                0,
                listed.as_mut_ptr().cast(),
                room,
            )
        };
        if !mark_listed(bytes, listed, mark_closed_on_exec) {
            mark_each(limit, mark_closed_on_exec);
        }
    }
    #[cfg(target_os = "linux")]
    {
        let _ = listed;
        // SAFETY: `close_range` with `CLOSE_RANGE_CLOEXEC` only marks the
        // process's descriptors from 3 on.
        let result = unsafe {
            libc::syscall(
                libc::SYS_close_range,
                3,
                libc::c_uint::MAX,
                libc::CLOSE_RANGE_CLOEXEC,
            )
        };
        mark_unless_ranged(result, limit, mark_closed_on_exec);
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux")))]
    {
        let _ = listed;
        mark_each(limit, mark_closed_on_exec);
    }
}

/// Marks, with `mark`, each descriptor from 3 to `limit` in turn, unless
/// `result`, what Linux's `close_range` returned, tells that it marked them
/// all: where it fails, with `ENOSYS` on a kernel without it, `EINVAL` on
/// one without `CLOSE_RANGE_CLOEXEC`, or what a filter that denies it says.
#[cfg(any(target_os = "linux", test))]
fn mark_unless_ranged(result: libc::c_long, limit: libc::c_int, mark: impl FnMut(libc::c_int)) {
    if result != 0 {
        mark_each(limit, mark);
    }
}

/// Marks, with `mark`, the descriptors from 3 on that the first `bytes`
/// bytes of `listed` hold, which `proc_pidinfo` wrote, and tells whether
/// the list was whole: some written, and room left, as a full list may
/// have left descriptors out.
#[cfg(target_os = "macos")]
fn mark_listed(bytes: libc::c_int, listed: &[Listed], mut mark: impl FnMut(libc::c_int)) -> bool {
    let room = size_of_val(listed);
    let Ok(written) = usize::try_from(bytes) else {
        return false;
    };
    if written == 0 || written >= room {
        return false;
    }
    for info in &listed[..written / size_of::<Listed>()] {
        if info.proc_fd >= 3 {
            mark(info.proc_fd);
        }
    }
    true
}

/// Marks, with `mark`, each descriptor from 3 to `limit`, open or not.
fn mark_each(limit: libc::c_int, mut mark: impl FnMut(libc::c_int)) {
    for fd in 3..limit {
        mark(fd);
    }
}

/// Marks descriptor `fd` closed on exec, if it is open: async-signal-safe.
fn mark_closed_on_exec(fd: libc::c_int) {
    // SAFETY: `fcntl` reads and sets the flags of one descriptor, and fails
    // without effect for one that is not open.
    unsafe {
        let flags = libc::fcntl(fd, libc::F_GETFD);
        if flags != -1 && flags & libc::FD_CLOEXEC == 0 {
            libc::fcntl(fd, libc::F_SETFD, flags | libc::FD_CLOEXEC);
        }
    }
}

/// Makes the child the leader of a session, with the terminal on its
/// standard input as the controlling terminal, empties the signal mask,
/// which the child has from the thread that spawned it, and gives every
/// signal its default action, which an ignored one would not get across
/// exec.
///
/// It runs between fork and exec, so it calls only async-signal-safe
/// functions, and does not allocate.
fn lead_session() -> std::io::Result<()> {
    // SAFETY: `setsid` and `ioctl` only change the process's session and
    // terminal, `sigemptyset` and `sigprocmask` its signal mask, with a set
    // on the stack; `signal` with `SIG_DFL` installs no handler. All are
    // async-signal-safe.
    unsafe {
        if libc::setsid() == -1 {
            return Err(IoError::last_os_error());
        }
        if libc::ioctl(0, libc::TIOCSCTTY as _, 0) == -1 {
            return Err(IoError::last_os_error());
        }
        let mut none: libc::sigset_t = std::mem::zeroed();
        libc::sigemptyset(&mut none);
        if libc::sigprocmask(libc::SIG_SETMASK, &none, std::ptr::null_mut()) == -1 {
            return Err(IoError::last_os_error());
        }
        // SIGKILL and SIGSTOP refuse, which changes nothing.
        for signal in 1..32 {
            libc::signal(signal, libc::SIG_DFL);
        }
    }
    Ok(())
}

/// The user who runs the terminal, as their account has them, or as the
/// environment says when the account cannot be read.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Account {
    name: OsString,
    home: PathBuf,
    shell: PathBuf,
}

impl Account {
    fn current() -> Self {
        let from_env =
            |name, default: &str| std::env::var_os(name).unwrap_or_else(|| OsString::from(default));
        Self::read().unwrap_or_else(|| Self {
            name: from_env("USER", ""),
            home: from_env("HOME", "/").into(),
            shell: from_env("SHELL", "/bin/sh").into(),
        })
    }

    /// The account of the process's user, from the user database.
    ///
    /// On macOS it also leaves the system's notifications set up, which the
    /// process's first use of them does, as this one: a fork while another
    /// thread sets them up gives a child that the system stops before its
    /// exec, as it finds them half set up. A thread that reads the account
    /// before it forks has them whole.
    fn read() -> Option<Self> {
        let mut buffer = vec![0 as libc::c_char; 4096];
        loop {
            // SAFETY: an all-zero `passwd` is a valid value to overwrite.
            let mut entry: libc::passwd = unsafe { std::mem::zeroed() };
            let mut found = std::ptr::null_mut();
            // SAFETY: `getpwuid_r` writes the entry, whose strings point into
            // `buffer`, of the length given, and `found`.
            let failed = unsafe {
                libc::getpwuid_r(
                    libc::getuid(),
                    &mut entry,
                    buffer.as_mut_ptr(),
                    buffer.len(),
                    &mut found,
                )
            };
            if failed == libc::ERANGE && buffer.len() < 1 << 20 {
                buffer.resize(buffer.len() * 2, 0);
                continue;
            }
            if failed != 0 || found.is_null() {
                return None;
            }
            let field = |pointer: *const libc::c_char| {
                if pointer.is_null() {
                    return None;
                }
                // SAFETY: the entry's strings are terminated, in `buffer`,
                // which outlives this call.
                let text = unsafe { CStr::from_ptr(pointer) };
                Some(OsString::from_vec(text.to_bytes().to_vec()))
            };
            return Some(Self {
                name: field(entry.pw_name)?,
                home: field(entry.pw_dir)?.into(),
                shell: field(entry.pw_shell)
                    .filter(|shell| !shell.is_empty())
                    .unwrap_or_else(|| "/bin/sh".into())
                    .into(),
            });
        }
    }
}

/// What the shells' integration adds to a shell's start: its arguments,
/// after the shell's own, and variables of its environment.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Injection {
    args: Vec<OsString>,
    env: Vec<(OsString, OsString)>,
}

/// The integration of the shell at `shell`, by its name, of the scripts of
/// `dir`, in `env`, the environment that it would have otherwise: zsh's
/// through `ZDOTDIR`, the user's own kept in `LOKYR_ZSH_ZDOTDIR`; bash's
/// through `ENV`, which a bash in POSIX mode reads alone, and which reads
/// the user's files itself, but of macOS's own bash, 3.2, which reads the
/// user's files and not `ENV` in POSIX mode; fish's through `XDG_DATA_DIRS`, whose
/// folders' `vendor_conf.d` fish reads, after which it takes the folder
/// away; `None` for another shell.
fn integration(shell: &Path, dir: &Path, env: &BTreeMap<OsString, OsString>) -> Option<Injection> {
    let name = shell.file_name()?.to_str()?.trim_start_matches('-');
    let kept = |name: &str| env.get(OsStr::new(name)).cloned();
    let pair = |name: &str, value: OsString| (OsString::from(name), value);
    match name {
        "zsh" => {
            let mut env = vec![pair("ZDOTDIR", dir.join("zsh").into())];
            env.extend(kept("ZDOTDIR").map(|own| pair("LOKYR_ZSH_ZDOTDIR", own)));
            Some(Injection {
                args: Vec::new(),
                env,
            })
        }
        "bash" if !is_old_bash(shell) => {
            let mut env = vec![
                pair("ENV", dir.join("bash").join("lokyr.bash").into()),
                pair("LOKYR_BASH_INJECT", "1".into()),
            ];
            // POSIX mode gives the history another file of no name of its
            // own, which the script puts right.
            if kept("HISTFILE").is_none() {
                env.push(pair("LOKYR_BASH_HISTFILE", "1".into()));
            }
            env.extend(kept("ENV").map(|own| pair("LOKYR_BASH_ENV", own)));
            Some(Injection {
                args: vec!["--posix".into()],
                env,
            })
        }
        // A folder of a `:` would be two of `XDG_DATA_DIRS`.
        "fish" if !dir.as_os_str().as_bytes().contains(&b':') => {
            let own = kept("XDG_DATA_DIRS").filter(|dirs| !dirs.is_empty());
            let mut dirs = dir.as_os_str().to_owned();
            dirs.push(":");
            dirs.push(own.clone().unwrap_or_else(|| XDG_DATA_DIRS.into()));
            let mut env = vec![
                pair("XDG_DATA_DIRS", dirs),
                pair("LOKYR_SHELL_INTEGRATION_XDG_DIR", dir.into()),
            ];
            // The script takes the variable away of a user who had none.
            if own.is_none() {
                env.push(pair("LOKYR_SHELL_INTEGRATION_XDG_UNSET", "1".into()));
            }
            Some(Injection {
                args: Vec::new(),
                env,
            })
        }
        _ => None,
    }
}

/// Whether `shell` is macOS's own bash, 3.2, of no later version.
fn is_old_bash(shell: &Path) -> bool {
    cfg!(target_os = "macos") && shell == Path::new("/bin/bash")
}

/// The folders of `XDG_DATA_DIRS` where it is not set, as the XDG Base
/// Directory Specification has them:
/// <https://specifications.freedesktop.org/basedir-spec/latest/>.
const XDG_DATA_DIRS: &str = "/usr/local/share:/usr/share";

/// The program to run for `program`, its arguments, of `extra` after a
/// shell's own, and the name that it gets as `argv[0]`, if not its path.
fn command_line(
    program: &Program,
    account: &Account,
    extra: &[OsString],
) -> (PathBuf, Vec<OsString>, Option<OsString>) {
    match program {
        Program::Command { program, args } => {
            let mut all = args.clone();
            all.extend_from_slice(extra);
            (program.clone(), all, None)
        }
        Program::LoginShell => login_shell(account, None, extra),
        Program::LoginCommand { command } => login_shell(account, Some(command), extra),
        Program::LoginProgram { program, args } => login_program(account, program, args),
    }
}

/// The option that makes the shell named `name` a login shell while it
/// runs a command of its `-c`, which reads the files that a login does:
/// bash, and `sh` where it is bash, take the `-` before their name as one
/// only while they read commands. None of a shell whose language this does
/// not know, nor of csh's, which takes `-l` alone of every option.
fn login_option(name: &OsStr) -> Option<&'static str> {
    match name.to_str()? {
        "sh" | "bash" | "zsh" | "dash" | "ksh" | "ksh93" | "mksh" | "oksh" | "yash" | "ash"
        | "fish" => Some("-l"),
        _ => None,
    }
}

/// The options and the command of the shell named `name` that run a
/// program of the arguments after them, the program first, as a login
/// shell, of [`login_option`]: none of a shell whose language this does not
/// know, nor of csh's, which loses an argument that is empty.
fn program_line(name: &OsStr) -> Option<(&'static str, &'static str)> {
    let option = login_option(name)?;
    let line = if name == "fish" {
        "exec $argv"
    } else {
        crate::RUN_ARGUMENTS
    };
    Some((option, line))
}

/// The user's shell as a login shell, which runs `command` if one, as
/// Terminal.app starts it: through `login`, so that the session is
/// recorded as a terminal's, with `-f`, since the user is logged in
/// already, `-p` to keep the environment and `-l` to stay in the working
/// directory, and `-q` before a command, whose output the last login's
/// line would come before. As `-l` also keeps the shell from being a login
/// shell, bash starts it with `-` before its name, and a command of the
/// shell's [`login_option`] too.
///
/// `login` exits with 0 whatever the shell's status, and closes the
/// descriptors past the terminal's: bash waits for the shell, and tells its
/// status through the terminal, as OSC 133's end of a command does,
/// `OSC 133 ; D ; status`, 128 and a signal's number for a shell that a
/// signal ended.
#[cfg(target_os = "macos")]
fn login_shell(
    account: &Account,
    command: Option<&OsStr>,
    extra: &[OsString],
) -> (PathBuf, Vec<OsString>, Option<OsString>) {
    let name = account
        .shell
        .file_name()
        .map_or_else(|| OsString::from("sh"), OsStr::to_owned);
    let mut exec = b"( exec -l -a ".to_vec();
    exec.extend(quoted(&name));
    exec.push(b' ');
    exec.extend(quoted(account.shell.as_os_str()));
    for arg in extra {
        exec.push(b' ');
        exec.extend(quoted(arg));
    }
    if let Some(command) = command {
        if let Some(option) = login_option(&name) {
            exec.push(b' ');
            exec.extend_from_slice(option.as_bytes());
        }
        exec.extend_from_slice(b" -c ");
        exec.extend(quoted(command));
    }
    exec.extend_from_slice(
        b" ); status=$?; printf '\\033]133;D;%d\\007' \"$status\"; exit \"$status\"",
    );
    let args = vec![
        if command.is_some() { "-flpq" } else { "-flp" }.into(),
        account.name.clone(),
        "/bin/bash".into(),
        "--noprofile".into(),
        "--norc".into(),
        "-c".into(),
        OsString::from_vec(exec),
    ];
    ("/usr/bin/login".into(), args, None)
}

/// `program` of `args`, run by the user's login shell, through `login` as
/// [`login_shell`] starts it: `bash`'s command, which runs the shell, is
/// of the shell's name and path alone, and the program and its arguments
/// are `bash`'s own arguments, which it gives the shell as they are, after
/// the shell's command that runs them; a shell of no such command runs
/// nothing of its files, and `bash` runs the program itself.
#[cfg(target_os = "macos")]
fn login_program(
    account: &Account,
    program: &Path,
    args: &[OsString],
) -> (PathBuf, Vec<OsString>, Option<OsString>) {
    let name = account
        .shell
        .file_name()
        .map_or_else(|| OsString::from("sh"), OsStr::to_owned);
    let mut exec = b"( exec ".to_vec();
    if let Some((option, line)) = program_line(&name) {
        exec.extend_from_slice(b"-l -a ");
        exec.extend(quoted(&name));
        exec.push(b' ');
        exec.extend(quoted(account.shell.as_os_str()));
        exec.push(b' ');
        exec.extend_from_slice(option.as_bytes());
        exec.extend_from_slice(b" -c ");
        exec.extend(quoted(OsStr::new(line)));
        exec.push(b' ');
    }
    exec.extend_from_slice(
        b"\"$@\" ); status=$?; printf '\\033]133;D;%d\\007' \"$status\"; exit \"$status\"",
    );
    let mut all: Vec<OsString> = vec![
        "-flpq".into(),
        account.name.clone(),
        "/bin/bash".into(),
        "--noprofile".into(),
        "--norc".into(),
        "-c".into(),
        OsString::from_vec(exec),
        "bash".into(),
        program.into(),
    ];
    all.extend(args.iter().cloned());
    ("/usr/bin/login".into(), all, None)
}

/// `program` of `args`, run by the user's login shell, with `-` before its
/// name: the program and its arguments the shell's own arguments, after
/// its command that runs them; the program itself, of a shell of no such
/// command.
#[cfg(not(target_os = "macos"))]
fn login_program(
    account: &Account,
    program: &Path,
    args: &[OsString],
) -> (PathBuf, Vec<OsString>, Option<OsString>) {
    let name = account.shell.file_name().unwrap_or(OsStr::new("sh"));
    let Some((option, line)) = program_line(name) else {
        return (program.to_owned(), args.to_vec(), None);
    };
    let mut arg0 = OsString::from("-");
    arg0.push(name);
    let mut all: Vec<OsString> = vec![option.into(), "-c".into(), line.into(), program.into()];
    all.extend(args.iter().cloned());
    (account.shell.clone(), all, Some(arg0))
}

/// The user's shell as a login shell, which runs `command` if one: with
/// `-` before its name, and a command of the shell's [`login_option`] too.
#[cfg(not(target_os = "macos"))]
fn login_shell(
    account: &Account,
    command: Option<&OsStr>,
    extra: &[OsString],
) -> (PathBuf, Vec<OsString>, Option<OsString>) {
    let name = account.shell.file_name().unwrap_or(OsStr::new("sh"));
    let mut arg0 = OsString::from("-");
    arg0.push(name);
    let mut args = extra.to_vec();
    if let Some(command) = command {
        args.extend(login_option(name).map(OsString::from));
        args.extend(["-c".into(), command.to_owned()]);
    }
    (account.shell.clone(), args, Some(arg0))
}

/// `text` in single quotes, for a shell, with each quote in it closed,
/// escaped and opened again.
#[cfg(any(target_os = "macos", test))]
fn quoted(text: &OsStr) -> Vec<u8> {
    let mut quoted = vec![b'\''];
    for &byte in text.as_bytes() {
        if byte == b'\'' {
            quoted.extend_from_slice(b"'\\''");
        } else {
            quoted.push(byte);
        }
    }
    quoted.push(b'\'');
    quoted
}

/// The variables that describe the terminal that started this one, which
/// the program must not see: `TERMINFO` would send it to another
/// terminal's description, `COLUMNS` and `LINES` to another size.
const LEFT_OUT: [&str; 6] = [
    "TERMINFO",
    "COLUMNS",
    "LINES",
    SHELL_TOKEN,
    SHELL_SUGGESTIONS,
    SHELL_COMPLETIONS,
];

/// The variable of the shell's token, as [`Pty::shell_token`] tells.
const SHELL_TOKEN: &str = "LOKYR_SHELL_TOKEN";

/// The variable of the shell's terminal and of the file of
/// [`Options::shell_suggestions`], a colon between them.
const SHELL_SUGGESTIONS: &str = "LOKYR_SHELL_SUGGESTIONS";

/// The variable of the shell's terminal and of the socket of
/// [`Options::shell_completions`], a colon between them.
const SHELL_COMPLETIONS: &str = "LOKYR_SHELL_COMPLETIONS";

/// A new token for a shell, of 16 random bytes of the system's, in
/// hexadecimal; `None` where the system gives none.
fn shell_token() -> Option<String> {
    let mut bytes = [0u8; 16];
    // SAFETY: the buffer is as long as the length given, which is within
    // `getentropy`'s 256 bytes.
    let status = unsafe { libc::getentropy(bytes.as_mut_ptr().cast(), bytes.len()) };
    (status == 0).then(|| bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}

/// The `PATH` that a program takes where the environment has none, as
/// `launchd` gives an app, before the app's command: the system's.
const SYSTEM_PATH: &str = "/usr/bin:/bin:/usr/sbin:/sbin";

/// The environment of the program: `inherited`, without [`LEFT_OUT`], with
/// the terminal's variables, those of `options`, and a UTF-8 locale when no
/// locale is set.
fn environment(
    options: &Options,
    inherited: impl IntoIterator<Item = (OsString, OsString)>,
) -> BTreeMap<OsString, OsString> {
    let mut env: BTreeMap<OsString, OsString> = inherited.into_iter().collect();
    for name in LEFT_OUT {
        env.remove(OsStr::new(name));
    }
    let mut set = |name: &str, value: OsString| {
        env.insert(name.into(), value);
    };
    set("TERM", options.term.clone().into());
    set("COLORTERM", "truecolor".into());
    set("TERM_PROGRAM", "lokyr".into());
    set("TERM_PROGRAM_VERSION", options.version.clone().into());
    // The terminal's own entry, which the app keeps, where programs would
    // not otherwise find it.
    if matches!(options.term.as_str(), "xterm-lokyr" | "lokyr")
        && let Some(dir) = &options.terminfo_dir
    {
        set("TERMINFO", dir.clone().into());
    }
    match &options.resources_dir {
        Some(dir) => set("LOKYR_RESOURCES_DIR", dir.clone().into()),
        None => {
            env.remove(OsStr::new("LOKYR_RESOURCES_DIR"));
        }
    }
    // The app's command, after the user's: a directory of a name with `:`,
    // which no `PATH` can hold, is left out.
    if let Some(dir) = &options.binaries_dir {
        let path = env
            .get(OsStr::new("PATH"))
            .filter(|path| !path.is_empty())
            .cloned()
            .unwrap_or_else(|| SYSTEM_PATH.into());
        let entries: Vec<PathBuf> = std::env::split_paths(&path).collect();
        let path = if entries.contains(dir) {
            Some(path)
        } else {
            std::env::join_paths(entries.iter().chain(std::iter::once(dir))).ok()
        };
        if let Some(path) = path {
            env.insert("PATH".into(), path);
        }
    }
    env.extend(options.env.iter().cloned());
    let has_locale = ["LC_ALL", "LC_CTYPE", "LANG"].into_iter().any(|name| {
        env.get(OsStr::new(name))
            .is_some_and(|value| !value.is_empty())
    });
    if !has_locale {
        env.insert("LANG".into(), options.fallback_locale.clone().into());
    }
    env
}

/// A look at the program in a terminal's foreground, as [`Pty::foreground`]
/// gives it.
pub struct Foreground {
    master: OwnedFd,
    /// The terminal's first process.
    pid: u32,
    /// Whether that process is `login`, which starts the user's shell, as
    /// [`Pty`] tells.
    login: bool,
    tty: PathBuf,
    /// The shell that `login` started, once a look found it.
    shell: Option<u32>,
}

impl Foreground {
    /// The process group in the terminal's foreground, as
    /// [`Pty::foreground_process_group`] tells it.
    pub fn group(&self) -> Option<u32> {
        // SAFETY: `tcgetpgrp` only reads the terminal's state, through a
        // descriptor that `self` owns.
        let group = unsafe { libc::tcgetpgrp(self.master.as_raw_fd()) };
        u32::try_from(group).ok().filter(|&group| group != 0)
    }

    /// Whether the terminal's own shell is in its foreground, as at its
    /// prompt: the process group of the terminal's first process, or, of
    /// `login`, of the shell that it started, which leads a group of its
    /// own, as a shell of job control does, and a shell by its name, as
    /// [`is_shell`] tells, but `login`, tmux and screen. False of any other
    /// program, as `ssh`, a shell that the shell started, or a script that
    /// runs another program, of no group, or of a name that cannot be read.
    /// Some microseconds; the first look at `login`'s terminal looks at its
    /// processes too, some hundreds.
    pub fn is_own_shell(&mut self) -> bool {
        let Some(group) = self.group() else {
            return false;
        };
        let own = if self.login {
            // `login`'s own group runs a command of a shell of no job
            // control, never the shell at its prompt.
            group != self.pid && Some(group) == self.shell()
        } else {
            group == self.pid
        };
        own && program_name(group).is_some_and(|name| at_prompt(&name))
    }

    /// Whether a program of the terminal, or one that they started on a
    /// terminal of its own, as a script's `ssh`, may pass on the output of
    /// another machine, of a container, or of another terminal's programs,
    /// as [`is_relay`] tells of its name: what the terminal reads then is
    /// not surely a program's of this machine that runs in it. A terminal
    /// of no process that can be read counts as one too. A look at the
    /// processes and at their children, some hundreds of microseconds.
    pub fn may_relay(&self) -> bool {
        any_relays(&terminal_processes(&self.tty))
    }

    /// Whether [`Foreground::may_relay`] tells so of the programs of the
    /// terminal's foreground alone, and of those that they started: an
    /// `ssh` that the shell runs in the background is none of the program
    /// in front. A process of another user's, whose group cannot be read,
    /// counts among them.
    pub fn foreground_may_relay(&self) -> bool {
        let group = self.group();
        let mut processes = terminal_processes(&self.tty);
        processes.retain(|process| Some(process.group) == group || process.group == 0);
        any_relays(&processes)
    }

    /// The shell that `login` started, as [`shell_of`] finds it among the
    /// terminal's processes, once found; it keeps its process for as long
    /// as the terminal lives, as one that `exec` replaces keeps it.
    fn shell(&mut self) -> Option<u32> {
        if self.shell.is_none() {
            self.shell = shell_of(&terminal_processes(&self.tty), self.pid);
        }
        self.shell
    }
}

/// Whether one of `processes`, or one that they started, passes on the
/// output of programs that run elsewhere, as [`is_relay`] tells of its
/// name; of none, as none can be read, it may.
fn any_relays(processes: &[Process]) -> bool {
    if processes.is_empty() {
        return true;
    }
    let ids: Vec<u32> = processes.iter().map(|process| process.id).collect();
    processes.iter().any(|process| is_relay(&process.name))
        || descendants(&ids)
            .into_iter()
            .filter_map(program_name)
            .any(|name| is_relay(&name))
}

/// Whether `program`, by its name, is a shell that may be at its prompt:
/// a shell's, but `login`, which starts one, and tmux and screen, whose
/// panes' shells are on terminals of their own.
fn at_prompt(program: &str) -> bool {
    is_shell(program) && !matches!(program, "login" | "tmux" | "screen") && !is_tmux_title(program)
}

/// Whether `program`, by its name, is a shell at its prompt, or tmux or
/// screen, whose sessions go on without the pane, as a login shell's `-`
/// leaves it.
pub fn is_shell(program: &str) -> bool {
    let program = program.trim_start_matches('-');
    SHELLS.contains(&program) || is_tmux_title(program)
}

/// The programs that pass on the output of another machine's programs, of
/// a container's, or of another terminal's: of remote shells, of containers
/// and virtual machines, of serial lines, and the multiplexers, whose panes
/// may run any of them out of sight.
const RELAYS: [&str; 44] = [
    // Remote shells.
    "ssh",
    "slogin",
    "dbclient",
    "autossh",
    "mosh",
    "mosh-client",
    "et",
    "tsh",
    "plink",
    "telnet",
    "rlogin",
    "rsh",
    "session-manager-plugin",
    "tailscale",
    "Tailscale",
    "waypipe",
    // Containers and virtual machines.
    "docker",
    "docker-compose",
    "podman",
    "nerdctl",
    "container",
    "kubectl",
    "k9s",
    "oc",
    "limactl",
    "colima",
    "orb",
    "orbctl",
    "multipass",
    "incus",
    "lxc",
    "machinectl",
    "devcontainer",
    "vagrant",
    "adb",
    // Serial lines.
    "cu",
    "minicom",
    "picocom",
    "tio",
    // Multiplexers.
    "tmux",
    "screen",
    "zellij",
    "dtach",
    "abduco",
];

/// Whether `program`, by its name, passes on the output of programs that
/// run elsewhere, as [`RELAYS`] has them; a name cut to 15 bytes, as Linux
/// keeps it, included.
fn is_relay(program: &str) -> bool {
    is_tmux_title(program)
        || RELAYS
            .iter()
            .any(|relay| program == *relay || (program.len() == 15 && relay.starts_with(program)))
}

/// Whether `program` is tmux by the title that it gives its processes,
/// which Linux tells as their names: `tmux: client`, `tmux: server`.
fn is_tmux_title(program: &str) -> bool {
    program.starts_with("tmux: ")
}

/// The shells, `login`, which starts the user's, and tmux and screen.
const SHELLS: [&str; 19] = [
    "login", "sh", "bash", "zsh", "fish", "ksh", "mksh", "tcsh", "csh", "dash", "yash", "nu",
    "pwsh", "elvish", "xonsh", "osh", "ysh", "tmux", "screen",
];

/// This machine's name, as a shell's `file` URLs of OSC 7 give it; empty if
/// it has none.
pub fn host_name() -> String {
    let mut name = [0u8; 256];
    // SAFETY: the buffer is as long as the length given, which leaves room
    // for the name's ending nul.
    let status = unsafe { libc::gethostname(name.as_mut_ptr().cast(), name.len() - 1) };
    if status != 0 {
        return String::new();
    }
    let end = name
        .iter()
        .position(|&byte| byte == 0)
        .unwrap_or(name.len());
    String::from_utf8_lossy(&name[..end]).into_owned()
}

/// Opens the regular file at `path`, its real path, to read it: none of
/// anything else, such as a folder, a link, a device or a named pipe, which
/// is not opened, as an open alone may wait or change what it opens; nor of
/// one that became so meanwhile, which is opened without a wait, and closed
/// unread.
pub fn open_regular(path: &Path) -> Option<std::fs::File> {
    open_regular_file(path).ok()
}

/// Opens the regular file at `path` as [`open_regular`] does, telling why
/// where it does not: an invalid input for one that is not regular.
pub fn open_regular_file(path: &Path) -> std::io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;

    let regular = |metadata: std::fs::Metadata| {
        if metadata.is_file() {
            Ok(())
        } else {
            Err(std::io::ErrorKind::InvalidInput.into())
        }
    };
    regular(std::fs::symlink_metadata(path)?)?;
    let file = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NONBLOCK | libc::O_NOCTTY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path)?;
    regular(file.metadata()?).map(|()| file)
}

/// The id that the system gives this machine, as programs read it: on
/// macOS, the hardware's UUID, in capitals; elsewhere, `/etc/machine-id`.
/// None where the system tells none.
pub fn machine_id() -> Option<String> {
    #[cfg(target_vendor = "apple")]
    {
        use std::fmt::Write as _;

        let mut id = [0u8; 16];
        let wait = libc::timespec {
            tv_sec: 1,
            tv_nsec: 0,
        };
        // SAFETY: the buffer is as long as a UUID, which the call writes,
        // and the time that it waits at most outlives it.
        if unsafe { libc::gethostuuid(id.as_mut_ptr(), &wait) } != 0 {
            return None;
        }
        let mut text = String::with_capacity(36);
        for (at, byte) in id.iter().enumerate() {
            if matches!(at, 4 | 6 | 8 | 10) {
                text.push('-');
            }
            let _ = write!(text, "{byte:02X}");
        }
        Some(text)
    }
    #[cfg(not(target_vendor = "apple"))]
    {
        let id = std::fs::read_to_string("/etc/machine-id").ok()?;
        Some(id.trim_end().to_owned()).filter(|id| !id.is_empty())
    }
}

/// Stops the process group `group` at once, of SIGKILL, as a program that
/// runs past its deadline: its leader and the children that it left, which
/// may hold its output open. The caller holds the leader unwaited for, so
/// that no other group takes its number. Whether the signal went.
pub fn stop_group(group: u32) -> bool {
    let Ok(group) = libc::pid_t::try_from(group) else {
        return false;
    };
    if group <= 1 {
        return false;
    }
    // SAFETY: a signal to a process group, which may be gone.
    unsafe { libc::killpg(group, libc::SIGKILL) == 0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shell_may_be_at_its_prompt_but_login_and_the_multiplexers() {
        for name in ["zsh", "-zsh", "bash", "sh", "fish", "nu"] {
            assert!(at_prompt(name), "{name}");
        }
        for name in [
            "login",
            "tmux",
            "tmux: client",
            "screen",
            "ssh",
            "perl",
            "mosh-client",
            "",
        ] {
            assert!(!at_prompt(name), "{name}");
        }
        // tmux by its processes' title, as Linux names them, is no program
        // that a close asks about.
        for name in ["tmux: client", "tmux: server", "-zsh", "screen"] {
            assert!(is_shell(name), "{name}");
        }
        assert!(!is_shell("tmuxinator") && !is_shell("tmux:"));
    }

    #[test]
    fn the_shell_is_the_first_group_leader_under_the_terminal_s_first_process() {
        let process = |id, group, parent| Process {
            id,
            group,
            parent,
            name: String::new(),
        };
        // `login`, another user's, of no group nor parent read; the wrapper
        // that waits for the shell, of `login`'s group; the shell; a job
        // and a nested shell of its, and a job of an id that came round.
        let processes = [
            process(100, 0, 0),
            process(101, 100, 100),
            process(102, 102, 101),
            process(103, 103, 102),
            process(104, 104, 102),
            process(50, 50, 102),
        ];
        assert_eq!(shell_of(&processes, 100), Some(102));
        // A shell right under the first process.
        let processes = [
            process(100, 100, 1),
            process(101, 101, 100),
            process(102, 102, 101),
        ];
        assert_eq!(shell_of(&processes, 100), Some(101));
        // None that leads a group of its own.
        assert_eq!(
            shell_of(&[process(100, 0, 0), process(101, 100, 100)], 100),
            None
        );
    }

    #[test]
    fn a_closed_login_is_looked_at_before_its_hang_up() {
        let told = std::cell::RefCell::new(Vec::new());
        let close = |foreground, login, past| {
            told.borrow_mut().clear();
            let starting = hang_up(
                100,
                foreground,
                login,
                || {
                    told.borrow_mut().push("look".to_owned());
                    past
                },
                |target| told.borrow_mut().push(format!("hang up {target}")),
            );
            (starting, told.borrow().clone())
        };
        // `login` in front as it starts: looked at before its group's
        // hang-up, so that a shell that it starts after the look takes the
        // signal, and the thread waits for one that comes later.
        assert_eq!(
            close(Some(100), true, false),
            (true, vec!["look".to_owned(), "hang up -100".to_owned()])
        );
        // Its shell there already takes its group's hang-up: none waited
        // for.
        assert_eq!(
            close(Some(100), true, true),
            (false, vec!["look".to_owned(), "hang up -100".to_owned()])
        );
        // A job in front, or a program that is not `login`: no look.
        assert_eq!(
            close(Some(200), true, false),
            (
                false,
                vec!["hang up 100".to_owned(), "hang up -200".to_owned()]
            )
        );
        assert_eq!(
            close(Some(100), false, false),
            (false, vec!["hang up -100".to_owned()])
        );
        assert_eq!(
            close(None, true, false),
            (false, vec!["hang up 100".to_owned()])
        );
    }

    #[test]
    fn a_command_of_no_job_control_is_its_program_past_login_and_the_shells() {
        let process = |id, group, parent, name: &str| Process {
            id,
            group,
            parent,
            name: name.to_owned(),
        };
        // `login`'s group, as a popup's: `login`, another user's, of no
        // group read; the wrapper that waits for the shell; the shell of no
        // job control; its command; and a child of the command's.
        let processes = [
            process(100, 0, 0, "login"),
            process(101, 100, 100, "bash"),
            process(102, 100, 101, "zsh"),
            process(103, 100, 102, "lazygit"),
            process(104, 100, 103, "git"),
        ];
        assert_eq!(program_of_group(&processes, 100), 103);
        // The shell that became its command; a command's id that came
        // round, below its parent's.
        let became = [
            process(100, 0, 0, "login"),
            process(101, 100, 100, "bash"),
            process(102, 100, 101, "top"),
        ];
        assert_eq!(program_of_group(&became, 100), 102);
        let round = [
            process(100, 0, 0, "login"),
            process(101, 100, 100, "bash"),
            process(102, 100, 101, "-zsh"),
            process(50, 100, 102, "fzf"),
        ];
        assert_eq!(program_of_group(&round, 100), 50);
        // A shell of no command: the last shell.
        let shells = [process(100, 0, 0, "login"), process(101, 100, 100, "bash")];
        assert_eq!(program_of_group(&shells, 100), 101);
    }

    #[test]
    fn a_found_program_is_taken_again_for_its_group_and_a_shell_for_a_while() {
        let at = Instant::now();
        let found = Found {
            group: 100,
            process: 103,
            at,
        };
        // A program: as long as it is in its group.
        assert!(found.again(100, false, at));
        assert!(found.again(100, false, at + FOUND_FOR * 100));
        // A shell, below which a program may start: for a while.
        assert!(found.again(100, true, at + FOUND_FOR / 2));
        assert!(!found.again(100, true, at + FOUND_FOR));
        // Another group in the foreground: a new look.
        assert!(!found.again(200, false, at));
        assert!(!found.again(200, true, at));
        assert!(starts_programs("-zsh") && starts_programs("login"));
        assert!(!starts_programs("lazygit"));
    }

    #[test]
    fn a_process_s_arguments_are_read_past_its_path_and_its_room() {
        let mut buffer = 3i32.to_ne_bytes().to_vec();
        buffer.extend_from_slice(b"/opt/homebrew/bin/node\0\0\0\0node\0/opt/homebrew/bin/gemini\0--yolo\0HOME=/Users/x\0");
        assert_eq!(
            parse_procargs(&buffer, MOST_ARGUMENTS),
            ["node", "/opt/homebrew/bin/gemini", "--yolo"]
        );
        // The first of them alone, where fewer are asked.
        assert_eq!(
            parse_procargs(&buffer, 2),
            ["node", "/opt/homebrew/bin/gemini"]
        );
        // Cut short, or of nothing.
        assert!(parse_procargs(&buffer[..2], MOST_ARGUMENTS).is_empty());
        assert!(parse_procargs(&3i32.to_ne_bytes(), MOST_ARGUMENTS).is_empty());
    }

    #[test]
    fn an_interpreter_s_script_or_module_names_what_runs() {
        for name in [
            "node",
            "nodejs",
            "bun",
            "deno",
            "python",
            "python3",
            "python3.12",
            "perl5.34",
            "Python",
            "Python3",
        ] {
            assert!(is_interpreter(name), "{name}");
        }
        for name in ["claude", "nodemon", "pythonista", "zsh"] {
            assert!(!is_interpreter(name), "{name}");
        }
        let arguments = |list: &[&str]| {
            list.iter()
                .map(|&argument| argument.to_owned())
                .collect::<Vec<_>>()
        };
        assert_eq!(
            script_of(&arguments(&[
                "node",
                "--no-warnings",
                "/opt/homebrew/bin/gemini",
                "-p"
            ])),
            Some("/opt/homebrew/bin/gemini")
        );
        assert_eq!(
            script_of(&arguments(&["python3", "-m", "aider", "--model"])),
            Some("aider")
        );
        assert_eq!(
            script_of(&arguments(&["deno", "run", "-A", "agent.ts"])),
            Some("agent.ts")
        );
        assert_eq!(script_of(&arguments(&["node"])), None);
        // An option's value is not the script; code given inline, none.
        assert_eq!(
            script_of(&arguments(&["node", "-r", "dotenv/config", "agent.js"])),
            Some("agent.js")
        );
        assert_eq!(
            script_of(&arguments(&["python3", "-W", "ignore", "-m", "aider"])),
            Some("aider")
        );
        assert_eq!(
            script_of(&arguments(&["python3", "-c", "import x", "y"])),
            None
        );
        assert_eq!(
            file_name("/opt/homebrew/bin/gemini").as_deref(),
            Some("gemini")
        );
        assert_eq!(file_name("codex").as_deref(), Some("codex"));
        assert_eq!(file_name(""), None);
    }

    /// An attempt that fails with each of `errors`, then opens `/dev/null`,
    /// and counts its calls.
    fn failing(
        errors: Vec<i32>,
        calls: &std::cell::Cell<usize>,
    ) -> impl FnMut() -> std::io::Result<OwnedFd> + '_ {
        let mut errors = errors.into_iter();
        move || {
            calls.set(calls.get() + 1);
            match errors.next() {
                Some(code) => Err(IoError::from_raw_os_error(code)),
                None => Ok(std::fs::File::open("/dev/null")?.into()),
            }
        }
    }

    #[test]
    fn a_device_not_ready_or_redriven_opens_again_a_bounded_number_of_times() {
        let calls = std::cell::Cell::new(0);
        // Not configured, and asked again, then opened.
        let errors = vec![libc::ENXIO, EREDRIVEOPEN, libc::ENXIO];
        assert!(opened(failing(errors, &calls)).is_ok());
        assert_eq!(calls.get(), 4);
        // Another error at once.
        calls.set(0);
        let error = opened(failing(vec![libc::EACCES], &calls)).unwrap_err();
        assert_eq!((error.raw_os_error(), calls.get()), (Some(libc::EACCES), 1));
        // A device never ready, after its tries, and a redrive without end.
        for (code, tries) in [
            (libc::ENXIO, NOT_READY_TRIES),
            (EREDRIVEOPEN, REDRIVE_TRIES),
        ] {
            calls.set(0);
            let error = opened(failing(vec![code; tries + 5], &calls)).unwrap_err();
            assert_eq!((error.raw_os_error(), calls.get()), (Some(code), tries + 1));
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_list_is_trusted_only_when_written_with_room_left() {
        let entry = |fd| libc::proc_fdinfo {
            proc_fd: fd,
            proc_fdtype: 0,
        };
        let listed = [entry(0), entry(1), entry(2), entry(7), entry(9), entry(0)];
        let size = libc::c_int::try_from(size_of::<Listed>()).unwrap();
        let marked = |bytes| {
            let mut fds = Vec::new();
            let whole = mark_listed(bytes, &listed, |fd| fds.push(fd));
            (whole, fds)
        };
        // Five entries of six: whole, and the standard descriptors left.
        assert_eq!(marked(5 * size), (true, vec![7, 9]));
        // A full list may have left descriptors out, and a call that
        // failed wrote nothing.
        assert_eq!(marked(6 * size), (false, vec![]));
        assert_eq!(marked(0), (false, vec![]));
        assert_eq!(marked(-1), (false, vec![]));
    }

    /// Whether `sh` kept a descriptor without the mark, at 100 or above,
    /// after `marking` ran in the child between fork and exec.
    fn kept_after(mut marking: impl FnMut() + Send + Sync + 'static) -> bool {
        // Before the fork, as `spawn` does.
        Account::current();
        let file = std::fs::File::open("/dev/null").unwrap();
        // SAFETY: `fcntl` duplicates the file's descriptor, which stays
        // open, and the copy has no mark.
        let fd = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD, 100) };
        assert!(fd >= 100, "{}", IoError::last_os_error());
        let mut command = Command::new("/bin/sh");
        command.args([
            "-c",
            &format!("[ -e /dev/fd/{fd} ] && echo kept || echo closed"),
        ]);
        // SAFETY: the tests' `marking` calls only async-signal-safe
        // functions, and does not allocate.
        unsafe {
            command.pre_exec(move || {
                marking();
                Ok(())
            });
        }
        let output = command.output().unwrap();
        // SAFETY: the descriptor is this test's, and nothing else uses it.
        unsafe { libc::close(fd) };
        match String::from_utf8_lossy(&output.stdout).trim() {
            "kept" => true,
            "closed" => false,
            other => panic!("{other:?}, {output:?}"),
        }
    }

    #[test]
    fn a_descriptor_that_no_list_holds_is_marked_in_turn() {
        let limit = descriptor_limit();
        // Without the mark, the program has it.
        assert!(kept_after(|| {}));
        assert!(!kept_after(move || mark_each(limit, mark_closed_on_exec)));
        // With no room for a list, macOS marks each descriptor in turn, and
        // Linux all of them in one call.
        assert!(!kept_after(move || close_inherited(limit, &mut [])));
    }

    #[test]
    fn a_whole_list_marks_the_descriptors_alone() {
        // On Linux, the one call marks them, where it works: it fails on a
        // kernel without it or without `CLOSE_RANGE_CLOEXEC`, before 5.11,
        // or under a filter, where each descriptor is marked in turn.
        #[cfg(target_os = "linux")]
        {
            let file = std::fs::File::open("/dev/null").unwrap();
            let fd = libc::c_uint::try_from(file.as_raw_fd()).unwrap();
            // SAFETY: `close_range` marks this test's descriptor alone.
            let works =
                unsafe { libc::syscall(libc::SYS_close_range, fd, fd, libc::CLOSE_RANGE_CLOEXEC) }
                    == 0;
            if !works {
                eprintln!("close_range cannot mark descriptors here");
                return;
            }
        }
        // Without the mark, the program has the descriptor.
        assert!(kept_after(|| {}));
        // With a limit of 3, none is marked in turn: on macOS the list that
        // the system writes into the room made here marks the descriptor,
        // and on Linux the one call.
        let mut listed = descriptor_list();
        assert!(!kept_after(move || close_inherited(3, &mut listed)));
    }

    /// A seccomp filter that makes `close_range` fail with `ENOSYS`, as on
    /// a kernel without it, and lets every other system call through.
    #[cfg(target_os = "linux")]
    fn without_close_range() -> [libc::sock_filter; 4] {
        let statement = |code, k| libc::sock_filter {
            code,
            jt: 0,
            jf: 0,
            k,
        };
        let number = u32::try_from(libc::SYS_close_range).unwrap();
        [
            // The system call's number, the first field of `seccomp_data`.
            statement((libc::BPF_LD | libc::BPF_W | libc::BPF_ABS) as u16, 0),
            libc::sock_filter {
                code: (libc::BPF_JMP | libc::BPF_JEQ | libc::BPF_K) as u16,
                jt: 0,
                jf: 1,
                k: number,
            },
            statement(
                (libc::BPF_RET | libc::BPF_K) as u16,
                libc::SECCOMP_RET_ERRNO | libc::ENOSYS as u32,
            ),
            statement(
                (libc::BPF_RET | libc::BPF_K) as u16,
                libc::SECCOMP_RET_ALLOW,
            ),
        ]
    }

    /// A seccomp filter that lets every system call through, which any
    /// system that has seccomp's filters installs.
    #[cfg(target_os = "linux")]
    fn allowing_all() -> [libc::sock_filter; 1] {
        [libc::sock_filter {
            code: (libc::BPF_RET | libc::BPF_K) as u16,
            jt: 0,
            jf: 0,
            k: libc::SECCOMP_RET_ALLOW,
        }]
    }

    /// Installs `filter` in this process, which `close_inherited` then runs
    /// under, and tells why it could not: async-signal-safe, as it makes two
    /// system calls and builds the error from `errno`.
    #[cfg(target_os = "linux")]
    fn install(filter: &[libc::sock_filter]) -> std::io::Result<()> {
        let program = libc::sock_fprog {
            len: u16::try_from(filter.len()).unwrap_or(u16::MAX),
            filter: filter.as_ptr().cast_mut(),
        };
        let zero: libc::c_ulong = 0;
        // SAFETY: the process gives up gaining privileges, as an unprivileged
        // filter asks, and installs one that reads the system call's number
        // alone; `program` and `filter` live through the calls, whose variadic
        // arguments the kernel reads as `unsigned long`.
        let installed = unsafe {
            libc::prctl(
                libc::PR_SET_NO_NEW_PRIVS,
                1 as libc::c_ulong,
                zero,
                zero,
                zero,
            ) == 0
                && libc::prctl(
                    libc::PR_SET_SECCOMP,
                    libc::SECCOMP_MODE_FILTER as libc::c_ulong,
                    &raw const program,
                ) == 0
        };
        if installed {
            Ok(())
        } else {
            Err(IoError::last_os_error())
        }
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn a_close_range_that_fails_in_the_child_marks_each_descriptor() {
        // Runs `/bin/true` in a child that first installs `filter`.
        let run = |filter: &'static [libc::sock_filter]| {
            let mut child = Command::new("/bin/true");
            // SAFETY: `install` makes two system calls between fork and exec.
            unsafe {
                child.pre_exec(move || install(filter));
            }
            child.status()
        };
        // Where no filter can be installed, as under qemu's user mode or a
        // kernel without seccomp's filters, the test does not apply, but in
        // CI, which has them; any other failure fails it.
        static ALLOWING_ALL: std::sync::OnceLock<[libc::sock_filter; 1]> =
            std::sync::OnceLock::new();
        static WITHOUT_CLOSE_RANGE: std::sync::OnceLock<[libc::sock_filter; 4]> =
            std::sync::OnceLock::new();
        let allowing_all = ALLOWING_ALL.get_or_init(allowing_all);
        let filter = WITHOUT_CLOSE_RANGE.get_or_init(without_close_range);
        match run(allowing_all) {
            Ok(status) => assert!(status.success(), "/bin/true: {status}"),
            Err(error)
                if matches!(error.raw_os_error(), Some(libc::EINVAL | libc::ENOSYS))
                    && std::env::var_os("CI").is_none() =>
            {
                eprintln!("no seccomp filter can be installed here: {error}");
                return;
            }
            Err(error) => panic!("a filter that allows everything: {error}"),
        }
        // The filter under test installs where one that allows everything
        // does.
        let status = run(filter).expect("the filter installs");
        assert!(status.success(), "/bin/true: {status}");
        // Under the filter, the call marks nothing.
        assert!(kept_after(move || {
            let _ = install(filter);
            // SAFETY: as in `close_inherited`.
            unsafe {
                libc::syscall(
                    libc::SYS_close_range,
                    3,
                    libc::c_uint::MAX,
                    libc::CLOSE_RANGE_CLOEXEC,
                );
            }
        }));
        // And `close_inherited` marks each descriptor in turn.
        let limit = descriptor_limit();
        assert!(!kept_after(move || {
            let _ = install(filter);
            close_inherited(limit, &mut []);
        }));
    }

    #[test]
    fn a_close_range_that_fails_marks_each_descriptor_in_turn() {
        let marked = |result| {
            let mut fds = Vec::new();
            mark_unless_ranged(result, 6, |fd| fds.push(fd));
            fds
        };
        assert_eq!(marked(0), Vec::<libc::c_int>::new());
        // As where the call fails.
        assert_eq!(marked(-1), [3, 4, 5]);
    }

    #[test]
    fn a_program_that_is_not_there_fails_as_not_found() {
        let options = Options::new(
            Program::command("lokyr-no-such-program", [""; 0]),
            "xterm-256color",
        );
        let failed = spawn(&options).map(drop);
        assert!(
            matches!(&failed, Err(Error::Spawn { source, .. }) if source.kind() == ErrorKind::NotFound),
            "{failed:?}"
        );
    }

    /// A directory of the temporary one, removed as it drops, however the
    /// test ends.
    struct TempDir(PathBuf);

    impl TempDir {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("lokyr-pty-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            Self(dir)
        }
    }

    impl Drop for TempDir {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_program_is_found_as_execvp_finds_it() {
        use std::os::unix::fs::PermissionsExt;
        let temp = TempDir::new("find");
        let dir = &temp.0;
        for sub in ["a", "b", "c/tool"] {
            std::fs::create_dir_all(dir.join(sub)).unwrap();
        }
        // Not executable in `a`, a directory in `c`, and executable in `b`.
        std::fs::write(dir.join("a/tool"), "").unwrap();
        std::fs::write(dir.join("b/tool"), "").unwrap();
        std::fs::set_permissions(dir.join("b/tool"), std::fs::Permissions::from_mode(0o755))
            .unwrap();
        let path = |dirs: &str| OsString::from(dirs);
        let find = |program: &str, path: Option<&OsString>| {
            find_program(Path::new(program), path.map(OsString::as_os_str), dir)
        };
        let error = |found: std::io::Result<PathBuf>| found.unwrap_err().raw_os_error();
        let all = path(&format!("/nonexistent:{0}/a:{0}/c:{0}/b", dir.display()));
        assert_eq!(find("tool", Some(&all)).unwrap(), dir.join("b/tool"));
        // Relative to the working directory, the empty entry too.
        assert_eq!(
            find("tool", Some(&path("a:c:b"))).unwrap(),
            dir.join("b/tool")
        );
        assert_eq!(error(find("tool", Some(&path("")))), Some(libc::ENOENT));
        // A file that cannot be executed, and a directory, are refused.
        assert_eq!(error(find("tool", Some(&path("a")))), Some(libc::EACCES));
        assert_eq!(error(find("tool", Some(&path("c")))), Some(libc::EACCES));
        assert_eq!(
            error(find("tool", Some(&path("nonexistent")))),
            Some(libc::ENOENT)
        );
        // A directory that cannot be searched, which a file of that name may
        // be in.
        std::fs::create_dir(dir.join("d")).unwrap();
        std::fs::write(dir.join("d/tool"), "").unwrap();
        std::fs::set_permissions(dir.join("d"), std::fs::Permissions::from_mode(0o000)).unwrap();
        let unsearchable = error(find("tool", Some(&path("d"))));
        std::fs::set_permissions(dir.join("d"), std::fs::Permissions::from_mode(0o755)).unwrap();
        // macOS's `execvp` tells `EACCES` only of a file that is there.
        let expected = if cfg!(target_os = "macos") {
            libc::ENOENT
        } else {
            libc::EACCES
        };
        assert_eq!(unsearchable, Some(expected));
        // A name with a slash is a path; without `PATH`, the system's.
        assert_eq!(find("./tool", Some(&all)).unwrap(), PathBuf::from("./tool"));
        let system = find("sh", None).unwrap();
        assert!(
            ["/usr/bin/sh", "/bin/sh"]
                .map(PathBuf::from)
                .contains(&system)
        );
        assert_eq!(error(find("", Some(&all))), Some(libc::ENOENT));
    }

    #[test]
    fn a_loop_of_links_stops_the_lookup_off_macos() {
        use std::os::unix::fs::PermissionsExt;
        let temp = TempDir::new("loop");
        for dir in ["a", "b"] {
            std::fs::create_dir(temp.0.join(dir)).unwrap();
        }
        // A link to itself, which `stat` refuses with `ELOOP`, then the
        // program in the next directory.
        std::os::unix::fs::symlink("tool", temp.0.join("a/tool")).unwrap();
        let tool = temp.0.join("b/tool");
        std::fs::write(&tool, "").unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let found = find_program(Path::new("tool"), Some(OsStr::new("a:b")), &temp.0);
        if cfg!(target_os = "macos") {
            assert_eq!(found.unwrap(), tool);
        } else {
            assert_eq!(found.unwrap_err().raw_os_error(), Some(libc::ELOOP));
        }
    }

    #[test]
    fn a_relative_working_directory_is_where_relative_entries_are() {
        use std::os::unix::fs::PermissionsExt;
        let temp = TempDir::new("relative");
        let tool = temp.0.join("wd/bin/tool");
        std::fs::create_dir_all(tool.parent().unwrap()).unwrap();
        std::fs::write(&tool, "").unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        // The working directory, relative to this one.
        let here = std::env::current_dir().unwrap();
        let mut relative = PathBuf::new();
        for _ in here.components().skip(1) {
            relative.push("..");
        }
        relative.push(temp.0.join("wd").strip_prefix("/").unwrap());
        let found = find_program(Path::new("tool"), Some(OsStr::new("bin")), &relative).unwrap();
        assert!(found.is_absolute(), "{}", found.display());
        assert_eq!(found.canonicalize().unwrap(), tool.canonicalize().unwrap());
    }

    #[test]
    fn the_child_execs_the_path_that_the_parent_found() {
        use std::io::Read;
        use std::os::unix::fs::PermissionsExt;
        // A script tells, as `$0`, the path that its exec was given: through
        // a relative entry of `PATH`, which `execvp` would pass on as it is,
        // the one that the parent found, made absolute.
        let temp = TempDir::new("exec");
        let tool = temp.0.join("bin/tool");
        std::fs::create_dir_all(tool.parent().unwrap()).unwrap();
        std::fs::write(&tool, "#!/bin/sh\necho \"exec $0\"\n").unwrap();
        std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(0o755)).unwrap();
        let mut options = Options::new(Program::command("tool", [""; 0]), "xterm-256color");
        options.working_directory = Some(temp.0.clone());
        options.env.push(("PATH".into(), "bin".into()));
        let pty = spawn(&options).unwrap();
        let mut text = String::new();
        pty.reader().unwrap().read_to_string(&mut text).unwrap();
        // The path as the lookup makes it, from the working directory made
        // absolute, which `TMPDIR` may not be.
        let found = std::path::absolute(&temp.0).unwrap().join("bin/tool");
        assert_eq!(text, format!("exec {}\r\n", found.display()));
    }

    #[test]
    fn a_directory_that_cannot_be_opened_fails_with_its_name() {
        let mut options = Options::new(Program::command("sh", ["-c", "true"]), "xterm-256color");
        options.working_directory = Some("/no/such/directory".into());
        let failed = spawn(&options).map(drop);
        assert!(
            matches!(&failed, Err(Error::WorkingDirectory { source, .. }) if source.kind() == ErrorKind::NotFound),
            "{failed:?}"
        );
        // The message names the directory, and the cause comes once, as
        // the source.
        let error = failed.unwrap_err();
        assert_eq!(error.to_string(), "cannot enter /no/such/directory");
        let source = std::error::Error::source(&error).map(ToString::to_string);
        assert_eq!(
            source.as_deref(),
            Some("No such file or directory (os error 2)")
        );
    }

    #[test]
    fn an_empty_working_directory_is_not_there() {
        let mut options = Options::new(Program::command("sh", ["-c", "true"]), "xterm-256color");
        options.working_directory = Some(PathBuf::new());
        let error = spawn(&options).unwrap_err();
        assert!(
            matches!(&error, Error::WorkingDirectory { source, .. } if source.raw_os_error() == Some(libc::ENOENT)),
            "{error:?}"
        );
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_file_that_only_an_acl_lets_run_is_passed_over() {
        use std::os::unix::fs::PermissionsExt;
        let temp = TempDir::new("acl");
        for (dir, mode) in [("a", 0o644), ("b", 0o755)] {
            std::fs::create_dir(temp.0.join(dir)).unwrap();
            let tool = temp.0.join(dir).join("tool");
            std::fs::write(&tool, "").unwrap();
            std::fs::set_permissions(&tool, std::fs::Permissions::from_mode(mode)).unwrap();
        }
        let user =
            String::from_utf8(Command::new("id").arg("-un").output().unwrap().stdout).unwrap();
        let granted = Command::new("chmod")
            .arg("+a")
            .arg(format!("{} allow execute", user.trim()))
            .arg(temp.0.join("a/tool"))
            .status()
            .unwrap();
        assert!(granted.success());
        let found = find_program(Path::new("tool"), Some(OsStr::new("a:b")), &temp.0).unwrap();
        assert_eq!(found, temp.0.join("b/tool"));
    }

    fn vars(pairs: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
        pairs
            .iter()
            .map(|&(name, value)| (name.into(), value.into()))
            .collect()
    }

    fn get<'a>(env: &'a BTreeMap<OsString, OsString>, name: &str) -> Option<&'a str> {
        env.get(OsStr::new(name)).and_then(|value| value.to_str())
    }

    #[test]
    fn the_environment_describes_this_terminal() {
        let mut options = Options::new(Program::command("sh", ["-c", "true"]), "xterm-256color");
        options.version = "1.2.3-20261101".to_owned();
        options.resources_dir = Some("/Applications/Lokyr.app/Contents/Resources".into());
        options.env = vars(&[("EDITOR", "vi"), ("COLORTERM", "24bit")]);
        let inherited = vars(&[
            ("PATH", "/usr/bin:/bin"),
            ("TERM", "dumb"),
            ("TERM_PROGRAM", "Apple_Terminal"),
            ("TERMINFO", "/opt/other/terminfo"),
            ("COLUMNS", "132"),
            ("LINES", "50"),
            ("LANG", "it_IT.UTF-8"),
        ]);
        let env = environment(&options, inherited);
        assert_eq!(get(&env, "PATH"), Some("/usr/bin:/bin"));
        assert_eq!(get(&env, "TERM"), Some("xterm-256color"));
        assert_eq!(get(&env, "TERM_PROGRAM"), Some("lokyr"));
        assert_eq!(get(&env, "TERM_PROGRAM_VERSION"), Some("1.2.3-20261101"));
        assert_eq!(
            get(&env, "LOKYR_RESOURCES_DIR"),
            Some("/Applications/Lokyr.app/Contents/Resources")
        );
        assert_eq!(get(&env, "EDITOR"), Some("vi"));
        assert_eq!(
            get(&env, "COLORTERM"),
            Some("24bit"),
            "the options come last"
        );
        for name in LEFT_OUT {
            assert_eq!(get(&env, name), None, "{name}");
        }
        assert_eq!(get(&env, "LANG"), Some("it_IT.UTF-8"), "a locale set stays");
    }

    #[test]
    fn the_app_s_command_comes_last_on_the_path() {
        let mut options = Options::new(Program::LoginShell, "xterm-256color");
        let path = |options: &Options, inherited: &[(&str, &str)]| {
            get(&environment(options, vars(inherited)), "PATH").map(str::to_owned)
        };
        // Without the app's directory, the path stays.
        assert_eq!(
            path(&options, &[("PATH", "/usr/bin:/bin")]).as_deref(),
            Some("/usr/bin:/bin")
        );
        options.binaries_dir = Some("/Applications/Lokyr.app/Contents/MacOS".into());
        assert_eq!(
            path(&options, &[("PATH", "/opt/homebrew/bin:/usr/bin")]).as_deref(),
            Some("/opt/homebrew/bin:/usr/bin:/Applications/Lokyr.app/Contents/MacOS")
        );
        // Once, as a terminal started from one of its panes has it already.
        let twice = "/Applications/Lokyr.app/Contents/MacOS:/usr/bin";
        assert_eq!(path(&options, &[("PATH", twice)]).as_deref(), Some(twice));
        // Without a path, or an empty one, after the system's commands.
        for inherited in [&[][..], &[("PATH", "")]] {
            assert_eq!(
                path(&options, inherited).as_deref(),
                Some("/usr/bin:/bin:/usr/sbin:/sbin:/Applications/Lokyr.app/Contents/MacOS")
            );
        }
        // A directory that no path can hold.
        options.binaries_dir = Some("/Volumes/a:b/Lokyr.app/Contents/MacOS".into());
        assert_eq!(
            path(&options, &[("PATH", "/usr/bin")]).as_deref(),
            Some("/usr/bin")
        );
    }

    #[test]
    fn a_utf8_locale_is_set_when_none_is() {
        let options = Options::new(Program::LoginShell, "xterm-256color");
        let env = environment(&options, vars(&[("HOME", "/Users/me")]));
        assert_eq!(get(&env, "LANG"), Some("en_US.UTF-8"));
        assert_eq!(get(&env, "COLORTERM"), Some("truecolor"));
        assert_eq!(get(&env, "LOKYR_RESOURCES_DIR"), None);
        // An empty variable sets no locale; any of the three does.
        let env = environment(&options, vars(&[("LANG", "")]));
        assert_eq!(get(&env, "LANG"), Some("en_US.UTF-8"));
        for name in ["LC_ALL", "LC_CTYPE"] {
            let env = environment(&options, vars(&[(name, "C.UTF-8")]));
            assert_eq!(get(&env, "LANG"), None, "{name}");
        }
        let stale = environment(&options, vars(&[("LOKYR_RESOURCES_DIR", "/old")]));
        assert_eq!(get(&stale, "LOKYR_RESOURCES_DIR"), None);
    }

    #[test]
    fn terminfo_points_to_the_entry_that_the_app_keeps() {
        let mut options = Options::new(Program::command("sh", ["-c", "true"]), "xterm-lokyr");
        let inherited = || vars(&[("TERMINFO", "/opt/other/terminfo")]);
        // Without the entry's directory, there is none to point to, the
        // resources' or not.
        options.resources_dir = Some("/Applications/Lokyr.app/Contents/Resources".into());
        assert_eq!(get(&environment(&options, inherited()), "TERMINFO"), None);
        options.terminfo_dir = Some("/Applications/Lokyr.app/Contents/Resources/terminfo".into());
        assert_eq!(
            get(&environment(&options, inherited()), "TERMINFO"),
            Some("/Applications/Lokyr.app/Contents/Resources/terminfo")
        );
        // And for the entry's other name.
        options.term = "lokyr".to_owned();
        assert_eq!(
            get(&environment(&options, inherited()), "TERMINFO"),
            Some("/Applications/Lokyr.app/Contents/Resources/terminfo")
        );
        // Another TERM finds its entry where the system keeps it.
        options.term = "xterm-256color".to_owned();
        assert_eq!(get(&environment(&options, inherited()), "TERMINFO"), None);
    }

    #[test]
    fn quotes_survive_a_shell() {
        assert_eq!(quoted(OsStr::new("/bin/zsh")), b"'/bin/zsh'");
        assert_eq!(quoted(OsStr::new("it's")), b"'it'\\''s'");
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_login_shell_starts_through_login() {
        let account = Account {
            name: "me".into(),
            home: "/Users/me".into(),
            shell: "/opt/my shell/fish".into(),
        };
        let (program, args, arg0) = command_line(&Program::LoginShell, &account, &[]);
        assert_eq!(program, Path::new("/usr/bin/login"));
        assert_eq!(
            args,
            [
                "-flp",
                "me",
                "/bin/bash",
                "--noprofile",
                "--norc",
                "-c",
                "( exec -l -a 'fish' '/opt/my shell/fish' ); status=$?; \
                 printf '\\033]133;D;%d\\007' \"$status\"; exit \"$status\""
            ]
        );
        assert_eq!(arg0, None);
        // A command, which the shell runs as a login shell.
        let command = Program::LoginCommand {
            command: "exec man -- it's".into(),
        };
        let (_, args, _) = command_line(&command, &account, &[]);
        assert_eq!(args[0], "-flpq");
        assert_eq!(
            args[6],
            "( exec -l -a 'fish' '/opt/my shell/fish' -l -c 'exec man -- it'\\''s' ); status=$?; \
             printf '\\033]133;D;%d\\007' \"$status\"; exit \"$status\""
        );
        // Of a shell whose language is another, the command alone.
        for (shell, name) in [("/bin/tcsh", "tcsh"), ("/usr/local/bin/nu", "nu")] {
            let account = Account {
                shell: shell.into(),
                ..account.clone()
            };
            let (_, args, _) = command_line(&command, &account, &[]);
            assert_eq!(
                args[6],
                format!(
                    "( exec -l -a '{name}' '{shell}' -c 'exec man -- it'\\''s' ); status=$?; \
                     printf '\\033]133;D;%d\\007' \"$status\"; exit \"$status\""
                )
                .as_str()
            );
        }
    }

    #[test]
    fn a_shell_s_integration_goes_by_its_name() {
        let dir = Path::new("/App/Resources/shell-integration");
        let pair = |name: &str, value: &str| (OsString::from(name), OsString::from(value));
        let env: BTreeMap<OsString, OsString> = [
            pair("ZDOTDIR", "/Users/me/.zsh"),
            pair("XDG_DATA_DIRS", "/opt/share"),
            pair("ENV", "/Users/me/.shrc"),
        ]
        .into();
        // zsh, of the user's own ZDOTDIR kept, a login shell's name too.
        for shell in ["/bin/zsh", "-zsh"] {
            let zsh = integration(Path::new(shell), dir, &env).unwrap();
            assert!(zsh.args.is_empty());
            assert_eq!(
                zsh.env,
                [
                    pair("ZDOTDIR", "/App/Resources/shell-integration/zsh"),
                    pair("LOKYR_ZSH_ZDOTDIR", "/Users/me/.zsh"),
                ]
            );
        }
        // bash, in POSIX mode, of the user's own ENV kept; but macOS's own.
        let bash = integration(Path::new("/opt/homebrew/bin/bash"), dir, &env).unwrap();
        assert_eq!(bash.args, ["--posix"]);
        assert_eq!(
            bash.env,
            [
                pair("ENV", "/App/Resources/shell-integration/bash/lokyr.bash"),
                pair("LOKYR_BASH_INJECT", "1"),
                pair("LOKYR_BASH_HISTFILE", "1"),
                pair("LOKYR_BASH_ENV", "/Users/me/.shrc"),
            ]
        );
        // Of a history's file that the environment names, that one.
        let mut named = env.clone();
        named.extend([pair("HISTFILE", "/Users/me/history")]);
        let bash = integration(Path::new("/opt/homebrew/bin/bash"), dir, &named).unwrap();
        assert!(
            bash.env
                .iter()
                .all(|(name, _)| name != "LOKYR_BASH_HISTFILE"),
            "{:?}",
            bash.env
        );
        assert_eq!(
            integration(Path::new("/bin/bash"), dir, &env).is_none(),
            cfg!(target_os = "macos")
        );
        // fish, of the folder before the others, or before the default's.
        let fish = integration(Path::new("/opt/homebrew/bin/fish"), dir, &env).unwrap();
        assert_eq!(
            fish.env,
            [
                pair(
                    "XDG_DATA_DIRS",
                    "/App/Resources/shell-integration:/opt/share"
                ),
                pair(
                    "LOKYR_SHELL_INTEGRATION_XDG_DIR",
                    "/App/Resources/shell-integration"
                ),
            ]
        );
        // Of none, the defaults', and the script told to take it away.
        let bare = integration(Path::new("fish"), dir, &BTreeMap::new()).unwrap();
        assert_eq!(
            bare.env[0],
            pair(
                "XDG_DATA_DIRS",
                "/App/Resources/shell-integration:/usr/local/share:/usr/share"
            )
        );
        assert_eq!(bare.env[2], pair("LOKYR_SHELL_INTEGRATION_XDG_UNSET", "1"));
        assert!(integration(Path::new("fish"), Path::new("/a:b"), &env).is_none());
        // Another shell, none.
        for shell in ["/bin/sh", "/bin/dash", "/usr/bin/nu"] {
            assert!(
                integration(Path::new(shell), dir, &env).is_none(),
                "{shell}"
            );
        }
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_login_shell_takes_its_integration_s_arguments() {
        let account = Account {
            name: "me".into(),
            home: "/Users/me".into(),
            shell: "/opt/homebrew/bin/bash".into(),
        };
        let (_, args, _) = command_line(&Program::LoginShell, &account, &["--posix".into()]);
        assert_eq!(
            args[6],
            "( exec -l -a 'bash' '/opt/homebrew/bin/bash' '--posix' ); status=$?; \
             printf '\\033]133;D;%d\\007' \"$status\"; exit \"$status\""
        );
        let program = Program::command("/bin/zsh", Vec::<String>::new());
        let (_, args, _) = command_line(&program, &account, &["-x".into()]);
        assert_eq!(args, ["-x"]);
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn a_login_command_runs_in_the_login_shell() {
        use std::io::Read;
        use std::os::unix::fs::PermissionsExt;

        // A shell of its own, which tells its first argument and runs its
        // command: a script's `$0` is its path, whatever its name is.
        let directory =
            std::env::temp_dir().join(format!("lokyr-login-command-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        let shell = directory.join("shell");
        std::fs::write(&shell, "#!/bin/sh\necho \"with $1\"\neval \"$2\"\n").unwrap();
        std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o755)).unwrap();
        let account = Account {
            shell,
            ..Account::current()
        };
        let command = Program::LoginCommand {
            command: "echo ran; exit 4".into(),
        };
        let (program, args, _) = command_line(&command, &account, &[]);
        let options = Options::new(Program::Command { program, args }, "dumb");
        let pty = spawn(&options).unwrap();
        let mut text = String::new();
        pty.reader().unwrap().read_to_string(&mut text).unwrap();
        assert!(text.contains("with -c"), "{text:?}");
        assert!(!text.contains("Last login"), "{text:?}");
        assert!(text.contains("ran"), "{text:?}");
        assert!(text.contains("\x1b]133;D;4\x07"), "{text:?}");
        std::fs::remove_dir_all(directory).unwrap();
    }

    #[cfg(target_os = "macos")]
    #[test]
    fn the_login_shell_s_status_comes_through_its_terminal() {
        use std::io::Read;
        use std::os::unix::fs::PermissionsExt;

        // A shell of its own, which exits with 3, or a signal ends.
        let directory = std::env::temp_dir().join(format!("lokyr-login-{}", std::process::id()));
        std::fs::create_dir_all(&directory).unwrap();
        for (script, status) in [("exit 3", "3"), ("kill -9 $$", "137")] {
            let shell = directory.join("shell");
            std::fs::write(&shell, format!("#!/bin/sh\n{script}\n")).unwrap();
            std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o755)).unwrap();
            let account = Account {
                shell,
                ..Account::current()
            };
            let (program, args, _) = command_line(&Program::LoginShell, &account, &[]);
            let options = Options::new(Program::Command { program, args }, "dumb");
            let mut pty = spawn(&options).unwrap();
            let mut text = String::new();
            pty.reader().unwrap().read_to_string(&mut text).unwrap();
            assert!(
                text.contains(&format!("\x1b]133;D;{status}\x07")),
                "{script}: {text:?}"
            );
            // `login`'s own status, which tells nothing.
            assert_eq!(pty.wait().unwrap(), Exit::Code(0));
        }
        std::fs::remove_dir_all(directory).unwrap();
    }

    /// Arguments that a shell would read as its own words, were they in
    /// its line: blanks, quotes, its expansions, an empty one, a line's
    /// end and an option's dash.
    const ODD: [&str; 13] = [
        "",
        "a b",
        "it's",
        "$(touch it)",
        "*",
        "-l",
        "x\ny",
        "\"q\"",
        ";ls",
        "\\",
        "!!",
        "$HOME",
        "`id`",
    ];

    #[cfg(target_os = "macos")]
    #[test]
    fn a_login_program_s_path_and_arguments_are_bash_s_own_never_its_line() {
        let account = |shell: &str| Account {
            name: "me".into(),
            home: "/Users/me".into(),
            shell: shell.into(),
        };
        let program = Program::LoginProgram {
            program: "/Applications/Lokyr.app/Contents/MacOS/lokyr".into(),
            args: ODD.iter().map(OsString::from).collect(),
        };
        let tail =
            "\"$@\" ); status=$?; printf '\\033]133;D;%d\\007' \"$status\"; exit \"$status\"";
        for (shell, exec) in [
            (
                "/bin/zsh",
                "( exec -l -a 'zsh' '/bin/zsh' -l -c 'exec \"$0\" \"$@\"' ",
            ),
            (
                "/opt/my shell/bash",
                "( exec -l -a 'bash' '/opt/my shell/bash' -l -c 'exec \"$0\" \"$@\"' ",
            ),
            (
                "/opt/homebrew/bin/fish",
                "( exec -l -a 'fish' '/opt/homebrew/bin/fish' -l -c 'exec $argv' ",
            ),
            // Shells whose language is another: the program of no shell.
            ("/bin/tcsh", "( exec "),
            ("/bin/csh", "( exec "),
            ("/usr/local/bin/nu", "( exec "),
            ("/bin/-zsh", "( exec "),
        ] {
            let (path, args, arg0) = command_line(&program, &account(shell), &[]);
            assert_eq!(path, Path::new("/usr/bin/login"), "{shell}");
            assert_eq!(arg0, None);
            let mut expected: Vec<OsString> = [
                "-flpq",
                "me",
                "/bin/bash",
                "--noprofile",
                "--norc",
                "-c",
                &format!("{exec}{tail}"),
                "bash",
                "/Applications/Lokyr.app/Contents/MacOS/lokyr",
            ]
            .into_iter()
            .map(OsString::from)
            .collect();
            expected.extend(ODD.iter().map(OsString::from));
            assert_eq!(args, expected, "{shell}");
        }
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn a_login_program_s_path_and_arguments_are_its_shell_s_own_never_its_line() {
        let account = |shell: &str| Account {
            name: "me".into(),
            home: "/home/me".into(),
            shell: shell.into(),
        };
        let program = Program::LoginProgram {
            program: "/usr/bin/lokyr".into(),
            args: ODD.iter().map(OsString::from).collect(),
        };
        for (shell, line) in [
            ("/usr/bin/zsh", Some("exec \"$0\" \"$@\"")),
            ("/bin/sh", Some("exec \"$0\" \"$@\"")),
            ("/usr/bin/fish", Some("exec $argv")),
            ("/usr/bin/tcsh", None),
            ("/usr/bin/nu", None),
        ] {
            let (path, args, arg0) = command_line(&program, &account(shell), &[]);
            let odd = ODD.iter().map(OsString::from);
            match line {
                Some(line) => {
                    assert_eq!(path, Path::new(shell));
                    let name = Path::new(shell).file_name().unwrap();
                    assert_eq!(
                        arg0,
                        Some(OsString::from(format!("-{}", name.to_str().unwrap())))
                    );
                    let mut expected: Vec<OsString> = ["-l", "-c", line, "/usr/bin/lokyr"]
                        .into_iter()
                        .map(OsString::from)
                        .collect();
                    expected.extend(odd);
                    assert_eq!(args, expected, "{shell}");
                }
                None => {
                    assert_eq!(path, Path::new("/usr/bin/lokyr"), "{shell}");
                    assert_eq!(arg0, None);
                    assert_eq!(args, odd.collect::<Vec<_>>(), "{shell}");
                }
            }
        }
    }

    /// A folder of the test's, which goes with it.
    struct Folder(PathBuf);

    impl Folder {
        fn new(test: &str) -> Self {
            let path = std::env::temp_dir().join(format!("lokyr-{test}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&path);
            std::fs::create_dir_all(&path).unwrap();
            Self(path)
        }

        /// An executable script of `text`, named `name`.
        fn script(&self, name: &str, text: &str) -> PathBuf {
            use std::os::unix::fs::PermissionsExt;
            let path = self.0.join(name);
            std::fs::write(&path, text).unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
            path
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    /// The program of the tests of a login program: it tells `FROM_LOGIN`
    /// and each of its arguments, a line each, and exits of `EXIT`.
    const TELLS: &str = "#!/bin/sh\nprintf 'login=%s\\n' \"${FROM_LOGIN-}\"\nfor arg in \"$@\"; do \
                         printf '[%s]\\n' \"$arg\"; done\nexit \"${EXIT:-0}\"\n";

    /// What [`TELLS`] writes of `args`, as `from_login` gives its variable.
    fn told(from_login: &str) -> String {
        let mut told = format!("login={from_login}\n");
        for arg in ODD {
            told.push_str(&format!("[{arg}]\n"));
        }
        told
    }

    #[test]
    fn a_login_program_runs_of_the_environment_of_each_shell_s_login_files() {
        // Each shell that this machine has, of a home of the test's whose
        // login files set a variable: the program gets it, and its own
        // arguments whole, none of them read by the shell.
        let folder = Folder::new("login-program-files");
        let home = folder.0.join("home");
        std::fs::create_dir_all(home.join(".config/fish")).unwrap();
        for file in [".zprofile", ".profile", ".bash_profile"] {
            std::fs::write(home.join(file), "export FROM_LOGIN=yes\n").unwrap();
        }
        std::fs::write(
            home.join(".config/fish/config.fish"),
            "set -gx FROM_LOGIN yes\n",
        )
        .unwrap();
        let program = folder.script("tells", TELLS);
        let witness = folder.0.join("it");
        let mut ran = Vec::new();
        for shell in [
            "/bin/sh",
            "/bin/bash",
            "/bin/zsh",
            "/bin/dash",
            "/bin/ksh",
            "/usr/bin/zsh",
            "/usr/bin/dash",
            "/opt/homebrew/bin/bash",
            "/opt/homebrew/bin/fish",
            "/usr/bin/fish",
        ] {
            if !Path::new(shell).is_file() {
                continue;
            }
            let account = Account {
                name: "me".into(),
                home: home.clone(),
                shell: shell.into(),
            };
            let login = Program::LoginProgram {
                program: program.clone(),
                args: ODD.iter().map(OsString::from).collect(),
            };
            let (path, args, arg0) = command_line(&login, &account, &[]);
            // Past `login`, whose home would be the user's own.
            let (path, args) = if cfg!(target_os = "macos") {
                (PathBuf::from(&args[2]), args[3..].to_vec())
            } else {
                (path, args)
            };
            let mut command = std::process::Command::new(&path);
            if let Some(arg0) = arg0 {
                std::os::unix::process::CommandExt::arg0(&mut command, arg0);
            }
            let output = command
                .args(&args)
                .current_dir(&folder.0)
                .env_clear()
                .env("HOME", &home)
                .env("XDG_CONFIG_HOME", home.join(".config"))
                .env("PATH", "/usr/bin:/bin")
                .env("EXIT", "7")
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&output.stdout);
            let told = told("yes");
            // The shell's status: the program's own, and on macOS the line
            // that tells it through `login`.
            if cfg!(target_os = "macos") {
                assert_eq!(text, format!("{told}\x1b]133;D;7\x07"), "{shell}");
            } else {
                assert_eq!(text, told, "{shell}");
            }
            assert_eq!(output.status.code(), Some(7), "{shell}");
            assert!(!witness.exists(), "{shell}");
            ran.push(shell);
        }
        assert!(ran.len() >= 2, "{ran:?}");
    }

    #[test]
    fn a_login_command_runs_of_the_environment_of_each_shell_s_login_files() {
        // Each shell that this machine has, of a home of the test's whose
        // login files set a variable: the command that it runs gets it,
        // bash's too, which reads no login files of a command but of `-l`.
        let folder = Folder::new("login-command-files");
        let home = folder.0.join("home");
        std::fs::create_dir_all(home.join(".config/fish")).unwrap();
        for file in [".zprofile", ".profile", ".bash_profile"] {
            std::fs::write(home.join(file), "export FROM_LOGIN=yes\n").unwrap();
        }
        std::fs::write(
            home.join(".config/fish/config.fish"),
            "set -gx FROM_LOGIN yes\n",
        )
        .unwrap();
        let program = folder.script("tells", TELLS);
        let mut ran = Vec::new();
        for shell in [
            "/bin/sh",
            "/bin/bash",
            "/bin/zsh",
            "/bin/dash",
            "/bin/ksh",
            "/usr/bin/zsh",
            "/usr/bin/dash",
            "/opt/homebrew/bin/bash",
            "/opt/homebrew/bin/fish",
            "/usr/bin/fish",
        ] {
            if !Path::new(shell).is_file() {
                continue;
            }
            let account = Account {
                name: "me".into(),
                home: home.clone(),
                shell: shell.into(),
            };
            let mut command = OsString::from("exec ");
            command.push(OsString::from_vec(quoted(program.as_os_str())));
            let login = Program::LoginCommand { command };
            let (path, args, arg0) = command_line(&login, &account, &[]);
            // Past `login`, whose home would be the user's own.
            let (path, args) = if cfg!(target_os = "macos") {
                (PathBuf::from(&args[2]), args[3..].to_vec())
            } else {
                (path, args)
            };
            let mut command = std::process::Command::new(&path);
            if let Some(arg0) = arg0 {
                std::os::unix::process::CommandExt::arg0(&mut command, arg0);
            }
            let output = command
                .args(&args)
                .current_dir(&folder.0)
                .env_clear()
                .env("HOME", &home)
                .env("XDG_CONFIG_HOME", home.join(".config"))
                .env("PATH", "/usr/bin:/bin")
                .env("EXIT", "7")
                .output()
                .unwrap();
            let text = String::from_utf8_lossy(&output.stdout);
            // The shell's status: the command's own, and on macOS the line
            // that tells it through `login`.
            if cfg!(target_os = "macos") {
                assert_eq!(text, "login=yes\n\x1b]133;D;7\x07", "{shell}");
            } else {
                assert_eq!(text, "login=yes\n", "{shell}");
            }
            assert_eq!(output.status.code(), Some(7), "{shell}");
            ran.push(shell);
        }
        assert!(ran.len() >= 2, "{ran:?}");
    }

    #[test]
    fn a_login_program_starts_through_login_of_the_shell_s_environment() {
        use std::io::Read;

        // A shell of the test's, of the POSIX language by its name, which
        // sets a variable as login files do, and runs its command line.
        let folder = Folder::new("login-program");
        let shell = folder.script(
            "sh",
            "#!/bin/sh\nexport FROM_LOGIN=yes\nexec /bin/sh \"$@\"\n",
        );
        let program = folder.script("tells", TELLS);
        let account = Account {
            shell,
            ..Account::current()
        };
        let login = Program::LoginProgram {
            program,
            args: ODD.iter().map(OsString::from).collect(),
        };
        let (path, args, _) = command_line(&login, &account, &[]);
        let options = Options::new(
            Program::Command {
                program: path,
                args,
            },
            "dumb",
        );
        let pty = spawn(&options).unwrap();
        let mut text = String::new();
        pty.reader().unwrap().read_to_string(&mut text).unwrap();
        let text = text.replace("\r\n", "\n");
        assert!(text.contains(&told("yes")), "{text:?}");
        assert!(!text.contains("Last login"), "{text:?}");
        if cfg!(target_os = "macos") {
            assert!(text.contains("\x1b]133;D;0\x07"), "{text:?}");
        }
        assert!(!folder.0.join("it").exists());
    }

    #[test]
    fn a_login_program_of_a_shell_of_another_language_runs_of_no_shell() {
        use std::io::Read;

        // A shell that runs nothing, named as one whose language is
        // another: the program runs, its arguments whole.
        let folder = Folder::new("login-program-other");
        let shell = folder.script("nu", "#!/bin/sh\nexit 9\n");
        let program = folder.script("tells", TELLS);
        let account = Account {
            shell,
            ..Account::current()
        };
        let login = Program::LoginProgram {
            program,
            args: ODD.iter().map(OsString::from).collect(),
        };
        let (path, args, _) = command_line(&login, &account, &[]);
        let options = Options::new(
            Program::Command {
                program: path,
                args,
            },
            "dumb",
        );
        let pty = spawn(&options).unwrap();
        let mut text = String::new();
        pty.reader().unwrap().read_to_string(&mut text).unwrap();
        let text = text.replace("\r\n", "\n");
        assert!(text.contains(&told("")), "{text:?}");
    }

    #[cfg(not(target_os = "macos"))]
    #[test]
    fn the_login_shell_has_a_dash_before_its_name() {
        let account = Account {
            name: "me".into(),
            home: "/home/me".into(),
            shell: "/usr/bin/fish".into(),
        };
        let (program, args, arg0) = command_line(&Program::LoginShell, &account, &[]);
        assert_eq!(program, Path::new("/usr/bin/fish"));
        assert!(args.is_empty());
        assert_eq!(arg0, Some("-fish".into()));
        let command = Program::LoginCommand {
            command: "exec man -- ls".into(),
        };
        let (program, args, arg0) = command_line(&command, &account, &[]);
        assert_eq!(program, Path::new("/usr/bin/fish"));
        assert_eq!(args, ["-l", "-c", "exec man -- ls"]);
        assert_eq!(arg0, Some("-fish".into()));
        // Of a shell whose language is another, the command alone.
        let account = Account {
            shell: "/usr/bin/tcsh".into(),
            ..account
        };
        let (_, args, arg0) = command_line(&command, &account, &[]);
        assert_eq!(args, ["-c", "exec man -- ls"]);
        assert_eq!(arg0, Some("-tcsh".into()));
    }

    #[test]
    fn stop_group_stops_a_group_whole_and_never_its_caller_s_nor_launchd_s() {
        // Of no group, which would be the caller's own, nor launchd's.
        assert!(!stop_group(0));
        assert!(!stop_group(1));
        assert!(!stop_group(u32::MAX));
        // A group's leader and the child that it left, which holds their
        // output open: both stopped, the output's end read.
        let mut command = std::process::Command::new("/bin/sh");
        command
            .args(["-c", "sleep 30 & echo ready; exec sleep 30"])
            .stdout(std::process::Stdio::piped());
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let mut child = command.spawn().unwrap();
        let mut stdout = std::io::BufReader::new(child.stdout.take().unwrap());
        // The child left running first, as the line after it tells.
        let mut ready = String::new();
        std::io::BufRead::read_line(&mut stdout, &mut ready).unwrap();
        assert_eq!(ready, "ready\n");
        let start = std::time::Instant::now();
        assert!(stop_group(child.id()));
        let mut output = Vec::new();
        std::io::Read::read_to_end(&mut stdout, &mut output).unwrap();
        // Read to its end long before the child left alone would end it.
        assert!(
            start.elapsed() < std::time::Duration::from_secs(20),
            "{:?}",
            start.elapsed()
        );
        let status = child.wait().unwrap();
        assert_eq!(
            std::os::unix::process::ExitStatusExt::signal(&status),
            Some(libc::SIGKILL)
        );
    }

    #[test]
    fn the_account_is_read() {
        let account = Account::current();
        assert!(!account.name.is_empty());
        assert!(account.home.is_absolute());
        assert!(account.shell.is_absolute());
    }
}
