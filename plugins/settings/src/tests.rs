//! The plugin against the SDK's fake host, of the settings that the tests
//! give; its messages are their ids, as the fake host has no catalogs, a
//! section's title its name.

use lokyr_plugin_sdk::command::Category;
use lokyr_plugin_sdk::fake::{FakeHost, snapshot};
use lokyr_plugin_sdk::host::{AppliesWhen, PaneId, SettingKind};
use lokyr_plugin_sdk::message::Request;

use super::*;

/// The plugin's name, as its calls give it.
const NAME: &str = "lokyr/settings";

/// A key of `name`, of its value, its default and its kind.
fn key(name: &str, value: Option<Data>, default: Option<Data>, kind: SettingKind) -> SettingKey {
    SettingKey {
        name: name.to_owned(),
        description: format!("What {name} does"),
        platforms: vec!["macos".to_owned()],
        kind,
        control: None,
        default,
        value,
        guide: Some(format!("https://lokyr.dev/guide#{name}")),
        docs: None,
        applies_when: None,
    }
}

/// A key of a text of `name`, unset or of `value`, of the control
/// `control`.
fn controlled(name: &str, value: Option<&str>, control: &str) -> SettingKey {
    let text = SettingKind::Text {
        min_length: Some(1),
        max_length: Some(256),
        examples: Vec::new(),
    };
    SettingKey {
        control: Some(control.to_owned()),
        ..key(
            name,
            value.map(|value| Data::Text(value.to_owned())),
            None,
            text,
        )
    }
}

/// A binding of the settings' keys, of a command, its title and its
/// category, a default's or the config's own.
fn binding(
    keys: &str,
    command: Option<&str>,
    (title, category): (Option<&str>, Option<Category>),
    default: bool,
) -> lokyr_plugin_sdk::host::SettingBinding {
    lokyr_plugin_sdk::host::SettingBinding {
        keys: keys.to_owned(),
        command: command.map(str::to_owned),
        title: title.map(str::to_owned),
        category,
        args: lokyr_plugin_sdk::command::Args::new(),
        when: None,
        detailed: false,
        default,
        system: false,
    }
}

/// The places of the bindings of [`settings`].
const CLEAR: usize = 0;
const GOTO: usize = 2;
const DOWN: usize = 3;
const QUIT: usize = 4;
const REOPEN: usize = 5;
const SETTINGS: usize = 6;

/// The bindings of [`settings`]: the defaults of `pane.clear`, of
/// `window.new`, of `window.goto` of an argument and of `copy-mode.down` in
/// a context; then the config's `false` that takes Quit's keys away, and
/// its own binding of a command that the app lacks; and macOS's own
/// default of Settings.
fn bindings() -> Vec<lokyr_plugin_sdk::host::SettingBinding> {
    let mut goto = binding(
        "cmd+1",
        Some("window.goto"),
        (Some("Go to Window"), Some(Category::Windows)),
        true,
    );
    goto.args.insert(
        "index".to_owned(),
        lokyr_plugin_sdk::command::Value::Integer(1),
    );
    goto.detailed = true;
    let mut down = binding(
        "j",
        Some("copy-mode.down"),
        (Some("Down"), Some(Category::Edit)),
        true,
    );
    down.when = Some("copy-mode.open && pane.focused".to_owned());
    down.detailed = true;
    vec![
        binding(
            "cmd+k",
            Some("pane.clear"),
            (Some("Clear"), Some(Category::Edit)),
            true,
        ),
        binding(
            "cmd+n",
            Some("window.new"),
            (Some("New Window"), Some(Category::Windows)),
            true,
        ),
        goto,
        down,
        binding("cmd+q", None, (Some("Quit"), Some(Category::App)), false),
        binding("cmd+shift+t", Some("acme.reopen"), (None, None), false),
        lokyr_plugin_sdk::host::SettingBinding {
            system: true,
            ..binding(
                "cmd+,",
                Some("app.settings"),
                (Some("Settings…"), Some(Category::App)),
                true,
            )
        },
    ]
}

/// The commands of the bindings of [`bindings`] that the app has.
fn bound_commands() -> Vec<lokyr_plugin_sdk::command::Command> {
    [
        ("pane.clear", "Clear", Category::Edit),
        ("window.new", "New Window", Category::Windows),
        ("window.goto", "Go to Window", Category::Windows),
        ("copy-mode.down", "Down", Category::Edit),
        ("app.quit", "Quit", Category::App),
    ]
    .map(
        |(name, title, category)| lokyr_plugin_sdk::command::Command {
            name: name.to_owned(),
            title: title.to_owned(),
            category,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        },
    )
    .to_vec()
}

/// The settings of the tests: the app's `[font]`, of a size set and a
/// family unset, a style and a family of the text past ASCII of their
/// menus, `[window]`, of a choice and a boolean at their defaults, and
/// `[theme]`, of its two themes' menus, then the bindings of a command and
/// of keys taken away, and the plugin `lokyr/tabs`'s section, of an integer
/// at its default and a theme's color.
fn settings() -> Settings {
    let size = SettingKind::Number {
        minimum: Some(4.0),
        maximum: Some(200.0),
        step: Some(1.0),
        integer: false,
    };
    let text = SettingKind::Text {
        min_length: Some(1),
        max_length: Some(256),
        examples: Vec::new(),
    };
    let width = SettingKind::Number {
        minimum: Some(100.0),
        maximum: Some(400.0),
        step: None,
        integer: true,
    };
    let scrollbar = SettingKind::Choice {
        choices: ["system", "always", "never"]
            .map(|choice| Data::Text(choice.to_owned()))
            .to_vec(),
    };
    Settings {
        sections: vec![
            SettingsSection {
                name: "font".to_owned(),
                plugin: None,
                replaced_by: None,
                enabled: None,
                description: "The font of the text".to_owned(),
                keys: vec![
                    key("family", None, None, text),
                    key(
                        "size",
                        Some(Data::Integer(15)),
                        Some(Data::Integer(13)),
                        size,
                    ),
                    controlled("style", None, "font-style"),
                    controlled("non-ascii-family", None, "font-family"),
                ],
            },
            SettingsSection {
                name: "window".to_owned(),
                plugin: None,
                replaced_by: None,
                enabled: None,
                description: String::new(),
                keys: vec![
                    key(
                        "scrollbar",
                        Some(Data::Text("system".to_owned())),
                        Some(Data::Text("system".to_owned())),
                        scrollbar,
                    ),
                    key(
                        "opaque-titlebar",
                        Some(Data::Boolean(false)),
                        Some(Data::Boolean(false)),
                        SettingKind::Boolean,
                    ),
                    key(
                        "programs",
                        Some(programs(&["claude", "codex"])),
                        Some(programs(&["claude", "codex"])),
                        SettingKind::List {
                            max_length: Some(256),
                        },
                    ),
                ],
            },
            SettingsSection {
                name: "theme".to_owned(),
                plugin: None,
                replaced_by: None,
                enabled: None,
                description: "The themes".to_owned(),
                keys: vec![
                    controlled("light", Some("Lokyr Light"), "theme"),
                    controlled("dark", Some("Lokyr Dark"), "theme"),
                    key(
                        "minimum-contrast",
                        Some(Data::Number(1.0)),
                        Some(Data::Number(1.0)),
                        SettingKind::Number {
                            minimum: Some(1.0),
                            maximum: Some(21.0),
                            step: Some(0.5),
                            integer: false,
                        },
                    ),
                ],
            },
            SettingsSection {
                name: "tabs".to_owned(),
                plugin: Some("lokyr/tabs".to_owned()),
                replaced_by: None,
                enabled: None,
                description: "The tab bar".to_owned(),
                keys: vec![
                    key(
                        "column-width",
                        Some(Data::Integer(200)),
                        Some(Data::Integer(200)),
                        width,
                    ),
                    controlled("background", Some("panel.bg"), "token"),
                ],
            },
        ],
        keys: bindings(),
        error: None,
    }
}

/// A host of one pane, of the settings of [`settings`], and the plugin,
/// activated, its page shown.
fn host() -> (FakeHost, SettingsPage) {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings());
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    (host, plugin)
}

/// The page's tree, rendered anew.
fn rendered(host: &mut FakeHost, plugin: &mut SettingsPage) -> Node {
    host.render(plugin, &page()).expect("the page")
}

/// The tree of the page of the keys, rendered anew.
fn keys_rendered(host: &mut FakeHost, plugin: &mut SettingsPage) -> Node {
    host.render(plugin, &keys_page())
        .expect("the page of the keys")
}

/// The name of the theme of the part that `tree` holds, if it holds one,
/// as the Editor's previews are.
fn themed(tree: &Node) -> Option<String> {
    let mut left = vec![tree];
    while let Some(node) = left.pop() {
        if let Kind::Themed(name) = &node.kind {
            return Some(name.clone());
        }
        left.extend(&node.children);
    }
    None
}

/// The node of `key` in `tree`, if it has one.
fn find_node<'t>(tree: &'t Node, key: &str) -> Option<&'t Node> {
    if tree.key.as_ref().is_some_and(|own| own.0 == key) {
        return Some(tree);
    }
    tree.children.iter().find_map(|child| find_node(child, key))
}

/// The text of the node of `key` in `tree`.
fn text_of(tree: &Node, key: &str) -> Option<String> {
    match &find_node(tree, key)?.kind {
        Kind::Text(text) => Some(text.clone()),
        _ => None,
    }
}

/// The text that the field of `key` in `tree` holds, and its placeholder.
fn held(tree: &Node, key: &str) -> Option<(Option<String>, String)> {
    match &find_node(tree, key)?.kind {
        Kind::Field(field) => Some((field.text.clone(), field.placeholder.clone())),
        _ => None,
    }
}

/// The label of the button or the toggle of `key` in `tree`, or the text
/// that a pop-up button shows, and whether a toggle is on.
fn labelled(tree: &Node, key: &str) -> Option<(String, bool)> {
    match &find_node(tree, key)?.kind {
        Kind::Button(button) => Some((button.label.clone(), false)),
        Kind::Toggle(toggle) => Some((toggle.label.clone(), toggle.on)),
        Kind::PopUp(pop_up) => Some((pop_up.shown().to_owned(), false)),
        _ => None,
    }
}

/// Whether the switch of `key` in `tree` is on, and what accessibility
/// calls it; none of another node.
fn switched(tree: &Node, key: &str) -> Option<(bool, Option<String>)> {
    let node = find_node(tree, key)?;
    match &node.kind {
        Kind::Switch(switch) => Some((switch.on, node.label.clone())),
        _ => None,
    }
}

/// The sidebar's choice of its row `item`, a heading's or a section's.
fn select_row(item: usize) -> UiEvent {
    UiEvent {
        view: page(),
        key: SECTIONS.into(),
        kind: UiEventKind::Select { item },
    }
}

/// Chooses the first section of the sidebar titled `title`, its name, as
/// the fake host has no catalogs.
fn choose(host: &mut FakeHost, plugin: &mut SettingsPage, title: &str) {
    choose_under(host, plugin, None, title);
}

/// Chooses the first section of the sidebar titled `title` under the
/// heading of the message `heading`, or under any.
fn choose_under(
    host: &mut FakeHost,
    plugin: &mut SettingsPage,
    heading: Option<&str>,
    title: &str,
) {
    let tree = rendered(host, plugin);
    let rows = rows_of(&tree);
    let start = heading.map_or(0, |heading| {
        rows.iter()
            .position(|row| *row == format!("# {heading}"))
            .unwrap_or_else(|| panic!("no heading {heading} in {rows:?}"))
    });
    let at = (start..rows.len())
        .find(|&at| rows[at] == title)
        .unwrap_or_else(|| panic!("no section {title} in {rows:?}"));
    host.ui_event(plugin, &select_row(at)).unwrap();
}

/// The event `kind` of the node of `key` of the page.
fn on(key: &str, kind: UiEventKind) -> UiEvent {
    UiEvent {
        view: page(),
        key: key.into(),
        kind,
    }
}

/// The event `kind` of the node of `key` of the page of the keys.
fn on_keys(key: &str, kind: UiEventKind) -> UiEvent {
    UiEvent {
        view: keys_page(),
        key: key.into(),
        kind,
    }
}

/// Return in the field of `key`, of `text`.
fn submit(key: &str, text: &str) -> UiEvent {
    on(
        key,
        UiEventKind::Submit {
            text: text.to_owned(),
            shift: false,
            alt: false,
        },
    )
}

/// A key that a call wrote: its section, its plugin, its name and its
/// value.
type Write = (String, Option<String>, String, Option<Data>);

/// The keys that the calls wrote since the last look.
fn written(host: &mut FakeHost) -> Vec<Write> {
    host.take_done()
        .into_iter()
        .filter_map(|request| match request {
            Request::SetSetting {
                section,
                plugin,
                key,
                value,
            } => Some((section, plugin, key, value)),
            _ => None,
        })
        .collect()
}

/// A write of the app's key `key` of `section`, of `value`.
fn app_key(section: &str, key: &str, value: Option<Data>) -> Write {
    (section.to_owned(), None, key.to_owned(), value)
}

#[test]
fn the_sidebar_lists_the_config_s_sections_then_the_plugins_of_a_schema() {
    let (mut host, mut plugin) = host();
    let tree = rendered(&mut host, &mut plugin);
    let list = find_node(&tree, SECTIONS).expect("the sidebar's list");
    let Kind::List(list_kind) = &list.kind else {
        panic!("a list");
    };
    let items: Vec<Vec<String>> = list_kind
        .items
        .iter()
        .map(|item| item.texts.clone())
        .collect();
    // Each group under its heading, of its text alone.
    assert_eq!(
        items,
        [
            vec!["sidebar-lokyr"],
            vec!["text-size", "font"],
            vec!["symbol-color", "theme"],
            vec!["window", "window"],
            vec!["sidebar-built-in"],
            vec!["browser", "tabs"],
        ]
        .map(|texts| texts.into_iter().map(str::to_owned).collect::<Vec<_>>()),
        "{}",
        snapshot(&tree)
    );
    let headings: Vec<bool> = list_kind.items.iter().map(|item| item.heading).collect();
    assert_eq!(headings, [true, false, false, false, true, false]);
    assert!(list.style.hides_ring);
    let sidebar = find_node(&tree, "sidebar").unwrap();
    assert_eq!(sidebar.layout.min_width, sidebar.layout.width);
}

#[test]
fn a_section_shows_each_key_s_control_of_its_value_in_force_marked_at_its_default() {
    let (mut host, mut plugin) = host();
    let tree = rendered(&mut host, &mut plugin);
    // Titled of its name, as the fake host has no catalogs.
    assert_eq!(text_of(&tree, "title").as_deref(), Some("font"));
    assert_eq!(
        text_of(&tree, "description").as_deref(),
        Some("The font of the text")
    );
    // A number set, not its default, in its field of steps, of no
    // buttons, a link back to its default; a text unset, of an empty field,
    // its link dimmed.
    assert_eq!(
        held(&tree, "field:size"),
        Some((Some("15".to_owned()), "setting-unset".to_owned()))
    );
    assert!(matches!(
        &find_node(&tree, "field:size").unwrap().kind,
        Kind::Field(field) if field.stepped
    ));
    // Of the interface's regular text, whatever the terminal's font's size.
    let style = &find_node(&tree, "field:size").unwrap().style;
    assert_eq!(
        (style.font_family, style.text_size),
        (None, Some(TextSize::Regular))
    );
    assert!(find_node(&tree, "less:size").is_none() && find_node(&tree, "more:size").is_none());
    assert!(find_node(&tree, "default:size").is_none());
    assert_eq!(reset_of(&tree, "size"), Some(false));
    assert_eq!(
        held(&tree, "field:family"),
        Some((Some(String::new()), "setting-unset".to_owned()))
    );
    assert_eq!(reset_of(&tree, "family"), None);
    assert_eq!(
        text_of(&tree, "description:size").as_deref(),
        Some("What size does")
    );
    // The keys a group box of their rows, of no separator between them,
    // whose hairlines the host draws.
    let keys = find_node(&tree, "keys").unwrap();
    assert_eq!(keys.kind, Kind::Group);
    assert!(keys.children.iter().all(|row| row.kind != Kind::Separator));
    // Each key a group of its name, for VoiceOver.
    let row = find_node(&tree, "key:size").unwrap();
    assert_eq!(row.role, Some(Role::Group));
    assert_eq!(row.label.as_deref(), Some("size"));
    // The next section: a choice's menu button of its value, a boolean's
    // switch of its name, both at their defaults.
    choose(&mut host, &mut plugin, "window");
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        labelled(&tree, "choose:scrollbar"),
        Some(("system".to_owned(), false))
    );
    // At its default, of no text that says so, nor a link back to it.
    assert!(find_node(&tree, "default:scrollbar").is_none());
    assert_eq!(reset_of(&tree, "scrollbar"), None);
    assert_eq!(
        switched(&tree, "set:opaque-titlebar"),
        Some((false, Some("opaque-titlebar".to_owned())))
    );
    // A plugin's section, of its plugin's name.
    choose(&mut host, &mut plugin, "tabs");
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "plugin").as_deref(), Some("settings-plugin"));
    assert_eq!(
        held(&tree, "field:column-width").map(|(text, _)| text),
        Some(Some("200".to_owned()))
    );
    assert!(find_node(&tree, "less:column-width").is_none());
}

/// Whether the link back to the default of the key `name` in `tree` is
/// dimmed, if it is a link there.
fn reset_of(tree: &Node, name: &str) -> Option<bool> {
    match &find_node(tree, &format!("reset:{name}"))?.kind {
        Kind::Button(button) if button.link => Some(button.disabled),
        _ => None,
    }
}

#[test]
fn a_number_and_a_text_are_written_from_their_fields_their_steps_and_back_to_their_defaults() {
    let (mut host, mut plugin) = host();
    let _ = written(&mut host);
    // Return in the number's field writes it, a whole one an integer.
    host.ui_event(&mut plugin, &submit("field:size", "18"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Integer(18)))]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, "field:size").map(|(text, _)| text),
        Some(Some("18".to_owned()))
    );
    // A step more, of the arrow up, then a fraction.
    host.ui_event(
        &mut plugin,
        &on("field:size", UiEventKind::Step { up: true }),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Integer(19)))]
    );
    host.ui_event(&mut plugin, &submit("field:size", " 13.5 "))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Number(13.5)))]
    );
    // Back to its default, as its button takes the key away.
    host.ui_event(&mut plugin, &on("reset:size", UiEventKind::Click))
        .unwrap();
    assert_eq!(written(&mut host), [app_key("font", "size", None)]);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, "field:size").map(|(text, _)| text),
        Some(Some("13".to_owned()))
    );
    assert_eq!(reset_of(&tree, "size"), None);
    // A text, and an empty field back to the key's default.
    host.ui_event(&mut plugin, &submit("field:family", "Menlo"))
        .unwrap();
    host.ui_event(&mut plugin, &submit("field:family", ""))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [
            app_key("font", "family", Some(Data::Text("Menlo".to_owned()))),
            app_key("font", "family", None),
        ]
    );
}

#[test]
fn a_value_that_the_key_does_not_take_tells_why_under_it_until_it_is_written() {
    let (mut host, mut plugin) = host();
    let _ = written(&mut host);
    // No number, of the page's own check.
    host.ui_event(&mut plugin, &submit("field:size", "big"))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:size").as_deref(),
        Some("setting-not-a-number")
    );
    // Past its range, of the host's.
    host.ui_event(&mut plugin, &submit("field:size", "500"))
        .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    let why = text_of(&tree, "refused:size").unwrap();
    assert!(why.contains("size"), "{why}");
    // Written, the reason goes.
    host.ui_event(&mut plugin, &submit("field:size", "20"))
        .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "refused:size").is_none());
    // A plugin's integer, of no fraction.
    choose(&mut host, &mut plugin, "tabs");
    host.ui_event(&mut plugin, &submit("field:column-width", "250.5"))
        .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:column-width").as_deref(),
        Some("setting-not-whole")
    );
    let _ = written(&mut host);
    host.ui_event(&mut plugin, &submit("field:column-width", "250"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [(
            "tabs".to_owned(),
            Some("lokyr/tabs".to_owned()),
            "column-width".to_owned(),
            Some(Data::Integer(250))
        )]
    );
}

