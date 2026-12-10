//! The plugin against the SDK's fake host, which records what it does and
//! keeps the tabs' layouts as its writes change them.

use lokyr_plugin_sdk::fake::FakeHost;
use lokyr_plugin_sdk::host::{Layout, TabId};
use lokyr_plugin_sdk::message::{Effect, Request};

use lokyr_plugin_sdk::ui::UiEvent;
use lokyr_plugin_sdk::view::{Key, Kind as NodeKind, UiEventKind};

use super::*;
use crate::geometry::Towards;

/// The plugin's name, as its calls give it.
const NAME: &str = "lokyr/splits";

/// The tab of the tests.
const TAB: TabId = TabId(1);

/// The app's commands that a card's More menu runs, of their capabilities.
fn app_commands() -> Vec<Command> {
    [
        (FLOAT_PANE, "Float Pane", vec![Capability::WorkspaceWrite]),
        (
            LEAVE_BROADCAST,
            "Leave Broadcast",
            vec![Capability::WorkspaceWrite, Capability::PtyWrite],
        ),
        (
            JOIN_BROADCAST,
            "Join Broadcast",
            vec![Capability::WorkspaceWrite, Capability::PtyWrite],
        ),
        (
            READ_ONLY_PANE,
            "Read-Only",
            vec![Capability::WorkspaceWrite, Capability::PtyWrite],
        ),
    ]
    .into_iter()
    .map(|(name, title, capabilities)| Command {
        name: name.to_owned(),
        title: title.to_owned(),
        category: Category::Panes,
        capabilities,
        params: Vec::new(),
        when: None,
    })
    .collect()
}

/// A host of one window of one tab of pane 1, which has the keyboard, and
/// the plugin, activated.
fn host() -> (FakeHost, Splits) {
    let mut host = FakeHost::new(NAME)
        .with_manifest(crate::MANIFEST)
        .with_commands(app_commands());
    host.pane(PaneId(1)).tab = TAB;
    host.focus(Some(PaneId(1)));
    let mut plugin = Splits::default();
    host.activate(&mut plugin).unwrap();
    (host, plugin)
}

/// Runs `name` of `args`, and returns the writes that it made.
fn run(host: &mut FakeHost, plugin: &mut Splits, name: &str, args: Args) -> Vec<Request> {
    host.take_done();
    host.command(plugin, name, args).unwrap();
    host.take_done()
        .into_iter()
        .filter(|request| request.effect() == Effect::Write)
        .collect()
}

/// The arguments of a direction, and of `cells` cells, if given.
fn towards(direction: &str, cells: Option<i64>) -> Args {
    let mut args = Args::from([("direction".to_owned(), Value::String(direction.to_owned()))]);
    if let Some(cells) = cells {
        args.insert("cells".to_owned(), Value::Integer(cells));
    }
    args
}

/// The tab's layout, as the host keeps it.
fn layout(host: &mut FakeHost, _: &mut Splits) -> Layout {
    host.tab_layout(TAB).expect("the tab")
}

/// The pane that has the keyboard, as the host keeps it.
fn focused(host: &mut FakeHost, _: &mut Splits) -> PaneId {
    host.keyboard().expect("a pane with the keyboard")
}

/// A tab of three panes, 1 on the left, and 2 over 3 on the right, made by
/// the plugin's splits, 3 of the keyboard.
fn three() -> (FakeHost, Splits, [PaneId; 3]) {
    let (mut host, mut plugin) = host();
    run(&mut host, &mut plugin, SPLIT, towards("right", None));
    let second = focused(&mut host, &mut plugin);
    run(&mut host, &mut plugin, SPLIT, towards("down", None));
    let third = focused(&mut host, &mut plugin);
    (host, plugin, [PaneId(1), second, third])
}

#[test]
fn the_commands_register_with_their_parameters_and_their_titles() {
    let (host, _) = host();
    let registered: Vec<(&str, Vec<&str>)> = host
        .commands()
        .iter()
        .map(|command| {
            assert_eq!(command.category, Category::Panes);
            (
                command.name.as_str(),
                command
                    .params
                    .iter()
                    .map(|param| param.name.as_str())
                    .collect(),
            )
        })
        .collect();
    assert_eq!(
        registered,
        [
            (SPLIT, vec!["direction"]),
            (FOCUS, vec!["direction"]),
            (FOCUS_NEXT, vec![]),
            (FOCUS_PREV, vec![]),
            (RESIZE, vec!["direction", "cells"]),
            (ZOOM, vec![]),
            (EQUALIZE, vec![]),
            (SWAP, vec!["direction"]),
            (MOVE_TO_TAB, vec![]),
            (MOVE_TO_WINDOW, vec![]),
            (CLOSE, vec![]),
        ]
    );
    // Every title in both languages, the items' too.
    for (_, catalog) in CATALOGS {
        for (name, ..) in COMMANDS {
            let message = format!("command-{} =", name.replace('.', "-"));
            assert!(catalog.contains(&message), "{message}");
        }
        for (.., title, submenu) in ITEMS {
            if let Some(title) = title {
                assert!(catalog.contains(&format!("{title} =")), "{title}");
            }
            assert!(catalog.contains(&format!("{submenu} =")), "{submenu}");
        }
    }
}

