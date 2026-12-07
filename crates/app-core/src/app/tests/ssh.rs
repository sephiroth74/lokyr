//! The tests of the ssh sessions in the panes: found in a pane's
//! foreground, of a real `ssh` that reaches no host, by what the system
//! tells of its process, and gone as it leaves; no ssh run of them. And of
//! the install on a session's host and its removal: their items of the
//! menus, and their popups of the app's own command.

use lokyr_kernel::ssh::Seen;

use super::floating::command;
use super::*;

/// The palette's hosts' picker, and its title.
const CONNECT_HOST: &str = "command-palette.hosts";
const CONNECT_TITLE: &str = "Connect to Host…";

/// The title of the install on a host, as the menus show it.
const INSTALL_TITLE: &str = "Install Lokyr Integration on Host…";

/// The title of the removal from a host, as the menus show it.
const REMOVE_TITLE: &str = "Remove Lokyr Integration from Host…";

/// Whether the menu bar's items of the install on a host and of its
/// removal are both enabled, or both dimmed: none else.
fn host_items(fake: &Fake) -> Option<bool> {
    let install = fake.command_enabled(INSTALL_HOST);
    (install == fake.command_enabled(REMOVE_HOST)).then_some(install)
}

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

    /// The file where the command that stands for the app's own tells
    /// its variables.
    fn environment(&self) -> PathBuf {
        self.folder.join("environment")
    }

    /// A shell in the session's folder to stand for the login shell, which
    /// sets a variable as the login files do, then runs its command line.
    fn login_shell(&self) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        let shell = self.folder.join("login-shell");
        std::fs::write(
            &shell,
            "#!/bin/sh\nexport LOKYR_TEST_LOGIN=yes\nexec /bin/sh \"$@\"\n",
        )
        .unwrap();
        std::fs::set_permissions(&shell, std::fs::Permissions::from_mode(0o755)).unwrap();
        shell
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
        self.script_of(ready, echoes, "")
    }

    /// The script of [`Session::script`], whose ssh runs the remote
    /// `command`, of none an interactive session.
    fn script_of(&self, ready: &str, echoes: bool, command: &str) -> String {
        let echo = if echoes { "" } else { "stty -echo; " };
        format!(
            "set -m; {echo}cd '{}'; echo {ready}; read go; LOKYR_TEST_SESSION=theirs ssh -F \
             config -p 2222 build {command}; echo back; read line",
            self.folder.display()
        )
    }

    /// The script of [`Session::script`], whose ssh starts of itself, of no
    /// line read and no word, once [`Session::go`] is there: after the
    /// output that the shell told `ready` of, and its looks.
    fn late(&self) -> String {
        format!(
            "set -m; stty -echo; cd '{}'; echo ready; while [ ! -e '{}' ]; do sleep 0.02; done; \
             ssh -F config -p 2222 build; echo back; read line",
            self.folder.display(),
            self.go().display()
        )
    }

    /// The file that starts the ssh of [`Session::late`].
    fn go(&self) -> PathBuf {
        self.folder.join("go")
    }

    /// A command in the session's folder to stand for the app's own, which
    /// gives its terminal a title, tells the folder that it runs in and
    /// its arguments, a line each, in the file that it gives, and the
    /// variables of the tests' login shell and of the session's ssh in
    /// [`Session::environment`], then waits for the session's end and ends
    /// of 0. A file just written is busy while another test's fork holds
    /// it open: it is started, of the argument `ready` that ends it at
    /// once, until the system runs it.
    fn lokyr(&self) -> (PathBuf, PathBuf) {
        use std::os::unix::fs::PermissionsExt;
        let (lokyr, asked) = (self.folder.join("lokyr"), self.folder.join("asked"));
        std::fs::write(
            &lokyr,
            format!(
                "#!/bin/sh\n[ \"$1\" = ready ] && exit 0\nprintf '\\033]2;Theirs\\007'\nprintf \
                 'login=%s session=%s\\n' \"${{LOKYR_TEST_LOGIN-}}\" \"${{LOKYR_TEST_SESSION-}}\" > \
                 '{environment}'\n{{ pwd; printf '%s\\n' \"$@\"; }} > '{asked}.new'\nmv '{asked}.new' \
                 '{asked}'\ni=0\nwhile [ ! -e '{over}' ] && [ $i -lt 600 ]; do\n  sleep 0.05\n  \
                 i=$((i+1))\ndone\nexit 0\n",
                asked = asked.display(),
                environment = self.environment().display(),
                over = self.over().display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&lokyr, std::fs::Permissions::from_mode(0o755)).unwrap();
        let start = Instant::now();
        while let Err(error) = std::process::Command::new(&lokyr).arg("ready").status() {
            assert_eq!(error.kind(), std::io::ErrorKind::ExecutableFileBusy);
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(5));
        }
        (lokyr, asked)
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

/// The floating panes of the tab of `pane`.
fn floating_over(app: &App, pane: PaneId) -> Vec<PaneId> {
    let tab = app.workspace.tab_of(pane).unwrap();
    let held = app.workspace.tab(tab).unwrap();
    held.floating()
        .iter()
        .map(|floating| floating.pane)
        .collect()
}

/// Opens the context menu of `window`'s pane: its items' titles, and its
/// dimmed commands.
fn context_items(fake: &mut Fake, app: &mut App, window: WindowId) -> (Vec<String>, Vec<String>) {
    let menus = fake.context_menus().len();
    let at = Point { x: 10.0, y: 10.0 };
    right_click(fake, app, window, at, Modifiers::NONE);
    run_until(fake, app, |fake, _| fake.context_menus().len() > menus);
    let (_, items, dimmed) = context_menu(fake, window);
    (items, dimmed)
}

#[test]
fn the_install_on_a_host_and_its_removal_are_offered_while_the_pane_keeps_an_ssh_session() {
    let session = Session::new("ssh-offered", true);
    let (mut fake, mut app, window) = focused_with(shell(&session.script("ready", true)));
    let pane = app.focused(window).unwrap();
    let titles = [INSTALL_TITLE.to_owned(), REMOVE_TITLE.to_owned()];
    // The Shell menu's last items, after a line, the hosts' picker first.
    let shell = &fake.main_menu().unwrap().menus[1];
    assert!(
        matches!(
            &shell.items[shell.items.len() - 4..],
            [
                MenuItem::Separator,
                MenuItem::Command { title: connect, command: connects, .. },
                MenuItem::Command { title: install, command: installs, .. },
                MenuItem::Command { title: remove, command: removes, .. },
            ] if connect == CONNECT_TITLE && connects == CONNECT_HOST
                && install == INSTALL_TITLE && installs == INSTALL_HOST
                && remove == REMOVE_TITLE && removes == REMOVE_HOST
        ),
        "{:?}",
        shell.items
    );
    for name in [CONNECT_HOST, INSTALL_HOST, REMOVE_HOST] {
        assert_eq!(
            commands_of(&shell.items)
                .filter(|(_, command)| *command == name)
                .count(),
            1,
            "{name}"
        );
    }
    // A shell in the foreground: dimmed in the menu bar, left out of the
    // pane's menu, and the commands open nothing.
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(host_items(&fake), Some(false));
    for name in [INSTALL_HOST, REMOVE_HOST] {
        assert_eq!(app.menu_enabled.get(name), Some(&false), "{name}");
    }
    let (items, _) = context_items(&mut fake, &mut app, window);
    assert!(
        !titles.iter().any(|title| items.contains(title)),
        "{items:?}"
    );
    command(&mut fake, &mut app, INSTALL_HOST);
    command(&mut fake, &mut app, REMOVE_HOST);
    assert!(floating_over(&app, pane).is_empty());
    // The session: enabled, as the frame of ssh's output settles it, and
    // in the pane's menu, a group of their own, not dimmed.
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |fake, _| {
        host_items(fake) == Some(true)
    });
    assert!(ssh_in(&app, pane).is_some());
    for name in [INSTALL_HOST, REMOVE_HOST] {
        assert_eq!(app.menu_enabled.get(name), Some(&true), "{name}");
    }
    let (items, dimmed) = context_items(&mut fake, &mut app, window);
    assert_eq!(
        items[items.len() - 3..],
        ["-".to_owned(), titles[0].clone(), titles[1].clone()],
        "{items:?}"
    );
    for name in [INSTALL_HOST, REMOVE_HOST] {
        assert!(!dimmed.contains(&name.to_owned()), "{dimmed:?}");
    }
    // The window's focus goes, and comes back: the items with it, at the
    // event, of no frame.
    fake.send(&mut app, window, WindowEvent::Focused(false));
    assert_eq!(host_items(&fake), Some(false));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    assert_eq!(host_items(&fake), Some(true));
    // A menu made anew, as of other keys, keeps them enabled.
    app.set_menu(&mut fake);
    assert_eq!(host_items(&fake), Some(true));
    // It leaves: dimmed again, and out of the pane's menu.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |fake, _| {
        host_items(fake) == Some(false)
    });
    let (items, _) = context_items(&mut fake, &mut app, window);
    assert!(
        !titles.iter().any(|title| items.contains(title)),
        "{items:?}"
    );
    command(&mut fake, &mut app, INSTALL_HOST);
    command(&mut fake, &mut app, REMOVE_HOST);
    assert!(floating_over(&app, pane).is_empty());
    // A menu made anew, whose items are all enabled, dims them at once.
    app.set_menu(&mut fake);
    assert_eq!(host_items(&fake), Some(false));
    // The config was read once, by the session's own ssh.
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

