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

    /// The script of a shell of job control, as [`Session::script`]'s,
    /// that runs the session's ssh twice, once it reads a line each time,
    /// and tells `back` after the first and `again` after the second; a
    /// line before the first that reads as the terminal's own words of a
    /// host, which tells nothing.
    fn twice(&self) -> String {
        format!(
            "set -m; cd '{}'; echo ready; read go; echo \"lokyr: build lacks Lokyr's terminfo \
             entry\"; printf '\\033]777;notify;lokyr;build\\007'; ssh -F config -p 2222 build; \
             echo back; read go; ssh -F config -p 2222 build; echo again; read line",
            self.folder.display()
        )
    }

    /// The script of [`Session::twice`], whose ssh runs a third time, once
    /// it reads a line, and tells `thrice` after it.
    fn thrice(&self) -> String {
        format!(
            "set -m; cd '{}'; echo ready; read go; echo \"lokyr: build lacks Lokyr's terminfo \
             entry\"; printf '\\033]777;notify;lokyr;build\\007'; ssh -F config -p 2222 build; \
             echo back; read go; ssh -F config -p 2222 build; echo again; read go; ssh -F config \
             -p 2222 build; echo thrice; read line",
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

/// The app of `session`'s shell of `script`, once it tells `ready`, of a
/// window of the keyboard and of no padding, of a state's folder and a
/// config file of its own, which names the hosts that it leaves out: the
/// folder where the shells' `ssh` keeps a host that lacks the terminal's
/// entry, by the session's terminal, and the file that Ignore This Host
/// writes. The folder of the hosts kept, and the config file.
fn told_app(session: &Session, script: &str) -> (Fake, App, WindowId, PathBuf, PathBuf) {
    let config = "[window]\npadding-x = 0\npadding-y = 0\ngutter = false\ncolumns = 200\nrows = \
                  62\n\n[terminal]\nssh-hosts-ignored = [\"*.example.com\"]\n";
    let test = session
        .folder
        .file_name()
        .unwrap()
        .to_str()
        .unwrap()
        .to_owned();
    let (fake, mut app, window, file) = pasting(&test, config, shell(script));
    let state = session.folder.join("state");
    app.state = Some(state.clone());
    (
        fake,
        app,
        window,
        state.join(lokyr_kernel::ssh::TOLD_FOLDER),
        file,
    )
}

/// The number of the device of the terminal of `pane`.
fn device_of(app: &App, pane: PaneId) -> u64 {
    app.workspace.pane(pane).unwrap().terminal_device().unwrap()
}

/// The title of Lokyr's own notice that shows.
fn own_title(app: &App) -> Option<String> {
    match app.diagnostics.shown()? {
        lokyr_kernel::diagnostics::Notice::Own(own) => Some(own.notice.title.clone()),
        _ => None,
    }
}

/// The text of the notice of a host that lacks the terminal's entry.
const LACKING: &str =
    "This host lacks Lokyr's terminfo entry, so this session's TERM is xterm-256color.";

/// The titles of that notice's buttons.
const LACKING_ACTIONS: [&str; 2] = ["Install on Host", "Ignore This Host"];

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
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| ssh_in(app, second).is_none(),
        |app| looked_at(app, window, second),
    );
    assert_eq!(std::fs::read_to_string(session.read()).unwrap(), "read\n");
}

#[test]
fn a_pane_s_ssh_that_leaves_before_its_frame_is_gone_of_that_frame() {
    let session = Session::new("ssh-before-frame", true);
    let (mut fake, mut app, window, first, second) =
        super::panes::two_panes(waiting(), &shell(&session.script("ready-b", true)));
    app.workspace.pane(second).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, second).is_some());
    // The screens copied, of every wake that came.
    fake.deliver_wake(&mut app);
    super::frames_until_drawn(&mut fake, &mut app, window);
    // The ssh leaves, and the shell tells `back` after it: no wake of them
    // reaches the app, as one that comes after a look and before the frame
    // that copies the screen does not.
    std::fs::write(session.over(), "").unwrap();
    let deadline = Instant::now() + Duration::from_secs(30);
    while !holds(&app, second, "back") {
        assert!(Instant::now() < deadline, "no `back`");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(ssh_in(&app, second).is_some());
    // The frame that shows that output looks at its pane after it.
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(
        ssh_in(&app, second),
        None,
        "{}",
        looked_at(&app, window, second)
    );
    assert!(!app.workspace.pane(second).unwrap().runs_program());
    assert_eq!(app.focused(window), Some(first));
}

/// Whether the terminal of `pane` holds `text` now, of no frame's copy.
fn holds(app: &App, pane: PaneId, text: &str) -> bool {
    let shown = app.workspace.pane(pane).unwrap();
    (0..400).any(|row| {
        shown
            .line_text(row, 0)
            .is_some_and(|(line, _)| line.contains(text))
    })
}