#[test]
fn the_menus_items_split_select_and_act_in_their_submenus_and_the_context_moves_and_closes() {
    let (host, _) = host();
    type Item<'a> = (
        MenuPlace,
        &'a str,
        Option<&'a Value>,
        Option<&'a str>,
        Option<&'a str>,
    );
    let items: Vec<Item<'_>> = host
        .menu_items()
        .iter()
        .map(|item| {
            (
                item.place,
                item.command.as_str(),
                item.args.get("direction"),
                item.title.as_deref(),
                item.submenu.as_deref(),
            )
        })
        .collect();
    let to = |name: &str| Value::String(name.to_owned());
    let (right, left, down, up) = (to("right"), to("left"), to("down"), to("up"));
    let (split, pane) = (Some("menu-split"), Some("menu-pane"));
    // The Shell menu's splits in a submenu, its panes' commands in
    // another, the app's Read-Only among them; the context menu's in one,
    // whose Read-Only is the app's own.
    assert_eq!(
        items,
        [
            (BAR, SPLIT, Some(&right), Some("menu-split-right"), split),
            (BAR, SPLIT, Some(&left), Some("menu-split-left"), split),
            (BAR, SPLIT, Some(&down), Some("menu-split-down"), split),
            (BAR, SPLIT, Some(&up), Some("menu-split-up"), split),
            (BAR, FOCUS_NEXT, None, None, pane),
            (BAR, FOCUS_PREV, None, None, pane),
            (BAR, FOCUS, Some(&left), Some("menu-select-left"), pane),
            (BAR, FOCUS, Some(&right), Some("menu-select-right"), pane),
            (BAR, FOCUS, Some(&up), Some("menu-select-up"), pane),
            (BAR, FOCUS, Some(&down), Some("menu-select-down"), pane),
            (BAR, ZOOM, None, None, pane),
            (BAR, EQUALIZE, None, None, pane),
            (BAR, MOVE_TO_TAB, None, None, pane),
            (BAR, MOVE_TO_WINDOW, None, None, pane),
            (BAR, READ_ONLY_PANE, None, None, pane),
            (BAR, CLOSE, None, None, pane),
            (CONTEXT, SPLIT, Some(&right), Some("menu-split-right"), pane),
            (CONTEXT, SPLIT, Some(&left), Some("menu-split-left"), pane),
            (CONTEXT, SPLIT, Some(&down), Some("menu-split-down"), pane),
            (CONTEXT, SPLIT, Some(&up), Some("menu-split-up"), pane),
            (CONTEXT, MOVE_TO_TAB, None, None, pane),
            (CONTEXT, MOVE_TO_WINDOW, None, None, pane),
            (CONTEXT, CLOSE, None, None, pane),
        ]
    );
}

#[test]
fn a_split_left_or_up_puts_the_new_pane_first() {
    let (mut host, mut plugin) = host();
    run(&mut host, &mut plugin, SPLIT, towards("left", None));
    let second = focused(&mut host, &mut plugin);
    run(&mut host, &mut plugin, SPLIT, towards("up", None));
    let third = focused(&mut host, &mut plugin);
    assert_eq!(
        layout(&mut host, &mut plugin),
        Layout::Split {
            direction: Lie::Horizontal,
            ratio: None,
            first: Box::new(Layout::Split {
                direction: Lie::Vertical,
                ratio: None,
                first: Box::new(Layout::Pane(third)),
                second: Box::new(Layout::Pane(second)),
            }),
            second: Box::new(Layout::Pane(PaneId(1))),
        }
    );
}

#[test]
fn close_pane_closes_the_focused_pane_of_a_tab_of_more_than_one() {
    let (mut host, mut plugin, [.., third]) = three();
    assert_eq!(
        run(&mut host, &mut plugin, CLOSE, Args::new()),
        [Request::ClosePane {
            pane: third,
            ask: true,
        }]
    );
    let (mut host, mut plugin) = self::host();
    assert_eq!(run(&mut host, &mut plugin, CLOSE, Args::new()), []);
}