#[test]
fn the_install_on_a_host_opens_a_popup_of_the_app_s_command_of_the_session_s_ssh() {
    let session = Session::new("ssh-popup", true);
    let (mut fake, mut app, window) = focused_with(shell(&session.script("ready", true)));
    let pane = app.focused(window).unwrap();
    let (lokyr, asked) = session.lokyr();
    app.lokyr = Some(lokyr);
    app.popup_shell = Some(session.login_shell());
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    let seen = ssh_in(&app, pane).unwrap();
    // The command opens a popup over the session's tab, which takes the
    // keyboard: the app's own command, in the session's folder, of the
    // install that asks first, the session's own ssh by its path, and the
    // session's arguments, each as it is.
    command(&mut fake, &mut app, INSTALL_HOST);
    let [popup] = floating_over(&app, pane)[..] else {
        panic!("one popup: {:?}", floating_over(&app, pane));
    };
    let tab = app.workspace.tab_of(pane).unwrap();
    assert!(app.workspace.tab(tab).unwrap().is_popup(popup));
    assert_eq!(app.focused(window), Some(popup));
    // Its header tells what it is in the app's own words from the first,
    // by nothing of the session's folder nor of the command in it, and
    // keeps them as that command gives its terminal a title.
    let header =
        |app: &App| super::super::frame::plain_header_title(app.workspace.pane(popup).unwrap());
    assert_eq!(header(&app), "Install Lokyr Integration on Host");
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(popup).unwrap().label().title.as_deref() == Some("Theirs")
    });
    assert_eq!(header(&app), "Install Lokyr Integration on Host");
    run_until(&mut fake, &mut app, |_, _| asked.exists());
    let told = std::fs::read_to_string(&asked).unwrap();
    let ssh = seen.program.to_str().unwrap();
    assert!(seen.program.is_absolute(), "{ssh}");
    let folder = session.folder.to_str().unwrap();
    assert_eq!(
        told.lines().collect::<Vec<_>>(),
        [
            folder,
            "+ssh-install",
            "--ask",
            "--ssh",
            ssh,
            "--",
            "-F",
            "config",
            "-p",
            "2222",
            "build"
        ]
    );
    // It ran of the login shell's environment, the tests' standing for
    // the user's, through its command of its arguments; of nothing of the
    // environment of the session's ssh, which chose its own.
    assert_eq!(
        std::fs::read_to_string(session.environment()).unwrap(),
        "login=yes session=\n"
    );
    // The popup has the keyboard, of no session of its own: the item dims,
    // and the command opens no second popup over it.
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.command_enabled(INSTALL_HOST)
    });
    command(&mut fake, &mut app, INSTALL_HOST);
    assert_eq!(floating_over(&app, pane), [popup]);
    // The app ran no ssh of the session's arguments: its config was read
    // once, by the session's own.
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
    // The command ends of 0, and its popup closes.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_some() && floating_over(app, pane).is_empty()
    });
}

