//! The shells' integration, of each shell that the machine has: zsh, bash
//! and fish started in a PTY load it, the user's own files too, of a home
//! of the test's, and tell OSC 133's marks and OSC 7's folder.

use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::mpsc;
use std::time::Duration;

use lokyr_pty::{Options, Program, Pty, PtyWriter, spawn};

/// The scripts, as the source tree has them.
fn scripts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("shell-integration")
}

/// A home of the test's, made anew, of `files`, each of its path in it and
/// its text, and a folder of a space in its name.
fn home(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let root = std::env::temp_dir().join(format!("lokyr-shells-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    std::fs::create_dir_all(root.join("a b")).unwrap();
    for (path, text) in files {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
    std::fs::canonicalize(root).unwrap()
}

/// The variable `name` as the test's own environment has it, which the
/// programs inherit as a user's terminal hands it on, as an editor's that
/// integrates its own shell sets it; `none` if it is not there.
fn inherited(name: &str, none: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| none.to_owned())
}

/// The first of `paths` that is there.
fn found(paths: &[&str]) -> Option<PathBuf> {
    paths.iter().map(PathBuf::from).find(|path| path.is_file())
}

/// What a shell writes, read on a thread of its own; the terminal's
/// answer to its query of the primary device attributes, which fish waits
/// for before its prompt, is written back.
struct Shell {
    pty: Pty,
    writer: PtyWriter,
    chunks: mpsc::Receiver<Vec<u8>>,
    text: String,
    /// Where the text of the last line typed starts.
    from: usize,
}

impl Shell {
    /// The shell at `path`, of the integration, in `home`, its folder too.
    fn start(path: &Path, home: &Path) -> Self {
        Self::of(path, home, true)
    }

    /// The shell at `path`, without the integration, in `home`.
    fn plain(path: &Path, home: &Path) -> Self {
        Self::of(path, home, false)
    }

    fn of(path: &Path, home: &Path, integrated: bool) -> Self {
        let mut options = Options::new(
            Program::command(path, Vec::<String>::new()),
            "xterm-256color",
        );
        options.shell_integration = integrated.then(scripts);
        Self::of_options(options, home)
    }

    /// The shell at `path`, of the integration, in a home of
    /// [`ssh_home`]: of the terminal's own `TERM` and entry, the app's
    /// resources beside its fake command, and its fake `ssh` first in
    /// `PATH`.
    fn of_ssh(path: &Path, home: &Path) -> Self {
        let mut options = Options::new(Program::command(path, Vec::<String>::new()), "xterm-lokyr");
        options.shell_integration = Some(scripts());
        options.terminfo_dir = Some(home.join("terminfo"));
        options.resources_dir = Some(home.join("app").join("Resources"));
        let path = format!(
            "{}:{}",
            home.join("bin").display(),
            inherited("PATH", "/usr/bin:/bin")
        );
        options.env.push(("PATH".into(), path.into()));
        Self::of_options(options, home)
    }

    fn of_options(mut options: Options, home: &Path) -> Self {
        options.working_directory = Some(home.to_owned());
        options.env.extend([
            ("HOME".into(), home.into()),
            ("BASH_SILENCE_DEPRECATION_WARNING".into(), "1".into()),
            ("ZDOTDIR".into(), home.into()),
        ]);
        let pty = spawn(&options).unwrap();
        let mut reader = pty.reader().unwrap();
        let mut answer = pty.writer().unwrap();
        let (sender, chunks) = mpsc::channel();
        std::thread::spawn(move || {
            let mut buffer = [0; 4096];
            while let Ok(n @ 1..) = reader.read(&mut buffer) {
                if buffer[..n]
                    .windows(4)
                    .any(|query| query == b"\x1b[0c" || query == b"\x1b[c\x1b")
                {
                    let _ = answer.write_all(b"\x1b[?62;22c");
                }
                if sender.send(buffer[..n].to_vec()).is_err() {
                    break;
                }
            }
        });
        let writer = pty.writer().unwrap();
        Self {
            pty,
            writer,
            chunks,
            text: String::new(),
            from: 0,
        }
    }

    /// The option of the shell's token, as its integration's marks tell it.
    fn told(&self) -> String {
        format!(";lokyr_token={}", self.pty.shell_token().unwrap())
    }

    /// Everything read since the last line typed, until `needle` came.
    fn until(&mut self, needle: &str) -> &str {
        while !self.text[self.from..].contains(needle) {
            match self.chunks.recv_timeout(Duration::from_secs(10)) {
                Ok(chunk) => self.text.push_str(&String::from_utf8_lossy(&chunk)),
                Err(_) => panic!("{needle:?} never came, after {:?}", &self.text[self.from..]),
            }
        }
        &self.text[self.from..]
    }

    /// Everything read since the last line typed or the last `through`, up
    /// to `needle`'s end, past which the next look starts.
    fn through(&mut self, needle: &str) -> String {
        self.until(needle);
        let at = self.from + self.text[self.from..].find(needle).unwrap_or(0) + needle.len();
        let text = self.text[self.from..at].to_owned();
        self.from = at;
        text
    }

    /// Types `line` and Return, past what came before.
    fn run(&mut self, line: &str) {
        self.press(line.as_bytes());
        self.writer.write_all(b"\r").unwrap();
    }

    /// Types `keys`, past what came before.
    fn press(&mut self, keys: &[u8]) {
        self.from = self.text.len();
        self.writer.write_all(keys).unwrap();
    }
}

/// This machine's name, as the shells' URLs of OSC 7 give it.
fn host() -> String {
    lokyr_pty::host_name()
}

/// The marks of a command that ended of `status`, then of the next prompt,
/// in `folder`, its URL's, are in `text`, in their order.
fn marks_in_order(text: &str, status: i32, folder: &str) {
    let marks = [
        "\x1b]133;C".to_owned(),
        format!("\x1b]133;D;{status}"),
        format!("\x1b]7;file://{}{folder}", host()),
        "\x1b]133;A".to_owned(),
        "\x1b]133;B".to_owned(),
    ];
    let mut at = 0;
    for mark in &marks {
        let Some(found) = text[at..].find(mark.as_str()) else {
            panic!("{mark:?} after {at} in {text:?}");
        };
        at += found + mark.len();
    }
}

/// `folder`'s path as a `file` URL's, its space escaped.
fn url_path(folder: &Path) -> String {
    folder.display().to_string().replace(' ', "%20")
}

#[test]
fn zsh_loads_the_integration_after_the_user_s_own_files() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        eprintln!("no zsh here");
        return;
    };
    // The user's files: a variable, an alias, and a theme's hook that sets
    // the prompt anew before each.
    let home = home(
        "zsh",
        &[
            (".zshenv", "export FROM_ZSHENV=env-read\n"),
            (
                ".zshrc",
                "alias hello='echo from-rc'\nprecmd() { PS1='theme> ' }\n",
            ),
        ],
    );
    let mut shell = Shell::start(&zsh, &home);
    shell.until("theme> ");
    shell.run("echo $FROM_ZSHENV; hello; echo ${LOKYR_ZSH_ZDOTDIR-none} $ZDOTDIR; false");
    shell.until("from-rc");
    let text = shell.until("\x1b]133;D;1").to_owned();
    assert!(text.contains("env-read"), "{text:?}");
    // The user's own ZDOTDIR back, as the test gave it.
    assert!(
        text.contains(&format!("none {}", home.display())),
        "{text:?}"
    );
    let text = shell.until("theme> \x1b]133;B").to_owned();
    marks_in_order(&text, 1, &url_path(&home));
    // A folder of a space, escaped in its URL.
    shell.run("cd 'a b'");
    let folder = url_path(&home.join("a b"));
    shell.until(&format!("\x1b]7;file://{}{folder}\x07", host()));
}

#[test]
fn zsh_tells_each_command_s_line_with_its_output_s_mark() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        eprintln!("no zsh here");
        return;
    };
    // A right prompt, which the row shares with the line.
    let home = home(
        "zsh-line",
        &[(".zshrc", "PS1='line> '\nRPROMPT='~/src 10:32'\n")],
    );
    let mut shell = Shell::start(&zsh, &home);
    shell.until("line> ");
    shell.run("echo é  x%y");
    // Its bytes but letters, digits and `/._~-` escaped, of UTF-8.
    let told = shell.told();
    shell.until(&format!(
        "\x1b]133;C;cmdline_url=echo%20%C3%A9%20%20x%25y{told}\x07"
    ));
    shell.until("\x1b]133;D;0");
}

#[test]
fn zsh_tells_the_line_that_runs_where_a_history_hook_leaves_the_typed_one_empty() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        eprintln!("no zsh here");
        return;
    };
    // A history list of its own from the first prompt, and a hook that
    // adds each line to the history, then switches the list, as Oh My
    // Zsh's per-directory-history does of `share_history`, which leaves
    // preexec's first argument empty past the first command.
    let home = home(
        "zsh-history-hook",
        &[(
            ".zshrc",
            concat!(
                "PS1='hook> '\nHISTSIZE=100\nSAVEHIST=100\nHISTFILE=\"$HOME/history\"\n",
                "setopt share_history\nautoload -U add-zsh-hook\n",
                "first() { fc -p \"$HOME/other\"; add-zsh-hook -d precmd first }\n",
                "add-zsh-hook precmd first\n",
                "switch() {\n  print -Sr -- \"${1%%$'\\n'}\"\n  fc -AI \"$HISTFILE\"\n",
                "  fc -AI \"$HOME/other\"\n  fc -p \"$HOME/other\"\n}\n",
                "add-zsh-hook zshaddhistory switch\n",
                "probe() { [[ -z $1 ]] && print -r -- first-left-empty }\n",
                "add-zsh-hook preexec probe\n",
            ),
        )],
    );
    let mut shell = Shell::start(&zsh, &home);
    shell.until("hook> ");
    shell.run("true");
    shell.until("\x1b]133;D;0");
    shell.until("hook> ");
    // A command of two lines, whole, as zsh writes the text that runs.
    shell.run("for word in one two");
    shell.run("do echo $word; done");
    shell.until("first-left-empty");
    let told = shell.told();
    shell.until(&format!(
        "\x1b]133;C;cmdline_url={}{told}\x07",
        "for%20word%20in%20one%20two%0Ado%0A%09echo%20%24word%0Adone",
    ));
    shell.until("\x1b]133;D;0");
}