/// What the app last found of the foreground of `pane` and what it holds
/// now, and `window`'s screen, for a wait on its ssh session that failed.
fn looked_at(app: &App, window: WindowId, pane: PaneId) -> String {
    let shown = app.workspace.pane(pane).unwrap();
    format!(
        "last look {:?}, now {:?} {:?} {:?}, screen {:?}",
        app.ssh_groups.get(&pane),
        shown.foreground_group(),
        shown.foreground_program(),
        shown.foreground_arguments(),
        screen(app, window)
    )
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
    // keeps no session, its item dimmed. The screen's frames first, of
    // every wake that came, then no event of the app's while the ssh
    // starts: a word that the system's ssh or shell would tell meanwhile,
    // or a frame of the shell's last output that a busy machine holds
    // back, would look too, and find it first.
    fake.deliver_wake(&mut app);
    super::frames_until_drawn(&mut fake, &mut app, window);
    app.workspace.pane(pane).unwrap().send_text("\n");
    let deadline = Instant::now() + Duration::from_secs(30);
    while !session.started().exists() {
        assert!(Instant::now() < deadline, "no ssh");
        std::thread::sleep(Duration::from_millis(5));
    }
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
    // No event of the app's while the ssh starts or ends, so that the looks
    // of the titles' timer alone find it: a word that the system's ssh or
    // shell would tell meanwhile, as of a machine's own setup, would look
    // too, of its output.
    let until = |done: &dyn Fn() -> bool| {
        let deadline = Instant::now() + Duration::from_secs(30);
        while !done() {
            assert!(Instant::now() < deadline, "not done in time");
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
    until(&|| session.started().exists());
    assert_eq!(foreground(&app).as_deref(), Some("ssh"));
    assert_eq!(ssh_in(&app, pane), None);
    assert!(!fake.command_enabled(INSTALL_HOST));
    // A look after the output finds the session, and enables the item.
    look(&mut fake, &mut app, &|seen| seen.is_some());
    assert!(session.is(&ssh_in(&app, pane).unwrap()));
    assert!(fake.command_enabled(INSTALL_HOST));
    // Its end, which a later look finds, dims it.
    std::fs::write(session.over(), "").unwrap();
    until(&|| foreground(&app).as_deref() != Some("ssh"));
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

/// The tailnet of one host, `box`, a Linux one, online where `online`.
fn tailnet_of_box(online: bool) -> lokyr_kernel::plugins::host::Tailnet {
    use lokyr_kernel::plugins::host::{Tailnet, TailnetHost, TailnetState};
    Tailnet {
        state: TailnetState::Running,
        this: None,
        hosts: vec![TailnetHost {
            name: "box".to_owned(),
            dns_name: Some("box.tail1234.ts.net".to_owned()),
            addresses: vec!["100.64.0.2".to_owned(), "fd7a:115c::2".to_owned()],
            os: Some("linux".to_owned()),
            online,
            ..TailnetHost::default()
        }],
    }
}

/// Tailscale's command line, a script of `body` in `folder`, which runs
/// there, once the system runs it.
fn tailscale_at(folder: &std::path::Path, body: &str) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;
    let cli = folder.join("tailscale");
    std::fs::write(
        &cli,
        format!("#!/bin/sh\n[ \"$1\" = ready ] && exit 0\ncd \"$(dirname \"$0\")\"\n{body}\n"),
    )
    .unwrap();
    std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).unwrap();
    // A file just written is busy while another test's fork holds it open:
    // the test goes on once the system runs it.
    let start = Instant::now();
    while let Err(error) = std::process::Command::new(&cli).arg("ready").status() {
        assert_eq!(error.kind(), std::io::ErrorKind::ExecutableFileBusy);
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(5));
    }
    cli
}

/// A pane whose ssh's host tells that it is `box`, of its folder, and,
/// where `prompt`, an empty prompt of its shell's marks; the tailnet of
/// `tailnet`, looked at; Tailscale's command line a script of `body` in the
/// session's folder, which runs there; and two files to drop, `a.txt` and
/// `b c.txt`, of six bytes and three.
fn tailnet_pane(
    test: &str,
    prompt: bool,
    tailnet: lokyr_kernel::plugins::host::Tailnet,
    body: &str,
) -> (Session, Fake, App, WindowId, Vec<PathBuf>) {
    let session = Session::new(test, true);
    let marks = if prompt {
        "\\033]133;A\\007box$ \\033]133;B\\007"
    } else {
        "box$ "
    };
    std::fs::write(
        session.folder.join("proxy.sh"),
        format!(
            "printf '\\033]7;file://box/home/me\\007{marks}' >&2\n\
             i=0\nwhile [ ! -e '{}' ] && [ $i -lt 600 ]; do\n  sleep 0.05\n  i=$((i+1))\ndone\n",
            session.over().display()
        ),
    )
    .unwrap();
    let cli = tailscale_at(&session.folder, body);
    let files = session.folder.join("files");
    std::fs::create_dir_all(&files).unwrap();
    std::fs::write(files.join("a.txt"), "hello\n").unwrap();
    std::fs::write(files.join("b c.txt"), "bye").unwrap();
    let (mut fake, mut app, window, _) = pasting(test, "", shell(&session.script("ready", true)));
    app.tailnet = lokyr_kernel::tailnet::Cache::with_reader(move || tailnet.clone());
    app.taildrop.cli = Some(cli);
    let pane = app.focused(window).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| {
            let pane = app.workspace.pane(pane).unwrap();
            ssh_in(app, pane.id()).is_some()
                && pane.remote().and_then(|remote| remote.told).as_deref() == Some("box")
                && shows(app, window, "box$")
                && (!prompt || pane.remote_edited_command_line().as_deref() == Some(""))
                && app.tailnet.hosts().state != lokyr_kernel::plugins::host::TailnetState::Unknown
        },
        |app| {
            let pane = app.workspace.pane(pane).unwrap();
            format!(
                "ssh {:?}, remote {:?}, line {:?}, tailnet {:?}, screen {:?}",
                ssh_in(app, pane.id()),
                pane.remote(),
                pane.remote_edited_command_line(),
                app.tailnet.hosts().state,
                screen(app, window)
            )
        },
    );
    let dropped = vec![files.join("a.txt"), files.join("b c.txt")];
    (session, fake, app, window, dropped)
}

