//! The install's script on a host, run by this machine's own `sh` in a
//! home of the test's: the shells' files, the lines that load them, once,
//! fish's file in its own folder, and what it tells; of each `sh` that the
//! machine has.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use lokyr_kernel::ssh::{
    self, ENTRY_ALONE, Ended, INTEGRATION, Install, Kept, Shell, Sourcing, Startup,
};
use lokyr_pty::host_integration;

/// The mark of the lines that load the integration.
const MARK: &str = "# lokyr-shell-integration";

/// The shells that read a script as `sh` does, of those that this machine
/// has.
fn shells() -> Vec<PathBuf> {
    ["/bin/sh", "/bin/dash", "/usr/bin/dash", "/bin/bash"]
        .iter()
        .map(PathBuf::from)
        .filter(|path| path.is_file())
        .collect()
}

/// Where `program` is, as this machine's commands' search finds it.
fn found(program: &str) -> PathBuf {
    let output = Command::new("sh")
        .args(["-c", &format!("command -v {program}")])
        .output()
        .unwrap();
    PathBuf::from(String::from_utf8_lossy(&output.stdout).trim())
}

/// A host of the test's: its home, and the programs that its commands'
/// search finds, which a test gives zsh, bash and fish or not.
struct Host {
    root: PathBuf,
    home: PathBuf,
    programs: PathBuf,
}