#[test]
fn bash_reads_the_user_s_files_out_of_posix_mode_and_marks_its_prompts() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    // An interactive bash that is no login shell reads `.bashrc`, of a
    // prompt command of the user's, which ends with a comment.
    let home = home(
        "bash",
        &[(
            ".bashrc",
            "PS1='bash> '\nalias hello='echo from-rc'\nPROMPT_COMMAND='USER_PROMPT=yes # a comment'\n",
        )],
    );
    let mut shell = Shell::start(&bash, &home);
    shell.until("bash> ");
    shell.run("hello; set -o | grep '^posix'; echo \"${ENV-unset}\" $USER_PROMPT; false");
    shell.until("from-rc");
    let text = shell.until("\x1b]133;D;1").to_owned();
    // Out of POSIX mode, as the user's bash is.
    let posix = text
        .split("\r\n")
        .find(|line| line.starts_with("posix"))
        .unwrap_or_default();
    assert!(posix.ends_with("off"), "{text:?}");
    // The user's own `ENV`, if any, given back.
    let env = inherited("ENV", "unset");
    assert!(text.contains(&format!("{env} yes")), "{text:?}");
    let text = shell.until("bash> \x1b]133;B").to_owned();
    marks_in_order(&text, 1, &url_path(&home));
    shell.run("cd 'a b'");
    let folder = url_path(&home.join("a b"));
    shell.until(&format!("\x1b]7;file://{}{folder}\x07", host()));
}

/// A bash of 4 or later: macOS's own, 3.2, gets no integration.
fn modern_bash() -> Option<PathBuf> {
    found(if cfg!(target_os = "macos") {
        &["/opt/homebrew/bin/bash", "/usr/local/bin/bash"]
    } else {
        &["/bin/bash", "/usr/bin/bash"]
    })
}

#[test]
fn bash_keeps_its_last_argument_and_marks_no_widget_nor_empty_line() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    // A key's command, as fzf's, and the prompt's commands of an array.
    let home = home(
        "bash-widgets",
        &[(
            ".bashrc",
            "PS1='bash> '\nua() { :; }\nub() { :; }\nPROMPT_COMMAND=(ua ub)\n\
             bind -x '\"\\ew\": echo widget-ran'\n",
        )],
    );
    let mut shell = Shell::start(&bash, &home);
    shell.through("bash> \x1b]133;B");
    // `$_`, the last argument of the command before, as bash keeps it.
    shell.run("mkdir -p d1 && cd $_ && echo \"here=$PWD=\"");
    let text = shell.through("\x1b]133;D;0");
    assert!(text.contains("/d1="), "{text:?}");
    shell.through("bash> \x1b]133;B");
    shell.run("echo lastarg >/dev/null; echo \"last=$_=\"");
    let text = shell.through("\x1b]133;D;0");
    assert!(text.contains("last=lastarg="), "{text:?}");
    shell.through("bash> \x1b]133;B");
    // The widget, at the prompt, marks no command's output, nor the prompt
    // drawn again after it: of Alt-W, as macOS's terminal driver takes
    // Ctrl-T for its status.
    shell.press(b"\x1bw");
    shell.through("widget-ran");
    let text = shell.through("bash> \x1b]133;B");
    assert!(!text.contains("\x1b]133;C"), "{text:?}");
    // The command after it, of its marks in order, the prompt's commands
    // of the array before the prompt's.
    shell.run("false");
    let text = shell.through("bash> \x1b]133;B");
    assert_eq!(text.matches("\x1b]133;C").count(), 1, "{text:?}");
    marks_in_order(&text, 1, &url_path(&home.join("d1")));
    // An empty line, of no command: no output's mark, no end.
    shell.run("");
    let text = shell.through("bash> \x1b]133;B");
    assert!(
        !text.contains("\x1b]133;C") && !text.contains("\x1b]133;D"),
        "{text:?}"
    );
}

#[test]
fn bash_keeps_its_history_in_its_own_file_or_the_one_that_is_named() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    for (test, rc, named, file) in [
        ("default", "", None, ".bash_history"),
        ("named", "HISTFILE=\"$HOME/mine\"\n", None, "mine"),
        ("environment", "", Some(".sh_history"), ".sh_history"),
    ] {
        let rc = format!("PS1='kept> '\n{rc}");
        let home = home(
            &format!("bash-history-{test}"),
            &[(".bashrc", &rc), (file, "echo from-before\n")],
        );
        let mut options = Options::new(
            Program::command(&bash, Vec::<String>::new()),
            "xterm-256color",
        );
        options.shell_integration = Some(scripts());
        if let Some(named) = named {
            options
                .env
                .push(("HISTFILE".into(), home.join(named).into()));
        }
        let mut shell = Shell::of_options(options, &home);
        shell.until("kept> ");
        // What it kept before is there, and nothing of the way in stays.
        shell.run("history; echo \"way=${LOKYR_BASH_HISTFILE-none}\"");
        let text = shell.until("\x1b]133;D;0").to_owned();
        assert!(text.contains("echo from-before"), "{test}: {text:?}");
        assert!(text.contains("way=none"), "{test}: {text:?}");
        shell.run("echo \"file=$HISTFILE=\"");
        shell.until(&format!("file={}=", home.join(file).display()));
    }
}

#[test]
fn bash_marks_its_commands_beside_the_user_s_debug_trap() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    // A trap of the user's, as starship's, atuin's or bash-preexec's.
    let home = home(
        "bash-trap",
        &[(".bashrc", "PS1='bash> '\ntrap 'USER_TRAP=yes' DEBUG\n")],
    );
    let mut shell = Shell::start(&bash, &home);
    shell.until("bash> ");
    shell.run("false");
    let text = shell.until("bash> \x1b]133;B").to_owned();
    marks_in_order(&text, 1, &url_path(&home));
    shell.run("echo \"trap=$USER_TRAP=\"");
    let text = shell.until("\x1b]133;D;0").to_owned();
    assert!(text.contains("trap=yes="), "{text:?}");
}

#[test]
fn bash_marks_its_commands_under_the_user_s_set_u() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    // Of unset variables an error, as a strict `.bashrc` has it.
    let home = home("bash-nounset", &[(".bashrc", "PS1='bash> '\nset -u\n")]);
    let mut shell = Shell::start(&bash, &home);
    shell.until("bash> ");
    shell.run("false");
    let text = shell.until("bash> \x1b]133;B").to_owned();
    marks_in_order(&text, 1, &url_path(&home));
    shell.run("true");
    let text = shell.until("\x1b]133;D;0").to_owned();
    assert!(!text.contains("unbound variable"), "{text:?}");
}

#[test]
fn bash_s_options_and_traps_are_a_plain_bash_s() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    let home = home("bash-options", &[(".bashrc", "PS1='bash> '\n")]);
    let options = |mut shell: Shell, file: &str| {
        shell.until("bash> ");
        // The output's word made as it runs, which the line's echo is not.
        shell.run(&format!(
            "{{ shopt -p; set +o; trap -p; }} > {file}; echo done-$((40 + 2))"
        ));
        shell.until("done-42");
        std::fs::read_to_string(home.join(file)).unwrap()
    };
    let plain = options(Shell::plain(&bash, &home), "plain.txt");
    let integrated = options(Shell::start(&bash, &home), "integrated.txt");
    assert!(plain.contains("shopt"), "{plain:?}");
    assert_eq!(integrated, plain);
}

#[test]
fn fish_takes_the_folder_out_of_its_data_dirs_and_marks_its_prompts() {
    let Some(fish) = found(&[
        "/opt/homebrew/bin/fish",
        "/usr/local/bin/fish",
        "/usr/bin/fish",
    ]) else {
        eprintln!("no fish here");
        return;
    };
    let home = home(
        "fish",
        &[(
            ".config/fish/config.fish",
            "function fish_prompt; echo -n 'fish> '; end\nalias hello 'echo from-rc'\n",
        )],
    );
    let mut shell = Shell::start(&fish, &home);
    shell.until("fish> ");
    // Each word that the output tells made as it runs, which the line's
    // echo is not.
    shell.run(
        "hello; if set -q LOKYR_SHELL_INTEGRATION_XDG_DIR; or set -q LOKYR_SHELL_INTEGRATION_XDG_UNSET; \
         printf 'vars-%s\\n' left; else if set -q XDG_DATA_DIRS; \
         printf 'd%s:%s|\\n' irs (string join , $XDG_DATA_DIRS); else; printf 'none-%s\\n' set; end; false",
    );
    shell.until("from-rc");
    let text = shell.until("\x1b]133;D;1").to_owned();
    // The terminal's folder gone from the data's folders, its variables
    // too, and the data's folders none, as the test's own environment has
    // none.
    assert!(!text.contains("vars-left"), "{text:?}");
    if std::env::var_os("XDG_DATA_DIRS").is_none() {
        assert!(text.contains("none-set"), "{text:?}");
    } else {
        let dirs = text.split("dirs:").nth(1).unwrap_or_default();
        let dirs = dirs.split('|').next().unwrap_or_default();
        assert!(!dirs.is_empty(), "{text:?}");
        assert!(!dirs.contains("shell-integration"), "{dirs:?}");
    }
    let text = shell.until("fish> ").to_owned();
    marks_in_order(&text, 1, &url_path(&home));
    // One mark of each, not fish's and the integration's both.
    let prompt = text.split("\x1b]133;D;1").nth(1).unwrap_or_default();
    assert_eq!(prompt.matches("\x1b]133;A").count(), 1, "{prompt:?}");
}