#[test]
fn a_command_applies_where_it_would_change_the_tab() {
    let (mut host, mut plugin) = host();
    let applies = |host: &mut FakeHost, plugin: &mut Splits, name: &str, args: Args| {
        host.applies(plugin, name, &args)
    };
    // A pane alone: a split, a resize, nothing else.
    assert!(applies(&mut host, &mut plugin, SPLIT, towards("up", None)));
    assert!(applies(&mut host, &mut plugin, RESIZE, towards("up", None)));
    for name in [
        FOCUS_NEXT,
        FOCUS_PREV,
        ZOOM,
        EQUALIZE,
        MOVE_TO_TAB,
        MOVE_TO_WINDOW,
        CLOSE,
    ] {
        assert!(
            !applies(&mut host, &mut plugin, name, Args::new()),
            "{name}"
        );
    }
    assert!(!applies(
        &mut host,
        &mut plugin,
        FOCUS,
        towards("left", None)
    ));
    // 1 on the left, 2 over 3 on the right, 3 of the keyboard.
    let (mut host, mut plugin, _) = three();
    for name in [
        FOCUS_NEXT,
        FOCUS_PREV,
        ZOOM,
        EQUALIZE,
        MOVE_TO_TAB,
        MOVE_TO_WINDOW,
        CLOSE,
    ] {
        assert!(applies(&mut host, &mut plugin, name, Args::new()), "{name}");
    }
    assert!(applies(
        &mut host,
        &mut plugin,
        FOCUS,
        towards("left", None)
    ));
    assert!(applies(&mut host, &mut plugin, SWAP, towards("up", None)));
    assert!(!applies(
        &mut host,
        &mut plugin,
        FOCUS,
        towards("right", None)
    ));
    assert!(!applies(
        &mut host,
        &mut plugin,
        SWAP,
        towards("down", None)
    ));
    // Zoomed, nothing beside, nor a next pane; the zoom ends.
    run(&mut host, &mut plugin, ZOOM, Args::new());
    assert!(!applies(
        &mut host,
        &mut plugin,
        FOCUS,
        towards("left", None)
    ));
    assert!(!applies(&mut host, &mut plugin, FOCUS_NEXT, Args::new()));
    assert!(applies(&mut host, &mut plugin, ZOOM, Args::new()));
}

#[test]
fn a_split_right_or_down_gives_the_new_pane_the_keyboard() {
    let (mut host, mut plugin, [first, second, third]) = three();
    assert_eq!(
        layout(&mut host, &mut plugin),
        Layout::Split {
            direction: Lie::Horizontal,
            ratio: None,
            first: Box::new(Layout::Pane(first)),
            second: Box::new(Layout::Split {
                direction: Lie::Vertical,
                ratio: None,
                first: Box::new(Layout::Pane(second)),
                second: Box::new(Layout::Pane(third)),
            }),
        }
    );
    assert_eq!(focused(&mut host, &mut plugin), third);
    // Of no direction, which the host's registry refuses first.
    let error = host.command(&mut plugin, SPLIT, Args::new()).unwrap_err();
    assert_eq!(error.code, Code::Failed);
}

#[test]
fn the_keyboard_goes_to_the_pane_beside_it_or_to_the_next_round_the_tab() {
    let (mut host, mut plugin, [first, second, third]) = three();
    // From 3, at the bottom right: up to 2, left to 1, none down or right.
    let mut goes = |host: &mut FakeHost, direction: &str| {
        run(host, &mut plugin, FOCUS, towards(direction, None))
    };
    assert_eq!(goes(&mut host, "down"), []);
    assert_eq!(goes(&mut host, "right"), []);
    assert_eq!(goes(&mut host, "up"), [Request::FocusPane(second)]);
    assert_eq!(goes(&mut host, "left"), [Request::FocusPane(first)]);
    // From 1, right to the one of the most room shared, the first of a tie.
    assert_eq!(goes(&mut host, "right"), [Request::FocusPane(second)]);
    // Next and previous, round.
    assert_eq!(
        run(&mut host, &mut plugin, FOCUS_NEXT, Args::new()),
        [Request::FocusPane(third)]
    );
    assert_eq!(
        run(&mut host, &mut plugin, FOCUS_NEXT, Args::new()),
        [Request::FocusPane(first)]
    );
    assert_eq!(
        run(&mut host, &mut plugin, FOCUS_PREV, Args::new()),
        [Request::FocusPane(third)]
    );
    // A pane alone goes nowhere.
    let (mut host, mut plugin) = self::host();
    assert_eq!(run(&mut host, &mut plugin, FOCUS_NEXT, Args::new()), []);
    assert_eq!(
        run(&mut host, &mut plugin, FOCUS, towards("left", None)),
        []
    );
}

#[test]
fn a_resize_moves_the_divider_by_cells_of_its_split_s_room() {
    let (mut host, mut plugin, [first, second, third]) = three();
    // 3 is 40 columns of the half on the right, a split of 80 columns: 4
    // cells right move the divider on its left, as it has none on its
    // right, a twentieth.
    for pane in [first, second, third] {
        host.pane(pane).grid = (40, 12);
    }
    assert_eq!(
        run(&mut host, &mut plugin, RESIZE, towards("right", Some(4))),
        [Request::ResizePane {
            pane: third,
            edge: Edge::Left,
            by: 0.05,
        }]
    );
    // Up: the divider over it, 12 rows of the right half's 24, one cell.
    assert_eq!(
        run(&mut host, &mut plugin, RESIZE, towards("up", None)),
        [Request::ResizePane {
            pane: third,
            edge: Edge::Top,
            by: -1.0 / 24.0,
        }]
    );
    // From 1, left: the divider on its right, which it has.
    run(&mut host, &mut plugin, FOCUS, towards("left", None));
    let moves = run(&mut host, &mut plugin, RESIZE, towards("left", Some(2)));
    assert_eq!(
        moves,
        [Request::ResizePane {
            pane: first,
            edge: Edge::Right,
            by: -0.025,
        }]
    );
    // Of no divider along it, nothing.
    assert_eq!(run(&mut host, &mut plugin, RESIZE, towards("up", None)), []);
}