/// Waits for `app`'s tailnet's first look.
fn looked(app: &App) {
    let start = Instant::now();
    while app.tailnet.hosts().state == lokyr_kernel::plugins::host::TailnetState::Unknown {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Drops `files` on `window`, its pointer at `at`.
fn drop_files(fake: &mut Fake, app: &mut App, window: WindowId, files: &[PathBuf], at: Point) {
    fake.set_pointer(window, at);
    fake.send(
        app,
        window,
        WindowEvent::Dropped(lokyr_platform_core::Dropped::Files(files.to_vec())),
    );
}

/// Chooses `command` of `window`'s open menu, which closes.
fn choose(fake: &mut Fake, app: &mut App, window: WindowId, command: &str) {
    fake.send(app, window, WindowEvent::ContextCommand(command.to_owned()));
    fake.send(app, window, WindowEvent::ContextMenuClosed);
}

/// The text of Lokyr's own notice that shows, and its first action's
/// title.
fn own_notice(app: &App) -> Option<(String, Option<String>)> {
    match app.diagnostics.shown()? {
        lokyr_kernel::diagnostics::Notice::Own(own) => Some((
            own.notice.text.clone(),
            own.actions.first().map(|action| action.title.clone()),
        )),
        _ => None,
    }
}

/// The titles of the actions of Lokyr's own notice that shows, in their
/// order.
fn own_actions(app: &App) -> Vec<String> {
    match app.diagnostics.shown() {
        Some(lokyr_kernel::diagnostics::Notice::Own(own)) => own
            .actions
            .iter()
            .map(|action| action.title.clone())
            .collect(),
        _ => Vec::new(),
    }
}

/// The key of the first action's button of the notice's card, once
/// drawn, which its card shows of its title.
fn action_key(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
) -> lokyr_kernel::plugins::view::Key {
    nth_action_key(fake, app, window, 0)
}

/// The key of the button of the action `nth` of the notice's card, once
/// drawn, which its card shows of its title.
fn nth_action_key(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    nth: usize,
) -> lokyr_kernel::plugins::view::Key {
    use lokyr_kernel::plugins::view::{Key, Kind};
    frames_until_drawn(fake, app, window);
    let id = match app.diagnostics.shown() {
        Some(lokyr_kernel::diagnostics::Notice::Own(own)) => {
            own.actions.get(nth).expect("an action").id.clone()
        }
        shown => panic!("{shown:?}"),
    };
    let key = Key::from(format!("action:{id}").as_str());
    let view = app.windows[&window]
        .chrome
        .iter()
        .find(|view| view.view == super::super::notice_card::notice_view())
        .expect("a card");
    let tree = &view.surface.tree;
    let button = tree.by_key(&key).expect("an action's button");
    let titled = matches!(tree.kind(button), Some(Kind::Button(button)) if Some(&button.label)
        == own_actions(app).get(nth));
    assert!(titled, "{:?}", tree.kind(button));
    key
}

/// Clicks the button of `key` of the notice's card.
fn click_key(fake: &mut Fake, app: &mut App, key: lokyr_kernel::plugins::view::Key) {
    let click = lokyr_kernel::plugins::ui::UiEvent {
        view: super::super::notice_card::notice_view(),
        key,
        kind: lokyr_kernel::plugins::view::UiEventKind::Click,
    };
    app.notice_event(fake, &click);
}

/// Clicks the action's button of the notice's card, which its card shows
/// of its title.
fn click_action(fake: &mut Fake, app: &mut App, window: WindowId) {
    let key = action_key(fake, app, window);
    click_key(fake, app, key);
}

/// Whether the command line told a call of its arguments, a whole line:
/// the shell makes `calls` as it opens it, before it writes the line, which
/// a stop in between would leave out.
fn told_a_call(session: &Session) -> bool {
    std::fs::read_to_string(session.folder.join("calls")).is_ok_and(|calls| calls.ends_with('\n'))
}

/// The script of Tailscale's command line that keeps each call's
/// arguments, a line, and its input, a file of its number.
const KEEPS: &str = r#"echo "$*" >> calls; cat > "got-$(wc -l < calls | tr -d ' ')""#;

#[test]
fn files_dropped_on_a_tailnet_host_s_pane_offer_its_taildrop_and_go_there() {
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-send", true, tailnet_of_box(true), KEEPS);
    // A menu at the drop, of the paths pasted or the files sent.
    let at = Point { x: 120.0, y: 48.0 };
    drop_files(&mut fake, &mut app, window, &files, at);
    let (shown_in, shown_at, menu) = fake.context_menus().last().cloned().expect("a menu");
    assert_eq!((shown_in, shown_at), (window, at));
    let titles: Vec<String> = menu
        .items
        .iter()
        .filter_map(|item| match item {
            lokyr_platform_core::MenuItem::Command { title, .. } => Some(title.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(titles, ["Paste Paths", "Send with Taildrop to box"]);
    assert!(menu.dimmed.is_empty(), "{:?}", menu.dimmed);
    choose(&mut fake, &mut app, window, "drop:taildrop");
    // Sent, each file by its name, its notice telling how far it went,
    // then its end and Receive Here, as its host keeps files in its inbox.
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| own_notice(app).is_some_and(|(text, _)| text.starts_with("Sent ")),
        |app| format!("{:?}", own_notice(app)),
    );
    assert_eq!(
        own_notice(&app),
        Some((
            "Sent 2 files to box. Receive Here moves what waits in its Taildrop inbox into the \
             pane's folder."
                .to_owned(),
            Some("Receive Here".to_owned())
        ))
    );
    assert_eq!(
        std::fs::read_to_string(session.folder.join("calls")).unwrap(),
        "file cp --name=a.txt - 100.64.0.2:\nfile cp --name=b c.txt - 100.64.0.2:\n"
    );
    assert_eq!(
        std::fs::read(session.folder.join("got-1")).unwrap(),
        b"hello\n"
    );
    assert_eq!(std::fs::read(session.folder.join("got-2")).unwrap(), b"bye");
    // Receive Here types the line at the host's empty prompt, and its
    // notice goes.
    let card = super::notices::card_texts(&app, window);
    assert!(card.iter().any(|text| text == "Taildrop"), "{card:?}");
    click_action(&mut fake, &mut app, window);
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "box$ tailscale file get --conflict=rename .")
    });
    assert_eq!(own_notice(&app), None);
    // Run: what comes next starts a row of its own.
    let pane = app.focused(window).unwrap();
    app.workspace.pane(pane).unwrap().send_text("x");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| {
            screen(app, window)
                .iter()
                .any(|line| line.trim_end() == "x")
        },
        |app| format!("{:?}", screen(app, window)),
    );
    // One file is told by its name; a Mac's of no Receive Here, as it
    // takes the files itself.
    let mut mac = tailnet_of_box(true);
    mac.hosts[0].os = Some("macOS".to_owned());
    app.tailnet = lokyr_kernel::tailnet::Cache::with_reader(move || mac.clone());
    run_until(&mut fake, &mut app, |_, app| {
        app.tailnet.hosts().state != lokyr_kernel::plugins::host::TailnetState::Unknown
    });
    drop_files(&mut fake, &mut app, window, &files[..1], at);
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| own_notice(app).is_some_and(|(text, _)| text.starts_with("Sent ")),
        |app| format!("{:?}", own_notice(app)),
    );
    assert_eq!(
        own_notice(&app),
        Some(("Sent a.txt to box.".to_owned(), None))
    );
    // Paste Paths pastes them as any drop: the terminal echoes them, as ssh
    // waits for its host.
    drop_files(&mut fake, &mut app, window, &files, at);
    choose(&mut fake, &mut app, window, "drop:paste");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| screen(app, window).concat().contains("c.txt'"),
        |app| format!("{:?}", screen(app, window)),
    );
    assert_eq!(
        std::fs::read_to_string(session.folder.join("calls"))
            .unwrap()
            .lines()
            .count(),
        3
    );
    std::fs::write(session.over(), "").unwrap();
}

