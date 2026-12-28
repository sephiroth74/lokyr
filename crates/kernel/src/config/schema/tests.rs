//! The schema against the parser: the same sections and keys, the same
//! defaults, each value that it allows taken and one past them refused,
//! and the example that it makes read whole.

use std::collections::BTreeSet;
use std::path::Path;

use serde_json::{Map, Value};
use toml_edit::{DocumentMut, Item};

use super::super::{Config, sections};
use super::{Ordered, SCHEMA};

/// The schema's keys of its own, which no section of the parser's is.
const OWN: [&str; 4] = ["config_version", "keys", "triggers", "plugins"];

/// The plugins' schemas, of their sections in the guide's example.
const PLUGINS: [(&str, &str); 10] = [
    (
        "tabs",
        include_str!("../../../../../plugins/tabs/tabs.schema.json"),
    ),
    (
        "splits",
        include_str!("../../../../../plugins/splits/splits.schema.json"),
    ),
    (
        "quick-terminal",
        include_str!("../../../../../plugins/quick-terminal/quick-terminal.schema.json"),
    ),
    (
        "search",
        include_str!("../../../../../plugins/search/search.schema.json"),
    ),
    (
        "command-header",
        include_str!("../../../../../plugins/command-header/command-header.schema.json"),
    ),
    (
        "blocks",
        include_str!("../../../../../plugins/blocks/blocks.schema.json"),
    ),
    (
        "quick-tips",
        include_str!("../../../../../plugins/quick-tips/quick-tips.schema.json"),
    ),
    (
        "links",
        include_str!("../../../../../plugins/links/links.schema.json"),
    ),
    (
        "suggestions",
        include_str!("../../../../../plugins/suggestions/suggestions.schema.json"),
    ),
    (
        "completions",
        include_str!("../../../../../plugins/completions/completions.schema.json"),
    ),
];

fn schema() -> Value {
    serde_json::from_str(SCHEMA).expect("the schema is JSON")
}

fn properties(node: &Value) -> &Map<String, Value> {
    node["properties"]
        .as_object()
        .expect("an object of properties")
}

/// The schema's sections of the parser's, each of its keys.
fn parser_sections(schema: &Value) -> Vec<(String, Map<String, Value>)> {
    properties(schema)
        .iter()
        .filter(|(name, _)| !OWN.contains(&name.as_str()))
        .map(|(name, section)| (name.clone(), properties(section).clone()))
        .collect()
}

fn parses(text: &str) -> bool {
    Config::parse(text, Path::new("config.toml")).is_ok()
}

/// `value` as TOML writes it.
fn toml_of(value: &Value) -> String {
    match value {
        Value::String(text) => serde_json::to_string(text).unwrap(),
        other => other.to_string(),
    }
}

/// `number` as TOML writes it, whole of no fraction.
fn number(number: f64) -> String {
    if number.fract() == 0.0 {
        format!("{}", number as i64)
    } else {
        format!("{number}")
    }
}

#[test]
fn the_schema_reads_as_a_schema_of_the_plugins_subset() {
    if let Err(error) = lokyr_pkg_model::schema::Schema::parse(SCHEMA) {
        panic!("{error}");
    }
}

#[test]
fn the_schema_has_the_parser_s_sections_and_keys_and_back() {
    let schema = schema();
    let mut named = BTreeSet::new();
    for (name, keys) in parser_sections(&schema) {
        let (_, parsed) = sections()
            .into_iter()
            .find(|(section, _)| *section == name)
            .unwrap_or_else(|| panic!("[{name}] is no section of the parser's"));
        let schema_keys: BTreeSet<&str> = keys.keys().map(String::as_str).collect();
        let parser_keys: BTreeSet<&str> = parsed.iter().copied().collect();
        assert_eq!(schema_keys, parser_keys, "[{name}]");
        named.insert(name);
    }
    let parser: BTreeSet<String> = sections()
        .iter()
        .map(|(name, _)| (*name).to_owned())
        .collect();
    assert_eq!(named, parser);
}

#[test]
fn the_schema_s_defaults_are_the_parser_s() {
    let schema = schema();
    let written: DocumentMut = Config::default()
        .written(false)
        .parse()
        .expect("the defaults read");
    let same = |json: &Value, toml: &toml_edit::Value| match (json, toml) {
        (Value::Bool(a), toml_edit::Value::Boolean(b)) => a == b.value(),
        (Value::Number(a), toml_edit::Value::Integer(b)) => a.as_f64() == Some(*b.value() as f64),
        (Value::Number(a), toml_edit::Value::Float(b)) => {
            (a.as_f64().unwrap() - b.value()).abs() < 1e-6
        }
        (Value::String(a), toml_edit::Value::String(b)) => a == b.value(),
        (Value::Array(a), toml_edit::Value::Array(b)) => {
            a.len() == b.len()
                && a.iter()
                    .zip(b.iter())
                    .all(|(a, b)| a.as_str().is_some_and(|a| b.as_str() == Some(a)))
        }
        _ => false,
    };
    for (name, keys) in parser_sections(&schema) {
        for (key, node) in &keys {
            let parsed = written
                .get(&name)
                .and_then(|section| section.get(key))
                .and_then(Item::as_value);
            match (node.get("default"), parsed) {
                (None, None) => {}
                (Some(default), Some(parsed)) => {
                    assert!(
                        same(default, parsed),
                        "[{name}] {key}: {default} against {parsed}"
                    );
                }
                other => panic!("[{name}] {key}: {other:?}"),
            }
        }
    }
    let version = &properties(&schema)["config_version"];
    assert!(same(
        &version["default"],
        written["config_version"].as_value().unwrap()
    ));
}

