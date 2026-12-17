//! The attach's line read by each shell that the machine has, as a start
//! types it into a pane's shell: its words the same in each, of names that
//! shells would read otherwise unquoted.

use std::process::Command;

use lokyr_tmux::attach_line;

/// The shells to read the line with, of those that the machine has.
fn shells() -> Vec<String> {
    ["sh", "bash", "zsh", "fish", "dash"]
        .into_iter()
        .filter_map(|shell| {
            let found = Command::new("/bin/sh")
                .args(["-c", &format!("command -v {shell}")])
                .output()
                .ok()?;
            let path = String::from_utf8(found.stdout).ok()?;
            let path = path.trim();
            (found.status.success() && !path.is_empty()).then(|| path.to_owned())
        })
        .collect()
}

/// The words that `shell` reads of `line`, `tmux` its first, as `printf`
/// prints them a line each.
fn words(shell: &str, line: &str) -> Vec<String> {
    let line = line.strip_prefix("tmux").unwrap();
    let script = format!("printf '%s\\n'{line}");
    let output = Command::new(shell)
        .args(["-c", &script])
        .env_remove("ENV")
        .env_remove("BASH_ENV")
        .output()
        .unwrap();
    assert!(output.status.success(), "{shell}: {script}: {output:?}");
    String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn each_shell_reads_the_attach_s_words_as_they_are() {
    let names = [
        "work",
        "two words",
        "$(rm)",
        "`id`",
        "a;b",
        "a&&b",
        "*",
        "~x",
        "x\"y",
        "a$b",
        "%1",
        "é",
        "#c",
        "!h",
        "{a,b}",
        "a|b",
        "(x)",
        "<y>",
    ];
    let socket = "/tmp/a socket;$(x)/sock";
    let shells = shells();
    assert!(shells.iter().any(|shell| shell.ends_with("/sh")));
    for shell in &shells {
        for name in names {
            let line = attach_line(name, Some(socket)).unwrap();
            assert_eq!(
                words(shell, &line),
                ["-S", socket, "-CC", "attach", "-t", &format!("={name}")],
                "{shell}: {line}"
            );
        }
    }
}