impl Host {
    /// A host for `test`, of a home whose path holds a space and a quote,
    /// whose programs are the script's own and the shells of `shells`.
    fn of(test: &str, shells: &[&str]) -> Self {
        let root =
            std::env::temp_dir().join(format!("lokyr-host-script-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let home = root.join("my 'home'");
        let programs = root.join("programs");
        std::fs::create_dir_all(&home).unwrap();
        std::fs::create_dir_all(&programs).unwrap();
        for program in ["sh", "cat", "mkdir", "mv", "rm", "tic", "infocmp"] {
            std::os::unix::fs::symlink(found(program), programs.join(program)).unwrap();
        }
        let host = Self {
            root,
            home,
            programs,
        };
        for shell in shells {
            host.has(shell);
        }
        host
    }

    /// The host has `shell`, as its commands' search finds it.
    fn has(&self, shell: &str) {
        let path = self.programs.join(shell);
        std::fs::write(&path, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    }

    /// The file `name` of the home.
    fn file(&self, name: &str) -> PathBuf {
        self.home.join(name)
    }

    /// The text of the file `name` of the home.
    fn text(&self, name: &str) -> String {
        std::fs::read_to_string(self.file(name)).unwrap()
    }

    /// The default folder of the shells' files.
    fn folder(&self) -> PathBuf {
        self.home.join(".local/share/lokyr/shell-integration")
    }

    /// fish's file in the default config folder.
    fn fish(&self) -> PathBuf {
        self.home.join(".config/fish/conf.d/lokyr.fish")
    }

    /// What the script tells, as `sh` runs it, of the variables
    /// `variables` beside the host's own; its status 0.
    fn install(&self, sh: &Path, variables: &[(&str, &str)]) -> String {
        let mut command = Command::new(sh);
        command
            .env_clear()
            .env("HOME", &self.home)
            .env("PATH", &self.programs)
            .env("SHELL", "/bin/sh")
            .env("TERMINFO", self.root.join("terminfo"))
            .envs(variables.iter().copied())
            // In the test's own folder, where a relative path would land.
            .current_dir(&self.root)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        let mut child = command.spawn().unwrap();
        {
            use std::io::Write;
            let mut input = child.stdin.take().unwrap();
            input.write_all(ssh::install_script().as_bytes()).unwrap();
        }
        let output = child.wait_with_output().unwrap();
        assert!(output.status.success(), "{sh:?}: {output:?}");
        // Nothing on the error output, of a host that takes it all.
        let errors = String::from_utf8_lossy(&output.stderr);
        assert!(errors.is_empty(), "{sh:?}: {errors}");
        String::from_utf8(output.stdout).unwrap()
    }

    /// The line that loads `file` of the integration's folder, as a host's
    /// line names it, of zsh or of bash.
    fn line(file: &str) -> String {
        let named = format!("\"$HOME\"'/.local/share/lokyr/shell-integration/{file}'");
        if file.ends_with(".bash") {
            format!("[ -n \"${{BASH_VERSION-}}\" ] && [ -r {named} ] && . {named} {MARK}")
        } else {
            format!("[ -r {named} ] && . {named} {MARK}")
        }
    }

    /// The path that the line of `text` names, as `sh` expands it in the
    /// home.
    fn named(&self, text: &str) -> PathBuf {
        let line = text.lines().find(|line| line.contains(MARK)).unwrap();
        let named = line
            .split("[ -r ")
            .nth(1)
            .unwrap()
            .split(" ]")
            .next()
            .unwrap();
        let output = Command::new("sh")
            .env("HOME", &self.home)
            .args(["-c", &format!("printf %s {named}")])
            .output()
            .unwrap();
        PathBuf::from(String::from_utf8(output.stdout).unwrap())
    }
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = std::fs::set_permissions(&self.root, std::fs::Permissions::from_mode(0o755));
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

#[test]
fn an_install_writes_the_shells_files_and_a_line_once_in_each_startup_file() {
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("whole-{at}"), &["zsh", "bash", "fish"]);
        // The user's own: a login file of no line feed at its end, and a
        // `.bashrc` of one; no `.zshrc`.
        std::fs::write(host.file(".profile"), "export MINE=1").unwrap();
        std::fs::write(host.file(".bashrc"), "alias ll='ls -l'\n").unwrap();
        let folder = host.folder();
        let told = host.install(sh, &[]);
        let home = host.home.display();
        assert_eq!(
            told,
            format!(
                "lokyr-install entry installed\nlokyr-install files written {}\n\
                 lokyr-install zsh added {home}/.zshrc\nlokyr-install bash added {home}/.bashrc\n\
                 lokyr-install bash added {home}/.profile\n\
                 lokyr-install fish added {home}/.config/fish/conf.d/lokyr.fish\n\
                 lokyr-install done\n",
                folder.display()
            ),
            "{sh:?}"
        );
        // The files, whole, the user's alone, in a folder of theirs alone.
        for (path, text) in [
            (folder.join("lokyr.zsh"), host_integration::zsh()),
            (folder.join("lokyr.bash"), host_integration::bash()),
            (host.fish(), host_integration::fish()),
        ] {
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "{sh:?}");
            let mode = std::fs::metadata(&path).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600, "{sh:?}");
        }
        let mode = std::fs::metadata(&folder).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o700, "{sh:?}");
        assert!(!folder.read_dir().unwrap().any(|entry| {
            entry
                .unwrap()
                .file_name()
                .to_string_lossy()
                .ends_with(".part")
        }));
        // fish's own, of no startup file of its.
        assert!(!host.file(".config/fish/config.fish").exists(), "{sh:?}");
        // A line at the end of each, the user's own lines as they were.
        let (zsh, bash) = (Host::line("lokyr.zsh"), Host::line("lokyr.bash"));
        assert_eq!(host.text(".zshrc"), format!("{zsh}\n"), "{sh:?}");
        assert_eq!(
            host.text(".bashrc"),
            format!("alias ll='ls -l'\n\n{bash}\n")
        );
        assert_eq!(host.text(".profile"), format!("export MINE=1\n{bash}\n"));
        assert_eq!(host.named(&host.text(".zshrc")), folder.join("lokyr.zsh"));
        assert_eq!(
            host.named(&host.text(".profile")),
            folder.join("lokyr.bash")
        );
        // The entry, where the host's programs look for it.
        assert!(host.root.join("terminfo").is_dir(), "{sh:?}");
        // What the install reads of it: a host of it all.
        let end = Ended::of(Some(0), &told);
        assert_eq!(end.entry, Install::Installed);
        assert_eq!(
            (end.kept(), end.status()),
            (Some(Kept::Installed(INTEGRATION)), 0)
        );
        // Again: each line there already, no line added, the files anew.
        std::fs::write(folder.join("lokyr.zsh"), "old\n").unwrap();
        std::fs::write(host.fish(), "old\n").unwrap();
        let again = host.install(sh, &[]);
        assert!(again.contains(&format!("lokyr-install zsh already {home}/.zshrc\n")));
        assert!(again.contains(&format!("lokyr-install bash already {home}/.bashrc\n")));
        assert!(again.contains(&format!("lokyr-install bash already {home}/.profile\n")));
        assert_eq!(host.text(".zshrc"), format!("{zsh}\n"));
        assert_eq!(host.text(".profile"), format!("export MINE=1\n{bash}\n"));
        assert_eq!(
            std::fs::read_to_string(folder.join("lokyr.zsh")).unwrap(),
            host_integration::zsh()
        );
        assert!(again.contains(&format!(
            "lokyr-install fish added {}\n",
            host.fish().display()
        )));
        assert_eq!(
            std::fs::read_to_string(host.fish()).unwrap(),
            host_integration::fish()
        );
        assert_eq!(Ended::of(Some(0), &again).status(), 0);
    }
}

