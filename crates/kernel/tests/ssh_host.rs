//! The terminal's entry and the shells' integration installed over a real
//! ssh, and removed, on a host of the test's own: an `sshd` that `ssh` starts as its
//! proxy command, of no port, its keys, its files and its sessions' home in
//! a folder of the test's, each of its connections counted. On Linux
//! alone, where the host's session runs nothing of the developer's own,
//! and where an `sshd` is found.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use lokyr_kernel::config::TerminalConfig;
use lokyr_kernel::ssh::{
    self, ENTRY_ALONE, Ended, INTEGRATION, Install, Kept, Removal, Removed, Shell, Sourcing,
};

/// The terminal's own `TERM`.
const OWN: &str = "xterm-lokyr";

/// The places where an `sshd` is.
const SSHD: [&str; 3] = ["/usr/sbin/sshd", "/usr/local/sbin/sshd", "/usr/bin/sshd"];

/// The programs that write the shells' files on a host.
const WRITERS: [&str; 4] = ["cat", "mkdir", "mv", "rm"];

/// What `command` wrote to its output, of a command that ran and
/// succeeded.
fn output(command: &mut Command) -> Option<String> {
    let output = command.stdin(Stdio::null()).output().ok()?;
    output
        .status
        .success()
        .then(|| String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// A host of the test's, in a folder of its own, which goes with it.
struct Host {
    folder: PathBuf,
    sshd: PathBuf,
    user: String,
}

impl Host {
    /// A host for `test`, which takes the terminal's entry, or none where
    /// this machine runs no such host, which it tells: its ssh config names
    /// it `host`, `commanded` the same of a session that runs a command of
    /// the config's and forwards a port that it may not take, and `down`
    /// one that no connection reaches.
    fn of(test: &str) -> Option<Self> {
        if !cfg!(target_os = "linux") {
            eprintln!("a host of the test's on Linux alone");
            return None;
        }
        let Some(sshd) = SSHD.iter().map(PathBuf::from).find(|path| path.is_file()) else {
            eprintln!("no sshd here");
            return None;
        };
        let (Some(user), Some(uid)) = (
            output(Command::new("id").arg("-un")),
            output(Command::new("id").arg("-u")),
        ) else {
            eprintln!("no id here");
            return None;
        };
        if output(Command::new("tic").arg("-V")).is_none() {
            eprintln!("no tic here");
            return None;
        }
        let Some(infocmp) = output(Command::new("sh").args(["-c", "command -v infocmp"])) else {
            eprintln!("no infocmp here");
            return None;
        };
        let folder =
            std::env::temp_dir().join(format!("lokyr-ssh-host-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        let host = Self { folder, sshd, user };
        for key in ["host_key", "id"] {
            let made = output(
                Command::new("ssh-keygen")
                    .args(["-q", "-t", "ed25519", "-N", "", "-f"])
                    .arg(host.folder.join(key)),
            );
            if made.is_none() {
                eprintln!("no ssh-keygen here");
                return None;
            }
        }
        std::fs::copy(
            host.folder.join("id.pub"),
            host.folder.join("authorized_keys"),
        )
        .unwrap();
        // The folder that root's sshd asks for, which a container lacks.
        if uid == "0" {
            let _ = std::fs::create_dir_all("/run/sshd");
        }
        // The programs of a host of no `tic`: a shell, `infocmp`, and those
        // that write the shells' files.
        let programs = host.folder.join("programs");
        std::fs::create_dir(&programs).unwrap();
        std::fs::create_dir(host.home()).unwrap();
        std::os::unix::fs::symlink("/bin/sh", programs.join("sh")).unwrap();
        std::os::unix::fs::symlink(infocmp, programs.join("infocmp")).unwrap();
        for program in WRITERS {
            let Some(path) =
                output(Command::new("sh").args(["-c", &format!("command -v {program}")]))
            else {
                eprintln!("no {program} here");
                return None;
            };
            std::os::unix::fs::symlink(path, programs.join(program)).unwrap();
        }
        host.takes_entries(true);
        let folder = host.folder.display();
        // The host's server, each of its connections told in a file.
        let proxy = format!(
            "echo connection >> '{folder}/connections'\nexec '{sshd}' -i -e -f '{folder}/sshd_config'\n",
            sshd = host.sshd.display(),
        );
        std::fs::write(host.folder.join("proxy.sh"), proxy).unwrap();
        let config = format!(
            "Host *\n\
             \x20   User {user}\n\
             \x20   IdentityFile {folder}/id\n\
             \x20   IdentitiesOnly yes\n\
             \x20   UserKnownHostsFile {folder}/known_hosts\n\
             \x20   StrictHostKeyChecking no\n\
             \x20   BatchMode yes\n\
             \x20   LogLevel ERROR\n\
             Host host\n\
             \x20   ProxyCommand /bin/sh {folder}/proxy.sh\n\
             Host commanded\n\
             \x20   ProxyCommand /bin/sh {folder}/proxy.sh\n\
             \x20   RemoteCommand exit 7\n\
             \x20   LocalForward 127.0.0.1:1 127.0.0.1:1\n\
             \x20   ExitOnForwardFailure yes\n\
             Host down\n\
             \x20   ProxyCommand false\n",
            user = host.user,
        );
        std::fs::write(host.folder.join("ssh_config"), config).unwrap();
        if host.session("true").is_none() {
            eprintln!("this machine's sshd takes no session of the test's");
            return None;
        }
        Some(host)
    }

    /// Whether the host compiles a terminfo entry, from its next session
    /// on: its `tic` writes into [`Host::entries`], where its programs
    /// look first, or its sessions find a shell and `infocmp` alone, as on
    /// a host of no `tic`.
    fn takes_entries(&self, takes: bool) {
        let folder = self.folder.display();
        let path = if takes {
            String::new()
        } else {
            format!(" PATH={folder}/programs")
        };
        self.serves(&path);
    }

    /// The host's sessions, from the next on, find a `tic` that reads the
    /// entry and writes nothing, and ends of 0, as one that did not take
    /// its input whole; and a shell and `infocmp`.
    fn tic_writes_nothing(&self) {
        use std::os::unix::fs::PermissionsExt;
        let lying = self.folder.join("lying");
        if !lying.exists() {
            std::fs::create_dir(&lying).unwrap();
            for program in ["sh", "infocmp"].into_iter().chain(WRITERS) {
                let real = std::fs::read_link(self.folder.join("programs").join(program)).unwrap();
                std::os::unix::fs::symlink(real, lying.join(program)).unwrap();
            }
            let tic = lying.join("tic");
            std::fs::write(&tic, "#!/bin/sh\ncat >/dev/null\nexit 0\n").unwrap();
            std::fs::set_permissions(&tic, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        self.serves(&format!(" PATH={}", lying.display()));
    }

    /// The host's server's config, of the variables that its sessions
    /// get past the entries' folder, `path`.
    fn serves(&self, path: &str) {
        let folder = self.folder.display();
        let config = format!(
            "HostKey {folder}/host_key\n\
             AuthorizedKeysFile {folder}/authorized_keys\n\
             PidFile none\n\
             UsePAM no\n\
             StrictModes no\n\
             PasswordAuthentication no\n\
             KbdInteractiveAuthentication no\n\
             PermitRootLogin yes\n\
             SetEnv TERMINFO={terminfo} HOME={home}{path}\n\
             LogLevel ERROR\n",
            terminfo = self.entries().display(),
            home = self.home().display(),
        );
        std::fs::write(self.folder.join("sshd_config"), config).unwrap();
    }

    /// ssh's arguments of a session of the test's config's `host`.
    fn args(&self, host: &str) -> Vec<String> {
        vec![
            "-F".to_owned(),
            self.folder.join("ssh_config").display().to_string(),
            host.to_owned(),
        ]
    }

    /// What `command` writes on the host, of a command that succeeds there.
    fn session(&self, command: &str) -> Option<String> {
        output(Command::new("ssh").args(self.args("host")).arg(command))
    }

    /// The folder where the host keeps the entries that it takes.
    fn entries(&self) -> PathBuf {
        self.folder.join("terminfo")
    }

    /// The home of the host's sessions, as the server sets it.
    fn home(&self) -> PathBuf {
        self.folder.join("home")
    }

    /// The text of the file `name` of the host's home, empty of none.
    fn home_text(&self, name: &str) -> String {
        std::fs::read_to_string(self.home().join(name)).unwrap_or_default()
    }

    /// The file of the hosts that the test remembers.
    fn hosts(&self) -> PathBuf {
        self.folder.join("state").join(ssh::HOSTS_FILE)
    }

    /// The host's key in that file.
    fn key(&self) -> String {
        self.key_of("host")
    }

    /// The key of the host that the test's ssh config names `name`: its
    /// address, and the digest of the proxy command that reaches it.
    fn key_of(&self, name: &str) -> String {
        let key = ssh::target(Path::new(ssh::SSH), &self.args(name))
            .unwrap()
            .key();
        let address = format!("{}@{name}:22 ProxyCommand=#", self.user);
        assert!(key.starts_with(&address), "{key}");
        key
    }

    /// The `TERM` of a session of `args`, of the terminal's own `TERM`.
    fn term(&self, args: &[String]) -> String {
        self.told(args).0
    }

    /// The `TERM` of a session of `args`, of the terminal's own `TERM`,
    /// and the host to tell of.
    fn told(&self, args: &[String]) -> (String, Option<String>) {
        ssh::term(args, OWN, &TerminalConfig::default(), Some(&self.hosts()))
    }

    /// Installs the entry on the host of the session of `args`, which the
    /// test's file remembers by the key of ssh's config of them: how it
    /// ended of the entry.
    fn install(&self, args: &[String]) -> Install {
        self.installed(args).entry
    }

    /// Installs the integration on the host of the session of `args`: how
    /// it ended.
    fn installed(&self, args: &[String]) -> Ended {
        let ssh = Path::new(ssh::SSH);
        let key = ssh::target(ssh, args).unwrap().key();
        ssh::install(ssh, args, &key, Some(&self.hosts()))
    }

    /// Removes the integration from the host of the session of `args`, as
    /// [`Host::installed`] installs it: how it ended.
    fn removed(&self, args: &[String]) -> Removed {
        let ssh = Path::new(ssh::SSH);
        let key = ssh::target(ssh, args).unwrap().key();
        ssh::remove(ssh, args, &key, Some(&self.hosts()))
    }

    /// The connections that the host's server took so far.
    fn connections(&self) -> usize {
        std::fs::read_to_string(self.folder.join("connections"))
            .map_or(0, |told| told.lines().count())
    }

    /// What a session to the host of a terminal of `term` writes, as its
    /// shell takes `typed`: read until the shell tells that it ran it all,
    /// of the line `echo typed-$((6 * 7))`, which its echo does not show as
    /// it tells it, then the shell left.
    fn terminal_session(&self, term: &str, typed: &str) -> String {
        use std::io::{Read, Write};
        let mut child = Command::new("ssh")
            .arg("-tt")
            .args(self.args("host"))
            .env("TERM", term)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .unwrap();
        let mut input = child.stdin.take().unwrap();
        let mut reader = child.stdout.take().unwrap();
        let (sender, chunks) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                if sender.send(buffer[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        input
            .write_all(format!("{typed}\necho typed-$((6 * 7))\n").as_bytes())
            .unwrap();
        let mut text = String::new();
        while !text.contains("typed-42") {
            match chunks.recv_timeout(std::time::Duration::from_secs(20)) {
                Ok(chunk) => text.push_str(&String::from_utf8_lossy(&chunk)),
                Err(_) => panic!("the session never ran it all: {text:?}"),
            }
        }
        input.write_all(b"exit\n").unwrap();
        drop(input);
        child.wait().unwrap();
        text
    }

    /// The login shell of the host's sessions, by its name.
    fn login_shell(&self) -> String {
        let shell = self.session("echo \"$SHELL\"").unwrap_or_default();
        shell.rsplit('/').next().unwrap_or_default().to_owned()
    }

    /// Whether the host's programs know the terminal, by both its names.
    fn knows_the_terminal(&self) -> bool {
        ssh::OWN_TERMS.iter().all(|name| {
            self.session(&format!("infocmp {name}"))
                .is_some_and(|entry| entry.contains("xterm-lokyr|lokyr|"))
        })
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn a_host_gets_the_entry_of_an_install_alone_over_one_connection() {
    let Some(host) = Host::of("installs") else {
        return;
    };
    let args = host.args("host");
    // A session to a host that nothing is known of: the fallback, of no
    // connection, and nothing put there; the host is one to tell of, by the
    // key of ssh's config, until its notice shows, then remembered so.
    let before = host.connections();
    let told = (ssh::FALLBACK_TERM.to_owned(), Some(host.key()));
    assert_eq!(host.told(&args), told);
    assert!(ssh::hosts(&host.hosts()).is_empty());
    assert_eq!(host.told(&args), told);
    assert!(ssh::remember_told(&host.hosts(), &host.key()));
    assert_eq!(ssh::hosts(&host.hosts()), [(Kept::Told, host.key())]);
    assert_eq!(host.told(&args), (ssh::FALLBACK_TERM.to_owned(), None));
    assert_eq!(host.connections(), before);
    assert!(!host.entries().exists());
    // The install: one connection, the entry compiled there, the host
    // remembered of this build's integration.
    assert_eq!(host.install(&args), Install::Installed);
    assert_eq!(host.connections(), before + 1);
    assert!(host.entries().is_dir());
    assert!(host.knows_the_terminal());
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(INTEGRATION), host.key())]
    );
    // From then on a session is of the terminal's own `TERM`, which asks
    // the host nothing; nor does an install again, of a host that is up
    // to date.
    let before = host.connections();
    assert_eq!(host.term(&args), OWN);
    assert_eq!(host.install(&args), Install::UpToDate);
    assert_eq!(host.connections(), before);
    // A host of an older integration takes this build's, over one
    // connection, and is remembered of it, once.
    std::fs::remove_dir_all(host.entries()).unwrap();
    ssh::remember(&host.hosts(), &host.key(), Kept::Installed(INTEGRATION - 1)).unwrap();
    assert_eq!(host.term(&args), OWN);
    assert_eq!(host.install(&args), Install::Installed);
    assert_eq!(host.connections(), before + 1);
    assert!(host.knows_the_terminal());
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(INTEGRATION), host.key())]
    );
    // A host whose sessions run a command of the config's and forward a
    // port: the install runs its own command in its place and forwards
    // nothing, over one connection.
    std::fs::remove_dir_all(host.entries()).unwrap();
    let before = host.connections();
    assert_eq!(host.install(&host.args("commanded")), Install::Installed);
    assert_eq!(host.connections(), before + 1);
    assert!(host.knows_the_terminal());
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [
            (Kept::Installed(INTEGRATION), host.key()),
            (Kept::Installed(INTEGRATION), host.key_of("commanded"))
        ]
    );
}

#[test]
fn a_host_of_no_tic_fails_unless_it_holds_the_entry_already() {
    let Some(host) = Host::of("fails") else {
        return;
    };
    let args = host.args("host");
    // No `tic` and no entry: the install fails, the host remembered so,
    // and its sessions of a `TERM` that it knows.
    host.takes_entries(false);
    assert_eq!(host.install(&args), Install::Failed);
    assert!(!host.entries().exists());
    assert_eq!(ssh::hosts(&host.hosts()), [(Kept::Failed, host.key())]);
    assert_eq!(host.term(&args), ssh::FALLBACK_TERM);
    // It can take it now: an install on ask puts it there, and the host is
    // remembered anew.
    host.takes_entries(true);
    assert_eq!(host.term(&args), ssh::FALLBACK_TERM);
    assert_eq!(host.install(&args), Install::Installed);
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(INTEGRATION), host.key())]
    );
    // No `tic` again, of an entry that is there: kept as it is, which is
    // no failure.
    host.takes_entries(false);
    std::fs::remove_file(host.hosts()).unwrap();
    let end = host.installed(&args);
    assert_eq!(end.entry, Install::ThereAlready);
    assert_eq!(end.status(), 0);
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(INTEGRATION), host.key())]
    );
    assert_eq!(host.term(&args), OWN);
}

