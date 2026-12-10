//! The install's script on a host, run by this machine's own `sh` in a
//! home of the test's: the shells' files, the lines that load them, once,
//! fish's file in its own folder, and what it tells; and the removal's,
//! which takes them all away, the user's own lines as they were; of each
//! `sh` that the machine has.

use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use lokyr_kernel::ssh::{
    self, ENTRY_ALONE, Ended, INTEGRATION, Install, Kept, Removal, Removed, Shell, Sourcing,
    Startup, Taken, Unload, Unloaded,
};
use lokyr_pty::host_integration;

/// The mark of the lines that load the integration.
const MARK: &str = "# lokyr-shell-integration";

/// The first line of a startup file that an install made.
const MADE: &str = "# lokyr-shell-integration made this file";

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
        for program in ["sh", "cat", "mkdir", "mv", "rm", "rmdir", "tic", "infocmp"] {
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

    /// What `run` gives while the programs `programs` fail, as of a full
    /// disk; the host's own after it.
    fn failing(&self, programs: &[&str], run: impl FnOnce() -> String) -> String {
        for program in programs {
            let path = self.programs.join(program);
            std::fs::remove_file(&path).unwrap();
            std::fs::write(&path, "#!/bin/sh\nexit 1\n").unwrap();
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
        }
        let told = run();
        for program in programs {
            let path = self.programs.join(program);
            std::fs::remove_file(&path).unwrap();
            std::os::unix::fs::symlink(found(program), path).unwrap();
        }
        told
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

    /// What the install's script tells, as `sh` runs it, of the variables
    /// `variables` beside the host's own, past the empty line that it
    /// begins with; its status 0.
    fn install(&self, sh: &Path, variables: &[(&str, &str)]) -> String {
        self.run(sh, &ssh::install_script(), variables)
    }

    /// What the removal's script tells, as [`Self::install`]'s.
    fn remove(&self, sh: &Path, variables: &[(&str, &str)]) -> String {
        self.run(sh, ssh::remove_script(), variables)
    }

    /// What `script` tells, as `sh` runs it, of the variables `variables`
    /// beside the host's own, past the empty line that it begins with; its
    /// status 0.
    fn run(&self, sh: &Path, script: &str, variables: &[(&str, &str)]) -> String {
        let told = self.output(sh, &[], script, variables);
        match told.strip_prefix('\n') {
            Some(told) => told.to_owned(),
            None => panic!("{sh:?}: no empty line first: {told:?}"),
        }
    }

    /// What `sh` of the arguments `args` writes, of `script` on its input
    /// and the variables `variables` beside the host's own; its status 0.
    fn output(&self, sh: &Path, args: &[&str], script: &str, variables: &[(&str, &str)]) -> String {
        let mut command = Command::new(sh);
        command
            .args(args)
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
            input.write_all(script.as_bytes()).unwrap();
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
            format!("if [ -n \"${{BASH_VERSION-}}\" ] && [ -r {named} ]; then . {named}; fi {MARK}")
        } else {
            format!("if [ -r {named} ]; then . {named}; fi {MARK}")
        }
    }

    /// The line of an earlier install's of another form, which ended of
    /// status 1 where it loaded nothing, as [`Self::line`]'s.
    fn old_line(file: &str) -> String {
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
        let line = text.lines().find(|line| line.ends_with(MARK)).unwrap();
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
        // The `.zshrc` that it made of its first line.
        assert_eq!(host.text(".zshrc"), format!("{MADE}\n{zsh}\n"), "{sh:?}");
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
        // An earlier install's fish file, of Lokyr's first line.
        std::fs::write(host.fish(), format!("{MARK}: old\nold\n")).unwrap();
        let again = host.install(sh, &[]);
        assert!(again.contains(&format!("lokyr-install zsh already {home}/.zshrc\n")));
        assert!(again.contains(&format!("lokyr-install bash already {home}/.bashrc\n")));
        assert!(again.contains(&format!("lokyr-install bash already {home}/.profile\n")));
        assert_eq!(host.text(".zshrc"), format!("{MADE}\n{zsh}\n"));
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
        // A file that the install made of its first line, an empty one of
        // the user's of the line alone.
        let made = if files.is_empty() {
            format!("{MADE}\n")
        } else {
            String::new()
        };
        assert_eq!(
            host.text(login),
            format!("{made}{}\n", Host::line("lokyr.bash"))
        );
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
    assert!(host.text(".zshrc").starts_with(&format!(
        "{MADE}\nif [ -r \"$HOME\"'/data '\\''x'\\''/lokyr"
    )));
    assert_eq!(host.named(&host.text(".zshrc")), folder.join("lokyr.zsh"));
    assert!(folder.join("lokyr.zsh").is_file());
    // One out of the home: named whole; a relative one is no data folder.
    std::fs::remove_file(host.file(".zshrc")).unwrap();
    let outside = host.root.join("shared");
    host.install(sh, &[("XDG_DATA_HOME", outside.to_str().unwrap())]);
    let line = host.text(".zshrc");
    assert!(
        line.starts_with(&format!("{MADE}\nif [ -r '{}", outside.display())),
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

impl Host {
    /// The files of the terminal's entry, of either of its names, in the
    /// folders that `tic` writes the user's into.
    fn entries(&self) -> Vec<PathBuf> {
        fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
            let Ok(entries) = folder.read_dir() else {
                return;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    walk(&path, found);
                } else if path
                    .file_name()
                    .is_some_and(|name| name == "xterm-lokyr" || name == "lokyr")
                {
                    found.push(path);
                }
            }
        }
        let mut found = Vec::new();
        walk(&self.root.join("terminfo"), &mut found);
        walk(&self.home.join(".terminfo"), &mut found);
        found
    }

    /// The files of the home whose name ends of `.part`.
    fn parts(&self) -> Vec<PathBuf> {
        fn walk(folder: &Path, found: &mut Vec<PathBuf>) {
            let Ok(entries) = folder.read_dir() else {
                return;
            };
            for entry in entries {
                let path = entry.unwrap().path();
                if path.is_dir() && !path.is_symlink() {
                    walk(&path, found);
                } else if path.to_string_lossy().ends_with(".part") {
                    found.push(path);
                }
            }
        }
        let mut found = Vec::new();
        walk(&self.root, &mut found);
        found
    }
}

/// What a removal that ran to its end took, as [`Removed::of`] reads it.
fn taken(told: &str) -> Taken {
    match Removed::of(Some(0), told) {
        Removed::Ran(taken) => taken,
        other => panic!("{other:?}: {told}"),
    }
}

#[test]
fn a_removal_takes_away_what_an_install_put_and_leaves_the_user_s_lines() {
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("remove-{at}"), &["zsh", "bash", "fish"]);
        // The user's own: a login file of no line feed at its end, a
        // `.bashrc` of one, fish's config; no `.zshrc`.
        std::fs::write(host.file(".profile"), "export MINE=1").unwrap();
        std::fs::write(host.file(".bashrc"), "alias ll='ls -l'\n").unwrap();
        let config = host.file(".config/fish/config.fish");
        std::fs::create_dir_all(config.parent().unwrap()).unwrap();
        std::fs::write(&config, "set -g mine 1\n").unwrap();
        host.install(sh, &[]);
        assert!(!host.entries().is_empty(), "{sh:?}");
        // A line of the user's after the install's.
        let bashrc = format!("{}export AFTER=1\n", host.text(".bashrc"));
        std::fs::write(host.file(".bashrc"), bashrc).unwrap();
        let told = host.remove(sh, &[]);
        let home = host.home.display();
        assert_eq!(
            told,
            format!(
                "lokyr-remove entry removed\nlokyr-remove zsh removed {home}/.zshrc\n\
                 lokyr-remove bash removed {home}/.bashrc\n\
                 lokyr-remove bash removed {home}/.profile\n\
                 lokyr-remove files removed {}\nlokyr-remove fish removed {}\n\
                 lokyr-remove done\n",
                host.folder().display(),
                host.fish().display()
            ),
            "{sh:?}"
        );
        // Nothing of Lokyr's left: the file that the install made gone, the
        // lines and the blank line before each, the files and their
        // folders, fish's file, the entry.
        assert!(!host.file(".zshrc").exists(), "{sh:?}");
        assert_eq!(host.text(".bashrc"), "alias ll='ls -l'\nexport AFTER=1\n");
        assert_eq!(host.text(".profile"), "export MINE=1\n");
        assert!(!host.home.join(".local/share/lokyr").exists(), "{sh:?}");
        assert!(!host.fish().exists(), "{sh:?}");
        assert_eq!(host.text(".config/fish/config.fish"), "set -g mine 1\n");
        assert_eq!(host.entries(), Vec::<PathBuf>::new(), "{sh:?}");
        // The entry's folders that it left empty gone too.
        let left: Vec<_> = host.root.join("terminfo").read_dir().unwrap().collect();
        assert!(left.is_empty(), "{sh:?}: {left:?}");
        assert_eq!(host.parts(), Vec::<PathBuf>::new(), "{sh:?}");
        let end = Removed::of(Some(0), &told);
        assert!(taken(&told).whole() && !taken(&told).nothing());
        assert_eq!((end.kept(), end.status()), (Some(Kept::Told), 0));
        // Again: a host of nothing, told so.
        let again = host.remove(sh, &[]);
        assert_eq!(
            again,
            format!(
                "lokyr-remove entry absent\nlokyr-remove files absent {}\nlokyr-remove done\n",
                host.folder().display()
            ),
            "{sh:?}"
        );
        assert!(taken(&again).nothing());
        assert_eq!(host.text(".bashrc"), "alias ll='ls -l'\nexport AFTER=1\n");
    }
}