#[test]
fn bash_s_line_goes_into_the_login_file_that_it_reads_or_one_of_its_own() {
    let sh = Path::new("/bin/sh");
    // Of no login file, bash's own; of several, the first that bash reads.
    for (files, login) in [
        (&[][..], ".bash_profile"),
        (&[".profile"], ".profile"),
        (&[".profile", ".bash_login"], ".bash_login"),
        (
            &[".profile", ".bash_login", ".bash_profile"],
            ".bash_profile",
        ),
    ] {
        let host = Host::of("login", &["bash"]);
        for file in files {
            std::fs::write(host.file(file), "").unwrap();
        }
        let told = host.install(sh, &[]);
        let home = host.home.display();
        assert!(
            told.contains(&format!("lokyr-install bash added {home}/{login}\n")),
            "{told}"
        );
        assert!(told.contains("lokyr-install zsh absent\n"), "{told}");
        assert_eq!(host.text(login), format!("{}\n", Host::line("lokyr.bash")));
        assert!(!host.file(".zshrc").exists());
        for file in files.iter().filter(|file| **file != login) {
            assert_eq!(host.text(file), "", "{file}");
        }
    }
}

#[test]
fn a_startup_file_that_cannot_be_written_is_told_and_the_rest_installed() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("unwritable", &["zsh", "bash"]);
    // A `.zshrc` that is a folder, which no one appends to, root neither.
    std::fs::create_dir(host.file(".zshrc")).unwrap();
    let told = host.install(sh, &[]);
    let home = host.home.display();
    assert!(told.contains(&format!("lokyr-install zsh unwritable {home}/.zshrc\n")));
    assert!(told.contains(&format!("lokyr-install bash added {home}/.bashrc\n")));
    assert!(told.contains(&format!("lokyr-install bash added {home}/.bash_profile\n")));
    let end = Ended::of(Some(0), &told);
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(ENTRY_ALONE)), 1)
    );
    // A ZDOTDIR that is not there: its `.zshrc` cannot be made.
    std::fs::remove_dir(host.file(".zshrc")).unwrap();
    let missing = host.root.join("no-such-folder");
    let told = host.install(sh, &[("ZDOTDIR", missing.to_str().unwrap())]);
    assert!(told.contains(&format!(
        "lokyr-install zsh unwritable {}/.zshrc\n",
        missing.display()
    )));
    assert!(told.contains(&format!("lokyr-install bash already {home}/.bashrc\n")));
    // A ZDOTDIR of its own: its `.zshrc`, written once.
    let told = host.install(sh, &[("ZDOTDIR", host.root.to_str().unwrap())]);
    assert!(told.contains(&format!(
        "lokyr-install zsh added {}/.zshrc\n",
        host.root.display()
    )));
    assert_eq!(Ended::of(Some(0), &told).status(), 0);
    // A ZDOTDIR of a line feed, which no line of a file names: told, of no
    // path, and nothing made there.
    let fed = host.root.join("a\nb");
    std::fs::create_dir(&fed).unwrap();
    let told = host.install(sh, &[("ZDOTDIR", fed.to_str().unwrap())]);
    assert!(told.contains("lokyr-install zsh unwritable\n"), "{told}");
    assert!(!fed.join(".zshrc").exists());
    let end = Ended::of(Some(0), &told);
    assert!(
        end.shells
            .unwrap()
            .startups
            .iter()
            .any(|startup| startup.shell == Shell::Zsh && startup.file.is_none())
    );
    // A `.bashrc` that cannot be read, whose line may be there already:
    // told, and left as it is; but of root, who reads it all the same.
    if !root() {
        let rc = host.file(".bashrc");
        let before = std::fs::read(&rc).unwrap();
        std::fs::set_permissions(&rc, std::fs::Permissions::from_mode(0o200)).unwrap();
        let told = host.install(sh, &[]);
        std::fs::set_permissions(&rc, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert!(
            told.contains(&format!("lokyr-install bash unwritable {home}/.bashrc\n")),
            "{told}"
        );
        assert_eq!(std::fs::read(&rc).unwrap(), before);
    }
}