#[test]
fn a_connection_that_fails_and_a_host_that_does_not_resolve_are_not_remembered() {
    let Some(host) = Host::of("down") else {
        return;
    };
    // No connection: told so, of ssh's own status, and nothing remembered
    // of a host that may take the entry the next time.
    let end = host.installed(&host.args("down"));
    assert_eq!((end.entry, end.status()), (Install::NoConnection, 255));
    assert!(ssh::hosts(&host.hosts()).is_empty());
    // Its session goes of the fallback, the host one to tell of, and
    // nothing remembered of a session that may end before its notice shows.
    let down = ssh::target(Path::new(ssh::SSH), &host.args("down"))
        .unwrap()
        .key();
    assert_eq!(
        host.told(&host.args("down")),
        (ssh::FALLBACK_TERM.to_owned(), Some(down.clone()))
    );
    assert!(ssh::hosts(&host.hosts()).is_empty());
    // An option that ssh does not know: its config does not print, and the
    // session, which ssh refuses, goes of the fallback, of no host to tell
    // of nor to remember.
    let mut unknown = vec!["-o".to_owned(), "NoSuchOption=1".to_owned()];
    unknown.extend(host.args("host"));
    assert_eq!(host.told(&unknown), (ssh::FALLBACK_TERM.to_owned(), None));
    assert!(ssh::hosts(&host.hosts()).is_empty());
    assert!(!host.entries().exists());
    // A session of a command asks nothing, of ssh nor of the host.
    let before = host.connections();
    let mut command = host.args("host");
    command.push("true".to_owned());
    assert_eq!(host.term(&command), OWN);
    assert_eq!(host.connections(), before);
    assert!(!host.entries().exists());
}