#[test]
fn each_value_that_the_schema_allows_reads_and_one_past_them_does_not() {
    let schema = schema();
    let mut problems = Vec::new();
    let mut check = |holds: bool, problem: String| {
        if !holds {
            problems.push(problem);
        }
    };
    for (name, keys) in parser_sections(&schema) {
        for (key, node) in &keys {
            let set = |value: &str| format!("[{name}]\n{key} = {value}\n");
            if let Some(choices) = node.get("enum").and_then(Value::as_array) {
                for choice in choices {
                    let value = toml_of(choice);
                    check(
                        parses(&set(&value)),
                        format!("[{name}] {key} = {value} refused"),
                    );
                }
                let wrong = if choices[0].is_string() {
                    "\"not-a-value\""
                } else {
                    "999999"
                };
                check(
                    !parses(&set(wrong)),
                    format!("[{name}] {key} = {wrong} taken"),
                );
            }
            let (Some(least), Some(most)) = (
                node.get("minimum").and_then(Value::as_f64),
                node.get("maximum").and_then(Value::as_f64),
            ) else {
                continue;
            };
            for within in [least, most] {
                check(
                    parses(&set(&number(within))),
                    format!("[{name}] {key} = {within} refused"),
                );
            }
            for past in [least - 1.0, most + 1.0] {
                check(
                    !parses(&set(&number(past))),
                    format!("[{name}] {key} = {past} taken"),
                );
            }
            // A number takes a fraction, an integer none.
            let fraction = least + 0.5;
            if fraction <= most {
                let whole = node["type"] == "integer";
                check(
                    parses(&set(&number(fraction))) != whole,
                    format!("[{name}] {key} = {fraction}, of the type {}", node["type"]),
                );
            }
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
    assert!(parses("config_version = 1\n"));
    assert!(!parses("config_version = 2\n"));
}

#[test]
fn every_key_has_its_platforms_its_guide_s_text_and_an_example() {
    let schema = schema();
    // A section's own text, if it has one, before its keys'.
    for (name, section) in properties(&schema) {
        if name != "config_version" {
            assert!(section["x-guide"].is_string(), "[{name}]");
        }
    }
    for (name, keys) in parser_sections(&schema) {
        for (key, node) in &keys {
            let platforms = node["x-platforms"].as_array();
            assert!(
                platforms.is_some_and(|names| !names.is_empty()),
                "[{name}] {key}"
            );
            // Of its own text, or of its group's first key's.
            let first = node["x-group"]
                .as_array()
                .and_then(|group| group.first())
                .and_then(Value::as_str)
                .unwrap_or(key);
            assert!(keys[first]["x-guide"].is_string(), "[{name}] {key}");
            assert!(node["x-example"].is_string(), "[{name}] {key}");
        }
    }
}

#[test]
fn the_example_that_the_schemas_make_reads_whole_and_holds_every_key() {
    let schema = schema();
    let own = properties(&schema);
    let mut text = format!(
        "config_version = {}\n",
        own["config_version"]["x-example"].as_str().unwrap()
    );
    let mut wanted = Vec::new();
    let mut section = |text: &mut String, name: &str, keys: &Map<String, Value>| {
        text.push_str(&format!("\n[{name}]\n"));
        for (key, node) in keys {
            if let Some(example) = node["x-example"].as_str() {
                text.push_str(&format!("{key} = {example}\n"));
                wanted.push((name.to_owned(), key.clone()));
            }
        }
    };
    for (name, keys) in parser_sections(&schema) {
        section(&mut text, &name, &keys);
    }
    text.push_str("\n[keys]\n");
    for line in own["keys"]["x-example-lines"].as_array().unwrap() {
        text.push_str(line.as_str().unwrap());
        text.push('\n');
    }
    for (namespace, plugin) in PLUGINS {
        let plugin: Value = serde_json::from_str(plugin).unwrap();
        section(
            &mut text,
            &format!("plugins.{namespace}"),
            properties(&plugin),
        );
    }
    let config = Config::parse(&text, Path::new("config.toml")).unwrap_or_else(|error| {
        panic!("{error}\n{text}");
    });
    assert_ne!(config, Config::default());
    let read: DocumentMut = text.parse().unwrap();
    for (name, key) in wanted {
        let mut found = Some(read.as_item());
        for part in name.split('.') {
            found = found.and_then(|item| item.get(part));
        }
        assert!(
            found.and_then(|item| item.get(&key)).is_some(),
            "[{name}] {key}"
        );
    }
}

/// Whether `node` is a number's or an integer's of a range, not one of a
/// few values.
fn ranged(node: &Value) -> bool {
    matches!(node["type"].as_str(), Some("number" | "integer")) && node.get("enum").is_none()
}

/// Whether `node` is a text's of any value, not one of a few.
fn free_text(node: &Value) -> bool {
    node["type"] == "string" && node.get("enum").is_none()
}

#[test]
fn every_number_has_its_step_within_its_range_and_every_text_its_bound() {
    let schema = schema();
    let mut nodes: Vec<(String, Value)> = Vec::new();
    for (name, keys) in parser_sections(&schema) {
        for (key, node) in keys {
            nodes.push((format!("[{name}] {key}"), node));
        }
    }
    for (namespace, plugin) in PLUGINS {
        let plugin: Value = serde_json::from_str(plugin).unwrap();
        for (key, node) in properties(&plugin) {
            nodes.push((format!("[plugins.{namespace}] {key}"), node.clone()));
        }
    }
    for (place, node) in nodes {
        if ranged(&node) {
            let step = node["x-step"]
                .as_f64()
                .unwrap_or_else(|| panic!("{place}: no step"));
            let room = node["maximum"].as_f64().unwrap() - node["minimum"].as_f64().unwrap();
            assert!(step > 0.0 && step <= room, "{place}: a step of {step}");
            if node["type"] == "integer" {
                assert_eq!(step.fract(), 0.0, "{place}: a step of {step}");
            }
        }
        let text = if node["type"] == "array" {
            &node["items"]
        } else {
            &node
        };
        if free_text(text) {
            assert!(text["maxLength"].as_u64().is_some(), "{place}: no bound");
        }
    }
}

/// The texts of a form that a key holds to, as an editor's address of
/// `{path}`, which the bounds' test makes as long as it needs.
const SHAPED: [(&str, &str, &str); 5] = [
    ("links", "editor", "x-editor://{path}"),
    (
        "links",
        "search-engine",
        "https://search.example/?q={query}&a=",
    ),
    ("window", "start-directory", "/"),
    ("window", "new-directory", "/"),
    ("window", "background-image", "/"),
];

#[test]
fn a_text_of_its_bound_reads_and_one_past_it_does_not() {
    let schema = schema();
    let mut problems = Vec::new();
    for (name, keys) in parser_sections(&schema) {
        for (key, node) in &keys {
            let list = node["type"] == "array";
            let Some(most) = (if list { &node["items"] } else { node })["maxLength"].as_u64()
            else {
                continue;
            };
            let base = SHAPED
                .iter()
                .find(|(section, shaped, _)| *section == name && shaped == key)
                .map_or("", |(_, _, base)| base);
            let set = |length: u64| {
                let fill = usize::try_from(length).unwrap() - base.chars().count();
                let text = format!("\"{base}{}\"", "a".repeat(fill));
                let value = if list { format!("[{text}]") } else { text };
                format!("[{name}]\n{key} = {value}\n")
            };
            if let Err(error) = Config::parse(&set(most), Path::new("config.toml")) {
                let error = error.to_string();
                problems.push(format!(
                    "[{name}] {key} of {most} characters: {}",
                    error.chars().take(160).collect::<String>()
                ));
                continue;
            }
            let past = Config::parse(&set(most + 1), Path::new("config.toml"))
                .expect_err("a text past its bound");
            assert!(
                past.to_string().contains(&format!(
                    "`{key}` in `[{name}]` is a text of {most} characters at most"
                )),
                "{past}"
            );
            assert_eq!(past.position.map(|at| at.line), Some(2), "{past}");
        }
    }
    assert!(problems.is_empty(), "{problems:#?}");
}

#[test]
fn the_settings_sections_are_the_schema_s_in_its_order_of_the_values_in_force() {
    let config = Config::parse(
        "[font]\nsize = 15\n\n[window]\nscrollbar = \"never\"\n",
        Path::new("config.toml"),
    )
    .unwrap();
    let sections = super::sections(&config);
    let names: Vec<&str> = sections
        .iter()
        .map(|section| section.name.as_str())
        .collect();
    // The parser's, in the guide's order, then the triggers' table, the
    // file's own section of a table of each trigger.
    let mut parser: Vec<&str> = sections_of_the_parser();
    parser.push("triggers");
    assert_eq!(names, parser, "the guide's order, as the parser's");
    let font = &sections[0];
    assert!(font.plugin.is_none());
    assert!(!font.description.is_empty());
    let key = |section: &lokyr_plugin_sdk::host::SettingsSection, name: &str| {
        section
            .keys
            .iter()
            .find(|key| key.name == name)
            .unwrap_or_else(|| panic!("{name}"))
            .clone()
    };
    use lokyr_plugin_sdk::host::SettingKind;
    use lokyr_plugin_sdk::message::Data;
    let size = key(font, "size");
    assert_eq!(size.value, Some(Data::Integer(15)));
    assert_eq!(size.default, Some(Data::Integer(13)));
    assert_eq!(size.platforms, ["macos"]);
    assert!(matches!(
        size.kind,
        SettingKind::Number {
            minimum: Some(4.0),
            maximum: Some(200.0),
            step: Some(1.0),
            integer: false
        }
    ));
    // A key of no default and no value has none; its control told.
    let family = key(font, "family");
    assert_eq!((family.value, family.default), (None, None));
    assert_eq!(family.control.as_deref(), Some("monospaced-family"));
    assert!(matches!(
        family.kind,
        SettingKind::Text {
            max_length: Some(256),
            ..
        }
    ));
    let window = sections
        .iter()
        .find(|section| section.name == "window")
        .unwrap();
    let scrollbar = key(window, "scrollbar");
    assert_eq!(scrollbar.value, Some(Data::Text("never".to_owned())));
    assert!(matches!(scrollbar.kind, SettingKind::Choice { .. }));
    // The first keys in the schema's order, as the guide's.
    assert_eq!(font.keys[0].name, "family");
    assert_eq!(font.keys[1].name, "size");
}

/// The parser's sections' names, in their order.
fn sections_of_the_parser() -> Vec<&'static str> {
    sections().iter().map(|(name, _)| *name).collect()
}

#[test]
fn a_text_that_the_parser_refuses_empty_is_of_one_character_at_least() {
    let schema = schema();
    let mut wrong = Vec::new();
    for (section, keys) in parser_sections(&schema) {
        for (key, node) in &keys {
            if node["type"] != "string" || node.get("enum").is_some() {
                continue;
            }
            let refused = !parses(&format!("[{section}]\n{key} = \"\"\n"));
            let shortest = node.get("minLength").and_then(Value::as_u64).unwrap_or(0);
            if refused != (shortest >= 1) {
                wrong.push(format!(
                    "{section}.{key}: refused {refused}, minLength {shortest}"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_section_and_key_tells_what_it_does_in_words_of_no_markup() {
    let words = |text: &str| !text.trim().is_empty() && !text.contains('<') && !text.ends_with(':');
    let config = Config::default();
    let mut wrong = Vec::new();
    let mut sections = super::sections(&config);
    for (namespace, plugin) in PLUGINS {
        let node: super::Ordered = serde_json::from_str(plugin).unwrap();
        sections.push(super::section(
            namespace,
            Some("lokyr/plugin"),
            &node,
            |_| None,
        ));
    }
    for section in &sections {
        if !words(&section.description) {
            wrong.push(format!("[{}]: {:?}", section.name, section.description));
        }
        for key in &section.keys {
            if !words(&key.description) {
                wrong.push(format!(
                    "{}.{}: {:?}",
                    section.name, key.name, key.description
                ));
            }
            if key.platforms.is_empty() {
                wrong.push(format!("{}.{}: no platforms", section.name, key.name));
            }
        }
    }
    // The schema's plugins' section too, which the guide tells.
    let schema = schema();
    let plugins = schema["properties"]["plugins"]["description"]
        .as_str()
        .unwrap();
    if !words(plugins) {
        wrong.push(format!("[plugins]: {plugins:?}"));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_plugins_sections_are_those_of_the_guide_and_a_group_s_keys_go_together() {
    let schema = schema();
    let listed: Vec<&str> = schema["x-plugin-sections"]
        .as_array()
        .unwrap()
        .iter()
        .map(|name| name.as_str().unwrap())
        .collect();
    let held: Vec<&str> = PLUGINS.iter().map(|(namespace, _)| *namespace).collect();
    assert_eq!(listed, held);
    // Each key of a group is in it, and each of its keys names the same
    // group, the first of which holds its guide's text.
    for (section, keys) in parser_sections(&schema) {
        for (key, node) in &keys {
            let Some(group) = node.get("x-group").and_then(Value::as_array) else {
                continue;
            };
            let group: Vec<&str> = group.iter().map(|key| key.as_str().unwrap()).collect();
            assert!(group.contains(&key.as_str()), "{section}.{key}: {group:?}");
            for member in &group {
                let member_node = keys
                    .get(*member)
                    .unwrap_or_else(|| panic!("{section}.{member} of {key}'s group"));
                assert_eq!(
                    member_node["x-group"], node["x-group"],
                    "{section}.{member} of {key}'s group"
                );
            }
            let first = &keys[group[0]];
            assert!(
                first["x-guide"]
                    .as_str()
                    .is_some_and(|guide| !guide.is_empty()),
                "{section}.{}: the group's text",
                group[0]
            );
        }
    }
}

#[test]
fn a_number_is_its_default_of_the_same_value_whole_or_not() {
    use lokyr_plugin_sdk::host::SettingKind;
    use lokyr_plugin_sdk::message::Data;
    let tabs: super::Ordered = serde_json::from_str(PLUGINS[0].1).unwrap();
    let section = super::section("tabs", Some("lokyr/tabs"), &tabs, |key| {
        (key == "column-width").then_some(Data::Number(200.0))
    });
    let key = section
        .keys
        .iter()
        .find(|key| key.name == "column-width")
        .unwrap();
    assert!(matches!(key.kind, SettingKind::Number { .. }));
    assert_eq!(key.value, key.default);
    assert_eq!(key.value, Some(Data::Integer(200)));
    // A fraction stays one, as the font's size of `15.5`.
    let config = Config::parse("[font]\nsize = 15.5\n", Path::new("config.toml")).unwrap();
    let sections = super::sections(&config);
    let size = sections[0]
        .keys
        .iter()
        .find(|key| key.name == "size")
        .unwrap();
    assert_eq!(size.value, Some(Data::Number(15.5)));
    assert_eq!(size.default, Some(Data::Integer(13)));
}

#[test]
fn a_table_of_entries_of_fields_is_a_map_whose_entries_are_checked() {
    use lokyr_plugin_sdk::host::SettingKind;
    use lokyr_plugin_sdk::message::Data;
    let links: super::Ordered = serde_json::from_str(PLUGINS[7].1).unwrap();
    let section = super::section("links", Some("lokyr/links"), &links, |_| None);
    let hints = section.keys.iter().find(|key| key.name == "hints").unwrap();
    let SettingKind::Map { fields } = &hints.kind else {
        panic!("{:?}", hints.kind);
    };
    let names: Vec<(&str, bool)> = fields
        .iter()
        .map(|field| (field.name.as_str(), field.required))
        .collect();
    assert_eq!(names, [("pattern", true), ("url", false)]);
    assert!(matches!(
        fields[0].kind,
        SettingKind::Text {
            min_length: Some(1),
            max_length: Some(256),
            ..
        }
    ));
    assert!(!fields[1].description.is_empty());
    assert_eq!(hints.default, Some(Data::Map(Default::default())));
    // An object of keys of its own, or of entries of a field of a table, is
    // another value; a field of a list of texts is a list.
    let other: super::Ordered = serde_json::from_str(
        r#"{ "type": "object", "properties": { "a": { "type": "string" } }, "additionalProperties": { "type": "object", "properties": { "b": { "type": "string" } } } }"#,
    )
    .unwrap();
    assert_eq!(super::kind_of(&other), SettingKind::Other);
    let nested: super::Ordered = serde_json::from_str(
        r#"{ "type": "object", "additionalProperties": { "type": "object", "properties": { "b": { "type": "object" } } } }"#,
    )
    .unwrap();
    assert_eq!(super::kind_of(&nested), SettingKind::Other);
    let listed: super::Ordered = serde_json::from_str(
        r#"{ "type": "object", "additionalProperties": { "type": "object", "properties": { "b": { "type": "array", "items": { "type": "string", "maxLength": 64 } } } } }"#,
    )
    .unwrap();
    assert!(matches!(
        super::kind_of(&listed),
        SettingKind::Map { fields } if matches!(
            fields.as_slice(),
            [lokyr_plugin_sdk::host::SettingField { kind: SettingKind::List { max_length: Some(64) }, .. }]
        )
    ));
    // Each entry of a name, of its required fields, of fields that it has,
    // each of its kind.
    let entry = |fields: &[(&str, Data)]| {
        Data::Map(
            fields
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.clone()))
                .collect(),
        )
    };
    let map = |entries: Vec<(&str, Data)>| {
        Data::Map(
            entries
                .into_iter()
                .map(|(name, value)| (name.to_owned(), value))
                .collect(),
        )
    };
    let text = |text: &str| Data::Text(text.to_owned());
    let check = |value: &Data| super::check_kind(&hints.kind, value);
    assert!(check(&map(vec![("jira", entry(&[("pattern", text("A-\\d+"))]))])).is_ok());
    assert!(
        check(&map(vec![(
            "jira",
            entry(&[
                ("pattern", text("A")),
                ("url", text("https://a.example/$0"))
            ])
        )]))
        .is_ok()
    );
    assert!(check(&map(Vec::new())).is_ok());
    let refused = |value: Data| check(&value).unwrap_err();
    assert_eq!(
        refused(map(vec![("jira", entry(&[("url", text("https://a"))]))])),
        "`jira` takes its `pattern`"
    );
    assert_eq!(
        refused(map(vec![("jira", entry(&[("pattern", text(""))]))])),
        "`pattern` of `jira`: it takes a text that is not empty"
    );
    assert_eq!(
        refused(map(vec![(
            "jira",
            entry(&[("pattern", text("A")), ("open", text("b"))])
        )])),
        "`jira` has no field `open`"
    );
    assert!(refused(map(vec![("", entry(&[("pattern", text("A"))]))])).contains("name"));
    assert!(refused(map(vec![("a\nb", entry(&[("pattern", text("A"))]))])).contains("name"));
    for hidden in ["a\u{202E}b", "a\u{200B}b", "a\u{2028}b"] {
        assert!(
            refused(map(vec![(hidden, entry(&[("pattern", text("A"))]))])).contains("name"),
            "{hidden:?}"
        );
    }
    assert_eq!(
        refused(map(vec![("jira", text("A"))])),
        "`jira` takes a table of its fields"
    );
    assert_eq!(refused(text("A")), "it takes a table of entries");
}

#[test]
fn every_key_has_its_address_in_the_guide_at_its_heading_s_anchor() {
    let base = super::GUIDE_ADDRESS;
    assert!(base.contains(&format!("/blob/v{}/", env!("CARGO_PKG_VERSION"))));
    let at = |section: &str, plugin: bool, key: &str| {
        super::guide_of(section, plugin, key)
            .and_then(|address| address.strip_prefix(&format!("{base}#")).map(str::to_owned))
    };
    // A key of its own heading; one of a group, the group's; one of a name
    // that came before, of `-1`; a plugin's, under its section's.
    assert_eq!(at("font", false, "size").as_deref(), Some("size"));
    assert_eq!(
        at("font", false, "italic-style").as_deref(),
        Some("bold-style-italic-style-bold-italic-style")
    );
    assert_eq!(at("text", false, "blink").as_deref(), Some("blink"));
    assert_eq!(at("cursor", false, "blink").as_deref(), Some("blink-1"));
    assert!(at("tabs", true, "position").is_some());
    assert_eq!(at("font", false, "sise"), None);
    assert_eq!(at("acme", true, "count"), None);
    // Every key of the app's sections and of Lokyr's plugins'.
    let mut missing = Vec::new();
    for section in super::sections(&Config::default()) {
        for key in &section.keys {
            if key.guide.is_none() {
                missing.push(format!("{}.{}", section.name, key.name));
            }
        }
    }
    for (namespace, plugin) in PLUGINS {
        let node: super::Ordered = serde_json::from_str(plugin).unwrap();
        let section = super::section(namespace, Some("lokyr/plugin"), &node, |_| None);
        for key in &section.keys {
            if key.guide.is_none() {
                missing.push(format!("plugins.{namespace}.{}", key.name));
            }
        }
    }
    assert!(missing.is_empty(), "{missing:?}");
}

#[test]
fn the_bindings_in_force_are_the_defaults_that_the_config_leaves_then_its_own() {
    use crate::keymap::{Binding, Invocation};
    use lokyr_plugin_sdk::command::{Args, Category, Value as Arg};
    use lokyr_plugin_sdk::keys::{When, parse_keys};
    let default = |keys: &str, command: &str, args: Args, when: Option<&str>| Binding {
        keys: parse_keys(keys).unwrap(),
        invocation: Invocation {
            command: command.to_owned(),
            args,
        },
        when: when.map(|when| When::parse(when).unwrap()),
    };
    let defaults = [
        default("cmd+k", "pane.clear", Args::new(), None),
        default("cmd+q", "app.quit", Args::new(), None),
        default(
            "cmd+1",
            "window.goto",
            Args::from([("index".to_owned(), Arg::Integer(1))]),
            None,
        ),
        default(
            "j",
            "copy-mode.down",
            Args::new(),
            Some("copy-mode.open && (pane.focused || !selection)"),
        ),
        default("cmd+t", "tab.new", Args::new(), None),
        default("cmd+,", "app.settings", Args::new(), None),
        // ⌘W's of the window, which the tab's after it hides; ⌘D's of a
        // context, which hides none; ⌘E's, of a context, under the same.
        default("cmd+w", "window.close", Args::new(), None),
        default("cmd+w", "tabs.close", Args::new(), None),
        default("cmd+d", "splits.split", Args::new(), None),
        default("cmd+d", "pane.clear", Args::new(), Some("selection")),
        default("cmd+e", "window.close", Args::new(), Some("selection")),
        default("cmd+e", "tabs.close", Args::new(), Some("selection")),
        // `cmd+shift+]`, which the config's `cmd+}` names; ⌘G's, which its
        // `false` takes away, of the last's title.
        default("cmd+shift+]", "tabs.next", Args::new(), None),
        default("cmd+g", "window.close", Args::new(), Some("selection")),
        default("cmd+g", "tabs.close", Args::new(), Some("!selection")),
    ];
    let config = Config::parse(
        "[keys]\n\"cmd+q\" = false\n\"cmd+t\" = \"window.new\"\n\"ctrl+x\" = { command = \"pane.clear\", when = \"selection\" }\n\"cmd+}\" = \"window.new\"\n\"cmd+g\" = false\n",
        Path::new("config.toml"),
    )
    .unwrap();
    let info = |command: &str| {
        Some(match command {
            "pane.clear" => ("Clear".to_owned(), Category::Edit),
            "app.quit" => ("Quit".to_owned(), Category::App),
            "window.goto" => ("Go to Window".to_owned(), Category::Windows),
            "window.new" => ("New Window".to_owned(), Category::Windows),
            "copy-mode.down" => ("Down".to_owned(), Category::Edit),
            "window.close" => ("Close Window".to_owned(), Category::Windows),
            "tabs.close" => ("Close Tab".to_owned(), Category::Tabs),
            _ => return None,
        })
    };
    let bindings = super::bindings(&config, &defaults, info);
    let shown: Vec<(&str, Option<&str>, bool)> = bindings
        .iter()
        .map(|binding| {
            (
                binding.keys.as_str(),
                binding.command.as_deref(),
                binding.default,
            )
        })
        .collect();
    // The defaults whose keys the config names go, however it writes
    // them: `false`'s and its own; and those that a later default of the
    // same keys hides wherever they hold.
    assert_eq!(
        shown,
        [
            ("cmd+k", Some("pane.clear"), true),
            ("cmd+1", Some("window.goto"), true),
            ("j", Some("copy-mode.down"), true),
            ("cmd+,", Some("app.settings"), true),
            ("cmd+w", Some("tabs.close"), true),
            ("cmd+d", Some("splits.split"), true),
            ("cmd+d", Some("pane.clear"), true),
            ("cmd+e", Some("tabs.close"), true),
            ("cmd+g", None, false),
            ("cmd+q", None, false),
            ("cmd+t", Some("window.new"), false),
            ("cmd+}", Some("window.new"), false),
            ("ctrl+x", Some("pane.clear"), false),
        ]
    );
    // `false` of the default that ran, the last of its keys.
    assert_eq!(bindings[8].title.as_deref(), Some("Close Tab"));
    // Each of its title, category, arguments and context, as the config
    // writes it; `false` of the default that it takes away.
    assert_eq!(bindings[1].args.get("index"), Some(&Arg::Integer(1)));
    assert!(bindings[1].detailed);
    assert_eq!(
        bindings[2].when.as_deref(),
        Some("copy-mode.open && (pane.focused || !selection)")
    );
    // macOS's own, of its app menu.
    assert!(bindings[3].system);
    assert!(bindings.iter().filter(|binding| binding.system).count() == 1);
    assert_eq!(bindings[9].title.as_deref(), Some("Quit"));
    assert_eq!(bindings[9].category, Some(Category::App));
    assert_eq!(bindings[10].title.as_deref(), Some("New Window"));
    assert_eq!(bindings[12].when.as_deref(), Some("selection"));
    assert!(bindings[12].detailed && !bindings[0].detailed);
    // A context's text reads back as the same context.
    for binding in &defaults {
        if let Some(when) = &binding.when {
            assert_eq!(&When::parse(&when.to_string()).unwrap(), when);
        }
    }
}

#[test]
fn a_key_s_docs_name_a_page_of_the_documentation_and_its_heading() {
    use super::docs_of;

    assert_eq!(
        docs_of("shell-integration.md#set-it-up-by-hand").as_deref(),
        Some("https://lokyr.dev/docs/shell-integration.html#set-it-up-by-hand")
    );
    assert_eq!(
        docs_of("plugins/tabs.md").as_deref(),
        Some("https://lokyr.dev/docs/plugins/tabs.html")
    );
    for refused in ["x.html", "../x.md", "/x.md", ".md"] {
        assert_eq!(docs_of(refused), None, "{refused}");
    }
    // Every `x-docs` of the schemas, the kernel's and the plugins': a page
    // of `docs/`, and of an anchor, one of its headings'.
    fn walk<'a>(node: &'a Value, found: &mut Vec<&'a str>) {
        match node {
            Value::Object(map) => {
                if let Some(Value::String(page)) = map.get("x-docs") {
                    found.push(page);
                }
                map.values().for_each(|value| walk(value, found));
            }
            Value::Array(items) => items.iter().for_each(|value| walk(value, found)),
            _ => {}
        }
    }
    let schemas: Vec<Value> = std::iter::once(schema())
        .chain(
            PLUGINS
                .iter()
                .map(|(_, text)| serde_json::from_str(text).unwrap()),
        )
        .collect();
    let mut pages = Vec::new();
    for schema in &schemas {
        walk(schema, &mut pages);
    }
    assert!(!pages.is_empty());
    let docs = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs");
    for page in pages {
        assert!(docs_of(page).is_some(), "{page}");
        let (path, anchor) = page.split_once('#').unwrap_or((page, ""));
        let text = std::fs::read_to_string(docs.join(path))
            .unwrap_or_else(|_| panic!("x-docs names {path}, which docs/ has not"));
        if anchor.is_empty() {
            continue;
        }
        let slugs: Vec<String> = text
            .lines()
            .filter_map(|line| {
                line.trim_start_matches('#')
                    .strip_prefix(' ')
                    .filter(|_| line.starts_with('#'))
            })
            .map(|heading| {
                heading
                    .to_lowercase()
                    .chars()
                    .filter_map(|c| match c {
                        ' ' => Some('-'),
                        c if c.is_alphanumeric() || c == '-' || c == '_' => Some(c),
                        _ => None,
                    })
                    .collect()
            })
            .collect();
        assert!(
            slugs.iter().any(|slug| slug == anchor),
            "x-docs names #{anchor}, which {path} has no heading of"
        );
    }
}

#[test]
fn a_key_that_applies_of_another_s_value_names_a_key_of_its_section_and_values_it_takes() {
    use lokyr_plugin_sdk::message::Data;

    // The kernel's sections and the plugins', each of its keys, as JSON
    // and as the settings read them.
    let schema = schema();
    let mut sections: Vec<(String, Map<String, Value>, Ordered)> = parser_sections(&schema)
        .into_iter()
        .map(|(name, keys)| {
            let node = super::ordered()
                .get("properties")
                .unwrap()
                .get(&name)
                .unwrap();
            (name, keys, node.clone())
        })
        .collect();
    for (namespace, text) in PLUGINS {
        let json: Value = serde_json::from_str(text).unwrap();
        let ordered: Ordered = serde_json::from_str(text).unwrap();
        sections.push((namespace.to_owned(), properties(&json).clone(), ordered));
    }
    let mut found = 0;
    for (section, keys, ordered) in &sections {
        let read = super::section(section, None, ordered, |_| None);
        for (key, node) in keys {
            let Some(when) = node.get("x-applies-when") else {
                continue;
            };
            found += 1;
            let entries = when.as_object().expect("an object");
            assert_eq!(entries.len(), 1, "{section}.{key}: one key");
            let (other, values) = entries.iter().next().unwrap();
            assert_ne!(other, key, "{section}.{key}: another key");
            let other_node = keys
                .get(other)
                .unwrap_or_else(|| panic!("{section}.{key}: `{other}` of its section"));
            assert!(
                other_node.get("x-applies-when").is_none(),
                "{section}.{key}: `{other}` applies always"
            );
            let values: Vec<&Value> = match values {
                Value::Array(values) => values.iter().collect(),
                value => vec![value],
            };
            assert!(!values.is_empty(), "{section}.{key}: a value at least");
            for value in &values {
                let taken = match other_node.get("enum").and_then(Value::as_array) {
                    Some(choices) => choices.contains(value),
                    None => match other_node["type"].as_str() {
                        Some("boolean") => value.is_boolean(),
                        Some("string") => value.is_string(),
                        Some("integer") => value.is_i64(),
                        Some("number") => value.is_number(),
                        _ => false,
                    },
                };
                assert!(taken, "{section}.{key}: `{other}` takes {value}");
            }
            // The settings read it as it is written.
            let setting = read
                .keys
                .iter()
                .find(|setting| &setting.name == key)
                .unwrap();
            let when = setting.applies_when.as_ref().expect("read");
            assert_eq!(&when.key, other, "{section}.{key}");
            let expected: Vec<Data> = values
                .iter()
                .map(|value| serde_json::from_value::<Ordered>((*value).clone()).unwrap())
                .map(|value| super::data_of(&value))
                .collect();
            assert_eq!(when.values, expected, "{section}.{key}");
        }
    }
    // Blocks' pill keys and its prompt rows' while a command runs.
    assert!(found >= 12, "{found}");
}

#[test]
fn a_condition_of_another_shape_is_none() {
    for text in [
        r#""pill""#,
        r#"{}"#,
        r#"{ "a": "x", "b": "y" }"#,
        r#"{ "a": [] }"#,
    ] {
        let node: Ordered = serde_json::from_str(text).unwrap();
        assert_eq!(super::applies_when_of(&node), None, "{text}");
    }
    let node: Ordered = serde_json::from_str(r#"{ "header": ["pill", "rows"] }"#).unwrap();
    let when = super::applies_when_of(&node).unwrap();
    assert_eq!(when.key, "header");
    assert!(when.holds(Some(&lokyr_plugin_sdk::message::Data::Text("rows".into()))));
    assert!(!when.holds(Some(&lokyr_plugin_sdk::message::Data::Text("other".into()))));
    assert!(!when.holds(None));
}

#[test]
fn the_triggers_are_a_section_of_one_table_of_entries_and_their_writes_are_checked() {
    use lokyr_plugin_sdk::host::SettingKind;
    use lokyr_plugin_sdk::message::Data;

    let config = Config::parse(
        "[triggers.errors]\npattern = 'error:'\naction = \"highlight\"\n\n[triggers.answer]\npattern = 'y/N'\naction = \"command\"\ncommand = \"pane.send-text\"\nargs = { text = \"n\" }\n",
        Path::new("config.toml"),
    )
    .unwrap();
    let sections = super::sections(&config);
    let triggers = sections.last().expect("the triggers' section");
    assert_eq!(triggers.name, "triggers");
    assert!(triggers.plugin.is_none());
    let [key] = triggers.keys.as_slice() else {
        panic!("{:?}", triggers.keys);
    };
    assert_eq!(key.name, "triggers");
    assert!(
        key.guide
            .as_deref()
            .is_some_and(|guide| guide.ends_with("#triggersname")),
        "{:?}",
        key.guide
    );
    // Its entries' fields, of their defaults, but the arguments, which the
    // file holds alone.
    let SettingKind::Map { fields } = &key.kind else {
        panic!("{:?}", key.kind);
    };
    let names: Vec<&str> = fields.iter().map(|field| field.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "pattern", "action", "case", "enabled", "color", "title", "command"
        ]
    );
    let field = |name: &str| fields.iter().find(|field| field.name == name).unwrap();
    assert!(field("pattern").required && field("action").required);
    assert!(matches!(field("action").kind, SettingKind::Choice { .. }));
    assert_eq!(field("case").default, Some(Data::Text("smart".to_owned())));
    assert_eq!(field("enabled").default, Some(Data::Boolean(true)));
    // The file's triggers, each of its fields, the arguments too.
    let Some(Data::Map(entries)) = &key.value else {
        panic!("{:?}", key.value);
    };
    assert_eq!(entries.keys().collect::<Vec<_>>(), ["answer", "errors"]);
    let Some(Data::Map(answer)) = entries.get("answer") else {
        panic!("{entries:?}");
    };
    assert!(matches!(answer.get("args"), Some(Data::Map(_))));
    // A write of triggers that read, taken; of one that does not, refused
    // of why; of no key of the section's, refused.
    let check = |value: Option<Data>| {
        super::check_app_write(&config, "triggers", "triggers", value.as_ref())
    };
    let trigger = |pattern: &str| {
        Data::Map(
            [
                ("pattern".to_owned(), Data::Text(pattern.to_owned())),
                ("action".to_owned(), Data::Text("mark".to_owned())),
            ]
            .into(),
        )
    };
    assert!(check(Some(Data::Map([("ok".to_owned(), trigger("ok"))].into()))).is_ok());
    assert!(check(None).is_ok());
    let refused = check(Some(Data::Map(
        [("bad".to_owned(), trigger("error("))].into(),
    )))
    .expect_err("a pattern that does not compile");
    assert!(
        refused
            .1
            .contains("`[triggers.bad]` is ignored, as it has a `pattern`"),
        "{}",
        refused.1
    );
    assert!(super::check_app_write(&config, "triggers", "other", None).is_err());
}