#[test]
fn a_boolean_is_written_of_its_switch_and_a_choice_of_its_menu() {
    let (mut host, mut plugin) = host();
    choose(&mut host, &mut plugin, "window");
    let _ = written(&mut host);
    host.ui_event(
        &mut plugin,
        &on("set:opaque-titlebar", UiEventKind::Toggle { on: true }),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "opaque-titlebar",
            Some(Data::Boolean(true))
        )]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        switched(&tree, "set:opaque-titlebar"),
        Some((true, Some("opaque-titlebar".to_owned())))
    );
    // The choice's pop-up button, of the regular size, of its values, the
    // one in force chosen, of its natural width.
    let pop_up = find_node(&tree, "choose:scrollbar").expect("the pop-up button");
    let Kind::PopUp(own) = &pop_up.kind else {
        panic!("{:?}", pop_up.kind);
    };
    assert_eq!(own.choices, ["system", "always", "never"]);
    assert_eq!(
        (own.chosen, own.size, pop_up.label.as_deref()),
        (Some(0), ControlSize::Regular, Some("scrollbar"))
    );
    assert_eq!(pop_up.layout.width, Length::Auto);
    assert_eq!(
        menu_of(&mut host, &mut plugin, "scrollbar")[0],
        ("system".to_owned(), true)
    );
    pick(&mut host, &mut plugin, "scrollbar", 2);
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "scrollbar",
            Some(Data::Text("never".to_owned()))
        )]
    );
}

#[test]
fn the_page_follows_the_settings_as_they_change_and_shows_at_its_first_section() {
    let (mut host, mut plugin) = host();
    choose(&mut host, &mut plugin, "window");
    let _ = host.take_renders();
    // New settings, as the config applies anew, of a change of the file:
    // the page renders again, its fields holding the new values.
    let mut changed = settings();
    changed.sections[0].keys[1].value = Some(Data::Integer(18));
    host.set_settings(changed);
    host.deliver(&mut plugin).unwrap();
    assert!(host.take_renders().contains(&page()));
    // Shown again, at its first section.
    host.hide_page();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, "field:size").map(|(text, _)| text),
        Some(Some("18".to_owned()))
    );
}

#[test]
fn the_page_renders_while_it_shows_alone() {
    let (mut host, mut plugin) = host();
    host.hide_page();
    host.deliver(&mut plugin).unwrap();
    let _ = host.take_renders();
    // The settings change while the settings window is closed: no render
    // asked, no failure.
    let mut changed = settings();
    changed.sections[0].keys[1].value = Some(Data::Integer(20));
    host.set_settings(changed);
    host.deliver(&mut plugin).unwrap();
    assert!(host.take_renders().is_empty());
}

#[test]
fn the_keys_page_shows_the_bindings_alone_and_renders_while_it_shows() {
    let (mut host, mut plugin) = keyed_host();
    let tree = keys_rendered(&mut host, &mut plugin);
    // Its title, its filter and Add, the bindings, of no sidebar.
    assert_eq!(text_of(&tree, "title").as_deref(), Some("section-keys"));
    assert!(find_node(&tree, "keys-filter").is_some());
    assert!(find_node(&tree, "add-binding").is_some());
    assert!(keys_of(&tree, CLEAR).is_some());
    assert!(find_node(&tree, SECTIONS).is_none());
    // A change of keys under way ends as it hides; the settings changing
    // then ask no render, of no failure.
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("keys:{CLEAR}"), UiEventKind::Click),
    )
    .unwrap();
    assert_eq!(plugin.editing, Some(CLEAR));
    host.hide_page();
    host.deliver(&mut plugin).unwrap();
    assert_eq!(plugin.editing, None);
    let _ = host.take_renders();
    let mut changed = settings();
    changed.sections[0].keys[1].value = Some(Data::Integer(20));
    host.set_settings(changed);
    host.deliver(&mut plugin).unwrap();
    assert!(host.take_renders().is_empty());
}

/// The items of the menu of the key `name` of the part shown, each its
/// text and whether it is chosen, ticked as its pop-up button opens it.
fn menu_of(host: &mut FakeHost, plugin: &mut SettingsPage, name: &str) -> Vec<(String, bool)> {
    let tree = rendered(host, plugin);
    let key = format!("choose:{name}");
    let node = find_node(&tree, &key).unwrap_or_else(|| panic!("{name}'s pop-up button"));
    let Kind::PopUp(pop_up) = &node.kind else {
        panic!("{:?}", node.kind);
    };
    pop_up
        .choices
        .iter()
        .enumerate()
        .map(|(at, item)| (item.clone(), pop_up.chosen == Some(at)))
        .collect()
}

/// The choice of the item `at` of the menu of the key `name`.
fn pick(host: &mut FakeHost, plugin: &mut SettingsPage, name: &str, at: usize) {
    let event = on(&format!("choose:{name}"), UiEventKind::Select { item: at });
    host.ui_event(plugin, &event).unwrap();
}

/// The labels of `items`.
fn labels(items: &[(String, bool)]) -> Vec<&str> {
    items.iter().map(|(label, _)| label.as_str()).collect()
}

#[test]
fn a_key_of_its_examples_is_picked_from_their_menu_and_keeps_another_value() {
    let (mut host, mut plugin) = host();
    let named = |value: Option<&str>| {
        let mut key = controlled("icon", value, "examples");
        key.default = Some(Data::Text("serpent".to_owned()));
        if let SettingKind::Text { examples, .. } = &mut key.kind {
            *examples = vec!["serpent".to_owned(), "crab".to_owned()];
        }
        let mut shown = settings();
        shown.sections[0].keys[0] = key;
        shown
    };
    host.set_settings(named(Some("serpent")));
    host.deliver(&mut plugin).unwrap();
    let _ = written(&mut host);
    let icons = menu_of(&mut host, &mut plugin, "icon");
    assert_eq!(
        icons,
        [("serpent".to_owned(), true), ("crab".to_owned(), false)]
    );
    pick(&mut host, &mut plugin, "icon", 1);
    assert_eq!(
        written(&mut host),
        [app_key("font", "icon", Some(Data::Text("crab".to_owned())))]
    );
    // A value of the config's that none of them is shows as it is.
    host.set_settings(named(Some("falcon")));
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        labelled(&tree, "choose:icon"),
        Some(("falcon".to_owned(), false))
    );
}

#[test]
fn a_family_and_a_style_are_picked_from_the_system_s_fonts() {
    let (mut host, mut plugin) = host();
    let _ = written(&mut host);
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        labelled(&tree, "choose:non-ascii-family"),
        Some(("setting-unset".to_owned(), false))
    );
    // Of a field's width, whatever its families' names.
    let pop_up = find_node(&tree, "choose:non-ascii-family").unwrap();
    assert_eq!(pop_up.layout.width, Length::Points(180.0));
    // Every family, monospaced or not, of the text past ASCII.
    let families = menu_of(&mut host, &mut plugin, "non-ascii-family");
    assert_eq!(
        labels(&families),
        ["Helvetica", "Menlo", "Monaco", "SF Mono", "SF Pro"]
    );
    pick(&mut host, &mut plugin, "non-ascii-family", 4);
    assert_eq!(
        written(&mut host),
        [app_key(
            "font",
            "non-ascii-family",
            Some(Data::Text("SF Pro".to_owned()))
        )]
    );
    // The styles of the family in force, as the section names none.
    let styles = menu_of(&mut host, &mut plugin, "style");
    assert_eq!(
        labels(&styles),
        ["Regular", "Italic", "Bold", "Bold Italic"]
    );
    pick(&mut host, &mut plugin, "style", 2);
    assert_eq!(
        written(&mut host),
        [app_key(
            "font",
            "style",
            Some(Data::Text("Bold".to_owned()))
        )]
    );
}

#[test]
fn the_themes_leave_the_settings_page_for_their_own_and_a_plugin_s_color_is_a_theme_s() {
    let (mut host, mut plugin) = host();
    let _ = written(&mut host);
    choose(&mut host, &mut plugin, "theme");
    // The theme's section of the contrast alone, `[theme]`'s themes on
    // the themes' page.
    let tree = rendered(&mut host, &mut plugin);
    assert!(
        find_node(&tree, "choose:light").is_none(),
        "{}",
        snapshot(&tree)
    );
    assert!(find_node(&tree, "choose:dark").is_none());
    assert!(find_node(&tree, "field:minimum-contrast").is_some());
    // A plugin's color, of a swatch of it, from the theme's tokens.
    choose(&mut host, &mut plugin, "tabs");
    let tree = rendered(&mut host, &mut plugin);
    let swatch = find_node(&tree, "swatch:background").expect("the swatch");
    assert_eq!(
        swatch
            .style
            .background
            .as_ref()
            .map(|token| token.0.as_str()),
        Some("panel.bg")
    );
    let tokens = menu_of(&mut host, &mut plugin, "background");
    assert_eq!(tokens.len(), lokyr_plugin_sdk::theme::TOKENS.len());
    assert!(tokens.contains(&("panel.bg".to_owned(), true)));
    let at = tokens
        .iter()
        .position(|(token, _)| token == "accent")
        .unwrap();
    pick(&mut host, &mut plugin, "background", at);
    assert_eq!(
        written(&mut host),
        [(
            "tabs".to_owned(),
            Some("lokyr/tabs".to_owned()),
            "background".to_owned(),
            Some(Data::Text("accent".to_owned()))
        )]
    );
}

/// A host of the settings of [`settings`], of the commands of
/// [`bound_commands`], and the plugin, activated, its page of the keys
/// shown.
fn keyed_host() -> (FakeHost, SettingsPage) {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.set_registry(
        bound_commands()
            .into_iter()
            .map(|command| lokyr_plugin_sdk::host::CommandInfo {
                name: command.name,
                title: command.title,
                category: command.category,
                params: command.params,
                plugin: None,
                keys: None,
                when: None,
                enabled: None,
            })
            .collect(),
    );
    host.pane(PaneId(1));
    host.set_settings(settings());
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(KEYS_PAGE);
    host.deliver(&mut plugin).unwrap();
    keys_rendered(&mut host, &mut plugin);
    (host, plugin)
}

/// The place of the binding of `keys` among the settings' bindings, as
/// the writes left them.
fn place(host: &FakeHost, keys: &str) -> usize {
    host.settings()
        .keys
        .iter()
        .position(|binding| binding.keys == keys)
        .unwrap_or_else(|| panic!("no binding of {keys}"))
}

/// The text of the keys of the binding at `at`: a button's label, or the
/// text of keys that do not change.
fn keys_of(tree: &Node, at: usize) -> Option<String> {
    let node = find_node(tree, &format!("keys:{at}"))
        .or_else(|| find_node(tree, &format!("keys-text:{at}")))?;
    match &node.kind {
        // Of key caps, a button's that lets them change, or a shortcut's.
        Kind::Button(button) if button.keycaps => Some(button.label.clone()),
        Kind::Keys(keys) => Some(keys.clone()),
        _ => None,
    }
}

/// The headings of the Keys part's categories, in their order.
fn categories_of(tree: &Node) -> Vec<String> {
    let mut found = Vec::new();
    let mut left = vec![tree];
    while let Some(node) = left.pop() {
        if let Some(key) = &node.key
            && key.0.starts_with("category-")
        {
            found.push(key.0.clone());
        }
        left.extend(node.children.iter().rev());
    }
    found
}

#[test]
fn the_bindings_in_force_are_listed_by_category_of_their_keys_titles_and_contexts() {
    let (mut host, mut plugin) = keyed_host();
    let tree = keys_rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "title").as_deref(), Some("section-keys"));
    // By the commands' categories, the bindings of none last.
    assert_eq!(
        categories_of(&tree),
        [
            "category-app",
            "category-windows",
            "category-edit",
            "category-other"
        ],
        "{}",
        snapshot(&tree)
    );
    // Each of its keys as macOS writes them, its title, its command, its
    // arguments, its context, and whether it is the config's.
    assert_eq!(keys_of(&tree, CLEAR).as_deref(), Some("⌘K"));
    assert_eq!(text_of(&tree, "command:0").as_deref(), Some("Clear"));
    assert_eq!(text_of(&tree, "details:0").as_deref(), Some("pane.clear"));
    assert_eq!(
        text_of(&tree, &format!("details:{GOTO}")).as_deref(),
        Some("window.goto (index = 1)")
    );
    assert_eq!(
        text_of(&tree, &format!("details:{DOWN}")).as_deref(),
        Some("copy-mode.down · binding-when")
    );
    // Keys taken away, of the default's title, which Restore gives back.
    assert_eq!(
        text_of(&tree, &format!("command:{QUIT}")).as_deref(),
        Some("binding-removed")
    );
    assert_eq!(
        text_of(&tree, &format!("details:{QUIT}")).as_deref(),
        Some("binding-yours")
    );
    assert!(labelled(&tree, &format!("restore:{QUIT}")).is_some());
    assert!(labelled(&tree, &format!("unbind:{QUIT}")).is_none());
    // The config's own, of a command that the app lacks, of its name.
    assert_eq!(
        text_of(&tree, &format!("command:{REOPEN}")).as_deref(),
        Some("acme.reopen")
    );
    // macOS's own: its keys key caps, of no change nor removal; another's
    // a button of key caps.
    assert!(matches!(
        find_node(&tree, &format!("keys-text:{SETTINGS}")).map(|node| &node.kind),
        Some(Kind::Keys(keys)) if keys == "⌘,"
    ));
    assert!(matches!(
        find_node(&tree, &format!("keys:{CLEAR}")).map(|node| &node.kind),
        Some(Kind::Button(button)) if button.keycaps && button.label == "⌘K"
    ));
    assert!(labelled(&tree, &format!("unbind:{SETTINGS}")).is_none());
    assert_eq!(
        text_of(&tree, &format!("details:{SETTINGS}")).as_deref(),
        Some("app.settings · binding-system")
    );
    // The filter of a context's name, or of a category's title.
    host.ui_event(&mut plugin, &filter("copy-mode.open"))
        .unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, &format!("binding:{DOWN}")).is_some());
    assert!(find_node(&tree, &format!("binding:{CLEAR}")).is_none());
    host.ui_event(&mut plugin, &filter("category-windows"))
        .unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    assert_eq!(categories_of(&tree), ["category-windows"]);
}

/// The recorder of `key`'s keys, recorded as `keys`.
fn recorded(key: &str, keys: Option<&str>) -> UiEvent {
    on_keys(
        key,
        UiEventKind::Recorded {
            keys: keys.map(str::to_owned),
        },
    )
}

#[test]
fn a_default_s_keys_recorded_write_the_new_keys_and_false_for_the_old() {
    let (mut host, mut plugin) = keyed_host();
    keys_rendered(&mut host, &mut plugin);
    let _ = written(&mut host);
    // A click on the keys shows their recorder, of their keys as macOS
    // writes them, focused.
    host.ui_event(&mut plugin, &on_keys("keys:0", UiEventKind::Click))
        .unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    let field = find_node(&tree, "keys-field:0").expect("the recorder");
    assert!(matches!(&field.kind, Kind::Field(field) if field.records));
    assert_eq!(
        held(&tree, "keys-field:0").map(|(text, _)| text),
        Some(Some("⌘K".to_owned()))
    );
    assert!(host.take_done().iter().any(|request| matches!(
        request,
        Request::FocusNode { key, .. } if key.0 == "keys-field:0"
    )));
    // Keys recorded: the command at its new keys, and `false` at the old.
    host.ui_event(&mut plugin, &recorded("keys-field:0", Some("cmd+shift+k")))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [
            app_key(
                "keys",
                "cmd+shift+k",
                Some(Data::Text("pane.clear".to_owned()))
            ),
            app_key("keys", "cmd+k", Some(Data::Boolean(false))),
        ]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(
        find_node(&tree, "keys-field:0").is_none(),
        "the recorder goes"
    );
    // A default of arguments, as a table of them.
    let goto = place(&host, "cmd+1");
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("keys:{goto}"), UiEventKind::Click),
    )
    .unwrap();
    keys_rendered(&mut host, &mut plugin);
    host.ui_event(
        &mut plugin,
        &recorded(&format!("keys-field:{goto}"), Some("ctrl+1")),
    )
    .unwrap();
    let mut table = BTreeMap::new();
    table.insert("command".to_owned(), Data::Text("window.goto".to_owned()));
    table.insert(
        "args".to_owned(),
        Data::Map(BTreeMap::from([("index".to_owned(), Data::Integer(1))])),
    );
    let done = written(&mut host);
    assert_eq!(done[0], app_key("keys", "ctrl+1", Some(Data::Map(table))));
    assert_eq!(
        done[1],
        app_key("keys", "cmd+1", Some(Data::Boolean(false)))
    );
}

#[test]
fn a_recorder_of_the_same_keys_or_macos_s_writes_nothing_and_its_leaving_puts_it_away() {
    let (mut host, mut plugin) = keyed_host();
    keys_rendered(&mut host, &mut plugin);
    let _ = written(&mut host);
    host.ui_event(&mut plugin, &on_keys("keys:0", UiEventKind::Click))
        .unwrap();
    keys_rendered(&mut host, &mut plugin);
    // macOS's own keys, told under the row, the recorder staying.
    host.ui_event(&mut plugin, &recorded("keys-field:0", Some("cmd+q")))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = keys_rendered(&mut host, &mut plugin);
    let why = text_of(&tree, "refused:binding:0").expect("why");
    assert!(why.contains("macOS's own"), "{why}");
    assert!(find_node(&tree, "keys-field:0").is_some());
    // The same keys: nothing, the recorder gone.
    host.ui_event(&mut plugin, &recorded("keys-field:0", Some("cmd+k")))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "keys-field:0").is_none());
    assert!(text_of(&tree, "refused:binding:0").is_none());
    // Left of no keys recorded: put away, nothing written.
    host.ui_event(&mut plugin, &on_keys("keys:1", UiEventKind::Click))
        .unwrap();
    keys_rendered(&mut host, &mut plugin);
    host.ui_event(&mut plugin, &on_keys("keys-field:1", UiEventKind::Blur))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "keys-field:1").is_none());
}

#[test]
fn a_default_removed_writes_false_the_config_s_own_goes_and_one_taken_away_comes_back() {
    let (mut host, mut plugin) = keyed_host();
    keys_rendered(&mut host, &mut plugin);
    let _ = written(&mut host);
    host.ui_event(&mut plugin, &on_keys("unbind:1", UiEventKind::Click))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("keys", "cmd+n", Some(Data::Boolean(false)))]
    );
    host.deliver(&mut plugin).unwrap();
    keys_rendered(&mut host, &mut plugin);
    // The config's own, whatever its place now.
    let reopen = place(&host, "cmd+shift+t");
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("unbind:{reopen}"), UiEventKind::Click),
    )
    .unwrap();
    assert_eq!(written(&mut host), [app_key("keys", "cmd+shift+t", None)]);
    host.deliver(&mut plugin).unwrap();
    keys_rendered(&mut host, &mut plugin);
    // Keys taken away, given back.
    let quit = place(&host, "cmd+q");
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("restore:{quit}"), UiEventKind::Click),
    )
    .unwrap();
    assert_eq!(written(&mut host), [app_key("keys", "cmd+q", None)]);
}

#[test]
fn keys_that_do_not_change_take_no_click_and_a_default_shared_stays_as_told() {
    let (mut host, mut plugin) = keyed_host();
    let mut given = settings();
    // A default of copy mode's `j` for the palette too, in its context.
    let mut palette = binding(
        "j",
        Some("palette.next"),
        (Some("Next"), Some(Category::Edit)),
        true,
    );
    palette.when = Some("palette.open".to_owned());
    given.keys.push(palette);
    host.set_settings(given);
    host.deliver(&mut plugin).unwrap();
    keys_rendered(&mut host, &mut plugin);
    let _ = written(&mut host);
    // macOS's own: its keys' click, by their text's key or a button's,
    // records nothing.
    for key in [format!("keys-text:{SETTINGS}"), format!("keys:{SETTINGS}")] {
        host.ui_event(&mut plugin, &on_keys(&key, UiEventKind::Click))
            .unwrap();
        let tree = keys_rendered(&mut host, &mut plugin);
        assert!(find_node(&tree, &format!("keys-field:{SETTINGS}")).is_none());
    }
    // A default of keys that another default shares: neither removed nor
    // moved, the other named.
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("unbind:{DOWN}"), UiEventKind::Click),
    )
    .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = keys_rendered(&mut host, &mut plugin);
    let why = text_of(&tree, &format!("refused:binding:{DOWN}")).expect("why");
    assert!(why.contains("binding-shared"), "{why}");
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("keys:{DOWN}"), UiEventKind::Click),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &recorded(&format!("keys-field:{DOWN}"), Some("k")),
    )
    .unwrap();
    assert!(written(&mut host).is_empty());
}