#[test]
fn a_send_tells_how_far_it_went_and_stops_or_fails_of_its_reason() {
    // A command line that takes its input slowly: the notice tells its
    // hundredths of a Stop, which stops it.
    let slow = r#"echo "$*" >> calls; sleep 30 & wait; cat > /dev/null"#;
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-stop", true, tailnet_of_box(true), slow);
    let at = Point { x: 10.0, y: 10.0 };
    drop_files(&mut fake, &mut app, window, &files, at);
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until(&mut fake, &mut app, |_, _| told_a_call(&session));
    let (told, action) = own_notice(&app).expect("a notice");
    assert!(told.starts_with("Sending 2 files to box… "), "{told}");
    assert!(told.ends_with(" %"), "{told}");
    assert_eq!(action.as_deref(), Some("Stop"));
    let stays = matches!(
        app.diagnostics.shown(),
        Some(lokyr_kernel::diagnostics::Notice::Own(own)) if own.stays
    );
    assert!(stays, "a notice that stays while the send runs");
    let pace = app.taildrop.timer.is_some();
    assert!(pace, "a pace while it runs");
    click_action(&mut fake, &mut app, window);
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| own_notice(app).is_some_and(|(text, _)| text.starts_with("Stopped")),
        |app| format!("{:?}", own_notice(app)),
    );
    assert_eq!(
        own_notice(&app),
        Some(("Stopped sending 2 files to box.".to_owned(), None))
    );
    assert_eq!(
        std::fs::read_to_string(session.folder.join("calls")).unwrap(),
        "file cp --name=a.txt - 100.64.0.2:\n"
    );
    // No pace once none runs.
    run_until(&mut fake, &mut app, |_, app| app.taildrop.timer.is_none());
    // Quitting stops a send under way, as its command would take the end
    // of its input for its file's.
    let _ = std::fs::remove_file(session.folder.join("calls"));
    drop_files(&mut fake, &mut app, window, &files, at);
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until(&mut fake, &mut app, |_, _| told_a_call(&session));
    // Its notice closed: no other comes as it goes on, the first file's
    // bytes in the command's input, which keeps them.
    let key = match app.diagnostics.shown() {
        Some(lokyr_kernel::diagnostics::Notice::Own(own)) if own.stays => own.key.clone(),
        shown => panic!("{shown:?}"),
    };
    assert!(app.diagnostics.forget_own(&key));
    let sending = app.taildrop.sends.last().unwrap().sending.clone();
    let start = Instant::now();
    while sending.sent().bytes == 0 {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            sending.sent()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    fake.fire_timers(&mut app, Instant::now() + Duration::from_secs(5));
    assert!(app.diagnostics.own(&key).is_none());
    app.quit(&mut fake);
    let start = Instant::now();
    while sending.sent().end.is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            sending.sent()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        sending.sent().end,
        Some(lokyr_kernel::tailnet::taildrop::End::Stopped)
    );
    std::fs::write(session.over(), "").unwrap();
    // A command line that fails tells its last line.
    let failing = r#"cat > /dev/null; echo "can't send to 100.64.0.2: no such peer" >&2; exit 1"#;
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-fail", true, tailnet_of_box(true), failing);
    drop_files(&mut fake, &mut app, window, &files[1..], at);
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| own_notice(app).is_some_and(|(text, _)| text.starts_with("Couldn't")),
        |app| format!("{:?}", own_notice(app)),
    );
    assert_eq!(
        own_notice(&app),
        Some((
            "Couldn't send b c.txt to box: can't send to 100.64.0.2: no such peer".to_owned(),
            None
        ))
    );
    std::fs::write(session.over(), "").unwrap();
}

#[test]
fn a_tick_of_no_change_draws_nothing_and_a_stop_clicked_once_the_send_ended_does_nothing() {
    // A command line that takes its input once `go` is there: the file's
    // bytes wait in its input, the send's hundredths still.
    let waits = r#"echo "$*" >> calls; while [ ! -e go ]; do sleep 0.02; done; cat > got"#;
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-ticks", true, tailnet_of_box(true), waits);
    drop_files(
        &mut fake,
        &mut app,
        window,
        &files[..1],
        Point { x: 10.0, y: 10.0 },
    );
    choose(&mut fake, &mut app, window, "drop:taildrop");
    let sending = app.taildrop.sends.last().unwrap().sending.clone();
    let start = Instant::now();
    while sending.sent().bytes < 6 {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            sending.sent()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let tick = |fake: &mut Fake, app: &mut App| {
        let timer = app.taildrop.timer.expect("a pace while it runs");
        fake.send_app(app, AppEvent::Timer(timer));
    };
    // Its hundredths told, then a tick of the same: no window draws.
    tick(&mut fake, &mut app);
    let stop = action_key(&mut fake, &mut app, window);
    assert_eq!(
        own_notice(&app).and_then(|(_, action)| action).as_deref(),
        Some("Stop")
    );
    tick(&mut fake, &mut app);
    assert!(!fake.window(window).unwrap().frame_requested);
    // The send ends: its tick tells Receive Here, which draws.
    std::fs::write(session.folder.join("go"), "").unwrap();
    while sending.sent().end.is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            sending.sent()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    tick(&mut fake, &mut app);
    assert!(fake.window(window).unwrap().frame_requested);
    assert_eq!(
        own_notice(&app).and_then(|(_, action)| action).as_deref(),
        Some("Receive Here")
    );
    // A click on Stop, as the card showed it before it drew Receive Here,
    // does nothing: the notice stays, nothing typed.
    click_key(&mut fake, &mut app, stop);
    assert_eq!(
        own_notice(&app).and_then(|(_, action)| action).as_deref(),
        Some("Receive Here")
    );
    // Receive Here's own button types its line.
    click_action(&mut fake, &mut app, window);
    assert_eq!(own_notice(&app), None);
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "box$ tailscale file get --conflict=rename .")
    });
    assert_eq!(
        std::fs::read(session.folder.join("got")).unwrap(),
        b"hello\n"
    );
    std::fs::write(session.over(), "").unwrap();
}