#[test]
fn each_shell_tells_its_token_in_its_marks_and_so_does_one_started_again_in_its_place() {
    let shells = [
        found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]),
        modern_bash(),
        found(&[
            "/opt/homebrew/bin/fish",
            "/usr/local/bin/fish",
            "/usr/bin/fish",
        ]),
    ];
    // The marks of `text`, each of the token's option `told`: fish 4 and
    // later, which mark their prompts themselves, of a note before each.
    let check = |name: &str, prompt: &str, text: &str, told: &str| {
        if name == "fish" && text.contains("\x1b]133;A;click_events") {
            for text in [prompt, text] {
                let note = format!("\x1b]133;T{told}\x07");
                let at = text.find(&note).unwrap_or_else(|| panic!("{text:?}"));
                assert!(text[at..].contains("\x1b]133;A"), "{text:?}");
            }
        } else {
            for mark in ["A;cl=line", "B", "C", "D;0"] {
                let mark = format!("\x1b]133;{mark}");
                let at = text
                    .find(&mark)
                    .unwrap_or_else(|| panic!("{name}: {mark:?} in {text:?}"));
                assert!(
                    text[at..].split('\x07').next().unwrap().ends_with(told),
                    "{name}: {text:?}"
                );
            }
        }
    };
    let scripts = scripts();
    // Startup files that load the integration themselves, as the page tells
    // for a shell started from another, so that a shell started again by
    // `exec` loads it too.
    let zshrc = format!(
        "PS1=\"${{PROMPT_NAME:-shell}}> \"\nsource '{}'\n",
        scripts.join("zsh/lokyr-integration").display()
    );
    let bashrc = format!(
        "PS1=\"${{PROMPT_NAME:-shell}}> \"\nsource '{}'\n",
        scripts.join("bash/lokyr.bash").display()
    );
    let config_fish = format!(
        "set -q PROMPT_NAME; or set -g PROMPT_NAME shell\n\
         function fish_prompt; echo -n \"$PROMPT_NAME> \"; end\n\
         source '{}'\n",
        scripts
            .join("fish/vendor_conf.d/lokyr-shell-integration.fish")
            .display()
    );
    for path in shells.into_iter().flatten() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let home = home(
            &format!("token-{name}"),
            &[
                (".zshrc", &zshrc),
                (".bashrc", &bashrc),
                (".config/fish/config.fish", &config_fish),
            ],
        );
        let mut shell = Shell::start(&path, &home);
        let told = shell.told();
        let token = told.trim_start_matches(";lokyr_token=").to_owned();
        let prompt = shell.until("shell> ").to_owned();
        // The token stays in the environment, so a command reads it.
        shell.run("printenv LOKYR_SHELL_TOKEN");
        shell.until(&format!("{token}\r\n"));
        let text = shell.until("shell> ").to_owned();
        check(&name, &prompt, &text, &told);
        // A shell started again in its place, of the same process, tells it
        // too.
        shell.run(&format!(
            "export PROMPT_NAME=again; exec '{}'",
            path.display()
        ));
        let prompt = shell.until("again> ").to_owned();
        // A command whose line holds no output of its own: fish's arithmetic
        // is `math`.
        shell.run(if name == "fish" {
            "echo second-(math 6 '*' 7)"
        } else {
            "echo second-$((6 * 7))"
        });
        shell.until("second-42");
        let text = shell.until("again> ").to_owned();
        check(&name, &prompt, &text, &told);
    }
}

/// The note that the shell's integration tells of itself, `E`, in `text`:
/// its options past the token's.
fn note_of<'a>(text: &'a str, told: &str) -> &'a str {
    let start = format!("\x1b]133;E{told};");
    let at = text
        .find(&start)
        .unwrap_or_else(|| panic!("no note in {text:?}"));
    text[at + start.len()..].split('\x07').next().unwrap()
}

#[test]
fn each_shell_notes_its_history_and_its_folders_where_they_change() {
    let zsh = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]);
    for path in [zsh, modern_bash()].into_iter().flatten() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        // A nested shell of no name of its own, of the same files.
        let home = home(
            &format!("note-{name}"),
            &[
                (
                    ".zshrc",
                    "PS1='note> '\nHISTFILE=\"$HOME/a b/history\"\nPATH=\"/opt/x y:$PATH\"\n",
                ),
                (".bashrc", "PS1='note> '\nPATH=\"/opt/x y:$PATH\"\n"),
            ],
        );
        let mut shell = Shell::start(&path, &home);
        let told = shell.told();
        let first = note_of(shell.until("note> "), &told).to_owned();
        let pid = first.split(';').next().unwrap().to_owned();
        assert!(pid.starts_with("pid="), "{first:?}");
        let folder = url_path(&home);
        // The history of bash is its own, not the one of the POSIX mode
        // that it starts in.
        let history = if name == "zsh" {
            format!("{folder}/a%20b/history")
        } else {
            format!("{folder}/.bash_history")
        };
        assert!(
            first.starts_with(&format!(
                "{pid};shell={name};idle_escape=1;histfile_url={history};path_url=/opt/x%20y:"
            )),
            "{first:?}"
        );
        // Nothing changed: its process alone, and that zsh tells of the line
        // that it edits.
        let line = if name == "zsh" { ";line=" } else { "" };
        assert!(first.ends_with(line), "{first:?}");
        shell.run("true");
        assert_eq!(
            note_of(shell.until("note> \x1b]133;B"), &told),
            format!("{pid}{line}")
        );
        // Its folders changed: whole again.
        shell.run("PATH=\"/new:$PATH\"");
        let changed = note_of(shell.until("note> \x1b]133;B"), &told).to_owned();
        assert!(
            changed.contains(";path_url=/new:/opt/x%20y:"),
            "{changed:?}"
        );
        // A line that keeps no history.
        shell.run("unset HISTFILE");
        let none = note_of(shell.until("note> \x1b]133;B"), &told).to_owned();
        assert!(none.contains(";histfile_url=;path_url=/new:"), "{none:?}");
    }
}

#[test]
fn each_shell_notes_whether_escape_alone_does_nothing() {
    let zsh = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]);
    for path in [zsh, modern_bash()].into_iter().flatten() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let is_zsh = name == "zsh";
        let start = |vi: bool| {
            let zshrc = format!("PS1='esc> '\nbindkey -{}\n", if vi { 'v' } else { 'e' });
            let bashrc = format!("PS1='esc> '\nset -o {}\n", if vi { "vi" } else { "emacs" });
            let test = format!("escape-{name}-{vi}");
            let home = home(&test, &[(".zshrc", &zshrc), (".bashrc", &bashrc)]);
            let shell = Shell::start(&path, &home);
            let told = shell.told();
            (shell, told)
        };
        let prompt = "esc> \x1b]133;B";
        let idle = ";idle_escape=1;";
        let (mut shell, told) = start(true);
        let note = note_of(shell.until(prompt), &told).to_owned();
        assert!(note.contains(";shell="), "{note:?}");
        assert!(!note.contains(idle), "{note:?}");
        // The keys changed at the first prompt.
        shell.run(if is_zsh { "bindkey -e" } else { "set -o emacs" });
        let note = note_of(shell.until(prompt), &told).to_owned();
        assert!(note.contains(idle), "{note:?}");
        let (mut shell, told) = start(false);
        let note = note_of(shell.until(prompt), &told).to_owned();
        assert!(note.contains(idle), "{note:?}");
        // At a later one, zsh notes it once its line was in the command
        // mode.
        shell.run("true");
        shell.until(prompt);
        shell.run(if is_zsh { "bindkey -v" } else { "set -o vi" });
        let mut note = note_of(shell.until(prompt), &told).to_owned();
        if is_zsh {
            assert!(!note.contains(";shell="), "{note:?}");
            shell.press(b"\x1b");
            shell.until(";line=c");
            shell.press(b"i");
            shell.until(";line=\x07");
            shell.run("true");
            note = note_of(shell.until(prompt), &told).to_owned();
        }
        assert!(note.contains(";shell="), "{note:?}");
        assert!(!note.contains(idle), "{note:?}");
    }
}