#[test]
fn an_install_looks_that_the_host_holds_the_entry_whatever_tic_answers() {
    let Some(host) = Host::of("looks") else {
        return;
    };
    let args = host.args("host");
    // A `tic` that ends of 0 and writes nothing: no entry there, which the
    // install finds, a host that cannot take it, remembered so.
    host.tic_writes_nothing();
    assert_eq!(host.install(&args), Install::Failed);
    assert!(!host.entries().exists());
    assert_eq!(ssh::hosts(&host.hosts()), [(Kept::Failed, host.key())]);
    // Of the entry there already, the same `tic`: the host holds it.
    host.takes_entries(true);
    assert_eq!(host.install(&args), Install::Installed);
    host.tic_writes_nothing();
    std::fs::remove_file(host.hosts()).unwrap();
    assert_eq!(host.install(&args), Install::Installed);
    assert!(host.knows_the_terminal());
}

#[test]
fn an_install_is_a_session_of_its_own_whatever_the_session_s_options() {
    let Some(host) = Host::of("options") else {
        return;
    };
    // A session's options of no input, of no command, of the background
    // after the login, which ssh takes of no command alone, as `-o` gives
    // them, and its terminal and forwards:
    // each install puts the entry there, over one connection, of no
    // terminal.
    for options in [
        &["-o", "StdinNull=yes"][..],
        &["-o", "SessionType=none"],
        &[
            "-o",
            "SessionType=none",
            "-o",
            "ForkAfterAuthentication=yes",
        ],
        &["-tt", "-A"],
        &["-o", "RequestTTY=force", "-o", "ForwardAgent=yes"],
    ] {
        let _ = std::fs::remove_dir_all(host.entries());
        let _ = std::fs::remove_file(host.hosts());
        let mut args: Vec<String> = options.iter().map(|word| (*word).to_owned()).collect();
        args.extend(host.args("host"));
        let before = host.connections();
        assert_eq!(host.install(&args), Install::Installed, "{options:?}");
        assert_eq!(host.connections(), before + 1, "{options:?}");
        assert!(host.knows_the_terminal(), "{options:?}");
    }
}

