//! The plugin against the SDK's fake host, which records what it does.

use lokyr_plugin_sdk::command::{Capability, Code};
use lokyr_plugin_sdk::fake::FakeHost;
use lokyr_plugin_sdk::host::{MenuBarItem, PaneId, TabId, WindowId};
use lokyr_plugin_sdk::message::Request;
use lokyr_plugin_sdk::view::Key;

use super::*;

/// The plugin's name, as its calls give it.
const NAME: &str = "lokyr/command-palette";

/// The pane of the tests, whose window has the focus.
const PANE: PaneId = PaneId(1);

/// A command of the registry of the tests, of `params`.
fn info(name: &str, title: &str, keys: Option<&str>, params: Vec<Param>) -> CommandInfo {
    CommandInfo {
        name: name.to_owned(),
        title: title.to_owned(),
        category: Category::View,
        params,
        plugin: None,
        keys: keys.map(str::to_owned),
        when: None,
        enabled: Some(true),
    }
}

/// A host of a focused window, of a registry of the app's commands, and
/// the plugin, activated.
fn host() -> (FakeHost, Palette) {
    host_of(FakeHost::new(NAME).with_manifest(crate::MANIFEST))
}

/// The host `host` of a focused window, of a registry of the app's
/// commands, and the plugin, activated.
fn host_of(mut host: FakeHost) -> (FakeHost, Palette) {
    host.focus(Some(PANE));
    let index = Param {
        name: "index".to_owned(),
        kind: Kind::Integer,
        default: None,
    };
    let direction = Param {
        name: "direction".to_owned(),
        kind: Kind::String,
        default: None,
    };
    host.set_registry(vec![
        info("window.new", "New Window", Some("⌘N"), Vec::new()),
        info("pane.copy", "Copy", Some("⌘C"), Vec::new()),
        info("pane.paste", "Paste", Some("⌘V"), Vec::new()),
        info("tabs.new", "New Tab", Some("⌘T"), Vec::new()),
        // Of an argument that it needs, which the palette leaves out.
        info("tabs.goto", "Go to Tab", None, vec![index]),
        // Of one too, which the menu bar's items give.
        info("splits.split", "Split Pane", None, vec![direction]),
        // Dimmed by the menus, left out too.
        CommandInfo {
            enabled: Some(false),
            ..info("pane.clear-selection", "Clear Selection", None, Vec::new())
        },
    ]);
    let mut plugin = Palette::default();
    host.activate(&mut plugin).unwrap();
    (host, plugin)
}

/// Runs `name`, of `args`, its events delivered after it, and returns its
/// requests.
fn run(host: &mut FakeHost, plugin: &mut Palette, name: &str, args: Args) -> Vec<Request> {
    host.take_done();
    host.command(plugin, name, args).unwrap();
    host.deliver(plugin).unwrap();
    // The palette's view, which the host draws as it opens.
    if plugin.open.is_some() {
        host.render(plugin, &panel());
    }
    host.take_done()
}

/// What `kind` of the palette's node `key` asks of the plugin.
fn on_panel(
    host: &mut FakeHost,
    plugin: &mut Palette,
    key: &str,
    kind: UiEventKind,
) -> Vec<Request> {
    host.take_done();
    host.ui_event(
        plugin,
        &UiEvent {
            view: panel(),
            key: Key::from(key),
            kind,
        },
    )
    .unwrap();
    host.deliver(plugin).unwrap();
    host.take_done()
}

/// Types `text` in the palette's field.
fn typed(host: &mut FakeHost, plugin: &mut Palette, text: &str) -> Vec<Request> {
    let kind = UiEventKind::InputChanged {
        text: text.to_owned(),
        revision: 1,
    };
    on_panel(host, plugin, FIELD, kind)
}

/// The titles that the palette's list shows, in their order.
fn shown(host: &mut FakeHost, plugin: &mut Palette) -> Vec<String> {
    let tree = host.render(plugin, &panel()).expect("the palette");
    let mut left = vec![&tree];
    while let Some(node) = left.pop() {
        if let lokyr_plugin_sdk::view::Kind::List(list) = &node.kind {
            return list
                .items
                .iter()
                .map(|item| item.texts[0].clone())
                .collect();
        }
        left.extend(&node.children);
    }
    Vec::new()
}