#[test]
fn a_host_of_nothing_installed_keeps_its_files_as_they_were() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-nothing", &["zsh", "bash", "fish"]);
    // The user's own, of blank lines, of the mark in the midst of a line,
    // of no line feed at the end, and an empty file.
    let files = [
        (".bashrc", "a\n\n\n# lokyr-shell-integration is a word\n\n"),
        (".zshrc", "\n\nx"),
        (".profile", ""),
        (".bash_profile", ". ~/.profile\n"),
    ];
    for (name, text) in files {
        std::fs::write(host.file(name), text).unwrap();
    }
    let told = host.remove(sh, &[]);
    assert_eq!(
        told,
        format!(
            "lokyr-remove entry absent\nlokyr-remove files absent {}\nlokyr-remove done\n",
            host.folder().display()
        )
    );
    for (name, text) in files {
        assert_eq!(host.text(name), text, "{name}");
    }
    assert!(taken(&told).nothing() && taken(&told).whole());
    assert!(!host.home.join(".local").exists() && !host.home.join(".config").exists());
}

#[test]
fn a_removal_keeps_the_links_the_modes_and_the_user_s_blank_lines() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-links", &["zsh", "bash"]);
    // A `.bashrc` that is a link, of a blank line at its end and a mode of
    // its own, and a `.zshrc` that is a link to an empty file; no login
    // file, which the install makes.
    let dotfiles = host.root.join("dotfiles");
    std::fs::create_dir(&dotfiles).unwrap();
    let (bashrc, zshrc) = (dotfiles.join("bashrc"), dotfiles.join("zshrc"));
    std::fs::write(&bashrc, "a\n\n").unwrap();
    std::fs::set_permissions(&bashrc, std::fs::Permissions::from_mode(0o640)).unwrap();
    std::fs::write(&zshrc, "").unwrap();
    std::os::unix::fs::symlink(&bashrc, host.file(".bashrc")).unwrap();
    std::os::unix::fs::symlink(&zshrc, host.file(".zshrc")).unwrap();
    host.install(sh, &[]);
    assert!(host.file(".bash_profile").is_file());
    let told = host.remove(sh, &[]);
    let home = host.home.display();
    for line in [
        format!("lokyr-remove zsh removed {home}/.zshrc\n"),
        format!("lokyr-remove bash removed {home}/.bashrc\n"),
        format!("lokyr-remove bash removed {home}/.bash_profile\n"),
    ] {
        assert!(told.contains(&line), "{told}");
    }
    // The links, their targets of the user's own lines alone, of their
    // modes; the login file of the install's alone gone.
    for name in [".bashrc", ".zshrc"] {
        let file = std::fs::symlink_metadata(host.file(name)).unwrap();
        assert!(file.file_type().is_symlink(), "{name}");
    }
    assert_eq!(std::fs::read_to_string(&bashrc).unwrap(), "a\n\n");
    let mode = std::fs::metadata(&bashrc).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o640);
    assert_eq!(std::fs::read_to_string(&zshrc).unwrap(), "");
    assert!(!host.file(".bash_profile").exists());
    assert_eq!(host.parts(), Vec::<PathBuf>::new());
    // A line in the midst of the user's, of their blank lines around it.
    std::fs::write(
        &bashrc,
        format!("a\n\n\n{}\nb\n\n", Host::line("lokyr.bash")),
    )
    .unwrap();
    host.remove(sh, &[]);
    assert_eq!(std::fs::read_to_string(&bashrc).unwrap(), "a\n\nb\n\n");
    // A `.zshrc` of ZDOTDIR, as the install put its line there.
    let zdotdir = host.root.join("zdot 'dir'");
    std::fs::create_dir(&zdotdir).unwrap();
    let zdot = [("ZDOTDIR", zdotdir.to_str().unwrap())];
    host.install(sh, &zdot);
    std::fs::write(zdotdir.join(".zshrc"), {
        let mut text = String::from("export Z=1\n");
        text.push_str(&std::fs::read_to_string(zdotdir.join(".zshrc")).unwrap());
        text
    })
    .unwrap();
    let told = host.remove(sh, &zdot);
    assert!(
        told.contains(&format!(
            "lokyr-remove zsh removed {}/.zshrc\n",
            zdotdir.display()
        )),
        "{told}"
    );
    assert_eq!(
        std::fs::read_to_string(zdotdir.join(".zshrc")).unwrap(),
        "export Z=1\n"
    );
}

