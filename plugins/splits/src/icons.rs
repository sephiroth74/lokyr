//! The icons of programs of the config's own, `[plugins.splits] icons`,
//! over the host's built-in ones, of a card's header, and which the plugin
//! gives the host for the headers that it draws, a floating pane's.

use std::collections::BTreeMap;

use lokyr_plugin_sdk::host::{LONGEST_PROGRAM_NAME, MOST_PROGRAM_ICONS, program_icon};
use lokyr_plugin_sdk::message::Data;
use lokyr_plugin_sdk::view::is_icon;

/// The config's own icons of programs, by their programs' names in
/// lowercase, each one of the host's.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Icons {
    own: BTreeMap<String, String>,
}

impl Icons {
    /// The icons of `config`, the section's `icons`, and the entries of it
    /// that the host would not take, `program = "icon"` each, of an icon
    /// that it has not or a name too long, past the most that it takes too,
    /// which it leaves out alone, the others holding.
    pub fn of(config: Option<&Data>) -> (Self, Vec<String>) {
        let mut icons = Self::default();
        let mut refused = Vec::new();
        let Some(Data::Map(entries)) = config else {
            return (icons, refused);
        };
        for (program, icon) in entries {
            let name = program.to_lowercase();
            let named = !name.is_empty()
                && name.chars().count() <= LONGEST_PROGRAM_NAME
                && !name.chars().any(char::is_control);
            match icon {
                Data::Text(icon)
                    if named && is_icon(icon) && icons.own.len() < MOST_PROGRAM_ICONS =>
                {
                    icons.own.insert(name, icon.clone());
                }
                Data::Text(icon) => refused.push(format!("{program} = \"{icon}\"")),
                _ => refused.push(program.clone()),
            }
        }
        (icons, refused)
    }

    /// The icons by their programs' names in lowercase, as the host takes
    /// them.
    pub fn own(&self) -> &BTreeMap<String, String> {
        &self.own
    }

    /// The icon of a pane whose program is `program`, as its label tells
    /// it, where an AI agent, `agent`, of its name, runs or not, as
    /// [`program_icon`] finds it of the config's own.
    pub fn of_program(&self, program: Option<&str>, agent: Option<&str>) -> &str {
        program_icon(&self.own, program, agent)
    }
}

#[cfg(test)]
mod tests {
    use lokyr_plugin_sdk::host::AGENT_ICON;

    use super::*;

    #[test]
    fn the_config_s_icons_come_before_the_built_in_ones_and_an_unknown_one_goes_alone() {
        let entries = Data::Map(BTreeMap::from([
            ("lazydocker".to_owned(), Data::Text("kubernetes".to_owned())),
            ("Make".to_owned(), Data::Text("zap".to_owned())),
            ("claude".to_owned(), Data::Text("hubot".to_owned())),
            ("cargo".to_owned(), Data::Text("crab".to_owned())),
            ("odd".to_owned(), Data::Integer(1)),
            ("x".repeat(65), Data::Text("zap".to_owned())),
        ]));
        let (icons, refused) = Icons::of(Some(&entries));
        assert_eq!(
            refused,
            [
                "cargo = \"crab\"".to_owned(),
                "odd".to_owned(),
                format!("{} = \"zap\"", "x".repeat(65)),
            ]
        );
        assert_eq!(icons.of_program(Some("lazydocker"), None), "kubernetes");
        // A name in any case, a version after it.
        assert_eq!(icons.of_program(Some("make"), None), "zap");
        assert_eq!(icons.of_program(Some("make4.4"), None), "zap");
        assert_eq!(icons.own().get("make").map(String::as_str), Some("zap"));
        // The refused one's program keeps its built-in icon.
        assert_eq!(icons.of_program(Some("cargo"), None), "rust");
        // An agent of the config's own icon, by its name, whatever runs it;
        // another of its mark, or of the sparkle.
        assert_eq!(icons.of_program(Some("node"), Some("claude")), "hubot");
        assert_eq!(icons.of_program(Some("node"), Some("codex")), "openai");
        assert_eq!(icons.of_program(Some("node"), Some("goose")), AGENT_ICON);
        assert_eq!(Icons::of(None), (Icons::default(), Vec::new()));
    }
}
