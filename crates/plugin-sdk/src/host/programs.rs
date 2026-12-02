//! The icons of programs, by their names, which a pane's header shows of
//! the program in its foreground: the built-in ones, of the marks of
//! programs, languages and AI agents among the host's icons, and those of a
//! plugin's own, which it gives the host over them.

use std::collections::BTreeMap;

use crate::view::is_icon;

/// The icon of a program that no table names, a shell's too.
pub const TERMINAL_ICON: &str = "terminal";

/// The icon of an AI agent of no mark of its own, of whatever program runs
/// it.
pub const AGENT_ICON: &str = "sparkle";

/// The most icons of programs that a plugin gives the host.
pub const MOST_PROGRAM_ICONS: usize = 256;

/// The most characters of a program's name that a plugin gives an icon.
pub const LONGEST_PROGRAM_NAME: usize = 64;

/// The built-in icons of programs, by their names in lowercase, as a
/// pane's label gives them, in their order, each one of the host's icons:
/// an AI agent's of its mark where the host has it, as `claude`'s. A name
/// of a version after it, as `python3.12`, is found without it.
pub const PROGRAM_ICONS: &[(&str, &str)] = &[
    ("autossh", "remote"),
    ("bat", "book"),
    ("brew", "homebrew"),
    ("btop", "pulse"),
    ("bun", "bun"),
    ("bundle", "ruby"),
    ("bunx", "bun"),
    ("c++", "cplusplus"),
    ("cabal", "haskell"),
    ("cargo", "rust"),
    ("cc", "c"),
    ("clang", "c"),
    ("clang++", "cplusplus"),
    ("claude", "claude"),
    ("clj", "clojure"),
    ("clojure", "clojure"),
    ("codex", "openai"),
    ("copilot", "copilot"),
    ("cursor-agent", "cursor"),
    ("dart", "dart"),
    ("deno", "javascript"),
    ("docker", "docker"),
    ("docker-compose", "docker"),
    ("dotnet", "dotnet"),
    ("elixir", "elixir"),
    ("emacs", "emacs"),
    ("emacsclient", "emacs"),
    ("erl", "erlang"),
    ("flutter", "flutter"),
    ("g++", "cplusplus"),
    ("gcc", "c"),
    ("gem", "ruby"),
    ("gemini", "google"),
    ("gh", "github"),
    ("ghc", "haskell"),
    ("ghci", "haskell"),
    ("git", "git"),
    ("gitui", "git"),
    ("glab", "gitlab"),
    ("go", "go"),
    ("gradle", "gradle"),
    ("gradlew", "gradle"),
    ("htop", "pulse"),
    ("iex", "elixir"),
    ("ipython", "python"),
    ("irb", "ruby"),
    ("java", "java"),
    ("javac", "java"),
    ("jshell", "java"),
    ("julia", "julia"),
    ("k9s", "kubernetes"),
    ("kotlin", "kotlin"),
    ("kotlinc", "kotlin"),
    ("kubectl", "kubernetes"),
    ("lazydocker", "docker"),
    ("lazygit", "git"),
    ("lein", "clojure"),
    ("less", "book"),
    ("lua", "lua"),
    ("luajit", "lua"),
    ("man", "book"),
    ("mariadb", "mysql"),
    ("mix", "elixir"),
    ("mongo", "mongodb"),
    ("mongosh", "mongodb"),
    ("more", "book"),
    ("mosh", "remote"),
    ("most", "book"),
    ("mvn", "maven"),
    ("mysql", "mysql"),
    ("nano", "nano"),
    ("node", "nodejs"),
    ("npm", "npm"),
    ("npx", "nodejs"),
    ("nvim", "neovim"),
    ("ocaml", "ocaml"),
    ("perl", "perl"),
    ("pgcli", "postgresql"),
    ("php", "php"),
    ("pip", "python"),
    ("pnpm", "pnpm"),
    ("pnpx", "pnpm"),
    ("poetry", "python"),
    ("psql", "postgresql"),
    ("python", "python"),
    ("r", "r"),
    ("rails", "ruby"),
    ("rake", "ruby"),
    ("rebar", "erlang"),
    ("redis-cli", "redis"),
    ("redis-server", "redis"),
    ("rscript", "r"),
    ("ruby", "ruby"),
    ("rustc", "rust"),
    ("rustup", "rust"),
    ("sbt", "scala"),
    ("scala", "scala"),
    ("sftp", "remote"),
    ("sqlite", "sqlite"),
    ("ssh", "remote"),
    ("stack", "haskell"),
    ("swift", "swift"),
    ("swiftc", "swift"),
    ("terraform", "terraform"),
    ("tig", "git"),
    ("tmux", "tmux"),
    ("tofu", "terraform"),
    ("top", "pulse"),
    ("ts-node", "typescript"),
    ("tsc", "typescript"),
    ("tsx", "typescript"),
    ("utop", "ocaml"),
    ("uv", "python"),
    ("uvx", "python"),
    ("vi", "vim"),
    ("view", "vim"),
    ("vim", "vim"),
    ("vimdiff", "vim"),
    ("yarn", "yarn"),
    ("zig", "zig"),
];