#[test]
fn zsh_autosuggestions_rests_while_the_terminal_s_file_is_there() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        return;
    };
    let home = home("rest", &[(".zshrc", "PS1='shell> '\n")]);
    let file = home.join("a b").join("rest");
    let mut options = Options::new(
        Program::command(&zsh, Vec::<String>::new()),
        "xterm-256color",
    );
    options.shell_integration = Some(scripts());
    options.shell_suggestions = Some(file.clone());
    let mut shell = Shell::of_options(options, &home);
    shell.until("shell> ");
    // Whether the plugin's variable is set, and its value, past the prompt
    // that follows `line`.
    let mut after = |line: &str| {
        shell.run(line);
        shell.until("shell> ");
        shell.run("echo \"<${+_ZSH_AUTOSUGGEST_DISABLED}${_ZSH_AUTOSUGGEST_DISABLED-}>\"");
        let text = shell.until("shell> ").to_owned();
        let from = text.rfind('<').unwrap() + 1;
        text[from..].split('>').next().unwrap().to_owned()
    };
    assert_eq!(after(":"), "0");
    std::fs::write(&file, "").unwrap();
    assert_eq!(after(":"), "1lokyr");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(after(":"), "0");
    // One that the user turns on again stays on.
    std::fs::write(&file, "").unwrap();
    assert_eq!(after(":"), "1lokyr");
    assert_eq!(after("unset _ZSH_AUTOSUGGEST_DISABLED"), "0");
    std::fs::remove_file(&file).unwrap();
    // One that the user turned off stays off, past the file's end.
    assert_eq!(after("_ZSH_AUTOSUGGEST_DISABLED=mine"), "1mine");
    std::fs::write(&file, "").unwrap();
    assert_eq!(after(":"), "1mine");
    std::fs::remove_file(&file).unwrap();
    assert_eq!(after(":"), "1mine");
    // A shell of another terminal inside the pane keeps its own.
    std::fs::write(&file, "").unwrap();
    let inside = "unset _ZSH_AUTOSUGGEST_DISABLED; \
                  LOKYR_SHELL_SUGGESTIONS=\"/dev/none:${LOKYR_SHELL_SUGGESTIONS#*:}\"";
    assert_eq!(after(inside), "0");
}

#[test]
fn zsh_tells_its_completions_by_the_terminal_s_key_and_socket() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        return;
    };
    // Of its own completion system, which its files do not start, and whose
    // dump goes beside the socket.
    let rc = "PS1='tells> '\nbindkey -e\nunsetopt beep\n\
              greet() { : }\n_greet() { compadd -d '(the\\ first)' one; compadd -S = 'two x' }\n";
    let start = |test: &str, rc: &str| {
        let home = home(test, &[(".zshrc", rc)]);
        let mut options = Options::new(
            Program::command(&zsh, Vec::<String>::new()),
            "xterm-256color",
        );
        options.shell_integration = Some(scripts());
        // Short, as a socket's path is.
        let folder = std::env::temp_dir().join(format!("lokyr-c-{test}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&folder);
        std::fs::create_dir_all(&folder).unwrap();
        options.shell_completions = Some(folder.join("zsh"));
        (Shell::of_options(options, &home), folder)
    };
    let (mut shell, folder) = start("tells", rc);
    let told = shell.told();
    let note = note_of(shell.until("tells> \x1b]133;B"), &told).to_owned();
    assert!(
        note.contains(";shell=zsh;completes=1;idle_escape=1;"),
        "{note:?}"
    );
    let socket = std::os::unix::net::UnixListener::bind(folder.join("zsh")).unwrap();
    // Each ask's answer: the names of the shell's system as it starts, then
    // those of its own.
    let mut answer = |keys: &[u8]| {
        shell.press(keys);
        let mut bytes = Vec::new();
        let (mut stream, _) = socket.accept().unwrap();
        stream.read_to_end(&mut bytes).unwrap();
        String::from_utf8(bytes).unwrap()
    };
    let token = told.strip_prefix(";lokyr_token=").unwrap();
    let first = answer(b"compinit -D x\x1b[133~");
    assert!(
        first.starts_with(&format!("{token}\0compinit -D x\0x\0")),
        "{first:?}"
    );
    assert!(std::fs::read_dir(&folder).unwrap().any(|entry| {
        entry
            .unwrap()
            .file_name()
            .to_string_lossy()
            .starts_with("zcompdump-")
    }));
    shell.run("\x15autoload -Uz compinit && compinit -D && compdef _greet greet");
    shell.until("tells> \x1b]133;B");
    shell.press(b"greet \x1b[133~");
    let mut bytes = Vec::new();
    let (mut stream, _) = socket.accept().unwrap();
    stream.read_to_end(&mut bytes).unwrap();
    let fields = [
        &[token, "greet ", "", "1"][..],
        &["1", "0", "w", "1", "", "one", "one", "the first"],
        &["2", "0", "w", "0", "", "two\\ x=", "two x", ""],
        &[""],
    ]
    .concat();
    let expected: String = fields.iter().flat_map(|field| [field, "\0"]).collect();
    assert_eq!(String::from_utf8(bytes).unwrap(), expected);
    std::fs::remove_dir_all(&folder).unwrap();
    // A shell of another terminal inside the pane tells none.
    let inside = "LOKYR_SHELL_COMPLETIONS=\"/dev/none:${LOKYR_SHELL_COMPLETIONS#*:}\"\n";
    let (mut shell, folder) = start("inside", &format!("{rc}{inside}"));
    let told = shell.told();
    let note = note_of(shell.until("tells> \x1b]133;B"), &told).to_owned();
    assert!(
        note.contains(";shell=zsh;idle_escape=1;histfile_url=") && !note.contains("completes"),
        "{note:?}"
    );
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_shell_of_no_token_and_a_host_s_note_nothing() {
    let zsh = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]);
    for path in [zsh, modern_bash()].into_iter().flatten() {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let home = home(
            &format!("no-note-{name}"),
            &[
                (
                    ".zshrc",
                    "PS1='none> '\nunset LOKYR_SHELL_TOKEN _lokyr_token\n",
                ),
                (
                    ".bashrc",
                    "PS1='none> '\nunset LOKYR_SHELL_TOKEN _lokyr_token\n",
                ),
            ],
        );
        let mut shell = Shell::start(&path, &home);
        shell.until("none> \x1b]133;B");
        shell.run("true");
        let text = shell.until("none> \x1b]133;B");
        assert!(text.contains("\x1b]133;D;0"), "{text:?}");
        assert!(!text.contains("\x1b]133;E"), "{text:?}");
    }
    // What a host gets of the integration has no word of it.
    for script in [
        lokyr_pty::host_integration::zsh(),
        lokyr_pty::host_integration::bash(),
        lokyr_pty::host_integration::fish(),
    ] {
        assert!(!script.contains("133;E"), "{script}");
        assert!(!script.contains("_lokyr_note"), "{script}");
        assert!(!script.contains("_lokyr_spaced"), "{script}");
    }
}

#[test]
fn zsh_tells_a_line_s_first_space_that_its_options_take_away() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        eprintln!("no zsh here");
        return;
    };
    let home = home(
        "zsh-space",
        &[(
            ".zshrc",
            "PS1='space> '\nHISTSIZE=100\nsetopt hist_ignore_space hist_reduce_blanks\n",
        )],
    );
    let mut shell = Shell::start(&zsh, &home);
    let told = shell.told();
    shell.until("space> ");
    shell.run(" echo  a");
    shell.until(&format!("\x1b]133;C;cmdline_url=%20echo%20a{told}\x07"));
    shell.until("space> \x1b]133;B");
    // The next line's is its own.
    shell.run("echo b");
    shell.until(&format!("\x1b]133;C;cmdline_url=echo%20b{told}\x07"));
}

#[test]
fn a_shell_s_token_is_its_own_where_it_loads_the_integration_alone() {
    let shell = |args: &[&str], integrated: bool| {
        let mut options = Options::new(
            Program::command("/bin/sh", args.iter().copied()),
            "xterm-256color",
        );
        options.shell_integration = integrated.then(scripts);
        spawn(&options).unwrap().shell_token().map(str::to_owned)
    };
    let token = shell(&[], true).unwrap();
    assert_eq!(token.len(), 32);
    assert!(
        token.bytes().all(|byte| byte.is_ascii_hexdigit()),
        "{token}"
    );
    assert_ne!(shell(&[], true), Some(token));
    // A shell's command, or a shell where the integration is off.
    assert_eq!(shell(&["-c", "sleep 5"], true), None);
    assert_eq!(shell(&[], false), None);
}

#[test]
fn macos_s_own_bash_loads_nothing() {
    if !cfg!(target_os = "macos") {
        return;
    }
    let home = home("old-bash", &[(".bashrc", "PS1='old> '\n")]);
    let mut shell = Shell::start(Path::new("/bin/bash"), &home);
    shell.until("old> ");
    shell.run("echo \"${ENV-unset}\" \"${LOKYR_BASH_INJECT-unset}\"");
    let text = shell.until("old> ").to_owned();
    let expected = format!(
        "{} {}",
        inherited("ENV", "unset"),
        inherited("LOKYR_BASH_INJECT", "unset")
    );
    assert!(text.contains(&expected), "{text:?}");
    assert!(!shell.text.contains("\x1b]133;"), "{:?}", shell.text);
}

#[test]
fn macos_s_own_bash_marks_its_commands_of_the_script_that_its_files_load() {
    if !cfg!(target_os = "macos") {
        return;
    }
    // As the config's guide has a user of `/bin/bash` load it, whose 3.2
    // shows no PS0: the marks of the DEBUG trap.
    let script = scripts().join("bash").join("lokyr.bash");
    let rc = format!("PS1='old> '\nsource '{}'\n", script.display());
    let home = home("old-bash-sourced", &[(".bashrc", &rc)]);
    let mut shell = Shell::plain(Path::new("/bin/bash"), &home);
    shell.through("old> \x1b]133;B");
    shell.run("false");
    let text = shell.through("old> \x1b]133;B");
    marks_in_order(&text, 1, &url_path(&home));
    shell.run("echo lastarg >/dev/null; echo \"last=$_=\"");
    let text = shell.through("\x1b]133;D;0");
    assert!(text.contains("last=lastarg="), "{text:?}");
    assert_eq!(text.matches("\x1b]133;C").count(), 1, "{text:?}");
    // A folder's letters past ASCII, by the bytes of their UTF-8.
    shell.run("mkdir 'caffè 日'; cd 'caffè 日'");
    let folder = format!("{}/caff%C3%A8%20%E6%97%A5", url_path(&home));
    shell.until(&format!("\x1b]7;file://{}{folder}\x07", host()));
}

