//! What a shell runs, as its arguments tell: a script, or commands given
//! with them, rather than what the user types at its prompt.

/// What a shell runs, other than what the user types.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Script<'a> {
    /// The script at this path.
    File(&'a str),
    /// Commands of no file: its argument's, as of `-c`, or those that it
    /// reads from its input, as of `-s` alone.
    Commands,
}

/// The options of a shell that take what follows them, or that change how
/// it reads them.
struct Options {
    /// Its options of a letter whose value follows, in the same argument
    /// or in the next.
    valued: &'static str,
    /// Its options of a word whose value is the next argument.
    words: &'static [&'static str],
    /// Whether an argument of one dash is a word, as `-norc`, rather than
    /// letters together, as `-lc`.
    of_words: bool,
}

/// The options of `shell`, by its name; those of sh and of the shells
/// after it, of any that has none of its own here.
fn options_of(shell: &str) -> Options {
    match shell {
        "fish" => Options {
            valued: "CdDfop",
            words: &[
                "--init-command",
                "--debug",
                "--debug-output",
                "--debug-stack-frames",
                "--features",
                "--profile",
                "--profile-startup",
            ],
            of_words: false,
        },
        "nu" => Options {
            valued: "eImt",
            words: &[
                "--execute",
                "--include-path",
                "--table-mode",
                "--error-style",
                "--threads",
                "--config",
                "--env-config",
                "--plugin-config",
                "--plugins",
                "--log-level",
                "--log-target",
            ],
            of_words: false,
        },
        "elvish" => Options {
            valued: "",
            words: &["-rc", "-db", "-sock", "-log", "-cpuprofile"],
            of_words: true,
        },
        _ => Options {
            valued: "oO",
            words: &["--rcfile", "--init-file", "--rcdir", "--emulate"],
            of_words: false,
        },
    }
}

/// What `shell`, by its name, runs as `arguments` tell, its own name first:
/// none of a shell at its prompt, of options alone, as `zsh -l`,
/// `bash --rcfile file` or `fish -C 'set x 1'`.
pub(super) fn of_shell<'a>(shell: &str, arguments: &'a [String]) -> Option<Script<'a>> {
    let shell = shell.trim_start_matches('-');
    if shell == "pwsh" {
        return of_pwsh(arguments);
    }
    let options = options_of(shell);
    let mut rest = arguments.iter().skip(1).map(String::as_str);
    // Whether it reads its commands from its input, and whether from the
    // user anyway, as `-i` says.
    let (mut reads, mut interactive) = (false, false);
    while let Some(argument) = rest.next() {
        // What follows the options' end is the script, but of `-s`, whose
        // script takes it.
        if matches!(argument, "--" | "-") {
            if let Some(file) = rest.next().filter(|_| !reads) {
                return Some(Script::File(file));
            }
            break;
        }
        if argument == "-c" || argument.starts_with("--command") {
            return Some(Script::Commands);
        }
        if options.words.contains(&argument) {
            rest.next();
            continue;
        }
        let Some(letters) = argument
            .strip_prefix('-')
            .or_else(|| argument.strip_prefix('+'))
        else {
            if reads {
                break;
            }
            return Some(Script::File(argument));
        };
        if letters.starts_with('-') || options.of_words {
            interactive |= argument == "--interactive";
            continue;
        }
        for (at, letter) in letters.char_indices() {
            match letter {
                'c' => return Some(Script::Commands),
                's' => reads = true,
                'i' => interactive = true,
                valued if options.valued.contains(valued) => {
                    // Its value is the rest of the argument, or the next.
                    if at + valued.len_utf8() == letters.len() {
                        rest.next();
                    }
                    break;
                }
                _ => {}
            }
        }
    }
    (reads && !interactive).then_some(Script::Commands)
}