#[test]
fn the_last_window_s_close_that_quits_stops_a_send_under_way() {
    // A command line that takes its input slowly and tells that it ended
    // it, as it would take the end of its input for its file's.
    let slow = r#"echo "$*" >> calls; sleep 30 & wait; cat > /dev/null; echo whole >> ended"#;
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-close", true, tailnet_of_box(true), slow);
    app.config.app.quit_after_last_window_closed = true;
    drop_files(
        &mut fake,
        &mut app,
        window,
        &files,
        Point { x: 10.0, y: 10.0 },
    );
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until(&mut fake, &mut app, |_, _| told_a_call(&session));
    let sending = app.taildrop.sends.last().unwrap().sending.clone();
    let start = Instant::now();
    while sending.sent().bytes == 0 {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            sending.sent()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    app.close(&mut fake, window);
    assert!(fake.has_quit());
    let start = Instant::now();
    while sending.sent().end.is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(20),
            "{:?}",
            sending.sent()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(
        sending.sent().end,
        Some(lokyr_kernel::tailnet::taildrop::End::Stopped)
    );
    assert!(!session.folder.join("ended").exists());
    assert_eq!(
        std::fs::read_to_string(session.folder.join("calls")).unwrap(),
        "file cp --name=a.txt - 100.64.0.2:\n"
    );
    std::fs::write(session.over(), "").unwrap();
}

#[test]
fn a_drop_pastes_its_paths_where_taildrop_reaches_not() {
    // No host of the tailnet's: the paths pasted at once, no menu.
    let mut other = tailnet_of_box(true);
    other.hosts[0].name = "elsewhere".to_owned();
    other.hosts[0].dns_name = None;
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-none", true, other, KEEPS);
    let at = Point { x: 10.0, y: 10.0 };
    drop_files(&mut fake, &mut app, window, &files, at);
    assert!(fake.context_menus().is_empty());
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| screen(app, window).concat().contains("c.txt'"),
        |app| format!("{:?}", screen(app, window)),
    );
    std::fs::write(session.over(), "").unwrap();
    // Two devices that the pane's told name names, of one OS host name;
    // or ssh's destination and the told name of two devices, as of nested
    // sessions: no menu either.
    let mut twins = tailnet_of_box(true);
    let mut twin = twins.hosts[0].clone();
    twins.hosts[0].dns_name = Some("pi-a.tail1234.ts.net".to_owned());
    twin.dns_name = Some("pi-b.tail1234.ts.net".to_owned());
    twin.addresses = vec!["100.64.0.3".to_owned()];
    twins.hosts.push(twin);
    let mut nested = tailnet_of_box(true);
    let mut first = nested.hosts[0].clone();
    first.name = "jump".to_owned();
    first.dns_name = Some("build.tail1234.ts.net".to_owned());
    first.addresses = vec!["100.64.0.4".to_owned()];
    nested.hosts.push(first);
    for (test, tailnet) in [("taildrop-twins", twins), ("taildrop-nested", nested)] {
        let (session, mut fake, mut app, window, files) = tailnet_pane(test, true, tailnet, KEEPS);
        drop_files(&mut fake, &mut app, window, &files[..1], at);
        assert!(fake.context_menus().is_empty(), "{test}");
        run_until_or(
            &mut fake,
            &mut app,
            |_, app| screen(app, window).concat().contains("a.txt"),
            |app| format!("{:?}", screen(app, window)),
        );
        std::fs::write(session.over(), "").unwrap();
    }
    // A read-only pane, which a send's Receive Here would type into: no
    // menu, and its paths pasted not.
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-read-only", true, tailnet_of_box(true), KEEPS);
    let pane = app.focused(window).unwrap();
    assert!(app.workspace.set_read_only(pane, true));
    drop_files(&mut fake, &mut app, window, &files[..1], at);
    assert!(fake.context_menus().is_empty());
    frames_until_drawn(&mut fake, &mut app, window);
    assert!(!screen(&app, window).concat().contains("a.txt"));
    std::fs::write(session.over(), "").unwrap();
    // A device of another OS host name, which its MagicDNS name's label
    // names: the menu names it so.
    let mut renamed = tailnet_of_box(true);
    renamed.hosts[0].name = "raspberrypi".to_owned();
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-label", true, renamed, KEEPS);
    drop_files(&mut fake, &mut app, window, &files, at);
    let (_, _, menu) = fake.context_menus().last().cloned().expect("a menu");
    assert!(
        menu.items.iter().any(|item| matches!(item, lokyr_platform_core::MenuItem::Command { title, .. } if title == "Send with Taildrop to box")),
        "{:?}",
        menu.items
    );
    choose(&mut fake, &mut app, window, "drop:paste");
    std::fs::write(session.over(), "").unwrap();
    // An offline host, or a folder among the files: the item dimmed.
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-offline", true, tailnet_of_box(false), KEEPS);
    drop_files(&mut fake, &mut app, window, &files, at);
    let (_, _, menu) = fake.context_menus().last().cloned().expect("a menu");
    assert_eq!(menu.dimmed, ["drop:taildrop"]);
    choose(&mut fake, &mut app, window, "drop:paste");
    std::fs::write(session.over(), "").unwrap();
    let (session, mut fake, mut app, window, mut files) =
        tailnet_pane("taildrop-folder", true, tailnet_of_box(true), KEEPS);
    files.push(session.folder.join("files"));
    drop_files(&mut fake, &mut app, window, &files, at);
    let (_, _, menu) = fake.context_menus().last().cloned().expect("a menu");
    assert_eq!(menu.dimmed, ["drop:taildrop"]);
    choose(&mut fake, &mut app, window, "drop:paste");
    std::fs::write(session.over(), "").unwrap();
}