/// The commands that `requests` run.
fn ran(requests: &[Request]) -> Vec<String> {
    requests
        .iter()
        .filter_map(|request| match request {
            Request::RunCommand { name, .. } => Some(name.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_palette_opens_at_the_window_s_top_of_the_commands_that_run_without_arguments() {
    let (mut host, mut plugin) = host();
    let commands: Vec<&str> = host.commands().iter().map(|c| c.name.as_str()).collect();
    assert_eq!(commands, [OPEN, THEME, AGENTS, SESSIONS, HOSTS, MOVE]);
    run(&mut host, &mut plugin, OPEN, Args::new());
    let options = host
        .panels()
        .get(&PanelId::from(PANEL))
        .expect("the palette");
    assert!(
        matches!(
            options.anchor,
            Anchor::WindowCorner {
                corner: Corner::Top,
                ..
            }
        ),
        "{:?}",
        options.anchor
    );
    assert!(options.close_escape && options.close_outside);
    // In the registry's order, but those of an argument, the dimmed ones
    // and its own opening; its theme picker, its agents' list, its
    // sessions' switcher and its hosts' picker last, its own.
    assert_eq!(
        shown(&mut host, &mut plugin),
        [
            "New Window",
            "Copy",
            "Paste",
            "New Tab",
            "Choose Theme…",
            "Show Agents…",
            "Switch Session…",
            "Connect to Host…",
        ]
    );
}

#[test]
fn typing_ranks_the_commands_and_return_runs_the_first_as_the_user_s() {
    let (mut host, mut plugin) = host();
    run(&mut host, &mut plugin, OPEN, Args::new());
    let asked = typed(&mut host, &mut plugin, "nt");
    assert_eq!(shown(&mut host, &mut plugin)[0], "New Tab");
    assert!(
        asked
            .iter()
            .any(|request| matches!(request, Request::Select { item: 0, .. }))
    );
    typed(&mut host, &mut plugin, "zzz");
    assert!(shown(&mut host, &mut plugin).is_empty());
    typed(&mut host, &mut plugin, "co");
    let submitted = on_panel(
        &mut host,
        &mut plugin,
        FIELD,
        UiEventKind::Submit {
            text: "co".to_owned(),
            shift: false,
            alt: false,
        },
    );
    assert_eq!(ran(&submitted), ["pane.copy"]);
    assert!(host.panels().get(&PanelId::from(PANEL)).is_none());
    assert!(plugin.open.is_none());
}

#[test]
fn the_arrows_move_the_selection_and_a_double_click_runs_its_command() {
    let (mut host, mut plugin) = host();
    run(&mut host, &mut plugin, OPEN, Args::new());
    let delta = |delta: i64| Args::from([("delta".to_owned(), Value::Integer(delta))]);
    let moved = run(&mut host, &mut plugin, MOVE, delta(1));
    assert!(
        moved
            .iter()
            .any(|request| matches!(request, Request::Select { item: 1, .. }))
    );
    // Not past the ends.
    run(&mut host, &mut plugin, MOVE, delta(10));
    assert_eq!(plugin.open.as_ref().unwrap().selected, 7);
    run(&mut host, &mut plugin, MOVE, delta(-10));
    assert_eq!(plugin.open.as_ref().unwrap().selected, 0);
    run(&mut host, &mut plugin, MOVE, delta(2));
    let submitted = on_panel(
        &mut host,
        &mut plugin,
        FIELD,
        UiEventKind::Submit {
            text: String::new(),
            shift: false,
            alt: false,
        },
    );
    assert_eq!(ran(&submitted), ["pane.paste"]);
    // A click on an item, which the menu's list activates, the selected
    // one's too, runs it; the selection's move alone runs nothing.
    run(&mut host, &mut plugin, OPEN, Args::new());
    let moved = on_panel(
        &mut host,
        &mut plugin,
        LIST,
        UiEventKind::Select { item: 3 },
    );
    assert!(ran(&moved).is_empty());
    let clicked = on_panel(
        &mut host,
        &mut plugin,
        LIST,
        UiEventKind::Activate { item: 3 },
    );
    assert_eq!(ran(&clicked), ["tabs.new"]);
    // The first row, selected as the palette opens, of a click.
    run(&mut host, &mut plugin, OPEN, Args::new());
    let first = on_panel(
        &mut host,
        &mut plugin,
        LIST,
        UiEventKind::Activate { item: 0 },
    );
    // The first of the list, of the recent ones first: New Tab.
    assert_eq!(ran(&first), ["tabs.new"]);
    // The list's own keys, while Tab gave it the keyboard, move alone,
    // and its row activated runs.
    run(&mut host, &mut plugin, OPEN, Args::new());
    on_panel(&mut host, &mut plugin, LIST, UiEventKind::Focus);
    let moved = on_panel(
        &mut host,
        &mut plugin,
        LIST,
        UiEventKind::Select { item: 1 },
    );
    assert!(ran(&moved).is_empty());
    assert_eq!(plugin.open.as_ref().unwrap().selected, 1);
    let activated = on_panel(
        &mut host,
        &mut plugin,
        LIST,
        UiEventKind::Activate { item: 1 },
    );
    // The second of the list, of the recent ones first: New Tab, Paste.
    assert_eq!(ran(&activated), ["pane.paste"]);
}

#[test]
fn each_row_tells_its_title_and_its_keys_in_a_menu_s_list() {
    let (mut host, mut plugin) = host();
    run(&mut host, &mut plugin, OPEN, Args::new());
    let tree = host.render(&mut plugin, &panel()).expect("the palette");
    let mut left = vec![&tree];
    let mut found = None;
    while let Some(node) = left.pop() {
        if let lokyr_plugin_sdk::view::Kind::List(list) = &node.kind {
            found = Some(list.clone());
        }
        left.extend(&node.children);
    }
    let list = found.expect("the list");
    assert!(list.menu);
    assert_eq!(list.items[0].texts, ["New Window", "⌘N"]);
    // Its keys key caps, at the row's end.
    assert!(matches!(
        list.row.children.last().map(|node| &node.kind),
        Some(lokyr_plugin_sdk::view::Kind::Keys(_))
    ));
}

#[test]
fn the_recent_commands_come_first_and_the_state_keeps_them() {
    let (mut host, mut plugin) = host();
    // Paste, the third; then Copy, the third too once Paste is first.
    for item in [2, 2] {
        run(&mut host, &mut plugin, OPEN, Args::new());
        on_panel(&mut host, &mut plugin, LIST, UiEventKind::Activate { item });
    }
    run(&mut host, &mut plugin, OPEN, Args::new());
    assert_eq!(
        shown(&mut host, &mut plugin),
        [
            "Copy",
            "Paste",
            "New Window",
            "New Tab",
            "Choose Theme…",
            "Show Agents…",
            "Switch Session…",
            "Connect to Host…",
        ]
    );
    let Data::Map(state) = host.state() else {
        panic!("a state: {:?}", host.state());
    };
    assert_eq!(
        state.get(STATE_RECENT),
        Some(&Data::List(vec![
            Data::Text("pane.copy".to_owned()),
            Data::Text("pane.paste".to_owned())
        ]))
    );
    // A new plugin of the same state, as the app starts again.
    let mut other = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    other.set_state(host.state().clone());
    let mut again = Palette::default();
    other.activate(&mut again).unwrap();
    assert_eq!(again.recent, ["pane.copy", "pane.paste"]);
    // Escape closes it, running nothing.
    host.take_done();
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    assert!(ran(&host.take_done()).is_empty());
    assert!(plugin.open.is_none());
}

#[test]
fn a_palette_runs_its_choice_of_user_commands_alone() {
    let submit = |host: &mut FakeHost, plugin: &mut Palette| {
        host.command(plugin, OPEN, Args::new()).unwrap();
        host.render(plugin, &panel());
        host.ui_event(
            plugin,
            &UiEvent {
                view: panel(),
                key: Key::from(FIELD),
                kind: UiEventKind::Submit {
                    text: String::new(),
                    shift: false,
                    alt: false,
                },
            },
        )
    };
    // A palette of a third party, of no capability: its run is refused, as
    // the command is not one that its manifest declares.
    let (mut host, mut plugin) = host_of(FakeHost::new(NAME).with_capabilities(Vec::new()));
    let refused = submit(&mut host, &mut plugin);
    assert!(
        refused
            .as_ref()
            .is_err_and(|error| error.code == Code::Undeclared),
        "{refused:?}"
    );
    // Of `user-commands`, it runs it.
    let granted = FakeHost::new(NAME).with_capabilities(vec![Capability::UserCommands]);
    let (mut host, mut plugin) = host_of(granted);
    assert!(submit(&mut host, &mut plugin).is_ok());
    assert_eq!(ran(&host.take_done()), ["window.new"]);
}

/// A host of the light appearance in force, of `Paper` its theme, and of
/// themes of both appearances.
fn themed() -> (FakeHost, Palette) {
    use lokyr_plugin_sdk::host::{ThemeInfo, ThemeOrigin, Themes};
    let (mut host, plugin) = host();
    let theme = |name: &str, variant, origin| ThemeInfo {
        name: name.to_owned(),
        variant,
        origin,
        format: lokyr_plugin_sdk::host::ThemeFormat::Lokyr,
        lacks: None,
    };
    host.set_themes(Themes {
        appearance: ThemeVariant::Light,
        current: "Paper".to_owned(),
        themes: vec![
            theme("Dracula", ThemeVariant::Dark, ThemeOrigin::Held),
            theme("Lokyr Dark", ThemeVariant::Dark, ThemeOrigin::BuiltIn),
            theme("Lokyr Light", ThemeVariant::Light, ThemeOrigin::BuiltIn),
            theme("Paper", ThemeVariant::Light, ThemeOrigin::Folder),
            theme("Rose Pine Dawn", ThemeVariant::Light, ThemeOrigin::Held),
        ],
        loading: false,
    });
    (host, plugin)
}

/// The themes that `requests` preview, in their order.
fn previewed(requests: &[Request]) -> Vec<Option<String>> {
    requests
        .iter()
        .filter_map(|request| match request {
            Request::PreviewTheme(name) => Some(name.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn the_theme_picker_lists_the_appearance_in_force_s_themes_its_own_first() {
    let (mut host, mut plugin) = themed();
    let opened = run(&mut host, &mut plugin, THEME, Args::new());
    assert!(previewed(&opened).is_empty());
    assert_eq!(
        shown(&mut host, &mut plugin),
        ["Paper", "Lokyr Light", "Rose Pine Dawn"]
    );
    let tree = host.render(&mut plugin, &panel()).expect("the picker");
    let mut left = vec![&tree];
    let mut keys = None;
    while let Some(node) = left.pop() {
        if let lokyr_plugin_sdk::view::Kind::List(list) = &node.kind {
            keys = Some(list.items[0].texts[1].clone());
        }
        left.extend(&node.children);
    }
    assert_eq!(keys.as_deref(), Some("Current"));
}

#[test]
fn the_theme_picker_previews_the_selected_theme_and_names_the_chosen_one() {
    let (mut host, mut plugin) = themed();
    run(&mut host, &mut plugin, THEME, Args::new());
    let delta = |delta: i64| Args::from([("delta".to_owned(), Value::Integer(delta))]);
    let moved = run(&mut host, &mut plugin, MOVE, delta(1));
    assert_eq!(previewed(&moved), [Some("Lokyr Light".to_owned())]);
    let typed = typed(&mut host, &mut plugin, "rose");
    assert_eq!(previewed(&typed), [Some("Rose Pine Dawn".to_owned())]);
    let submitted = on_panel(
        &mut host,
        &mut plugin,
        FIELD,
        UiEventKind::Submit {
            text: "rose".to_owned(),
            shift: false,
            alt: false,
        },
    );
    assert!(submitted.contains(&Request::SetTheme {
        variant: ThemeVariant::Light,
        name: "Rose Pine Dawn".to_owned()
    }));
    assert!(host.panels().get(&PanelId::from(PANEL)).is_none());
    // Its closing's event, which it asked for, previews nothing more.
    host.take_done();
    host.deliver(&mut plugin).unwrap();
    assert!(previewed(&host.take_done()).is_empty());
    // Escape ends a preview, the config's theme shown again; the recent
    // commands keep none of the themes.
    run(&mut host, &mut plugin, THEME, Args::new());
    run(&mut host, &mut plugin, MOVE, delta(1));
    host.take_done();
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(previewed(&host.take_done()), [None]);
    assert!(plugin.recent.is_empty());
}

/// An agent of `name`, of `tab` and `pane` of `window`, of `state`, its
/// message, and how long it has been in its state, in milliseconds.
fn agent(
    name: &str,
    (window, tab, pane): (WindowId, TabId, PaneId),
    state: Option<AgentState>,
    message: Option<&str>,
    since: u64,
) -> AgentInfo {
    AgentInfo {
        pane,
        tab,
        window,
        name: name.to_owned(),
        state,
        message: message.map(str::to_owned),
        kind: None,
        since,
    }
}

#[test]
fn the_agents_list_shows_the_most_urgent_first_and_brings_the_chosen_one_forward() {
    let (mut host, mut plugin) = host();
    let (window, tab) = host.focused_tab().expect("a focused tab");
    let (second, behind) = host.add_tab(window);
    let here = (window, tab, PANE);
    let there = (window, second, behind);
    host.set_agents(vec![
        agent("codex", here, Some(AgentState::Working), None, 5_000),
        agent("aider", there, None, None, 1_000),
        agent(
            "claude",
            there,
            Some(AgentState::Waiting),
            Some("Claude needs your permission to use Bash"),
            125_000,
        ),
        agent("gemini", here, Some(AgentState::Done), None, 7_200_000),
    ]);
    let requests = run(&mut host, &mut plugin, AGENTS, Args::new());
    assert!(
        requests
            .iter()
            .any(|request| matches!(request, Request::OpenPanel { .. })),
        "{requests:?}"
    );
    // Waiting, done, at work, of no state; each of its state and its time.
    let titles = shown(&mut host, &mut plugin);
    assert_eq!(titles.len(), 4);
    assert_eq!(
        titles[0],
        "claude: Claude needs your permission to use Bash"
    );
    // The fake's tabs, of no title, leave the program's name alone.
    assert_eq!(titles[1..], ["gemini", "codex", "aider"]);
    let keys: Vec<Option<String>> = plugin
        .open
        .as_ref()
        .unwrap()
        .ranked
        .iter()
        .map(|&at| plugin.open.as_ref().unwrap().commands[at].keys.clone())
        .collect();
    assert_eq!(
        keys,
        [
            Some("Waiting · 2 min".to_owned()),
            Some("Done · 2 h".to_owned()),
            Some("Working · 5 s".to_owned()),
            Some("Idle · 1 s".to_owned()),
        ]
    );
    // Found by its program's name.
    typed(&mut host, &mut plugin, "codex");
    assert_eq!(shown(&mut host, &mut plugin).len(), 1);
    typed(&mut host, &mut plugin, "");
    // Return brings the waiting one's tab and pane forward, in the window
    // that has the focus already.
    let requests = on_panel(
        &mut host,
        &mut plugin,
        FIELD,
        UiEventKind::Submit {
            text: String::new(),
            shift: false,
            alt: false,
        },
    );
    assert!(
        requests.contains(&Request::ActivateTab(second)),
        "{requests:?}"
    );
    assert!(
        requests.contains(&Request::FocusPane(behind)),
        "{requests:?}"
    );
    assert!(ran(&requests).is_empty(), "{requests:?}");
    assert!(plugin.open.is_none());
}

#[test]
fn the_agents_list_is_one_of_the_palette_s_commands() {
    let (host, _) = host();
    let commands: Vec<&str> = host.commands().iter().map(|c| c.name.as_str()).collect();
    assert!(commands.contains(&AGENTS));
}

/// A menu bar's item of `splits.split` of `direction`, titled
/// `title`, of `keys`.
fn split_item(direction: &str, title: &str, keys: Option<&str>) -> MenuBarItem {
    MenuBarItem {
        command: "splits.split".to_owned(),
        args: Args::from([("direction".to_owned(), Value::String(direction.to_owned()))]),
        title: title.to_owned(),
        submenu: Some("Split".to_owned()),
        menu: Category::Panes,
        keys: keys.map(str::to_owned),
        enabled: true,
        ticked: false,
        plugin: "lokyr/splits".to_owned(),
    }
}

/// A host whose menu bar holds the splits' items, one of them dimmed, an
/// item of a command that the palette lists of its own, and an item twice.
fn host_of_menu_bar() -> (FakeHost, Palette) {
    let mut host = FakeHost::new(NAME).with_manifest(crate::MANIFEST);
    host.set_menu_bar(vec![
        split_item("right", "Split Right", Some("⌘D")),
        split_item("left", "Split Left", None),
        MenuBarItem {
            enabled: false,
            ..split_item("up", "Split Up", None)
        },
        MenuBarItem {
            command: "tabs.new".to_owned(),
            args: Args::new(),
            title: "New Tab".to_owned(),
            submenu: None,
            menu: Category::Tabs,
            keys: Some("⌘T".to_owned()),
            enabled: true,
            ticked: false,
            plugin: "lokyr/tabs".to_owned(),
        },
        split_item("right", "Split Right", Some("⌘D")),
    ]);
    host_of(host)
}

#[test]
fn the_palette_lists_the_menu_bar_s_items_of_commands_that_need_arguments() {
    let (mut host, mut plugin) = host_of_menu_bar();
    run(&mut host, &mut plugin, OPEN, Args::new());
    let titles = shown(&mut host, &mut plugin);
    // After the commands, the enabled items, each once; New Tab is the
    // command's own entry, of no arguments.
    assert_eq!(
        titles[titles.len() - 2..],
        ["Split Right".to_owned(), "Split Left".to_owned()]
    );
    assert_eq!(titles.iter().filter(|title| *title == "New Tab").count(), 1);
    assert!(!titles.iter().any(|title| title == "Split Up"));
    // Its keys, as the menu bar shows them.
    let tree = host.render(&mut plugin, &panel()).expect("the palette");
    let mut left = vec![&tree];
    let mut keys = None;
    while let Some(node) = left.pop() {
        if let lokyr_plugin_sdk::view::Kind::List(list) = &node.kind {
            keys = list
                .items
                .iter()
                .find(|item| item.texts[0] == "Split Right")
                .map(|item| item.texts[1].clone());
        }
        left.extend(&node.children);
    }
    assert_eq!(keys.as_deref(), Some("⌘D"));
    // Return runs its command of its arguments, as the user's.
    typed(&mut host, &mut plugin, "split right");
    let submitted = submit(&mut host, &mut plugin);
    let call = submitted.iter().find_map(|request| match request {
        Request::RunCommand { name, args } => Some((name.clone(), args.clone())),
        _ => None,
    });
    assert_eq!(
        call,
        Some((
            "splits.split".to_owned(),
            Args::from([("direction".to_owned(), Value::String("right".to_owned()))])
        ))
    );
}

#[test]
fn a_menu_bar_s_item_is_a_recent_command_of_its_arguments() {
    let (mut host, mut plugin) = host_of_menu_bar();
    run(&mut host, &mut plugin, OPEN, Args::new());
    typed(&mut host, &mut plugin, "split left");
    submit(&mut host, &mut plugin);
    run(&mut host, &mut plugin, OPEN, Args::new());
    // Split Left first, Split Right where it was.
    let titles = shown(&mut host, &mut plugin);
    assert_eq!(titles[0], "Split Left");
    assert_eq!(titles.last().map(String::as_str), Some("Split Right"));
    assert_eq!(plugin.recent, ["splits.split direction=left"]);
}

#[test]
fn a_palette_of_no_menu_bar_lists_its_commands_alone() {
    let (mut host, mut plugin) = host();
    run(&mut host, &mut plugin, OPEN, Args::new());
    assert!(
        !shown(&mut host, &mut plugin)
            .iter()
            .any(|title| title.starts_with("Split"))
    );
}

/// Submits the palette's field, as Return does, and returns the requests.
fn submit(host: &mut FakeHost, plugin: &mut Palette) -> Vec<Request> {
    on_panel(
        host,
        plugin,
        FIELD,
        UiEventKind::Submit {
            text: String::new(),
            shift: false,
            alt: false,
        },
    )
}

#[test]
fn the_switcher_lists_the_sessions_then_the_folders_of_no_session() {
    let (mut host, mut plugin) = host();
    let home = "/Users/me".to_owned();
    host.set_session_folders(lokyr_plugin_sdk::host::SessionFolders {
        configured: vec![
            "/Users/me/src/api".to_owned(),
            "/Users/me/src/web".to_owned(),
        ],
        recent: vec!["/Users/me/src/api".to_owned(), "/tmp/scratch".to_owned()],
        home: Some(home),
        layouts: Vec::new(),
    });
    run(&mut host, &mut plugin, SESSIONS, Args::new());
    // The session that the host starts in, of no name, then the config's
    // folders, then the recent ones not listed already.
    assert_eq!(
        shown(&mut host, &mut plugin),
        ["Untitled Session", "api", "web", "scratch"]
    );
    let keys: Vec<Option<String>> = {
        let open = plugin.open.as_ref().unwrap();
        open.ranked
            .iter()
            .map(|&at| open.commands[at].keys.clone())
            .collect()
    };
    assert_eq!(
        keys,
        [
            Some("Current".to_owned()),
            Some("~/src".to_owned()),
            Some("~/src".to_owned()),
            Some("Recent · /tmp".to_owned()),
        ]
    );
    // A folder opens a session there, named after it.
    typed(&mut host, &mut plugin, "web");
    assert_eq!(shown(&mut host, &mut plugin), ["web"]);
    let requests = submit(&mut host, &mut plugin);
    assert!(
        requests.contains(&Request::NewSession {
            name: "web".to_owned(),
            directory: Some("/Users/me/src/web".to_owned()),
        }),
        "{requests:?}"
    );
    // Then it is a session, its folder no longer among the folders, the
    // sessions first.
    run(&mut host, &mut plugin, SESSIONS, Args::new());
    assert_eq!(
        shown(&mut host, &mut plugin),
        ["web", "Untitled Session", "api", "scratch"]
    );
    // A session switches.
    typed(&mut host, &mut plugin, "untitled");
    let requests = submit(&mut host, &mut plugin);
    assert!(
        requests
            .iter()
            .any(|request| matches!(request, Request::SwitchSession(_))),
        "{requests:?}"
    );
}

#[test]
fn the_switcher_fills_in_its_folders_as_their_listing_gives_them() {
    let (mut host, mut plugin) = host();
    let folders = |configured: &[&str]| lokyr_plugin_sdk::host::SessionFolders {
        configured: configured.iter().map(|&folder| folder.to_owned()).collect(),
        recent: Vec::new(),
        home: Some("/Users/me".to_owned()),
        layouts: Vec::new(),
    };
    // Its folders still listing, as of a slow volume: the session alone.
    host.set_session_folders(folders(&[]));
    run(&mut host, &mut plugin, SESSIONS, Args::new());
    assert_eq!(shown(&mut host, &mut plugin), ["Untitled Session"]);
    typed(&mut host, &mut plugin, "we");
    assert!(shown(&mut host, &mut plugin).is_empty());
    // The listing ends: the next ask gives them, of the text as typed.
    host.set_session_folders(folders(&["/Users/me/src/api", "/Users/me/src/web"]));
    host.take_reads();
    host.advance(FOLDERS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(host.take_reads().contains(&Request::SessionFolders));
    assert_eq!(shown(&mut host, &mut plugin), ["web"]);
    assert_eq!(plugin.open.as_ref().unwrap().query, "we");
    // Closed, it asks no more.
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    host.take_reads();
    host.advance(FOLDERS_AGAIN).deliver(&mut plugin).unwrap();
    host.advance(FOLDERS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(
        !host.take_reads().contains(&Request::SessionFolders),
        "an ask after the switcher closed"
    );
    assert_eq!(plugin.folders_timer, None);
}

#[test]
fn the_switcher_asks_for_its_folders_a_while_after_it_opens_alone() {
    let (mut host, mut plugin) = host();
    run(&mut host, &mut plugin, SESSIONS, Args::new());
    // It asks again for five seconds, then no more while it shows.
    for _ in 0..FOLDERS_ASKS {
        host.take_reads();
        host.advance(FOLDERS_AGAIN).deliver(&mut plugin).unwrap();
        assert!(host.take_reads().contains(&Request::SessionFolders));
    }
    host.advance(FOLDERS_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(plugin.folders_timer, None);
    host.take_reads();
    host.advance(FOLDERS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(!host.take_reads().contains(&Request::SessionFolders));
    // Closed and opened again, it asks again.
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    run(&mut host, &mut plugin, SESSIONS, Args::new());
    host.take_reads();
    host.advance(FOLDERS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(host.take_reads().contains(&Request::SessionFolders));
}

/// A plugin of the test's own, whose command makes a session of no name,
/// as another plugin may.
struct Maker;

impl Plugin for Maker {
    fn activate(&mut self, _: &mut Cx<'_>) -> Result<(), Error> {
        Ok(())
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        cx.new_session("", None).map(|_| ())
    }
}

#[test]
fn the_switcher_ranks_across_its_groups_and_numbers_the_sessions_of_no_name() {
    let (mut host, mut plugin) = host();
    host.set_session_folders(lokyr_plugin_sdk::host::SessionFolders {
        configured: vec!["/Users/me/src/ui".to_owned()],
        recent: vec!["/tmp/scratch".to_owned(), "/Users/me".to_owned()],
        home: Some("/Users/me/".to_owned()),
        layouts: Vec::new(),
    });
    // A second session of no name, which the first's window keeps beside.
    host.command(&mut Maker, "maker.go", Args::new()).unwrap();
    run(&mut host, &mut plugin, SESSIONS, Args::new());
    assert_eq!(
        shown(&mut host, &mut plugin),
        [
            "Untitled Session 2",
            "Untitled Session",
            "ui",
            "scratch",
            "~"
        ]
    );
    // The home folder of no parent, of a home of a last `/`.
    let keys: Vec<Option<String>> = {
        let open = plugin.open.as_ref().unwrap();
        open.ranked
            .iter()
            .map(|&at| open.commands[at].keys.clone())
            .collect()
    };
    assert_eq!(keys[2], Some("~/src".to_owned()));
    assert_eq!(keys[4], Some("Recent".to_owned()));
    // An exact folder before a session that the letters match loosely.
    typed(&mut host, &mut plugin, "ui");
    assert_eq!(shown(&mut host, &mut plugin)[0], "ui");
    // The entries' own names, the switcher's, match nothing.
    typed(&mut host, &mut plugin, "fold");
    assert!(shown(&mut host, &mut plugin).is_empty());
}

#[test]
fn a_folder_s_parent_shows_of_the_home_directory() {
    assert_eq!(
        parts("/Users/me/src/api", Some("/Users/me")),
        ("~/src".to_owned(), "api".to_owned())
    );
    // The home folder itself, of a home of a last `/` too, and the root.
    for home in ["/Users/me", "/Users/me/"] {
        assert_eq!(
            parts("/Users/me", Some(home)),
            (String::new(), "~".to_owned())
        );
        assert_eq!(
            parts("/Users/me/src", Some(home)),
            ("~".to_owned(), "src".to_owned())
        );
    }
    assert_eq!(parts("/", Some("/")), (String::new(), "/".to_owned()));
    assert_eq!(
        parts("/Users/me/src", Some("/Users/me")),
        ("~".to_owned(), "src".to_owned())
    );
    assert_eq!(
        parts("/Users/meow/x", Some("/Users/me")),
        ("/Users/meow".to_owned(), "x".to_owned())
    );
    assert_eq!(parts("/tmp", None), ("/".to_owned(), "tmp".to_owned()));
}

#[test]
fn the_switcher_lists_the_layouts_after_the_sessions_and_opens_one() {
    let (mut host, mut plugin) = host();
    // The app's command that opens a layout, of its name.
    let name = Param {
        name: "name".to_owned(),
        kind: Kind::String,
        default: None,
    };
    host.set_registry(vec![info(
        "window.open-layout",
        "Open Layout",
        None,
        vec![name],
    )]);
    host.set_session_folders(lokyr_plugin_sdk::host::SessionFolders {
        configured: vec!["/Users/me/src/api".to_owned()],
        layouts: vec!["review".to_owned(), "server".to_owned()],
        home: Some("/Users/me".to_owned()),
        ..lokyr_plugin_sdk::host::SessionFolders::default()
    });
    run(&mut host, &mut plugin, SESSIONS, Args::new());
    assert_eq!(
        shown(&mut host, &mut plugin),
        ["Untitled Session", "review", "server", "api"]
    );
    // A query ranks across the groups, a tie of the groups in their order.
    typed(&mut host, &mut plugin, "s");
    let titles = shown(&mut host, &mut plugin);
    let server = titles.iter().position(|title| title == "server").unwrap();
    let api = titles.iter().position(|title| title == "api");
    assert!(api.is_none_or(|api| server < api), "{titles:?}");
    // A layout opens of the app's command, by its name.
    typed(&mut host, &mut plugin, "server");
    let requests = submit(&mut host, &mut plugin);
    assert!(
        requests.iter().any(|request| matches!(
            request,
            Request::RunCommand { name, args }
                if name == "window.open-layout"
                    && args.get("name") == Some(&Value::String("server".to_owned()))
        )),
        "{requests:?}"
    );
}

/// The time of the hosts' tests, in milliseconds since 1970.
const NOW: u64 = 1_800_000_000_000;

/// A host of the tailnet of the tests, online or not.
fn peer(name: &str, os: &str, online: bool, ssh: bool) -> TailnetHost {
    TailnetHost {
        name: name.to_owned(),
        dns_name: Some(format!("{name}.tail1234.ts.net")),
        addresses: vec![format!("100.64.0.{}", name.len())],
        os: Some(os.to_owned()),
        online,
        last_seen: None,
        ssh,
        tags: Vec::new(),
    }
}

/// A host of the hosts' picker, of a tailnet that runs of `hosts` and of
/// the ssh config's `configured`, at [`NOW`].
fn hosts_host(hosts: Vec<TailnetHost>, configured: &[&str]) -> (FakeHost, Palette) {
    let (mut host, plugin) = host();
    host.set_tailnet(Tailnet {
        state: TailnetState::Running,
        this: None,
        hosts,
    });
    host.set_ssh_hosts(configured);
    host.set_local_time(lokyr_plugin_sdk::host::LocalTime {
        time: NOW,
        offset: 0,
    });
    (host, plugin)
}

/// The rows that the palette's list shows, each of its texts.
fn rows(host: &mut FakeHost, plugin: &mut Palette) -> Vec<Vec<String>> {
    let tree = host.render(plugin, &panel()).expect("the palette");
    let mut left = vec![&tree];
    while let Some(node) = left.pop() {
        if let lokyr_plugin_sdk::view::Kind::List(list) = &node.kind {
            return list.items.iter().map(|item| item.texts.clone()).collect();
        }
        left.extend(&node.children);
    }
    Vec::new()
}

/// The text of the palette's line of no entry, if it shows.
fn none_line(host: &mut FakeHost, plugin: &mut Palette) -> Option<String> {
    let tree = host.render(plugin, &panel()).expect("the palette");
    let mut left = vec![&tree];
    while let Some(node) = left.pop() {
        if node.key.as_ref().is_some_and(|key| key.0 == NONE)
            && let lokyr_plugin_sdk::view::Kind::Text(text) = &node.kind
        {
            return Some(text.clone());
        }
        left.extend(&node.children);
    }
    None
}

/// Submits the palette's field of Shift or Option held, as Shift-Return
/// and Option-Return do.
fn submit_of(host: &mut FakeHost, plugin: &mut Palette, shift: bool, alt: bool) -> Vec<Request> {
    on_panel(
        host,
        plugin,
        FIELD,
        UiEventKind::Submit {
            text: String::new(),
            shift,
            alt,
        },
    )
}

#[test]
fn the_hosts_picker_lists_the_tailnet_s_hosts_then_the_ssh_config_s_each_of_its_marks() {
    let mut offline = peer("nas", "windows", false, false);
    offline.last_seen = Some(NOW - 3 * 3_600_000 - 5);
    let mut long_gone = peer("old", "freebsd", false, true);
    long_gone.last_seen = Some(NOW - 2 * 86_400_000);
    let mut yesterday = peer("vm", "linux", false, false);
    yesterday.last_seen = Some(NOW - 86_400_000 - 5);
    // Online, of a time seen that no mark tells.
    let mut back = peer("back", "linux", true, false);
    back.last_seen = Some(NOW - 60_000);
    let (mut host, mut plugin) = hosts_host(
        vec![
            peer("pi", "linux", true, true),
            peer("mac", "macOS", true, false),
            peer("phone", "android", true, false),
            peer("odd", "plan9", true, false),
            back,
            offline,
            long_gone,
            yesterday,
            peer("never", "linux", false, false),
        ],
        &["build", "pi"],
    );
    run(&mut host, &mut plugin, HOSTS, Args::new());
    let shown: Vec<Vec<String>> = rows(&mut host, &mut plugin);
    let expected: Vec<Vec<String>> = [
        ["linux", "pi", "Tailscale SSH"],
        ["apple", "mac", "Tailnet"],
        ["android", "phone", "Tailnet"],
        ["server", "odd", "Tailnet"],
        ["linux", "back", "Tailnet"],
        ["windows", "nas", "Tailnet · Seen 3 h ago"],
        ["freebsd", "old", "Tailscale SSH · Seen 2 d ago"],
        ["linux", "vm", "Tailnet · Seen 1 d ago"],
        ["linux", "never", "Tailnet"],
        ["remote", "build", "SSH Config"],
        ["remote", "pi", "SSH Config"],
    ]
    .iter()
    .map(|row| row.iter().map(|&text| text.to_owned()).collect())
    .collect();
    assert_eq!(shown, expected);
    // Its list's row: the icon, then the title, then the marks.
    let tree = host.render(&mut plugin, &panel()).unwrap();
    let mut left = vec![&tree];
    let mut template = None;
    while let Some(node) = left.pop() {
        if let lokyr_plugin_sdk::view::Kind::List(list) = &node.kind {
            template = Some(list.row.clone());
        }
        left.extend(&node.children);
    }
    let template = template.unwrap();
    assert!(matches!(
        template.children[0].kind,
        lokyr_plugin_sdk::view::Kind::Icon(_)
    ));
    // The commands' palette keeps rows of no icon.
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    run(&mut host, &mut plugin, OPEN, Args::new());
    assert!(
        rows(&mut host, &mut plugin)
            .iter()
            .all(|row| row.len() == 2)
    );
}

#[test]
fn the_hosts_picker_finds_a_host_by_its_name_its_magicdns_name_its_address_or_its_system() {
    let (mut host, mut plugin) = hosts_host(
        vec![
            peer("pi", "linux", true, true),
            peer("mac", "macOS", true, false),
        ],
        &["build"],
    );
    run(&mut host, &mut plugin, HOSTS, Args::new());
    for (query, found) in [
        ("bui", vec!["build"]),
        ("mac", vec!["mac"]),
        ("tail1234", vec!["pi", "mac"]),
        ("100.64.0.3", vec!["mac"]),
        ("linux", vec!["pi"]),
        ("zzz", vec![]),
    ] {
        typed(&mut host, &mut plugin, query);
        let titles: Vec<String> = rows(&mut host, &mut plugin)
            .into_iter()
            .map(|row| row[1].clone())
            .collect();
        assert_eq!(titles, found, "{query}");
    }
    // Of none found: the line of no host.
    assert_eq!(
        none_line(&mut host, &mut plugin).as_deref(),
        Some("No hosts")
    );
}

#[test]
fn a_host_whose_name_a_shell_reads_as_more_than_a_name_is_left_out() {
    let mut odd = peer("odd", "linux", true, false);
    odd.dns_name = Some("-oProxyCommand=x".to_owned());
    let mut none = peer("none", "linux", true, false);
    none.dns_name = None;
    none.addresses = Vec::new();
    none.name = "bad name".to_owned();
    let (mut host, mut plugin) = hosts_host(
        vec![odd, none],
        &[
            "ok-host_1.lan",
            "me@[fe80::1%en0]",
            "-oProxyCommand=touch",
            "a~b",
            "$(x)",
            "has space",
            "é",
            "café",
            "~home",
            "=ls",
            "user@10.0.0.2:22",
        ],
    );
    run(&mut host, &mut plugin, HOSTS, Args::new());
    let names: Vec<String> = plugin
        .open
        .as_ref()
        .unwrap()
        .commands
        .iter()
        .map(|entry| entry.name.clone())
        .collect();
    // A tailnet's host of an odd MagicDNS name, by its address.
    assert_eq!(names, ["100.64.0.3", "ok-host_1.lan", "user@10.0.0.2:22"]);
    let longest = format!("a{}", "b".repeat(254));
    assert!(is_destination(&longest));
    assert!(!is_destination(&format!("{longest}c")));
    assert!(!is_destination(""));
}

/// What `requests` type into the panes: the lines run and the texts sent.
fn lines(requests: Vec<Request>) -> Vec<Request> {
    requests
        .into_iter()
        .filter(|request| matches!(request, Request::RunLine { .. } | Request::SendText { .. }))
        .collect()
}

/// The pane that the picker's last connection waits for.
fn connecting(plugin: &Palette) -> Option<PaneId> {
    plugin
        .connecting
        .last()
        .and_then(|connecting| connecting.pane)
}

#[test]
fn return_connects_in_a_new_tab_once_its_shell_shows_its_prompt() {
    let (mut host, mut plugin) = hosts_host(vec![peer("pi", "linux", true, true)], &["build"]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    let requests = submit(&mut host, &mut plugin);
    assert!(
        requests.iter().any(|request| matches!(
            request,
            Request::NewTab {
                window: WindowId(1),
                index: None,
                directory: None,
                ..
            }
        )),
        "{requests:?}"
    );
    assert!(plugin.open.is_none());
    let pane = connecting(&plugin).expect("the new tab's pane");
    assert_ne!(pane, PANE);
    // The new tab shows, its pane of the keyboard, as a new tab's.
    assert_eq!(host.keyboard(), Some(pane));
    // Its shell starts: no prompt yet, nothing typed.
    host.pane(pane).edited_line = None;
    host.take_done();
    for _ in 0..3 {
        host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    }
    assert!(host.take_done().is_empty());
    // Its prompt shows: the line runs there, once.
    host.pane(pane).edited_line = Some(String::new());
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(
        lines(host.take_done()),
        [Request::RunLine {
            pane,
            line: "ssh pi.tail1234.ts.net".to_owned(),
        }]
    );
    assert!(plugin.connecting.is_empty());
    assert_eq!(plugin.connect_timer, None);
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert!(host.take_done().is_empty());
    // A click on a config's host connects in a tab too, by its alias.
    run(&mut host, &mut plugin, HOSTS, Args::new());
    let requests = on_panel(
        &mut host,
        &mut plugin,
        LIST,
        UiEventKind::Activate { item: 1 },
    );
    assert!(
        requests
            .iter()
            .any(|request| matches!(request, Request::NewTab { .. })),
        "{requests:?}"
    );
    let pane = connecting(&plugin).unwrap();
    assert_eq!(host.keyboard(), Some(pane));
    host.pane(pane).edited_line = Some(String::new());
    host.take_done();
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(
        lines(host.take_done()),
        [Request::RunLine {
            pane,
            line: "ssh build".to_owned(),
        }]
    );
}

#[test]
fn option_return_connects_in_a_split_and_shift_return_in_a_new_window() {
    let (mut host, mut plugin) = hosts_host(Vec::new(), &["build"]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    let requests = submit_of(&mut host, &mut plugin, false, true);
    assert!(
        requests.iter().any(|request| matches!(
            request,
            Request::Split {
                pane: PANE,
                direction: SplitDirection::Horizontal,
                side: Side::Second,
                ..
            }
        )),
        "{requests:?}"
    );
    assert!(
        !requests
            .iter()
            .any(|request| matches!(request, Request::NewTab { .. }))
    );
    let split = connecting(&plugin).expect("the split's pane");
    // The split's new pane takes the keyboard, as a split's.
    assert_eq!(host.keyboard(), Some(split));
    host.pane(split).edited_line = Some(String::new());
    host.take_done();
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(
        lines(host.take_done()),
        [Request::RunLine {
            pane: split,
            line: "ssh build".to_owned(),
        }]
    );
    // Shift-Return: a new window, whose pane connects once it opens; the
    // focus back on the first pane, the window of the test stands for the
    // new one of a single pane.
    host.focus(Some(PANE));
    run(&mut host, &mut plugin, HOSTS, Args::new());
    let requests = submit_of(&mut host, &mut plugin, true, false);
    assert!(
        requests.contains(&Request::OpenWindow {
            directory: None,
            environment: Default::default(),
        }),
        "{requests:?}"
    );
    assert_eq!(plugin.connecting.len(), 1);
    assert_eq!(connecting(&plugin), None);
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    host.post(Event::Workspace(WorkspaceEvent::WindowOpened {
        window: WindowId(1),
    }));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(connecting(&plugin), Some(PANE));
    host.pane(PANE).edited_line = Some(String::new());
    host.take_done();
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(
        lines(host.take_done()),
        [Request::RunLine {
            pane: PANE,
            line: "ssh build".to_owned(),
        }]
    );
    // A window opened of none of its: no pane connects.
    host.post(Event::Workspace(WorkspaceEvent::WindowOpened {
        window: WindowId(1),
    }));
    host.deliver(&mut plugin).unwrap();
    assert!(plugin.connecting.is_empty());
}

#[test]
fn a_window_that_opens_late_has_its_whole_wait_for_its_prompt_and_a_tab_keeps_its_pane() {
    let (mut host, mut plugin) = hosts_host(Vec::new(), &["build", "web"]);
    // A tab that waits for its prompt.
    run(&mut host, &mut plugin, HOSTS, Args::new());
    submit(&mut host, &mut plugin);
    let tab = connecting(&plugin).unwrap();
    host.pane(tab).edited_line = Some("typing".to_owned());
    // A window, which opens as its wait nears its end.
    run(&mut host, &mut plugin, HOSTS, Args::new());
    typed(&mut host, &mut plugin, "web");
    submit_of(&mut host, &mut plugin, true, false);
    for _ in 1..PROMPT_LOOKS - 1 {
        host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    }
    host.post(Event::Workspace(WorkspaceEvent::WindowOpened {
        window: WindowId(1),
    }));
    host.deliver(&mut plugin).unwrap();
    // The tab keeps its pane, the window's takes the new window's.
    assert_eq!(plugin.connecting[0].pane, Some(tab));
    assert_eq!(plugin.connecting[1].pane, Some(PANE));
    host.pane(PANE).edited_line = None;
    host.take_done();
    for _ in 0..3 {
        host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    }
    assert!(lines(host.take_done()).is_empty());
    host.pane(PANE).edited_line = Some(String::new());
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(
        lines(host.take_done()),
        [Request::RunLine {
            pane: PANE,
            line: "ssh web".to_owned(),
        }]
    );
}

#[test]
fn a_shell_of_no_prompt_has_the_line_typed_ahead_once_its_wait_ends() {
    let (mut host, mut plugin) = hosts_host(Vec::new(), &["build", "web"]);
    // A shell that marks no prompt: typed ahead past the wait, once.
    run(&mut host, &mut plugin, HOSTS, Args::new());
    submit(&mut host, &mut plugin);
    let quiet = connecting(&plugin).unwrap();
    host.pane(quiet).edited_line = None;
    // One whose line the user began: nothing typed into it.
    run(&mut host, &mut plugin, HOSTS, Args::new());
    typed(&mut host, &mut plugin, "web");
    submit(&mut host, &mut plugin);
    let typing = connecting(&plugin).unwrap();
    host.pane(typing).edited_line = Some("ls".to_owned());
    // A window that never opens: forgotten.
    run(&mut host, &mut plugin, HOSTS, Args::new());
    submit_of(&mut host, &mut plugin, true, false);
    assert_eq!(plugin.connecting.len(), 3);
    host.take_done();
    for _ in 1..PROMPT_LOOKS {
        host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    }
    assert!(host.take_done().is_empty());
    assert_eq!(plugin.connecting.len(), 3);
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(
        lines(host.take_done()),
        [Request::SendText {
            pane: quiet,
            text: "ssh build\r".to_owned(),
        }]
    );
    assert!(plugin.connecting.is_empty());
    assert_eq!(plugin.connect_timer, None);
    // The window that opens after is none of its.
    host.post(Event::Workspace(WorkspaceEvent::WindowOpened {
        window: WindowId(1),
    }));
    host.deliver(&mut plugin).unwrap();
    host.advance(PROMPT_AGAIN).deliver(&mut plugin).unwrap();
    assert!(host.take_done().is_empty());
}

#[test]
fn the_hosts_picker_asks_for_the_tailnet_again_until_tailscale_s_state_is_known() {
    let (mut host, mut plugin) = hosts_host(Vec::new(), &[]);
    host.set_tailnet(Tailnet::default());
    run(&mut host, &mut plugin, HOSTS, Args::new());
    assert!(plugin.hosts_timer.is_some());
    assert_eq!(
        none_line(&mut host, &mut plugin).as_deref(),
        Some("Looking for hosts…")
    );
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(host.take_reads().contains(&Request::TailnetHosts));
    // Tailscale stopped: no host, and the line tells it.
    host.set_tailnet(Tailnet {
        state: TailnetState::Stopped,
        ..Tailnet::default()
    });
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(
        none_line(&mut host, &mut plugin).as_deref(),
        Some("No hosts: Tailscale is stopped")
    );
    // Of no host of the ssh config yet, it asks again for those alone.
    assert!(plugin.hosts_timer.is_some());
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    let reads = host.take_reads();
    assert!(reads.contains(&Request::SshHosts), "{reads:?}");
    assert!(!reads.contains(&Request::TailnetHosts), "{reads:?}");
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    host.set_tailnet(Tailnet::default());
    host.set_ssh_hosts(&["build"]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(host.take_reads().contains(&Request::TailnetHosts));
    // The host's look ends: its hosts, of the text as typed, and no more
    // asks.
    typed(&mut host, &mut plugin, "p");
    host.set_tailnet(Tailnet {
        state: TailnetState::Running,
        this: None,
        hosts: vec![
            peer("pi", "linux", true, true),
            peer("mac", "macOS", true, false),
        ],
    });
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    let titles: Vec<String> = rows(&mut host, &mut plugin)
        .into_iter()
        .map(|row| row[1].clone())
        .collect();
    assert_eq!(titles, ["pi"]);
    assert_eq!(plugin.hosts_timer, None);
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(!host.take_reads().contains(&Request::TailnetHosts));
    // Of a state that stays unknown, it stops after its asks.
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    host.set_tailnet(Tailnet::default());
    run(&mut host, &mut plugin, HOSTS, Args::new());
    for _ in 0..HOSTS_ASKS {
        host.take_reads();
        host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
        assert!(host.take_reads().contains(&Request::TailnetHosts));
    }
    assert_eq!(plugin.hosts_timer, None);
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(!host.take_reads().contains(&Request::TailnetHosts));
    // Closed while it asks, it asks no more.
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    run(&mut host, &mut plugin, HOSTS, Args::new());
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert_eq!(plugin.hosts_timer, None);
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(!host.take_reads().contains(&Request::TailnetHosts));
}

#[test]
fn the_hosts_picker_asks_no_more_of_a_tailnet_known_as_it_opens() {
    let (mut host, mut plugin) = hosts_host(vec![peer("pi", "linux", true, true)], &["build"]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    assert_eq!(plugin.hosts_timer, None);
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    assert!(!host.take_reads().contains(&Request::TailnetHosts));
}

#[test]
fn the_hosts_picker_takes_the_ssh_config_s_hosts_as_their_read_ends() {
    // As the host reads a config that is slow to come, of no host at first.
    let (mut host, mut plugin) = hosts_host(vec![peer("pi", "linux", true, true)], &[]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    assert!(plugin.hosts_timer.is_some());
    host.take_reads();
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    // The tailnet known, Tailscale's command line runs no more for it.
    let reads = host.take_reads();
    assert!(reads.contains(&Request::SshHosts), "{reads:?}");
    assert!(!reads.contains(&Request::TailnetHosts), "{reads:?}");
    host.set_ssh_hosts(&["build", "nas"]);
    host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
    let titles: Vec<String> = rows(&mut host, &mut plugin)
        .into_iter()
        .map(|row| row[1].clone())
        .collect();
    assert_eq!(titles, ["pi", "build", "nas"]);
    assert_eq!(plugin.hosts_timer, None);
    // Of a config of no host, it stops after its asks.
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    host.set_ssh_hosts(&[]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    for _ in 0..HOSTS_ASKS {
        host.take_reads();
        host.advance(HOSTS_AGAIN).deliver(&mut plugin).unwrap();
        assert!(host.take_reads().contains(&Request::SshHosts));
    }
    assert_eq!(plugin.hosts_timer, None);
}

#[test]
fn the_hosts_picker_opened_again_shows_the_ssh_config_s_hosts_of_now() {
    let titles = |host: &mut FakeHost, plugin: &mut Palette| -> Vec<String> {
        rows(host, plugin)
            .into_iter()
            .map(|row| row[1].clone())
            .collect()
    };
    let (mut host, mut plugin) = hosts_host(Vec::new(), &["build", "nas"]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    assert_eq!(titles(&mut host, &mut plugin), ["build", "nas"]);
    // The config edited while the picker is closed: a host added, another
    // removed, as its next opening shows.
    host.close_panel(&PanelId::from(PANEL));
    host.deliver(&mut plugin).unwrap();
    host.set_ssh_hosts(&["build", "web"]);
    run(&mut host, &mut plugin, HOSTS, Args::new());
    assert_eq!(titles(&mut host, &mut plugin), ["build", "web"]);
}

#[test]
fn the_line_of_no_host_tells_tailscale_s_state() {
    for (state, line) in [
        (TailnetState::Unknown, "Looking for hosts…"),
        (TailnetState::Running, "No hosts"),
        (TailnetState::Missing, "No hosts"),
        (TailnetState::Stopped, "No hosts: Tailscale is stopped"),
        (TailnetState::LoggedOut, "No hosts: Tailscale is logged out"),
        (TailnetState::Failed, "No hosts: Tailscale didn't answer"),
    ] {
        let (mut host, mut plugin) = hosts_host(Vec::new(), &[]);
        host.set_tailnet(Tailnet {
            state,
            ..Tailnet::default()
        });
        run(&mut host, &mut plugin, HOSTS, Args::new());
        assert_eq!(
            none_line(&mut host, &mut plugin).as_deref(),
            Some(line),
            "{state:?}"
        );
    }
    // The config's hosts show whatever Tailscale's state.
    let (mut host, mut plugin) = hosts_host(Vec::new(), &["build"]);
    host.set_tailnet(Tailnet {
        state: TailnetState::Stopped,
        ..Tailnet::default()
    });
    run(&mut host, &mut plugin, HOSTS, Args::new());
    assert_eq!(rows(&mut host, &mut plugin).len(), 1);
    assert_eq!(none_line(&mut host, &mut plugin), None);
}

#[test]
fn the_hosts_picker_s_texts_are_the_catalogs() {
    let (mut host, mut plugin) = hosts_host(Vec::new(), &[]);
    let mut seen = peer("nas", "linux", false, false);
    seen.last_seen = Some(NOW - 120_000);
    host.set_tailnet(Tailnet {
        state: TailnetState::Running,
        this: None,
        hosts: vec![seen],
    });
    host.set_message("palette-host-tailnet", &[], Some("Rete"));
    host.set_message(
        "palette-host-seen",
        &[("ago", Data::Text("2 min".to_owned()))],
        Some("Visto 2 min fa"),
    );
    run(&mut host, &mut plugin, HOSTS, Args::new());
    assert_eq!(rows(&mut host, &mut plugin)[0][2], "Rete · Visto 2 min fa");
}