#[test]
fn keys_that_another_binding_takes_are_told_and_a_second_press_takes_their_place() {
    let (mut host, mut plugin) = keyed_host();
    let mut given = settings();
    // The config's own, of its own spelling of ⇧⌘Y, and a global one.
    given.keys.push(binding(
        "shift+cmd+y",
        Some("window.new"),
        (Some("New Window"), Some(Category::Windows)),
        false,
    ));
    given.keys.push(binding(
        "global:ctrl+`",
        Some("window.new"),
        (Some("New Window"), Some(Category::Windows)),
        false,
    ));
    host.set_settings(given);
    host.deliver(&mut plugin).unwrap();
    keys_rendered(&mut host, &mut plugin);
    let _ = written(&mut host);
    // ⌘K's Clear to ⇧⌘Y, which the config's own takes: told, nothing
    // written, the recorder staying.
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("keys:{CLEAR}"), UiEventKind::Click),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &recorded(&format!("keys-field:{CLEAR}"), Some("cmd+shift+y")),
    )
    .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = keys_rendered(&mut host, &mut plugin);
    let told = text_of(&tree, &format!("taken:binding:{CLEAR}")).expect("told");
    assert!(told.contains("binding-taken-again"), "{told}");
    assert!(find_node(&tree, &format!("keys-field:{CLEAR}")).is_some());
    // Pressed again: written at the config's own spelling, in its place.
    host.ui_event(
        &mut plugin,
        &recorded(&format!("keys-field:{CLEAR}"), Some("cmd+shift+y")),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [
            app_key(
                "keys",
                "shift+cmd+y",
                Some(Data::Text("pane.clear".to_owned()))
            ),
            app_key("keys", "cmd+k", Some(Data::Boolean(false))),
        ]
    );
    host.deliver(&mut plugin).unwrap();
    keys_rendered(&mut host, &mut plugin);
    // A global key stays one.
    let global = place(&host, "global:ctrl+`");
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("keys:{global}"), UiEventKind::Click),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &recorded(&format!("keys-field:{global}"), Some("ctrl+shift+space")),
    )
    .unwrap();
    assert_eq!(
        written(&mut host)[0],
        app_key(
            "keys",
            "global:ctrl+shift+space",
            Some(Data::Text("window.new".to_owned()))
        )
    );
}

/// The panel of the new binding, and its menu of the commands.
fn new_binding() -> ViewId {
    ViewId::Panel(PanelId::from(NEW_BINDING))
}

/// The event `kind` of the node of `key` of the new binding's panel, or
/// of its menu of the commands.
fn in_panel(panel: &str, key: &str, kind: UiEventKind) -> UiEvent {
    UiEvent {
        view: ViewId::Panel(PanelId::from(panel)),
        key: key.into(),
        kind,
    }
}

#[test]
fn add_opens_a_panel_of_a_recorder_and_a_menu_of_the_commands_which_writes_the_binding() {
    let (mut host, mut plugin) = keyed_host();
    keys_rendered(&mut host, &mut plugin);
    let _ = written(&mut host);
    // Add, above the bindings and below them, opens the panel, a dialog
    // in the middle of the window.
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(labelled(&tree, ADD_BINDING).is_some() && labelled(&tree, ADD_BINDING_BELOW).is_some());
    host.ui_event(&mut plugin, &on_keys(ADD_BINDING_BELOW, UiEventKind::Click))
        .unwrap();
    let options = host
        .panels()
        .get(&PanelId::from(NEW_BINDING))
        .expect("the panel");
    assert_eq!(
        options.anchor,
        Anchor::ViewWindow {
            view: keys_page(),
            corner: lokyr_plugin_sdk::ui::Corner::Center,
        }
    );
    assert_eq!(options.role, PanelRole::Dialog);
    let panel = host.render(&mut plugin, &new_binding()).expect("the panel");
    let recorder = find_node(&panel, RECORDER).expect("its recorder");
    assert!(matches!(&recorder.kind, Kind::Field(field) if field.records));
    // Add, the panel's default button, waits for the keys and a command.
    assert!(matches!(
        &find_node(&panel, CONFIRM).unwrap().kind,
        Kind::Button(button)
            if button.disabled && button.variant == lokyr_plugin_sdk::view::ButtonVariant::Default
    ));
    // Keys that a binding takes: told, of its command's title.
    host.ui_event(
        &mut plugin,
        &in_panel(
            NEW_BINDING,
            RECORDER,
            UiEventKind::Recorded {
                keys: Some("cmd+k".to_owned()),
            },
        ),
    )
    .unwrap();
    let panel = host.render(&mut plugin, &new_binding()).unwrap();
    assert_eq!(
        held(&panel, RECORDER).map(|(text, _)| text),
        Some(Some("⌘K".to_owned()))
    );
    assert_eq!(text_of(&panel, "taken").as_deref(), Some("binding-taken"));
    // macOS's own: none to take, Add off.
    host.ui_event(
        &mut plugin,
        &in_panel(
            NEW_BINDING,
            RECORDER,
            UiEventKind::Recorded {
                keys: Some("cmd+q".to_owned()),
            },
        ),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &in_panel(COMMANDS, "command-item:window.new", UiEventKind::Click),
    )
    .unwrap();
    let panel = host.render(&mut plugin, &new_binding()).unwrap();
    assert_eq!(
        text_of(&panel, "taken").as_deref(),
        Some("binding-taken-system")
    );
    assert!(matches!(
        &find_node(&panel, CONFIRM).unwrap().kind,
        Kind::Button(button) if button.disabled
    ));
    // The commands' menu, of the categories' submenus, opened below its
    // button.
    host.ui_event(
        &mut plugin,
        &in_panel(NEW_BINDING, CHOOSE_COMMAND, UiEventKind::Click),
    )
    .unwrap();
    assert!(host.panels().contains_key(&PanelId::from(COMMANDS)));
    let menu = host
        .render(&mut plugin, &ViewId::Panel(PanelId::from(COMMANDS)))
        .unwrap();
    let windows = menu
        .children
        .iter()
        .find(|group| {
            matches!(&group.children.first().map(|node| &node.kind),
                Some(Kind::Text(title)) if title == "category-windows")
        })
        .unwrap_or_else(|| panic!("the windows' submenu: {}", snapshot(&menu)));
    assert!(find_node(windows, "command-item:window.new").is_some());
    // Free keys and a command: Add writes the binding and closes.
    host.ui_event(
        &mut plugin,
        &in_panel(
            NEW_BINDING,
            RECORDER,
            UiEventKind::Recorded {
                keys: Some("cmd+shift+y".to_owned()),
            },
        ),
    )
    .unwrap();
    let panel = host.render(&mut plugin, &new_binding()).unwrap();
    assert!(text_of(&panel, "taken").is_none());
    assert_eq!(
        labelled(&panel, CHOOSE_COMMAND)
            .map(|(label, _)| label)
            .as_deref(),
        Some("New Window")
    );
    host.ui_event(
        &mut plugin,
        &in_panel(NEW_BINDING, CONFIRM, UiEventKind::Click),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "keys",
            "cmd+shift+y",
            Some(Data::Text("window.new".to_owned()))
        )]
    );
    assert!(!host.panels().contains_key(&PanelId::from(NEW_BINDING)));
}

#[test]
fn the_new_binding_s_panel_tells_the_binding_that_runs_its_keys_and_adds_none_that_runs_already() {
    let (mut host, mut plugin) = keyed_host();
    // Two defaults of ⌘E, the later of a context, which wins where it
    // holds; and the config's `cmd+}`, of the keys of `cmd+shift+]`.
    let mut settings = settings();
    let mut clear = binding(
        "cmd+e",
        Some("pane.clear"),
        (Some("Clear"), Some(Category::Edit)),
        true,
    );
    clear.when = Some("selection".to_owned());
    clear.detailed = true;
    settings.keys.extend([
        binding(
            "cmd+e",
            Some("window.new"),
            (Some("New Window"), Some(Category::Windows)),
            true,
        ),
        clear,
        binding(
            "cmd+}",
            Some("window.new"),
            (Some("New Window"), Some(Category::Windows)),
            false,
        ),
    ]);
    host.set_settings(settings);
    host.deliver(&mut plugin).unwrap();
    let told = |keys: &str, title: &str| {
        [
            ("keys", Data::Text(keys.to_owned())),
            ("title", Data::Text(title.to_owned())),
        ]
    };
    host.set_message("binding-taken", &told("⌘E", "Clear"), Some("⌘E: Clear"));
    host.set_message(
        "binding-already",
        &told("⌘K", "Clear"),
        Some("⌘K: Clear already"),
    );
    host.set_message(
        "binding-taken-again",
        &told("⌘E", "Clear"),
        Some("⌘E again: Clear"),
    );
    keys_rendered(&mut host, &mut plugin);
    let _ = written(&mut host);
    host.ui_event(&mut plugin, &on_keys(ADD_BINDING, UiEventKind::Click))
        .unwrap();
    let record = |host: &mut FakeHost, plugin: &mut SettingsPage, keys: &str| {
        host.ui_event(
            plugin,
            &in_panel(
                NEW_BINDING,
                RECORDER,
                UiEventKind::Recorded {
                    keys: Some(keys.to_owned()),
                },
            ),
        )
        .unwrap();
        host.render(plugin, &new_binding()).unwrap()
    };
    // The binding that runs the keys, the last of them.
    let panel = record(&mut host, &mut plugin, "cmd+e");
    assert_eq!(text_of(&panel, "taken").as_deref(), Some("⌘E: Clear"));
    // Keys of another spelling than the binding's.
    let panel = record(&mut host, &mut plugin, "cmd+shift+]");
    assert_eq!(text_of(&panel, "taken").as_deref(), Some("binding-taken"));
    // The keys and the command of the binding that runs them: nothing to
    // add, Add off, and a click of it writing nothing.
    record(&mut host, &mut plugin, "cmd+k");
    host.ui_event(
        &mut plugin,
        &in_panel(COMMANDS, "command-item:pane.clear", UiEventKind::Click),
    )
    .unwrap();
    let panel = host.render(&mut plugin, &new_binding()).unwrap();
    assert_eq!(
        text_of(&panel, "taken").as_deref(),
        Some("⌘K: Clear already")
    );
    assert!(matches!(
        &find_node(&panel, CONFIRM).unwrap().kind,
        Kind::Button(button) if button.disabled
    ));
    host.ui_event(
        &mut plugin,
        &in_panel(NEW_BINDING, CONFIRM, UiEventKind::Click),
    )
    .unwrap();
    assert!(written(&mut host).is_empty());
    assert!(host.panels().contains_key(&PanelId::from(NEW_BINDING)));
    // Another command: the keys taken for it.
    host.ui_event(
        &mut plugin,
        &in_panel(COMMANDS, "command-item:window.new", UiEventKind::Click),
    )
    .unwrap();
    let panel = host.render(&mut plugin, &new_binding()).unwrap();
    assert_eq!(text_of(&panel, "taken").as_deref(), Some("binding-taken"));
    assert!(matches!(
        &find_node(&panel, CONFIRM).unwrap().kind,
        Kind::Button(button) if !button.disabled
    ));
    // The command of the binding that runs the keys in a context alone:
    // the keys taken for it everywhere.
    host.ui_event(
        &mut plugin,
        &in_panel(COMMANDS, "command-item:pane.clear", UiEventKind::Click),
    )
    .unwrap();
    let panel = record(&mut host, &mut plugin, "cmd+e");
    assert_eq!(text_of(&panel, "taken").as_deref(), Some("⌘E: Clear"));
    assert!(matches!(
        &find_node(&panel, CONFIRM).unwrap().kind,
        Kind::Button(button) if !button.disabled
    ));
    // A row's keys changed to ⌘E: told of the binding that runs them.
    host.ui_event(
        &mut plugin,
        &in_panel(NEW_BINDING, CANCEL, UiEventKind::Click),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &on_keys(&format!("keys:{CLEAR}"), UiEventKind::Click),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &recorded(&format!("keys-field:{CLEAR}"), Some("cmd+e")),
    )
    .unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    let told = text_of(&tree, &format!("taken:binding:{CLEAR}")).expect("told");
    assert_eq!(told, "⌘E again: Clear");
    // Keys of the config's own entry written another way, added for
    // another command: written at the entry's spelling, of no second entry.
    host.ui_event(&mut plugin, &on_keys(ADD_BINDING, UiEventKind::Click))
        .unwrap();
    host.render(&mut plugin, &new_binding()).unwrap();
    record(&mut host, &mut plugin, "cmd+shift+]");
    host.ui_event(
        &mut plugin,
        &in_panel(COMMANDS, "command-item:pane.clear", UiEventKind::Click),
    )
    .unwrap();
    let _ = written(&mut host);
    host.ui_event(
        &mut plugin,
        &in_panel(NEW_BINDING, CONFIRM, UiEventKind::Click),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [(
            KEYS.to_owned(),
            None,
            "cmd+}".to_owned(),
            Some(Data::Text("pane.clear".to_owned()))
        )]
    );
}

#[test]
fn cancel_closes_the_new_binding_s_panel_and_a_refusal_is_told_in_it() {
    let (mut host, mut plugin) = keyed_host();
    keys_rendered(&mut host, &mut plugin);
    host.ui_event(&mut plugin, &on_keys(ADD_BINDING, UiEventKind::Click))
        .unwrap();
    host.render(&mut plugin, &new_binding());
    // A command that the app lacks, refused, told in the panel.
    host.ui_event(
        &mut plugin,
        &in_panel(
            NEW_BINDING,
            RECORDER,
            UiEventKind::Recorded {
                keys: Some("cmd+shift+y".to_owned()),
            },
        ),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &in_panel(COMMANDS, "command-item:none.such", UiEventKind::Click),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &in_panel(NEW_BINDING, CONFIRM, UiEventKind::Click),
    )
    .unwrap();
    let panel = host.render(&mut plugin, &new_binding()).unwrap();
    let why = text_of(&panel, "refused:new").expect("why");
    assert!(why.contains("none.such"), "{why}");
    // Cancel closes it.
    host.ui_event(
        &mut plugin,
        &in_panel(NEW_BINDING, CANCEL, UiEventKind::Click),
    )
    .unwrap();
    assert!(host.panels().is_empty());
    host.deliver(&mut plugin).unwrap();
    assert!(host.render(&mut plugin, &new_binding()).is_none());
}

#[test]
fn a_file_that_does_not_read_shows_its_error_and_the_page_writes_nothing() {
    let (mut host, mut plugin) = host();
    let mut broken = settings();
    broken.error = Some(lokyr_plugin_sdk::host::ConfigProblem {
        message: "a key `sise` that `[font]` has not".to_owned(),
        line: Some(3),
        column: Some(1),
    });
    host.set_settings(broken);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "file-error").as_deref(),
        Some("settings-file-error-at")
    );
    let _ = written(&mut host);
    host.ui_event(&mut plugin, &submit("field:size", "18"))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    let why = text_of(&tree, "refused:size").unwrap();
    assert!(why.contains("does not read"), "{why}");
    // The file reads again: its error goes.
    host.set_settings(settings());
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "file-error").is_none());
}

#[test]
fn a_field_is_written_as_typing_pauses_and_as_it_is_left_once_of_a_value() {
    let (mut host, mut plugin) = host();
    let _ = written(&mut host);
    let typed = |text: &str| UiEventKind::InputChanged {
        text: text.to_owned(),
        revision: 1,
    };
    // Typing: nothing until it pauses.
    host.ui_event(&mut plugin, &on("field:size", typed("1")))
        .unwrap();
    host.advance(std::time::Duration::from_millis(300));
    host.ui_event(&mut plugin, &on("field:size", typed("17")))
        .unwrap();
    host.advance(std::time::Duration::from_millis(400));
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    host.advance(std::time::Duration::from_millis(300));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Integer(17)))]
    );
    // Left: written at once, the pause's timer gone.
    host.ui_event(&mut plugin, &on("field:size", typed("19")))
        .unwrap();
    host.ui_event(&mut plugin, &on("field:size", UiEventKind::Blur))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Integer(19)))]
    );
    host.advance(std::time::Duration::from_secs(1));
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    // The value in force typed again writes nothing; nor does a field left
    // of nothing typed.
    host.ui_event(&mut plugin, &on("field:size", typed("19")))
        .unwrap();
    host.ui_event(&mut plugin, &submit("field:size", "19"))
        .unwrap();
    host.ui_event(&mut plugin, &on("field:family", UiEventKind::Blur))
        .unwrap();
    assert!(written(&mut host).is_empty());
    // A step down, within the range.
    host.ui_event(
        &mut plugin,
        &on("field:size", UiEventKind::Step { up: false }),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Integer(18)))]
    );
}

#[test]
fn a_step_writes_the_decimals_of_the_step_and_a_text_typed_shows_until_it_is_written() {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    let mut given = settings();
    given.sections[0].keys[1].value = Some(Data::Number(0.95));
    given.sections[0].keys[1].kind = SettingKind::Number {
        minimum: None,
        maximum: None,
        step: Some(0.05),
        integer: false,
    };
    host.set_settings(given);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let _ = written(&mut host);
    // 0.95 less 0.05 is 0.9, not 0.8999999999999999.
    host.ui_event(
        &mut plugin,
        &on("field:size", UiEventKind::Step { up: false }),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Number(0.9)))]
    );
    // A text typed and not written yet is what the field holds, whatever
    // renders meanwhile, so that the host keeps its caret and what follows.
    host.ui_event(
        &mut plugin,
        &on(
            "field:size",
            UiEventKind::InputChanged {
                text: "0.97".to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, "field:size").map(|(text, _)| text),
        Some(Some("0.97".to_owned()))
    );
}

#[test]
fn a_pause_writes_a_whole_value_alone_an_empty_or_half_typed_field_waiting() {
    let (mut host, mut plugin) = host();
    let _ = written(&mut host);
    let typed = |text: &str| UiEventKind::InputChanged {
        text: text.to_owned(),
        revision: 1,
    };
    let pause = |host: &mut FakeHost, plugin: &mut SettingsPage| {
        host.advance(std::time::Duration::from_secs(1));
        host.deliver(plugin).unwrap();
    };
    // Emptied, as a new value is to be typed: not back to the default.
    host.ui_event(&mut plugin, &on("field:size", typed("")))
        .unwrap();
    pause(&mut host, &mut plugin);
    assert!(written(&mut host).is_empty());
    // Half typed, not as the value writes it: nothing, nor its reason.
    host.ui_event(&mut plugin, &on("field:size", typed("13.")))
        .unwrap();
    pause(&mut host, &mut plugin);
    assert!(written(&mut host).is_empty());
    host.ui_event(&mut plugin, &on("field:size", typed("2")))
        .unwrap();
    pause(&mut host, &mut plugin);
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "refused:size").is_none());
    // Whole: written.
    host.ui_event(&mut plugin, &on("field:size", typed("13.5")))
        .unwrap();
    pause(&mut host, &mut plugin);
    assert_eq!(
        written(&mut host),
        [app_key("font", "size", Some(Data::Number(13.5)))]
    );
    // Left half typed: as it reads, its reason told, its text kept in
    // its field to be mended.
    host.ui_event(&mut plugin, &on("field:size", typed("2")))
        .unwrap();
    host.ui_event(&mut plugin, &on("field:size", UiEventKind::Blur))
        .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(text_of(&tree, "refused:size").is_some());
    assert_eq!(
        held(&tree, "field:size").map(|(text, _)| text),
        Some(Some("2".to_owned()))
    );
    // Reset takes it away with the key's value.
    host.ui_event(&mut plugin, &on("reset:size", UiEventKind::Click))
        .unwrap();
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, "field:size").map(|(text, _)| text),
        Some(Some("13".to_owned()))
    );
}

#[test]
fn a_key_names_its_platforms_where_they_differ_and_links_its_text_in_the_guide() {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    let mut given = settings();
    // A key of Linux alone, and one of no text in the guide.
    given.sections[0].keys[0].platforms = vec!["linux".to_owned()];
    given.sections[0].keys[1].guide = None;
    given.sections[0].keys[0].docs = Some("https://lokyr.dev/docs/x.html#y".to_owned());
    host.set_settings(given);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    let row = |key: &str| texts_of(find_node(&tree, &format!("key:{key}")).unwrap());
    assert!(row("family").contains(&"setting-platforms".to_owned()));
    assert!(!row("style").contains(&"setting-platforms".to_owned()));
    // More info, a link, of a key that the guide has.
    assert!(matches!(
        &find_node(&tree, "guide:style").unwrap().kind,
        Kind::Button(button) if button.link
    ));
    assert!(find_node(&tree, "guide:size").is_none());
    host.ui_event(&mut plugin, &on("guide:style", UiEventKind::Click))
        .unwrap();
    assert!(
        host.take_done()
            .contains(&Request::Open("https://lokyr.dev/guide#style".to_owned()))
    );
    // The documentation's page of a key's topic, a link beside it, of a key
    // that has one alone.
    assert!(find_node(&tree, "docs:style").is_none());
    assert!(matches!(
        &find_node(&tree, "docs:family").unwrap().kind,
        Kind::Button(button) if button.link && button.label == "setting-docs"
    ));
    host.take_done();
    host.ui_event(&mut plugin, &on("docs:family", UiEventKind::Click))
        .unwrap();
    assert!(
        host.take_done()
            .contains(&Request::Open("https://lokyr.dev/docs/x.html#y".to_owned()))
    );
}