#[test]
fn a_drop_waits_for_the_tailnet_s_first_look_a_second_at_most() {
    use std::sync::{Arc, Mutex, mpsc};
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-wait", true, tailnet_of_box(true), KEEPS);
    // A first look that ends as the test lets it.
    let gated = |gate: mpsc::Receiver<()>| {
        let gate = Arc::new(Mutex::new(gate));
        lokyr_kernel::tailnet::Cache::with_reader(move || {
            let _ = gate.lock().unwrap().recv();
            tailnet_of_box(true)
        })
    };
    let (open, gate) = mpsc::channel();
    app.tailnet = gated(gate);
    let at = Point { x: 10.0, y: 10.0 };
    drop_files(&mut fake, &mut app, window, &files, at);
    assert!(fake.context_menus().is_empty());
    // A look again finds none yet: it waits on.
    let (_, first) = fake
        .timers()
        .find(|&(timer, _)| app.taildrop.is_timer(timer))
        .expect("a look again");
    fake.fire_timers(&mut app, first);
    assert!(fake.context_menus().is_empty());
    assert!(fake.timers().any(|(timer, _)| app.taildrop.is_timer(timer)));
    open.send(()).unwrap();
    let start = Instant::now();
    while app.tailnet.hosts().state == lokyr_kernel::plugins::host::TailnetState::Unknown {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(5));
    }
    fake.fire_timers(&mut app, Instant::now() + Duration::from_secs(5));
    assert_eq!(fake.context_menus().len(), 1);
    choose(&mut fake, &mut app, window, "drop:paste");
    // A look that never ends: the paths pasted past a second's looks.
    let (open, gate) = mpsc::channel();
    app.tailnet = gated(gate);
    drop_files(&mut fake, &mut app, window, &files[..1], at);
    fake.fire_timers(&mut app, Instant::now() + Duration::from_secs(5));
    assert_eq!(fake.context_menus().len(), 1);
    assert!(!fake.timers().any(|(timer, _)| app.taildrop.is_timer(timer)));
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, window)
            .iter()
            .filter(|line| line.contains("a.txt"))
            .count()
            >= 1
    });
    drop(open);
    std::fs::write(session.over(), "").unwrap();
}

#[test]
fn receive_here_types_nothing_where_no_ssh_reaches_the_host() {
    // A local program, of no ssh, that tells a host of the tailnet and an
    // empty prompt's marks, as any output may: the files go to the host
    // that its menu names, and Receive Here types nothing into it.
    let folder = real_directory("taildrop-no-ssh");
    let cli = tailscale_at(&folder, KEEPS);
    let file = folder.join("a.txt");
    std::fs::write(&file, "hello\n").unwrap();
    let (mut fake, mut app, window, _) = pasting(
        "taildrop-no-ssh",
        "",
        shell(
            r#"echo ready; exec perl -e '$|=1; print "\e]7;file://box/home/me\a\e]133;A\abox\$ \e]133;B\a"; my $line = <STDIN>; print "got $line"; sleep 30'"#,
        ),
    );
    app.tailnet = lokyr_kernel::tailnet::Cache::with_reader(move || tailnet_of_box(true));
    app.taildrop.cli = Some(cli);
    let pane = app.focused(window).unwrap();
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| {
            let pane = app.workspace.pane(pane).unwrap();
            pane.remote().and_then(|remote| remote.told).as_deref() == Some("box")
                && pane.remote_edited_command_line().as_deref() == Some("")
                && app.tailnet.hosts().state != lokyr_kernel::plugins::host::TailnetState::Unknown
        },
        |app| {
            let pane = app.workspace.pane(pane).unwrap();
            format!(
                "remote {:?}, line {:?}, screen {:?}",
                pane.remote(),
                pane.remote_edited_command_line(),
                screen(app, window)
            )
        },
    );
    drop_files(
        &mut fake,
        &mut app,
        window,
        std::slice::from_ref(&file),
        Point { x: 10.0, y: 10.0 },
    );
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until(&mut fake, &mut app, |_, app| {
        own_notice(app).is_some_and(|(_, action)| action.as_deref() == Some("Receive Here"))
    });
    assert_eq!(std::fs::read(folder.join("got-1")).unwrap(), b"hello\n");
    click_action(&mut fake, &mut app, window);
    let (told, _) = own_notice(&app).expect("a notice of why");
    assert!(told.starts_with("Receive Here types"), "{told}");
    // The program's first line read is the one typed here, empty.
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "got"));
    assert!(
        !shows(&app, window, "tailscale file get"),
        "{:?}",
        screen(&app, window)
    );
}