#[test]
fn a_zoom_toggles_and_equalize_swap_and_moves_change_the_tab() {
    let (mut host, mut plugin, [first, second, third]) = three();
    assert_eq!(
        run(&mut host, &mut plugin, ZOOM, Args::new()),
        [Request::Zoom {
            tab: TAB,
            pane: Some(third),
        }]
    );
    // Zoomed, the keyboard goes nowhere, by direction, to the next or to
    // the previous pane, and the zoom ends.
    assert_eq!(run(&mut host, &mut plugin, FOCUS, towards("up", None)), []);
    assert_eq!(run(&mut host, &mut plugin, FOCUS_NEXT, Args::new()), []);
    assert_eq!(run(&mut host, &mut plugin, FOCUS_PREV, Args::new()), []);
    assert_eq!(
        run(&mut host, &mut plugin, ZOOM, Args::new()),
        [Request::Zoom {
            tab: TAB,
            pane: None,
        }]
    );
    assert_eq!(
        run(&mut host, &mut plugin, EQUALIZE, Args::new()),
        [Request::Equalize(TAB)]
    );
    assert_eq!(
        run(&mut host, &mut plugin, SWAP, towards("up", None)),
        [Request::SwapPanes {
            pane: third,
            with: second,
        }]
    );
    let rooms = crate::geometry::rects(&layout(&mut host, &mut plugin));
    assert_eq!(
        rooms.iter().map(|&(pane, _)| pane).collect::<Vec<_>>(),
        [first, third, second]
    );
    assert_eq!(
        crate::geometry::beside(&rooms, third, Towards::Down),
        Some(second)
    );
    let window = host.pane(third).window;
    assert_eq!(
        run(&mut host, &mut plugin, MOVE_TO_TAB, Args::new()),
        [Request::PaneToNewTab {
            pane: third,
            window,
            index: 1,
        }]
    );
    // A pane alone in its window's one tab moves nowhere.
    let (mut host, mut plugin) = self::host();
    assert_eq!(run(&mut host, &mut plugin, MOVE_TO_TAB, Args::new()), []);
    assert_eq!(run(&mut host, &mut plugin, MOVE_TO_WINDOW, Args::new()), []);
    assert_eq!(run(&mut host, &mut plugin, ZOOM, Args::new()), []);
}

#[test]
fn a_tab_s_rooms_follow_its_splits_ratios_and_their_panes() {
    // 1 on the left, then 2 over 3, then 4 beside them, by their panes'
    // shares; then a ratio of the user's.
    let leaf = |id| Box::new(Layout::Pane(PaneId(id)));
    let column = Layout::Split {
        direction: Lie::Vertical,
        ratio: None,
        first: leaf(2),
        second: leaf(3),
    };
    let layout = Layout::Split {
        direction: Lie::Horizontal,
        ratio: None,
        first: leaf(1),
        second: Box::new(Layout::Split {
            direction: Lie::Horizontal,
            ratio: None,
            first: Box::new(column),
            second: leaf(4),
        }),
    };
    let rooms = crate::geometry::rects(&layout);
    let widths: Vec<f64> = rooms.iter().map(|(_, room)| room.width).collect();
    assert!(
        widths
            .iter()
            .zip([1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0, 1.0 / 3.0])
            .all(|(width, wanted)| (width - wanted).abs() < 1e-9),
        "{widths:?}"
    );
    assert_eq!(
        crate::geometry::beside(&rooms, PaneId(4), Towards::Left),
        Some(PaneId(2))
    );
    let width = crate::geometry::split_of(&layout, PaneId(3), Edge::Right).map(|room| room.width);
    assert!(
        width.is_some_and(|width| (width - 2.0 / 3.0).abs() < 1e-9),
        "{width:?}"
    );
    assert_eq!(
        crate::geometry::split_of(&layout, PaneId(4), Edge::Right),
        None
    );
}

/// The config of `pairs`.
fn config(pairs: &[(&str, Data)]) -> Data {
    Data::Map(
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone()))
            .collect(),
    )
}

#[test]
fn the_config_gives_the_panes_look_fades_them_and_has_the_keyboard_follow_the_pointer() {
    use lokyr_plugin_sdk::host::PaneLook;
    // Of the defaults: a fade of 0.15, the keyboard where the clicks put it.
    let (host, _) = host();
    assert_eq!(host.pane_looks(), (0.15, false));
    // Of the config's, at a start, and as it changes.
    let mut host = FakeHost::new(NAME)
        .with_manifest(crate::MANIFEST)
        .with_commands(app_commands());
    host.pane(PaneId(1)).tab = TAB;
    host.set_config(config(&[
        ("dim-inactive", Data::Number(0.3)),
        ("focus-follows-mouse", Data::Boolean(true)),
    ]));
    let mut plugin = Splits::default();
    host.activate(&mut plugin).unwrap();
    assert_eq!(host.pane_looks(), (0.3, true));
    assert_eq!(host.pane_look(), PaneLook::Cards);
    host.set_config(config(&[
        ("dim-inactive", Data::Integer(0)),
        ("look", Data::Text("plain".to_owned())),
    ]));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(host.pane_looks(), (0.0, false));
    assert_eq!(host.pane_look(), PaneLook::Plain);
    host.set_config(config(&[]));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(host.pane_look(), PaneLook::Cards);
}