#[test]
fn another_shell_or_a_shell_of_arguments_loads_nothing() {
    let home = home("other", &[]);
    let mut options = Options::new(
        Program::command(
            "/bin/sh",
            [
                "-c",
                r#"printf '%s|%s|%s\n' "${ZDOTDIR-none}" "${ENV-none}" "${LOKYR_BASH_INJECT-none}""#,
            ],
        ),
        "xterm-256color",
    );
    options.shell_integration = Some(scripts());
    options.working_directory = Some(home.clone());
    let pty = spawn(&options).unwrap();
    let mut reader = pty.reader().unwrap();
    let mut text = String::new();
    let mut buffer = [0; 4096];
    while let Ok(n @ 1..) = reader.read(&mut buffer) {
        text.push_str(&String::from_utf8_lossy(&buffer[..n]));
        if text.contains('\n') {
            break;
        }
    }
    // As the test's own environment has them: none of Lokyr's.
    let expected = format!(
        "{}|{}|{}",
        inherited("ZDOTDIR", "none"),
        inherited("ENV", "none"),
        inherited("LOKYR_BASH_INJECT", "none")
    );
    assert!(text.starts_with(&expected), "{text:?}, not {expected:?}");
    let _ = (pty, Path::new(&home));
}

/// A home of the test's for the shells' `ssh`, of `files`, or none where
/// this machine's `tic` cannot compile the terminal's entry: the entry in
/// `terminfo`; the app's command, `app/MacOS/lokyr`, a script that tells
/// its arguments and answers the session's `TERM` as the app does,
/// `xterm-256color` of the host `old` and the shell's own otherwise, but
/// of the host `down`, where it fails after a word, and of `mute`, where
/// it tells nothing; and an `ssh` in `bin` that tells the `TERM` that it
/// ran of and each of its arguments.
fn ssh_home(test: &str, files: &[(&str, &str)]) -> Option<PathBuf> {
    use std::os::unix::fs::PermissionsExt;
    let lokyr = "#!/bin/sh\n\
        echo \"lokyr-asked:$*\" >&2\n\
        for last; do :; done\n\
        case \"$last\" in\n\
        old) echo xterm-256color ;;\n\
        down) echo wrong; exit 3 ;;\n\
        mute) ;;\n\
        *) echo \"$TERM\" ;;\n\
        esac\n";
    let ssh = "#!/bin/sh\n\
        printf 'ssh-ran:TERM=%s:' \"$TERM\"\n\
        for arg; do printf '[%s]' \"$arg\"; done\n\
        printf '\\n'\n";
    let mut all = vec![
        ("app/MacOS/lokyr", lokyr),
        ("app/Resources/.keep", ""),
        ("bin/ssh", ssh),
    ];
    all.extend_from_slice(files);
    let home = home(test, &all);
    for script in ["app/MacOS/lokyr", "bin/ssh"] {
        std::fs::set_permissions(home.join(script), std::fs::Permissions::from_mode(0o755))
            .unwrap();
    }
    let source =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../vt-core/terminfo/xterm-lokyr.terminfo");
    let compiled = std::process::Command::new("tic")
        .args(["-x", "-o"])
        .arg(home.join("terminfo"))
        .arg(source)
        .output()
        .is_ok_and(|output| output.status.success());
    compiled.then_some(home)
}

/// The shell's `ssh` of the terminal's own `TERM` runs ssh of the `TERM`
/// that the app tells, of the arguments as typed, a remote command's among
/// them, the shell's own `TERM` kept; of the shell's own where the app's
/// command fails, whatever it printed, or tells nothing; an ssh whose
/// input is no terminal, which asks the host for none, runs as it is, the
/// app not asked.
fn ssh_runs_of_the_app_s_term(shell: &mut Shell) {
    shell.run("ssh -p 2222 'my host'");
    shell.until("lokyr-asked:+ssh-term -- -p 2222 my host");
    shell.through("ssh-ran:TERM=xterm-lokyr:[-p][2222][my host]");
    shell.run("ssh old");
    shell.through("ssh-ran:TERM=xterm-256color:[old]");
    // A remote command's ssh is the app's to tell of as any other, by its
    // arguments: one that asks for a terminal has its TERM picked too.
    shell.run("ssh -t host echo old");
    shell.until("lokyr-asked:+ssh-term -- -t host echo old");
    shell.through("ssh-ran:TERM=xterm-256color:[-t][host][echo][old]");
    for host in ["down", "mute"] {
        shell.run(&format!("ssh {host}; echo \"term-{host}=$TERM\""));
        let text = shell.through(&format!("term-{host}=xterm-lokyr"));
        let ran = format!("ssh-ran:TERM=xterm-lokyr:[{host}]");
        assert!(text.contains(&ran), "{text:?}");
        assert!(text.contains("lokyr-asked"), "{text:?}");
    }
    shell.run("ssh old </dev/null; echo \"redirected=$TERM\"");
    let text = shell.through("redirected=xterm-lokyr");
    assert!(text.contains("ssh-ran:TERM=xterm-lokyr:[old]"), "{text:?}");
    assert!(!text.contains("lokyr-asked"), "{text:?}");
}

/// An alias of the user's for `ssh`, of `-p 2222` before it, runs as they
/// wrote it, and the ssh that it calls is the shell's, which asks the app;
/// an alias of another program asks nothing.
fn an_alias_of_ssh_runs_as_written(shell: &mut Shell) {
    shell.run("ssh old");
    shell.until("lokyr-asked:+ssh-term -- -p 2222 old");
    shell.through("ssh-ran:TERM=xterm-256color:[-p][2222][old]");
    shell.run("alias ssh='echo users-alias'");
    shell.run("ssh new");
    let text = shell.through("users-alias new");
    assert!(!text.contains("lokyr-asked"), "{text:?}");
}

#[test]
fn zsh_s_ssh_runs_of_the_term_that_the_app_tells_and_leaves_the_user_s_own() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        eprintln!("no zsh here");
        return;
    };
    let Some(home) = ssh_home("zsh-ssh", &[(".zshrc", "PS1='zsh> '\n")]) else {
        eprintln!("no tic here");
        return;
    };
    let mut shell = Shell::of_ssh(&zsh, &home);
    shell.until("zsh> ");
    ssh_runs_of_the_app_s_term(&mut shell);
    let rc = "PS1='zsh> '\nalias ssh='ssh -p 2222'\n";
    let Some(home) = ssh_home("zsh-ssh-alias", &[(".zshrc", rc)]) else {
        return;
    };
    let mut shell = Shell::of_ssh(&zsh, &home);
    shell.until("zsh> ");
    an_alias_of_ssh_runs_as_written(&mut shell);
    // The user's own function stays theirs.
    let rc = "PS1='zsh> '\nssh() { echo users-function \"$@\" }\n";
    let Some(home) = ssh_home("zsh-ssh-own", &[(".zshrc", rc)]) else {
        return;
    };
    let mut shell = Shell::of_ssh(&zsh, &home);
    shell.until("zsh> ");
    shell.run("ssh new");
    let text = shell.through("users-function new");
    assert!(!text.contains("lokyr-asked"), "{text:?}");
}

#[test]
fn bash_s_ssh_runs_of_the_term_that_the_app_tells_and_leaves_the_user_s_own() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    let Some(home) = ssh_home("bash-ssh", &[(".bashrc", "PS1='bash> '\nset -u\n")]) else {
        eprintln!("no tic here");
        return;
    };
    let mut shell = Shell::of_ssh(&bash, &home);
    shell.until("bash> ");
    ssh_runs_of_the_app_s_term(&mut shell);
    let rc = "PS1='bash> '\nalias ssh='ssh -p 2222'\n";
    let Some(home) = ssh_home("bash-ssh-alias", &[(".bashrc", rc)]) else {
        return;
    };
    let mut shell = Shell::of_ssh(&bash, &home);
    shell.until("bash> ");
    an_alias_of_ssh_runs_as_written(&mut shell);
    // The user's own function stays theirs.
    let rc = "PS1='bash> '\nssh() { echo users-function \"$@\"; }\n";
    let Some(home) = ssh_home("bash-ssh-own", &[(".bashrc", rc)]) else {
        return;
    };
    let mut shell = Shell::of_ssh(&bash, &home);
    shell.until("bash> ");
    shell.run("ssh new");
    let text = shell.through("users-function new");
    assert!(!text.contains("lokyr-asked"), "{text:?}");
}