/// Whether the tests run as root, who reads and writes any file.
fn root() -> bool {
    Command::new("id")
        .arg("-u")
        .output()
        .is_ok_and(|output| output.stdout.trim_ascii() == b"0")
}

#[test]
fn a_host_of_none_of_the_shells_gets_the_files_alone_and_a_login_shell_counts() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("none", &[]);
    let told = host.install(sh, &[]);
    assert_eq!(
        told,
        format!(
            "lokyr-install entry installed\nlokyr-install files written {}\n\
             lokyr-install zsh absent\nlokyr-install bash absent\nlokyr-install fish absent\n\
             lokyr-install done\n",
            host.folder().display()
        )
    );
    assert!(host.folder().join("lokyr.zsh").is_file());
    for file in [".zshrc", ".bashrc", ".bash_profile", ".profile", ".config"] {
        assert!(!host.file(file).exists(), "{file}");
    }
    let end = Ended::of(Some(0), &told);
    assert_eq!(end.shells.as_ref().unwrap().absent, Shell::ALL);
    assert_eq!(end.status(), 0);
    // A login shell that the commands' search does not find counts.
    let told = host.install(sh, &[("SHELL", "/opt/local/bin/zsh")]);
    assert!(told.contains("lokyr-install zsh added "), "{told}");
    assert!(told.contains("lokyr-install bash absent\n"), "{told}");
    let told = host.install(sh, &[("SHELL", "/opt/local/bin/fish")]);
    assert!(told.contains("lokyr-install fish added "), "{told}");
    assert!(host.fish().is_file());
}

#[test]
fn fish_s_file_goes_into_the_conf_d_of_its_config_folder_and_no_startup_file() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("fish", &["fish"]);
    // The user's own config, which stays as it is.
    let config = host.file(".config/fish/config.fish");
    std::fs::create_dir_all(config.parent().unwrap()).unwrap();
    std::fs::write(&config, "set -g mine 1\n").unwrap();
    let told = host.install(sh, &[]);
    assert_eq!(
        told,
        format!(
            "lokyr-install entry installed\nlokyr-install files written {}\n\
             lokyr-install zsh absent\nlokyr-install bash absent\n\
             lokyr-install fish added {}\nlokyr-install done\n",
            host.folder().display(),
            host.fish().display()
        )
    );
    assert_eq!(
        std::fs::read_to_string(host.fish()).unwrap(),
        host_integration::fish()
    );
    let mode = std::fs::metadata(host.fish()).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert_eq!(host.text(".config/fish/config.fish"), "set -g mine 1\n");
    for file in [".zshrc", ".bashrc", ".bash_profile", ".profile"] {
        assert!(!host.file(file).exists(), "{file}");
    }
    let end = Ended::of(Some(0), &told);
    assert_eq!(
        end.shells.as_ref().unwrap().startups,
        [Startup {
            shell: Shell::Fish,
            file: Some(host.fish().display().to_string()),
            sourcing: Sourcing::Added,
        }]
    );
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(INTEGRATION)), 0)
    );
    // The user's config folder that a path names; a relative one is none.
    let own = host.root.join("conf 'x'");
    let told = host.install(sh, &[("XDG_CONFIG_HOME", own.to_str().unwrap())]);
    let file = own.join("fish/conf.d/lokyr.fish");
    assert!(
        told.contains(&format!("lokyr-install fish added {}\n", file.display())),
        "{told}"
    );
    assert_eq!(
        std::fs::read_to_string(&file).unwrap(),
        host_integration::fish()
    );
    std::fs::remove_file(host.fish()).unwrap();
    let told = host.install(sh, &[("XDG_CONFIG_HOME", "relative/config")]);
    assert!(told.contains(&format!(
        "lokyr-install fish added {}\n",
        host.fish().display()
    )));
    assert!(host.fish().is_file() && !host.root.join("relative").exists());
    // A config folder under a file, which no folder can be made in: told,
    // a host of the entry alone, which the next install tries again.
    let blocker = host.root.join("a-file");
    std::fs::write(&blocker, "").unwrap();
    let under = blocker.join("config");
    let told = host.install(sh, &[("XDG_CONFIG_HOME", under.to_str().unwrap())]);
    assert!(
        told.contains(&format!(
            "lokyr-install fish unwritable {}\n",
            under.join("fish/conf.d/lokyr.fish").display()
        )),
        "{told}"
    );
    let end = Ended::of(Some(0), &told);
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(ENTRY_ALONE)), 1)
    );
    // One of a line feed: told of no path, nothing made there.
    let fed = host.root.join("c\nd");
    let told = host.install(sh, &[("XDG_CONFIG_HOME", fed.to_str().unwrap())]);
    assert!(told.contains("lokyr-install fish unwritable\n"), "{told}");
    assert!(!fed.exists());
}