#[test]
fn an_install_puts_the_shells_integration_on_the_host_which_its_sessions_load() {
    let Some(host) = Host::of("shells") else {
        return;
    };
    if host.login_shell() != "bash" {
        eprintln!("a host of bash's sessions alone");
        return;
    }
    let args = host.args("host");
    // One connection: the entry, the shells' files, and a line in bash's
    // `.bashrc` and in its login file, one of its own of a home of none;
    // zsh's of a machine that has it.
    let before = host.connections();
    let end = host.installed(&args);
    assert_eq!(host.connections(), before + 1);
    assert_eq!(end.entry, Install::Installed);
    let shells = end.shells.clone().unwrap();
    let home = host.home();
    assert_eq!(
        shells.folder,
        Some(
            home.join(".local/share/lokyr/shell-integration")
                .display()
                .to_string()
        )
    );
    assert!(shells.written);
    let bash: Vec<_> = shells
        .startups
        .iter()
        .filter(|startup| startup.shell == Shell::Bash)
        .map(|startup| (startup.file.clone().unwrap(), startup.sourcing))
        .collect();
    assert_eq!(
        bash,
        [
            (home.join(".bashrc").display().to_string(), Sourcing::Added),
            (
                home.join(".bash_profile").display().to_string(),
                Sourcing::Added
            ),
        ]
    );
    assert!(
        host.home_text(".bashrc")
            .ends_with("# lokyr-shell-integration\n")
    );
    assert_eq!(end.status(), 0);
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(INTEGRATION), host.key())]
    );
    // A session of a terminal: its shell marks each prompt and command,
    // and tells its folder of the host's name.
    let name = host.session("uname -n").unwrap();
    let text = host.terminal_session("xterm-256color", "cd /tmp\nfalse");
    for mark in [
        "\x1b]133;A".to_owned(),
        "\x1b]133;B".to_owned(),
        "\x1b]133;C".to_owned(),
        "\x1b]133;D;1".to_owned(),
        format!("\x1b]7;file://{name}/tmp\x07"),
    ] {
        assert!(text.contains(&mark), "{mark:?} in {text:?}");
    }
    // A remote command of a terminal, of a shell that is no interactive
    // one, though bash reads `.bashrc` for it: nothing of the integration.
    let command = Command::new("ssh")
        .arg("-tt")
        .args(&args)
        .arg("echo \"integration=${_lokyr_integration-none}\"")
        .env("TERM", "xterm-256color")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&command.stdout);
    assert!(text.contains("integration=none"), "{text:?}");
    assert!(!text.contains("\x1b]"), "{text:?}");
    // Of a terminal that tells no marks, none.
    let text = host.terminal_session("dumb", "cd /tmp\nfalse");
    assert!(
        !text.contains("\x1b]133;") && !text.contains("\x1b]7;"),
        "{text:?}"
    );
    // fish's file in its conf.d, of a host that has fish: an interactive
    // fish of a terminal marks its commands, and tells its folder of the
    // host's name, where bash's folder stays the home.
    if host
        .session("command -v fish")
        .is_some_and(|path| !path.is_empty())
    {
        let file = home.join(".config/fish/conf.d/lokyr.fish");
        assert!(
            shells.startups.contains(&ssh::Startup {
                shell: Shell::Fish,
                file: Some(file.display().to_string()),
                sourcing: Sourcing::Added,
            }),
            "{shells:?}"
        );
        let text = host.terminal_session(
            "xterm-256color",
            "fish\nfunctions -q __lokyr_prompt_start; and echo fish-(echo marks)\n\
             cd /tmp\nfalse\ntrue\nexit",
        );
        let fish = text.split("fish-marks").nth(1).unwrap_or_default();
        for mark in [
            "\x1b]133;A".to_owned(),
            "\x1b]133;D;1".to_owned(),
            format!("\x1b]7;file://{name}/tmp\x07"),
        ] {
            assert!(fish.contains(&mark), "{mark:?} in {text:?}");
        }
    } else {
        eprintln!("no fish on the host");
    }
    // Up to date: no connection. Of a host that the file forgot, the
    // install runs again, each line there already, none added, and fish's
    // file written anew.
    let before = host.connections();
    assert_eq!(host.installed(&args), Ended::UP_TO_DATE);
    assert_eq!(host.connections(), before);
    std::fs::remove_file(host.hosts()).unwrap();
    let again = host.installed(&args);
    assert_eq!(host.connections(), before + 1);
    assert!(
        again
            .shells
            .unwrap()
            .startups
            .iter()
            .all(|startup| startup.sourcing
                == if startup.shell == Shell::Fish {
                    Sourcing::Added
                } else {
                    Sourcing::Already
                })
    );
    // One line that loads it, past the first line of a file that the
    // install made, which tells it.
    let profile = host.home_text(".bash_profile");
    assert_eq!(
        profile
            .lines()
            .filter(|line| line.ends_with(" # lokyr-shell-integration"))
            .count(),
        1,
        "{profile:?}"
    );
}