/// The texts of `tree`, in its order.
fn texts_of(tree: &Node) -> Vec<String> {
    let mut found = Vec::new();
    if let Kind::Text(text) = &tree.kind {
        found.push(text.clone());
    }
    for child in &tree.children {
        found.extend(texts_of(child));
    }
    found
}

#[test]
fn each_section_has_an_icon_of_its_own_of_the_host_s() {
    let section = |name: &str, plugin: bool| SettingsSection {
        name: name.to_owned(),
        plugin: plugin.then(|| format!("lokyr/{name}")),
        replaced_by: None,
        enabled: None,
        description: String::new(),
        keys: Vec::new(),
    };
    let app = [
        "font",
        "text",
        "cursor",
        "window",
        "interface",
        "slots",
        "terminal",
        "scrollback",
        "keyboard",
        "clipboard",
        "links",
        "bell",
        "notifications",
        "agents",
        "sessions",
        "theme",
        "app",
        "updates",
        "debug",
        "triggers",
    ];
    let plugins = [
        "tabs",
        "splits",
        "quick-terminal",
        "search",
        "command-header",
        "blocks",
        "quick-tips",
        "suggestions",
        "completions",
    ];
    let mut icons: Vec<&str> = app
        .iter()
        .map(|name| icon_of(&section(name, false)))
        .chain(plugins.iter().map(|name| icon_of(&section(name, true))))
        .collect();
    // The keys' part's, too.
    icons.push("keyboard");
    assert!(
        icons
            .iter()
            .all(|icon| lokyr_plugin_sdk::view::is_icon(icon)),
        "{icons:?}"
    );
    let mut unique = icons.clone();
    unique.sort_unstable();
    unique.dedup();
    assert_eq!(unique.len(), icons.len(), "{icons:?}");
    // Another's plugin, the plugins' icon.
    assert_eq!(icon_of(&section("acme", true)), "extensions");
}

/// A list of the texts `texts`, as a list's value.
fn programs(texts: &[&str]) -> Data {
    Data::List(
        texts
            .iter()
            .map(|text| Data::Text((*text).to_owned()))
            .collect(),
    )
}

/// Whether the button of `key` in `tree` is dimmed; none of another node.
fn dimmed(tree: &Node, key: &str) -> Option<bool> {
    match &find_node(tree, key)?.kind {
        Kind::Button(button) => Some(button.disabled),
        _ => None,
    }
}

/// Whether the requests `done` focus the node of `key`.
fn focuses(done: &[Request], key: &str) -> bool {
    done.iter()
        .any(|request| matches!(request, Request::FocusNode { key: own, .. } if own.0 == key))
}

/// The text of the table's row of `key` in `tree`, as it shows it, not
/// edited; none of another node.
fn row_text(tree: &Node, key: &str) -> Option<String> {
    let row = find_node(tree, key)?;
    match &row.children.first()?.kind {
        Kind::Text(text) => Some(text.clone()),
        _ => None,
    }
}

/// Whether the requests `done` show the node of `key` in its scroll area.
fn reveals(done: &[Request], key: &str) -> bool {
    done.iter()
        .any(|request| matches!(request, Request::Reveal { key: own, .. } if own.0 == key))
}

#[test]
fn a_list_s_table_edits_adds_and_takes_away_its_rows_and_gives_its_default_back() {
    let (mut host, mut plugin) = host();
    choose(&mut host, &mut plugin, "window");
    let row = |at: usize| format!("{TABLE_ITEM}programs\u{1f}{at}");
    let field = |at: usize| format!("{TABLE_FIELD}programs\u{1f}{at}");
    let click = |key: &str| on(key, UiEventKind::Click);
    let tree = rendered(&mut host, &mut plugin);
    // Each value a row of its text, of no field; the remove button dimmed
    // of no row chosen; at its default, of no Reset.
    assert_eq!(row_text(&tree, &row(0)).as_deref(), Some("claude"));
    assert_eq!(row_text(&tree, &row(1)).as_deref(), Some("codex"));
    assert_eq!(held(&tree, &field(0)), None);
    assert_eq!(held(&tree, "table-new:programs"), None);
    assert_eq!(dimmed(&tree, "table-add:programs"), Some(false));
    assert_eq!(dimmed(&tree, "table-remove:programs"), Some(true));
    assert_eq!(reset_of(&tree, "programs"), None);
    let _ = written(&mut host);
    // A click selects a row, of no field; a second click edits it, of a
    // field of its text, focused.
    host.ui_event(&mut plugin, &click(&row(1))).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(dimmed(&tree, "table-remove:programs"), Some(false));
    assert_eq!(held(&tree, &field(1)), None);
    host.ui_event(&mut plugin, &click(&row(1))).unwrap();
    assert!(focuses(&host.take_done(), &field(1)));
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, &field(1)).and_then(|held| held.0).as_deref(),
        Some("codex")
    );
    assert_eq!(find_node(&tree, &row(1)).map(|_| ()), None);
    // Its text written as Return is pressed, the row shown again.
    host.ui_event(&mut plugin, &submit(&field(1), "codex-cli"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "programs",
            Some(programs(&["claude", "codex-cli"]))
        )]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(held(&tree, &field(1)), None);
    assert_eq!(row_text(&tree, &row(1)).as_deref(), Some("codex-cli"));
    // The remove button takes the selected row away.
    host.ui_event(&mut plugin, &click("table-remove:programs"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("window", "programs", Some(programs(&["claude"])))]
    );
    host.deliver(&mut plugin).unwrap();
    // The add button shows the new row, focused and shown; its text added,
    // trimmed; the row gone once it is.
    host.ui_event(&mut plugin, &click("table-add:programs"))
        .unwrap();
    let done = host.take_done();
    assert!(focuses(&done, "table-new:programs"));
    assert!(reveals(&done, "table-new:programs"));
    let tree = rendered(&mut host, &mut plugin);
    assert!(held(&tree, "table-new:programs").is_some());
    host.ui_event(&mut plugin, &submit("table-new:programs", " aider "))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "programs",
            Some(programs(&["claude", "aider"]))
        )]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(held(&tree, "table-new:programs"), None);
    // A double click edits a row at once, of a row not selected too, as
    // its presses come: a click, a click and the double click; emptied
    // and left, the row goes.
    for at in [0, 1] {
        host.ui_event(&mut plugin, &click(&row(at))).unwrap();
        host.ui_event(&mut plugin, &click(&row(at))).unwrap();
        host.ui_event(&mut plugin, &on(&row(at), UiEventKind::DoubleClick))
            .unwrap();
        assert!(focuses(&host.take_done(), &field(at)), "{at}");
        let tree = rendered(&mut host, &mut plugin);
        assert!(held(&tree, &field(at)).is_some(), "{at}");
    }
    host.ui_event(
        &mut plugin,
        &on(
            &field(1),
            UiEventKind::InputChanged {
                text: String::new(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    assert!(written(&mut host).is_empty());
    host.ui_event(&mut plugin, &on(&field(1), UiEventKind::Blur))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key("window", "programs", Some(programs(&["claude"])))]
    );
    host.deliver(&mut plugin).unwrap();
    // A click on another row, of the field still focused, ends the edit.
    host.ui_event(&mut plugin, &click("table-add:programs"))
        .unwrap();
    host.ui_event(
        &mut plugin,
        &on(
            "table-new:programs",
            UiEventKind::InputChanged {
                text: "gemini".to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    host.ui_event(&mut plugin, &click(&row(0))).unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "programs",
            Some(programs(&["claude", "gemini"]))
        )]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(held(&tree, "table-new:programs"), None);
    // One there already: refused, told under the key.
    host.ui_event(&mut plugin, &click("table-add:programs"))
        .unwrap();
    host.ui_event(&mut plugin, &submit("table-new:programs", "claude"))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:programs").as_deref(),
        Some("setting-table-taken")
    );
    // Off its default, Reset gives it back.
    assert_eq!(reset_of(&tree, "programs"), Some(false));
    host.ui_event(&mut plugin, &click("reset:programs"))
        .unwrap();
    assert_eq!(written(&mut host), [app_key("window", "programs", None)]);
}

#[test]
fn a_list_of_folders_chooses_a_row_s_folder_in_the_open_panel() {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.focus(Some(PaneId(1)));
    let window = host.pane(PaneId(1)).window;
    let mut all = settings();
    let mut folders = key(
        "folders",
        Some(programs(&["~/src/*", "/opt"])),
        Some(Data::List(Vec::new())),
        SettingKind::List {
            max_length: Some(1024),
        },
    );
    folders.control = Some("folders".to_owned());
    all.sections
        .iter_mut()
        .find(|section| section.name == "window")
        .unwrap()
        .keys
        .push(folders);
    host.set_settings(all);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "window");
    let _ = written(&mut host);
    let row = |at: usize| format!("{TABLE_ITEM}folders\u{1f}{at}");
    let button = |at: usize| format!("{TABLE_FOLDER}folders\u{1f}{at}");
    let click = |key: &str| on(key, UiEventKind::Click);
    let home = std::env::home_dir().map_or_else(
        || "/Users/me".to_owned(),
        |home| home.to_string_lossy().trim_end_matches('/').to_owned(),
    );
    // No button of a row not chosen, nor of a list of no folders.
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, &button(0)).is_none());
    assert!(find_node(&tree, &format!("{TABLE_FOLDER}programs\u{1f}0")).is_none());
    // The row chosen shows its button, which shows the open panel at its
    // folder, past its last part `*`.
    host.ui_event(&mut plugin, &click(&row(0))).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, &button(0)).is_some());
    host.ui_event(&mut plugin, &click(&button(0))).unwrap();
    let choices = host.folder_choices();
    assert_eq!(choices.len(), 1);
    let (id, shown, start) = choices[0].clone();
    assert_eq!((shown, start.as_deref()), (window, Some("~/src")));
    // The folder chosen in the row's place, from `~` in the home folder.
    host.answer_folder(id, Some(&format!("{home}/work")));
    host.deliver(&mut plugin).unwrap();
    let work = lokyr_plugin_sdk::host::home_abbreviated(&format!("{home}/work"));
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "folders",
            Some(programs(&[work.as_str(), "/opt"]))
        )]
    );
    // A row edited: its button shows the folder typed, and a cancel
    // changes nothing.
    host.ui_event(&mut plugin, &click(&row(1))).unwrap();
    host.ui_event(&mut plugin, &click(&row(1))).unwrap();
    let field = format!("{TABLE_FIELD}folders\u{1f}1");
    let typed = UiEventKind::InputChanged {
        text: "/usr/local".to_owned(),
        revision: 1,
    };
    host.ui_event(&mut plugin, &on(&field, typed)).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, &button(1)).is_some());
    host.ui_event(&mut plugin, &click(&button(1))).unwrap();
    let (id, _, start) = host.folder_choices()[0].clone();
    assert_eq!(start.as_deref(), Some("/usr/local"));
    host.answer_folder(id, None);
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    // Chosen of the same row: in its place, of its edit dropped.
    host.ui_event(&mut plugin, &click(&button(1))).unwrap();
    let (id, _, _) = host.folder_choices()[0].clone();
    host.answer_folder(id, Some("/var/db"));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "folders",
            Some(programs(&[work.as_str(), "/var/db"]))
        )]
    );
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(held(&tree, &field), None);
    // The new row's button adds the folder chosen after the others,
    // selected; one that the list holds refused.
    host.ui_event(&mut plugin, &click("table-add:folders"))
        .unwrap();
    let new = format!("{TABLE_FOLDER_NEW}folders");
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, &new).is_some());
    host.ui_event(&mut plugin, &click(&new)).unwrap();
    let (id, _, start) = host.folder_choices()[0].clone();
    assert_eq!(start, None);
    host.answer_folder(id, Some("/srv"));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "window",
            "folders",
            Some(programs(&[work.as_str(), "/var/db", "/srv"]))
        )]
    );
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, &button(2)).is_some());
    host.ui_event(&mut plugin, &click(&button(2))).unwrap();
    let (id, _, _) = host.folder_choices()[0].clone();
    host.answer_folder(id, Some("/var/db"));
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:folders").as_deref(),
        Some("setting-table-taken")
    );
}

/// A host of the settings of [`settings`], its `window` section of a share
/// of `opacity` from 0.1 to 1, of a slider, and of an image's file `picture`,
/// each of its value; and the plugin, that section chosen.
fn host_of_a_picture(opacity: Option<Data>, picture: Option<&str>) -> (FakeHost, SettingsPage) {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.focus(Some(PaneId(1)));
    let mut all = settings();
    let share = SettingKind::Number {
        minimum: Some(0.1),
        maximum: Some(1.0),
        step: Some(0.05),
        integer: false,
    };
    let window = all
        .sections
        .iter_mut()
        .find(|section| section.name == "window")
        .unwrap();
    window.keys.push(SettingKey {
        control: Some("slider".to_owned()),
        ..key("opacity", opacity, Some(Data::Number(0.3)), share)
    });
    window
        .keys
        .push(controlled("picture", picture, "image-file"));
    host.set_settings(all);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "window");
    let _ = written(&mut host);
    (host, plugin)
}

/// The one file's choice whose panel shows, and its id.
fn asked_file(host: &FakeHost) -> (u64, lokyr_plugin_sdk::fake::FileChoice) {
    let choices = host.file_choices();
    assert_eq!(choices.len(), 1);
    let (id, choice) = choices.first_key_value().expect("a panel");
    (*id, choice.clone())
}

/// The slider of `key` in `tree`.
fn slider_of(tree: &Node, key: &str) -> Option<lokyr_plugin_sdk::view::Slider> {
    match &find_node(tree, key)?.kind {
        Kind::Slider(slider) => Some(slider.clone()),
        _ => None,
    }
}

/// The value of the slider of `key` in the page rendered anew, and the text
/// that the field beside it holds.
fn slid_to(host: &mut FakeHost, plugin: &mut SettingsPage, key: &str) -> (f64, Option<String>) {
    let tree = rendered(host, plugin);
    let slider = slider_of(&tree, &format!("slide:{key}")).expect("its slider");
    let (text, _) = held(&tree, &format!("field:{key}")).expect("its field");
    (slider.value, text)
}

#[test]
fn a_share_has_a_slider_beside_its_field_of_its_range_and_of_the_value_shown() {
    let (mut host, mut plugin) = host_of_a_picture(Some(Data::Number(0.45)), None);
    let tree = rendered(&mut host, &mut plugin);
    let slider = slider_of(&tree, "slide:opacity").expect("a slider");
    assert_eq!((slider.min, slider.max, slider.step), (0.1, 1.0, 0.05));
    assert_eq!((slider.value, slider.disabled), (0.45, false));
    assert_eq!(
        find_node(&tree, "slide:opacity").unwrap().label.as_deref(),
        Some("opacity"),
        "what accessibility calls it"
    );
    // A number of no such control has its field alone.
    choose(&mut host, &mut plugin, "font");
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "field:size").is_some());
    assert!(find_node(&tree, "slide:size").is_none());
    choose(&mut host, &mut plugin, "window");
    // Its knob follows the number typed, within its range, and stays where
    // the value in force is while the text is no number.
    let mut typed = |text: &str| {
        let kind = UiEventKind::InputChanged {
            text: text.to_owned(),
            revision: 1,
        };
        host.ui_event(&mut plugin, &on("field:opacity", kind))
            .unwrap();
        slid_to(&mut host, &mut plugin, "opacity").0
    };
    assert_eq!(typed(" 0.8"), 0.8);
    assert_eq!(typed("7"), 1.0);
    assert_eq!(typed("-3"), 0.1);
    assert_eq!(typed("0.x"), 0.45);
    assert_eq!(typed("nan"), 0.45);
    // Whole, as the config may write it; and unset, at its start.
    let (mut host, mut plugin) = host_of_a_picture(Some(Data::Integer(1)), None);
    assert_eq!(slid_to(&mut host, &mut plugin, "opacity").0, 1.0);
    let (mut host, mut plugin) = host_of_a_picture(None, None);
    assert_eq!(slid_to(&mut host, &mut plugin, "opacity").0, 0.1);
}

#[test]
fn a_drag_of_a_slider_shows_in_its_field_and_is_written_as_it_rests_or_ends() {
    let (mut host, mut plugin) = host_of_a_picture(Some(Data::Number(0.3)), None);
    let slide = |value: f64, ended: bool| on("slide:opacity", UiEventKind::Slide { value, ended });
    let opacity = |value: Data| app_key("window", "opacity", Some(value));
    let wait = |host: &mut FakeHost, plugin: &mut SettingsPage, millis: u64| {
        host.advance(std::time::Duration::from_millis(millis));
        host.deliver(plugin).unwrap();
    };
    // On the way: the page renders its values, and nothing is written.
    for value in [0.35, 0.4, 0.45] {
        host.ui_event(&mut plugin, &slide(value, false)).unwrap();
        assert!(host.take_done().contains(&Request::RequestRender(page())));
        wait(&mut host, &mut plugin, 100);
        assert!(written(&mut host).is_empty(), "{value}");
        assert_eq!(
            slid_to(&mut host, &mut plugin, "opacity"),
            (value, Some(value.to_string()))
        );
    }
    // At rest while the knob is still held: written, once, sooner than a
    // field typed into.
    wait(&mut host, &mut plugin, 60);
    assert_eq!(written(&mut host), [opacity(Data::Number(0.45))]);
    // Let go there: the value in force, written no more.
    host.ui_event(&mut plugin, &slide(0.45, true)).unwrap();
    assert!(written(&mut host).is_empty());
    // Let go elsewhere: at once, and its pause writes nothing after.
    host.ui_event(&mut plugin, &slide(0.95, false)).unwrap();
    host.ui_event(&mut plugin, &slide(1.0, false)).unwrap();
    host.ui_event(&mut plugin, &slide(1.0, true)).unwrap();
    assert_eq!(written(&mut host), [opacity(Data::Integer(1))]);
    wait(&mut host, &mut plugin, 1000);
    assert!(written(&mut host).is_empty());
    // A key's step, written as it comes.
    host.ui_event(&mut plugin, &slide(0.95, true)).unwrap();
    assert_eq!(written(&mut host), [opacity(Data::Number(0.95))]);
    assert_eq!(slid_to(&mut host, &mut plugin, "opacity").0, 0.95);
}

#[test]
fn an_image_s_button_chooses_its_file_in_the_open_panel_from_its_folder() {
    let home = std::env::home_dir().map_or_else(
        || "/Users/me".to_owned(),
        |home| home.to_string_lossy().trim_end_matches('/').to_owned(),
    );
    let (mut host, mut plugin) = host_of_a_picture(None, Some("~/Pictures/sea.png"));
    let window = host.pane(PaneId(1)).window;
    let click = |key: &str| on(key, UiEventKind::Click);
    let tree = rendered(&mut host, &mut plugin);
    let button = find_node(&tree, "image:picture").expect("its button");
    assert_eq!(button.label.as_deref(), Some("setting-image"));
    // An image's alone.
    choose(&mut host, &mut plugin, "font");
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "field:family").is_some());
    assert!(find_node(&tree, "image:family").is_none());
    choose(&mut host, &mut plugin, "window");
    // The panel of its file's folder, of images alone.
    host.ui_event(&mut plugin, &click("image:picture")).unwrap();
    let (id, choice) = asked_file(&host);
    assert_eq!(choice.window, window);
    assert_eq!(choice.start.as_deref(), Some("~/Pictures"));
    for extension in ["png", "jpg", "heic"] {
        assert!(choice.extensions.iter().any(|own| own == extension));
    }
    // The end of a panel that is not its own.
    let other = Event::FileChosen {
        id: id + 100,
        path: Some("/opt/art/z.png".to_owned()),
        error: None,
    };
    host.events(&mut plugin, &[other]).unwrap();
    assert!(written(&mut host).is_empty());
    // Chosen: written, from `~` in the home folder.
    host.answer_file(id, Some(&format!("{home}/Pictures/hills.heic")));
    host.deliver(&mut plugin).unwrap();
    let picture = |path: &str| {
        app_key(
            "window",
            "picture",
            Some(Data::Text(lokyr_plugin_sdk::host::home_abbreviated(path))),
        )
    };
    assert_eq!(
        written(&mut host),
        [picture(&format!("{home}/Pictures/hills.heic"))]
    );
    // From the folder of the text typed, which a cancel leaves.
    let typed = |text: &str| {
        let kind = UiEventKind::InputChanged {
            text: text.to_owned(),
            revision: 1,
        };
        on("field:picture", kind)
    };
    host.ui_event(&mut plugin, &typed("/opt/art/x.png"))
        .unwrap();
    host.ui_event(&mut plugin, &click("image:picture")).unwrap();
    let (id, choice) = asked_file(&host);
    assert_eq!(choice.start.as_deref(), Some("/opt/art"));
    host.answer_file(id, None);
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, "field:picture").and_then(|(text, _)| text),
        Some("/opt/art/x.png".to_owned())
    );
    // Chosen, in place of the text typed, which its pause writes no more.
    host.ui_event(&mut plugin, &click("image:picture")).unwrap();
    let (id, _) = asked_file(&host);
    host.answer_file(id, Some("/opt/art/y.png"));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(written(&mut host), [picture("/opt/art/y.png")]);
    host.advance(std::time::Duration::from_secs(1));
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, "field:picture").and_then(|(text, _)| text),
        Some("/opt/art/y.png".to_owned())
    );
}