#[test]
fn what_its_user_may_not_write_is_told_and_left_as_it_is() {
    // Root reads and writes them all the same.
    if root() {
        return;
    }
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-unwritable", &["bash"]);
    host.install(sh, &[]);
    let home = host.home.display();
    // One that may be read alone, and one that may be written alone.
    let files = [(0o400, ".bashrc"), (0o200, ".bash_profile")];
    let before: Vec<Vec<u8>> = files
        .iter()
        .map(|(_, file)| std::fs::read(host.file(file)).unwrap())
        .collect();
    for (mode, file) in files {
        std::fs::set_permissions(host.file(file), std::fs::Permissions::from_mode(mode)).unwrap();
    }
    let folder = host.folder();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o500)).unwrap();
    let told = host.remove(sh, &[]);
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    for (mode, file) in files {
        let path = host.file(file);
        let now = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(now & 0o777, mode, "{file}");
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
    }
    for ((_, file), before) in files.iter().zip(&before) {
        assert!(
            told.contains(&format!("lokyr-remove bash unwritable {home}/{file}\n")),
            "{told}"
        );
        assert_eq!(&std::fs::read(host.file(file)).unwrap(), before, "{file}");
        assert!(
            taken(&told).startups.contains(&Unloaded {
                shell: Shell::Bash,
                file: Some(format!("{home}/{file}")),
                end: Unload::Kept,
            }),
            "{told}"
        );
    }
    let end = Removed::of(Some(0), &told);
    assert!(!taken(&told).whole());
    assert_eq!((end.kept(), end.status()), (Some(Kept::Told), 1));
    // The files' folder, which its user may not write: its files stay,
    // told, and the folder with them.
    assert!(
        told.contains(&format!("lokyr-remove files failed {}\n", folder.display())),
        "{told}"
    );
    assert!(folder.join("lokyr.zsh").is_file() && folder.join("lokyr.bash").is_file());
    assert_eq!(taken(&told).files, Removal::Failed);
    // Once they may be written, all gone.
    let told = host.remove(sh, &[]);
    assert!(taken(&told).whole(), "{told}");
    assert!(!host.file(".bashrc").exists() && !host.file(".bash_profile").exists());
    assert!(!host.home.join(".local/share/lokyr").exists());
}