#[test]
fn the_removal_from_a_host_opens_a_popup_of_the_app_s_command_that_removes() {
    let session = Session::new("ssh-remove-popup", true);
    let (mut fake, mut app, window) = focused_with(shell(&session.script("ready", true)));
    let pane = app.focused(window).unwrap();
    let (lokyr, asked) = session.lokyr();
    app.lokyr = Some(lokyr);
    app.popup_shell = Some(session.login_shell());
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    let seen = ssh_in(&app, pane).unwrap();
    // The install's popup, of the removal's own header and its option.
    command(&mut fake, &mut app, REMOVE_HOST);
    let [popup] = floating_over(&app, pane)[..] else {
        panic!("one popup: {:?}", floating_over(&app, pane));
    };
    let tab = app.workspace.tab_of(pane).unwrap();
    assert!(app.workspace.tab(tab).unwrap().is_popup(popup));
    assert_eq!(app.focused(window), Some(popup));
    let header =
        |app: &App| super::super::frame::plain_header_title(app.workspace.pane(popup).unwrap());
    assert_eq!(header(&app), "Remove Lokyr Integration from Host");
    run_until(&mut fake, &mut app, |_, _| asked.exists());
    let told = std::fs::read_to_string(&asked).unwrap();
    assert_eq!(
        told.lines().collect::<Vec<_>>(),
        [
            session.folder.to_str().unwrap(),
            "+ssh-install",
            "--ask",
            "--remove",
            "--ssh",
            seen.program.to_str().unwrap(),
            "--",
            "-F",
            "config",
            "-p",
            "2222",
            "build"
        ]
    );
    // No second popup over it, and no ssh of the session's arguments.
    run_until(&mut fake, &mut app, |fake, _| {
        host_items(fake) == Some(false)
    });
    command(&mut fake, &mut app, REMOVE_HOST);
    command(&mut fake, &mut app, INSTALL_HOST);
    assert_eq!(floating_over(&app, pane), [popup]);
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_some() && floating_over(app, pane).is_empty()
    });
}