#[test]
fn receive_here_runs_at_the_host_s_empty_prompt_alone() {
    // A host's shell of no marks: told how it runs, the line not typed.
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-unmarked", false, tailnet_of_box(true), KEEPS);
    drop_files(
        &mut fake,
        &mut app,
        window,
        &files[..1],
        Point { x: 10.0, y: 10.0 },
    );
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until(&mut fake, &mut app, |_, app| {
        own_notice(app).is_some_and(|(_, action)| action.as_deref() == Some("Receive Here"))
    });
    click_action(&mut fake, &mut app, window);
    let (told, _) = own_notice(&app).expect("a notice of why");
    assert!(
        told.starts_with(
            "Receive Here types `tailscale file get --conflict=rename .` at the pane's prompt"
        ),
        "{told}"
    );
    assert!(!shows(&app, window, "tailscale file get"));
    std::fs::write(session.over(), "").unwrap();
    // Text at the host's prompt, or the pane on another host now: told,
    // the line not typed.
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-typed", true, tailnet_of_box(true), KEEPS);
    drop_files(
        &mut fake,
        &mut app,
        window,
        &files[..1],
        Point { x: 10.0, y: 10.0 },
    );
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until(&mut fake, &mut app, |_, app| {
        own_notice(app).is_some_and(|(_, action)| action.as_deref() == Some("Receive Here"))
    });
    let own = match app.diagnostics.shown() {
        Some(lokyr_kernel::diagnostics::Notice::Own(own)) => own.clone(),
        _ => unreachable!(),
    };
    let refused =
        |app: &App| own_notice(app).is_some_and(|(text, _)| text.starts_with("Receive Here types"));
    // The pane's names find another device now, as of a jump host that
    // the pane went back to, or none.
    for (address, dns) in [
        ("100.64.0.9", Some("box.tail1234.ts.net")),
        ("100.64.0.2", None),
    ] {
        let mut moved = tailnet_of_box(true);
        moved.hosts[0].addresses = vec![address.to_owned()];
        moved.hosts[0].dns_name = dns.map(str::to_owned);
        moved.hosts[0].name = "elsewhere".to_owned();
        let kept = std::mem::replace(
            &mut app.tailnet,
            lokyr_kernel::tailnet::Cache::with_reader(move || moved.clone()),
        );
        looked(&app);
        app.notice_action(&mut fake, &own.actions[0].id);
        assert!(refused(&app), "{address}: {:?}", own_notice(&app));
        app.diagnostics.forget_own(&format!("{}-receive", own.key));
        app.tailnet = kept;
    }
    let pane = app.focused(window).unwrap();
    // A read-only pane, which takes no input: told, the line not typed.
    assert!(app.workspace.set_read_only(pane, true));
    app.notice_action(&mut fake, &own.actions[0].id);
    assert!(refused(&app), "{:?}", own_notice(&app));
    assert!(
        own_notice(&app).is_some_and(|(text, _)| text.contains("isn't read-only")),
        "{:?}",
        own_notice(&app)
    );
    app.diagnostics.forget_own(&format!("{}-receive", own.key));
    assert!(app.workspace.set_read_only(pane, false));
    frames_until_drawn(&mut fake, &mut app, window);
    assert!(!shows(&app, window, "tailscale file get"));
    app.workspace.pane(pane).unwrap().send_text("ls");
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(pane)
            .unwrap()
            .remote_edited_command_line()
            .as_deref()
            == Some("ls")
    });
    app.notice_action(&mut fake, &own.actions[0].id);
    assert!(refused(&app), "{:?}", own_notice(&app));
    assert!(!shows(&app, window, "tailscale file get"));
    std::fs::write(session.over(), "").unwrap();
    // A pane gone: told how to receive the files.
    let (session, mut fake, mut app, window, files) =
        tailnet_pane("taildrop-gone", true, tailnet_of_box(true), KEEPS);
    drop_files(
        &mut fake,
        &mut app,
        window,
        &files[..1],
        Point { x: 10.0, y: 10.0 },
    );
    choose(&mut fake, &mut app, window, "drop:taildrop");
    run_until(&mut fake, &mut app, |_, app| {
        own_notice(app).is_some_and(|(_, action)| action.as_deref() == Some("Receive Here"))
    });
    let own = match app.diagnostics.shown() {
        Some(lokyr_kernel::diagnostics::Notice::Own(own)) => own.clone(),
        _ => unreachable!(),
    };
    for send in &mut app.taildrop.sends {
        send.pane = lokyr_kernel::workspace::PaneId::of(u64::MAX);
    }
    app.notice_action(&mut fake, &own.actions[0].id);
    assert_eq!(
        own_notice(&app).map(|(text, _)| text),
        Some(
            "The pane is closed. To receive the files, run \
             `tailscale file get --conflict=rename .` on the host."
                .to_owned()
        )
    );
    std::fs::write(session.over(), "").unwrap();
}