/// The icon of a pane whose program is `program`, as its label tells it,
/// where an AI agent of its name, `agent`, runs or not: of `own`, the
/// icons of programs by their names in lowercase, of the agent's name or
/// the program's; an agent's mark, of its name, or else the sparkle; the
/// built-in one of the program's; or the terminal.
pub fn program_icon<'a>(
    own: &'a BTreeMap<String, String>,
    program: Option<&str>,
    agent: Option<&str>,
) -> &'a str {
    if let Some(icon) = own_program_icon(own, program, agent) {
        return icon;
    }
    let built_in = |name: &str| names(name).find_map(|name| built_in(&name));
    if let Some(agent) = agent {
        return built_in(agent).unwrap_or(AGENT_ICON);
    }
    program.and_then(built_in).unwrap_or(TERMINAL_ICON)
}

/// The icon of `own`, the icons of programs by their names in lowercase,
/// of a pane whose program is `program`, where an AI agent of its name,
/// `agent`, runs or not: of the agent's name, or else of the program's;
/// none where `own` names neither, as [`program_icon`] finds it first.
pub fn own_program_icon<'a>(
    own: &'a BTreeMap<String, String>,
    program: Option<&str>,
    agent: Option<&str>,
) -> Option<&'a str> {
    let own = |name: &str| names(name).find_map(|name| own.get(&name).map(String::as_str));
    agent.and_then(own).or_else(|| program.and_then(own))
}

/// Whether `icons`, a plugin's icons of programs, the host takes:
/// [`MOST_PROGRAM_ICONS`] at most, each of a name of 1 to
/// [`LONGEST_PROGRAM_NAME`] characters in lowercase, of no control
/// character, and of one of the host's icons.
pub fn check_program_icons(icons: &BTreeMap<String, String>) -> Result<(), String> {
    if icons.len() > MOST_PROGRAM_ICONS {
        return Err(format!(
            "a plugin gives {MOST_PROGRAM_ICONS} icons of programs at most, not {}",
            icons.len()
        ));
    }
    for (program, icon) in icons {
        let length = program.chars().count();
        if length == 0
            || length > LONGEST_PROGRAM_NAME
            || program.chars().any(char::is_control)
            || program.to_lowercase() != *program
        {
            return Err(format!(
                "a program's name has 1 to {LONGEST_PROGRAM_NAME} characters in lowercase, of no \
                 control character"
            ));
        }
        if !is_icon(icon) {
            return Err(format!("`{icon}` is not one of the host's icons"));
        }
    }
    Ok(())
}

/// The built-in icon of the program of `name`, in lowercase.
fn built_in(name: &str) -> Option<&'static str> {
    PROGRAM_ICONS
        .binary_search_by(|(known, _)| (*known).cmp(name))
        .ok()
        .map(|index| PROGRAM_ICONS[index].1)
}