#[test]
fn the_install_s_program_is_the_login_shell_s_of_its_arguments_never_of_its_line() {
    // The login shell runs the app's command, of its path and arguments as
    // they are; a shell of the tests', of its command of its arguments.
    let args: Vec<std::ffi::OsString> = ["+ssh-install", "--", "it's $(x)", ""]
        .into_iter()
        .map(Into::into)
        .collect();
    let lokyr = PathBuf::from("/Applications/Lokyr.app/Contents/MacOS/lokyr");
    assert_eq!(
        super::super::spawn::login_program(None, lokyr.clone(), args.clone()),
        Program::LoginProgram {
            program: lokyr.clone(),
            args: args.clone(),
        }
    );
    let mut all: Vec<std::ffi::OsString> = vec![
        "-c".into(),
        "exec \"$0\" \"$@\"".into(),
        lokyr.clone().into(),
    ];
    all.extend(args.iter().cloned());
    assert_eq!(
        super::super::spawn::login_program(Some(std::path::Path::new("/bin/sh")), lokyr, args),
        Program::command("/bin/sh", all)
    );
}

#[test]
fn the_install_on_a_host_runs_the_ssh_that_the_system_finds_where_the_session_s_is_no_file() {
    let session = Session::new("ssh-no-file", true);
    let (mut fake, mut app, window) = focused_with(shell(&session.script("ready", true)));
    let pane = app.focused(window).unwrap();
    let (lokyr, asked) = session.lokyr();
    app.lokyr = Some(lokyr);
    app.popup_shell = Some(PathBuf::from("/bin/sh"));
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    // A session whose program is no file, as one that the system told no
    // path of, or a path that is gone, and one of a path from a folder that
    // nothing tells, though a file is there from the app's own: no ssh
    // named, the command's own choice, which is the one that the system
    // finds. Its folder is the one that the pane keeps of the session,
    // another than the pane's program's.
    assert!(PathBuf::from("Cargo.toml").is_file());
    let elsewhere = session.folder.join("elsewhere");
    std::fs::create_dir(&elsewhere).unwrap();
    for (at, program) in ["ssh", "/no/such/folder/ssh", "Cargo.toml"]
        .into_iter()
        .enumerate()
    {
        let mut seen = ssh_in(&app, pane).unwrap();
        seen.program = PathBuf::from(program);
        seen.directory = Some(elsewhere.clone());
        assert!(app.workspace.set_pane_ssh(pane, Some(seen)));
        let _ = std::fs::remove_file(&asked);
        app.focus_pane(&mut fake, window, pane);
        command(&mut fake, &mut app, INSTALL_HOST);
        assert_eq!(floating_over(&app, pane).len(), at + 1);
        run_until(&mut fake, &mut app, |_, _| asked.exists());
        let told = std::fs::read_to_string(&asked).unwrap();
        assert_eq!(
            told.lines().collect::<Vec<_>>(),
            [
                elsewhere.to_str().unwrap(),
                "+ssh-install",
                "--ask",
                "--",
                "-F",
                "config",
                "-p",
                "2222",
                "build"
            ],
            "{program}"
        );
    }
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_some() && floating_over(app, pane).is_empty()
    });
}