#[test]
fn each_pane_of_a_tab_of_splits_shows_its_title_while_the_config_asks() {
    use lokyr_plugin_sdk::ui::ViewId;
    let (mut host, mut plugin, [first, second, _]) = three();
    host.pane(first).title = Some("vim".to_owned());
    let header = |host: &mut FakeHost, plugin: &mut Splits, pane| {
        host.render(plugin, &ViewId::PaneHeader(pane))
    };
    // Of the plain look, none by default.
    host.set_config(config(&[("look", Data::Text("plain".to_owned()))]));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(header(&mut host, &mut plugin, first), None);
    host.set_config(config(&[
        ("look", Data::Text("plain".to_owned())),
        ("pane-titles", Data::Boolean(true)),
    ]));
    host.deliver(&mut plugin).unwrap();
    // Its title, faint but in the pane of the keyboard, the third; none of
    // a pane whose program set none.
    assert_eq!(
        header(&mut host, &mut plugin, first),
        Some(title_header("vim", false))
    );
    assert_eq!(
        header(&mut host, &mut plugin, second),
        Some(title_header("", false))
    );
    // The keyboard there, and a title's change, render it again.
    host.take_done();
    host.focus(Some(first));
    host.post(Event::Workspace(WorkspaceEvent::PaneFocused {
        pane: first,
        tab: TAB,
    }));
    host.deliver(&mut plugin).unwrap();
    let rendered: Vec<Request> = host
        .take_done()
        .into_iter()
        .filter(|request| matches!(request, Request::RequestRender(_)))
        .collect();
    assert_eq!(
        rendered,
        [Request::RequestRender(ViewId::PaneHeader(first))]
    );
    assert_eq!(
        header(&mut host, &mut plugin, first),
        Some(title_header("vim", true))
    );
    // A tab of one pane, or a zoomed one, has none.
    let (mut single, mut plugin) = self::host();
    single.set_config(config(&[
        ("look", Data::Text("plain".to_owned())),
        ("pane-titles", Data::Boolean(true)),
    ]));
    single.deliver(&mut plugin).unwrap();
    assert_eq!(header(&mut single, &mut plugin, PaneId(1)), None);
}

/// A click on the node of `key` of `view`.
/// An AI agent of `name` that works in `pane`, of the tab of the tests.
fn agent(pane: PaneId, name: &str) -> lokyr_plugin_sdk::host::AgentInfo {
    lokyr_plugin_sdk::host::AgentInfo {
        pane,
        tab: TAB,
        window: lokyr_plugin_sdk::host::WindowId(1),
        name: name.to_owned(),
        state: None,
        message: None,
        kind: None,
        since: 0,
    }
}

fn click(view: lokyr_plugin_sdk::ui::ViewId, key: &str) -> UiEvent {
    UiEvent {
        view,
        key: Key::from(key),
        kind: UiEventKind::Click,
    }
}

#[test]
fn each_card_shows_its_header_and_the_keyboard_s_its_buttons() {
    use lokyr_plugin_sdk::ui::ViewId;
    let (mut host, mut plugin, [first, second, third]) = three();
    host.set_session_folders(lokyr_plugin_sdk::host::SessionFolders {
        home: Some("/Users/me".to_owned()),
        ..Default::default()
    });
    let pane = host.pane(first);
    pane.title = Some("Review the charts".to_owned());
    pane.program = Some("claude".to_owned());
    pane.directory = Some("/Users/me/src/rust/lokyr".to_owned());
    host.pane(second).program = Some("cargo".to_owned());
    host.set_agents(vec![agent(first, "claude")]);
    let header = |host: &mut FakeHost, plugin: &mut Splits, pane| {
        host.render(plugin, &ViewId::PaneHeader(pane))
    };
    let texts = HeaderTexts::default();
    // The first's title of its program's, its folder shortened, its icon an
    // agent's, of no buttons as the third has the keyboard; the second's of
    // its program's name and icon, of no folder.
    assert_eq!(
        header(&mut host, &mut plugin, first),
        Some(card_header(
            &CardTitle {
                icon: "claude".to_owned(),
                title: "Review the charts".to_owned(),
                folder: Some("~/…/lokyr".to_owned()),
            },
            false,
            &texts
        ))
    );
    let second_title = CardTitle {
        icon: "rust".to_owned(),
        title: "cargo".to_owned(),
        folder: None,
    };
    assert_eq!(
        header(&mut host, &mut plugin, second),
        Some(card_header(&second_title, false, &texts))
    );
    // The third's, of the keyboard: of its buttons, each of its tooltip and
    // its label.
    let shown = header(&mut host, &mut plugin, third).unwrap();
    let buttons: Vec<(String, Option<String>, Option<String>)> = shown.children[1..]
        .iter()
        .map(|button| {
            (
                button.key.as_ref().unwrap().0.clone(),
                button.tooltip.clone(),
                button.label.clone(),
            )
        })
        .collect();
    let wanted = [
        ("split-right", "Split Right"),
        ("split-down", "Split Down"),
        ("zoom", "Zoom Pane"),
        ("more", "More"),
        ("close", "Close Pane"),
    ];
    assert_eq!(buttons.len(), wanted.len());
    for ((key, tooltip, label), (want, text)) in buttons.iter().zip(wanted) {
        assert_eq!(key, want);
        assert_eq!(tooltip.as_deref(), Some(text));
        assert_eq!(label.as_deref(), Some(text));
    }
    // A click on the second's header gives it the keyboard.
    host.take_done();
    host.ui_event(&mut plugin, &click(ViewId::PaneHeader(second), "header"))
        .unwrap();
    assert!(host.take_done().contains(&Request::FocusPane(second)));
    // A tab of one pane, or a zoomed one, has none.
    let (mut single, mut plugin) = self::host();
    assert_eq!(header(&mut single, &mut plugin, PaneId(1)), None);
    let (mut zoomed, mut plugin, [first, ..]) = three();
    run(&mut zoomed, &mut plugin, ZOOM, Args::new());
    assert_eq!(header(&mut zoomed, &mut plugin, first), None);
}

