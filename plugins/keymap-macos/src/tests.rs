//! The plugin against the SDK's fake host, which records what it does.

use lokyr_plugin_sdk::fake::FakeHost;

use super::*;

/// The plugin's name, as its calls give it.
const NAME: &str = "lokyr/keymap-macos";

/// The config's guide, whose table of the defaults tells the plugin's keys.
const GUIDE: &str = include_str!("../../../docs/CONFIGURATION.md");

/// The keys and the commands of `bindings`, each of no argument and of the
/// context `when`.
fn unargued<'a>(
    bindings: &'a [lokyr_plugin_sdk::host::Binding],
    when: Option<&str>,
) -> Vec<(&'a str, &'a str)> {
    bindings
        .iter()
        .map(|binding| {
            assert_eq!((binding.args.len(), binding.when.as_deref()), (0, when));
            (binding.keys.as_str(), binding.command.as_str())
        })
        .collect()
}

#[test]
fn it_binds_its_keys_in_their_order_and_registers_no_command() {
    let mut host = FakeHost::new(NAME);
    host.activate(&mut KeymapMacos).unwrap();
    assert!(host.commands().is_empty());
    let (plain, rest) = host.bindings().split_at(BINDINGS.len());
    let (windows, rest) = rest.split_at(ARGUED.len());
    let (directed, rest) = rest.split_at(DIRECTED.len());
    let (blocks, rest) = rest.split_at(BLOCKS.len());
    let (selected, rest) = rest.split_at(BLOCK_SELECTED.len());
    let (suggestion, rest) = rest.split_at(SUGGESTION.len());
    let (completions, rest) = rest.split_at(COMPLETIONS.len());
    let (in_panels, rest) = rest.split_at(IN_PANELS.len());
    let (copy_mode, counts) = rest.split_at(COPY_MODE.len());
    let bound: Vec<(&str, &str)> = plain
        .iter()
        .map(|binding| {
            assert_eq!((binding.args.len(), &binding.when), (0, &None));
            (binding.keys.as_str(), binding.command.as_str())
        })
        .collect();
    assert_eq!(bound, BINDINGS);
    // Then those of an argument.
    let argued: Vec<(&str, &str, &str, i64)> = windows
        .iter()
        .map(|binding| {
            let [(name, Value::Integer(value))] = binding.args.iter().collect::<Vec<_>>()[..]
            else {
                panic!("one argument, a whole number: {binding:?}");
            };
            (
                binding.keys.as_str(),
                binding.command.as_str(),
                name.as_str(),
                *value,
            )
        })
        .collect();
    assert_eq!(argued, ARGUED);
    // Then those of a direction.
    let pointed: Vec<(&str, &str, &str)> = directed
        .iter()
        .map(|binding| {
            let [(name, Value::String(value))] = binding.args.iter().collect::<Vec<_>>()[..] else {
                panic!("one argument, a text: {binding:?}");
            };
            assert_eq!(name, "direction");
            (
                binding.keys.as_str(),
                binding.command.as_str(),
                value.as_str(),
            )
        })
        .collect();
    assert_eq!(pointed, DIRECTED);
    // Then the blocks' selection's, ⌘↑ and ⌘↓ after the prompts' jumps, and
    // the keys of a block selected, of its context.
    assert_eq!(unargued(blocks, None), BLOCKS);
    assert_eq!(unargued(selected, Some(IN_BLOCK)), BLOCK_SELECTED);
    // And those of the line suggested at the prompt.
    assert_eq!(unargued(suggestion, Some(IN_SUGGESTION)), SUGGESTION);
    // And those of the completions' popup, of an argument or none.
    let popup: Vec<_> = completions
        .iter()
        .map(|binding| {
            let argument = binding.args.iter().next();
            assert!(binding.args.len() <= 1);
            (
                binding.keys.as_str(),
                binding.command.as_str(),
                argument.map(|(name, value)| (name.as_str(), value.clone())),
                binding.when.as_deref().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(popup, COMPLETIONS);
    let jumps: Vec<&str> = BINDINGS
        .iter()
        .filter(|(keys, _)| BLOCKS.iter().any(|(blocks, _)| blocks == keys))
        .map(|(_, command)| *command)
        .collect();
    assert_eq!(jumps, ["pane.prompt-previous", "pane.prompt-next"]);
    // Then those of a panel's context.
    let panels: Vec<(&str, &str, &str, i64, &str)> = in_panels
        .iter()
        .map(|binding| {
            let [(name, Value::Integer(value))] = binding.args.iter().collect::<Vec<_>>()[..]
            else {
                panic!("one argument, a whole number: {binding:?}");
            };
            (
                binding.keys.as_str(),
                binding.command.as_str(),
                name.as_str(),
                *value,
                binding.when.as_deref().unwrap_or_default(),
            )
        })
        .collect();
    assert_eq!(panels, IN_PANELS);
    // Then the copy mode's, of its context.
    let copying: Vec<(&str, &str, &str, &str)> = copy_mode
        .iter()
        .map(|binding| {
            let [(name, Value::String(value))] = binding.args.iter().collect::<Vec<_>>()[..] else {
                panic!("one argument, a text: {binding:?}");
            };
            assert_eq!(binding.when.as_deref(), Some(IN_COPY_MODE));
            (
                binding.keys.as_str(),
                binding.command.as_str(),
                name.as_str(),
                value.as_str(),
            )
        })
        .collect();
    assert_eq!(copying, COPY_MODE);
    let digits: Vec<(&str, i64)> = counts
        .iter()
        .map(|binding| {
            assert_eq!(
                (binding.command.as_str(), binding.when.as_deref()),
                ("copy-mode.count", Some(IN_COPY_MODE))
            );
            let [(name, Value::Integer(value))] = binding.args.iter().collect::<Vec<_>>()[..]
            else {
                panic!("one argument, a whole number: {binding:?}");
            };
            assert_eq!(name, "digit");
            (binding.keys.as_str(), *value)
        })
        .collect();
    assert_eq!(digits, COPY_MODE_COUNTS);
}

#[test]
fn the_guide_s_table_of_the_defaults_is_the_plugin_s_keys() {
    let section = GUIDE
        .split_once("\n## `[keys]`\n")
        .and_then(|(_, rest)| {
            rest.split_once("\nThe defaults, of the built-in plugin `keymap-macos`")
        })
        .and_then(|(_, rest)| rest.split_once("\n| Keys | Command | What it does |\n"))
        .map(|(_, rest)| rest)
        .expect("the guide's `[keys]` has its defaults");
    // Markdown's spans of code, of one backtick or of more around one, as
    // `` cmd+` `` writes a key of a backtick.
    let quoted = |cell: &str| -> Vec<String> {
        let mut spans = Vec::new();
        let mut rest = cell;
        while let Some(start) = rest.find('`') {
            let ticks = rest[start..].chars().take_while(|&c| c == '`').count();
            let body = &rest[start + ticks..];
            let Some(end) = body.find(&"`".repeat(ticks)) else {
                break;
            };
            let code = &body[..end];
            let padded =
                ticks > 1 && code.len() > 2 && code.starts_with(' ') && code.ends_with(' ');
            spans.push(
                if padded {
                    &code[1..code.len() - 1]
                } else {
                    code
                }
                .to_owned(),
            );
            rest = &body[end + ticks..];
        }
        spans
    };
    let mut told = Vec::new();
    for row in section
        .lines()
        .take_while(|line| line.starts_with('|'))
        .skip(1)
    {
        let cells: Vec<&str> = row.split(" | ").collect();
        let [keys, command, ..] = cells[..] else {
            panic!("a row of the keys, the command and what it does: {row}");
        };
        let command = quoted(command);
        assert_eq!(command.len(), 1, "a row of one command: {row}");
        for keys in quoted(keys.trim_start_matches("| ")) {
            told.push((keys, command[0].clone()));
        }
    }
    let mut bound: Vec<(String, String)> = BINDINGS
        .iter()
        .map(|&(keys, command)| (keys.to_owned(), command.to_owned()))
        .chain(
            ARGUED
                .iter()
                .map(|&(keys, command, ..)| (keys.to_owned(), command.to_owned())),
        )
        .chain(
            DIRECTED
                .iter()
                .map(|&(keys, command, _)| (keys.to_owned(), command.to_owned())),
        )
        .chain(
            BLOCKS
                .iter()
                .chain(&BLOCK_SELECTED)
                .chain(&SUGGESTION)
                .map(|&(keys, command)| (keys.to_owned(), command.to_owned())),
        )
        .chain(
            COMPLETIONS
                .iter()
                .map(|(keys, command, ..)| ((*keys).to_owned(), (*command).to_owned())),
        )
        .chain(
            IN_PANELS
                .iter()
                .map(|&(keys, command, ..)| (keys.to_owned(), command.to_owned())),
        )
        .chain(
            COPY_MODE
                .iter()
                .map(|&(keys, command, ..)| (keys.to_owned(), command.to_owned())),
        )
        .chain(
            COPY_MODE_COUNTS
                .iter()
                .map(|&(keys, _)| (keys.to_owned(), "copy-mode.count".to_owned())),
        )
        .collect();
    told.sort();
    bound.sort();
    assert_eq!(told, bound);
}