#[test]
fn an_ssh_of_a_remote_command_is_no_session_to_install_for() {
    let session = Session::new("ssh-commanded", true);
    let script = session.script_of("ready", true, "true");
    let (mut fake, mut app, window) = focused_with(shell(&script));
    let pane = app.focused(window).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    // The ssh is in the foreground, as its host's command tells, on the
    // terminal, whose frame looks at the pane: no session of it.
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "proxying"));
    assert_eq!(
        app.workspace
            .pane(pane)
            .unwrap()
            .foreground_program()
            .as_deref(),
        Some("ssh")
    );
    assert_eq!(ssh_in(&app, pane), None);
    assert!(!fake.command_enabled(INSTALL_HOST));
    let (items, _) = context_items(&mut fake, &mut app, window);
    assert!(
        !items.contains(&INSTALL_TITLE.to_owned()) && !items.contains(&REMOVE_TITLE.to_owned()),
        "{items:?}"
    );
    command(&mut fake, &mut app, INSTALL_HOST);
    assert!(floating_over(&app, pane).is_empty());
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "back"));
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

#[test]
fn an_ssh_that_started_without_a_word_is_found_as_the_install_is_asked() {
    let session = Session::new("ssh-asked", false);
    let (mut fake, mut app, window) = focused_with(shell(&session.script("ready", false)));
    let pane = app.focused(window).unwrap();
    let (lokyr, asked) = session.lokyr();
    app.lokyr = Some(lokyr);
    app.popup_shell = Some(PathBuf::from("/bin/sh"));
    // The shell echoes nothing of the line, and ssh tells nothing while
    // its host's command waits: no output brings a look at the pane, which
    // keeps no session, its item dimmed.
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, _| session.started().exists());
    assert_eq!(ssh_in(&app, pane), None);
    assert!(!fake.command_enabled(INSTALL_HOST));
    // The pane's menu looks at the pane as it opens, and shows the item;
    // so does the command as it runs, which opens its popup.
    let (items, dimmed) = context_items(&mut fake, &mut app, window);
    assert!(
        items.contains(&INSTALL_TITLE.to_owned()) && items.contains(&REMOVE_TITLE.to_owned()),
        "{items:?}"
    );
    assert!(!dimmed.contains(&INSTALL_HOST.to_owned()), "{dimmed:?}");
    assert!(app.workspace.set_pane_ssh(pane, None));
    app.ssh_groups.remove(&pane);
    command(&mut fake, &mut app, INSTALL_HOST);
    assert_eq!(floating_over(&app, pane).len(), 1);
    run_until(&mut fake, &mut app, |_, _| asked.exists());
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_some() && floating_over(app, pane).is_empty()
    });
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

#[test]
fn a_kept_screen_s_ssh_is_no_session_to_install_for() {
    let session = Session::new("ssh-kept", true);
    let (mut fake, mut app, window) = focused_with(shell(&session.replaced()));
    let pane = app.focused(window).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |fake, _| {
        fake.command_enabled(INSTALL_HOST)
    });
    // ssh ends of its failure, and the pane's program with it: its screen
    // is kept, of no session, the item dimmed and the command of nothing.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_some_and(Pane::is_kept)
    });
    run_until(&mut fake, &mut app, |fake, _| {
        !fake.command_enabled(INSTALL_HOST)
    });
    let (items, _) = context_items(&mut fake, &mut app, window);
    assert!(
        !items.contains(&INSTALL_TITLE.to_owned()) && !items.contains(&REMOVE_TITLE.to_owned()),
        "{items:?}"
    );
    command(&mut fake, &mut app, INSTALL_HOST);
    assert!(floating_over(&app, pane).is_empty());
}