#[test]
fn fish_s_ssh_runs_of_the_term_that_the_app_tells_and_leaves_the_user_s_own() {
    let Some(fish) = found(&[
        "/opt/homebrew/bin/fish",
        "/usr/local/bin/fish",
        "/usr/bin/fish",
    ]) else {
        eprintln!("no fish here");
        return;
    };
    let config = "function fish_prompt; echo -n 'fish> '; end\n";
    let Some(home) = ssh_home("fish-ssh", &[(".config/fish/config.fish", config)]) else {
        eprintln!("no tic here");
        return;
    };
    let mut shell = Shell::of_ssh(&fish, &home);
    shell.until("fish> ");
    ssh_runs_of_the_app_s_term(&mut shell);
    // The user's own function, of their functions' folder, stays theirs.
    let Some(home) = ssh_home(
        "fish-ssh-own",
        &[
            (".config/fish/config.fish", config),
            (
                ".config/fish/functions/ssh.fish",
                "function ssh; echo users-function $argv; end\n",
            ),
        ],
    ) else {
        return;
    };
    let mut shell = Shell::of_ssh(&fish, &home);
    shell.until("fish> ");
    shell.run("ssh new");
    let text = shell.through("users-function new");
    assert!(!text.contains("lokyr-asked"), "{text:?}");
}

/// The line of a host's startup file that loads its integration's `file`,
/// as an install adds it, of bash or zsh.
fn host_line(file: &str) -> String {
    let named = format!("\"$HOME\"'/.local/share/lokyr/shell-integration/{file}'");
    let guard = if file.ends_with(".bash") {
        "[ -n \"${BASH_VERSION-}\" ] && "
    } else {
        ""
    };
    format!("if {guard}[ -r {named} ]; then . {named}; fi # lokyr-shell-integration\n")
}

/// A home of the test's as a host's that an install took, of `rc`, the
/// shell's startup file, its own lines `own` before the line that loads
/// the integration, which comes `times` times.
fn host_home(test: &str, rc: &str, own: &str, times: usize) -> PathBuf {
    let file = if rc == ".zshrc" {
        "lokyr.zsh"
    } else {
        "lokyr.bash"
    };
    let text = format!("{own}{}", host_line(file).repeat(times));
    let (zsh, bash) = (
        lokyr_pty::host_integration::zsh(),
        lokyr_pty::host_integration::bash(),
    );
    home(
        test,
        &[
            (rc, &text),
            (".local/share/lokyr/shell-integration/lokyr.zsh", &zsh),
            (".local/share/lokyr/shell-integration/lokyr.bash", &bash),
        ],
    )
}

/// The shell at `path`, of no integration of the app's, of `term`, in
/// `home`.
fn on_host(path: &Path, home: &Path, term: &str) -> Shell {
    let options = Options::new(Program::command(path, Vec::<String>::new()), term);
    Shell::of_options(options, home)
}

/// A host's integration in an interactive `shell` whose prompt is
/// `prompt`: the marks of each command and prompt, once, and the folder of
/// the host's name.
fn marks_once_on_a_host(shell: &mut Shell, prompt: &str, home: &Path) {
    shell.until(prompt);
    shell.run("true; false");
    let text = shell.through(&format!("{prompt}\x1b]133;B"));
    marks_in_order(&text, 1, &url_path(home));
    assert_eq!(text.matches("\x1b]133;A").count(), 1, "{text:?}");
    assert_eq!(text.matches("\x1b]133;C").count(), 1, "{text:?}");
    shell.run("cd 'a b'");
    let folder = url_path(&home.join("a b"));
    shell.until(&format!("\x1b]7;file://{}{folder}\x07", host()));
}

#[test]
fn zsh_on_a_host_marks_its_commands_once_of_its_rc_s_line() {
    let Some(zsh) = found(&["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"]) else {
        eprintln!("no zsh here");
        return;
    };
    // The line twice, as of a file that loads another that holds it too.
    let home = host_home("zsh-host", ".zshrc", "PS1='host> '\n", 2);
    let mut shell = on_host(&zsh, &home, "xterm-256color");
    marks_once_on_a_host(&mut shell, "host> ", &home);
    // The prompt's hooks once, and no ssh of the app's.
    shell.run("print -r -- hooks=${(j:,:)precmd_functions} ssh=${+functions[ssh]}");
    shell.until("hooks=_lokyr_precmd ssh=0");
}

#[test]
fn bash_on_a_host_marks_its_commands_once_of_its_rc_s_line() {
    let Some(bash) = modern_bash() else {
        eprintln!("no bash of 4 or later here");
        return;
    };
    let home = host_home("bash-host", ".bashrc", "PS1='host> '\n", 2);
    let mut shell = on_host(&bash, &home, "xterm-256color");
    marks_once_on_a_host(&mut shell, "host> ", &home);
    // Of bash 5.1, an array whose first entry holds the user's commands,
    // of none here: the prompt's first command alone.
    shell.run(
        "echo \"commands=$(printf '%s|' \"${PROMPT_COMMAND[@]//$'\\n'/,}\")\"; \
         type -t ssh || echo no-ssh",
    );
    shell.until(if runs_arrays(&bash) {
        "commands=_lokyr_prompt_start|_lokyr_prompt_end|"
    } else {
        "commands=_lokyr_prompt_start,,_lokyr_prompt_end|"
    });
    shell.until("no-ssh");
}

/// The bashes of this machine, of 4 or later and macOS's own 3.2, which
/// a Mac that is a host has.
fn host_bashes() -> Vec<PathBuf> {
    let mut bashes: Vec<PathBuf> = modern_bash().into_iter().collect();
    if cfg!(target_os = "macos") && Path::new("/bin/bash").is_file() {
        bashes.push(PathBuf::from("/bin/bash"));
    }
    bashes
}

/// Whether the bash at `path` runs each entry of an array of the prompt's
/// commands, of 5.1 or later.
fn runs_arrays(path: &Path) -> bool {
    let output = std::process::Command::new(path)
        .args([
            "-c",
            "((BASH_VERSINFO[0] > 5 || (BASH_VERSINFO[0] == 5 && BASH_VERSINFO[1] >= 1)))",
        ])
        .status()
        .unwrap();
    output.success()
}