/// The names that a program of `program` is found by, in their order: in
/// lowercase, without the `-` before a login shell's; and, of a version
/// after it, as `python3.12` or `sqlite3`, without its digits and dots.
fn names(program: &str) -> impl Iterator<Item = String> {
    let name = program.trim_start_matches('-').to_lowercase();
    let bare = name
        .trim_end_matches(|c: char| c.is_ascii_digit() || c == '.')
        .to_owned();
    let bare = (!bare.is_empty() && bare != name).then_some(bare);
    std::iter::once(name).chain(bare)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_built_in_icons_are_in_order_and_the_host_s() {
        assert!(PROGRAM_ICONS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (program, icon) in PROGRAM_ICONS {
            assert!(is_icon(icon), "{program}'s {icon}");
            assert_eq!(*program, program.to_lowercase());
        }
        assert!(is_icon(TERMINAL_ICON) && is_icon(AGENT_ICON));
    }

    #[test]
    fn a_program_takes_its_mark_and_a_version_after_its_name_is_found_without_it() {
        let none = BTreeMap::new();
        let of = |program: &str| program_icon(&none, Some(program), None).to_owned();
        assert_eq!(of("cargo"), "rust");
        assert_eq!(of("nvim"), "neovim");
        assert_eq!(of("python3"), "python");
        assert_eq!(of("python3.12"), "python");
        assert_eq!(of("pip3"), "python");
        assert_eq!(of("sqlite3"), "sqlite");
        assert_eq!(of("R"), "r");
        assert_eq!(of("htop"), "pulse");
        assert_eq!(of("less"), "book");
        assert_eq!(of("ssh"), "remote");
        // A shell, a login shell's name, and a program that the table
        // does not know: the terminal's.
        assert_eq!(of("zsh"), TERMINAL_ICON);
        assert_eq!(of("-zsh"), TERMINAL_ICON);
        assert_eq!(of("make"), TERMINAL_ICON);
        assert_eq!(of("3"), TERMINAL_ICON);
        assert_eq!(program_icon(&none, None, None), TERMINAL_ICON);
    }

    #[test]
    fn an_agent_takes_its_mark_whatever_program_runs_it_or_else_the_sparkle() {
        let none = BTreeMap::new();
        assert_eq!(program_icon(&none, Some("node"), Some("claude")), "claude");
        assert_eq!(program_icon(&none, None, Some("codex")), "openai");
        assert_eq!(program_icon(&none, Some("node"), Some("gemini")), "google");
        assert_eq!(program_icon(&none, None, Some("copilot")), "copilot");
        assert_eq!(program_icon(&none, None, Some("cursor-agent")), "cursor");
        assert_eq!(program_icon(&none, Some("node"), Some("aider")), AGENT_ICON);
        // Of its program's name alone, an agent's mark too.
        assert_eq!(program_icon(&none, Some("claude"), None), "claude");
    }

    #[test]
    fn a_plugin_s_own_icons_come_first_by_the_agent_s_name_or_the_program_s() {
        let own = BTreeMap::from([
            ("make".to_owned(), "zap".to_owned()),
            ("claude".to_owned(), "hubot".to_owned()),
        ]);
        assert_eq!(program_icon(&own, Some("Make"), None), "zap");
        assert_eq!(program_icon(&own, Some("make4.4"), None), "zap");
        assert_eq!(program_icon(&own, Some("node"), Some("claude")), "hubot");
        assert_eq!(program_icon(&own, Some("node"), Some("codex")), "openai");
        assert_eq!(program_icon(&own, Some("cargo"), None), "rust");
    }

    #[test]
    fn the_host_takes_icons_of_names_in_lowercase_of_its_own_icons_within_their_bounds() {
        let icons = |pairs: &[(&str, &str)]| -> BTreeMap<String, String> {
            pairs
                .iter()
                .map(|(program, icon)| ((*program).to_owned(), (*icon).to_owned()))
                .collect()
        };
        assert!(check_program_icons(&icons(&[("lazydocker", "docker")])).is_ok());
        assert!(check_program_icons(&BTreeMap::new()).is_ok());
        assert!(check_program_icons(&icons(&[("lazydocker", "crab")])).is_err());
        assert!(check_program_icons(&icons(&[("Make", "zap")])).is_err());
        assert!(check_program_icons(&icons(&[("", "zap")])).is_err());
        assert!(check_program_icons(&icons(&[("a\nb", "zap")])).is_err());
        let long = "x".repeat(LONGEST_PROGRAM_NAME + 1);
        assert!(check_program_icons(&icons(&[(long.as_str(), "zap")])).is_err());
        let many: BTreeMap<String, String> = (0..=MOST_PROGRAM_ICONS)
            .map(|at| (format!("p{at}"), "zap".to_owned()))
            .collect();
        assert!(check_program_icons(&many).is_err());
    }
}
