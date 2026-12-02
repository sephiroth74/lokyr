//! The icon of a card's header, of its pane's program: the config's own,
//! `[plugins.splits] icons`, before the built-in ones; an AI agent's
//! sparkle; a program that the table knows, its mark; any other, a shell
//! as well, the terminal.

use std::collections::BTreeMap;

use lokyr_plugin_sdk::message::Data;
use lokyr_plugin_sdk::view::is_icon;

/// The icon of a program that no table names, a shell's too.
pub const TERMINAL: &str = "terminal";

/// The icon of an AI agent, of whatever program runs it.
pub const AGENT: &str = "sparkle";

/// The built-in icons of programs, by their names in lowercase, as a
/// pane's label gives them, in their order: each one of the host's icons.
/// A name of a version after it, as `python3.12`, is found without it.
pub const PROGRAMS: &[(&str, &str)] = &[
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
    ("clj", "clojure"),
    ("clojure", "clojure"),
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

/// The config's own icons of programs, `[plugins.splits] icons`, by their
/// programs' names in lowercase, each one of the host's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Icons {
    own: BTreeMap<String, String>,
}

impl Icons {
    /// The icons of `config`, the section's `icons`, and the entries of it
    /// whose icon the host has not, `program = "icon"` each, which it
    /// leaves out alone, the others holding.
    pub fn of(config: Option<&Data>) -> (Self, Vec<String>) {
        let mut icons = Self::default();
        let mut refused = Vec::new();
        let Some(Data::Map(entries)) = config else {
            return (icons, refused);
        };
        for (program, icon) in entries {
            match icon {
                Data::Text(icon) if is_icon(icon) => {
                    icons.own.insert(program.to_lowercase(), icon.clone());
                }
                Data::Text(icon) => refused.push(format!("{program} = \"{icon}\"")),
                _ => refused.push(program.clone()),
            }
        }
        (icons, refused)
    }

    /// The icon of a pane whose program is `program`, as its label tells
    /// it, where an AI agent, `agent`, of its name, runs or not: the
    /// config's of the agent's name or of the program's, an agent's
    /// sparkle, the built-in one of the program's, or the terminal.
    pub fn of_program(&self, program: Option<&str>, agent: Option<&str>) -> &str {
        let own = |name: &str| names(name).find_map(|name| self.own.get(&name));
        if let Some(icon) = agent.and_then(own).or_else(|| program.and_then(own)) {
            return icon;
        }
        if agent.is_some() {
            return AGENT;
        }
        program
            .and_then(|program| names(program).find_map(|name| built_in(&name)))
            .unwrap_or(TERMINAL)
    }
}

/// The built-in icon of the program of `name`, in lowercase.
fn built_in(name: &str) -> Option<&'static str> {
    PROGRAMS
        .binary_search_by(|(known, _)| (*known).cmp(name))
        .ok()
        .map(|index| PROGRAMS[index].1)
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
        assert!(PROGRAMS.windows(2).all(|pair| pair[0].0 < pair[1].0));
        for (program, icon) in PROGRAMS {
            assert!(is_icon(icon), "{program}'s {icon}");
            assert_eq!(*program, program.to_lowercase());
        }
    }

    #[test]
    fn a_program_takes_its_mark_and_a_version_after_its_name_is_found_without_it() {
        let icons = Icons::default();
        let of = |program: &str| icons.of_program(Some(program), None).to_owned();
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
        assert_eq!(of("zsh"), TERMINAL);
        assert_eq!(of("-zsh"), TERMINAL);
        assert_eq!(of("make"), TERMINAL);
        assert_eq!(of("3"), TERMINAL);
        assert_eq!(icons.of_program(None, None), TERMINAL);
    }

    #[test]
    fn an_agent_sparkles_whatever_program_runs_it() {
        let icons = Icons::default();
        assert_eq!(icons.of_program(Some("node"), Some("claude")), AGENT);
        assert_eq!(icons.of_program(None, Some("codex")), AGENT);
    }

    #[test]
    fn the_config_s_icons_come_before_the_built_in_ones_and_an_unknown_one_goes_alone() {
        let entries = Data::Map(BTreeMap::from([
            ("lazydocker".to_owned(), Data::Text("kubernetes".to_owned())),
            ("Make".to_owned(), Data::Text("zap".to_owned())),
            ("claude".to_owned(), Data::Text("hubot".to_owned())),
            ("cargo".to_owned(), Data::Text("crab".to_owned())),
            ("odd".to_owned(), Data::Integer(1)),
        ]));
        let (icons, refused) = Icons::of(Some(&entries));
        assert_eq!(refused, ["cargo = \"crab\"", "odd"]);
        assert_eq!(icons.of_program(Some("lazydocker"), None), "kubernetes");
        // A name in any case, a version after it.
        assert_eq!(icons.of_program(Some("make"), None), "zap");
        assert_eq!(icons.of_program(Some("make4.4"), None), "zap");
        // The refused one's program keeps its built-in icon.
        assert_eq!(icons.of_program(Some("cargo"), None), "rust");
        // An agent of the config's own icon, by its name, whatever runs it.
        assert_eq!(icons.of_program(Some("node"), Some("claude")), "hubot");
        assert_eq!(icons.of_program(Some("node"), Some("codex")), AGENT);
        assert_eq!(Icons::of(None), (Icons::default(), Vec::new()));
    }
}