/// bash-preexec, of its 0.7's ways: its install at the first prompt; its
/// first and last commands of the prompt's, which it puts back at the
/// edges as each prompt comes, the last telling its DEBUG trap that the
/// next command is the user's, unless a function runs it, and which a
/// command of the prompt's that runs first uses up. The trap counts the
/// user's commands that it saw.
const PREEXEC: &str = r#"__bp_first='__bp_precmd_invoke_cmd "$_"'
__bp_arrays() { ((BASH_VERSINFO[0] > 5 || (BASH_VERSINFO[0] == 5 && BASH_VERSINFO[1] >= 1))); }
__bp_take() {
    local i
    if __bp_arrays; then
        for i in "${!PROMPT_COMMAND[@]}"; do
            PROMPT_COMMAND[i]="${PROMPT_COMMAND[i]//"$1"/}"
            [ -n "${PROMPT_COMMAND[i]}" ] || unset -v 'PROMPT_COMMAND[i]'
        done
    else
        PROMPT_COMMAND="${PROMPT_COMMAND//"$1"/}"
    fi
}
__bp_wrap() {
    local text
    if __bp_arrays; then
        local IFS=$'\n'
        text="${PROMPT_COMMAND[*]-}"
        IFS=$' \t\n'
    else
        text="${PROMPT_COMMAND-}"
    fi
    if [[ "$text" == "$__bp_first"$'\n'* && "$text" == *$'\n'__bp_interactive_mode ]]; then
        return 0
    fi
    __bp_take "$__bp_first"
    __bp_take __bp_interactive_mode
    PROMPT_COMMAND="$__bp_first"$'\n'"${PROMPT_COMMAND-}"
    if __bp_arrays; then
        PROMPT_COMMAND+=(__bp_interactive_mode)
    else
        PROMPT_COMMAND+=$'\n'__bp_interactive_mode
    fi
}
__bp_precmd_invoke_cmd() {
    local ret=$?
    __bp_wrap
    return $ret
}
__bp_interactive_mode() {
    if [[ "${1-}" != force ]] && ((${#FUNCNAME[*]} > 1)); then
        return 0
    fi
    BP_MODE=on
}
__bp_debug() {
    if [ "${BP_MODE-}" = on ]; then
        BP_MODE=
        case "$BASH_COMMAND" in
            _lokyr* | __bp*) ;;
            *) BP_SEEN=$((${BP_SEEN-0} + 1)) ;;
        esac
    fi
    : "$1"
}
__bp_install() {
    __bp_take __bp_install
    __bp_wrap
    trap '__bp_debug "$_"' DEBUG
    __bp_interactive_mode force
}
if __bp_arrays; then
    PROMPT_COMMAND+=(__bp_install)
else
    PROMPT_COMMAND="${PROMPT_COMMAND-}"$'\n'__bp_install
fi
"#;

/// What the integration's `_lokyr_edges` makes of each of `texts` in
/// `bash`, of `script`, which sets the prompt's commands of each and
/// prints them; the texts in short, as `words` names them.
fn edges_made(bash: &Path, script: &str, texts: &[&str]) -> Vec<String> {
    let integration = lokyr_pty::host_integration::bash();
    let home = home("bash-edges", &[("lokyr.bash", integration.as_str())]);
    let output = std::process::Command::new(bash)
        .args(["--norc", "--noprofile", "-i", "-c", script, "bash"])
        .args(texts.iter().map(|text| words(text)))
        .env("HOME", &home)
        .env("TERM", "xterm-256color")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(|line| line.strip_prefix("edges="))
        .map(str::to_owned)
        .collect()
}

/// The prompt's commands in short: the integration's first and last,
/// its copy that does nothing, and bash-preexec's first and last.
fn words(text: &str) -> String {
    text.replace('S', "_lokyr_prompt_start")
        .replace('E', "_lokyr_prompt_end")
        .replace('I', "_lokyr_inert")
        .replace('M', "__bp_interactive_mode")
        .replace('F', "__bp_precmd_invoke_cmd \"$_\"")
}

#[test]
fn bash_s_prompt_commands_go_back_to_their_edges() {
    // Of a bash before 5.1, the prompt's commands are one text, of lines
    // apart (`|` here): each text, then what the integration made of it.
    let texts = [
        ("", "S||E"),
        ("S||E; tool", "S||I; tool|E"),
        ("S|history -a|E", "S|history -a|E"),
        ("history -a", "S|history -a|E"),
        ("tool;S|ua|E", "S|tool;I|ua|E"),
        ("S|ua|E|tool", "S|ua|I|tool|E"),
        ("S|ua;E|E", "S|ua;I|E"),
        // bash-preexec's first and last commands, outside the prompt's.
        ("F|S|ua|E|M", "F|S|ua|E|M"),
        ("F|S||E|M", "F|S||E|M"),
        ("F|tool;S|ua|E|M", "F|S|tool;I|ua|E|M"),
        ("S|ua|E|M|tool", "S|ua|I|M|tool|E"),
        ("ua|F|S|E", "S|ua|F|I|E"),
        ("M", "S|M|E"),
    ];
    let script = r#". "$HOME/lokyr.bash"
_lokyr_arrays=0
for text in "$@"; do
    PROMPT_COMMAND="${text//|/$'\n'}"
    _lokyr_edges
    printf 'edges=%s\n' "${PROMPT_COMMAND//$'\n'/|}"
done
"#;
    // Of bash 5.1, an array, its entries apart (`/` here).
    let arrays = [
        ("", "S/E"),
        ("S|ua/E", "S|ua/E"),
        ("S/E", "S/E"),
        // A file's commands appended to the first entry of the prompt's
        // first command alone, which put the user's on a line of their
        // own; of an older first entry, its line's end first.
        ("S; tool/E", "S|tool/E"),
        ("S;tool/E", "S|tool/E"),
        ("S|; tool/E", "S|tool/E"),
        ("S| ; tool/E", "S|tool/E"),
        ("S|ua; tool/E", "S|ua; tool/E"),
        ("F|S/E/M", "F|S/E/M"),
        ("F|S; tool/E/M", "F|S|tool/E/M"),
        ("history -a/E", "S|history -a/E"),
        ("tool;S|ua/E", "S|tool;I|ua/E"),
        ("tool/S|ua/E", "S|tool/ua/E"),
        ("S|ua/E/tool", "S|ua/tool/E"),
        ("S|ua;E/E", "S|ua;I/E"),
        ("S|ua/S/E", "S|ua/E"),
        ("F|S|ua/E/M", "F|S|ua/E/M"),
        ("F|tool;S|ua/E/M", "F|S|tool;I|ua/E/M"),
        ("S|ua/E/M/tool", "S|ua/M/tool/E"),
    ];
    let array_script = r#". "$HOME/lokyr.bash"
for text in "$@"; do
    IFS=/ read -r -a parts <<<"$text"
    PROMPT_COMMAND=()
    for part in "${parts[@]}"; do
        PROMPT_COMMAND+=("${part//|/$'\n'}")
    done
    _lokyr_edges
    made=$(printf '%s/' "${PROMPT_COMMAND[@]//$'\n'/|}")
    printf 'edges=%s\n' "${made%/}"
done
"#;
    for bash in host_bashes() {
        let mut cases = vec![(script, &texts[..])];
        if runs_arrays(&bash) {
            cases.push((array_script, &arrays[..]));
        }
        for (script, texts) in cases {
            let given: Vec<&str> = texts.iter().map(|(text, _)| *text).collect();
            let made = edges_made(&bash, script, &given);
            let wanted: Vec<String> = texts.iter().map(|(_, made)| words(made)).collect();
            assert_eq!(made, wanted, "{bash:?}");
        }
    }
}

#[test]
fn bash_on_a_host_keeps_its_marks_whatever_comes_after_its_line() {
    let line = host_line("lokyr.bash");
    let integration = lokyr_pty::host_integration::bash();
    let file = ".local/share/lokyr/shell-integration/lokyr.bash";
    // A prompt tool's init after the line, of a status of its own and a
    // prompt that it sets anew; the prompt's commands that a login file
    // read after `.bashrc` replaces; a tool put before them; of bash 5.1,
    // an init that puts its own first in an array of the user's; and, of
    // bash 4.4, a tool put before them beside a trap of the user's, which
    // the prompt's commands alone set right; and bash-preexec's install at
    // the first prompt, after the line or before it, whose first and last
    // commands stay outside the prompt's.
    let tool = "tool() { TOOL_RAN=$((${TOOL_RAN-0} + 1)); return 0; }\n";
    let star = "star() { PS1='star> '; return 0; }\n";
    let cases = [
        (
            "starship",
            format!(
                "PS1='plain> '\n{line}{star}\
                 if [[ \"$(declare -p PROMPT_COMMAND 2>&1)\" == \"declare -a\"* ]]; then\n\
                 PROMPT_COMMAND=(star \"${{PROMPT_COMMAND[@]}}\")\nelse\n\
                 PROMPT_COMMAND=\"star;$PROMPT_COMMAND\"\nfi\n"
            ),
            ". \"$HOME/.bashrc\"\n",
            "star> ",
        ),
        (
            "history",
            format!("PS1='host> '\n{line}"),
            ". \"$HOME/.bashrc\"\nPROMPT_COMMAND='history -a; TOOL_RAN=$((${TOOL_RAN-0} + 1))'\n",
            "host> ",
        ),
        (
            "tool",
            format!("PS1='host> '\n{line}{tool}PROMPT_COMMAND=\"tool;$PROMPT_COMMAND\"\n"),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
        // A tool's commands appended after the line's, in each way that
        // files write it.
        (
            "append",
            format!("PS1='host> '\n{line}{tool}PROMPT_COMMAND=\"$PROMPT_COMMAND; tool\"\n"),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
        (
            "append-plus",
            format!("PS1='host> '\n{line}{tool}PROMPT_COMMAND+=\"; tool\"\n"),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
        (
            "append-guarded",
            format!(
                "PS1='host> '\n{line}{tool}\
                 PROMPT_COMMAND=\"${{PROMPT_COMMAND:+$PROMPT_COMMAND; }}tool\"\n"
            ),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
        (
            "trap",
            format!(
                "PS1='host> '\ntrap 'USER_TRAP=yes' DEBUG\n{line}{tool}\
                 PROMPT_COMMAND=\"tool;$PROMPT_COMMAND\"\n"
            ),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
        (
            "preexec",
            format!("PS1='host> '\n{line}{PREEXEC}"),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
        (
            "preexec-first",
            format!("PS1='host> '\n{PREEXEC}{line}"),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
        (
            "array",
            format!(
                "PS1='host> '\nua() {{ :; }}\nPROMPT_COMMAND=(ua)\n{line}{tool}\
                 PROMPT_COMMAND=(tool \"${{PROMPT_COMMAND[@]}}\")\n"
            ),
            ". \"$HOME/.bashrc\"\n",
            "host> ",
        ),
    ];
    for bash in host_bashes() {
        let arrays = runs_arrays(&bash);
        for (name, rc, profile, prompt) in &cases {
            if (*name == "array" && !arrays)
                || (matches!(*name, "trap" | "preexec" | "preexec-first") && !modern(&bash))
            {
                continue;
            }
            let test = format!("bash-after-{name}-{}", arrays);
            // As an ssh session's, a login shell, whose login file reads
            // `.bashrc`.
            let files = [
                (".bashrc", rc.as_str()),
                (".bash_profile", profile),
                (file, integration.as_str()),
            ];
            let home = home(&test, &files);
            let options = Options::new(Program::command(&bash, ["-l"]), "xterm-256color");
            let mut shell = Shell::of_options(options, &home);
            let at = format!("{prompt}\x1b]133;B");
            // The first prompt's marks and folder too.
            let text = shell.through(&at);
            for mark in ["\x1b]133;A", "\x1b]7;"] {
                assert_eq!(text.matches(mark).count(), 1, "{bash:?} {name}: {text:?}");
            }
            assert!(!text.contains("syntax error"), "{bash:?} {name}: {text:?}");
            for (command, status) in [("false", 1), ("true", 0), ("false", 1)] {
                shell.run(command);
                let text = shell.through(&at);
                assert!(!text.contains("syntax error"), "{bash:?} {name}: {text:?}");
                marks_in_order(&text, status, &url_path(&home));
                for mark in ["\x1b]133;A", "\x1b]133;C", "\x1b]133;D", "\x1b]7;"] {
                    assert_eq!(text.matches(mark).count(), 1, "{bash:?} {name}: {text:?}");
                }
            }
            // The user's own commands of the prompt still run, each time;
            // the trap that waited for the first prompt gone of a bash that
            // has none of its own past it.
            shell.run("echo \"ran=${TOOL_RAN-none}= seen=${BP_SEEN-0}= trap=[$(trap -p DEBUG)]\"");
            let text = shell.through(&at);
            if !matches!(*name, "starship" | "preexec" | "preexec-first") {
                assert!(text.contains("ran=4="), "{bash:?} {name}: {text:?}");
            }
            if name.starts_with("preexec") {
                // The three commands and this one.
                assert!(text.contains("seen=4="), "{bash:?} {name}: {text:?}");
            }
            let trap = if *name == "trap" {
                "trap=[trap -- 'USER_TRAP=yes' DEBUG]"
            } else if name.starts_with("preexec") {
                "trap=[trap -- '__bp_debug \"$_\"' DEBUG]"
            } else if modern(&bash) {
                "trap=[]"
            } else {
                "trap=[trap -- '_lokyr_debug \"$_\"' DEBUG]"
            };
            assert!(text.contains(trap), "{bash:?} {name}: {text:?}");
            // The prompt's commands and the prompt settled: the same at the
            // next prompt, of one first and one last command of the
            // integration's.
            let mut seen = Vec::new();
            for _ in 0..2 {
                shell.run("echo \"pc=[${PROMPT_COMMAND[*]//$'\\n'/|} ${#PS1}]\"");
                let text = shell.through(&at);
                let commands = text.rsplit("pc=[").next().unwrap();
                let commands = commands.split(']').next().unwrap().to_owned();
                for command in ["_lokyr_prompt_start", "_lokyr_prompt_end"] {
                    let count = commands.matches(command).count();
                    assert_eq!(count, 1, "{bash:?} {name}: {commands:?}");
                }
                seen.push(commands);
            }
            assert_eq!(seen[0], seen[1], "{bash:?} {name}");
        }
    }
}

#[test]
fn a_host_s_integration_marks_nothing_in_a_terminal_that_tells_none() {
    for (paths, rc) in [
        (
            &["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"][..],
            ".zshrc",
        ),
        (
            &["/opt/homebrew/bin/bash", "/usr/local/bin/bash", "/bin/bash"],
            ".bashrc",
        ),
    ] {
        let Some(path) = found(paths) else {
            eprintln!("no shell of {rc} here");
            continue;
        };
        for term in ["dumb", "linux"] {
            let home = host_home(&format!("host-{term}{rc}"), rc, "PS1='plain> '\n", 1);
            let mut shell = on_host(&path, &home, term);
            shell.until("plain> ");
            shell.run("echo \"integration=${_lokyr_integration-none}\"");
            let text = shell.through("plain> ");
            assert!(text.contains("integration=none"), "{rc} {term}: {text:?}");
            assert!(!text.contains("\x1b]133;"), "{rc} {term}: {text:?}");
            assert!(!text.contains("\x1b]7;"), "{rc} {term}: {text:?}");
        }
    }
}

#[test]
fn a_host_s_integration_loads_nothing_in_a_shell_that_is_not_interactive() {
    // A remote command's shell, as scp's and rsync's, which bash's
    // `.bashrc` may load all the same: of a terminal's TERM, nothing of
    // the integration, nor anything printed past the command's own.
    for (paths, rc, login) in [
        (
            &["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"][..],
            ".zshrc",
            false,
        ),
        (
            &["/opt/homebrew/bin/bash", "/usr/local/bin/bash", "/bin/bash"],
            ".bashrc",
            false,
        ),
        (
            &["/opt/homebrew/bin/bash", "/usr/local/bin/bash", "/bin/bash"],
            ".bash_profile",
            true,
        ),
    ] {
        let Some(path) = found(paths) else {
            eprintln!("no shell of {rc} here");
            continue;
        };
        let home = host_home(&format!("host-command{rc}"), rc, "", 1);
        let mut command = std::process::Command::new(&path);
        if login {
            command.arg("-l");
        }
        let output = command
            .args([
                "-c",
                &format!(
                    ". \"$HOME/{rc}\"; true; false; echo \"integration=${{_lokyr_integration-none}}\""
                ),
            ])
            .env_clear()
            .env("HOME", &home)
            .env("PATH", "/usr/bin:/bin")
            .env("TERM", "xterm-256color")
            .stdin(std::process::Stdio::null())
            .output()
            .unwrap();
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            "integration=none\n",
            "{rc}"
        );
        assert_eq!(String::from_utf8_lossy(&output.stderr), "", "{rc}");
    }
}

#[test]
fn the_app_s_own_integration_loads_on_a_mac_that_is_its_own_host() {
    // A Mac where an install over ssh to itself left its lines: the app's
    // panes load the app's integration, whose ssh asks the app, the host's
    // stepping aside, and each prompt is marked once.
    for (paths, rc) in [
        (
            &["/bin/zsh", "/usr/bin/zsh", "/opt/homebrew/bin/zsh"][..],
            ".zshrc",
        ),
        (
            &[
                "/opt/homebrew/bin/bash",
                "/usr/local/bin/bash",
                "/usr/bin/bash",
                "/bin/bash",
            ],
            ".bashrc",
        ),
    ] {
        let Some(path) = found(paths).filter(|path| rc == ".zshrc" || modern(path)) else {
            eprintln!("no shell of {rc} here");
            continue;
        };
        let file = if rc == ".zshrc" {
            "lokyr.zsh"
        } else {
            "lokyr.bash"
        };
        let text = format!("PS1='own> '\n{}", host_line(file));
        let (zsh, bash) = (
            lokyr_pty::host_integration::zsh(),
            lokyr_pty::host_integration::bash(),
        );
        let Some(home) = ssh_home(
            &format!("own-host{rc}"),
            &[
                (rc, &text),
                (".local/share/lokyr/shell-integration/lokyr.zsh", &zsh),
                (".local/share/lokyr/shell-integration/lokyr.bash", &bash),
            ],
        ) else {
            eprintln!("no tic here");
            return;
        };
        let mut shell = Shell::of_ssh(&path, &home);
        marks_once_on_a_host(&mut shell, "own> ", &home);
        shell.run("ssh old");
        shell.until("lokyr-asked:+ssh-term -- old");
        shell.through("ssh-ran:TERM=xterm-256color:[old]");
    }
}

/// The fish that this machine has, if any.
fn host_fish() -> Option<PathBuf> {
    found(&[
        "/opt/homebrew/bin/fish",
        "/usr/local/bin/fish",
        "/usr/bin/fish",
    ])
}

/// A home of the test's as a host's that an install took, of fish's file
/// in its conf.d, of a prompt `prompt`.
fn fish_host_home(test: &str, prompt: &str) -> PathBuf {
    let config = format!("function fish_prompt; echo -n '{prompt}'; end\n");
    home(
        test,
        &[
            (".config/fish/config.fish", &config),
            (
                ".config/fish/conf.d/lokyr.fish",
                &lokyr_pty::host_integration::fish(),
            ),
        ],
    )
}

#[test]
fn fish_on_a_host_marks_its_commands_once_of_its_conf_d_file() {
    let Some(fish) = host_fish() else {
        eprintln!("no fish here");
        return;
    };
    let home = fish_host_home("fish-host", "host> ");
    let mut shell = on_host(&fish, &home, "xterm-256color");
    marks_once_on_a_host(&mut shell, "host> ", &home);
    // No ssh of the app's; the words that the output tells made as it
    // runs, which the line's echo is not.
    shell.run("functions -q ssh; and echo ssh-(echo own); or echo ssh-(echo none)");
    shell.until("ssh-none");
}

#[test]
fn fish_s_file_on_a_host_marks_nothing_where_it_should_not() {
    let Some(fish) = host_fish() else {
        eprintln!("no fish here");
        return;
    };
    // A terminal that tells no marks: none of the file's functions.
    for term in ["dumb", "linux"] {
        let home = fish_host_home(&format!("fish-host-{term}"), "plain> ");
        let mut shell = on_host(&fish, &home, term);
        shell.until("plain> ");
        shell.run(
            "functions -q __lokyr_prompt_start; and echo marks-(echo some); \
             or echo marks-(echo none); echo end-(echo of)",
        );
        let text = shell.until("end-of").to_owned();
        assert!(text.contains("marks-none"), "{term}: {text:?}");
    }
    // A shell that is not interactive, as a remote command's, which reads
    // the conf.d all the same: nothing of it, nor anything printed past
    // the command's own.
    let home = fish_host_home("fish-host-command", "plain> ");
    let output = std::process::Command::new(&fish)
        .args([
            "-c",
            "true; false; functions -q __lokyr_prompt_start; and echo some; or echo none",
        ])
        .env_clear()
        .env("HOME", &home)
        .env("PATH", "/usr/bin:/bin")
        .env("TERM", "xterm-256color")
        .stdin(std::process::Stdio::null())
        .output()
        .unwrap();
    assert_eq!(String::from_utf8_lossy(&output.stdout), "none\n");
    assert_eq!(String::from_utf8_lossy(&output.stderr), "");
}

#[test]
fn fish_s_own_integration_loads_on_a_mac_that_is_its_own_host() {
    // A Mac where an install over ssh to itself left fish's file: the
    // app's panes load the app's integration too, whose ssh asks the app,
    // and each prompt is marked once.
    let Some(fish) = host_fish() else {
        eprintln!("no fish here");
        return;
    };
    let config = "function fish_prompt; echo -n 'own> '; end\n";
    let file = lokyr_pty::host_integration::fish();
    let Some(home) = ssh_home(
        "own-host-fish",
        &[
            (".config/fish/config.fish", config),
            (".config/fish/conf.d/lokyr.fish", &file),
        ],
    ) else {
        eprintln!("no tic here");
        return;
    };
    let mut shell = Shell::of_ssh(&fish, &home);
    marks_once_on_a_host(&mut shell, "own> ", &home);
    shell.run("ssh old");
    shell.until("lokyr-asked:+ssh-term -- old");
    shell.through("ssh-ran:TERM=xterm-256color:[old]");
}

/// Whether the bash at `path` is of 4 or later.
fn modern(path: &Path) -> bool {
    std::process::Command::new(path)
        .args(["-c", "((BASH_VERSINFO[0] >= 4))"])
        .status()
        .is_ok_and(|status| status.success())
}