/// What PowerShell runs as `arguments` tell: its options are words, of any
/// case, `-File` that of a script, which an argument of no dash is too;
/// none of `-NoExit`, whose prompt comes after.
fn of_pwsh(arguments: &[String]) -> Option<Script<'_>> {
    const VALUED: [&str; 10] = [
        "-configurationname",
        "-custompipename",
        "-executionpolicy",
        "-ex",
        "-ep",
        "-inputformat",
        "-outputformat",
        "-settingsfile",
        "-windowstyle",
        "-workingdirectory",
    ];
    let mut rest = arguments.iter().skip(1).map(String::as_str);
    let mut stays = false;
    while let Some(argument) = rest.next() {
        let word = argument.to_ascii_lowercase();
        let script = match word.as_str() {
            "-noexit" | "-noe" => {
                stays = true;
                continue;
            }
            "-c" | "-command" | "-e" | "-ec" | "-encodedcommand" | "-commandwithargs" | "-cwa" => {
                Some(Script::Commands)
            }
            "-f" | "-file" => rest.next().map(Script::File),
            valued if VALUED.contains(&valued) => {
                rest.next();
                continue;
            }
            option if option.starts_with('-') => continue,
            _ => Some(Script::File(argument)),
        };
        return script.filter(|_| !stays);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What the line of a shell runs, its words by their spaces, as a word
    /// of the script, or `<commands>`.
    fn runs(line: &str) -> Option<String> {
        let arguments: Vec<String> = line.split(' ').map(str::to_owned).collect();
        let shell = arguments[0].rsplit('/').next().unwrap().to_owned();
        of_shell(&shell, &arguments).map(|script| match script {
            Script::File(path) => path.to_owned(),
            Script::Commands => "<commands>".to_owned(),
        })
    }

    #[test]
    fn a_shell_at_its_prompt_runs_nothing() {
        for line in [
            "-zsh",
            "zsh",
            "bash -l",
            "/bin/bash --login",
            "bash --posix",
            "bash --noprofile --norc -i",
            "bash --rcfile /tmp/nix-shell/rc",
            "bash --init-file file -i",
            "bash -o vi",
            "bash +O extglob -O histappend",
            "bash -is",
            "bash -s -i",
            "sh -i",
            "zsh -o extendedglob -f",
            "zsh -oextendedglob",
            "zsh --emulate sh",
            "fish -l",
            "fish -C cd",
            "fish --init-command cd --features all",
            "fish --init-command=cd",
            "nu --config config.nu -e ls",
            "elvish -norc -rc file",
            "pwsh -NoLogo -ExecutionPolicy Bypass",
            "pwsh -NoExit -Command ls",
        ] {
            assert_eq!(runs(line), None, "{line}");
        }
    }

    #[test]
    fn a_shell_of_a_script_runs_its_file() {
        for (line, file) in [
            ("/bin/sh ./build.sh", "./build.sh"),
            ("bash build.sh -c x", "build.sh"),
            ("bash -x build.sh", "build.sh"),
            ("bash -eo pipefail build.sh", "build.sh"),
            ("bash -euo pipefail build.sh", "build.sh"),
            ("bash --norc -- -build", "-build"),
            ("sh - build.sh", "build.sh"),
            ("zsh -f /tmp/a.zsh one", "/tmp/a.zsh"),
            ("zsh -oextendedglob a.zsh", "a.zsh"),
            ("bash --rcfile rc build.sh", "build.sh"),
            ("fish -C cd a.fish", "a.fish"),
            ("nu a.nu", "a.nu"),
            ("elvish -norc a.elv", "a.elv"),
            ("tcsh -f a.csh", "a.csh"),
            ("pwsh -NoProfile -File a.ps1", "a.ps1"),
            ("pwsh a.ps1", "a.ps1"),
        ] {
            assert_eq!(runs(line).as_deref(), Some(file), "{line}");
        }
    }

    #[test]
    fn a_shell_of_commands_given_runs_them() {
        for line in [
            "bash -c ls",
            "zsh -lic ls",
            "zsh -i -c ls",
            "bash -o pipefail -c ls",
            "bash -s -- --yes",
            "sh -s",
            "bash -es one",
            "fish --command ls",
            "fish --command=ls",
            "nu --commands ls",
            "elvish -c ls",
            "pwsh -NoProfile -command ls",
        ] {
            assert_eq!(runs(line).as_deref(), Some("<commands>"), "{line}");
        }
    }
}