#[test]
fn a_card_s_title_and_folder_hold_no_hidden_character_and_a_header_s_room() {
    let label = PaneLabel {
        program: Some("vim".to_owned()),
        title: Some(format!("a\u{202E}b\u{200B}c{}", "x".repeat(1000))),
        folder: Some("~/src/ev\u{202E}il".to_owned()),
        host: None,
        ssh_host: None,
    };
    let shown = CardTitle::of(&label, "vim");
    assert!(shown.title.starts_with("abcx"), "{}", shown.title);
    assert_eq!(shown.title.chars().count(), 256);
    assert_eq!(shown.folder.as_deref(), Some("~/…/evil"));
    // A folder on another machine after its name, of none of them either.
    let remote = PaneLabel {
        program: Some("ssh".to_owned()),
        title: None,
        folder: Some("/home/me/src".to_owned()),
        host: Some("b\u{202E}ox".to_owned()),
        ssh_host: None,
    };
    let shown = CardTitle::of(&remote, "ssh");
    assert_eq!(shown.title, "ssh");
    assert_eq!(shown.folder.as_deref(), Some("box: /…/src"));
}

#[test]
fn a_floating_pane_takes_no_card_s_header_nor_counts_among_the_split_panes() {
    use lokyr_plugin_sdk::host::{FloatingPane, FloatingPanes};
    use lokyr_plugin_sdk::ui::ViewId;
    // A tab of one split pane and a floating pane over it, which the tab's
    // panes list too, as the host's do: neither of a header.
    let (mut host, mut plugin) = host();
    let over = PaneId(9);
    host.pane(over).tab = TAB;
    let floating = |pane| FloatingPanes {
        shown: true,
        panes: vec![FloatingPane {
            pane,
            x: 0.25,
            y: 0.25,
            width: 0.5,
            height: 0.5,
        }],
    };
    host.set_floating_panes(TAB, floating(over));
    for pane in [PaneId(1), over] {
        assert_eq!(host.render(&mut plugin, &ViewId::PaneHeader(pane)), None);
    }
    // Of two split panes and the floating one: the split panes' headers
    // alone.
    let (mut host, mut plugin, [first, second, third]) = three();
    host.pane(over).tab = TAB;
    host.set_floating_panes(TAB, floating(over));
    for pane in [first, second, third] {
        assert!(
            host.render(&mut plugin, &ViewId::PaneHeader(pane))
                .is_some()
        );
    }
    assert_eq!(host.render(&mut plugin, &ViewId::PaneHeader(over)), None);
}