#[test]
fn a_startup_file_whose_write_fails_keeps_its_lines_whole_beside_it() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-cut", &["bash"]);
    std::fs::write(host.file(".bashrc"), "alias ll='ls -l'\n").unwrap();
    host.install(sh, &[]);
    let home = host.home.display();
    // A write in place that fails: the whole put in the file's place.
    let told = host.failing(&["cat"], || host.remove(sh, &[]));
    assert!(
        told.contains(&format!("lokyr-remove bash removed {home}/.bashrc\n")),
        "{told}"
    );
    assert_eq!(host.text(".bashrc"), "alias ll='ls -l'\n");
    assert_eq!(host.parts(), Vec::<PathBuf>::new());
    assert!(taken(&told).whole(), "{told}");
    // Of neither: the file as the write left it, its lines whole beside
    // it, told.
    host.install(sh, &[]);
    let told = host.failing(&["cat", "mv"], || host.remove(sh, &[]));
    let parts = host.parts();
    let [part] = parts.as_slice() else {
        panic!("{parts:?}: {told}");
    };
    let named = part.display().to_string();
    assert!(named.starts_with(&format!("{home}/.bashrc.")), "{named}");
    assert!(
        told.contains(&format!("lokyr-remove bash cut {named}\n")),
        "{told}"
    );
    assert_eq!(std::fs::read_to_string(part).unwrap(), "alias ll='ls -l'\n");
    let end = Removed::of(Some(0), &told);
    assert!(
        taken(&told).startups.contains(&Unloaded {
            shell: Shell::Bash,
            file: Some(named),
            end: Unload::Cut,
        }),
        "{told}"
    );
    assert!(!taken(&told).whole());
    assert_eq!((end.kept(), end.status()), (Some(Kept::Told), 1));
}

#[test]
fn an_entry_that_stays_on_the_host_is_told_kept() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-entry", &[]);
    // A name of the entry that is a folder, which no removal takes.
    let held = host.root.join("terminfo/6c/lokyr");
    std::fs::create_dir_all(held.join("inside")).unwrap();
    let told = host.remove(sh, &[]);
    assert!(told.starts_with("lokyr-remove entry kept\n"), "{told}");
    let end = Removed::of(Some(0), &told);
    assert_eq!(taken(&told).entry, Removal::Failed);
    assert_eq!(
        (end.kept(), end.status()),
        (Some(Kept::Installed(ENTRY_ALONE)), 1)
    );
    std::fs::remove_dir_all(held).unwrap();
    // The system's own, which the removal does not touch: told kept too.
    let system = host.root.join("system");
    let mut tic = Command::new(found("tic"))
        .args(["-x", "-o"])
        .arg(&system)
        .arg("-")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    {
        use std::io::Write;
        let mut input = tic.stdin.take().unwrap();
        input
            .write_all(lokyr_vt_core::TERMINFO_SOURCE.as_bytes())
            .unwrap();
    }
    assert!(tic.wait().unwrap().success());
    let system_dirs = [
        ("TERMINFO", ""),
        ("TERMINFO_DIRS", system.to_str().unwrap()),
    ];
    let told = host.remove(sh, &system_dirs);
    assert!(told.starts_with("lokyr-remove entry kept\n"), "{told}");
    assert!(system.read_dir().unwrap().next().is_some());
    // Without it, none.
    let told = host.remove(sh, &[("TERMINFO", "")]);
    assert!(told.starts_with("lokyr-remove entry absent\n"), "{told}");
}

