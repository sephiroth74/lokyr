//! The tests of the ssh sessions in the panes: found in a pane's
//! foreground, of a real `ssh` that reaches no host, by what the system
//! tells of its process, and gone as it leaves; no ssh run of them.

use lokyr_kernel::ssh::Seen;

use super::*;

/// The folder of a session of the tests' `ssh`, of a config that tells
/// each time that an ssh reads it, by a command that it runs, and of a
/// host reached through a command that tells that it started, then waits
/// for a file and connects to nothing. Both are scripts of `sh`, as ssh
/// runs its commands in the user's shell; the wait is half a minute at
/// most. The folder goes with it.
struct Session {
    folder: PathBuf,
}

impl Session {
    /// A session for `test`, whose host's command tells that it started in
    /// a file and, while it `talks`, on the terminal.
    fn new(test: &str, talks: bool) -> Self {
        let session = Self {
            folder: real_directory(test),
        };
        let (count, proxy) = (
            session.folder.join("count.sh"),
            session.folder.join("proxy.sh"),
        );
        std::fs::write(
            &count,
            format!("echo read >> '{}'\n", session.read().display()),
        )
        .unwrap();
        let told = if talks { "echo proxying >&2\n" } else { "" };
        std::fs::write(
            &proxy,
            format!(
                "{told}echo started > '{}'\ni=0\nwhile [ ! -e '{}' ] && [ $i -lt 600 ]; do\n  \
                 sleep 0.05\n  i=$((i+1))\ndone\n",
                session.started().display(),
                session.over().display()
            ),
        )
        .unwrap();
        std::fs::write(
            session.folder.join("config"),
            format!(
                "Match exec \"/bin/sh '{}'\"\n  User me\nHost build\n  HostName \
                 build-3.example\n  ProxyCommand /bin/sh '{}'\n",
                count.display(),
                proxy.display()
            ),
        )
        .unwrap();
        session
    }

    /// The file that tells each read of the config.
    fn read(&self) -> PathBuf {
        self.folder.join("read")
    }

    /// The file that tells that the host's command started.
    fn started(&self) -> PathBuf {
        self.folder.join("started")
    }

    /// The file that ends the host's command, and its ssh with it.
    fn over(&self) -> PathBuf {
        self.folder.join("over")
    }

    /// The script of a shell of job control, as an interactive one's, whose
    /// ssh is a job of a group of its own in the terminal's foreground: it
    /// tells `ready` in the session's folder, runs the session's ssh once
    /// it reads a line, which it echoes while `echoes`, then tells `back`
    /// and waits.
    fn script(&self, ready: &str, echoes: bool) -> String {
        let echo = if echoes { "" } else { "stty -echo; " };
        format!(
            "set -m; {echo}cd '{}'; echo {ready}; read go; ssh -F config -p 2222 build; echo \
             back; read line",
            self.folder.display()
        )
    }

    /// The script of a shell that tells `ready` in the session's folder
    /// and, once it reads a line, leaves its place to the session's ssh, of
    /// the same process and group.
    fn replaced(&self) -> String {
        format!(
            "cd '{}'; echo ready; read go; exec ssh -F config -p 2222 build",
            self.folder.display()
        )
    }

    /// Whether `seen` is the session's ssh: its arguments past its name,
    /// the folder that it runs in, and its executable, the system's ssh.
    fn is(&self, seen: &Seen) -> bool {
        seen.args == ["-F", "config", "-p", "2222", "build"]
            && seen.directory.as_deref() == Some(self.folder.as_path())
            && seen.program.is_absolute()
            && seen.program.file_name().is_some_and(|name| name == "ssh")
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// The ssh session of `pane`.
fn ssh_in(app: &App, pane: PaneId) -> Option<Seen> {
    app.workspace.pane(pane)?.ssh().cloned()
}

/// A program that tells `ready-a` and waits.
fn waiting() -> Program {
    shell("echo ready-a; exec cat")
}

#[test]
fn a_pane_keeps_the_ssh_session_of_its_foreground_until_it_leaves_and_runs_no_ssh_of_it() {
    let session = Session::new("ssh-session", true);
    let (mut fake, mut app, window) = started_with(shell(&session.script("ready", true)));
    let pane = app.focused(window).unwrap();
    // A shell in the foreground: no session.
    assert_eq!(ssh_in(&app, pane), None);
    app.workspace.pane(pane).unwrap().send_text("\n");
    // The session, as ssh's output shows.
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    let seen = ssh_in(&app, pane).unwrap();
    assert!(session.is(&seen), "{seen:?}");
    // No connection came of it: ssh ends, and the shell's `read`, a
    // builtin, holds the foreground, as a prompt: no session.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "back"));
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_none());
    // The config was read once, by the session's own ssh: the app ran no
    // ssh of the arguments that it saw.
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

#[test]
fn a_pane_s_ssh_is_found_of_its_output_while_another_pane_has_the_keyboard() {
    let session = Session::new("ssh-behind", true);
    let (mut fake, mut app, window, first, second) =
        super::panes::two_panes(waiting(), &shell(&session.script("ready-b", true)));
    assert_eq!(app.focused(window), Some(first));
    // The second pane's ssh, whose output brings the look at its pane, and
    // none in the pane that has the keyboard.
    app.workspace.pane(second).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, second).is_some());
    let seen = ssh_in(&app, second).unwrap();
    assert!(session.is(&seen), "{seen:?}");
    assert_eq!(ssh_in(&app, first), None);
    assert_eq!(app.focused(window), Some(first));
    // And gone as it leaves, of the shell's output after it.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, second).is_none());
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

#[test]
fn an_ssh_that_starts_without_a_word_is_found_as_its_pane_takes_the_keyboard() {
    let session = Session::new("ssh-quiet", false);
    let (mut fake, mut app, window, first, second) =
        super::panes::two_panes(waiting(), &shell(&session.script("ready-b", false)));
    assert_eq!(app.focused(window), Some(first));
    // The shell echoes nothing of the line, and ssh tells nothing while
    // its host's command waits: no output of the pane's brings a look.
    app.workspace.pane(second).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, _| session.started().exists());
    // The keyboard's move looks at the pane that takes it.
    app.focus_pane(&mut fake, window, second);
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, second).is_some());
    let seen = ssh_in(&app, second).unwrap();
    assert!(session.is(&seen), "{seen:?}");
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, second).is_none());
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

#[test]
fn an_ssh_that_takes_its_shell_s_place_is_found_in_the_same_group() {
    let session = Session::new("ssh-replaces", true);
    let (mut fake, mut app, window) = started_with(shell(&session.replaced()));
    let pane = app.focused(window).unwrap();
    // The shell, looked at as it told that it was ready: no session.
    assert_eq!(ssh_in(&app, pane), None);
    // Its `exec` leaves the process and its group as they are, of another
    // program: the session is found of the program, at its output.
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    let seen = ssh_in(&app, pane).unwrap();
    assert!(session.is(&seen), "{seen:?}");
    // The pane's program ends with it, of ssh's failure: its screen is
    // kept, or the pane closed, and no session is there.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_none());
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}