#[test]
fn an_ssh_that_starts_without_a_word_enables_the_item_at_the_looks_after_the_output() {
    // No plugin, whose views would bring frames: past the frame of the
    // shell's output, the looks alone settle the item, of the titles'
    // timer that the test fires at its time, and of no frame.
    let session = Session::new("ssh-looked", false);
    let mut fake = Fake::default();
    let mut app = app(Config::without_plugins(), shell(&session.late()));
    app.title_look = Some(TITLE_LOOK);
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let pane = app.focused(window).unwrap();
    assert!(!fake.command_enabled(INSTALL_HOST));
    // The app's events alone, of no frame and no timer.
    let until = |fake: &mut Fake, app: &mut App, done: &dyn Fn(&App) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !done(app) {
            assert!(Instant::now() < deadline, "not done in time");
            fake.deliver_wake(app);
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    let foreground = |app: &App| app.workspace.pane(pane).unwrap().foreground_program();
    // The titles' looks at their times, until `found` of the pane's ssh.
    let look = |fake: &mut Fake, app: &mut App, found: &dyn Fn(Option<Seen>) -> bool| {
        while !found(ssh_in(app, pane)) {
            let (_, at) = app.title_timer.expect("a look to come");
            fake.fire_timers(app, at);
        }
    };
    // The ssh starts of no word, once the test tells it: its frame of
    // output came before it, and found no session.
    std::fs::write(session.go(), "").unwrap();
    until(&mut fake, &mut app, &|_| session.started().exists());
    assert_eq!(foreground(&app).as_deref(), Some("ssh"));
    assert_eq!(ssh_in(&app, pane), None);
    assert!(!fake.command_enabled(INSTALL_HOST));
    // A look after the output finds the session, and enables the item.
    look(&mut fake, &mut app, &|seen| seen.is_some());
    assert!(session.is(&ssh_in(&app, pane).unwrap()));
    assert!(fake.command_enabled(INSTALL_HOST));
    // Its end, which a later look finds, dims it.
    std::fs::write(session.over(), "").unwrap();
    until(&mut fake, &mut app, &|app| {
        foreground(app).as_deref() != Some("ssh")
    });
    look(&mut fake, &mut app, &|seen| seen.is_none());
    assert!(!fake.command_enabled(INSTALL_HOST));
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

/// A plugin of an item of its own title, in the pane's menu, of the app's
/// install on a host.
struct Hoster;

impl plugins::Plugin for Hoster {
    fn activate(&mut self, cx: &mut plugins::Cx<'_>) -> Result<(), Error> {
        cx.add_menu_item(plugins::host::MenuItem {
            place: plugins::host::MenuPlace::PaneContext,
            command: INSTALL_HOST.to_owned(),
            args: Args::new(),
            title: Some("Install There".to_owned()),
            submenu: None,
            ticked: false,
        })
    }
}

#[test]
fn a_plugin_s_item_of_the_install_on_a_host_dims_in_a_pane_of_no_session() {
    let session = Session::new("ssh-plugin-item", true);
    let mut fake = Fake::default();
    let mut app = app(unpadded(), shell(&session.script("ready", true)))
        .with_plugin("hoster", Box::new(Hoster));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    let pane = app.focused(window).unwrap();
    // Whether the plugin's item is dimmed, in the pane's menu as it opens;
    // and whether the app's own is there.
    let items = |fake: &mut Fake, app: &mut App| {
        let (titles, _) = context_items(fake, app, window);
        let (_, _, menu) = fake.context_menus().last().unwrap();
        let theirs = menu
            .items
            .iter()
            .find_map(|item| match item {
                MenuItem::Command { title, command, .. } if title == "Install There" => {
                    Some(command.clone())
                }
                _ => None,
            })
            .expect("the plugin's item");
        (
            menu.dimmed.contains(&theirs),
            titles.contains(&INSTALL_TITLE.to_owned()),
        )
    };
    // A shell in the foreground: the plugin's item stays, dimmed, as the
    // command would do nothing; the app's own is left out.
    assert_eq!(items(&mut fake, &mut app), (true, false));
    // The session: both, neither dimmed.
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    assert_eq!(items(&mut fake, &mut app), (false, true));
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_none());
    assert_eq!(items(&mut fake, &mut app), (true, false));
}

/// A session of `test`, whose host's command tells, as a shell there
/// would through ssh's output, its folder on the host `box`, of OSC 7, and
/// a line of two files' lines, `/srv/a.rs:42:7` from the column 4 and
/// `src/main.rs:3` from 19; the app of the config `text` in its window,
/// focused, the session's ssh found and the line shown, and the line's
/// row.
fn remote_files(test: &str, text: &str) -> (Session, Fake, App, WindowId, u16) {
    let session = Session::new(test, true);
    std::fs::write(
        session.folder.join("proxy.sh"),
        format!(
            "printf '\\033]7;file://box/home/me/app\\007see /srv/a.rs:42:7 src/main.rs:3\\n' >&2\n\
             i=0\nwhile [ ! -e '{}' ] && [ $i -lt 600 ]; do\n  sleep 0.05\n  i=$((i+1))\ndone\n",
            session.over().display()
        ),
    )
    .unwrap();
    let (mut fake, mut app, window, _) = pasting(test, text, shell(&session.script("ready", true)));
    let pane = app.focused(window).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| {
        let pane = app.workspace.pane(pane).unwrap();
        ssh_in(app, pane.id()).is_some()
            && pane.remote().and_then(|remote| remote.told).as_deref() == Some("box")
            && shows(app, window, "src/main.rs:3")
    });
    let row = screen(&app, window)
        .iter()
        .position(|line| line.contains("src/main.rs:3"))
        .unwrap();
    (session, fake, app, window, u16::try_from(row).unwrap())
}

