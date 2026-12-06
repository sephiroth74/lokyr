//! The terminal's entry installed over a real ssh, on a host of the test's
//! own: an `sshd` that `ssh` starts as its proxy command, of no port, its
//! keys and its files in a folder of the test's, each of its connections
//! counted. On Linux alone, where the host's session runs nothing of the
//! developer's own, and where an `sshd` is found.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use lokyr_kernel::config::TerminalConfig;
use lokyr_kernel::ssh::{self, INTEGRATION, Install, Kept};

/// The terminal's own `TERM`.
const OWN: &str = "xterm-lokyr";

/// The places where an `sshd` is.
const SSHD: [&str; 3] = ["/usr/sbin/sshd", "/usr/local/sbin/sshd", "/usr/bin/sshd"];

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
        // The programs of a host of no `tic`: a shell, and `infocmp`.
        let programs = host.folder.join("programs");
        std::fs::create_dir(&programs).unwrap();
        std::os::unix::fs::symlink("/bin/sh", programs.join("sh")).unwrap();
        std::os::unix::fs::symlink(infocmp, programs.join("infocmp")).unwrap();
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
            for program in ["sh", "infocmp"] {
                let real = std::fs::read_link(self.folder.join("programs").join(program)).unwrap();
                std::os::unix::fs::symlink(real, lying.join(program)).unwrap();
            }
            let tic = lying.join("tic");
            std::fs::write(&tic, "#!/bin/sh\ncat >/dev/null\nexit 0\n").unwrap();
            std::fs::set_permissions(&tic, std::fs::Permissions::from_mode(0o755)).unwrap();
            std::os::unix::fs::symlink("/bin/cat", lying.join("cat")).unwrap();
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
             SetEnv TERMINFO={terminfo}{path}\n\
             LogLevel ERROR\n",
            terminfo = self.entries().display(),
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
    /// test's file remembers by the key of ssh's config of them.
    fn install(&self, args: &[String]) -> Install {
        let ssh = Path::new(ssh::SSH);
        let key = ssh::target(ssh, args).unwrap().key();
        ssh::install(ssh, args, &key, Some(&self.hosts()))
    }

    /// The connections that the host's server took so far.
    fn connections(&self) -> usize {
        std::fs::read_to_string(self.folder.join("connections"))
            .map_or(0, |told| told.lines().count())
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
    // connection, and nothing put there; the host is one to tell of, once,
    // by the key of ssh's config, and remembered so.
    let before = host.connections();
    assert_eq!(
        host.told(&args),
        (ssh::FALLBACK_TERM.to_owned(), Some(host.key()))
    );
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
    assert_eq!(host.install(&args), Install::ThereAlready);
    assert_eq!(Install::ThereAlready.status(), 0);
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
    assert_eq!(host.install(&host.args("down")), Install::NoConnection);
    assert_eq!(Install::NoConnection.status(), 255);
    assert!(ssh::hosts(&host.hosts()).is_empty());
    // Its session goes of the fallback, the host one to tell of.
    let down = ssh::target(Path::new(ssh::SSH), &host.args("down"))
        .unwrap()
        .key();
    assert_eq!(
        host.told(&host.args("down")),
        (ssh::FALLBACK_TERM.to_owned(), Some(down.clone()))
    );
    // An option that ssh does not know: its config does not print, and the
    // session, which ssh refuses, goes of the fallback, of no host to tell
    // of nor to remember.
    let mut unknown = vec!["-o".to_owned(), "NoSuchOption=1".to_owned()];
    unknown.extend(host.args("host"));
    assert_eq!(host.told(&unknown), (ssh::FALLBACK_TERM.to_owned(), None));
    assert_eq!(ssh::hosts(&host.hosts()), [(Kept::Told, down)]);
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