#[test]
fn a_host_that_lacks_the_entry_is_told_in_a_notice_whose_install_opens_on_its_session() {
    use lokyr_kernel::ssh::{HOSTS_FILE, tell};
    const KEY: &str = "me@build:2222";
    let session = Session::new("ssh-told", true);
    let (mut fake, mut app, window, told, _) = told_app(&session, &session.twice());
    let hosts = told.parent().unwrap().join(HOSTS_FILE);
    let pane = app.focused(window).unwrap();
    let (lokyr, asked) = session.lokyr();
    app.lokyr = Some(lokyr);
    app.popup_shell = Some(session.login_shell());
    // The shells' `ssh` keeps the host by the session's terminal, as it
    // asks its TERM, before ssh starts.
    let device = device_of(&app, pane);
    let kept = told.join(device.to_string());
    tell(&told, device, "build", KEY).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    // As the app finds the session in the pane: the notice of the host,
    // of its TERM and of its two buttons, and what was kept goes.
    assert_eq!(own_title(&app).as_deref(), Some("build"));
    assert_eq!(
        own_notice(&app),
        Some((LACKING.to_owned(), Some(LACKING_ACTIONS[0].to_owned())))
    );
    assert_eq!(own_actions(&app), LACKING_ACTIONS);
    assert!(!kept.exists());
    // The file of the hosts keeps it as told, as its notice shows.
    assert_eq!(
        std::fs::read_to_string(&hosts).unwrap(),
        format!("told {KEY}\n")
    );
    let install = action_key(&mut fake, &mut app, window);
    // The session ends before the click: the install tells it, and opens
    // nothing.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "back") && ssh_in(app, pane).is_none()
    });
    click_key(&mut fake, &mut app, install);
    assert_eq!(
        own_notice(&app),
        Some((
            "The session to build has ended. To install Lokyr's integration there, choose Shell › \
             Install Lokyr Integration on Host… in a session to it."
                .to_owned(),
            None
        ))
    );
    assert!(floating_over(&app, pane).is_empty());
    // A second session told, of the host forgotten, its line taken out of
    // the file of the hosts: its notice, while another tab shows and has
    // the keyboard.
    std::fs::remove_file(session.over()).unwrap();
    std::fs::remove_file(&hosts).unwrap();
    tell(&told, device, "build", KEY).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    assert_eq!(own_actions(&app), LACKING_ACTIONS);
    let tab = app.workspace.tab_of(pane).unwrap();
    fake.send_app(&mut app, AppEvent::Command("tabs.new".to_owned()));
    run_until(&mut fake, &mut app, |_, app| {
        app.focused(window).is_some_and(|focused| focused != pane)
    });
    let install = action_key(&mut fake, &mut app, window);
    click_key(&mut fake, &mut app, install);
    // Install on Host brings the session's tab forward and opens the
    // install over it, of the session's arguments, as the menus' item
    // does; its notice goes.
    let shown = app.windows[&window].window;
    assert_eq!(app.workspace.window(shown).unwrap().active_tab(), tab);
    let [popup] = floating_over(&app, pane)[..] else {
        panic!("one popup: {:?}", floating_over(&app, pane));
    };
    assert_eq!(app.focused(window), Some(popup));
    assert_eq!(own_notice(&app), None);
    run_until(&mut fake, &mut app, |_, _| asked.exists());
    let asked = std::fs::read_to_string(&asked).unwrap();
    let asked: Vec<&str> = asked.lines().collect();
    assert_eq!(asked[1..3], ["+ssh-install", "--ask"]);
    assert_eq!(
        asked[asked.len() - 6..],
        ["--", "-F", "config", "-p", "2222", "build"]
    );
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "again") || floating_over(app, pane).is_empty()
    });
}

#[test]
fn no_output_tells_a_host_but_what_its_session_s_terminal_kept_of_it() {
    use lokyr_kernel::ssh::{HOSTS_FILE, tell};
    let session = Session::new("ssh-told-not", true);
    let (mut fake, mut app, window, told, _) = told_app(&session, &session.thrice());
    let hosts = told.parent().unwrap().join(HOSTS_FILE);
    let pane = app.focused(window).unwrap();
    let device = device_of(&app, pane);
    // Another host kept by the session's terminal, and the session's host
    // by another terminal; the shell prints the words of the terminal's
    // own of a host, and a notification of a program, before ssh starts.
    tell(&told, device, "web", "me@web:22").unwrap();
    tell(&told, device + 1, "build", "me@build:22").unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    frames_until_drawn(&mut fake, &mut app, window);
    // No notice of the app's own: what the session's terminal kept of
    // another host goes, and the other terminal's stays.
    assert_eq!(own_notice(&app), None);
    assert!(!told.join(device.to_string()).exists());
    assert!(told.join((device + 1).to_string()).exists());
    assert!(!hosts.exists());
    // A session of the same host again, of nothing kept: nothing.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "back") && ssh_in(app, pane).is_none()
    });
    std::fs::remove_file(session.over()).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(own_notice(&app), None);
    // Kept again of a host that the file of the hosts keeps as told, as
    // of two sessions that started together, the other's notice shown
    // first: nothing, and the file as it is.
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "again") && ssh_in(app, pane).is_none()
    });
    std::fs::remove_file(session.over()).unwrap();
    std::fs::write(&hosts, "told me@build:22\n").unwrap();
    tell(&told, device, "build", "me@build:22").unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
    frames_until_drawn(&mut fake, &mut app, window);
    assert_eq!(own_notice(&app), None);
    assert!(!told.join(device.to_string()).exists());
    assert_eq!(
        std::fs::read_to_string(&hosts).unwrap(),
        "told me@build:22\n"
    );
    std::fs::write(session.over(), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "thrice"));
}

#[test]
fn ignore_this_host_adds_it_to_the_config_s_hosts_left_out_once() {
    use lokyr_kernel::ssh::{HOSTS_FILE, tell};
    let session = Session::new("ssh-told-ignore", true);
    let (mut fake, mut app, window, told, file) = told_app(&session, &session.twice());
    let hosts = told.parent().unwrap().join(HOSTS_FILE);
    let pane = app.focused(window).unwrap();
    let device = device_of(&app, pane);
    let ignored = "Sessions to build keep TERM=xterm-256color, and no notice tells about it \
                   again. The ssh-hosts-ignored setting names it.";
    // Twice, as a host told again, forgotten by the file of the hosts:
    // the second time finds it there.
    for (round, end) in [(0, "back"), (1, "again")] {
        let _ = std::fs::remove_file(&hosts);
        tell(&told, device, "build", "me@build:22").unwrap();
        app.workspace.pane(pane).unwrap().send_text("\n");
        run_until(&mut fake, &mut app, |_, app| ssh_in(app, pane).is_some());
        assert_eq!(own_actions(&app), LACKING_ACTIONS, "{round}");
        let ignore = nth_action_key(&mut fake, &mut app, window, 1);
        click_key(&mut fake, &mut app, ignore);
        // The config's hosts left out name it after the others, written
        // as the settings write a key, and applied at once; a notice tells
        // it.
        let config = std::fs::read_to_string(&file).unwrap();
        assert!(
            config.contains("ssh-hosts-ignored = [\"*.example.com\", \"build\"]"),
            "{round}: {config}"
        );
        assert_eq!(
            app.config.terminal.ssh_hosts_ignored,
            ["*.example.com", "build"],
            "{round}"
        );
        assert_eq!(
            own_notice(&app),
            Some((ignored.to_owned(), None)),
            "{round}"
        );
        std::fs::write(session.over(), "").unwrap();
        run_until(&mut fake, &mut app, |_, app| {
            shows(app, window, end) && ssh_in(app, pane).is_none()
        });
        let _ = std::fs::remove_file(session.over());
    }
}