#[test]
fn each_card_shows_its_program_s_icon_the_config_s_own_first_and_tells_one_not_lokyr_s() {
    use lokyr_plugin_sdk::host::NoticeLevel;
    use lokyr_plugin_sdk::ui::ViewId;
    let (mut host, mut plugin, [first, second, third]) = three();
    host.pane(first).program = Some("cargo".to_owned());
    host.pane(second).program = Some("python3.12".to_owned());
    host.pane(third).program = Some("-zsh".to_owned());
    let icon = |host: &mut FakeHost, plugin: &mut Splits, pane| {
        let header = host.render(plugin, &ViewId::PaneHeader(pane)).unwrap();
        match &header.children[0].children[0].kind {
            NodeKind::Icon(name) => name.clone(),
            other => panic!("an icon first, not {other:?}"),
        }
    };
    // Lokyr's own, of the program's name, its version left out; a shell's
    // the terminal's.
    assert_eq!(icon(&mut host, &mut plugin, first), "rust");
    assert_eq!(icon(&mut host, &mut plugin, second), "python");
    assert_eq!(icon(&mut host, &mut plugin, third), "terminal");
    // The config's, before Lokyr's, of any case; an entry of an icon that
    // the host has not left out alone, and told once.
    let icons = config(&[
        ("Cargo", Data::Text("zap".to_owned())),
        ("zsh", Data::Text("crab".to_owned())),
    ]);
    host.set_config(config(&[("icons", icons.clone())]));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(icon(&mut host, &mut plugin, first), "zap");
    assert_eq!(icon(&mut host, &mut plugin, third), "terminal");
    // The host's own headers, a floating pane's, take them too.
    assert_eq!(
        host.program_icons(),
        &std::collections::BTreeMap::from([("cargo".to_owned(), "zap".to_owned())])
    );
    let notices = host.notices().to_vec();
    assert_eq!(notices.len(), 1);
    assert_eq!(notices[0].level, NoticeLevel::Warning);
    assert_eq!(
        notices[0].text,
        "The icons of `zsh = \"crab\"` aren't Lokyr's, so their programs keep their own"
    );
    // Not again as the config changes and keeps it, a second later.
    host.advance(std::time::Duration::from_secs(2));
    host.set_config(config(&[
        ("icons", icons),
        ("dim-inactive", Data::Number(0.2)),
    ]));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(host.notices().len(), 1);
    // An agent's, of its own name's entry, before the sparkle.
    host.set_agents(vec![agent(second, "claude"), agent(third, "codex")]);
    host.set_config(config(&[(
        "icons",
        config(&[("claude", Data::Text("hubot".to_owned()))]),
    )]));
    host.deliver(&mut plugin).unwrap();
    assert_eq!(icon(&mut host, &mut plugin, second), "hubot");
    assert_eq!(icon(&mut host, &mut plugin, third), "openai");
}

#[test]
fn a_card_s_buttons_act_on_its_pane_and_more_lists_its_other_actions() {
    use lokyr_plugin_sdk::ui::{PanelId, ViewId};
    let (mut host, mut plugin, [_, second, third]) = three();
    let header = ViewId::PaneHeader(third);
    let press = |host: &mut FakeHost, plugin: &mut Splits, view: &ViewId, key: &str| {
        host.take_done();
        host.ui_event(plugin, &click(view.clone(), key)).unwrap();
        host.take_done()
    };
    // Split Right and Down split it, the new pane of the keyboard.
    let done = press(&mut host, &mut plugin, &header, "split-right");
    assert!(done.iter().any(|request| matches!(request,
        Request::Split { pane, direction: Lie::Horizontal, side: Side::Second, .. } if *pane == third)), "{done:?}");
    let fourth = focused(&mut host, &mut plugin);
    let done = press(
        &mut host,
        &mut plugin,
        &ViewId::PaneHeader(fourth),
        "split-down",
    );
    assert!(done.iter().any(|request| matches!(request,
        Request::Split { pane, direction: Lie::Vertical, side: Side::Second, .. } if *pane == fourth)), "{done:?}");
    // Zoom takes the tab's room; Close asks before it closes.
    let done = press(&mut host, &mut plugin, &header, "zoom");
    assert!(done.contains(&Request::Zoom {
        tab: TAB,
        pane: Some(third)
    }));
    run(&mut host, &mut plugin, ZOOM, Args::new());
    let done = press(&mut host, &mut plugin, &header, "close");
    assert!(
        done.contains(&Request::ClosePane {
            pane: third,
            ask: true
        }),
        "{done:?}"
    );
    // More opens its menu under its button: the splits left and up, the
    // moves out, the float; the broadcast's leave while its window
    // broadcasts, join once it is left out; and Read-Only.
    let menu = ViewId::Panel(PanelId::from(MENU));
    // The second's header, given the keyboard by a click, of its buttons.
    press(
        &mut host,
        &mut plugin,
        &ViewId::PaneHeader(second),
        "header",
    );
    host.render(&mut plugin, &ViewId::PaneHeader(second));
    let done = press(&mut host, &mut plugin, &ViewId::PaneHeader(second), "more");
    assert!(
        done.iter().any(|request| matches!(request,
        Request::OpenPanel { id, .. } if *id == PanelId::from(MENU))),
        "{done:?}"
    );
    let keys = |host: &mut FakeHost, plugin: &mut Splits| -> Vec<(String, bool)> {
        host.render(plugin, &menu)
            .unwrap()
            .children
            .iter()
            .filter_map(|item| match &item.kind {
                NodeKind::Button(button) => Some((item.key.as_ref()?.0.clone(), button.disabled)),
                _ => None,
            })
            .collect()
    };
    let items = keys(&mut host, &mut plugin);
    assert_eq!(
        items
            .iter()
            .map(|(key, _)| key.as_str())
            .collect::<Vec<_>>(),
        [
            "split-left",
            "split-up",
            "move-to-tab",
            "move-to-window",
            "float"
        ]
    );
    assert!(items.iter().all(|(_, disabled)| !disabled));
    // Its items: a split left of the pane, the app's float run with the
    // pane of the keyboard.
    let done = press(&mut host, &mut plugin, &menu, "split-left");
    assert!(done.iter().any(|request| matches!(request,
        Request::Split { pane, direction: Lie::Horizontal, side: Side::First, .. } if *pane == second)), "{done:?}");
    assert!(done.contains(&Request::ClosePanel(PanelId::from(MENU))));
    press(&mut host, &mut plugin, &ViewId::PaneHeader(second), "more");
    let done = press(&mut host, &mut plugin, &menu, "float");
    assert!(done.contains(&Request::FocusPane(second)), "{done:?}");
    assert!(
        done.contains(&Request::RunCommand {
            name: "pane.float".to_owned(),
            args: Args::new()
        }),
        "{done:?}"
    );
    // While its window broadcasts, the leave last, which runs the app's.
    host.set_broadcast(
        lokyr_plugin_sdk::host::WindowId(1),
        lokyr_plugin_sdk::host::BroadcastTo::Tab,
    );
    press(&mut host, &mut plugin, &ViewId::PaneHeader(second), "more");
    let items = keys(&mut host, &mut plugin);
    assert_eq!(
        items.last().map(|(key, _)| key.as_str()),
        Some("leave-broadcast")
    );
    let done = press(&mut host, &mut plugin, &menu, "leave-broadcast");
    assert!(
        done.contains(&Request::RunCommand {
            name: "pane.leave-broadcast".to_owned(),
            args: Args::new()
        }),
        "{done:?}"
    );
    // Read-Only after them, a toggle, ticked while the pane is read-only,
    // which runs the app's.
    let read_only = |host: &mut FakeHost, plugin: &mut Splits| {
        let tree = host.render(plugin, &menu).unwrap();
        let last = tree.children.last().cloned().unwrap();
        assert_eq!(last.key, Some(Key::from("read-only")));
        match last.kind {
            NodeKind::Toggle(toggle) => toggle.on,
            other => panic!("{other:?}"),
        }
    };
    press(&mut host, &mut plugin, &ViewId::PaneHeader(second), "more");
    assert!(!read_only(&mut host, &mut plugin));
    host.set_tab_marks(
        TAB,
        lokyr_plugin_sdk::fake::TabMarks {
            read_only: vec![second],
            ..lokyr_plugin_sdk::fake::TabMarks::default()
        },
    );
    assert!(read_only(&mut host, &mut plugin));
    host.take_done();
    let toggled = UiEvent {
        view: menu.clone(),
        key: Key::from("read-only"),
        kind: UiEventKind::Toggle { on: false },
    };
    host.ui_event(&mut plugin, &toggled).unwrap();
    let done = host.take_done();
    assert!(
        done.contains(&Request::RunCommand {
            name: READ_ONLY_PANE.to_owned(),
            args: Args::new()
        }),
        "{done:?}"
    );
    assert!(done.contains(&Request::ClosePanel(PanelId::from(MENU))));
}