#[test]
fn the_entry_goes_from_the_home_s_terminfo_of_either_layout_and_the_folders_that_it_leaves_empty() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-home-entry", &[]);
    let terminfo = host.home.join(".terminfo");
    let other = terminfo.join("x/xterm-other");
    // Both layouts' files of both names, beside another terminal's entry.
    for name in ["78/xterm-lokyr", "6c/lokyr", "x/xterm-lokyr", "l/lokyr"] {
        let file = terminfo.join(name);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, "entry").unwrap();
    }
    std::fs::write(&other, "other").unwrap();
    let no_terminfo = [("TERMINFO", "")];
    let told = host.remove(sh, &no_terminfo);
    assert!(told.starts_with("lokyr-remove entry removed\n"), "{told}");
    assert_eq!(host.entries(), Vec::<PathBuf>::new());
    for folder in ["78", "6c", "l"] {
        assert!(!terminfo.join(folder).exists(), "{folder}");
    }
    assert_eq!(std::fs::read_to_string(&other).unwrap(), "other");
    // Of no other entry, the home's `.terminfo` goes too.
    std::fs::remove_file(&other).unwrap();
    std::fs::write(terminfo.join("x/xterm-lokyr"), "entry").unwrap();
    let told = host.remove(sh, &no_terminfo);
    assert!(told.starts_with("lokyr-remove entry removed\n"), "{told}");
    assert!(!terminfo.exists());
}

#[test]
fn a_removal_takes_the_files_of_the_folders_that_their_paths_name() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-folders", &["zsh", "fish"]);
    let (data, config) = (host.root.join("data 'x'"), host.root.join("conf 'y'"));
    let own = [
        ("XDG_DATA_HOME", data.to_str().unwrap()),
        ("XDG_CONFIG_HOME", config.to_str().unwrap()),
    ];
    host.install(sh, &own);
    let (folder, fish) = (
        data.join("lokyr/shell-integration"),
        config.join("fish/conf.d/lokyr.fish"),
    );
    assert!(folder.join("lokyr.zsh").is_file() && fish.is_file());
    let told = host.remove(sh, &own);
    assert!(
        told.contains(&format!(
            "lokyr-remove files removed {}\n",
            folder.display()
        )),
        "{told}"
    );
    assert!(
        told.contains(&format!("lokyr-remove fish removed {}\n", fish.display())),
        "{told}"
    );
    assert!(!data.join("lokyr").exists() && data.is_dir());
    assert!(!fish.exists() && fish.parent().unwrap().is_dir());
    assert!(taken(&told).whole());
    // Relative ones are none: the home's.
    host.install(sh, &[]);
    let relative = [
        ("XDG_DATA_HOME", "relative/data"),
        ("XDG_CONFIG_HOME", "relative/config"),
    ];
    let told = host.remove(sh, &relative);
    assert!(told.contains(&format!(
        "lokyr-remove files removed {}\n",
        host.folder().display()
    )));
    assert!(told.contains(&format!(
        "lokyr-remove fish removed {}\n",
        host.fish().display()
    )));
    assert!(!host.root.join("relative").exists());
    // A home that no absolute path names, or of a line feed: nothing found,
    // nothing taken, told so.
    host.install(sh, &[]);
    for home in ["relative-home", "/tmp/a\nlokyr-remove done"] {
        let told = host.remove(sh, &[("HOME", home)]);
        assert_eq!(
            told, "lokyr-remove home failed\nlokyr-remove done\n",
            "{home:?}"
        );
        assert_eq!(Removed::of(Some(0), &told), Removed::Failed);
        assert!(host.folder().join("lokyr.zsh").is_file() && host.fish().is_file());
        assert!(host.text(".zshrc").contains(MARK));
    }
}

#[test]
fn a_startup_file_that_sh_e_reads_goes_on_past_the_lines() {
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("errexit-{at}"), &["zsh", "bash"]);
        std::fs::write(host.file(".profile"), "export MINE=1\n").unwrap();
        host.install(sh, &[]);
        // Each line the last of its file, of no file of the integration's
        // that it loads, as a shell that is not bash reads bash's: a
        // script of `sh -e` that reads the file goes on past it.
        std::fs::remove_dir_all(host.folder()).unwrap();
        let zsh = Path::new("/bin/zsh");
        let readers = [(sh.as_path(), ".zshrc"), (sh, ".bashrc"), (sh, ".profile")]
            .into_iter()
            .chain(zsh.is_file().then_some((zsh, ".zshrc")));
        for (reader, name) in readers {
            assert!(host.text(name).ends_with(&format!("{MARK}\n")), "{name}");
            let output = Command::new(reader)
                .env_clear()
                .env("HOME", &host.home)
                .env("PATH", &host.programs)
                .args(["-ec", &format!(". \"$HOME\"/{name}; echo past")])
                .output()
                .unwrap();
            assert_eq!(
                (
                    output.status.code(),
                    String::from_utf8_lossy(&output.stdout)
                ),
                (Some(0), "past\n".into()),
                "{reader:?} {name}: {output:?}"
            );
        }
    }
}