#[test]
fn a_startup_file_that_the_host_cannot_write_leaves_it_to_install_again() {
    let Some(host) = Host::of("unwritable") else {
        return;
    };
    if host.login_shell() != "bash" {
        eprintln!("a host of bash's sessions alone");
        return;
    }
    let args = host.args("host");
    // A `.bashrc` that is a folder: told, the rest installed, the host
    // kept of the entry alone.
    std::fs::create_dir(host.home().join(".bashrc")).unwrap();
    let end = host.installed(&args);
    assert_eq!(end.entry, Install::Installed);
    let unwritable = end
        .shells
        .as_ref()
        .unwrap()
        .startups
        .iter()
        .find(|startup| startup.sourcing == Sourcing::Unwritable)
        .map(|startup| startup.file.clone());
    assert_eq!(
        unwritable,
        Some(Some(host.home().join(".bashrc").display().to_string()))
    );
    assert_eq!(end.status(), 1);
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(ENTRY_ALONE), host.key())]
    );
    assert!(
        host.home_text(".bash_profile")
            .contains("# lokyr-shell-integration")
    );
    // The next install connects again, and once the file can be written,
    // the host takes it whole.
    std::fs::remove_dir(host.home().join(".bashrc")).unwrap();
    let before = host.connections();
    let end = host.installed(&args);
    assert_eq!(host.connections(), before + 1);
    assert_eq!(end.status(), 0);
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(INTEGRATION), host.key())]
    );
}