#[test]
fn a_plugin_s_image_goes_to_its_section_though_the_app_has_one_of_its_name() {
    let (mut host, mut plugin) = host_of_a_picture(None, Some("/opt/art/x.png"));
    let mut all = host.settings().clone();
    let mut theirs = all.sections[1].clone();
    assert_eq!(theirs.name, "window");
    theirs.plugin = Some("lokyr/window".to_owned());
    all.sections.push(theirs);
    host.set_settings(all);
    host.deliver(&mut plugin).unwrap();
    choose_under(&mut host, &mut plugin, Some("sidebar-built-in"), "window");
    let click = on("image:picture", UiEventKind::Click);
    host.ui_event(&mut plugin, &click).unwrap();
    let (id, _) = asked_file(&host);
    host.answer_file(id, Some("/opt/art/y.png"));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        written(&mut host),
        [(
            "window".to_owned(),
            Some("lokyr/window".to_owned()),
            "picture".to_owned(),
            Some(Data::Text("/opt/art/y.png".to_owned()))
        )]
    );
}

#[test]
fn an_image_s_panel_starts_where_the_system_likes_of_no_folder_and_of_a_key_gone_writes_nothing() {
    let (mut host, mut plugin) = host_of_a_picture(None, None);
    let click = on("image:picture", UiEventKind::Click);
    host.ui_event(&mut plugin, &click).unwrap();
    let (id, choice) = asked_file(&host);
    assert_eq!(choice.start, None);
    // The key goes while the panel shows, as its section does.
    host.set_settings(settings());
    host.answer_file(id, Some("/opt/art/y.png"));
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    // A file's folder: of a path alone.
    for (text, folder) in [
        ("", None),
        ("sea.png", None),
        ("Pictures/sea.png", None),
        ("/sea.png", Some("/")),
        ("~/sea.png", Some("~")),
        (" /a/b/sea.png ", Some("/a/b")),
    ] {
        assert_eq!(folder_of(text).as_deref(), folder, "{text:?}");
    }
}

#[test]
fn a_key_that_does_not_apply_dims_its_slider_and_its_image_s_button() {
    let tree = super::dimmed(row_of(
        vec![
            Node::slider(0.5, (0.0, 1.0), 0.0).key("slide:x"),
            icon_button("folder", "image:x", "x".to_owned(), (24.0, 24.0)),
        ],
        4.0,
    ));
    for key in ["slide:x", "image:x"] {
        assert!(find_node(&tree, key).unwrap().kind.disabled(), "{key}");
    }
}

#[test]
fn a_table_keeps_its_height_and_scrolls_its_rows_past_five() {
    let (mut host, mut plugin) = host();
    choose(&mut host, &mut plugin, "window");
    let scrolls = |tree: &Node| find_node(tree, "table-rows:programs").is_some();
    let tree = rendered(&mut host, &mut plugin);
    assert!(!scrolls(&tree));
    assert!(find_node(&tree, "table:programs").is_some());
    // Five rows of their own, then a sixth of the new row: they scroll.
    for (at, text) in ["aider", "gemini", "goose"].iter().enumerate() {
        host.ui_event(&mut plugin, &on("table-add:programs", UiEventKind::Click))
            .unwrap();
        host.ui_event(&mut plugin, &submit("table-new:programs", text))
            .unwrap();
        let mut texts = vec!["claude", "codex"];
        texts.extend(["aider", "gemini", "goose"].iter().take(at + 1));
        assert_eq!(
            written(&mut host),
            [app_key("window", "programs", Some(programs(&texts)))]
        );
        host.deliver(&mut plugin).unwrap();
    }
    let tree = rendered(&mut host, &mut plugin);
    assert!(!scrolls(&tree));
    host.ui_event(&mut plugin, &on("table-add:programs", UiEventKind::Click))
        .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(scrolls(&tree));
}

/// The texts of the sidebar's items in `tree`, each of its icon and title.
fn sidebar_of(tree: &Node) -> Vec<String> {
    rows_of(tree)
        .into_iter()
        .filter(|row| !row.starts_with("# "))
        .collect()
}

/// The rows of the sidebar in `tree`: a heading's `# ` and its text, a
/// section's its title.
fn rows_of(tree: &Node) -> Vec<String> {
    let Kind::List(list) = &find_node(tree, SECTIONS).expect("the sidebar's list").kind else {
        panic!("a list");
    };
    assert_eq!(list.count, list.items.len());
    list.items
        .iter()
        .map(|item| {
            assert!(!item.divider);
            if item.heading {
                assert_eq!(item.texts.len(), 1);
                format!("# {}", item.texts[0])
            } else {
                item.texts[1].clone()
            }
        })
        .collect()
}

#[test]
fn the_sidebar_lists_lokyr_s_its_plugins_and_the_others_sections_each_under_a_heading_by_title() {
    let mut settings = settings();
    let section = |name: &str, plugin: &str| SettingsSection {
        name: name.to_owned(),
        plugin: Some(plugin.to_owned()),
        replaced_by: None,
        enabled: None,
        description: String::new(),
        keys: vec![key(
            &format!("{name}-key"),
            None,
            None,
            SettingKind::Text {
                min_length: None,
                max_length: Some(256),
                examples: Vec::new(),
            },
        )],
    };
    // Others' plugins before Lokyr's own in the settings' order, and none
    // in their titles' order.
    settings.sections.push(section("zeta", "acme/zeta"));
    settings.sections.push(section("Alpha", "acme/alpha"));
    settings.sections.push(section("blocks", "lokyr/blocks"));
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    // Each group in its titles' order, whatever their case.
    assert_eq!(
        rows_of(&tree),
        [
            "# sidebar-lokyr",
            "font",
            "theme",
            "window",
            "# sidebar-built-in",
            "blocks",
            "tabs",
            "# sidebar-third-party",
            "Alpha",
            "zeta",
        ]
    );
    // The page shows at the first section, below its heading, which the
    // sidebar selects.
    assert!(held(&tree, "field:size").is_some(), "{}", snapshot(&tree));
    // A click on a heading chooses nothing; on a section, that section.
    host.ui_event(&mut plugin, &select_row(4)).unwrap();
    assert!(held(&rendered(&mut host, &mut plugin), "field:size").is_some());
    host.ui_event(&mut plugin, &select_row(9)).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(
        held(&tree, "field:zeta-key").is_some(),
        "{}",
        snapshot(&tree)
    );
    // A search keeps the groups, of the headings of those that show.
    host.ui_event(&mut plugin, &search("zeta-key")).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(rows_of(&tree), ["# sidebar-third-party", "zeta"]);
    assert_eq!(selected(&mut host), [1]);
    host.ui_event(&mut plugin, &search("key")).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        rows_of(&tree),
        [
            "# sidebar-built-in",
            "blocks",
            "# sidebar-third-party",
            "Alpha",
            "zeta",
        ]
    );
    // The section chosen, still shown, selected below its heading.
    assert_eq!(selected(&mut host), [4]);
}

#[test]
fn the_sidebar_s_sections_follow_their_titles_in_the_language_shown() {
    let titled = |titles: [(&str, &str); 4]| {
        let (mut host, mut plugin) = host();
        for (id, title) in titles {
            host.set_message(id, &[], Some(title));
        }
        rows_of(&rendered(&mut host, &mut plugin))
    };
    assert_eq!(
        titled([
            ("section-font", "Font"),
            ("section-theme", "Theme"),
            ("section-window", "Window"),
            ("sidebar-lokyr", "Lokyr"),
        ]),
        [
            "# Lokyr",
            "Font",
            "Theme",
            "Window",
            "# sidebar-built-in",
            "tabs"
        ]
    );
    assert_eq!(
        titled([
            ("section-font", "Font"),
            ("section-theme", "Tema"),
            ("section-window", "Finestra"),
            ("sidebar-built-in", "Plugin integrati"),
        ]),
        [
            "# sidebar-lokyr",
            "Finestra",
            "Font",
            "Tema",
            "# Plugin integrati",
            "tabs"
        ]
    );
}

#[test]
fn the_chosen_section_stays_as_the_language_shown_changes_its_place() {
    let (mut host, mut plugin) = host();
    let english = [
        ("section-font", "Font"),
        ("section-theme", "Theme"),
        ("section-window", "Window"),
    ];
    for (id, title) in english {
        host.set_message(id, &[], Some(title));
    }
    choose(&mut host, &mut plugin, "Window");
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "title").as_deref(), Some("Window"));
    let _ = host.take_done();
    // Of another language, as `[app] language` changes and the settings
    // apply anew: the window's section first, and still the one shown,
    // the sidebar's selection at its row.
    let italian = [
        ("section-font", "Font"),
        ("section-theme", "Tema"),
        ("section-window", "Finestra"),
    ];
    for (id, title) in italian {
        host.set_message(id, &[], Some(title));
    }
    let mut changed = settings();
    changed.sections[0].keys[1].value = Some(Data::Integer(16));
    host.set_settings(changed);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    let rows = rows_of(&tree);
    assert_eq!(rows[1], "Finestra", "{rows:?}");
    assert_eq!(text_of(&tree, "title").as_deref(), Some("Finestra"));
    assert_eq!(selected(&mut host), [1]);
    // A value changed again, of no new order: no selection, so that the
    // sidebar's list scrolls not.
    let mut again = settings();
    again.sections[0].keys[1].value = Some(Data::Integer(17));
    host.set_settings(again);
    host.deliver(&mut plugin).unwrap();
    assert!(selected(&mut host).is_empty());
}

#[test]
fn the_chosen_section_stays_as_a_plugin_s_section_comes_or_goes_before_it() {
    let (mut host, mut plugin) = host();
    choose(&mut host, &mut plugin, "tabs");
    let _ = host.take_done();
    // A plugin's section that sorts before it comes, as the plugin is
    // turned on.
    let mut more = settings();
    let mut blocks = more.sections[3].clone();
    blocks.name = "blocks".to_owned();
    blocks.plugin = Some("lokyr/blocks".to_owned());
    more.sections.push(blocks);
    host.set_settings(more);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        rows_of(&tree)[4..],
        ["# sidebar-built-in", "blocks", "tabs"]
    );
    assert_eq!(text_of(&tree, "title").as_deref(), Some("tabs"));
    assert_eq!(selected(&mut host), [6]);
    // And goes again.
    host.set_settings(settings());
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "title").as_deref(), Some("tabs"));
    assert_eq!(selected(&mut host), [5]);
    // The chosen section gone, the first shows.
    let mut fewer = settings();
    fewer.sections.pop();
    host.set_settings(fewer);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "title").as_deref(), Some("font"));
    assert_eq!(selected(&mut host), [1]);
}

#[test]
fn the_sidebar_s_titles_sort_whatever_their_case_and_their_accents() {
    assert!(sort_key("Éditeur") < sort_key("fenêtre"));
    assert!(sort_key("Agenti") < sort_key("aggiornamenti"));
    assert_eq!(sort_key("ÀÇÈÌÑÒÙÝ"), "aceinouy");
    assert_eq!(sort_key("Tab"), sort_key("tab"));
}

/// The search's text `text`, as it is typed.
fn search(text: &str) -> UiEvent {
    on(
        SEARCH,
        UiEventKind::InputChanged {
            text: text.to_owned(),
            revision: 1,
        },
    )
}

/// The items that the calls selected since the last look in the lists of
/// the page.
fn selected(host: &mut FakeHost) -> Vec<usize> {
    host.take_done()
        .into_iter()
        .filter_map(|request| match request {
            Request::Select { key, item, .. } if key.0 == SECTIONS => Some(item),
            _ => None,
        })
        .collect()
}

#[test]
fn a_search_shows_the_sections_and_the_keys_that_hold_its_words() {
    let (mut host, mut plugin) = host();
    let tree = rendered(&mut host, &mut plugin);
    // A search field, of the page's regular text, which the host draws of
    // its magnifying glass and of the button that empties it.
    let field = find_node(&tree, SEARCH).unwrap_or_else(|| panic!("{}", snapshot(&tree)));
    assert!(matches!(&field.kind, Kind::Field(own) if own.search));
    assert_eq!(field.style.text_size, Some(TextSize::Regular));

    // A key's name, of its case aside: the font's section alone, of that
    // key alone, still chosen.
    host.ui_event(&mut plugin, &search("SIZE")).unwrap();
    assert!(selected(&mut host).contains(&1));
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(sidebar_of(&tree), ["font"], "{}", snapshot(&tree));
    assert!(
        find_node(&tree, "key:size").is_some(),
        "{}",
        snapshot(&tree)
    );
    assert!(find_node(&tree, "key:family").is_none());

    // Words in any order, of keys' names and what they do, across
    // sections: the first of them chosen, as the font's holds none, under
    // its group's heading.
    host.ui_event(&mut plugin, &search("does ro")).unwrap();
    assert_eq!(selected(&mut host), [1]);
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        rows_of(&tree),
        ["# sidebar-lokyr", "window", "# sidebar-built-in", "tabs"],
        "{}",
        snapshot(&tree)
    );
    assert!(
        find_node(&tree, "key:scrollbar").is_some(),
        "{}",
        snapshot(&tree)
    );
    assert!(find_node(&tree, "key:programs").is_some());
    assert!(find_node(&tree, "key:opaque-titlebar").is_none());
}

#[test]
fn a_search_chooses_its_first_section_where_the_chosen_one_holds_none() {
    let (mut host, mut plugin) = host();
    rendered(&mut host, &mut plugin);
    host.ui_event(&mut plugin, &search("scrollbar")).unwrap();
    // The window's section, chosen, the sidebar's first item, under its
    // heading.
    assert_eq!(selected(&mut host), [1]);
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(sidebar_of(&tree), ["window"], "{}", snapshot(&tree));
    assert!(
        find_node(&tree, "key:scrollbar").is_some(),
        "{}",
        snapshot(&tree)
    );
    assert!(find_node(&tree, "key:opaque-titlebar").is_none());

    // A section's title shows all of its keys; the sidebar's items are of
    // the sections shown.
    host.ui_event(&mut plugin, &search("tabs")).unwrap();
    choose(&mut host, &mut plugin, "tabs");
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(sidebar_of(&tree), ["tabs"], "{}", snapshot(&tree));
    assert!(
        find_node(&tree, "key:column-width").is_some(),
        "{}",
        snapshot(&tree)
    );
    assert!(find_node(&tree, "key:background").is_some());
}

#[test]
fn the_page_shown_again_shows_no_search_nor_refusal_as_its_fields_are_empty() {
    let (mut host, mut plugin) = host();
    let whole = sidebar_of(&rendered(&mut host, &mut plugin));
    host.ui_event(&mut plugin, &search("nothing at all"))
        .unwrap();
    host.ui_event(&mut plugin, &submit("field:size", "2"))
        .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_ne!(sidebar_of(&tree), whole);
    // The window closed and opened again: its search field is empty, and
    // so is the page's search, of no refusal nor text typed.
    host.hide_page();
    host.deliver(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(sidebar_of(&tree), whole);
    assert!(find_node(&tree, "no-match").is_none());
    assert!(find_node(&tree, "refused:size").is_none());
    assert_eq!(
        held(&tree, "field:size").map(|(text, _)| text),
        Some(Some("15".to_owned()))
    );
}

/// A text typed into the Keys part's filter.
fn filter(text: &str) -> UiEvent {
    on_keys(
        "keys-filter",
        UiEventKind::InputChanged {
            text: text.to_owned(),
            revision: 1,
        },
    )
}

#[test]
fn the_keys_page_s_filter_shows_the_bindings_of_its_words_and_empties_as_the_page_shows_anew() {
    let (mut host, mut plugin) = keyed_host();
    let tree = keys_rendered(&mut host, &mut plugin);
    // Beside Add, a search field.
    let field = find_node(&tree, "keys-filter").unwrap();
    assert!(matches!(&field.kind, Kind::Field(own) if own.search));
    assert!(find_node(&tree, "add-binding").is_some());
    // A command's title, keys as macOS writes them and as the config does,
    // and a context.
    for (words, shown) in [
        ("clear", CLEAR),
        ("⌘K", CLEAR),
        ("cmd+k", CLEAR),
        ("copy-mode.open", DOWN),
    ] {
        host.ui_event(&mut plugin, &filter(words)).unwrap();
        let tree = keys_rendered(&mut host, &mut plugin);
        assert!(keys_of(&tree, shown).is_some(), "{words}");
        let others: Vec<usize> = [CLEAR, DOWN, QUIT, REOPEN]
            .into_iter()
            .filter(|&at| at != shown && keys_of(&tree, at).is_some())
            .collect();
        assert!(others.is_empty(), "{words}: {others:?}");
    }
    // Words of no binding: said so.
    host.ui_event(&mut plugin, &filter("nothing at all"))
        .unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(text_of(&tree, "keys-no-match").is_some());
    // Emptied, as its clear button or Escape tells it, every binding back.
    host.ui_event(&mut plugin, &filter("")).unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(keys_of(&tree, QUIT).is_some() && keys_of(&tree, CLEAR).is_some());
    // The page shown anew, of an empty field, filters nothing.
    host.ui_event(&mut plugin, &filter("clear")).unwrap();
    host.hide_page();
    host.deliver(&mut plugin).unwrap();
    host.show_page(KEYS_PAGE);
    host.deliver(&mut plugin).unwrap();
    let tree = keys_rendered(&mut host, &mut plugin);
    assert!(keys_of(&tree, QUIT).is_some());
}

#[test]
fn the_settings_search_finds_no_binding_which_their_own_page_lists() {
    let (mut host, mut plugin) = host();
    rendered(&mut host, &mut plugin);
    for words in ["clear", "⌘Q", "cmd+k", "section-keys"] {
        host.ui_event(&mut plugin, &search(words)).unwrap();
        let tree = rendered(&mut host, &mut plugin);
        assert!(
            !sidebar_of(&tree).contains(&"section-keys".to_owned()),
            "{words}: {}",
            snapshot(&tree)
        );
        assert_eq!(keys_of(&tree, CLEAR), None, "{words}");
        assert_eq!(keys_of(&tree, QUIT), None, "{words}");
    }
}

#[test]
fn a_search_of_no_match_says_so_and_its_button_empties_it() {
    let (mut host, mut plugin) = host();
    choose(&mut host, &mut plugin, "tabs");
    host.ui_event(&mut plugin, &search("nowhere")).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(sidebar_of(&tree).is_empty());
    assert_eq!(
        text_of(&tree, "no-match").as_deref(),
        Some("settings-no-match"),
        "{}",
        snapshot(&tree)
    );

    // Emptied, as its clear button or Escape tells it: every section
    // back, the one chosen before still chosen.
    host.ui_event(&mut plugin, &search("")).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(sidebar_of(&tree), ["font", "theme", "window", "tabs"]);
    assert!(
        find_node(&tree, "key:column-width").is_some(),
        "{}",
        snapshot(&tree)
    );
}

/// Highlights the item `at` of the menu of `name`, as the arrows or the
/// pointer go over it, or none, as the menu closes.
fn highlight(host: &mut FakeHost, plugin: &mut SettingsPage, name: &str, at: Option<usize>) {
    let event = on(
        &format!("choose:{name}"),
        UiEventKind::Highlight { item: at },
    );
    host.ui_event(plugin, &event).unwrap();
}

/// The font's previews that the calls asked since the last look.
fn previews(host: &mut FakeHost) -> Vec<Request> {
    host.take_done()
        .into_iter()
        .filter(|request| {
            matches!(
                request,
                Request::PreviewFont(_) | Request::PreviewFontStyle { .. }
            )
        })
        .collect()
}

#[test]
fn a_font_s_family_and_a_face_s_style_show_as_their_items_are_highlighted() {
    let (mut host, mut plugin) = host();
    // The family of the monospaced ones' menu.
    let mut shown = settings();
    shown.sections[0].keys[0] = controlled("family", None, "monospaced-family");
    host.set_settings(shown);
    host.deliver(&mut plugin).unwrap();
    let _ = host.take_done();
    let families = menu_of(&mut host, &mut plugin, "family");
    assert_eq!(labels(&families), ["Menlo", "Monaco", "SF Mono"]);
    let _ = host.take_done();
    // Items gone through, none shown, the last once it rests.
    highlight(&mut host, &mut plugin, "family", Some(0));
    host.advance(std::time::Duration::from_millis(100));
    host.deliver(&mut plugin).unwrap();
    highlight(&mut host, &mut plugin, "family", Some(1));
    host.advance(std::time::Duration::from_millis(149));
    host.deliver(&mut plugin).unwrap();
    assert!(previews(&mut host).is_empty(), "none while the items pass");
    host.advance(std::time::Duration::from_millis(1));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        previews(&mut host),
        [Request::PreviewFont(Some("Monaco".to_owned()))]
    );
    // Closed of no choice: the font in force back, nothing written.
    highlight(&mut host, &mut plugin, "family", None);
    host.deliver(&mut plugin).unwrap();
    assert_eq!(previews(&mut host), [Request::PreviewFont(None)]);
    // A face's style, of the regular face; a menu of no preview, none.
    menu_of(&mut host, &mut plugin, "style");
    let _ = host.take_done();
    highlight(&mut host, &mut plugin, "style", Some(2));
    host.advance(std::time::Duration::from_millis(150));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        previews(&mut host),
        [Request::PreviewFontStyle {
            face: FontFace::Regular,
            style: "Bold".to_owned(),
        }]
    );
    // An item chosen before it rests shows no preview after the choice.
    highlight(&mut host, &mut plugin, "style", Some(1));
    pick(&mut host, &mut plugin, "style", 2);
    host.advance(std::time::Duration::from_millis(150));
    host.deliver(&mut plugin).unwrap();
    assert!(
        previews(&mut host).is_empty(),
        "no preview after the choice"
    );
    highlight(&mut host, &mut plugin, "style", None);
    host.deliver(&mut plugin).unwrap();
    let done = host.take_done();
    assert!(done.contains(&Request::PreviewFont(None)), "{done:?}");
    menu_of(&mut host, &mut plugin, "non-ascii-family");
    let _ = host.take_done();
    highlight(&mut host, &mut plugin, "non-ascii-family", Some(1));
    host.advance(std::time::Duration::from_millis(150));
    host.deliver(&mut plugin).unwrap();
    assert!(previews(&mut host).is_empty());
}