#[test]
fn an_earlier_install_s_line_is_updated_in_its_place_of_its_line_end() {
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("update-{at}"), &["zsh", "bash"]);
        let (bash, old_bash) = (Host::line("lokyr.bash"), Host::old_line("lokyr.bash"));
        // A `.bashrc` of the old line amid the user's, a `.profile` of
        // another system's line ends and the old line twice, and a
        // `.zshrc` that is a link of a mode of its own.
        std::fs::write(host.file(".bashrc"), format!("a\n{old_bash}\nb\n")).unwrap();
        std::fs::write(
            host.file(".profile"),
            format!("p\r\n{old_bash}\r\nq\r\n{old_bash}\r\n"),
        )
        .unwrap();
        let zshrc = host.root.join("dotfiles-zshrc");
        std::fs::write(&zshrc, format!("z\n{}\n", Host::old_line("lokyr.zsh"))).unwrap();
        std::fs::set_permissions(&zshrc, std::fs::Permissions::from_mode(0o640)).unwrap();
        std::os::unix::fs::symlink(&zshrc, host.file(".zshrc")).unwrap();
        let told = host.install(sh, &[]);
        let home = host.home.display();
        for line in [
            format!("lokyr-install zsh updated {home}/.zshrc\n"),
            format!("lokyr-install bash updated {home}/.bashrc\n"),
            format!("lokyr-install bash updated {home}/.profile\n"),
        ] {
            assert!(told.contains(&line), "{sh:?}: {told}");
        }
        assert_eq!(host.text(".bashrc"), format!("a\n{bash}\nb\n"), "{sh:?}");
        assert_eq!(
            host.text(".profile"),
            format!("p\r\n{bash}\r\nq\r\n"),
            "{sh:?}"
        );
        let link = std::fs::symlink_metadata(host.file(".zshrc")).unwrap();
        assert!(link.file_type().is_symlink(), "{sh:?}");
        assert_eq!(
            std::fs::read_to_string(&zshrc).unwrap(),
            format!("z\n{}\n", Host::line("lokyr.zsh"))
        );
        let mode = std::fs::metadata(&zshrc).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o640, "{sh:?}");
        assert_eq!(host.parts(), Vec::<PathBuf>::new(), "{sh:?}");
        // Read as it tells it: the whole integration in, of this build's
        // number.
        let end = Ended::of(Some(0), &told);
        let updated = end
            .shells
            .as_ref()
            .unwrap()
            .startups
            .iter()
            .filter(|startup| startup.sourcing == Sourcing::Updated)
            .count();
        assert_eq!(updated, 3, "{sh:?}: {told}");
        assert_eq!(
            (end.kept(), end.status()),
            (Some(Kept::Installed(INTEGRATION)), 0)
        );
        // Again: each line there already, of its line end too.
        let again = host.install(sh, &[]);
        for name in [".zshrc", ".bashrc", ".profile"] {
            assert!(
                again.contains(&format!("already {home}/{name}\n")),
                "{sh:?}: {again}"
            );
        }
        assert_eq!(
            host.text(".profile"),
            format!("p\r\n{bash}\r\nq\r\n"),
            "{sh:?}"
        );
    }
}

#[test]
fn zsh_s_line_goes_into_the_folder_that_zsh_s_own_startup_names() {
    let zsh = Path::new("/bin/zsh");
    if !zsh.is_file() {
        eprintln!("no zsh here");
        return;
    }
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("zdotdir-{at}"), &[]);
        std::os::unix::fs::symlink(zsh, host.programs.join("zsh")).unwrap();
        // A `.zshenv` that names zsh's folder, and prints of no line feed.
        let zdot = host.home.join("zsh 'dot'");
        std::fs::create_dir(&zdot).unwrap();
        std::fs::write(
            host.file(".zshenv"),
            "ZDOTDIR=\"$HOME/zsh 'dot'\"\nprintf 'hello from zshenv'\n",
        )
        .unwrap();
        // An earlier install's line in the home's `.zshrc`, which zsh
        // does not read.
        std::fs::write(
            host.file(".zshrc"),
            format!("h\n\n{}\n", Host::old_line("lokyr.zsh")),
        )
        .unwrap();
        let told = host.install(sh, &[]);
        assert!(
            told.contains(&format!(
                "lokyr-install zsh added {}/.zshrc\n",
                zdot.display()
            )),
            "{sh:?}: {told}"
        );
        assert_eq!(
            std::fs::read_to_string(zdot.join(".zshrc")).unwrap(),
            format!("{MADE}\n{}\n", Host::line("lokyr.zsh"))
        );
        // The removal takes both away.
        let told = host.remove(sh, &[]);
        let home = host.home.display();
        for line in [
            format!("lokyr-remove zsh removed {}/.zshrc\n", zdot.display()),
            format!("lokyr-remove zsh removed {home}/.zshrc\n"),
        ] {
            assert!(told.contains(&line), "{sh:?}: {told}");
        }
        assert!(!zdot.join(".zshrc").exists(), "{sh:?}");
        assert_eq!(host.text(".zshrc"), "h\n", "{sh:?}");
    }
}

