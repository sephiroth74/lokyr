//! The shells' integration as a host takes it, which an install over ssh
//! puts there: the same marks as the app's own panes get, of the same
//! scripts, without what only the app's panes have, the way in through the
//! shell's variables and the `ssh` that asks the app a session's `TERM`;
//! a head of its own in front, which loads it in an interactive shell of a
//! terminal alone.

/// The opening line of a part of a script that a host's integration leaves
/// out, as its first characters past its indent, up to the line of
/// [`APP_ONLY_END`].
const APP_ONLY: &str = "# {{";

/// The line that ends such a part, past its indent.
const APP_ONLY_END: &str = "# }}";

/// zsh's integration of the app's panes.
const ZSH: &str = include_str!("../shell-integration/zsh/lokyr-integration");

/// bash's integration of the app's panes.
const BASH: &str = include_str!("../shell-integration/bash/lokyr.bash");

/// fish's integration of the app's panes.
const FISH: &str =
    include_str!("../shell-integration/fish/vendor_conf.d/lokyr-shell-integration.fish");

/// The head of zsh's integration on a host.
const ZSH_HEAD: &str = include_str!("../host-integration/zsh-head.zsh");

/// The head of bash's integration on a host.
const BASH_HEAD: &str = include_str!("../host-integration/bash-head.bash");

/// The head of fish's integration on a host.
const FISH_HEAD: &str = include_str!("../host-integration/fish-head.fish");

/// zsh's integration on a host, which a line of its `.zshrc` loads.
pub fn zsh() -> String {
    on_host(ZSH_HEAD, ZSH)
}

/// bash's integration on a host, which a line of its `.bashrc` and of its
/// login file loads.
pub fn bash() -> String {
    on_host(BASH_HEAD, BASH)
}

/// fish's integration on a host, a file of its `conf.d`, which fish reads
/// by itself.
pub fn fish() -> String {
    on_host(FISH_HEAD, FISH)
}

/// `head`, then `source` without its parts of the app's panes alone: each
/// from a line that opens with [`APP_ONLY`] to the line of
/// [`APP_ONLY_END`], both of them too, and of the blank lines that their
/// going leaves together, one alone.
fn on_host(head: &str, source: &str) -> String {
    let mut script = String::from(head);
    let (mut app_only, mut blank) = (false, head.ends_with("\n\n"));
    for line in source.lines() {
        let text = line.trim_start();
        if app_only {
            app_only = text != APP_ONLY_END;
            continue;
        }
        if text.starts_with(APP_ONLY) {
            app_only = true;
            continue;
        }
        if line.trim().is_empty() {
            if blank {
                continue;
            }
            blank = true;
        } else {
            blank = false;
        }
        script.push_str(line);
        script.push('\n');
    }
    script
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_host_s_script_is_its_head_and_the_app_s_without_its_own_parts() {
        let script = on_host(
            "# head\n\n",
            "one\n\n# {{ the app's\nssh\n# }}\n\ntwo\n    # {{ indented\n    ssh\n    # }}\nthree\n",
        );
        assert_eq!(script, "# head\n\none\n\ntwo\nthree\n");
    }

    #[test]
    fn each_shell_s_parts_of_the_app_s_panes_open_and_end_in_turn() {
        for source in [ZSH, BASH, FISH] {
            let mut open = false;
            for line in source.lines().map(str::trim_start) {
                if line.starts_with(APP_ONLY) {
                    assert!(!open, "{line}");
                    open = true;
                } else if line == APP_ONLY_END {
                    assert!(open);
                    open = false;
                } else {
                    assert!(!line.starts_with("# }"), "{line}");
                }
            }
            assert!(!open);
        }
    }

    #[test]
    fn fish_s_file_on_a_host_begins_with_the_mark_that_tells_it_lokyr_s() {
        // The install replaces, and the removal takes away, a file of that
        // first line alone.
        let first = fish().lines().next().map(str::to_owned);
        assert!(
            first
                .as_deref()
                .is_some_and(|line| line.starts_with("# lokyr-shell-integration")),
            "{first:?}"
        );
    }

    #[test]
    fn a_host_s_integration_has_no_variable_nor_ssh_of_the_app_s() {
        for (script, head) in [(zsh(), ZSH_HEAD), (bash(), BASH_HEAD), (fish(), FISH_HEAD)] {
            assert!(script.starts_with(head));
            assert!(script.contains("_lokyr_precmd") || script.contains("_lokyr_prompt_start"));
            assert!(script.contains("\\e]7;file://"));
            for gone in [
                "LOKYR_",
                "+ssh-term",
                "function ssh",
                "_lokyr_define_ssh",
                "__lokyr_wrap_ssh",
                "XDG_DATA_DIRS",
                "# {{",
                "# }}",
            ] {
                assert!(!script.contains(gone), "{gone} in {script}");
            }
        }
        // bash's steps aside where the app's own loads after the user's files.
        assert!(BASH.contains("_lokyr_injecting=1"));
        assert!(bash().contains("${_lokyr_injecting-}"));
    }

    #[test]
    fn a_host_s_integration_reads_as_its_shell_s_script() {
        for (shell, script) in [("zsh", zsh()), ("bash", bash()), ("fish", fish())] {
            let Ok(mut child) = std::process::Command::new(shell)
                .arg("-n")
                .stdin(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .spawn()
            else {
                eprintln!("no {shell} here");
                continue;
            };
            {
                use std::io::Write;
                let mut input = child.stdin.take().unwrap();
                input.write_all(script.as_bytes()).unwrap();
            }
            let output = child.wait_with_output().unwrap();
            assert!(
                output.status.success(),
                "{shell}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
    }
}