/// The themes of the tests' themes' page: two light ones and four dark
/// ones, the appearance in force dark: Lokyr's built-in ones, two held,
/// and two of the user's folder, Paper of Lokyr's format and Night of
/// iTerm2's.
fn many_themes() -> lokyr_plugin_sdk::host::Themes {
    use lokyr_plugin_sdk::host::{ThemeFormat, ThemeInfo, ThemeOrigin};
    let theme = |name: &str, variant, origin, format| ThemeInfo {
        name: name.to_owned(),
        variant,
        origin,
        format,
        lacks: None,
    };
    let lokyr = ThemeFormat::Lokyr;
    lokyr_plugin_sdk::host::Themes {
        appearance: ThemeVariant::Dark,
        current: "Lokyr Dark".to_owned(),
        themes: vec![
            theme(
                "Lokyr Light",
                ThemeVariant::Light,
                ThemeOrigin::BuiltIn,
                lokyr,
            ),
            theme("Paper", ThemeVariant::Light, ThemeOrigin::Folder, lokyr),
            theme(
                "Lokyr Dark",
                ThemeVariant::Dark,
                ThemeOrigin::BuiltIn,
                lokyr,
            ),
            theme("Dracula", ThemeVariant::Dark, ThemeOrigin::Held, lokyr),
            theme("Nord", ThemeVariant::Dark, ThemeOrigin::Held, lokyr),
            theme(
                "Night",
                ThemeVariant::Dark,
                ThemeOrigin::Folder,
                ThemeFormat::Itermcolors,
            ),
        ],
        loading: false,
    }
}

#[test]
fn the_themes_page_shows_the_themes_of_an_appearance_of_its_sidebar_the_one_in_force_first() {
    let (mut host, mut plugin) = host();
    host.set_themes(many_themes());
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).expect("the page");
    // The sidebar of the appearances, the dark one first, as in force,
    // selected, a line, and the Editor.
    let sidebar = find_node(&tree, "themes-sidebar").expect("the sidebar");
    let rows: Vec<String> = sidebar
        .children
        .iter()
        .filter_map(|row| row.key.as_ref().map(|key| key.0.clone()))
        .collect();
    assert_eq!(
        rows,
        [
            "themes-side:dark",
            "themes-side:light",
            "themes-side:editor"
        ]
    );
    assert!(matches!(
        sidebar.children[2].children[0].kind,
        Kind::Separator
    ));
    let selected = |tree: &Node, key: &str| {
        find_node(tree, key).unwrap().style.background == Some(Token::from("list.selection.bg"))
    };
    assert!(selected(&tree, "themes-side:dark") && !selected(&tree, "themes-side:light"));
    // The dark themes alone, each a card, in a row that wraps of the
    // cards' least width: as many to a row as the page's width takes.
    assert_eq!(text_of(&tree, "title").as_deref(), Some("themes-dark"));
    let dark = find_node(&tree, "themes-cards:dark").unwrap();
    assert_eq!(dark.layout.direction, Direction::Row);
    assert_eq!(dark.layout.wrap, Some(CARD_LEAST));
    let keys: Vec<String> = dark
        .children
        .iter()
        .filter_map(|card| card.key.as_ref())
        .filter_map(|key| key.0.strip_prefix("theme:dark:"))
        .map(str::to_owned)
        .collect();
    assert_eq!(keys, cards_of(&tree, "dark"));
    assert!(keys.len() > 3, "{keys:?}");
    // Each card of the cell's whole width, which its own layout leaves.
    assert!(
        dark.children
            .iter()
            .all(|card| { card.layout.width == Length::Auto && card.layout.grow == 0.0 })
    );
    assert!(find_node(&tree, "theme:light:Paper").is_none());
    // Each card of a preview of its theme and of its name; the one that
    // `[theme]` names of the accent's border.
    let card = find_node(&tree, "theme:dark:Dracula").expect("Dracula's card");
    assert!(matches!(&card.children[0].kind, Kind::ThemePreview(name) if name == "Dracula"));
    let border = |tree: &Node, key: &str| {
        find_node(tree, key)
            .and_then(|node| node.style.border.as_ref())
            .map(|border| border.color.0.clone())
    };
    assert_eq!(
        border(&tree, "theme:dark:Lokyr Dark").as_deref(),
        Some("accent")
    );
    assert_eq!(
        border(&tree, "theme:dark:Dracula").as_deref(),
        Some("separator")
    );
    // The light ones, of the sidebar's second row.
    host.ui_event(
        &mut plugin,
        &UiEvent {
            view: themes_page(),
            key: "themes-side:light".into(),
            kind: UiEventKind::Click,
        },
    )
    .unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(text_of(&tree, "title").as_deref(), Some("themes-light"));
    assert!(selected(&tree, "themes-side:light") && !selected(&tree, "themes-side:dark"));
    assert!(find_node(&tree, "theme:dark:Dracula").is_none());
    assert_eq!(
        border(&tree, "theme:light:Lokyr Light").as_deref(),
        Some("accent")
    );
}

#[test]
fn a_theme_that_lacks_another_says_so_on_its_card_in_place_of_its_preview() {
    let (mut host, mut plugin) = host();
    let mut themes = many_themes();
    let night = themes
        .themes
        .iter_mut()
        .find(|theme| theme.name == "Night")
        .unwrap();
    night.lacks = Some("Harbor".to_owned());
    host.set_themes(themes);
    host.set_message(
        "themes-lacks",
        &[("name", Data::Text("Harbor".to_owned()))],
        Some("It extends Harbor"),
    );
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    let card = find_node(&tree, "theme:dark:Night").expect("Night's card");
    let shown = snapshot(card);
    assert!(shown.contains("It extends Harbor"), "{shown}");
    assert!(!shown.contains("theme-preview"), "{shown}");
    assert_eq!(card.label.as_deref(), Some("Night"));
    // The others of their previews.
    let other = find_node(&tree, "theme:dark:Dracula").unwrap();
    assert!(matches!(&other.children[0].kind, Kind::ThemePreview(name) if name == "Dracula"));
}

#[test]
fn the_themes_page_shows_a_progress_while_their_list_is_read() {
    let (mut host, mut plugin) = host();
    let mut reading = many_themes();
    reading.loading = true;
    host.set_themes(reading);
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert!(
        find_node(&tree, "themes-loading").is_some(),
        "{}",
        snapshot(&tree)
    );
    assert!(find_node(&tree, "themes-cards:dark").is_none());
    // The list read: the plugin hears it and shows the cards.
    let _ = host.take_done();
    host.set_themes(many_themes());
    host.deliver(&mut plugin).unwrap();
    assert!(host.take_done().iter().any(|request| matches!(
        request,
        Request::RequestRender(view) if *view == themes_page()
    )));
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert!(find_node(&tree, "themes-loading").is_none());
    assert!(find_node(&tree, "theme:dark:Dracula").is_some());
}

#[test]
fn a_theme_s_card_s_context_menu_uses_it_copies_or_renames_it_and_import_imports() {
    use lokyr_plugin_sdk::command::Command;
    // The app's commands, which the plugin's manifest says it runs.
    let import_themes = Command {
        name: IMPORT_THEMES.to_owned(),
        title: "Import Themes…".to_owned(),
        category: Category::View,
        capabilities: Vec::new(),
        params: Vec::new(),
        when: None,
    };
    let open_themes = Command {
        name: OPEN_THEMES.to_owned(),
        title: "Open Themes Folder".to_owned(),
        category: Category::View,
        capabilities: Vec::new(),
        params: Vec::new(),
        when: None,
    };
    let mut host = FakeHost::new(NAME)
        .with_manifest(crate::MANIFEST)
        .with_commands(vec![import_themes, open_themes]);
    host.pane(PaneId(1));
    host.set_settings(settings());
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    host.set_themes(many_themes());
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    host.render(&mut plugin, &themes_page());
    let _ = host.take_done();
    let menu = ViewId::Panel(PanelId::from(THEME_MENU));
    let event = |view: &ViewId, key: &str, kind: UiEventKind| UiEvent {
        view: view.clone(),
        key: key.into(),
        kind,
    };
    let opened = |host: &mut FakeHost, plugin: &mut SettingsPage, card: &str| {
        host.ui_event(
            plugin,
            &event(&themes_page(), card, UiEventKind::ContextMenu),
        )
        .unwrap();
        // A menu at the pointer, of its two items.
        let options = host.panels().get(&PanelId::from(THEME_MENU)).cloned();
        assert_eq!(
            options.map(|options| (options.role, options.anchor)),
            Some((
                PanelRole::Menu,
                Anchor::ViewPointer {
                    view: themes_page(),
                }
            ))
        );
        let tree = host
            .render(plugin, &ViewId::Panel(PanelId::from(THEME_MENU)))
            .unwrap();
        assert!(find_node(&tree, THEME_USE).is_some());
        assert!(find_node(&tree, THEME_DUPLICATE).is_some());
        // Edit and Rename…, dimmed of a theme that the app holds or builds
        // in.
        let dimmed = [THEME_EDIT, THEME_RENAME].map(|key| {
            match find_node(&tree, key).map(|node| &node.kind) {
                Some(Kind::Button(button)) => button.disabled,
                other => panic!("{other:?}"),
            }
        });
        assert_eq!(dimmed[0], dimmed[1]);
        dimmed[0]
    };
    // Duplicate…: a copy of the card's theme, held, whose Edit is dimmed,
    // its name asked by the app, of no editor opened.
    assert!(opened(&mut host, &mut plugin, "theme:dark:Nord"));
    host.ui_event(
        &mut plugin,
        &event(&menu, THEME_DUPLICATE, UiEventKind::Click),
    )
    .unwrap();
    let done = host.take_done();
    assert!(
        done.contains(&Request::CopyTheme("Nord".to_owned())),
        "{done:?}"
    );
    assert!(host.panels().get(&PanelId::from(THEME_MENU)).is_none());
    // Rename… of a theme of the folder, of either format: its new name
    // asked by the app.
    for (card, name) in [
        ("theme:light:Paper", "Paper"),
        ("theme:dark:Night", "Night"),
    ] {
        assert!(!opened(&mut host, &mut plugin, card));
        host.ui_event(&mut plugin, &event(&menu, THEME_RENAME, UiEventKind::Click))
            .unwrap();
        let done = host.take_done();
        assert!(
            done.contains(&Request::RenameTheme(name.to_owned())),
            "{done:?}"
        );
        assert!(host.panels().get(&PanelId::from(THEME_MENU)).is_none());
    }
    // Use: named for its appearance, as a click does.
    assert!(opened(&mut host, &mut plugin, "theme:dark:Dracula"));
    host.ui_event(&mut plugin, &event(&menu, THEME_USE, UiEventKind::Click))
        .unwrap();
    assert!(host.take_done().iter().any(|request| *request
        == Request::SetTheme {
            variant: ThemeVariant::Dark,
            name: "Dracula".to_owned(),
        }));
    // Edit of a theme of the folder, of either format: the Editor shows,
    // its previews of the theme, which the app does not take; the
    // appearance's cards again of the sidebar.
    let previews = |done: &[Request]| {
        done.iter()
            .any(|request| matches!(request, Request::PreviewTheme(_)))
    };
    for (card, name) in [
        ("theme:light:Paper", "Paper"),
        ("theme:dark:Night", "Night"),
    ] {
        assert!(!opened(&mut host, &mut plugin, card));
        host.ui_event(&mut plugin, &event(&menu, THEME_EDIT, UiEventKind::Click))
            .unwrap();
        assert!(!previews(&host.take_done()));
        let tree = host.render(&mut plugin, &themes_page()).unwrap();
        assert!(find_node(&tree, "editor-page").is_some());
        assert_eq!(themed(&tree).as_deref(), Some(name));
        host.ui_event(
            &mut plugin,
            &event(&themes_page(), "themes-side:dark", UiEventKind::Click),
        )
        .unwrap();
        assert!(!previews(&host.take_done()));
    }
    // Import… at the title's row: the app's themes imported.
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert!(find_node(&tree, THEMES_IMPORT).is_some());
    host.ui_event(
        &mut plugin,
        &event(&themes_page(), THEMES_IMPORT, UiEventKind::Click),
    )
    .unwrap();
    assert!(host.take_done().iter().any(|request| *request
        == Request::RunCommand {
            name: IMPORT_THEMES.to_owned(),
            args: Args::new(),
        }));
    // New…: a new theme of Lokyr's own values of the appearance shown,
    // the dark one, then the light one of the sidebar's, its name asked by
    // the app.
    assert!(find_node(&tree, THEMES_NEW).is_some());
    host.ui_event(
        &mut plugin,
        &event(&themes_page(), THEMES_NEW, UiEventKind::Click),
    )
    .unwrap();
    assert!(
        host.take_done()
            .contains(&Request::NewTheme(ThemeVariant::Dark))
    );
    // Made: shown in the Editor, of no editor opened.
    let id = plugin.creating.expect("a question");
    host.post(Event::Answered {
        id,
        text: Some("Paper".to_owned()),
    });
    host.deliver(&mut plugin).unwrap();
    assert!(!previews(&host.take_done()));
    let shown = host.render(&mut plugin, &themes_page()).unwrap();
    assert!(find_node(&shown, "editor-page").is_some());
    assert_eq!(themed(&shown).as_deref(), Some("Paper"));
    host.ui_event(
        &mut plugin,
        &event(&themes_page(), "themes-side:light", UiEventKind::Click),
    )
    .unwrap();
    host.render(&mut plugin, &themes_page()).unwrap();
    host.ui_event(
        &mut plugin,
        &event(&themes_page(), THEMES_NEW, UiEventKind::Click),
    )
    .unwrap();
    assert!(
        host.take_done()
            .contains(&Request::NewTheme(ThemeVariant::Light))
    );
    // Show in Finder beside it: the themes' folder.
    assert!(find_node(&tree, THEMES_FOLDER).is_some());
    host.ui_event(
        &mut plugin,
        &event(&themes_page(), THEMES_FOLDER, UiEventKind::Click),
    )
    .unwrap();
    assert!(host.take_done().iter().any(|request| *request
        == Request::RunCommand {
            name: OPEN_THEMES.to_owned(),
            args: Args::new(),
        }));
}

#[test]
fn a_theme_s_card_names_it_in_the_config_for_its_appearance() {
    let (mut host, mut plugin) = host();
    host.set_themes(many_themes());
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    host.render(&mut plugin, &themes_page());
    let _ = host.take_done();
    let click = |key: &str| UiEvent {
        view: themes_page(),
        key: key.into(),
        kind: UiEventKind::Click,
    };
    let named = |host: &mut FakeHost| -> Vec<Request> {
        host.take_done()
            .into_iter()
            .filter(|request| matches!(request, Request::SetTheme { .. }))
            .collect()
    };
    let set = |variant, name: &str| Request::SetTheme {
        variant,
        name: name.to_owned(),
    };
    // Of the appearance in force, the dark one: named at once.
    host.ui_event(&mut plugin, &click("theme:dark:Nord"))
        .unwrap();
    assert_eq!(named(&mut host), [set(ThemeVariant::Dark, "Nord")]);
    // Of the other: a question of it alone, the default, both, or none.
    let answer = |host: &mut FakeHost, plugin: &mut SettingsPage, button: Option<u32>| {
        host.ui_event(plugin, &click("theme:light:Paper")).unwrap();
        let done = host.take_done();
        let asked = done.iter().find_map(|request| match request {
            Request::AskChoice {
                window: None,
                message,
                buttons,
                ..
            } => Some((message.clone(), buttons.clone())),
            _ => None,
        });
        let (message, buttons) = asked.expect("a question");
        assert_eq!(message, "theme-both-message");
        assert_eq!(
            buttons,
            ["theme-light-only", "theme-both", "theme-both-cancel"]
        );
        let id = plugin.using.as_ref().expect("asked").0;
        host.post(Event::Chosen { id, button });
        host.deliver(plugin).unwrap();
        named(host)
    };
    assert_eq!(
        answer(&mut host, &mut plugin, Some(0)),
        [set(ThemeVariant::Light, "Paper")]
    );
    assert_eq!(
        answer(&mut host, &mut plugin, Some(1)),
        [
            set(ThemeVariant::Light, "Paper"),
            set(ThemeVariant::Dark, "Paper")
        ]
    );
    for button in [Some(2), None] {
        assert!(answer(&mut host, &mut plugin, button).is_empty());
    }
    // Its menu's Use asks as its click does.
    host.ui_event(
        &mut plugin,
        &UiEvent {
            view: themes_page(),
            key: "theme:light:Paper".into(),
            kind: UiEventKind::ContextMenu,
        },
    )
    .unwrap();
    host.render(&mut plugin, &ViewId::Panel(PanelId::from(THEME_MENU)))
        .unwrap();
    host.ui_event(
        &mut plugin,
        &UiEvent {
            view: ViewId::Panel(PanelId::from(THEME_MENU)),
            key: THEME_USE.into(),
            kind: UiEventKind::Click,
        },
    )
    .unwrap();
    assert!(
        host.take_done()
            .iter()
            .any(|request| matches!(request, Request::AskChoice { .. }))
    );
}

/// The hints' patterns of `entries`, as a map's value: each of its name,
/// its pattern and its URL, if it has one.
fn patterns(entries: &[(&str, &str, Option<&str>)]) -> Data {
    Data::Map(
        entries
            .iter()
            .map(|(name, pattern, url)| {
                let mut fields =
                    BTreeMap::from([("pattern".to_owned(), Data::Text((*pattern).to_owned()))]);
                if let Some(url) = url {
                    fields.insert("url".to_owned(), Data::Text((*url).to_owned()));
                }
                ((*name).to_owned(), Data::Map(fields))
            })
            .collect(),
    )
}

/// A host of the settings of [`settings`] and of the links' section, of
/// its hints' patterns `hints`, the plugin activated, the links' section
/// shown.
fn host_of_hints(hints: Option<Data>) -> (FakeHost, SettingsPage) {
    let mut settings = settings();
    let text = |least: Option<u64>, most: u64| SettingKind::Text {
        min_length: least,
        max_length: Some(most),
        examples: Vec::new(),
    };
    settings.sections.push(SettingsSection {
        name: "links".to_owned(),
        plugin: Some("lokyr/links".to_owned()),
        replaced_by: None,
        enabled: None,
        description: "The hints".to_owned(),
        keys: vec![key(
            "hints",
            hints,
            Some(Data::Map(BTreeMap::new())),
            SettingKind::Map {
                fields: vec![
                    SettingField {
                        name: "pattern".to_owned(),
                        description: "The regular expression".to_owned(),
                        kind: text(Some(1), 256),
                        required: true,
                        default: None,
                    },
                    SettingField {
                        name: "url".to_owned(),
                        description: "The URL that a match opens".to_owned(),
                        kind: text(None, 1024),
                        required: false,
                        default: None,
                    },
                ],
            },
        )],
    });
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "links");
    let _ = written(&mut host);
    (host, plugin)
}