#[test]
fn a_removal_takes_the_lines_of_another_system_s_line_ends() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-crlf", &["bash"]);
    let (bash, old_bash) = (Host::line("lokyr.bash"), Host::old_line("lokyr.bash"));
    // The user's blank lines kept, at the end too, the one before each
    // marked line gone.
    std::fs::write(
        host.file(".bashrc"),
        format!("a\r\n\r\nc\r\n\r\n{bash}\r\nb\r\n\r\n{old_bash}\r\nd\r\n\r\n"),
    )
    .unwrap();
    std::fs::write(host.file(".profile"), "\r\n").unwrap();
    let told = host.remove(sh, &[]);
    let home = host.home.display();
    assert!(
        told.contains(&format!("lokyr-remove bash removed {home}/.bashrc\n")),
        "{told}"
    );
    assert_eq!(host.text(".bashrc"), "a\r\n\r\nc\r\nb\r\nd\r\n\r\n");
    // A file of a blank line alone, of no mark, as it was.
    assert_eq!(host.text(".profile"), "\r\n");
}

#[test]
fn what_a_host_s_startup_prints_of_no_line_feed_leaves_the_reports_whole() {
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("printed-{at}"), &["bash"]);
        // As a login shell whose startup file prints runs `sh`.
        let args = ["-c", "printf 'Welcome to the host'; exec sh"];
        let told = host.output(sh, &args, &ssh::install_script(), &[]);
        assert!(told.starts_with("Welcome to the host\n"), "{sh:?}: {told}");
        let end = Ended::of(Some(0), &told);
        assert_eq!(end.entry, Install::Installed, "{sh:?}: {told}");
        assert_eq!(
            (end.kept(), end.status()),
            (Some(Kept::Installed(INTEGRATION)), 0),
            "{sh:?}: {told}"
        );
        let told = host.output(sh, &args, ssh::remove_script(), &[]);
        assert!(told.starts_with("Welcome to the host\n"), "{sh:?}: {told}");
        let taken = taken(&told);
        assert!(taken.whole() && !taken.nothing(), "{sh:?}: {told}");
        assert_eq!(taken.entry, Removal::Removed, "{sh:?}: {told}");
    }
}

#[test]
fn an_empty_startup_file_and_a_fish_file_of_the_user_s_stay_theirs() {
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("theirs-{at}"), &["zsh", "bash", "fish"]);
        // An empty `.zshrc`, as against zsh's wizard for new users, an
        // empty `.bash_profile`, which bash reads before `.profile`, and a
        // `lokyr.fish` of the user's own; no `.bashrc`.
        std::fs::write(host.file(".zshrc"), "").unwrap();
        std::fs::write(host.file(".bash_profile"), "").unwrap();
        std::fs::write(host.file(".profile"), "export P=1\n").unwrap();
        std::fs::create_dir_all(host.fish().parent().unwrap()).unwrap();
        std::fs::write(host.fish(), "set -g mine 1\n").unwrap();
        let told = host.install(sh, &[]);
        let home = host.home.display();
        let fish = host.fish().display().to_string();
        for line in [
            format!("lokyr-install zsh added {home}/.zshrc\n"),
            format!("lokyr-install bash added {home}/.bashrc\n"),
            format!("lokyr-install bash added {home}/.bash_profile\n"),
            format!("lokyr-install fish theirs {fish}\n"),
        ] {
            assert!(told.contains(&line), "{sh:?}: {told}");
        }
        let (zsh, bash) = (Host::line("lokyr.zsh"), Host::line("lokyr.bash"));
        assert_eq!(host.text(".zshrc"), format!("{zsh}\n"), "{sh:?}");
        assert_eq!(host.text(".bash_profile"), format!("{bash}\n"));
        assert_eq!(host.text(".bashrc"), format!("{MADE}\n{bash}\n"));
        assert_eq!(
            host.text(".config/fish/conf.d/lokyr.fish"),
            "set -g mine 1\n"
        );
        // fish loads nothing of Lokyr's: the integration not whole.
        let end = Ended::of(Some(0), &told);
        let shells = end.shells.clone().unwrap();
        assert!(shells.startups.contains(&Startup {
            shell: Shell::Fish,
            file: Some(fish.clone()),
            sourcing: Sourcing::Theirs,
        }));
        assert!(!shells.whole());
        assert_eq!(
            (end.kept(), end.status()),
            (Some(Kept::Installed(ENTRY_ALONE)), 1)
        );
        // The removal: the user's files as they were, empty ones too, the
        // file that the install made gone, the user's fish file kept and
        // told nothing of.
        let told = host.remove(sh, &[]);
        for line in [
            format!("lokyr-remove zsh removed {home}/.zshrc\n"),
            format!("lokyr-remove bash removed {home}/.bashrc\n"),
            format!("lokyr-remove bash removed {home}/.bash_profile\n"),
        ] {
            assert!(told.contains(&line), "{sh:?}: {told}");
        }
        assert!(!told.contains("lokyr-remove fish"), "{sh:?}: {told}");
        assert_eq!(host.text(".zshrc"), "", "{sh:?}");
        assert_eq!(host.text(".bash_profile"), "");
        assert_eq!(host.text(".profile"), "export P=1\n");
        assert!(!host.file(".bashrc").exists(), "{sh:?}");
        assert_eq!(
            host.text(".config/fish/conf.d/lokyr.fish"),
            "set -g mine 1\n"
        );
        assert!(taken(&told).whole(), "{told}");
        // A file that the install made, of the user's lines since: their
        // lines alone stay.
        host.install(sh, &[]);
        let bashrc = format!("{}alias ll='ls -l'\n", host.text(".bashrc"));
        std::fs::write(host.file(".bashrc"), bashrc).unwrap();
        host.remove(sh, &[]);
        assert_eq!(host.text(".bashrc"), "alias ll='ls -l'\n", "{sh:?}");
    }
}

