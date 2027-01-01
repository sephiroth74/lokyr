//! Programs started in a PTY, as a shell sees them.

use std::io::{Read, Write};
use std::os::unix::fs::OpenOptionsExt;
use std::sync::mpsc;
use std::time::Duration;

use lokyr_pty::{Exit, Options, Program, PtyReader, ReadOutcome, Size, spawn};

/// What the program writes, read on a thread of its own so that a test
/// gives up rather than hang.
struct Output {
    chunks: mpsc::Receiver<Vec<u8>>,
    text: String,
}

impl Output {
    fn new(mut reader: PtyReader) -> Self {
        let (sender, chunks) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                if sender.send(buffer[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        Self {
            chunks,
            text: String::new(),
        }
    }

    /// Everything read until `needle` came.
    fn until(&mut self, needle: &str) -> &str {
        while !self.text.contains(needle) {
            match self.chunks.recv_timeout(Duration::from_secs(10)) {
                Ok(chunk) => self.text.push_str(&String::from_utf8_lossy(&chunk)),
                Err(_) => panic!("{needle:?} never came, after {:?}", self.text),
            }
        }
        &self.text
    }

    /// Everything read until the end, once the program has gone.
    fn rest(mut self) -> String {
        while let Ok(chunk) = self.chunks.recv_timeout(Duration::from_secs(10)) {
            self.text.push_str(&String::from_utf8_lossy(&chunk));
        }
        self.text
    }
}

fn sh(script: &str) -> Program {
    Program::command("/bin/sh", ["-c", script])
}

#[test]
fn a_shell_reads_its_terminal_and_term() {
    // `[ -t 0 ]` rather than `tty`: macOS's `ttyname`, which `tty` calls,
    // looks for the terminal's name by reading `/dev` an entry at a time,
    // and at times misses one that is there. The name is checked below,
    // through the device that it opens.
    let script = r#"[ -t 0 ] && echo terminal; echo "$TERM"; echo controlling > /dev/tty; read line; echo "got $line""#;
    let pty = spawn(&Options::new(sh(script), "xterm-test")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    let text = output.until("controlling\r\n").to_owned();
    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines[0], "terminal", "the shell's input is a terminal");
    assert_eq!(lines[1], "xterm-test");
    // Writing to /dev/tty works only with a controlling terminal, which
    // is the PTY, since it came back here.
    assert_eq!(lines[2], "controlling");
    let pid = pty.process_id();
    // SAFETY: `getsid` only reads the session of a process.
    let session = unsafe { libc::getsid(pid as libc::pid_t) };
    assert_eq!(session, pid as libc::pid_t, "the shell leads its session");
    assert_eq!(
        pty.foreground_process_group(),
        Some(pid),
        "and its terminal's foreground"
    );
    // The name is the terminal's: what is written to it comes out of the
    // master.
    assert!(pty.tty_name().starts_with("/dev/"));
    let mut named = std::fs::OpenOptions::new()
        .write(true)
        .custom_flags(libc::O_NOCTTY)
        .open(pty.tty_name())
        .unwrap();
    named.write_all(b"through its name\n").unwrap();
    drop(named);
    // What is typed reaches the shell's input, which the terminal is.
    pty.writer().unwrap().write_all(b"typed\n").unwrap();
    let rest = output.rest();
    assert!(rest.contains("through its name\r\n"), "{rest:?}");
    assert!(rest.contains("got typed\r\n"), "{rest:?}");
}

#[test]
fn the_program_gets_the_environment_and_the_size() {
    let dir = std::env::temp_dir().canonicalize().unwrap();
    let mut options = Options::new(
        sh(r#"echo "$COLORTERM $TERM_PROGRAM $LOKYR_RESOURCES_DIR"; pwd; stty size"#),
        "xterm-256color",
    );
    options.working_directory = Some(dir.clone());
    options.resources_dir = Some("/resources".into());
    options.size = Size {
        cols: 100,
        rows: 30,
        width: 800,
        height: 600,
    };
    let pty = spawn(&options).unwrap();
    // The end reads as the end, once the program has gone.
    let mut text = String::new();
    pty.reader().unwrap().read_to_string(&mut text).unwrap();
    let lines: Vec<&str> = text.split("\r\n").collect();
    assert_eq!(lines[0], "truecolor lokyr /resources");
    assert_eq!(lines[1], dir.to_str().unwrap());
    assert_eq!(lines[2], "30 100");
}

/// The soft limit of this process's descriptors.
fn descriptor_limit() -> u64 {
    let mut limit = libc::rlimit {
        rlim_cur: 0,
        rlim_max: 0,
    };
    // SAFETY: `getrlimit` writes the limits into `limit`.
    let read = unsafe { libc::getrlimit(libc::RLIMIT_NOFILE, &raw mut limit) };
    assert_eq!(read, 0, "{}", std::io::Error::last_os_error());
    limit.rlim_cur
}

/// The cap that macOS puts on a process's descriptors, whatever its limit,
/// or 0 if it cannot be read; none elsewhere.
fn descriptor_cap() -> u64 {
    #[cfg(target_os = "macos")]
    {
        let mut cap: libc::c_int = 0;
        let mut size = size_of::<libc::c_int>();
        // SAFETY: `sysctlbyname` writes an `int` into `cap`, as `size` says.
        let read = unsafe {
            libc::sysctlbyname(
                c"kern.maxfilesperproc".as_ptr(),
                (&raw mut cap).cast(),
                &raw mut size,
                std::ptr::null_mut(),
                0,
            )
        };
        if read != 0 {
            return 0;
        }
        u64::try_from(cap).unwrap_or(0)
    }
    #[cfg(not(target_os = "macos"))]
    u64::MAX
}

/// A copy of `file`'s descriptor at `at` or the lowest free one above it,
/// without the mark that closes it on exec, as one that a CI runner or a
/// launcher leaves open; closed when it drops.
struct Inherited(libc::c_int);

impl Inherited {
    fn new(file: &std::fs::File, at: libc::c_int) -> Self {
        use std::os::fd::AsRawFd;
        // SAFETY: `fcntl` duplicates the file's descriptor, which stays
        // open, and the copy has no mark.
        let fd = unsafe { libc::fcntl(file.as_raw_fd(), libc::F_DUPFD, at) };
        assert!(fd >= at, "{}", std::io::Error::last_os_error());
        Self(fd)
    }
}

impl Drop for Inherited {
    fn drop(&mut self) {
        // SAFETY: the descriptor is this value's, and nothing else uses it.
        unsafe { libc::close(self.0) };
    }
}

#[test]
fn the_program_starts_at_home_with_only_the_terminal_open() {
    let limit = descriptor_limit();
    let file = std::fs::File::open("/dev/null").unwrap();
    // A descriptor below the soft limit, which is 256 in the shells that
    // launchd starts, and one past 65 536 where the limit and the system's
    // cap for a process allow it.
    let low = Inherited::new(&file, libc::c_int::try_from(limit.min(500) - 1).unwrap());
    let high = (limit.min(descriptor_cap()) > 70_000).then(|| Inherited::new(&file, 70_000));
    // Every descriptor that the program could have, past the standard ones,
    // as the tests running at once can open many, and the high one.
    let high_fd = high.as_ref().map_or(70_000, |high| high.0);
    let script = format!(
        r#"pwd; for fd in $(seq 3 1023) {high_fd}; do [ -e /dev/fd/$fd ] && echo "open $fd"; done; echo done"#
    );
    let pty = spawn(&Options::new(sh(&script), "xterm-256color")).unwrap();
    drop((low, high));
    let mut text = String::new();
    pty.reader().unwrap().read_to_string(&mut text).unwrap();
    let home = std::path::PathBuf::from(std::env::var_os("HOME").unwrap());
    let home = home.canonicalize().unwrap();
    // No descriptor past standard input, output and error: neither side of
    // the terminal leaks into the program.
    assert_eq!(text, format!("{}\r\ndone\r\n", home.display()));
}

#[test]
fn signals_ignored_here_have_their_default_action_in_the_program() {
    // SAFETY: ignoring SIGUSR1 installs no handler, and no test sends it to
    // this process.
    let before = unsafe { libc::signal(libc::SIGUSR1, libc::SIG_IGN) };
    let pty = spawn(&Options::new(
        sh(r#"echo started; kill -USR1 $$; echo survived"#),
        "xterm-256color",
    ));
    // SAFETY: as above, putting back what was there.
    unsafe { libc::signal(libc::SIGUSR1, before) };
    let text = Output::new(pty.unwrap().reader().unwrap()).rest();
    assert!(text.contains("started"));
    assert!(!text.contains("survived"), "SIGUSR1 ended the shell");
}

#[test]
fn a_program_that_cannot_start_is_an_error() {
    let options = Options::new(Program::command("/nonexistent/program", ["x"]), "xterm");
    let error = spawn(&options).unwrap_err();
    // The message leaves the cause to the source, so that a chain of errors
    // tells it once.
    assert_eq!(error.to_string(), "cannot start /nonexistent/program");
    let source = std::error::Error::source(&error)
        .and_then(|source| source.downcast_ref::<std::io::Error>())
        .map(std::io::Error::kind);
    assert_eq!(source, Some(std::io::ErrorKind::NotFound), "{error:?}");
}

#[test]
fn a_pseudo_terminal_that_cannot_open_leaves_the_cause_to_the_source() {
    let error = lokyr_pty::Error::Open(std::io::Error::other("no terminals"));
    assert_eq!(error.to_string(), "cannot open a pseudo-terminal");
    let source = std::error::Error::source(&error).map(ToString::to_string);
    assert_eq!(source.as_deref(), Some("no terminals"));
}

#[test]
#[ignore = "starts the user's login shell, with their configuration"]
fn the_login_shell_is_a_login_shell() {
    let pty = spawn(&Options::new(Program::LoginShell, "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    pty.writer()
        .unwrap()
        .write_all(b"echo \"login:$0\"; exit\r")
        .unwrap();
    let text = output.until("login:-").to_owned();
    assert!(text.contains("login:-"), "{text}");
}

#[test]
#[ignore = "starts the user's login shell, with their configuration"]
fn a_login_shell_closed_as_it_starts_leaves_nothing_behind() {
    // Closed as it starts, as a tab opened and closed at once, at times
    // across its start: the shell, which runs in `login`'s group then, may
    // wait to open the closed terminal, until a signal comes.
    let logins: Vec<u32> = (0..30)
        .map(|step| {
            let pty = spawn(&Options::new(Program::LoginShell, "xterm-256color")).unwrap();
            std::thread::sleep(Duration::from_millis(step * 5));
            pty.process_id()
        })
        .collect();
    // `login` runs as root: signal 0 tells it there by a refusal.
    let there = |pid: u32| {
        // SAFETY: signal 0 only checks that the process exists.
        let checked = unsafe { libc::kill(pid as libc::pid_t, 0) };
        checked == 0 || std::io::Error::last_os_error().raw_os_error() == Some(libc::EPERM)
    };
    let start = std::time::Instant::now();
    loop {
        let left: Vec<u32> = logins.iter().copied().filter(|&pid| there(pid)).collect();
        if left.is_empty() {
            break;
        }
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{left:?} are still there"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
}

#[test]
#[ignore = "starts the user's login shell, with their configuration"]
fn a_login_command_s_program_is_its_command_s_and_not_login_s() {
    // A command of the login shell of no job control, in `login`'s own
    // group, as a popup's: the command's, and its folder.
    let command = Program::LoginCommand {
        command: "cd /tmp && sleep 30; true".into(),
    };
    let pty = spawn(&Options::new(command, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let start = std::time::Instant::now();
    while pty.foreground_program().as_deref() != Some("sleep") {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            pty.foreground_program()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    let folder = pty
        .foreground_directory()
        .and_then(|folder| folder.canonicalize().ok());
    assert_eq!(folder, std::path::Path::new("/tmp").canonicalize().ok());
    // A command that starts a child of its own: the command's, not the
    // child's.
    let command = Program::LoginCommand {
        command: "perl -e 'system(\"sleep 30\")'; true".into(),
    };
    let pty = spawn(&Options::new(command, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let start = std::time::Instant::now();
    while pty.foreground_program().as_deref() != Some("perl") {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            pty.foreground_program()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // The child there for a while, still the command's.
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(pty.foreground_program().as_deref(), Some("perl"));
}

#[test]
#[ignore = "starts the user's login shell, with their configuration"]
fn a_login_program_is_its_own_and_not_login_s_nor_its_shell_s() {
    // A program of the login shell, by its arguments, in `login`'s own
    // group: the program's, whatever its arguments say.
    let program = Program::LoginProgram {
        program: "/bin/sleep".into(),
        args: vec!["30".into()],
    };
    let pty = spawn(&Options::new(program, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let start = std::time::Instant::now();
    while pty.foreground_program().as_deref() != Some("sleep") {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            pty.foreground_program()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    std::thread::sleep(Duration::from_millis(300));
    assert_eq!(pty.foreground_program().as_deref(), Some("sleep"));
}

#[test]
fn a_resize_reaches_the_program() {
    let script = r#"trap 'echo "winch $(stty size)"' WINCH; echo "ready $(stty size)"; while :; do sleep 0.05; done"#;
    let pty = spawn(&Options::new(sh(script), "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready 24 80\r\n");
    let size = Size {
        cols: 120,
        rows: 40,
        width: 960,
        height: 640,
    };
    pty.resize(size).unwrap();
    assert_eq!(pty.size().unwrap(), size, "in pixels too");
    output.until("winch 40 120\r\n");
}

#[test]
fn the_exit_status_is_reported() {
    let mut pty = spawn(&Options::new(sh("exit 3"), "xterm-256color")).unwrap();
    // The end that the master reads, then the status.
    let mut text = String::new();
    pty.reader().unwrap().read_to_string(&mut text).unwrap();
    assert_eq!(pty.wait().unwrap(), Exit::Code(3));
    assert!(!Exit::Code(3).success());
    // Waiting again tells the same.
    assert_eq!(pty.try_wait().unwrap(), Some(Exit::Code(3)));
    // The session has ended: the terminal has no foreground group.
    assert_eq!(pty.foreground_process_group(), None);
    let mut pty = spawn(&Options::new(sh("kill -TERM $$"), "xterm-256color")).unwrap();
    assert_eq!(pty.wait().unwrap(), Exit::Signal(libc::SIGTERM));
}

#[test]
fn a_write_to_a_program_that_has_ended_fails() {
    let mut pty = spawn(&Options::new(sh("exit 0"), "xterm-256color")).unwrap();
    let mut text = String::new();
    pty.reader().unwrap().read_to_string(&mut text).unwrap();
    assert_eq!(pty.wait().unwrap(), Exit::Code(0));
    // No process has the terminal open: the bytes would go to no one, on
    // Linux as on macOS.
    let deadline = std::time::Instant::now() + Duration::from_secs(1);
    let error = pty
        .writer()
        .unwrap()
        .write_until(b"x", Some(deadline))
        .unwrap_err();
    assert_eq!(error.raw_os_error(), Some(libc::EIO), "{error}");
}

#[test]
fn a_program_still_running_has_no_status() {
    let mut pty = spawn(&Options::new(sh("echo ready; read line"), "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    assert_eq!(pty.try_wait().unwrap(), None);
    pty.writer().unwrap().write_all(b"\n").unwrap();
    assert_eq!(pty.wait().unwrap(), Exit::Code(0));
    assert!(Exit::Code(0).success());
}

/// Whether the process `pid` is gone, waited for: neither running nor a
/// zombie.
fn gone(pid: u32) -> bool {
    // SAFETY: signal 0 only checks that the process exists.
    let alive = unsafe { libc::kill(pid as libc::pid_t, 0) } == 0;
    !alive
}

#[test]
fn dropping_the_terminal_hangs_the_program_up_and_waits_for_it() {
    let pty = spawn(&Options::new(
        sh("echo ready; while :; do sleep 0.05; done"),
        "xterm-256color",
    ))
    .unwrap();
    let pid = pty.process_id();
    // A reader that still has the terminal open does not keep the program
    // alive.
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    drop(pty);
    let start = std::time::Instant::now();
    while !gone(pid) {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{pid} is still there"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // And the reader reads the end.
    output.rest();
}

#[test]
fn dropping_the_terminal_hangs_up_the_job_in_its_foreground() {
    // With job control, the shell runs `sleep` in a group of its own, in the
    // terminal's foreground. The shell catches SIGHUP, and a reader that
    // reads nothing keeps the terminal open, so only the hang-up of the job
    // ends it.
    let script = "trap : HUP; set -m; sleep 30; echo after";
    // bash, whose job control works without a prompt, where dash's may not.
    let bash = Program::command("/bin/bash", ["-c", script]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let idle = pty.reader().unwrap();
    let pid = pty.process_id();
    let start = std::time::Instant::now();
    let job = loop {
        match pty.foreground_process_group() {
            Some(group) if group != pid => break group,
            _ => {
                assert!(start.elapsed() < Duration::from_secs(10), "no job");
                std::thread::sleep(Duration::from_millis(20));
            }
        }
    };
    drop(pty);
    // SAFETY: signal 0 only checks that the group has a process.
    let job_alive = || unsafe { libc::kill(-(job as libc::pid_t), 0) } == 0;
    let start = std::time::Instant::now();
    while job_alive() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the job is still there"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(idle);
}

#[test]
fn dropping_the_terminal_hangs_up_what_the_program_runs_in_its_own_group() {
    // Without job control, bash runs `sleep` in its own group, which is
    // the terminal's foreground. bash catches SIGHUP, as a program that a
    // hang-up does not end or that the app's signal does not reach, such
    // as `login`, which runs as root; and a reader that reads nothing keeps
    // the terminal open, so only the hang-up of the program's group ends
    // `sleep`.
    let script = "trap : HUP; sleep 30; echo after";
    let bash = Program::command("/bin/bash", ["-c", script]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let idle = pty.reader().unwrap();
    let pid = pty.process_id();
    programs_until(&pty, |programs| programs.iter().any(|name| name == "sleep"));
    drop(pty);
    // SAFETY: signal 0 only checks that the group has a process.
    let group_alive = || unsafe { libc::kill(-(pid as libc::pid_t), 0) } == 0;
    let start = std::time::Instant::now();
    while group_alive() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the program's group is still there"
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(idle);
}

#[test]
fn the_program_in_the_foreground_has_its_name() {
    // The shell itself, without job control, reading, which a shell that
    // runs its last command in its own place, as dash, does not leave.
    let pty = spawn(&Options::new(
        sh("stty -echo; echo ready; read line"),
        "xterm-256color",
    ))
    .unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    // macOS's `/bin/sh` runs bash, or the shell that it is set to.
    let name = pty.foreground_program().unwrap();
    assert!(
        ["sh", "bash", "dash", "zsh"].contains(&name.as_str()),
        "{name}"
    );
    // A job in the foreground, of its own group.
    let bash = Program::command("/bin/bash", ["-c", "set -m; sleep 30"]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let start = std::time::Instant::now();
    while pty.foreground_program().as_deref() != Some("sleep") {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            pty.foreground_program()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // A program that the shell became.
    let pty = spawn(&Options::new(sh("exec cat"), "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let start = std::time::Instant::now();
    while pty.foreground_program().as_deref() != Some("cat") {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_programs_in_the_foreground_go_by_their_links_and_their_scripts_names() {
    let folder = std::env::temp_dir().join(format!("lokyr-names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&folder);
    std::fs::create_dir_all(&folder).unwrap();
    // A link of another name, and a script of an interpreter's. The link
    // is bash's, as a multi-call binary, as uutils' coreutils, refuses a
    // name that is none of its own.
    std::os::unix::fs::symlink("/bin/bash", folder.join("agentish")).unwrap();
    let script = folder.join("scripted");
    std::fs::write(&script, "#!/usr/bin/perl\nsleep 30;\n").unwrap();
    std::fs::set_permissions(&script, std::os::unix::fs::PermissionsExt::from_mode(0o755)).unwrap();
    for (command, name) in [
        ("agentish -c 'sleep 30; :'", "agentish"),
        ("scripted", "scripted"),
    ] {
        // Run again a few times while Linux refuses the script just written
        // as busy, as another test's thread forked a child that holds it
        // open for writing until the child runs its own program.
        let line = format!(
            "PATH={}:$PATH; set -m; for try in 1 2 3 4 5 6 7 8 9 10; do {command} && break; sleep 0.2; done",
            folder.display()
        );
        let bash = Program::command("/bin/bash", ["-c", line.as_str()]);
        let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
        let _idle = pty.reader().unwrap();
        let start = std::time::Instant::now();
        while !pty.foreground_names().iter().any(|known| known == name) {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "{command}: {:?}, of the programs {:?}",
                pty.foreground_names(),
                pty.programs()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn each_process_of_the_foreground_has_its_own_names() {
    // A shell that waits for the program that it forked, both in the
    // terminal's foreground's group: two processes, each of its names.
    let sh = Program::command("/bin/sh", ["-c", "cat; true"]);
    let pty = spawn(&Options::new(sh, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let start = std::time::Instant::now();
    loop {
        let named = pty.foreground_process_names();
        if named.len() == 2 {
            assert!(named[0].iter().any(|name| name == "sh"), "{named:?}");
            assert_eq!(named[1], ["cat"], "{named:?}");
            assert!(pty.foreground_names().contains(&"cat".to_owned()));
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{named:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_program_in_the_foreground_has_its_executable_s_path() {
    // The program itself, the group's first process: its file, as the
    // system names it, its links resolved.
    let cat = Program::command("/bin/cat", [] as [&str; 0]);
    let pty = spawn(&Options::new(cat, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let wanted = std::fs::canonicalize("/bin/cat").unwrap();
    let start = std::time::Instant::now();
    // Once the child ran its program, which the fork was not yet.
    while pty.foreground_program().as_deref() != Some("cat") {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    let executable = pty.foreground_executable().unwrap();
    assert_eq!(std::fs::canonicalize(executable).unwrap(), wanted);
}

/// A program whose file was removed as it ran has no path to run again:
/// the system tells its old path with a mark, which is no file's.
#[cfg(target_os = "linux")]
#[test]
fn the_program_in_the_foreground_has_no_path_once_its_file_is_gone() {
    let folder = std::fs::canonicalize(temp_dir("removed-program")).unwrap();
    let copy = folder.join("cat");
    copy_program("/bin/cat", &copy);
    // A file just written is busy while another test's fork holds it open:
    // the test goes on once the system runs it.
    let start = std::time::Instant::now();
    let pty = loop {
        let cat = Program::command(copy.to_str().unwrap(), [] as [&str; 0]);
        match spawn(&Options::new(cat, "xterm-256color")) {
            Ok(pty) => break pty,
            Err(error) => {
                assert!(
                    start.elapsed() < Duration::from_secs(10),
                    "the copy never ran: {error:?}"
                );
                std::thread::sleep(Duration::from_millis(5));
            }
        }
    };
    let _idle = pty.reader().unwrap();
    // Once the child ran its program, which the fork was not yet.
    while pty.foreground_executable().as_deref() != Some(copy.as_path()) {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    std::fs::remove_file(&copy).unwrap();
    assert_eq!(pty.foreground_program().as_deref(), Some("cat"));
    assert_eq!(pty.foreground_executable(), None);
    // Nor of a file of another content at that path.
    std::fs::write(&copy, "another").unwrap();
    assert_eq!(pty.foreground_executable(), None);
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_program_in_the_foreground_has_its_arguments_whole() {
    // A shell that waits for the program that it forked, the group's first
    // process: its arguments, more than a program's names take, an empty
    // one among them.
    let arguments_of = |count: usize| {
        let mut arguments = vec!["-c".to_owned(), "cat; true".to_owned()];
        arguments.extend((0..count).map(|at| match at {
            3 => String::new(),
            _ => format!("argument {at}"),
        }));
        arguments
    };
    let started = |count: usize| {
        let sh = Program::command("/bin/sh", arguments_of(count));
        let pty = spawn(&Options::new(sh, "xterm-256color")).unwrap();
        let idle = pty.reader().unwrap();
        // Once the shell runs its command, another process beside it.
        let start = std::time::Instant::now();
        while pty.foreground_process_names().len() < 2 {
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(20));
        }
        (pty, idle)
    };
    let (pty, _idle) = started(20);
    let arguments = pty.foreground_arguments();
    assert!(arguments[0].ends_with("sh"), "{arguments:?}");
    assert_eq!(arguments[1..], arguments_of(20), "{arguments:?}");
    // A program of more than the most reads as none, rather than cut.
    let (pty, _idle) = started(300);
    assert!(pty.foreground_arguments().is_empty());
}

#[test]
fn the_program_in_the_foreground_has_its_directory() {
    // The shell, and then, after a line, a job of its own group, in
    // another directory.
    let bash = Program::command(
        "/bin/bash",
        [
            "-c",
            "cd /usr; stty -echo; echo ready; read line; set -m; (cd /tmp && sleep 30)",
        ],
    );
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    let real = |path: &str| std::fs::canonicalize(path).unwrap();
    assert_eq!(
        pty.foreground_directory()
            .map(|dir| std::fs::canonicalize(dir).unwrap()),
        Some(real("/usr"))
    );
    pty.writer().unwrap().write_all(b"\n").unwrap();
    let start = std::time::Instant::now();
    while pty
        .foreground_directory()
        .map(|dir| std::fs::canonicalize(dir).unwrap())
        != Some(real("/tmp"))
    {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            pty.foreground_directory()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_terminal_s_own_shell_is_in_its_foreground_as_it_reads_alone() {
    // bash, which reads; a job of its own group that a shell runs, as a
    // script that runs `ssh`; bash again; then another program in bash's
    // place, as `exec` makes it.
    let script = concat!(
        "set -m; stty -echo; echo ready; read line; ",
        "/bin/sh -c 'echo job; read line'; echo back; read line; ",
        "exec perl -e 'print qq(perl\\n); <STDIN>'",
    );
    let bash = Program::command("/bin/bash", ["-c", script]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    let mut foreground = pty.foreground().unwrap();
    let mut writer = pty.writer().unwrap();
    output.until("ready");
    assert!(foreground.is_own_shell());
    writer.write_all(b"\n").unwrap();
    output.until("job");
    assert!(!foreground.is_own_shell());
    writer.write_all(b"\n").unwrap();
    output.until("back");
    assert!(foreground.is_own_shell());
    writer.write_all(b"\n").unwrap();
    output.until("perl");
    assert!(!foreground.is_own_shell());
}

#[test]
fn a_shell_that_runs_a_script_is_told_from_one_at_its_prompt() {
    // A shell at its prompt, which runs a script of nothing but its own
    // commands, a shell typed within it, then a script that ends as a shell
    // at its prompt, of the same process.
    let folder = temp_dir("runs-script");
    let script = folder.join("build.sh");
    std::fs::write(&script, "echo built-$((1 + 1)); read line\n").unwrap();
    let nested = folder.join("nested.sh");
    std::fs::write(
        &nested,
        "echo nesting-$((1 + 1)); read line; PS1='deep> ' exec bash --norc --noprofile -i\n",
    )
    .unwrap();
    let bash = Program::command("/bin/bash", ["--norc", "--noprofile", "-i"]);
    let mut options = Options::new(bash, "xterm-256color");
    options.env.push(("PS1".into(), "own> ".into()));
    let pty = spawn(&options).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    let mut writer = pty.writer().unwrap();
    let mut line = |output: &mut Output, line: &str| {
        output.text.clear();
        writeln!(writer, "{line}").unwrap();
    };
    output.until("own> ");
    assert!(!pty.foreground_runs_script());
    line(&mut output, &format!("bash {}", script.display()));
    output.until("built-2");
    assert_eq!(pty.foreground_program().as_deref(), Some("bash"));
    assert!(pty.foreground_runs_script());
    // The names that it goes by have the script's.
    assert!(pty.foreground_names().contains(&"build.sh".to_owned()));
    line(&mut output, "");
    output.until("own> ");
    assert!(!pty.foreground_runs_script());
    // The line's echo does not hold the prompt's text whole.
    line(&mut output, "PS1=ty'ped> ' bash --norc --noprofile");
    output.until("typed> ");
    assert!(!pty.foreground_runs_script());
    line(&mut output, &format!("bash {}", nested.display()));
    output.until("nesting-2");
    assert!(pty.foreground_runs_script());
    line(&mut output, "");
    output.until("deep> ");
    assert!(!pty.foreground_runs_script());
    // Commands given to a shell count too, in a group of their own.
    line(&mut output, "bash -c 'echo given-$((1 + 1)); read line'");
    output.until("given-2");
    assert!(pty.foreground_runs_script());
    line(&mut output, "");
    output.until("deep> ");
    // One that reads the keyboard is at its prompt, whatever it was told.
    line(&mut output, "PS1=re'ads> ' bash --norc --noprofile -s one");
    output.until("reads> ");
    assert!(!pty.foreground_runs_script());
    // And one that reads a file or a here-document is not.
    let waits = format!(
        "while [ ! -e '{}/go' ]; do sleep 0.01; done",
        folder.display()
    );
    let file = folder.join("from-a-file");
    std::fs::write(&file, format!("echo read-$((1 + 1))\n{waits}\n")).unwrap();
    let go = folder.join("go");
    let commands = [
        format!("bash < {}", file.display()),
        format!("bash -s one << END\n$(cat {})\nEND", file.display()),
    ];
    for command in commands {
        line(&mut output, &command);
        output.until("read-2");
        assert!(pty.foreground_runs_script(), "{command}");
        std::fs::write(&go, "").unwrap();
        output.until("reads> ");
        std::fs::remove_file(&go).unwrap();
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_pipeline_whose_first_program_ended_is_of_the_next_one() {
    let folder = temp_dir("pipeline");
    let go = folder.join("go");
    let script = folder.join("install");
    // Commands of the shell's own, then a program that it runs, while the
    // program that gave them has ended.
    let waits = format!("while [ ! -e '{}' ]; do sleep 0.01; done", go.display());
    std::fs::write(&script, format!("echo piped-$((1 + 1))\n{waits}\n")).unwrap();
    let bash = Program::command("/bin/bash", ["--norc", "--noprofile", "-i"]);
    let mut options = Options::new(bash, "xterm-256color");
    options.env.push(("PS1".into(), "own> ".into()));
    let pty = spawn(&options).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    let mut writer = pty.writer().unwrap();
    output.until("own> ");
    let start = std::time::Instant::now();
    let script = script.display();
    for (command, program) in [("bash", "bash"), ("perl -ne 'print; sleep 9'", "perl")] {
        output.text.clear();
        writeln!(writer, "cat {script} | {command}").unwrap();
        output.until(if program == "bash" {
            "piped-2"
        } else {
            "echo piped-"
        });
        // Once the shell looked at the first, which ended.
        while pty.foreground_program().as_deref() != Some(program) {
            assert!(start.elapsed() < Duration::from_secs(10), "{program}");
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(pty.foreground_runs_script(), program == "bash");
        assert!(pty.foreground_directory().is_some());
        if program == "bash" {
            std::fs::write(&go, "").unwrap();
            output.until("own> ");
        }
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
#[ignore = "starts the user's login shell, with their configuration"]
fn a_login_shell_that_starts_runs_no_script() {
    // From `login` to the shell's prompt, past the shells that start it.
    let pty = spawn(&Options::new(Program::LoginShell, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let mut foreground = pty.foreground().unwrap();
    let start = std::time::Instant::now();
    while !foreground.is_own_shell() {
        assert!(!pty.foreground_runs_script(), "{:?}", pty.programs());
        assert!(start.elapsed() < Duration::from_secs(10), "no shell");
    }
    assert!(!pty.foreground_runs_script());
}

#[test]
#[ignore = "starts the user's login shell, with their configuration"]
fn the_shell_that_login_starts_is_the_terminal_s_own_as_it_reads_alone() {
    // `login`'s shell, which runs a shell of job control in its place, at
    // its prompt, then a job of its own group.
    let command = Program::LoginCommand {
        command: "exec /bin/bash --norc --noprofile -i".into(),
    };
    let pty = spawn(&Options::new(command, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let mut foreground = pty.foreground().unwrap();
    let start = std::time::Instant::now();
    while !foreground.is_own_shell() {
        assert!(start.elapsed() < Duration::from_secs(10), "no shell");
        std::thread::sleep(Duration::from_millis(20));
    }
    pty.writer().unwrap().write_all(b"sleep 30\n").unwrap();
    while foreground.is_own_shell() {
        assert!(start.elapsed() < Duration::from_secs(20), "no job");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(pty.foreground_program().as_deref(), Some("sleep"));
}

#[test]
fn the_session_s_directory_is_its_shell_s_while_a_job_works_elsewhere() {
    // The shell in a directory, then a job of its own group in another:
    // the session's directory stays the shell's.
    let bash = Program::command(
        "/bin/bash",
        [
            "-c",
            "cd /usr; stty -echo; echo ready; read line; set -m; (cd /tmp && sleep 30)",
        ],
    );
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    let real = |path: &str| std::fs::canonicalize(path).unwrap();
    let canonical =
        |dir: Option<std::path::PathBuf>| dir.map(|dir| std::fs::canonicalize(dir).unwrap());
    assert_eq!(canonical(pty.session_directory()), Some(real("/usr")));
    pty.writer().unwrap().write_all(b"\n").unwrap();
    let start = std::time::Instant::now();
    while canonical(pty.foreground_directory()) != Some(real("/tmp")) {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(canonical(pty.session_directory()), Some(real("/usr")));
}

#[test]
fn dropping_the_terminal_ends_its_readers_and_writers() {
    // A program that ignores SIGHUP and reads nothing, so that its input
    // fills up.
    let script = "trap '' HUP; stty raw -echo; echo ready; sleep 30";
    let pty = spawn(&Options::new(sh(script), "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    let mut writer = pty.writer().unwrap();
    let writing = std::thread::spawn(move || writer.write_all(&[b'x'; 1 << 20]));
    std::thread::sleep(Duration::from_millis(100));
    assert!(!writing.is_finished(), "the program reads nothing");
    let pid = pty.process_id();
    drop(pty);
    // The blocked write fails, and the reader reads the end.
    let error = writing.join().unwrap().unwrap_err();
    assert_eq!(error.kind(), std::io::ErrorKind::BrokenPipe);
    output.rest();
    // SAFETY: ending a test's own child, which would outlive the test.
    unsafe { libc::kill(pid as libc::pid_t, libc::SIGKILL) };
}

#[test]
fn a_read_with_a_deadline_times_out() {
    let pty = spawn(&Options::new(sh("echo ready; sleep 30"), "xterm-256color")).unwrap();
    let mut reader = pty.reader().unwrap();
    let mut buffer = [0; 64];
    let mut text = Vec::new();
    while !text.ends_with(b"ready\r\n") {
        match reader.read_until(&mut buffer, None).unwrap() {
            ReadOutcome::Read(n) => text.extend_from_slice(&buffer[..n]),
            outcome => panic!("{outcome:?}"),
        }
    }
    let start = std::time::Instant::now();
    let deadline = start + Duration::from_millis(200);
    assert_eq!(
        reader.read_until(&mut buffer, Some(deadline)).unwrap(),
        ReadOutcome::TimedOut
    );
    assert!(start.elapsed() >= Duration::from_millis(200));
    assert_eq!(
        reader.read_until(&mut [], None).unwrap(),
        ReadOutcome::Read(0)
    );
}

#[test]
fn a_signal_blocked_where_the_program_starts_is_not_blocked_in_it() {
    let pty = std::thread::spawn(|| {
        // SAFETY: blocking SIGUSR2 in this thread alone, which ends here.
        unsafe {
            let mut set: libc::sigset_t = std::mem::zeroed();
            libc::sigemptyset(&mut set);
            libc::sigaddset(&mut set, libc::SIGUSR2);
            libc::pthread_sigmask(libc::SIG_BLOCK, &set, std::ptr::null_mut());
        }
        spawn(&Options::new(
            sh("echo started; kill -USR2 $$; echo survived"),
            "xterm-256color",
        ))
        .unwrap()
    })
    .join()
    .unwrap();
    let text = Output::new(pty.reader().unwrap()).rest();
    assert!(text.contains("started"));
    assert!(!text.contains("survived"), "SIGUSR2 ended the shell");
}

#[test]
fn many_threads_open_terminals_at_once() {
    let threads: Vec<_> = (0..16)
        .map(|_| {
            std::thread::spawn(|| {
                for _ in 0..4 {
                    let mut pty = spawn(&Options::new(sh("exit 0"), "xterm-256color")).unwrap();
                    assert_eq!(pty.wait().unwrap(), Exit::Code(0));
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

#[test]
fn a_write_to_a_program_that_does_not_read_times_out() {
    let pty = spawn(&Options::new(
        sh("stty raw -echo; echo armed; sleep 30"),
        "xterm-256color",
    ))
    .unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("armed");
    let mut writer = pty.writer().unwrap();
    // More than the terminal's input holds.
    let bytes = vec![b'x'; 1 << 20];
    let started = std::time::Instant::now();
    let mut written = 0;
    loop {
        let deadline = std::time::Instant::now() + Duration::from_millis(200);
        match writer
            .write_until(&bytes[written..], Some(deadline))
            .unwrap()
        {
            Some(n) => written += n,
            None => break,
        }
        assert!(written < bytes.len(), "the program took it all");
    }
    assert!(written > 0, "some of it fitted");
    assert!(started.elapsed() < Duration::from_secs(5));
    assert_eq!(writer.write_until(&[], None).unwrap(), Some(0));
}

#[test]
fn a_deadline_that_has_passed_still_reads_and_writes_what_it_can() {
    let pty = spawn(&Options::new(
        sh("stty raw -echo; echo armed; exec cat"),
        "xterm-256color",
    ))
    .unwrap();
    let mut reader = pty.reader().unwrap();
    let mut buffer = [0; 64];
    let mut read = Vec::new();
    while !read.ends_with(b"armed\n") {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        match reader.read_until(&mut buffer, Some(deadline)).unwrap() {
            ReadOutcome::Read(n) => read.extend_from_slice(&buffer[..n]),
            outcome => panic!("{outcome:?} before the program was ready"),
        }
    }
    let past = std::time::Instant::now();
    std::thread::sleep(Duration::from_millis(5));
    let mut writer = pty.writer().unwrap();
    assert_eq!(writer.write_until(b"x", Some(past)).unwrap(), Some(1));
    // `cat` sends it back, which a read with the past deadline then takes.
    let started = std::time::Instant::now();
    loop {
        match reader.read_until(&mut buffer, Some(past)).unwrap() {
            ReadOutcome::Read(n) => {
                assert_eq!(&buffer[..n], b"x");
                break;
            }
            ReadOutcome::TimedOut => {}
            ReadOutcome::End => panic!("the end"),
        }
        assert!(started.elapsed() < Duration::from_secs(5), "never read");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// A new directory of the temporary one, named for the test.
fn temp_dir(name: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!("lokyr-pty-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir(&dir).unwrap();
    dir
}

/// Copies the system's `program` to `path`; on macOS signed anew, as the
/// system kills a copy that its own signature ties to another place.
fn copy_program(program: &str, path: &std::path::Path) {
    std::fs::copy(program, path).unwrap();
    if cfg!(target_os = "macos") {
        let mut codesign = std::process::Command::new("/usr/bin/codesign");
        let signed = codesign.args(["-f", "-s", "-"]).arg(path).output().unwrap();
        assert!(signed.status.success(), "{signed:?}");
    }
}

#[test]
fn a_working_directory_that_can_be_searched_but_not_read_is_entered() {
    use std::os::unix::fs::PermissionsExt;
    let dir = temp_dir("search");
    std::fs::write(dir.join("marker"), "inside\n").unwrap();
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o100)).unwrap();
    let mut options = Options::new(sh("cat marker"), "xterm-256color");
    options.working_directory = Some(dir.clone());
    let read = spawn(&options).map(|pty| Output::new(pty.reader().unwrap()).rest());
    std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700)).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(read.unwrap().contains("inside"));
}

#[test]
fn a_working_directory_that_is_a_fifo_fails_without_waiting_for_a_writer() {
    let dir = temp_dir("fifo");
    let fifo = dir.join("fifo");
    let path = std::ffi::CString::new(fifo.as_os_str().as_encoded_bytes()).unwrap();
    // SAFETY: `path` is a C string, which lives through the call.
    assert_eq!(unsafe { libc::mkfifo(path.as_ptr(), 0o600) }, 0);
    let (sender, receiver) = mpsc::channel();
    let working_directory = fifo.clone();
    std::thread::spawn(move || {
        let mut options = Options::new(sh("true"), "xterm-256color");
        options.working_directory = Some(working_directory);
        sender.send(spawn(&options).map(drop)).unwrap();
    });
    let failed = receiver.recv_timeout(Duration::from_secs(5));
    if failed.is_err() {
        // Lets the open that waits go, so that the thread ends.
        let _ = std::fs::OpenOptions::new().write(true).open(&fifo);
    }
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(
        matches!(failed, Ok(Err(lokyr_pty::Error::WorkingDirectory { .. }))),
        "{failed:?}"
    );
}

#[test]
fn a_program_found_in_path_keeps_its_name_as_given() {
    let pty = spawn(&Options::new(
        Program::command("sh", ["-c", r#"echo "arg0:$0""#]),
        "xterm-256color",
    ))
    .unwrap();
    let text = Output::new(pty.reader().unwrap()).rest();
    assert!(text.contains("arg0:sh\r\n"), "{text:?}");
}

#[test]
fn a_wait_for_either_tells_output_and_room() {
    let pty = spawn(&Options::new(
        sh("stty raw -echo; echo armed; exec cat"),
        "xterm-256color",
    ))
    .unwrap();
    let mut reader = pty.reader().unwrap();
    let mut writer = pty.writer().unwrap();
    let mut buffer = [0; 64];
    let mut read = Vec::new();
    while !read.ends_with(b"armed\n") {
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        match reader.read_until(&mut buffer, Some(deadline)).unwrap() {
            ReadOutcome::Read(n) => read.extend_from_slice(&buffer[..n]),
            outcome => panic!("{outcome:?} before the program was ready"),
        }
    }
    let soon = || Some(std::time::Instant::now() + Duration::from_millis(200));
    // Room, and nothing to read yet.
    let ready = reader.wait_either(&writer, soon()).unwrap();
    assert!(ready.room && !ready.output, "{ready:?}");
    // `cat` sends back what is typed; room comes at once, and the output
    // after it.
    assert_eq!(writer.write_until(b"x", None).unwrap(), Some(1));
    let started = std::time::Instant::now();
    while !reader.wait_either(&writer, soon()).unwrap().output {
        assert!(started.elapsed() < Duration::from_secs(5), "no output");
        std::thread::sleep(Duration::from_millis(10));
    }
    // Both, once the PTY has dropped.
    drop(pty);
    let ready = reader.wait_either(&writer, soon()).unwrap();
    assert!(ready.room && ready.output, "{ready:?}");
}

/// Waits until `pty`'s processes are `wanted`, for ten seconds at most.
fn programs_until(pty: &lokyr_pty::Pty, wanted: impl Fn(&[String]) -> bool) -> Vec<String> {
    let start = std::time::Instant::now();
    loop {
        let programs = pty.programs();
        if wanted(&programs) {
            return programs;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{programs:?}");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_terminal_s_processes_are_its_program_s_and_its_jobs() {
    // A job in the background, and one stopped, behind a shell that reads:
    // stopped once it runs `sleep`, as a job stopped sooner stays bash's.
    let script = concat!(
        "set -m; sleep 30 & sleep 31 & job=$!; ",
        "until ps -o comm= -p $job | grep -q sleep; do sleep 0.02; done; ",
        "kill -STOP $job; stty -echo; echo ready; read line",
    );
    let bash = Program::command("/bin/bash", ["-c", script]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    let programs = programs_until(&pty, |programs| programs.len() == 3);
    // The foreground's first: the shell, which reads.
    assert_eq!(programs, ["bash", "sleep", "sleep"]);
    // A job in the foreground comes before the shell and an older job.
    let bash = Program::command("/bin/bash", ["-c", "set -m; sleep 30 & cat"]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    programs_until(&pty, |programs| programs == ["cat", "bash", "sleep"]);
    // A process that ended, whose parent does not look at it, is left out.
    let bash = Program::command("/bin/bash", ["-c", "(exit 0) & exec cat"]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    programs_until(&pty, |programs| programs == ["cat"]);
}

#[test]
fn a_password_s_prompt_hides_the_input_and_raw_mode_does_not() {
    // As a prompt reads a password: no echo, in canonical mode; then the
    // echo back; then raw mode, as vim's, which echoes itself.
    let script = "echo shown; read line; stty -echo; echo hidden; read line; \
        stty echo; echo back; read line; stty raw -echo; echo raw; read line";
    let pty = spawn(&Options::new(sh(script), "xterm-256color")).unwrap();
    let mut writer = pty.writer().unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    let mut step = |shown: &str, hides: bool| {
        output.until(shown);
        assert_eq!(pty.hides_input(), hides, "{shown}");
        // The same of its device, as another's terminal is read.
        assert_eq!(
            lokyr_pty::terminal_hides_input(pty.tty_name()),
            hides,
            "{shown} of its device"
        );
        std::io::Write::write_all(&mut writer, b"\r").unwrap();
    };
    step("shown", false);
    step("hidden", true);
    step("back", false);
    step("raw", false);
}

#[test]
fn a_terminal_read_of_its_device_still_ends_with_its_program() {
    // The device is closed as soon as it is read, so that the master reads
    // the end once the program goes, as tmux waits for it to close a pane.
    let pty = spawn(&Options::new(
        sh("stty -echo; echo hidden; read line"),
        "xterm-256color",
    ))
    .unwrap();
    let mut writer = pty.writer().unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("hidden");
    assert!(lokyr_pty::terminal_hides_input(pty.tty_name()));
    std::io::Write::write_all(&mut writer, b"\r").unwrap();
    loop {
        match output.chunks.recv_timeout(Duration::from_secs(10)) {
            Ok(_) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
            Err(mpsc::RecvTimeoutError::Timeout) => panic!("the master never read the end"),
        }
    }
}

#[test]
fn only_a_pseudo_terminal_s_device_is_read() {
    for path in [
        "/dev/null",
        "/dev/tty",
        "/dev/ttys",
        "/dev/ttysx",
        "/dev/ttys0/../null",
        "/dev/pts/",
        "/dev/pts/../null",
        "/dev/cu.Bluetooth-Incoming-Port",
        "relative/ttys001",
    ] {
        assert!(
            !lokyr_pty::terminal_hides_input(std::path::Path::new(path)),
            "{path}"
        );
    }
}

#[test]
fn a_process_tells_its_group() {
    let pty = spawn(&Options::new(sh("echo ready; read line"), "xterm-256color")).unwrap();
    let mut output = Output::new(pty.reader().unwrap());
    output.until("ready");
    // The program leads its own session's group.
    assert_eq!(
        lokyr_pty::process_group(pty.process_id()),
        Some(pty.process_id())
    );
    assert_eq!(lokyr_pty::process_group(0), None);
    assert_eq!(lokyr_pty::process_group(u32::MAX), None);
}

#[test]
fn a_new_program_is_its_own_at_once_and_not_the_spawning_thread_s() {
    // A process takes its program's name some instants after the spawn
    // ends on some systems, and the spawning thread's until then; a look
    // at once, as the app's at a pane's first output, reads the program's.
    // Many spawns at once, from threads of names of no program, widen that
    // window as the system's load does. `sleep` rather than `sh`, which
    // runs another shell on some systems.
    let threads: Vec<_> = (0..8)
        .map(|thread| {
            std::thread::Builder::new()
                .name(format!("spawner-{thread}"))
                .spawn(|| {
                    for _ in 0..40 {
                        let sleep = Program::command("/bin/sleep", ["30"]);
                        let pty = spawn(&Options::new(sleep, "xterm-256color")).unwrap();
                        assert_eq!(pty.foreground_program().as_deref(), Some("sleep"));
                    }
                })
                .unwrap()
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
}

#[test]
fn a_terminal_whose_programs_reach_another_machine_is_told() {
    let folder = std::fs::canonicalize(temp_dir("relays")).unwrap();
    // A shell of ssh's name, which only waits: a copy, as macOS names a
    // process of its file, or a link, as Linux names it of what it was
    // started by, where a file just written is busy while a fork holds it.
    // A shell, as `sleep` itself is on some systems a program of many,
    // which its name chooses and which refuses one that it has not.
    let ssh = folder.join("ssh");
    if cfg!(target_os = "macos") {
        copy_program("/bin/dash", &ssh);
    } else {
        std::os::unix::fs::symlink("/bin/dash", &ssh).unwrap();
    }
    let ssh = format!("{} -c '/bin/sleep 30; true'", ssh.to_str().unwrap());
    let on_its_own_terminal = if cfg!(target_os = "macos") {
        format!("script -q /dev/null {ssh}; true")
    } else {
        format!("script -q -c \"{ssh}\" /dev/null; true")
    };
    for (line, program, relays) in [
        ("/bin/sleep 30; true".to_owned(), "sleep", false),
        (format!("{ssh}; true"), "ssh", true),
        // In the background, behind a program of this machine.
        (format!("{ssh} & /bin/sleep 30; true"), "ssh", true),
        (on_its_own_terminal, "script", true),
    ] {
        let sh = Program::command("/bin/sh", ["-c", &line]);
        let pty = spawn(&Options::new(sh, "xterm-256color")).unwrap();
        let _idle = pty.reader().unwrap();
        let start = std::time::Instant::now();
        while !pty.programs().iter().any(|name| name == program) {
            assert!(start.elapsed() < Duration::from_secs(10), "{line}");
            std::thread::sleep(Duration::from_millis(20));
        }
        let foreground = pty.foreground().unwrap();
        // The program that another terminal holds starts a moment later.
        while relays && !foreground.may_relay() {
            assert!(start.elapsed() < Duration::from_secs(10), "{line}");
            std::thread::sleep(Duration::from_millis(20));
        }
        assert_eq!(foreground.may_relay(), relays, "{line}");
        // Without job control, all are of the group in front.
        assert_eq!(foreground.foreground_may_relay(), relays, "{line}");
    }
    // A job of its own group, behind a program of this machine and in
    // front of the shell.
    let line = format!("set -m; {ssh} & /bin/sleep 3; /bin/sleep 1; {ssh}");
    let bash = Program::command("/bin/bash", ["-c", &line]);
    let pty = spawn(&Options::new(bash, "xterm-256color")).unwrap();
    let _idle = pty.reader().unwrap();
    let foreground = pty.foreground().unwrap();
    let start = std::time::Instant::now();
    for (program, relays) in [("sleep", false), ("ssh", true)] {
        while pty.foreground_program().as_deref() != Some(program)
            || foreground.foreground_may_relay() != relays
        {
            assert!(
                start.elapsed() < Duration::from_secs(20),
                "{program}: {:?}",
                pty.foreground_program()
            );
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(foreground.may_relay(), "{program}");
    }
    std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn the_machine_s_id_is_the_system_s() {
    let id = lokyr_pty::machine_id();
    if cfg!(target_os = "macos") {
        let told = std::process::Command::new("ioreg")
            .args(["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
            .unwrap();
        let told = String::from_utf8_lossy(&told.stdout).into_owned();
        let id = id.expect("macOS gives every machine an id");
        assert!(told.contains(&format!("\"IOPlatformUUID\" = \"{id}\"")));
    } else {
        let told = std::fs::read_to_string("/etc/machine-id").unwrap_or_default();
        assert_eq!(id.unwrap_or_default(), told.trim_end());
    }
}