/// A write of the links' hints, of `value`.
fn hints_written(value: Option<Data>) -> Write {
    (
        "links".to_owned(),
        Some("lokyr/links".to_owned()),
        "hints".to_owned(),
        value,
    )
}

#[test]
fn a_map_s_entries_are_changed_renamed_taken_away_and_added() {
    const JIRA: &str = "https://jira.example.com/browse/$0";
    let (mut host, mut plugin) =
        host_of_hints(Some(patterns(&[("jira", r"TVUI-\d+", Some(JIRA))])));
    let at = |parts: &[&str]| parts.join("\u{1f}");
    let tree = rendered(&mut host, &mut plugin);
    // Each entry: its name's field, a field of each of its fields, and its
    // Remove; then the new entry's fields and Add; no Reset of them all.
    assert_eq!(
        held(&tree, &format!("entry-name:{}", at(&["hints", "jira"]))),
        Some((Some("jira".to_owned()), "setting-entry-name".to_owned()))
    );
    assert_eq!(
        held(
            &tree,
            &format!("entry-field:{}", at(&["hints", "jira", "pattern"]))
        ),
        Some((
            Some(r"TVUI-\d+".to_owned()),
            "setting-entry-field-required".to_owned()
        ))
    );
    assert_eq!(
        held(
            &tree,
            &format!("entry-field:{}", at(&["hints", "jira", "url"]))
        ),
        Some((
            Some(JIRA.to_owned()),
            "setting-entry-field-optional".to_owned()
        ))
    );
    assert!(matches!(
        &find_node(&tree, &format!("entry-remove:{}", at(&["hints", "jira"]))).unwrap().kind,
        Kind::Button(button) if button.link
    ));
    assert_eq!(
        held(&tree, &format!("new-entry:{}", at(&["hints", ""]))),
        Some((Some(String::new()), "setting-entry-new".to_owned()))
    );
    assert!(held(&tree, &format!("new-entry:{}", at(&["hints", "url"]))).is_some());
    assert!(labelled(&tree, "add-entry:hints").is_some());
    assert_eq!(reset_of(&tree, "hints"), None);
    // A field written as Return is pressed; an optional one emptied goes.
    let url = format!("entry-field:{}", at(&["hints", "jira", "url"]));
    host.ui_event(&mut plugin, &submit(&url, "https://jira.example.com/b/$0"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [hints_written(Some(patterns(&[(
            "jira",
            r"TVUI-\d+",
            Some("https://jira.example.com/b/$0")
        )])))]
    );
    host.deliver(&mut plugin).unwrap();
    host.ui_event(&mut plugin, &submit(&url, " ")).unwrap();
    assert_eq!(
        written(&mut host),
        [hints_written(Some(patterns(&[(
            "jira",
            r"TVUI-\d+",
            None
        )])))]
    );
    host.deliver(&mut plugin).unwrap();
    // As typing pauses, too.
    host.ui_event(
        &mut plugin,
        &on(
            &url,
            UiEventKind::InputChanged {
                text: JIRA.to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    host.advance(std::time::Duration::from_secs(1));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        written(&mut host),
        [hints_written(Some(patterns(&[(
            "jira",
            r"TVUI-\d+",
            Some(JIRA)
        )])))]
    );
    host.deliver(&mut plugin).unwrap();
    // A required field emptied is refused, under the map, nothing written.
    let pattern = format!("entry-field:{}", at(&["hints", "jira", "pattern"]));
    host.ui_event(&mut plugin, &submit(&pattern, "")).unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:hints").as_deref(),
        Some("setting-entry-required")
    );
    // Renamed as Return is pressed, never as typing pauses.
    let name = format!("entry-name:{}", at(&["hints", "jira"]));
    host.ui_event(
        &mut plugin,
        &on(
            &name,
            UiEventKind::InputChanged {
                text: "tick".to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    // A pause of another field's typing writes that field alone.
    host.ui_event(
        &mut plugin,
        &on(
            &pattern,
            UiEventKind::InputChanged {
                text: r"TVUI-\d+".to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    host.advance(std::time::Duration::from_secs(1));
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    host.ui_event(&mut plugin, &submit(&name, "tickets"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [hints_written(Some(patterns(&[(
            "tickets",
            r"TVUI-\d+",
            Some(JIRA)
        )])))]
    );
    host.deliver(&mut plugin).unwrap();
    // Added, of its name and its required field, its fields emptied; of no
    // name, of a name taken or of no pattern, refused.
    let new = |field: &str| format!("new-entry:{}", at(&["hints", field]));
    let typed = |text: &str| UiEventKind::InputChanged {
        text: text.to_owned(),
        revision: 1,
    };
    host.ui_event(&mut plugin, &on("add-entry:hints", UiEventKind::Click))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:hints").as_deref(),
        Some("setting-entry-unnamed")
    );
    host.ui_event(&mut plugin, &on(&new(""), typed("tickets")))
        .unwrap();
    host.ui_event(&mut plugin, &on("add-entry:hints", UiEventKind::Click))
        .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:hints").as_deref(),
        Some("setting-entry-taken")
    );
    host.ui_event(&mut plugin, &on(&new(""), typed("uuids")))
        .unwrap();
    host.ui_event(&mut plugin, &on("add-entry:hints", UiEventKind::Click))
        .unwrap();
    assert!(written(&mut host).is_empty());
    host.ui_event(&mut plugin, &submit(&new("pattern"), "[0-9a-f]{8}"))
        .unwrap();
    let done = host.take_done();
    assert!(done.contains(&Request::SetSetting {
        section: "links".to_owned(),
        plugin: Some("lokyr/links".to_owned()),
        key: "hints".to_owned(),
        value: Some(patterns(&[
            ("tickets", r"TVUI-\d+", Some(JIRA)),
            ("uuids", "[0-9a-f]{8}", None),
        ])),
    }));
    for field in ["", "pattern", "url"] {
        assert!(
            done.iter().any(|request| matches!(
                request,
                Request::SetText { key, text, .. } if key.0 == new(field) && text.is_empty()
            )),
            "{field}"
        );
    }
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "refused:hints"), None);
    // Renamed as another entry is named: refused.
    host.ui_event(
        &mut plugin,
        &submit(
            &format!("entry-name:{}", at(&["hints", "tickets"])),
            "uuids",
        ),
    )
    .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "refused:hints").as_deref(),
        Some("setting-entry-taken")
    );
    // Taken away, one at a time; the last, the key back to its default.
    host.ui_event(
        &mut plugin,
        &on(
            &format!("entry-remove:{}", at(&["hints", "tickets"])),
            UiEventKind::Click,
        ),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [hints_written(Some(patterns(&[(
            "uuids",
            "[0-9a-f]{8}",
            None
        )])))]
    );
    host.deliver(&mut plugin).unwrap();
    host.ui_event(
        &mut plugin,
        &on(
            &format!("entry-remove:{}", at(&["hints", "uuids"])),
            UiEventKind::Click,
        ),
    )
    .unwrap();
    assert_eq!(written(&mut host), [hints_written(None)]);
}

#[test]
fn a_plugin_s_section_of_an_app_s_name_shows_in_it_each_key_written_to_its_own() {
    let mut settings = settings();
    let text = SettingKind::Text {
        min_length: Some(1),
        max_length: Some(256),
        examples: Vec::new(),
    };
    let app_links = SettingsSection {
        name: "links".to_owned(),
        plugin: None,
        replaced_by: None,
        enabled: None,
        description: "What a link does".to_owned(),
        keys: vec![key("editor", None, None, text.clone())],
    };
    settings.sections.insert(3, app_links);
    settings.sections.push(SettingsSection {
        name: "links".to_owned(),
        plugin: Some("lokyr/links".to_owned()),
        replaced_by: None,
        enabled: None,
        description: "The hints".to_owned(),
        keys: vec![key("alphabet", None, None, text.clone())],
    });
    // A plugin's section of a key that the app's of its name has stays a
    // part of its own, as does another's than Lokyr's of the app's name.
    settings.sections.push(SettingsSection {
        name: "window".to_owned(),
        plugin: Some("lokyr/window".to_owned()),
        replaced_by: None,
        enabled: None,
        description: String::new(),
        keys: vec![key("programs", None, None, text.clone())],
    });
    settings.sections.push(SettingsSection {
        name: "font".to_owned(),
        plugin: Some("acme/font".to_owned()),
        replaced_by: None,
        enabled: None,
        description: String::new(),
        keys: vec![key("ligatures", None, None, text)],
    });
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        rows_of(&tree),
        [
            "# sidebar-lokyr",
            "font",
            "links",
            "theme",
            "window",
            "# sidebar-built-in",
            "tabs",
            "window",
            "# sidebar-third-party",
            "font",
        ]
    );
    choose(&mut host, &mut plugin, "links");
    let _ = written(&mut host);
    let tree = rendered(&mut host, &mut plugin);
    // Its own keys, then the plugin's under its title, its plugin's name
    // and what it holds.
    assert!(held(&tree, "field:editor").is_some());
    assert_eq!(
        text_of(&tree, "joined-title:links").as_deref(),
        Some("links")
    );
    assert_eq!(
        text_of(&tree, "joined-description:links").as_deref(),
        Some("The hints")
    );
    assert!(find_node(&tree, "keys:links").is_some());
    assert!(held(&tree, "field:alphabet").is_some());
    host.ui_event(&mut plugin, &submit("field:alphabet", "asdf"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [(
            "links".to_owned(),
            Some("lokyr/links".to_owned()),
            "alphabet".to_owned(),
            Some(Data::Text("asdf".to_owned()))
        )]
    );
    host.deliver(&mut plugin).unwrap();
    host.ui_event(&mut plugin, &submit("field:editor", "zed"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [app_key(
            "links",
            "editor",
            Some(Data::Text("zed".to_owned()))
        )]
    );
    host.deliver(&mut plugin).unwrap();
    // The search finds the plugin's key in the part, of no empty group of
    // the app's keys; the part's title finds the plugin's keys too.
    host.ui_event(&mut plugin, &search("alphabet")).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(sidebar_of(&tree), ["links"]);
    assert!(held(&tree, "field:alphabet").is_some());
    assert!(held(&tree, "field:editor").is_none());
    assert!(find_node(&tree, "keys").is_none());
    host.ui_event(&mut plugin, &search("links")).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert!(held(&tree, "field:editor").is_some());
    assert!(held(&tree, "field:alphabet").is_some());
}

#[test]
fn a_map_s_editor_writes_what_its_fields_show() {
    const JIRA: &str = "https://jira.example.com/browse/$0";
    let (mut host, mut plugin) = host_of_hints(Some(patterns(&[
        ("jira", r"TVUI-\d+", Some(JIRA)),
        ("uuids", "[0-9a-f]{8}", None),
    ])));
    let at = |parts: &[&str]| parts.join("\u{1f}");
    let typed = |text: &str| UiEventKind::InputChanged {
        text: text.to_owned(),
        revision: 1,
    };
    let new = |field: &str| format!("new-entry:{}", at(&["hints", field]));
    // The new entry's texts held by its fields; the page shown anew empties
    // them, so that Add writes nothing that they do not show.
    host.ui_event(
        &mut plugin,
        &on(&new("url"), typed("https://stale.example/$0")),
    )
    .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, &new("url"))
            .and_then(|(text, _)| text)
            .as_deref(),
        Some("https://stale.example/$0")
    );
    host.hide_page();
    host.deliver(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "links");
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, &new("url"))
            .and_then(|(text, _)| text)
            .as_deref(),
        Some("")
    );
    host.ui_event(&mut plugin, &on(&new(""), typed("fresh")))
        .unwrap();
    host.ui_event(&mut plugin, &submit(&new("pattern"), "F"))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [hints_written(Some(patterns(&[
            ("fresh", "F", None),
            ("jira", r"TVUI-\d+", Some(JIRA)),
            ("uuids", "[0-9a-f]{8}", None),
        ])))]
    );
    host.deliver(&mut plugin).unwrap();
    // A pause after a space writes nothing, the space kept for the next
    // character; the whole value is written at the next pause.
    let pattern = format!("entry-field:{}", at(&["hints", "uuids", "pattern"]));
    host.ui_event(&mut plugin, &on(&pattern, typed("foo ")))
        .unwrap();
    host.advance(std::time::Duration::from_secs(1));
    host.deliver(&mut plugin).unwrap();
    assert!(written(&mut host).is_empty());
    host.ui_event(&mut plugin, &on(&pattern, typed("foo bar")))
        .unwrap();
    host.advance(std::time::Duration::from_secs(1));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(
        written(&mut host),
        [hints_written(Some(patterns(&[
            ("fresh", "F", None),
            ("jira", r"TVUI-\d+", Some(JIRA)),
            ("uuids", "foo bar", None),
        ])))]
    );
    host.deliver(&mut plugin).unwrap();
    // A refused rename's text goes with its reason as the map is written.
    let name = format!("entry-name:{}", at(&["hints", "jira"]));
    host.ui_event(&mut plugin, &submit(&name, "uuids")).unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        held(&tree, &name).and_then(|(text, _)| text).as_deref(),
        Some("uuids")
    );
    host.ui_event(
        &mut plugin,
        &submit(
            &format!("entry-field:{}", at(&["hints", "jira", "url"])),
            "https://jira.example.com/b/$0",
        ),
    )
    .unwrap();
    assert_eq!(written(&mut host).len(), 1);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "refused:hints"), None);
    assert_eq!(
        held(&tree, &name).and_then(|(text, _)| text).as_deref(),
        Some("jira")
    );
}

#[test]
fn a_replaced_plugin_s_section_tells_the_plugin_that_replaces_it() {
    let mut settings = settings();
    let text = SettingKind::Text {
        min_length: Some(1),
        max_length: Some(256),
        examples: Vec::new(),
    };
    for (name, replaced_by) in [
        ("command-header", Some("lokyr/blocks".to_owned())),
        ("blocks", None),
    ] {
        settings.sections.push(SettingsSection {
            name: name.to_owned(),
            plugin: Some(format!("lokyr/{name}")),
            replaced_by,
            enabled: Some(true),
            description: String::new(),
            keys: vec![key("border", None, None, text.clone())],
        });
    }
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let told = "lokyr/blocks replaces this plugin while it runs";
    host.set_message(
        "settings-replaced",
        &[("plugin", Data::Text("lokyr/blocks".to_owned()))],
        Some(told),
    );
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        sidebar_of(&tree),
        [
            "font",
            "theme",
            "window",
            "blocks",
            "command-header",
            "tabs"
        ]
    );
    // The replaced one's part, of a callout over its keys, which it keeps.
    choose(&mut host, &mut plugin, "command-header");
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(text_of(&tree, "replaced").as_deref(), Some(told));
    assert!(held(&tree, "field:border").is_some());
    // Its replacer's, of none.
    choose(&mut host, &mut plugin, "blocks");
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "replaced").is_none());
    assert!(held(&tree, "field:border").is_some());
}

#[test]
fn a_plugin_s_switch_turns_it_on_and_its_keys_dim_while_it_is_off() {
    let mut settings = settings();
    let text = SettingKind::Text {
        min_length: Some(1),
        max_length: Some(256),
        examples: Vec::new(),
    };
    settings.sections.push(SettingsSection {
        name: "blocks".to_owned(),
        plugin: Some("lokyr/blocks".to_owned()),
        replaced_by: None,
        enabled: Some(false),
        description: String::new(),
        keys: vec![
            key("border", None, None, text.clone()),
            key("dividers", None, None, SettingKind::Boolean),
        ],
    });
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "blocks");
    let tree = rendered(&mut host, &mut plugin);
    // Off: its switch off, its keys' controls disabled, their texts dimmed.
    assert_eq!(
        switched(&tree, "plugin-on:blocks").map(|(on, _)| on),
        Some(false)
    );
    let disabled = |tree: &Node, key: &str| find_node(tree, key).map(|node| node.kind.disabled());
    assert_eq!(disabled(&tree, "field:border"), Some(true));
    assert_eq!(disabled(&tree, "set:dividers"), Some(true));
    // At its default, of no Reset.
    assert_eq!(disabled(&tree, "reset:border"), None);
    let row = find_node(&tree, "key:border").unwrap();
    let name = row
        .children
        .first()
        .and_then(|about| about.children.first())
        .and_then(|title| title.children.first())
        .unwrap();
    assert_eq!(name.style.color, Some(Token::from("text.disabled")));
    // A name a little larger than the interface's text, of no weight.
    assert_eq!(
        (name.style.text_size, name.style.font_weight),
        (Some(TextSize::Title), None)
    );
    // On: its key `enabled`, which the host turns, then its keys enabled.
    host.ui_event(
        &mut plugin,
        &on("plugin-on:blocks", UiEventKind::Toggle { on: true }),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [(
            "blocks".to_owned(),
            Some("lokyr/blocks".to_owned()),
            "enabled".to_owned(),
            Some(Data::Boolean(true))
        )]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        switched(&tree, "plugin-on:blocks").map(|(on, _)| on),
        Some(true)
    );
    assert_eq!(disabled(&tree, "field:border"), Some(false));
    assert_eq!(disabled(&tree, "set:dividers"), Some(false));
    // An app's section shows no switch.
    choose(&mut host, &mut plugin, "font");
    let tree = rendered(&mut host, &mut plugin);
    assert!(find_node(&tree, "plugin-on:font").is_none());
}

#[test]
fn a_key_that_applies_of_another_s_value_dims_while_that_one_has_another() {
    let header = |value: &str| {
        let mut settings = settings();
        let pill = Some(AppliesWhen {
            key: "header".to_owned(),
            values: vec![Data::Text("pill".to_owned())],
        });
        settings.sections.push(SettingsSection {
            name: "blocks".to_owned(),
            plugin: Some("lokyr/blocks".to_owned()),
            replaced_by: None,
            enabled: Some(true),
            description: String::new(),
            keys: vec![
                key(
                    "header",
                    Some(Data::Text(value.to_owned())),
                    Some(Data::Text("rows".to_owned())),
                    SettingKind::Choice {
                        choices: vec![Data::Text("rows".to_owned()), Data::Text("pill".to_owned())],
                    },
                ),
                SettingKey {
                    applies_when: pill.clone(),
                    ..key(
                        "max-length",
                        None,
                        Some(Data::Integer(80)),
                        SettingKind::Number {
                            minimum: Some(1.0),
                            maximum: Some(1000.0),
                            step: Some(1.0),
                            integer: true,
                        },
                    )
                },
                key("dividers", None, None, SettingKind::Boolean),
                // Of a condition that names no key of its section.
                SettingKey {
                    applies_when: Some(AppliesWhen {
                        key: "missing".to_owned(),
                        values: vec![Data::Boolean(true)],
                    }),
                    ..key("orphan", None, None, SettingKind::Boolean)
                },
            ],
        });
        settings
    };
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(header("rows"));
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "blocks");
    let tree = rendered(&mut host, &mut plugin);
    let disabled = |tree: &Node, key: &str| find_node(tree, key).map(|node| node.kind.disabled());
    // Of `rows`: its control disabled, its note telling the value that it
    // applies of, in the note's own color; the others alive.
    assert_eq!(disabled(&tree, "field:max-length"), Some(true));
    assert_eq!(disabled(&tree, "set:dividers"), Some(false));
    assert_eq!(
        text_of(&tree, "applies:max-length").as_deref(),
        Some("setting-applies-when")
    );
    let note = find_node(&tree, "applies:max-length").unwrap();
    assert_ne!(note.style.color, Some(Token::from("text.disabled")));
    assert!(find_node(&tree, "applies:dividers").is_none());
    assert_eq!(disabled(&tree, "set:orphan"), Some(false));
    assert!(find_node(&tree, "applies:orphan").is_none());
    // Of `pill`, as the header's value changes: alive, of no note.
    host.set_settings(header("pill"));
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(disabled(&tree, "field:max-length"), Some(false));
    assert!(find_node(&tree, "applies:max-length").is_none());
}

