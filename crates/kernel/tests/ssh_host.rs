//! The terminal's entry installed over a real ssh, on a host of the test's
//! own: an `sshd` that `ssh` starts as its proxy command, of no port, its
//! keys and its files in a folder of the test's. On Linux alone, where the
//! host's session runs nothing of the developer's own, and where an `sshd`
//! is found.

use std::path::PathBuf;
use std::process::{Command, Stdio};

use lokyr_kernel::config::TerminalConfig;
use lokyr_kernel::ssh::{self, ConnectionFailed, Outcome};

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
    /// it `host`, and `down` one that no connection reaches.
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
        host.takes_entries(true);
        let folder = host.folder.display();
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
             \x20   ProxyCommand {sshd} -i -e -f {folder}/sshd_config\n\
             Host down\n\
             \x20   ProxyCommand false\n",
            user = host.user,
            sshd = host.sshd.display(),
        );
        std::fs::write(host.folder.join("ssh_config"), config).unwrap();
        if host.session("true").is_none() {
            eprintln!("this machine's sshd takes no session of the test's");
            return None;
        }
        Some(host)
    }

    /// Whether the host takes a terminfo entry, from its next session on:
    /// its `tic` writes into [`Host::entries`], where its programs look
    /// first, or its sessions find no program at all, as on a host of no
    /// `tic`.
    fn takes_entries(&self, takes: bool) {
        let folder = self.folder.display();
        let path = if takes { "" } else { " PATH=/nowhere" };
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
        format!("{}@host:22", self.user)
    }

    /// The `TERM` of a session of `args`, of the terminal's own `TERM`.
    fn term(&self, args: &[String]) -> Result<String, ConnectionFailed> {
        ssh::term(args, OWN, &TerminalConfig::default(), Some(&self.hosts()))
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

#[test]
fn a_host_gets_the_entry_at_its_first_session_alone() {
    let Some(host) = Host::of("installs") else {
        return;
    };
    assert!(!host.entries().exists());
    assert_eq!(host.term(&host.args("host")).as_deref(), Ok(OWN));
    // The host took the entry, and its programs know the terminal by both
    // its names.
    assert!(host.entries().is_dir());
    for name in ssh::OWN_TERMS {
        let entry = host.session(&format!("infocmp {name}"));
        assert!(entry.is_some_and(|entry| entry.contains("xterm-lokyr|lokyr|")));
    }
    assert_eq!(
        ssh::hosts(&host.hosts()),
        [(Outcome::Installed, host.key())]
    );
    // A host that is remembered gets nothing again.
    std::fs::remove_dir_all(host.entries()).unwrap();
    assert_eq!(host.term(&host.args("host")).as_deref(), Ok(OWN));
    assert!(!host.entries().exists());
}

#[test]
fn a_host_that_cannot_take_the_entry_gets_a_term_that_it_knows_and_is_not_asked_again() {
    let Some(host) = Host::of("fails") else {
        return;
    };
    host.takes_entries(false);
    assert_eq!(
        host.term(&host.args("host")).as_deref(),
        Ok(ssh::FALLBACK_TERM)
    );
    assert_eq!(ssh::hosts(&host.hosts()), [(Outcome::Failed, host.key())]);
    // It could take it now, and is not asked.
    host.takes_entries(true);
    assert_eq!(
        host.term(&host.args("host")).as_deref(),
        Ok(ssh::FALLBACK_TERM)
    );
    assert!(!host.entries().exists());
}

#[test]
fn a_connection_that_fails_and_a_host_that_does_not_resolve_are_not_remembered() {
    let Some(host) = Host::of("down") else {
        return;
    };
    assert_eq!(host.term(&host.args("down")), Err(ConnectionFailed));
    // An option that ssh does not know: its config does not print, and the
    // session, which ssh refuses, goes of the fallback.
    let mut unknown = vec!["-o".to_owned(), "NoSuchOption=1".to_owned()];
    unknown.extend(host.args("host"));
    assert_eq!(host.term(&unknown).as_deref(), Ok(ssh::FALLBACK_TERM));
    assert!(ssh::hosts(&host.hosts()).is_empty());
    assert!(!host.entries().exists());
    // A session of a command asks the host nothing.
    let mut command = host.args("host");
    command.push("true".to_owned());
    assert_eq!(host.term(&command).as_deref(), Ok(OWN));
    assert!(!host.entries().exists());
}