#[test]
fn fish_s_file_of_an_earlier_install_of_no_mark_is_lokyr_s_own() {
    // The first line that an earlier install wrote, before the mark.
    let earlier = "# Lokyr's shell integration for fish on a host, which Lokyr's install put\n\
                   # in the user's conf.d, which fish reads by itself\n\
                   function __lokyr_mark_prompt; end\n";
    for (at, sh) in shells().iter().enumerate() {
        let host = Host::of(&format!("earlier-fish-{at}"), &["fish"]);
        let fish = host.fish().display().to_string();
        std::fs::create_dir_all(host.fish().parent().unwrap()).unwrap();
        // The install updates it…
        std::fs::write(host.fish(), earlier).unwrap();
        let told = host.install(sh, &[]);
        assert!(
            told.contains(&format!("lokyr-install fish added {fish}\n")),
            "{sh:?}: {told}"
        );
        let written = host.text(".config/fish/conf.d/lokyr.fish");
        assert!(written.starts_with("# lokyr-shell-integration"), "{sh:?}");
        // …and the removal takes it away, of an install of before the
        // update too.
        std::fs::write(host.fish(), earlier).unwrap();
        let told = host.remove(sh, &[]);
        assert!(
            told.contains(&format!("lokyr-remove fish removed {fish}\n")),
            "{sh:?}: {told}"
        );
        assert!(!host.fish().exists(), "{sh:?}");
    }
}

#[test]
fn the_entry_goes_into_the_home_s_terminfo_whoever_runs_tic() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("terminfo-home", &[]);
    // A `tic` that writes the system's folder where no TERMINFO names
    // another, as root's does.
    let system = host.root.join("system");
    std::fs::create_dir(&system).unwrap();
    let tic = host.programs.join("tic");
    std::fs::remove_file(&tic).unwrap();
    std::fs::write(
        &tic,
        format!(
            "#!/bin/sh\nif [ -n \"${{TERMINFO-}}\" ]; then exec '{real}' \"$@\"; fi\n\
             exec '{real}' -o '{system}' \"$@\"\n",
            real = found("tic").display(),
            system = system.display()
        ),
    )
    .unwrap();
    std::fs::set_permissions(&tic, std::fs::Permissions::from_mode(0o755)).unwrap();
    let told = host.install(sh, &[("TERMINFO", "")]);
    assert!(
        told.starts_with("lokyr-install entry installed\n"),
        "{told}"
    );
    let entries = host.entries();
    assert!(!entries.is_empty(), "{told}");
    assert!(
        entries
            .iter()
            .all(|entry| entry.starts_with(host.home.join(".terminfo"))),
        "{entries:?}"
    );
    assert!(system.read_dir().unwrap().next().is_none());
    // The removal finds it there.
    let told = host.remove(sh, &[("TERMINFO", "")]);
    assert!(told.starts_with("lokyr-remove entry removed\n"), "{told}");
    assert_eq!(host.entries(), Vec::<PathBuf>::new());
}

#[test]
fn a_startup_file_that_is_a_link_stays_one_whose_write_fails() {
    let sh = Path::new("/bin/sh");
    let host = Host::of("remove-link-cut", &["bash"]);
    let dotfiles = host.root.join("dotfiles");
    std::fs::create_dir(&dotfiles).unwrap();
    let target = dotfiles.join("bashrc");
    std::fs::write(&target, "alias ll='ls -l'\n").unwrap();
    std::os::unix::fs::symlink(&target, host.file(".bashrc")).unwrap();
    host.install(sh, &[]);
    // A write in place that fails, and a rename that would work: the link
    // stays one, its lines whole beside it, told.
    let told = host.failing(&["cat"], || host.remove(sh, &[]));
    let file = std::fs::symlink_metadata(host.file(".bashrc")).unwrap();
    assert!(file.file_type().is_symlink(), "{told}");
    let parts = host.parts();
    let [part] = parts.as_slice() else {
        panic!("{parts:?}: {told}");
    };
    let named = part.display().to_string();
    assert!(
        told.contains(&format!("lokyr-remove bash cut {named}\n")),
        "{told}"
    );
    assert_eq!(std::fs::read_to_string(part).unwrap(), "alias ll='ls -l'\n");
}