#[test]
fn the_files_go_into_the_user_s_data_folder_that_a_path_names() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("data", &["zsh"]);
    // A data folder in the home: named of the home's variable.
    let data = host.home.join("data 'x'");
    let told = host.install(sh, &[("XDG_DATA_HOME", data.to_str().unwrap())]);
    let folder = data.join("lokyr/shell-integration");
    assert!(told.contains(&format!(
        "lokyr-install files written {}\n",
        folder.display()
    )));
    assert!(
        host.text(".zshrc")
            .starts_with("[ -r \"$HOME\"'/data '\\''x'\\''/lokyr")
    );
    assert_eq!(host.named(&host.text(".zshrc")), folder.join("lokyr.zsh"));
    assert!(folder.join("lokyr.zsh").is_file());
    // One out of the home: named whole; a relative one is no data folder.
    std::fs::remove_file(host.file(".zshrc")).unwrap();
    let outside = host.root.join("shared");
    host.install(sh, &[("XDG_DATA_HOME", outside.to_str().unwrap())]);
    let line = host.text(".zshrc");
    assert!(
        line.starts_with(&format!("[ -r '{}", outside.display())),
        "{line}"
    );
    assert_eq!(
        host.named(&line),
        outside.join("lokyr/shell-integration/lokyr.zsh")
    );
    std::fs::remove_file(host.file(".zshrc")).unwrap();
    let told = host.install(sh, &[("XDG_DATA_HOME", "relative/data")]);
    assert!(told.contains(&format!(
        "lokyr-install files written {}\n",
        host.folder().display()
    )));
    // A login file that is a link stays one, its target written.
    let target = host.root.join("dotfiles-zshrc");
    std::fs::write(&target, "# mine\n").unwrap();
    std::fs::remove_file(host.file(".zshrc")).unwrap();
    std::os::unix::fs::symlink(&target, host.file(".zshrc")).unwrap();
    host.install(sh, &[]);
    assert!(
        std::fs::symlink_metadata(host.file(".zshrc"))
            .unwrap()
            .file_type()
            .is_symlink()
    );
    assert_eq!(
        std::fs::read_to_string(&target).unwrap(),
        format!("# mine\n\n{}\n", Host::line("lokyr.zsh"))
    );
}

#[test]
fn files_that_cannot_be_written_leave_the_startup_files_alone_and_fish_its_own() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("no-files", &["zsh", "bash", "fish"]);
    // A data folder under a file, which no folder can be made in.
    let file = host.root.join("a-file");
    std::fs::write(&file, "").unwrap();
    let data = file.join("data");
    let told = host.install(sh, &[("XDG_DATA_HOME", data.to_str().unwrap())]);
    assert_eq!(
        told,
        format!(
            "lokyr-install entry installed\nlokyr-install files failed {}\n\
             lokyr-install fish added {}\nlokyr-install done\n",
            data.join("lokyr/shell-integration").display(),
            host.fish().display()
        )
    );
    assert!(!host.file(".zshrc").exists() && !host.file(".bash_profile").exists());
    assert!(host.fish().is_file());
    let end = Ended::of(Some(0), &told);
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(ENTRY_ALONE)), 1)
    );
    // A home that no absolute path names: nothing written.
    let told = host.install(sh, &[("HOME", "relative-home")]);
    assert!(told.contains("lokyr-install files failed relative-home/.local/share/lokyr/"));
    assert!(
        told.contains(
            "lokyr-install fish unwritable relative-home/.config/fish/conf.d/lokyr.fish\n"
        )
    );
    assert!(told.ends_with("lokyr-install done\n"));
    assert!(!host.root.join("relative-home").exists());
    // A folder of a line feed: not told, nor anything written of it; fish's
    // own all the same.
    std::fs::remove_file(host.fish()).unwrap();
    let told = host.install(sh, &[("XDG_DATA_HOME", "/tmp/a\nlokyr-install done")]);
    assert_eq!(
        told,
        format!(
            "lokyr-install entry installed\nlokyr-install files failed\n\
             lokyr-install fish added {}\nlokyr-install done\n",
            host.fish().display()
        )
    );
    assert!(host.fish().is_file());
}