#[test]
fn the_guide_tells_every_key_of_the_schema_in_its_example_and_its_section() {
    let guide = include_str!("../../../docs/CONFIGURATION.md");
    let schema = include_str!("../splits.schema.json");
    let keys: Vec<&str> = schema
        .lines()
        .filter_map(|line| line.strip_prefix("    \"")?.split_once("\": {"))
        .map(|(key, _)| key)
        .collect();
    assert_eq!(
        keys,
        [
            "look",
            "icons",
            "dim-inactive",
            "pane-titles",
            "focus-follows-mouse"
        ]
    );
    let example = guide
        .split_once("\n[plugins.splits]\n")
        .and_then(|(_, rest)| rest.split_once("```"))
        .map(|(example, _)| example)
        .expect("the complete example's section");
    let section = guide
        .split_once("\n## `[plugins.splits]`\n")
        .map(|(_, rest)| {
            rest.split_once("\n## ")
                .map_or(rest, |(section, _)| section)
        })
        .expect("the guide's section");
    for key in keys {
        assert!(
            example
                .lines()
                .any(|line| line.starts_with(&format!("{key} = "))),
            "`{key}` in the example"
        );
        assert!(
            section.contains(&format!("\n### `{key}`\n")),
            "`{key}` in the section"
        );
    }
}

#[test]
fn the_guide_of_icons_names_every_icon_of_the_host() {
    let schema = include_str!("../splits.schema.json");
    let guide = schema
        .lines()
        .find(|line| line.contains("The icons of programs of your own in the cards' headers, over Lokyr's: each entry a program's name, as it runs"))
        .expect("the guide of `icons`");
    for icon in lokyr_plugin_sdk::view::ICONS {
        assert!(
            guide.contains(&format!("`{icon}`")),
            "`{icon}` in the guide"
        );
    }
}

#[test]
fn every_command_declares_the_capabilities_of_the_requests_that_it_makes() {
    let commands = host().0.commands().to_vec();
    assert!(!commands.is_empty());
    for command in commands {
        let (mut host, mut plugin) = host();
        // A second pane, so that each command acts.
        host.pane(PaneId(2)).tab = TAB;
        let args = if command.params.iter().any(|param| param.name == "direction") {
            towards("right", None)
        } else {
            Args::new()
        };
        host.take_done();
        let _ = host.command(&mut plugin, &command.name, args);
        for request in host.take_done() {
            assert!(
                request.lacking(&command.capabilities).is_none(),
                "`{}` declares {:?} and makes {request:?}",
                command.name,
                command.capabilities
            );
        }
    }
}