#[test]
fn a_map_s_choices_and_switches_are_pop_up_buttons_and_switches_of_their_defaults() {
    let entry = |action: &str| {
        Data::Map(BTreeMap::from([
            ("pattern".to_owned(), Data::Text("error:".to_owned())),
            ("action".to_owned(), Data::Text(action.to_owned())),
        ]))
    };
    let mut settings = settings();
    let actions = ["highlight", "notify", "mark"].map(|action| Data::Text(action.to_owned()));
    settings.sections.push(SettingsSection {
        name: "triggers".to_owned(),
        plugin: None,
        replaced_by: None,
        enabled: None,
        description: "The triggers".to_owned(),
        keys: vec![key(
            "triggers",
            Some(Data::Map(BTreeMap::from([(
                "errors".to_owned(),
                entry("highlight"),
            )]))),
            None,
            SettingKind::Map {
                fields: vec![
                    SettingField {
                        name: "pattern".to_owned(),
                        description: "The regex".to_owned(),
                        kind: SettingKind::Text {
                            min_length: Some(1),
                            max_length: Some(256),
                            examples: Vec::new(),
                        },
                        required: true,
                        default: None,
                    },
                    SettingField {
                        name: "action".to_owned(),
                        description: "What a match does".to_owned(),
                        kind: SettingKind::Choice {
                            choices: actions.to_vec(),
                        },
                        required: true,
                        default: None,
                    },
                    SettingField {
                        name: "enabled".to_owned(),
                        description: "Whether it matches".to_owned(),
                        kind: SettingKind::Boolean,
                        required: false,
                        default: Some(Data::Boolean(true)),
                    },
                ],
            },
        )],
    });
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    let at = |parts: &[&str]| parts.join("\u{1f}");
    choose(&mut host, &mut plugin, "triggers");
    let _ = written(&mut host);
    let tree = rendered(&mut host, &mut plugin);
    // The entry's choice a pop-up button of its value, its switch of its
    // default, its text a field.
    let action = at(&["triggers", "errors", "action"]);
    let Some(Kind::PopUp(pop_up)) =
        find_node(&tree, &format!("entry-field:{action}")).map(|node| &node.kind)
    else {
        panic!("the action's pop-up button");
    };
    assert_eq!(
        (pop_up.choices.clone(), pop_up.chosen),
        (
            vec![
                "highlight".to_owned(),
                "notify".to_owned(),
                "mark".to_owned()
            ],
            Some(0)
        )
    );
    let enabled = at(&["triggers", "errors", "enabled"]);
    assert_eq!(
        switched(&tree, &format!("entry-field:{enabled}")).map(|(on, _)| on),
        Some(true)
    );
    // A choice and a switch written at once, of the entry's other fields.
    host.ui_event(
        &mut plugin,
        &on(
            &format!("entry-field:{action}"),
            UiEventKind::Select { item: 2 },
        ),
    )
    .unwrap();
    let mut changed = BTreeMap::from([
        ("pattern".to_owned(), Data::Text("error:".to_owned())),
        ("action".to_owned(), Data::Text("mark".to_owned())),
    ]);
    assert_eq!(
        written(&mut host),
        [(
            "triggers".to_owned(),
            None,
            "triggers".to_owned(),
            Some(Data::Map(BTreeMap::from([(
                "errors".to_owned(),
                Data::Map(changed.clone())
            )])))
        )]
    );
    host.ui_event(
        &mut plugin,
        &on(
            &format!("entry-field:{enabled}"),
            UiEventKind::Toggle { on: false },
        ),
    )
    .unwrap();
    changed.insert("enabled".to_owned(), Data::Boolean(false));
    assert_eq!(
        written(&mut host),
        [(
            "triggers".to_owned(),
            None,
            "triggers".to_owned(),
            Some(Data::Map(BTreeMap::from([(
                "errors".to_owned(),
                Data::Map(changed)
            )])))
        )]
    );
    // The new entry's choice and switch kept until Add, of the default
    // where untouched.
    let new = |field: &str| format!("new-entry:{}", at(&["triggers", field]));
    host.ui_event(
        &mut plugin,
        &on(
            &new(""),
            UiEventKind::InputChanged {
                text: "done".to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &on(
            &new("pattern"),
            UiEventKind::InputChanged {
                text: "^Done".to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &on(&new("action"), UiEventKind::Select { item: 1 }),
    )
    .unwrap();
    let tree = rendered(&mut host, &mut plugin);
    let Some(Kind::PopUp(pop_up)) = find_node(&tree, &new("action")).map(|node| &node.kind) else {
        panic!("the new entry's pop-up button");
    };
    assert_eq!(pop_up.chosen, Some(1));
    assert_eq!(
        switched(&tree, &new("enabled")).map(|(on, _)| on),
        Some(true)
    );
    host.ui_event(&mut plugin, &on("add-entry:triggers", UiEventKind::Click))
        .unwrap();
    let writes = written(&mut host);
    let Some((_, _, _, Some(Data::Map(entries)))) = writes.first() else {
        panic!("{writes:?}");
    };
    assert_eq!(
        entries.get("done"),
        Some(&Data::Map(BTreeMap::from([
            ("pattern".to_owned(), Data::Text("^Done".to_owned())),
            ("action".to_owned(), Data::Text("notify".to_owned())),
        ])))
    );
}

#[test]
fn a_value_of_no_control_shows_as_the_config_writes_it() {
    use std::collections::BTreeMap;
    assert_eq!(shown(&Data::Map(BTreeMap::new())), "{}");
    let icons = BTreeMap::from([("cargo".to_owned(), Data::Text("zap".to_owned()))]);
    assert_eq!(shown(&Data::Map(icons)), "{ cargo = \"zap\" }");
    assert_eq!(
        shown(&Data::List(vec![Data::Integer(1), Data::Boolean(true)])),
        "[1, true]"
    );
}

/// The event `kind` of the node of `key` of the Themes page.
fn on_themes(key: &str, kind: UiEventKind) -> UiEvent {
    UiEvent {
        view: themes_page(),
        key: key.into(),
        kind,
    }
}

/// A text typed into the Themes page's filter.
fn themes_filter(text: &str) -> UiEvent {
    on_themes(
        THEMES_FILTER,
        UiEventKind::InputChanged {
            text: text.to_owned(),
            revision: 1,
        },
    )
}

/// The names of the themes whose cards `tree` shows, of `variant`'s, in
/// their order.
fn cards_of(tree: &Node, variant: &str) -> Vec<String> {
    let prefix = format!("{THEME_CARD}{variant}:");
    let mut cards = Vec::new();
    let mut nodes = vec![tree];
    while let Some(node) = nodes.pop() {
        if let Some(name) = node
            .key
            .as_ref()
            .and_then(|key| key.0.strip_prefix(&prefix))
        {
            cards.push(name.to_owned());
        }
        nodes.extend(node.children.iter().rev());
    }
    cards
}

#[test]
fn the_themes_page_s_search_shows_the_cards_of_its_words_whatever_their_case() {
    let (mut host, mut plugin) = host();
    host.set_themes(many_themes());
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).expect("the page");
    // A search field under the description, every card of the appearance
    // in force.
    let field = find_node(&tree, THEMES_FILTER).expect("the search field");
    assert!(matches!(&field.kind, Kind::Field(own) if own.search));
    assert_eq!(
        cards_of(&tree, "dark"),
        ["Lokyr Dark", "Dracula", "Nord", "Night"]
    );
    // A word, of any case, a part of a name, two words: the cards of the
    // names that hold them all, in their row that wraps still.
    for (words, shown) in [
        ("nord", &["Nord"][..]),
        ("N", &["Nord", "Night"][..]),
        ("lokyr DARK", &["Lokyr Dark"][..]),
        ("  dra  ", &["Dracula"][..]),
    ] {
        host.ui_event(&mut plugin, &themes_filter(words)).unwrap();
        let tree = host.render(&mut plugin, &themes_page()).unwrap();
        assert_eq!(cards_of(&tree, "dark"), shown, "{words:?}");
        assert!(find_node(&tree, "themes-no-match").is_none(), "{words:?}");
        let row = find_node(&tree, "themes-cards:dark").unwrap();
        assert_eq!(row.children.len(), shown.len(), "{words:?}");
    }
    // Words of no theme: said so, of no row.
    host.ui_event(&mut plugin, &themes_filter("solarized"))
        .unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert!(cards_of(&tree, "dark").is_empty());
    assert!(text_of(&tree, "themes-no-match").is_some());
    assert!(find_node(&tree, "themes-cards:dark").is_none());
    // The other appearance, the words kept: its own cards that hold them.
    host.ui_event(&mut plugin, &themes_filter("p")).unwrap();
    host.ui_event(
        &mut plugin,
        &on_themes("themes-side:light", UiEventKind::Click),
    )
    .unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(cards_of(&tree, "light"), ["Paper"]);
    // Emptied, as its clear button or Escape tells it: every card back.
    host.ui_event(&mut plugin, &themes_filter("")).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(cards_of(&tree, "light"), ["Lokyr Light", "Paper"]);
    // The page shown anew, of an empty field, filters nothing.
    host.ui_event(&mut plugin, &themes_filter("nord")).unwrap();
    host.hide_page();
    host.deliver(&mut plugin).unwrap();
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(
        cards_of(&tree, "dark"),
        ["Lokyr Dark", "Dracula", "Nord", "Night"]
    );
}

/// The settings of the tests, whose `[theme]` names `light` and `dark`.
fn settings_of_themes(light: &str, dark: &str) -> Settings {
    let mut settings = settings();
    let section = settings
        .sections
        .iter_mut()
        .find(|section| section.name == "theme")
        .unwrap();
    for (key, name) in section.keys.iter_mut().zip([light, dark]) {
        key.value = Some(Data::Text(name.to_owned()));
    }
    settings
}

#[test]
fn the_themes_in_use_come_first_as_the_page_opens_and_the_cards_stay_where_they_are() {
    let (mut host, mut plugin) = host();
    host.set_settings(settings_of_themes("Paper", "Night"));
    // Opened as the app reads the themes still.
    let mut reading = many_themes();
    (reading.themes, reading.loading) = (Vec::new(), true);
    host.set_themes(reading);
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    host.render(&mut plugin, &themes_page()).unwrap();
    host.set_themes(many_themes());
    host.deliver(&mut plugin).unwrap();
    let cards = |host: &mut FakeHost, plugin: &mut SettingsPage, variant: &str| {
        let row = format!("{SIDE}{variant}");
        host.ui_event(plugin, &on_themes(&row, UiEventKind::Click))
            .unwrap();
        cards_of(&host.render(plugin, &themes_page()).unwrap(), variant)
    };
    let dark = ["Night", "Lokyr Dark", "Dracula", "Nord"];
    let light = ["Paper", "Lokyr Light"];
    assert_eq!(cards(&mut host, &mut plugin, "dark"), dark);
    assert_eq!(cards(&mut host, &mut plugin, "light"), light);
    // Others chosen: the cards stay, whichever appearance shows between, of
    // the words of a search too.
    host.set_settings(settings_of_themes("Lokyr Light", "Nord"));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(cards(&mut host, &mut plugin, "dark"), dark);
    assert_eq!(cards(&mut host, &mut plugin, "light"), light);
    host.ui_event(&mut plugin, &themes_filter("n")).unwrap();
    assert_eq!(cards(&mut host, &mut plugin, "dark"), ["Night", "Nord"]);
    host.ui_event(&mut plugin, &themes_filter("")).unwrap();
    // The first renamed: first still.
    let menu = ViewId::Panel(PanelId::from(THEME_MENU));
    host.ui_event(
        &mut plugin,
        &on_themes("theme:dark:Night", UiEventKind::ContextMenu),
    )
    .unwrap();
    host.render(&mut plugin, &menu).unwrap();
    host.ui_event(
        &mut plugin,
        &UiEvent {
            view: menu,
            key: THEME_RENAME.into(),
            kind: UiEventKind::Click,
        },
    )
    .unwrap();
    let (id, _) = plugin.renaming.clone().expect("a question");
    let mut renamed = many_themes();
    renamed.themes.last_mut().unwrap().name = "Evening".to_owned();
    host.set_themes(renamed);
    host.post(Event::Answered {
        id,
        text: Some("Evening".to_owned()),
    });
    host.deliver(&mut plugin).unwrap();
    let dark = ["Evening", "Lokyr Dark", "Dracula", "Nord"];
    assert_eq!(cards(&mut host, &mut plugin, "dark"), dark);
    // The page opened again: those in use now, none of a name that no theme
    // has.
    for (named, dark) in [
        ("Nord", ["Nord", "Lokyr Dark", "Dracula", "Evening"]),
        ("Gone", ["Lokyr Dark", "Dracula", "Nord", "Evening"]),
    ] {
        host.set_settings(settings_of_themes("Lokyr Light", named));
        host.hide_page();
        host.deliver(&mut plugin).unwrap();
        host.show_page(THEMES);
        host.deliver(&mut plugin).unwrap();
        assert_eq!(cards(&mut host, &mut plugin, "dark"), dark);
        let light = ["Lokyr Light", "Paper"];
        assert_eq!(cards(&mut host, &mut plugin, "light"), light);
    }
}

#[test]
fn the_themes_page_s_search_field_holds_its_words_back_from_the_theme_editor() {
    let (mut host, mut plugin) = host();
    host.set_themes(many_themes());
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(held(&tree, THEMES_FILTER).unwrap().0.as_deref(), Some(""));
    // Words typed: the field holds them as typed, of none given.
    host.ui_event(&mut plugin, &themes_filter("nord")).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(held(&tree, THEMES_FILTER).unwrap().0, None);
    assert_eq!(cards_of(&tree, "dark"), ["Nord"]);
    // The Editor, of no field, then an appearance's themes again: the
    // field given the words that filter its cards.
    host.ui_event(
        &mut plugin,
        &on_themes("themes-side:editor", UiEventKind::Click),
    )
    .unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert!(find_node(&tree, THEMES_FILTER).is_none());
    host.ui_event(
        &mut plugin,
        &on_themes("themes-side:dark", UiEventKind::Click),
    )
    .unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(
        held(&tree, THEMES_FILTER).unwrap().0.as_deref(),
        Some("nord")
    );
    assert_eq!(cards_of(&tree, "dark"), ["Nord"]);
    // Typing on: the field holds what is typed again.
    host.ui_event(&mut plugin, &themes_filter("n")).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(held(&tree, THEMES_FILTER).unwrap().0, None);
    assert_eq!(cards_of(&tree, "dark"), ["Nord", "Night"]);
    // The page shown anew: the field emptied with its filter.
    host.hide_page();
    host.deliver(&mut plugin).unwrap();
    host.show_page(THEMES);
    host.deliver(&mut plugin).unwrap();
    let tree = host.render(&mut plugin, &themes_page()).unwrap();
    assert_eq!(held(&tree, THEMES_FILTER).unwrap().0.as_deref(), Some(""));
}

/// The places of `entries`, as a map's value: each of its name and its
/// folders, of none where it has none.
fn places(entries: &[(&str, &[&str])]) -> Data {
    Data::Map(
        entries
            .iter()
            .map(|(name, folders)| {
                let mut fields = BTreeMap::new();
                if !folders.is_empty() {
                    fields.insert("folders".to_owned(), programs(folders));
                }
                ((*name).to_owned(), Data::Map(fields))
            })
            .collect(),
    )
}

/// A host of the settings of [`settings`] and of a section of places,
/// `places`, each of its folders and its theme, the plugin activated,
/// the section shown.
fn host_of_places(places: Option<Data>) -> (FakeHost, SettingsPage) {
    let mut settings = settings();
    settings.sections.push(SettingsSection {
        name: "places".to_owned(),
        plugin: None,
        replaced_by: None,
        enabled: None,
        description: "The places".to_owned(),
        keys: vec![key(
            "places",
            places,
            None,
            SettingKind::Map {
                fields: vec![
                    SettingField {
                        name: "folders".to_owned(),
                        description: "The folders that it matches".to_owned(),
                        kind: SettingKind::List {
                            max_length: Some(1024),
                        },
                        required: false,
                        default: None,
                    },
                    SettingField {
                        name: "theme".to_owned(),
                        description: "Its theme".to_owned(),
                        kind: SettingKind::Text {
                            min_length: Some(1),
                            max_length: Some(256),
                            examples: Vec::new(),
                        },
                        required: false,
                        default: None,
                    },
                ],
            },
        )],
    });
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "places");
    let _ = written(&mut host);
    (host, plugin)
}

#[test]
fn an_entry_s_list_is_a_table_and_the_new_entry_s_rows_are_added_with_it() {
    let (mut host, mut plugin) = host_of_places(Some(places(&[("work", &["~/work/**"])])));
    let at = |parts: &[&str]| parts.join("\u{1f}");
    let wrote = |value: Data| app_key("places", "places", Some(value));
    let table = at(&["places", "work", "folders"]);
    let row = |table: &str, at: usize| format!("{TABLE_ITEM}{table}\u{1f}{at}");
    let tree = rendered(&mut host, &mut plugin);
    // The entry's folders a table of a row each, of no text field of its own.
    assert_eq!(
        row_text(&tree, &row(&table, 0)).as_deref(),
        Some("~/work/**")
    );
    assert_eq!(held(&tree, &format!("entry-field:{table}")), None);
    // A row added: the entry's field written of it.
    host.ui_event(
        &mut plugin,
        &on(&format!("{TABLE_ADD}{table}"), UiEventKind::Click),
    )
    .unwrap();
    assert!(focuses(&host.take_done(), &format!("{TABLE_NEW}{table}")));
    host.ui_event(
        &mut plugin,
        &submit(&format!("{TABLE_NEW}{table}"), "~/clients/**"),
    )
    .unwrap();
    assert_eq!(
        written(&mut host),
        [wrote(places(&[("work", &["~/work/**", "~/clients/**"])]))]
    );
    host.deliver(&mut plugin).unwrap();
    // Each row taken away; the last takes the field away.
    for left in [&["~/clients/**"][..], &[]] {
        host.ui_event(&mut plugin, &on(&row(&table, 0), UiEventKind::Click))
            .unwrap();
        host.ui_event(
            &mut plugin,
            &on(&format!("{TABLE_REMOVE}{table}"), UiEventKind::Click),
        )
        .unwrap();
        assert_eq!(written(&mut host), [wrote(places(&[("work", left)]))]);
        host.deliver(&mut plugin).unwrap();
    }
    // The new entry's rows kept until Add, then written with it, its table
    // empty again.
    let new = at(&["places", "", "folders"]);
    host.ui_event(
        &mut plugin,
        &on(&format!("{TABLE_ADD}{new}"), UiEventKind::Click),
    )
    .unwrap();
    host.ui_event(
        &mut plugin,
        &submit(&format!("{TABLE_NEW}{new}"), "~/home/**"),
    )
    .unwrap();
    assert!(written(&mut host).is_empty());
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(row_text(&tree, &row(&new, 0)).as_deref(), Some("~/home/**"));
    host.ui_event(
        &mut plugin,
        &on(
            &format!("new-entry:{}", at(&["places", ""])),
            UiEventKind::InputChanged {
                text: "home".to_owned(),
                revision: 1,
            },
        ),
    )
    .unwrap();
    host.ui_event(&mut plugin, &on("add-entry:places", UiEventKind::Click))
        .unwrap();
    assert_eq!(
        written(&mut host),
        [wrote(places(&[("home", &["~/home/**"]), ("work", &[])]))]
    );
    host.deliver(&mut plugin).unwrap();
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(row_text(&tree, &row(&new, 0)), None);
}

#[test]
fn the_page_and_its_search_take_the_descriptions_without_their_marks() {
    let mut settings = settings();
    let mut term = key("term", None, None, SettingKind::Boolean);
    term.description = "The `TERM` that programs see, of [`[font]`](#font)".to_owned();
    let field = SettingField {
        name: "command".to_owned(),
        description: "What `sh` runs".to_owned(),
        kind: SettingKind::Boolean,
        required: false,
        default: None,
    };
    let entries = Data::Map(BTreeMap::from([(
        "one".to_owned(),
        Data::Map(BTreeMap::new()),
    )]));
    settings.sections.push(SettingsSection {
        name: "terminal".to_owned(),
        plugin: None,
        replaced_by: None,
        enabled: None,
        description: "What `programs` see".to_owned(),
        keys: vec![
            term,
            key(
                "hosts",
                Some(entries),
                None,
                SettingKind::Map {
                    fields: vec![field],
                },
            ),
        ],
    });
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.pane(PaneId(1));
    host.set_settings(settings);
    let mut plugin = SettingsPage::default();
    host.activate(&mut plugin).unwrap();
    host.show_page(PAGE);
    host.deliver(&mut plugin).unwrap();
    choose(&mut host, &mut plugin, "terminal");
    let tree = rendered(&mut host, &mut plugin);
    assert_eq!(
        text_of(&tree, "description").as_deref(),
        Some("What programs see")
    );
    assert_eq!(
        text_of(&tree, "description:term").as_deref(),
        Some("The TERM that programs see, of [font]")
    );
    let shown = snapshot(&tree);
    assert!(shown.contains("What sh runs"), "{shown}");
    assert!(!shown.contains('`'), "{shown}");
}