#[test]
fn a_removal_takes_the_integration_away_over_one_connection() {
    let Some(host) = Host::of("remove") else {
        return;
    };
    if host.login_shell() != "bash" {
        eprintln!("a host of bash's sessions alone");
        return;
    }
    let args = host.args("host");
    let home = host.home();
    std::fs::write(home.join(".bashrc"), "alias ll='ls -l'\n").unwrap();
    assert_eq!(host.installed(&args).status(), 0);
    assert!(host.knows_the_terminal());
    // One connection, whatever the file keeps of the host: nothing of
    // Lokyr's left on it, the user's own lines as they were.
    let before = host.connections();
    let end = host.removed(&args);
    assert_eq!(host.connections(), before + 1);
    let Removed::Ran(taken) = &end else {
        panic!("{end:?}");
    };
    assert_eq!(
        (taken.entry, taken.files),
        (Removal::Removed, Removal::Removed)
    );
    assert!(taken.whole() && !taken.nothing(), "{taken:?}");
    assert_eq!(end.status(), 0);
    assert!(!host.knows_the_terminal());
    assert_eq!(host.home_text(".bashrc"), "alias ll='ls -l'\n");
    for gone in [
        ".bash_profile",
        ".local/share/lokyr",
        ".config/fish/conf.d/lokyr.fish",
    ] {
        assert!(!home.join(gone).exists(), "{gone}");
    }
    // The file keeps the host as one of none, whose sessions get the
    // `TERM` that every host knows, and no one is told of it again.
    assert_eq!(ssh::hosts(&host.hosts()), [(Kept::Told, host.key())]);
    assert_eq!(
        host.told(&args),
        (ssh::FALLBACK_TERM.to_owned(), None::<String>)
    );
    // A session of a terminal: no marks.
    let text = host.terminal_session("xterm-256color", "cd /tmp\nfalse");
    assert!(
        !text.contains("\x1b]133;") && !text.contains("\x1b]7;"),
        "{text:?}"
    );
    // Again: a host of nothing, told so, over its own connection.
    let before = host.connections();
    let end = host.removed(&args);
    assert_eq!(host.connections(), before + 1);
    let Removed::Ran(taken) = &end else {
        panic!("{end:?}");
    };
    assert!(taken.nothing());
    assert_eq!(end.status(), 0);
    // A host that no connection reaches: nothing known, nothing kept.
    let down = host.args("down");
    assert_eq!(host.removed(&down), Removed::NoConnection);
    assert_eq!(ssh::hosts(&host.hosts()), [(Kept::Told, host.key())]);
    // An install puts it all back.
    assert_eq!(host.installed(&args).status(), 0);
    assert!(host.knows_the_terminal());
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Kept::Installed(INTEGRATION), host.key())]
    );
}