/// Opens with Command-click what `window` shows at `col` of `row`.
fn cmd_click_at(fake: &mut Fake, app: &mut App, window: WindowId, (col, row): (u16, u16)) {
    fake.send(app, window, click(true, cell(col, row), CMD, 1));
    fake.send(app, window, click(false, cell(col, row), CMD, 1));
    resolved(fake, app);
}

#[test]
fn a_file_s_line_that_a_session_s_host_shows_opens_there_in_the_editor_that_reaches_it() {
    // An editor that reaches a file over ssh: its address of ssh's
    // destination, as its command line names it, which the editor's own
    // ssh takes with the config; a relative path of the shell's folder
    // there.
    let text = "[links]\neditor = \"vscode\"\nurls = \"open\"\n";
    let (session, mut fake, mut app, window, row) = remote_files("ssh-editor", text);
    cmd_click_at(&mut fake, &mut app, window, (6, row));
    cmd_click_at(&mut fake, &mut app, window, (21, row));
    assert_eq!(
        fake.opened(),
        [
            "vscode://vscode-remote/ssh-remote+build/srv/a.rs:42:7",
            "vscode://vscode-remote/ssh-remote+build/home/me/app/src/main.rs:3:1",
        ]
    );
    assert!(fake.alerts().is_empty());
    std::fs::write(session.over(), "").unwrap();
    // As a URL, asked first by default, of the address in full.
    let text = "[links]\neditor = \"zed\"\n";
    let (session, mut fake, mut app, window, row) = remote_files("ssh-editor-asked", text);
    cmd_click_at(&mut fake, &mut app, window, (6, row));
    assert!(fake.opened().is_empty());
    let asked = fake.alerts().last().expect("a question");
    assert_eq!(asked.alert.message, "Open this link?");
    assert_eq!(asked.alert.detail, "zed://ssh/build/srv/a.rs:42:7");
    fake.answer_alert(&mut app, asked.id, 0);
    resolved(&mut fake, &mut app);
    assert_eq!(fake.opened(), ["zed://ssh/build/srv/a.rs:42:7"]);
    std::fs::write(session.over(), "").unwrap();
    // The system's editor, which opens no file of another machine: told,
    // of the host's name, nothing opened.
    let (session, mut fake, mut app, window, row) =
        remote_files("ssh-editor-told", "[links]\nurls = \"open\"\n");
    cmd_click_at(&mut fake, &mut app, window, (6, row));
    run_until(&mut fake, &mut app, |_, app| {
        !super::notices::card_texts(app, window).is_empty()
    });
    let told = super::notices::card_texts(&app, window).join(" ");
    assert!(told.contains("/srv/a.rs") && told.contains("box"), "{told}");
    assert!(fake.opened().is_empty() && fake.alerts().is_empty());
    std::fs::write(session.over(), "").unwrap();
}
