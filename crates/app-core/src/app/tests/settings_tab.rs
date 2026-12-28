//! The settings, in a window of their own, one at most, of no pane and no
//! number, their view in the window's room, its title theirs, the panes'
//! actions not applying, and closed as a window, of no question; their
//! sidebar of the plugins' pages, the chosen page's view beside it, which
//! Tab goes through with the sidebar, its plugin told as it shows and
//! hides, and a plugin's ask of its own page.

use std::cell::RefCell;
use std::rc::Rc;

use lokyr_kernel::plugins::ui::{UiEvent, ViewId};
use lokyr_text_core::FontConfig;

use super::*;
use crate::fakes;

/// The app of a window of two tabs, the first shown, drawn.
fn two_tabs() -> (Fake, App, WindowId) {
    two_tabs_of(false)
}

/// The app of [`two_tabs`], of the sample plugin of two pages if `pages`,
/// the settings' and the plugin manager's pages turned off, which would
/// come first.
fn two_tabs_of(pages: bool) -> (Fake, App, WindowId) {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let config = if pages {
        Config::parse(
            "[plugins.plugin-manager]\nenabled = false\n\n[plugins.settings]\nenabled = false\n",
            std::path::Path::new("config.toml"),
        )
        .unwrap()
    } else {
        Config::default()
    };
    let mut app = App::new(Some(drawing), config, None).with_program(idle());
    if pages {
        app.plugins
            .add_builtin(
                crate::sample_pages::MANIFEST,
                Box::new(crate::sample_pages::SamplePages::default()),
            )
            .unwrap();
    }
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send_app(&mut app, AppEvent::Command("tabs.new".to_owned()));
    let first = tabs_of(&app, window)[0];
    app.workspace.activate_tab(first);
    frames(&mut fake, &mut app, window);
    (fake, app, window)
}

/// The tabs of `window`, in their order.
fn tabs_of(app: &App, window: WindowId) -> Vec<lokyr_kernel::workspace::TabId> {
    let shown = app.windows[&window].window;
    app.workspace.window(shown).unwrap().tabs().to_vec()
}

/// The tab that `window` shows.
fn shown(app: &App, window: WindowId) -> lokyr_kernel::workspace::TabId {
    let shown = app.windows[&window].window;
    app.workspace.window(shown).unwrap().active_tab()
}

/// A few frames of `window`.
fn frames(fake: &mut Fake, app: &mut App, window: WindowId) {
    for _ in 0..3 {
        fake.send(app, window, WindowEvent::Frame);
    }
}

/// The settings' window of their own, if they are open.
fn settings_window(app: &App) -> Option<WindowId> {
    let shown = app.workspace.settings_window()?;
    app.windows
        .iter()
        .find(|(_, state)| state.window == shown)
        .map(|(&window, _)| window)
}

/// Runs `command`, which opens the settings, and their window, drawn, of
/// the keyboard's focus.
pub(super) fn open(fake: &mut Fake, app: &mut App, command: &str) -> WindowId {
    fake.send_app(app, AppEvent::Command(command.to_owned()));
    let own = settings_window(app).expect("the settings' window");
    let state = app.windows.get_mut(&own).unwrap();
    if state.surface.is_none() {
        state.surface = Some(fakes::Surface::default());
    }
    fake.send(app, own, WindowEvent::Focused(true));
    frames(fake, app, own);
    own
}

/// Closes the settings' window, as ⌘W does, which has the focus.
fn close(fake: &mut Fake, app: &mut App, own: WindowId) {
    fake.send(app, own, WindowEvent::CloseRequested);
}

/// The settings tab's view in `window`, if it shows.
fn settings_view(app: &App, window: WindowId) -> Option<&super::super::chrome::SlotView> {
    app.windows[&window].chrome.iter().find(|view| {
        view.plugin == super::super::chrome::OVERFLOW
            && view.view == super::super::settings_tab::settings_view()
    })
}

#[test]
fn the_settings_open_in_a_window_of_their_own_once_and_close_as_a_window() {
    let (mut fake, mut app, window) = two_tabs();
    let [first, second] = tabs_of(&app, window)[..] else {
        panic!("two tabs");
    };
    // A window of their own, of their title and of the Editor's room,
    // of no number, the terminal's window as it was.
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    assert_ne!(own, window);
    let (settings, _) = app.workspace.settings_tab().expect("the settings");
    assert_eq!(tabs_of(&app, own), [settings]);
    assert_eq!(tabs_of(&app, window), [first, second]);
    assert_eq!(fake.window(own).unwrap().title, "Settings");
    let points = fake.window(own).unwrap().size.points;
    assert_eq!((points.width, points.height), (1040.0, 700.0));
    let shown = app.windows[&own].window;
    assert_eq!(app.workspace.window(shown).unwrap().number(), None);
    // Their view takes the window's room whole.
    let view = settings_view(&app, own).expect("their view");
    let room = app.windows[&own].panes_room.unwrap();
    let frame = view.frame.expect("its frame");
    assert_eq!(
        (frame.x, frame.y, frame.width, frame.height),
        (
            room.x as f32,
            room.y as f32,
            room.width as f32,
            room.height as f32
        )
    );
    assert!(view.surface.tree.by_key(&"page".into()).is_some());
    assert!(app.windows[&own].views.is_empty(), "no pane shows");
    // The panes' actions do not apply; the text's size does.
    assert!(!fake.command_enabled("pane.select-all"));
    assert!(fake.command_enabled("font.bigger"));
    // None of the plugins' views of the terminals' windows: no slot's, as
    // the tab bar, the progress' strip or the titlebar's buttons, and no
    // panel of a plugin's, as the palette or a tip, but the pages'.
    let foreign = |app: &App| {
        app.windows[&own]
            .chrome
            .iter()
            .filter(|view| {
                view.plugin != super::super::chrome::OVERFLOW
                    && !matches!(view.view, ViewId::Page(_))
            })
            .map(|view| format!("{} {:?}", view.plugin, view.view))
            .collect::<Vec<_>>()
    };
    assert!(foreign(&app).is_empty(), "{:?}", foreign(&app));
    assert!(
        app.windows[&window]
            .chrome
            .iter()
            .any(|view| view.view.slot().is_some()),
        "the terminals' window has its slots"
    );
    for command in ["command-palette.open", "quick-tips.show"] {
        fake.send_app(&mut app, AppEvent::Command(command.to_owned()));
        frames(&mut fake, &mut app, own);
        assert!(foreign(&app).is_empty(), "{command}: {:?}", foreign(&app));
    }
    assert!(fake.alerts().is_empty());
    assert!(app.diagnostics.shown_diagnostic().is_none());
    // A new tab, as ⌘T asks there, opens nowhere: the settings' window
    // takes none.
    fake.send_app(&mut app, AppEvent::Command("tabs.new".to_owned()));
    frames(&mut fake, &mut app, own);
    assert_eq!(tabs_of(&app, own), [settings]);
    assert_eq!(tabs_of(&app, window), [first, second]);
    assert_eq!(fake.windows().count(), 2);
    // Opened again, from the terminal's window: the same, in front.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    assert_eq!(open(&mut fake, &mut app, SETTINGS_TAB), own);
    assert_eq!(fake.windows().count(), 2);
    // Closed as a window, of no question.
    close(&mut fake, &mut app, own);
    assert!(fake.alerts().is_empty());
    assert_eq!(app.workspace.settings_tab(), None);
    assert_eq!(fake.windows().collect::<Vec<_>>(), [window]);
    assert_eq!(tabs_of(&app, window), [first, second]);
}

#[test]
fn the_settings_of_no_window_open_their_own_alone() {
    let (mut fake, mut app, window) = started_running(idle());
    fake.send(&mut app, window, WindowEvent::CloseRequested);
    assert_eq!(fake.windows().count(), 0);
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    let (settings, _) = app.workspace.settings_tab().expect("the settings");
    assert_eq!(tabs_of(&app, own), [settings]);
    assert_eq!(fake.windows().count(), 1);
}

/// The app of [`two_tabs`], of the sample plugin's two pages, `General`
/// and `Terminal`.
fn of_pages() -> (Fake, App, WindowId) {
    two_tabs_of(true)
}

/// The view of the settings tab's page that shows in `window`, if one
/// does.
fn page_view(app: &App, window: WindowId) -> Option<&super::super::chrome::SlotView> {
    app.windows[&window]
        .chrome
        .iter()
        .find(|view| matches!(view.view, ViewId::Page(_)))
}

/// The id of the page that the settings tab shows, of its plugin's view,
/// once laid out.
fn page_shown(app: &App, window: WindowId) -> String {
    let view = page_view(app, window).expect("its page's view");
    assert!(view.frame.is_some(), "its page laid out");
    match &view.view {
        ViewId::Page(page) => page.clone(),
        _ => unreachable!(),
    }
}

/// The text of the node `key` of the page's view in `window`.
fn page_text(app: &App, window: WindowId, key: &str) -> String {
    let tree = &page_view(app, window)
        .expect("its page's view")
        .surface
        .tree;
    match tree.by_key(&key.into()).and_then(|node| tree.kind(node)) {
        Some(
            lokyr_kernel::plugins::view::Kind::Text(text)
            | lokyr_kernel::plugins::view::Kind::Keys(text),
        ) => text.clone(),
        _ => String::new(),
    }
}

/// The key of the node with the focus in `window`, and whether it is of
/// the page's view, or `pane` for none.
fn focused_key(app: &App, window: WindowId) -> (String, bool) {
    let state = &app.windows[&window];
    match state.focus.target() {
        lokyr_ui_core::focus::Target::Node { panel, node } => {
            let view = state.chrome.iter().find(|view| view.id == panel).unwrap();
            let key = view.surface.tree.key(node).unwrap().0.clone();
            (key, matches!(view.view, ViewId::Page(_)))
        }
        lokyr_ui_core::focus::Target::Pane => ("pane".to_owned(), false),
    }
}

/// Clicks the settings' tab of the page `index` in `window`.
fn click_tab(fake: &mut Fake, app: &mut App, window: WindowId, index: usize) {
    let view = settings_view(app, window).unwrap();
    let frame = view.frame.unwrap();
    let node = view.surface.tree.by_key(&"pages".into()).unwrap();
    let segment = view.surface.layout.segments(&view.surface.tree, node)[index];
    let scale = fake.window(window).unwrap().size.scale;
    let at = Point {
        x: f64::from(frame.x + segment.x + segment.width / 2.0) / scale,
        y: f64::from(frame.y + segment.y + segment.height / 2.0) / scale,
    };
    fake.send(app, window, click(true, at, Modifiers::NONE, 1));
    fake.send(app, window, click(false, at, Modifiers::NONE, 1));
    frames(fake, app, window);
}

/// Presses and lets go of `key` in `window`, of `mods`.
fn tap(fake: &mut Fake, app: &mut App, window: WindowId, key: KeyCode, mods: Modifiers) {
    fake.send(app, window, key_event(key, "", mods, true));
    fake.send(app, window, key_event(key, "", mods, false));
}

#[test]
fn the_settings_pages_are_tabs_across_the_top_chosen_by_a_click_and_the_keys() {
    let (mut fake, mut app, _) = of_pages();
    let window = open(&mut fake, &mut app, SETTINGS_TAB);
    assert_eq!(page_shown(&app, window), "general");
    // The page's view, of its plugin, takes the room below the tabs, in
    // their box, its plugin told that it shows.
    let room = settings_view(&app, window).unwrap().frame.unwrap();
    let page = page_view(&app, window).unwrap().frame.unwrap();
    assert!(page.y > room.y + 20.0, "{page:?} of {room:?}");
    assert!(page.x > room.x && page.x + page.width < room.x + room.width);
    assert!(page.y + page.height < room.y + room.height);
    assert!(page.height > room.height / 2.0, "{page:?} of {room:?}");
    assert_eq!(page_text(&app, window, "title"), "General");
    assert_eq!(page_text(&app, window, "shown"), "Shown 1 times");
    // The page's first field has the keyboard, as the settings open.
    assert_eq!(focused_key(&app, window), ("name".to_owned(), true));
    // A click on the second tab chooses it, the first again.
    click_tab(&mut fake, &mut app, window, 1);
    assert_eq!(app.settings.chosen, 1);
    assert_eq!(page_shown(&app, window), "terminal");
    assert_eq!(page_text(&app, window, "title"), "Terminal");
    click_tab(&mut fake, &mut app, window, 0);
    assert_eq!(page_shown(&app, window), "general");
    assert_eq!(page_text(&app, window, "shown"), "Shown 2 times");
    // The arrows, as the tabs have the keyboard.
    let state = app.windows.get_mut(&window).unwrap();
    let view = state
        .chrome
        .iter()
        .find(|view| view.view == super::super::settings_tab::settings_view())
        .unwrap();
    let node = view.surface.tree.by_key(&"pages".into()).unwrap();
    assert!(state.focus.focus(view.id, &view.surface.tree, node));
    tap(
        &mut fake,
        &mut app,
        window,
        KeyCode::ArrowRight,
        Modifiers::NONE,
    );
    frames(&mut fake, &mut app, window);
    assert_eq!(page_shown(&app, window), "terminal");
    // Closed and opened again, they keep their page.
    close(&mut fake, &mut app, window);
    let window = open(&mut fake, &mut app, SETTINGS_TAB);
    assert_eq!(page_shown(&app, window), "terminal");
    assert_eq!(page_text(&app, window, "shown"), "Shown 3 times");
    let view = settings_view(&app, window).unwrap();
    let node = view.surface.tree.by_key(&"pages".into()).unwrap();
    match view.surface.tree.kind(node) {
        Some(lokyr_kernel::plugins::view::Kind::Tabs(tabs)) => assert_eq!(tabs.chosen, 1),
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_settings_tab_s_tree_goes_to_a_client_of_accessibility() {
    use accesskit::Role;
    let (mut fake, mut app, _) = of_pages();
    let window = open(&mut fake, &mut app, SETTINGS_TAB);
    fake.ask_accessibility(&mut app, window);
    let trees = &fake.window(window).unwrap().accessibility;
    let tree = trees.last().expect("a tree");
    let roles: Vec<Role> = tree.nodes.iter().map(|(_, node)| node.role()).collect();
    assert!(roles.contains(&Role::TabList), "{roles:?}");
    assert_eq!(roles.iter().filter(|role| **role == Role::Tab).count(), 2);
    assert!(!roles.contains(&Role::Terminal), "{roles:?}");
    let named = |name: &str| {
        tree.nodes
            .iter()
            .any(|(_, node)| node.label().is_some_and(|label| label.contains(name)))
    };
    assert!(named("General") && named("Terminal"));
    // The page's nodes too, its field among them.
    assert!(named("Name"), "{roles:?}");
    assert!(tree.focus != accesskit::NodeId(0));
}

#[test]
fn a_field_takes_its_editing_keys_before_the_app_s_bindings_and_the_menus() {
    let (mut fake, mut app, _) = two_tabs();
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    // The search has the keyboard, as the settings open: the platform
    // gives it the menus' keys that edit text.
    assert_eq!(focused_key(&app, own), ("search".to_owned(), true));
    assert!(fake.editing_text());
    for (code, text) in [
        (KeyCode::KeyA, "a"),
        (KeyCode::KeyB, "b"),
        (KeyCode::KeyC, "c"),
    ] {
        fake.send(&mut app, own, key_event(code, text, Modifiers::NONE, true));
        fake.send(&mut app, own, key_event(code, text, Modifiers::NONE, false));
    }
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "search"), "abc");
    // Shift-Command-←, which moves a tab of the keymap's, selects to the
    // field's start; Command-→ goes to its end, the selection gone.
    let shift_cmd = Modifiers {
        shift: true,
        super_key: true,
        ..Modifiers::NONE
    };
    tap(&mut fake, &mut app, own, KeyCode::ArrowLeft, shift_cmd);
    let selection = |app: &App| {
        page_view(app, own)
            .unwrap()
            .surface
            .fields
            .state(&"search".into())
            .map(lokyr_ui_core::field::FieldState::selection)
    };
    assert_eq!(selection(&app), Some(0..3));
    let cmd = Modifiers {
        super_key: true,
        ..Modifiers::NONE
    };
    tap(&mut fake, &mut app, own, KeyCode::ArrowRight, cmd);
    assert_eq!(selection(&app), Some(3..3));
    // The pane of the terminal's window, with the keyboard, takes no such
    // keys of the field's.
    let terminal = fake.windows().find(|window| *window != own).unwrap();
    fake.send(&mut app, own, WindowEvent::Focused(false));
    fake.send(&mut app, terminal, WindowEvent::Focused(true));
    frames(&mut fake, &mut app, terminal);
    assert!(!fake.editing_text());
}

#[test]
fn tab_goes_through_the_page_s_fields_and_the_tabs_as_the_system_s_keyboard_navigation_has_it() {
    let (mut fake, mut app, _) = of_pages();
    let window = open(&mut fake, &mut app, SETTINGS_TAB);
    let shift = Modifiers {
        shift: true,
        ..Modifiers::NONE
    };
    // Of its fields alone, as by default: the page's one field.
    assert_eq!(focused_key(&app, window), ("name".to_owned(), true));
    tap(&mut fake, &mut app, window, KeyCode::Tab, Modifiers::NONE);
    frames(&mut fake, &mut app, window);
    assert_eq!(focused_key(&app, window), ("name".to_owned(), true));
    // Of every control, as macOS's Keyboard navigation has it: the page's
    // toggle and button, then the tabs, then the field again.
    fake.set_keyboard_navigation(true);
    for wanted in [
        ("tips", true),
        ("show-terminal", true),
        ("choose", true),
        ("fault", true),
        ("pages", false),
        ("name", true),
    ] {
        tap(&mut fake, &mut app, window, KeyCode::Tab, Modifiers::NONE);
        frames(&mut fake, &mut app, window);
        assert_eq!(focused_key(&app, window), (wanted.0.to_owned(), wanted.1));
    }
    tap(&mut fake, &mut app, window, KeyCode::Tab, shift);
    frames(&mut fake, &mut app, window);
    assert_eq!(focused_key(&app, window), ("pages".to_owned(), false));
}

#[test]
fn a_plugin_s_ask_of_its_page_opens_the_settings_tab_there_and_the_page_hidden_is_told() {
    let (mut fake, mut app, _) = of_pages();
    // Its command opens the settings at its second page.
    let window = open(&mut fake, &mut app, "sample-pages.show-terminal");
    let (settings, _) = app.workspace.settings_tab().expect("the settings");
    assert_eq!(shown(&app, window), settings);
    assert_eq!(page_shown(&app, window), "terminal");
    assert_eq!(page_text(&app, window, "shown"), "Shown 1 times");
    // Their window closed hides it, as its plugin hears; shown again, it
    // hears it shown.
    close(&mut fake, &mut app, window);
    let window = open(&mut fake, &mut app, "sample-pages.show-terminal");
    assert_eq!(page_text(&app, window, "shown"), "Shown 2 times");
    // The first page chosen among the tabs shows it, its button then the
    // other.
    click_tab(&mut fake, &mut app, window, 0);
    assert_eq!(page_shown(&app, window), "general");
    let view = page_view(&app, window).unwrap();
    let frame = view.frame.unwrap();
    let button = view.surface.tree.by_key(&"show-terminal".into()).unwrap();
    let at = view
        .surface
        .layout
        .frame(&view.surface.tree, button)
        .unwrap();
    let scale = fake.window(window).unwrap().size.scale;
    let middle = Point {
        x: f64::from(frame.x + at.x + at.width / 2.0) / scale,
        y: f64::from(frame.y + at.y + at.height / 2.0) / scale,
    };
    fake.send(&mut app, window, click(true, middle, Modifiers::NONE, 1));
    fake.send(&mut app, window, click(false, middle, Modifiers::NONE, 1));
    frames(&mut fake, &mut app, window);
    assert_eq!(page_shown(&app, window), "terminal");
    assert_eq!(page_text(&app, window, "shown"), "Shown 3 times");
}

#[test]
fn lokyr_s_plugins_item_opens_the_settings_tab_at_the_plugin_manager_s_page_of_every_plugin() {
    let (mut fake, mut app, _) = two_tabs();
    // The plugin manager waits for its page or its command.
    assert_eq!(
        app.plugins.status("lokyr/plugin-manager"),
        Some(lokyr_kernel::plugins::Status::Inactive)
    );
    app.packages.sleip = None;
    let window = open(&mut fake, &mut app, "plugin-manager.open");
    let (settings, _) = app.workspace.settings_tab().expect("the settings");
    assert_eq!(shown(&app, window), settings);
    assert_eq!(page_shown(&app, window), "plugins");
    let plugins = app
        .settings
        .pages
        .iter()
        .find(|page| page.id == "plugins")
        .expect("the plugins' page");
    assert_eq!(
        (plugins.title.as_str(), plugins.icon.as_str()),
        ("Plugins", "extensions")
    );
    assert_eq!(
        app.settings.pages[0].id, "settings",
        "the settings' page first"
    );
    // Its built-in plugins, each of a button that turns it off, but its
    // own, and of no removal.
    let tree = &page_view(&app, window).unwrap().surface.tree;
    let has = |key: &str| tree.by_key(&key.into()).is_some();
    assert!(has("plugin:lokyr/tabs"));
    assert!(has("toggle:lokyr/tabs"));
    assert!(!has("remove:lokyr/tabs"));
    assert!(has("plugin:lokyr/plugin-manager"));
    assert!(!has("toggle:lokyr/plugin-manager"));
    assert!(has("none-installed"));
    // Narrow, each plugin's buttons stay in its row, at its right, and its
    // description takes more lines.
    let height = fake.window(window).unwrap().size.points.height;
    fake.send(
        &mut app,
        window,
        WindowEvent::Resized(WindowSize::new(
            Size {
                width: 420.0,
                height,
            },
            2.0,
        )),
    );
    frames(&mut fake, &mut app, window);
    let view = page_view(&app, window).unwrap();
    let (tree, layout) = (&view.surface.tree, &view.surface.layout);
    let frame = |key: &str| {
        let node = tree.by_key(&key.into()).unwrap_or_else(|| panic!("{key}"));
        layout.frame(tree, node).unwrap()
    };
    let row = frame("plugin:lokyr/tabs");
    let actions = frame("actions:lokyr/tabs");
    assert!(
        actions.x + actions.width <= row.x + row.width + 0.5,
        "{actions:?} past {row:?}"
    );
    // At the row's right, past its padding of 12 points.
    let padding = 12.0 * fake.window(window).unwrap().size.scale as f32;
    assert!(
        (actions.x + actions.width - (row.x + row.width - padding)).abs() < 1.0,
        "{actions:?} of {row:?}"
    );
    let description = frame("description:lokyr/tabs");
    let line = frame("state:lokyr/tabs").height;
    assert!(
        description.height > line * 1.5,
        "{description:?}, a line {line}"
    );
    assert!(
        description.x + description.width <= actions.x,
        "{description:?}"
    );
    // The sidebar's list has the keyboard: the arrow down shows the
    // registry's part, which tells why it is not read, of no Sleip here.
    assert_eq!(focused_key(&app, window), ("sections".to_owned(), true));
    tap(
        &mut fake,
        &mut app,
        window,
        KeyCode::ArrowDown,
        Modifiers::NONE,
    );
    frames(&mut fake, &mut app, window);
    let view = page_view(&app, window).unwrap();
    let tree = &view.surface.tree;
    assert!(tree.by_key(&"query".into()).is_some());
    assert!(tree.by_key(&"registry-failed".into()).is_some());
    // Back to the installed part, which the wheel scrolls.
    tap(
        &mut fake,
        &mut app,
        window,
        KeyCode::ArrowUp,
        Modifiers::NONE,
    );
    frames(&mut fake, &mut app, window);
    // The wheel scrolls the page down, past the window's height.
    let width = fake.window(window).unwrap().size.points.width;
    fake.send(
        &mut app,
        window,
        WindowEvent::Resized(WindowSize::new(
            Size {
                width,
                height: 300.0,
            },
            2.0,
        )),
    );
    frames(&mut fake, &mut app, window);
    let view = page_view(&app, window).unwrap();
    let frame = view.frame.unwrap();
    let scroll = view.surface.tree.by_key(&"plugins-scroll".into()).unwrap();
    assert!(view.surface.layout.scroll_room(&view.surface.tree, scroll) > 0.0);
    let scale = fake.window(window).unwrap().size.scale;
    let middle = Point {
        x: f64::from(frame.x + frame.width / 2.0) / scale,
        y: f64::from(frame.y + frame.height / 2.0) / scale,
    };
    fake.send(
        &mut app,
        window,
        WindowEvent::Scroll {
            delta: ScrollDelta::Lines { x: 0.0, y: -3.0 },
            phase: None,
            momentum: false,
            position: middle,
            mods: Modifiers::NONE,
        },
    );
    frames(&mut fake, &mut app, window);
    let view = page_view(&app, window).unwrap();
    let scroll = view.surface.tree.by_key(&"plugins-scroll".into()).unwrap();
    assert!(view.surface.layout.scrolled(scroll) > 0.0);
}

/// A Sleip of a shell's script in `folder`: `search` leaves the file
/// `searched` there and finds `acme/notes`, of a long description, and
/// `info` tells its versions once the file `go` is in `folder`.
fn registry_sleip(folder: &std::path::Path) -> std::path::PathBuf {
    use std::os::unix::fs::PermissionsExt as _;
    let long = "Notes beside the terminal, of every pane's folder, kept in the \
                plugin's state and shown in a panel that a key opens, which a \
                description this long tells at length so that it wraps";
    let path = folder.join("sleip");
    std::fs::write(
        &path,
        format!(
            concat!(
                "#!/bin/sh\n",
                "case \"$1\" in\n",
                "search) touch '{folder}/searched'\n",
                "  echo '{{\"event\":\"found\",\"name\":\"acme/notes\",\"version\":\"1.0.0\",",
                "\"description\":\"{long}\",\"capabilities\":[\"clipboard-write\"],",
                "\"yanked\":false,\"api\":\"^0.1\",\"taken\":true}}'\n",
                "  echo '{{\"event\":\"done\",\"found\":1}}' ;;\n",
                "info) while [ ! -f '{folder}/go' ]; do sleep 0.02; done\n",
                "  echo '{{\"event\":\"info\",\"name\":\"acme/notes\",\"version\":\"1.0.0\",",
                "\"description\":\"{long}\",\"kind\":\"luau\",\"api\":\"^0.1\",",
                "\"capabilities\":[\"clipboard-write\"],\"uses\":[],\"dependencies\":[],",
                "\"versions\":[{{\"version\":\"1.0.0\",\"yanked\":false,",
                "\"capabilities\":[\"clipboard-write\",\"title-text\",\"process-read\",\"terminal-read\"],",
                "\"cksum\":\"sha256:00\",\"api\":\"^0.1\",\"taken\":true}}]}}' ;;\n",
                "esac\n",
            ),
            long = long,
            folder = folder.display(),
        ),
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o755)).unwrap();
    path
}

/// Clicks the middle of the node of `key` of the page's view in `window`.
fn click_page_node(fake: &mut Fake, app: &mut App, window: WindowId, key: &str) {
    let view = page_view(app, window).unwrap();
    let frame = view.frame.unwrap();
    let node = view
        .surface
        .tree
        .by_key(&key.into())
        .unwrap_or_else(|| panic!("{key}"));
    let at = view.surface.layout.frame(&view.surface.tree, node).unwrap();
    let scale = fake.window(window).unwrap().size.scale;
    let middle = Point {
        x: f64::from(frame.x + at.x + at.width / 2.0) / scale,
        y: f64::from(frame.y + at.y + at.height / 2.0) / scale,
    };
    fake.send(app, window, click(true, middle, Modifiers::NONE, 1));
    fake.send(app, window, click(false, middle, Modifiers::NONE, 1));
    frames(fake, app, window);
}

/// The middle of the node of `key` of the page's view in `window`, in the
/// window's points.
fn page_node_middle(fake: &Fake, app: &App, window: WindowId, key: &str) -> Point {
    let view = page_view(app, window).unwrap();
    let frame = view.frame.unwrap();
    let node = view
        .surface
        .tree
        .by_key(&key.into())
        .unwrap_or_else(|| panic!("{key}"));
    let at = view.surface.layout.frame(&view.surface.tree, node).unwrap();
    let scale = fake.window(window).unwrap().size.scale;
    Point {
        x: f64::from(frame.x + at.x + at.width / 2.0) / scale,
        y: f64::from(frame.y + at.y + at.height / 2.0) / scale,
    }
}

#[test]
fn a_field_s_context_menu_cuts_copies_pastes_and_selects_all_dimmed_where_it_does_nothing() {
    let (mut fake, mut app, _) = two_tabs();
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    let middle = page_node_middle(&fake, &app, own, "search");
    let menu = |fake: &mut Fake, app: &mut App| {
        let before = fake.context_menus().len();
        super::right_click(fake, app, own, middle, Modifiers::NONE);
        frames(fake, app, own);
        assert_eq!(fake.context_menus().len(), before + 1, "a menu shown");
        let (_, _, shown) = fake.context_menus().last().unwrap().clone();
        let titles: Vec<String> = shown
            .items
            .iter()
            .filter_map(|item| match item {
                MenuItem::Command { title, .. } => Some(title.clone()),
                _ => None,
            })
            .collect();
        (titles, shown.dimmed.clone())
    };
    // Of no text, no selection and nothing on the clipboard, all dimmed.
    let (titles, dimmed) = menu(&mut fake, &mut app);
    assert_eq!(titles, ["Cut", "Copy", "Paste", "Select All"]);
    assert_eq!(
        dimmed,
        ["field:cut", "field:copy", "field:paste", "field:select-all"]
    );
    fake.send(&mut app, own, WindowEvent::ContextMenuClosed);
    for (code, text) in [(KeyCode::KeyA, "a"), (KeyCode::KeyB, "b")] {
        fake.send(&mut app, own, key_event(code, text, Modifiers::NONE, true));
        fake.send(&mut app, own, key_event(code, text, Modifiers::NONE, false));
    }
    frames(&mut fake, &mut app, own);
    // Select All, then Cut: the clipboard holds the text, the field none.
    let (_, dimmed) = menu(&mut fake, &mut app);
    assert_eq!(dimmed, ["field:cut", "field:copy", "field:paste"]);
    fake.send(
        &mut app,
        own,
        WindowEvent::ContextCommand("field:select-all".to_owned()),
    );
    fake.send(&mut app, own, WindowEvent::ContextMenuClosed);
    let (_, dimmed) = menu(&mut fake, &mut app);
    assert_eq!(dimmed, ["field:paste"]);
    fake.send(
        &mut app,
        own,
        WindowEvent::ContextCommand("field:cut".to_owned()),
    );
    fake.send(&mut app, own, WindowEvent::ContextMenuClosed);
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "search"), "");
    assert_eq!(fake.clipboard_text().as_deref(), Some("ab"));
    // Paste, of the clipboard.
    let (_, dimmed) = menu(&mut fake, &mut app);
    assert_eq!(dimmed, ["field:cut", "field:copy", "field:select-all"]);
    fake.send(
        &mut app,
        own,
        WindowEvent::ContextCommand("field:paste".to_owned()),
    );
    fake.send(&mut app, own, WindowEvent::ContextMenuClosed);
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "search"), "ab");
}

#[test]
fn the_plugins_page_s_sidebar_keeps_its_width_whatever_its_part_shows() {
    let folder = super::installed::shelf("settings-sidebar");
    let (mut fake, mut app, _) = two_tabs();
    app.packages.sleip = Some(registry_sleip(&folder));
    let window = open(&mut fake, &mut app, "plugin-manager.open");
    let width = |app: &App| {
        let view = page_view(app, window).unwrap();
        let tree = &view.surface.tree;
        let node = tree.by_key(&"sidebar".into()).unwrap();
        view.surface.layout.frame(tree, node).unwrap().width
    };
    let has = |app: &App, key: &str| {
        page_view(app, window).is_some_and(|view| view.surface.tree.by_key(&key.into()).is_some())
    };
    let installed = width(&app);
    let scale = fake.window(window).unwrap().size.scale as f32;
    assert_eq!(installed, 170.0 * scale, "the sidebar's own width");
    // The registry's part, of a long description.
    tap(
        &mut fake,
        &mut app,
        window,
        KeyCode::ArrowDown,
        Modifiers::NONE,
    );
    run_until(&mut fake, &mut app, |_, app| has(app, "found:acme/notes"));
    frames(&mut fake, &mut app, window);
    assert_eq!(width(&app), installed);
    // A plugin's details, while they are read, then read.
    click_page_node(&mut fake, &mut app, window, "details:acme/notes");
    assert!(has(&app, "reading"));
    assert_eq!(width(&app), installed);
    std::fs::write(folder.join("go"), "").unwrap();
    run_until(&mut fake, &mut app, |_, app| has(app, "versions-list"));
    frames(&mut fake, &mut app, window);
    assert_eq!(width(&app), installed);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_settings_window_opened_of_its_command_reads_the_registry_and_command_w_closes_it() {
    let folder = super::installed::shelf("settings-lazy");
    let (mut fake, mut app, window) = two_tabs();
    app.packages.sleip = Some(registry_sleip(&folder));
    // Opened of no page's command: the plugin manager, which waits for its
    // page, activates as the page renders, and hears it shown then, as it
    // reads the registry.
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    // Its first page the settings'; the plugins' a tab after the themes'.
    assert_eq!(page_shown(&app, own), "settings");
    assert!(!app.plugins.activated("lokyr/plugin-manager"));
    let plugins = app
        .settings
        .pages
        .iter()
        .position(|page| page.id == "plugins")
        .expect("the plugins' page");
    click_tab(&mut fake, &mut app, own, plugins);
    assert!(app.plugins.activated("lokyr/plugin-manager"));
    let has = |app: &App, key: &str| {
        page_view(app, own).is_some_and(|view| view.surface.tree.by_key(&key.into()).is_some())
    };
    // Its registry's part shows the plugins read, of no click.
    let state = app.windows.get_mut(&own).unwrap();
    let view = state
        .chrome
        .iter()
        .find(|view| matches!(view.view, ViewId::Page(_)))
        .unwrap();
    let list = view.surface.tree.by_key(&"sections".into()).unwrap();
    assert!(state.focus.focus(view.id, &view.surface.tree, list));
    run_until(&mut fake, &mut app, |_, app| {
        app.plugins
            .tree("lokyr/plugin-manager", &ViewId::Page("plugins".to_owned()))
            .is_some()
    });
    // The registry read before its part shows, which then shows its
    // plugins.
    let searched = folder.join("searched");
    run_until(&mut fake, &mut app, |_, _| searched.exists());
    tap(
        &mut fake,
        &mut app,
        own,
        KeyCode::ArrowDown,
        Modifiers::NONE,
    );
    run_until(&mut fake, &mut app, |_, app| has(app, "found:acme/notes"));
    // ⌘W closes the settings' window, of no question, the terminals' as
    // they were.
    fake.send(&mut app, own, command_key(KeyCode::KeyW, "w"));
    assert!(fake.alerts().is_empty());
    assert_eq!(app.workspace.settings_tab(), None);
    assert_eq!(fake.windows().collect::<Vec<_>>(), [window]);
    assert_eq!(tabs_of(&app, window).len(), 2);
    let _ = std::fs::remove_dir_all(&folder);
}

#[test]
fn the_settings_page_shows_every_section_of_the_config_and_of_the_plugins_of_its_values() {
    let (mut fake, mut app, _) = two_tabs();
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    assert_eq!(page_shown(&app, own), "settings");
    assert_eq!(app.settings.pages[0].title, "Settings");
    let view = page_view(&app, own).unwrap();
    let tree = &view.surface.tree;
    let list = tree
        .by_key(&"sections".into())
        .expect("the sidebar's sections");
    let Some(lokyr_kernel::plugins::view::Kind::List(sections)) = tree.kind(list) else {
        panic!("a list");
    };
    // The config's 19 sections and the triggers' table, the links' hints in
    // the config's Links, under Lokyr's heading, then the 8 other plugins of
    // a schema under the built-in plugins', each group in its titles'
    // order; the bindings of keys a page of their own.
    let rows: Vec<String> = sections
        .items
        .iter()
        .map(|item| {
            if item.heading {
                format!("# {}", item.texts[0])
            } else {
                item.texts[1].clone()
            }
        })
        .collect();
    let titles: Vec<&str> = rows
        .iter()
        .filter(|row| !row.starts_with("# "))
        .map(String::as_str)
        .collect();
    assert_eq!(titles.len(), 29, "{titles:?}");
    assert_eq!(rows[0], "# Lokyr");
    assert_eq!(&titles[..3], ["Agents", "App", "Bell"]);
    assert_eq!(rows[21], "# Built-In Plugins", "{rows:?}");
    assert_eq!(
        &titles[20..],
        [
            "Blocks",
            "Command Header",
            "Command Suggestions",
            "Completions",
            "Find",
            "Quick Terminal",
            "Quick Tips",
            "Splits",
            "Tabs"
        ]
    );
    assert!(!titles.contains(&"Hints and Smart Selection"), "{titles:?}");
    assert!(!titles.contains(&"Keys"), "{titles:?}");
    assert_eq!(
        app.settings
            .pages
            .iter()
            .map(|page| page.title.as_str())
            .collect::<Vec<_>>()[..3],
        ["Settings", "Keys", "Themes"]
    );
    // The first section shown, selected under its heading; the search has
    // the keyboard, as the settings open.
    assert_eq!(page_text(&app, own, "title"), "Agents");
    assert_eq!(page_sidebar(&app, own).1, Some(1));
    assert_eq!(focused_key(&app, own), ("search".to_owned(), true));
    // The font's keys, of their values in force, in their fields.
    show_section(&mut fake, &mut app, own, "Font");
    assert_eq!(page_field(&app, own, "field:size"), "13");
    assert_eq!(page_text(&app, own, "default:size"), "");
    assert_eq!(page_button(&app, own, "choose:family"), "Not set");
    // The arrows choose a plugin's section, as the list has the keyboard.
    let state = app.windows.get_mut(&own).unwrap();
    let view = state
        .chrome
        .iter()
        .find(|view| matches!(view.view, ViewId::Page(_)))
        .unwrap();
    let list = view.surface.tree.by_key(&"sections".into()).unwrap();
    assert!(state.focus.focus(view.id, &view.surface.tree, list));
    // From the first section, which the list selects still, the config's
    // sections to the last, then past the plugins' heading to their first,
    // back up past it, and down to the tabs', their last.
    let tap_times = |fake: &mut Fake, app: &mut App, key: KeyCode, times: usize| {
        for _ in 0..times {
            tap(fake, app, own, key, Modifiers::NONE);
        }
        frames(fake, app, own);
        page_text(app, own, "title")
    };
    assert_eq!(
        tap_times(&mut fake, &mut app, KeyCode::ArrowDown, 19),
        "Window"
    );
    assert_eq!(
        tap_times(&mut fake, &mut app, KeyCode::ArrowDown, 1),
        "Blocks"
    );
    assert_eq!(page_sidebar(&app, own).1, Some(22));
    assert_eq!(
        tap_times(&mut fake, &mut app, KeyCode::ArrowUp, 1),
        "Window"
    );
    assert_eq!(page_sidebar(&app, own).1, Some(20));
    assert_eq!(
        tap_times(&mut fake, &mut app, KeyCode::ArrowDown, 9),
        "Tabs"
    );
    assert_eq!(page_button(&app, own, "choose:style"), "unified");
}

/// The text of the table's row `key` of the page's view in `window`, as it
/// shows it, not edited.
fn page_row(app: &App, window: WindowId, key: &str) -> String {
    let tree = &page_view(app, window)
        .expect("its page's view")
        .surface
        .tree;
    let row = tree
        .by_key(&key.into())
        .unwrap_or_else(|| panic!("no row {key}"));
    match tree.children(row).first().and_then(|&text| tree.kind(text)) {
        Some(lokyr_kernel::plugins::view::Kind::Text(text)) => text.clone(),
        _ => String::new(),
    }
}

/// The text that the field `key` of the page's view in `window` holds.
fn page_field(app: &App, window: WindowId, key: &str) -> String {
    let view = page_view(app, window).expect("its page's view");
    view.surface
        .fields
        .state(&key.into())
        .map_or_else(|| panic!("no field {key}"), |state| state.text().to_owned())
}

/// The label of the button `key` of the page's view in `window`, or the
/// text that the pop-up button `key` shows.
fn page_button(app: &App, window: WindowId, key: &str) -> String {
    let tree = &page_view(app, window)
        .expect("its page's view")
        .surface
        .tree;
    match tree.by_key(&key.into()).and_then(|node| tree.kind(node)) {
        Some(lokyr_kernel::plugins::view::Kind::Button(button)) => button.label.clone(),
        Some(lokyr_kernel::plugins::view::Kind::PopUp(pop_up)) => pop_up.shown().to_owned(),
        other => panic!("{key}: {other:?}"),
    }
}

/// The choices of the pop-up button `key` of the page's view in `window`.
fn page_choices(app: &App, window: WindowId, key: &str) -> Vec<String> {
    let tree = &page_view(app, window)
        .expect("its page's view")
        .surface
        .tree;
    match tree.by_key(&key.into()).and_then(|node| tree.kind(node)) {
        Some(lokyr_kernel::plugins::view::Kind::PopUp(pop_up)) => pop_up.choices.clone(),
        other => panic!("{key}: {other:?}"),
    }
}

/// Gives the settings' page's plugin `event` of its page, or of its panel
/// `panel`, as the window's views give their plugins theirs.
fn settings_event(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    panel: Option<&str>,
    key: &str,
    kind: lokyr_kernel::plugins::view::UiEventKind,
) {
    let view = match panel {
        Some(panel) => ViewId::Panel(lokyr_kernel::plugins::ui::PanelId(panel.to_owned())),
        None => ViewId::Page("settings".to_owned()),
    };
    app.ui_events.push((
        "lokyr/settings".to_owned(),
        UiEvent {
            view,
            key: key.into(),
            kind,
        },
    ));
    frames(fake, app, window);
}

/// The event `kind` of the node of `key` of the page of the keys, which
/// `window` shows.
fn keys_event(
    fake: &mut Fake,
    app: &mut App,
    window: WindowId,
    key: &str,
    kind: lokyr_kernel::plugins::view::UiEventKind,
) {
    app.ui_events.push((
        "lokyr/settings".to_owned(),
        UiEvent {
            view: ViewId::Page("keys".to_owned()),
            key: key.into(),
            kind,
        },
    ));
    frames(fake, app, window);
}

#[test]
fn each_kind_of_key_is_written_from_the_settings_page_into_the_file_its_comments_kept() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let directory = super::installed::shelf("settings-writes");
    let path = directory.join("config.toml");
    std::fs::write(
        &path,
        "# mine\n[font]\n# The size.\nsize = 14\n\n[window]\nscrollbar = \"never\"   # quiet\n",
    )
    .unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Font");
    assert_eq!(page_shown(&app, own), "settings");
    assert_eq!(page_field(&app, own, "field:size"), "14");
    let read = || std::fs::read_to_string(&path).unwrap();
    // A number and a text, of their fields.
    let submit = |text: &str| UiEventKind::Submit {
        text: text.to_owned(),
        shift: false,
        alt: false,
    };
    settings_event(&mut fake, &mut app, own, None, "field:size", submit("16"));
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "field:family",
        submit("Menlo"),
    );
    // The window's section: a boolean's toggle and a choice's menu.
    show_section(&mut fake, &mut app, own, "Window");
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "set:opaque-titlebar",
        UiEventKind::Toggle { on: true },
    );
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "choose:scrollbar",
        UiEventKind::Select { item: 1 },
    );
    assert_eq!(
        read(),
        concat!(
            "# mine\n[font]\n# The size.\nsize = 16\nfamily = \"Menlo\"\n\n",
            "[window]\nscrollbar = \"always\"   # quiet\nopaque-titlebar = true\n",
        )
    );
    assert_eq!(app.config.font.size.points(), 16.0);
    assert!(app.config.window.opaque_titlebar);
    assert!(fake.alerts().is_empty());
    // A change of the file, which the page follows, its field holding the
    // new value.
    show_section(&mut fake, &mut app, own, "Font");
    std::fs::write(&path, read().replace("size = 16", "size = 20")).unwrap();
    app.reload(&mut fake);
    frames(&mut fake, &mut app, own);
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "field:size"), "20");
    let _ = std::fs::remove_dir_all(&directory);
}

/// A plugin that asks for a text of no window, keeping the windows' focus
/// that it hears.
struct Asker(Rc<RefCell<Vec<plugins::Event>>>);

impl plugins::Plugin for Asker {
    fn activate(&mut self, cx: &mut plugins::Cx<'_>) -> Result<(), Error> {
        cx.subscribe(&["window-focus"])?;
        cx.register_command(Command {
            name: "asker.ask".to_owned(),
            title: "Ask".to_owned(),
            category: Category::Tabs,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })
    }

    fn on_command(&mut self, cx: &mut plugins::Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        cx.ask_text(None, "Name", "", "").map(drop)
    }

    fn on_event(
        &mut self,
        _: &mut plugins::Cx<'_>,
        events: &[plugins::Event],
    ) -> Result<(), Error> {
        let focus = events
            .iter()
            .filter(|event| matches!(event, plugins::Event::WindowFocus { .. }));
        self.0.borrow_mut().extend(focus.cloned());
        Ok(())
    }
}

#[test]
fn the_settings_window_in_front_takes_no_plugin_s_question_nor_focus_and_leaves_the_folders_to_the_terminals()
 {
    let base = real_directory("settings-folders");
    let (folder, state) = (base.join("work"), base.join("state"));
    std::fs::create_dir(&folder).unwrap();
    let script = format!(
        "pwd; [ \"$PWD\" = {:?} ] || cd {:?}; exec sleep 10",
        folder.display(),
        folder.display()
    );
    let heard = Rc::new(RefCell::new(Vec::new()));
    let mut fake = Fake::default();
    let mut app = app(Config::default(), shell(&script))
        .with_state(Some(state.clone()))
        .with_plugin("asker", Box::new(Asker(Rc::clone(&heard))));
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    fake.send(&mut app, first, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| {
        app.pane(first).working_directory().as_deref() == Some(folder.as_path())
    });
    // The settings in front: the plugins hear the terminals' window lose
    // the focus, and nothing of the settings' window.
    heard.borrow_mut().clear();
    fake.send(&mut app, first, WindowEvent::Focused(false));
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    let terminal = app.windows[&first].window;
    assert_eq!(
        *heard.borrow(),
        [plugins::Event::WindowFocus {
            window: terminal.into(),
            focused: false,
        }]
    );
    // A plugin's question of no window, on the terminals' window behind.
    fake.send_app(&mut app, AppEvent::Command("asker.ask".to_owned()));
    let alerts: Vec<_> = fake.alerts().iter().map(|alert| alert.window).collect();
    assert_eq!(alerts, [Some(first)]);
    // ⌘N inherits the terminals' window's folder.
    let before: Vec<WindowId> = fake.windows().collect();
    fake.send_app(&mut app, AppEvent::Command(NEW_WINDOW.to_owned()));
    let opened = fake
        .windows()
        .find(|window| !before.contains(window))
        .unwrap();
    assert_eq!(
        started_in(&mut fake, &mut app, opened),
        folder.display().to_string()
    );
    // Quitting with the settings in front keeps the folder of the
    // terminals' window that had the focus last.
    app.close(&mut fake, opened);
    std::fs::remove_dir_all(&state).unwrap();
    fake.send(&mut app, own, WindowEvent::Focused(true));
    app.quit(&mut fake);
    assert_eq!(state::last_directory(&state), Some(folder.clone()));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn the_focus_stays_in_the_page_after_a_page_s_change_or_an_escape_and_the_input_method_follows_it()
{
    use lokyr_platform_core::Ime;
    let (mut fake, mut app, _) = of_pages();
    let window = open(&mut fake, &mut app, SETTINGS_TAB);
    assert_eq!(focused_key(&app, window), ("name".to_owned(), true));
    // The input method's candidates at the field.
    fake.send(&mut app, window, WindowEvent::Frame);
    let (origin, _) = fake
        .window(window)
        .unwrap()
        .text_area
        .expect("the field's area");
    let page = page_view(&app, window).unwrap().frame.unwrap();
    let scale = fake.window(window).unwrap().size.scale;
    assert!(origin.y >= f64::from(page.y) / scale, "{origin:?} {page:?}");
    // A composition under way, of a field that the next page's view takes
    // away: it ends.
    let composing = Ime::Preedit {
        text: "に".to_owned(),
        selection: 3..3,
    };
    fake.send(&mut app, window, WindowEvent::Ime(composing));
    let ended = fake.window(window).unwrap().compositions_ended;
    // The other page, of a click on its tab: its first field takes the
    // focus, and Tab moves it.
    click_tab(&mut fake, &mut app, window, 1);
    assert_eq!(page_shown(&app, window), "terminal");
    assert!(fake.window(window).unwrap().compositions_ended > ended);
    assert_eq!(focused_key(&app, window), ("shell".to_owned(), true));
    tap(&mut fake, &mut app, window, KeyCode::Tab, Modifiers::NONE);
    frames(&mut fake, &mut app, window);
    assert_eq!(focused_key(&app, window), ("term".to_owned(), true));
    // Escape leaves the field, the focus staying in the page, where Tab
    // still moves it.
    tap(
        &mut fake,
        &mut app,
        window,
        KeyCode::Escape,
        Modifiers::NONE,
    );
    frames(&mut fake, &mut app, window);
    let (key, in_page) = focused_key(&app, window);
    assert!(in_page, "{key}");
    let before = key;
    tap(&mut fake, &mut app, window, KeyCode::Tab, Modifiers::NONE);
    frames(&mut fake, &mut app, window);
    let (key, in_page) = focused_key(&app, window);
    assert!(in_page && key != before, "{key}");
}

#[test]
fn a_page_s_menu_is_the_platform_s_own_whose_choice_and_closing_its_plugin_hears() {
    let (mut fake, mut app, _) = of_pages();
    let window = open(&mut fake, &mut app, SETTINGS_TAB);
    click_page_node(&mut fake, &mut app, window, "choose");
    let (shown, _, menu) = fake.context_menus().last().cloned().expect("a menu");
    assert_eq!(shown, window);
    assert_eq!(menu.items.len(), 2);
    // Its choice, then its closing, which its plugin hears.
    fake.send(
        &mut app,
        window,
        WindowEvent::ContextCommand("second".to_owned()),
    );
    fake.send(&mut app, window, WindowEvent::ContextMenuClosed);
    frames(&mut fake, &mut app, window);
    assert_eq!(page_text(&app, window, "chosen"), "Chosen second, closed 1");
    assert!(app.windows[&window].native.is_empty());
}

#[test]
fn a_page_s_plugin_started_again_after_a_fault_hears_its_page_shown() {
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let config = Config::parse(
        "[plugins.plugin-manager]\nenabled = false\n\n[plugins.settings]\nenabled = false\n",
        std::path::Path::new("config.toml"),
    )
    .unwrap();
    let mut app = App::new(Some(drawing), config, None)
        .with_program(idle())
        .with_registration(plugins::Registration {
            manifest: crate::sample_pages::MANIFEST,
            make: || Box::new(crate::sample_pages::SamplePages::default()),
        });
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let window = open(&mut fake, &mut app, SETTINGS_TAB);
    assert_eq!(page_text(&app, window, "shown"), "Shown 1 times");
    // A fault, then its start again: the new one hears its page shown.
    click_page_node(&mut fake, &mut app, window, "fault");
    assert_eq!(
        app.plugins.status("lokyr/sample-pages"),
        Some(plugins::Status::Disabled)
    );
    let later = Instant::now() + std::time::Duration::from_secs(3);
    let errors = app.with_plugins(&mut fake, |plugins, context| {
        plugins.restart_due(later, context)
    });
    assert!(errors.is_empty(), "{errors:?}");
    app.after_plugins(&mut fake);
    frames(&mut fake, &mut app, window);
    frames(&mut fake, &mut app, window);
    assert_eq!(
        app.plugins.status("lokyr/sample-pages"),
        Some(plugins::Status::Active)
    );
    assert_eq!(page_text(&app, window, "shown"), "Shown 1 times");
}

#[test]
fn a_style_is_picked_from_the_family_s_and_a_file_of_an_error_is_written_over_by_nothing() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let directory = super::installed::shelf("settings-pickers");
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n[font]\nsize = 14\n").unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Font");
    // The style's menu, of the styles of the family in force.
    let styles = page_choices(&app, own, "choose:style");
    let at = styles.len() - 1;
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "choose:style",
        UiEventKind::Select { item: at },
    );
    let read = || std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        read(),
        format!("# mine\n[font]\nsize = 14\nstyle = \"{}\"\n", styles[at])
    );
    // A file that does not read: the page tells its error, at its line,
    // and writes nothing.
    std::fs::write(&path, "# mine\n[font]\nsise = 14\n").unwrap();
    app.reload(&mut fake);
    frames(&mut fake, &mut app, own);
    frames(&mut fake, &mut app, own);
    let error = page_text(&app, own, "file-error");
    assert!(error.contains("line 3"), "{error}");
    let submit = UiEventKind::Submit {
        text: "16".to_owned(),
        shift: false,
        alt: false,
    };
    settings_event(&mut fake, &mut app, own, None, "field:size", submit);
    assert_eq!(read(), "# mine\n[font]\nsise = 14\n");
    assert!(page_text(&app, own, "refused:size").contains("does not read"));
    assert!(fake.alerts().is_empty());
    // Read again, its error goes.
    std::fs::write(&path, "# mine\n[font]\nsize = 15\n").unwrap();
    app.reload(&mut fake);
    frames(&mut fake, &mut app, own);
    frames(&mut fake, &mut app, own);
    assert_eq!(page_text(&app, own, "file-error"), "");
    assert_eq!(page_field(&app, own, "field:size"), "15");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_number_s_field_steps_of_the_arrow_keys_and_a_field_left_is_written() {
    let directory = super::installed::shelf("settings-steps");
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n[font]\nsize = 14\n").unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Font");
    // The search has the keyboard as the settings open, Tab gives it to
    // the sidebar, then to the size's field, whose ↑ steps it.
    assert_eq!(focused_key(&app, own), ("search".to_owned(), true));
    tap(&mut fake, &mut app, own, KeyCode::Tab, Modifiers::NONE);
    assert_eq!(focused_key(&app, own), ("sections".to_owned(), true));
    tap(&mut fake, &mut app, own, KeyCode::Tab, Modifiers::NONE);
    assert_eq!(focused_key(&app, own), ("field:size".to_owned(), true));
    tap(&mut fake, &mut app, own, KeyCode::ArrowUp, Modifiers::NONE);
    frames(&mut fake, &mut app, own);
    let read = || std::fs::read_to_string(&path).unwrap();
    assert_eq!(read(), "# mine\n[font]\nsize = 15\n");
    assert_eq!(page_field(&app, own, "field:size"), "15");
    // A value typed, then the field left by Tab: written.
    tap(
        &mut fake,
        &mut app,
        own,
        KeyCode::Backspace,
        Modifiers::NONE,
    );
    fake.send(
        &mut app,
        own,
        key_event(KeyCode::Digit8, "8", Modifiers::NONE, true),
    );
    fake.send(
        &mut app,
        own,
        key_event(KeyCode::Digit8, "8", Modifiers::NONE, false),
    );
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "field:size"), "18");
    tap(&mut fake, &mut app, own, KeyCode::Tab, Modifiers::NONE);
    frames(&mut fake, &mut app, own);
    assert_eq!(read(), "# mine\n[font]\nsize = 18\n");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_folder_of_the_sessions_list_is_chosen_in_the_open_panel_on_the_settings_window() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let directory = super::installed::shelf("settings-folders");
    let path = directory.join("config.toml");
    std::fs::write(&path, "[sessions]\nfolders = [\"~/src/*\"]\n").unwrap();
    let chosen = directory.join("work");
    std::fs::create_dir_all(&chosen).unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Sessions");
    assert_eq!(page_row(&app, own, "table-item:folders\u{1f}0"), "~/src/*");
    // The row chosen, then its folder's button: the open panel on the
    // settings' window, of Lokyr's own message.
    for key in ["table-item:folders\u{1f}0", "table-folder:folders\u{1f}0"] {
        settings_event(&mut fake, &mut app, own, None, key, UiEventKind::Click);
    }
    let panels = fake.folder_panels().to_vec();
    assert_eq!(panels.len(), 1, "{panels:?}");
    let (panel, shown, start, message) = panels[0].clone();
    assert_eq!((shown, message.as_str()), (own, "Choose a folder."));
    assert!(start.is_some());
    // The folder chosen, in the row's place in the file.
    assert!(fake.close_save_panel(&mut app, panel, Some(chosen.clone())));
    let written = lokyr_kernel::plugins::host::home_abbreviated(&chosen.to_string_lossy());
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        format!("[sessions]\nfolders = [\"{written}\"]\n")
    );
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_list_s_row_is_added_and_taken_away_in_the_file_and_its_default_given_back() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let directory = super::installed::shelf("settings-list");
    let path = directory.join("config.toml");
    std::fs::write(
        &path,
        "# mine\n[agents]\nprograms = [\"claude\", \"codex\"]   # mine too\n",
    )
    .unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Agents");
    assert_eq!(page_row(&app, own, "table-item:programs\u{1f}1"), "codex");
    let read = || std::fs::read_to_string(&path).unwrap();
    let submit = UiEventKind::Submit {
        text: "aider".to_owned(),
        shift: false,
        alt: false,
    };
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "table-add:programs",
        UiEventKind::Click,
    );
    settings_event(&mut fake, &mut app, own, None, "table-new:programs", submit);
    assert_eq!(
        read(),
        "# mine\n[agents]\nprograms = [\"claude\", \"codex\", \"aider\"]   # mine too\n"
    );
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "table-item:programs\u{1f}0",
        UiEventKind::Click,
    );
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "table-remove:programs",
        UiEventKind::Click,
    );
    assert_eq!(
        read(),
        "# mine\n[agents]\nprograms = [\"codex\", \"aider\"]   # mine too\n"
    );
    assert_eq!(page_row(&app, own, "table-item:programs\u{1f}0"), "codex");
    // Back to its default list, the key gone.
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "reset:programs",
        UiEventKind::Click,
    );
    assert!(!read().contains("programs"), "{}", read());
    assert_eq!(page_row(&app, own, "table-item:programs\u{1f}0"), "claude");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn a_map_s_entries_are_written_from_the_settings_page_each_a_table_of_the_file() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let directory = super::installed::shelf("settings-map");
    let path = directory.join("config.toml");
    std::fs::write(
        &path,
        concat!(
            "# Jira's tickets.\n",
            "[plugins.links.hints.jira]\n",
            "pattern = 'TVUI-\\d+'   # the ticket\n",
            "url = \"https://jira.example.com/browse/$0\"\n",
        ),
    )
    .unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Links");
    let at = |parts: &[&str]| parts.join("\u{1f}");
    // The config's Links, then the links plugin's hints under their title.
    assert_eq!(page_text(&app, own, "title"), "Links");
    assert_eq!(
        page_text(&app, own, "joined-title:links"),
        "Hints and Smart Selection"
    );
    assert_eq!(
        page_field(
            &app,
            own,
            &format!("entry-field:{}", at(&["hints", "jira", "pattern"]))
        ),
        r"TVUI-\d+"
    );
    let read = || std::fs::read_to_string(&path).unwrap();
    // A field changed in place, the file's comments kept.
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        &format!("entry-field:{}", at(&["hints", "jira", "url"])),
        UiEventKind::Submit {
            text: "https://jira.example.com/b/$0".to_owned(),
            shift: false,
            alt: false,
        },
    );
    assert_eq!(
        read(),
        concat!(
            "# Jira's tickets.\n",
            "[plugins.links.hints.jira]\n",
            "pattern = 'TVUI-\\d+'   # the ticket\n",
            "url = \"https://jira.example.com/b/$0\"\n",
        )
    );
    // A new entry, a table of its own after the others.
    let typed = |text: &str| UiEventKind::InputChanged {
        text: text.to_owned(),
        revision: 1,
    };
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        &format!("new-entry:{}", at(&["hints", ""])),
        typed("uuids"),
    );
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        &format!("new-entry:{}", at(&["hints", "pattern"])),
        typed("[0-9a-f]{8}"),
    );
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "add-entry:hints",
        UiEventKind::Click,
    );
    assert!(
        read().ends_with("\n[plugins.links.hints.uuids]\npattern = \"[0-9a-f]{8}\"\n"),
        "{}",
        read()
    );
    assert_eq!(
        page_field(
            &app,
            own,
            &format!("entry-name:{}", at(&["hints", "uuids"]))
        ),
        "uuids"
    );
    // Taken away, with its table; the last, the section's tables gone.
    for entry in ["jira", "uuids"] {
        settings_event(
            &mut fake,
            &mut app,
            own,
            None,
            &format!("entry-remove:{}", at(&["hints", entry])),
            UiEventKind::Click,
        );
    }
    assert!(!read().contains("hints"), "{}", read());
    let _ = std::fs::remove_dir_all(&directory);
}

/// An app of the config file `text`, in a directory of its own for `test`,
/// its settings window showing Links: the app, its file and the window.
fn links_settings(test: &str, text: &str) -> (Fake, App, std::path::PathBuf, WindowId) {
    let directory = super::installed::shelf(test);
    let path = directory.join("config.toml");
    std::fs::write(&path, text).unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Links");
    (fake, app, path, own)
}

#[test]
fn a_map_s_edit_keeps_the_file_s_entries_of_a_plugin_off_or_a_section_refused() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let at = |parts: &[&str]| parts.join("\u{1f}");
    let add = |fake: &mut Fake, app: &mut App, own: WindowId| {
        for (field, text) in [("", "uuids"), ("pattern", "U")] {
            settings_event(
                fake,
                app,
                own,
                None,
                &format!("new-entry:{}", at(&["hints", field])),
                UiEventKind::InputChanged {
                    text: text.to_owned(),
                    revision: 1,
                },
            );
        }
        settings_event(fake, app, own, None, "add-entry:hints", UiEventKind::Click);
    };
    // The plugin off: the page shows the file's entries, and keeps them.
    let (mut fake, mut app, path, own) = links_settings(
        "settings-map-off",
        "[plugins.links]\nenabled = false\n\n[plugins.links.hints.jira]\npattern = 'A'\n",
    );
    assert_eq!(
        page_field(&app, own, &format!("entry-name:{}", at(&["hints", "jira"]))),
        "jira"
    );
    add(&mut fake, &mut app, own);
    let text = std::fs::read_to_string(&path).unwrap();
    assert!(
        text.contains("[plugins.links.hints.jira]\npattern = 'A'\n")
            && text.contains("[plugins.links.hints.uuids]")
            && text.contains("enabled = false"),
        "{text}"
    );
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
    // A section refused, of an entry that the schema refuses: the page shows
    // the file's entries, and an edit is refused rather than taking any away.
    let refused = concat!(
        "[plugins.links.hints.jira]\n",
        "pattern = 'A'\n",
        "\n",
        "# my bad one\n",
        "[plugins.links.hints.bad]\n",
        "URL = 'x'\n",
        "pattern = 'B'\n",
    );
    let (mut fake, mut app, path, own) = links_settings("settings-map-refused", refused);
    assert_eq!(
        page_field(&app, own, &format!("entry-name:{}", at(&["hints", "bad"]))),
        "bad"
    );
    add(&mut fake, &mut app, own);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), refused);
    assert!(page_text(&app, own, "refused:hints").contains("bad"));
    let _ = std::fs::remove_dir_all(path.parent().unwrap());
}

/// Shows the section titled `title` of the settings page in `window`, as a
/// click on its row of the sidebar.
fn show_section(fake: &mut Fake, app: &mut App, window: WindowId, title: &str) {
    let (rows, _) = page_sidebar(app, window);
    let at = rows
        .iter()
        .position(|row| row == title)
        .unwrap_or_else(|| panic!("no section {title} in {rows:?}"));
    settings_event(
        fake,
        app,
        window,
        None,
        "sections",
        lokyr_kernel::plugins::view::UiEventKind::Select { item: at },
    );
    assert_eq!(page_text(app, window, "title"), title);
}

/// The rows of the settings page's sidebar in `window`, a heading's `# `
/// and its text, a section's its title, and the place of the one selected.
fn page_sidebar(app: &App, window: WindowId) -> (Vec<String>, Option<usize>) {
    let surface = &page_view(app, window).expect("its page's view").surface;
    let key = "sections".into();
    let list = surface.tree.by_key(&key).expect("the sidebar's sections");
    let Some(lokyr_kernel::plugins::view::Kind::List(sections)) = surface.tree.kind(list) else {
        panic!("a list");
    };
    let titles = sections
        .items
        .iter()
        .map(|item| {
            if item.heading {
                format!("# {}", item.texts[0])
            } else {
                item.texts[1].clone()
            }
        })
        .collect();
    let selected = surface
        .lists
        .state(&key)
        .and_then(lokyr_ui_core::list::ListState::selected);
    (titles, selected)
}

#[test]
fn a_search_of_the_settings_shows_its_sections_and_selects_the_one_chosen_of_their_items() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let (mut fake, mut app, _) = two_tabs();
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    let (all, _) = page_sidebar(&app, own);
    let search = |text: &str| UiEventKind::InputChanged {
        text: text.to_owned(),
        revision: 1,
    };
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "search",
        search("scrollbar"),
    );
    frames(&mut fake, &mut app, own);
    // The sections of the key alone, under their headings, the first
    // chosen and selected, as the first section, the agents', holds none.
    let (rows, selected) = page_sidebar(&app, own);
    assert!(!rows.is_empty() && rows.len() < all.len(), "{rows:?}");
    assert!(!rows.contains(&"Agents".to_owned()), "{rows:?}");
    assert_eq!(rows[0], "# Lokyr");
    assert_eq!(selected, Some(1));
    let first = rows[1].clone();
    assert_eq!(page_text(&app, own, "title"), first);
    page_button(&app, own, "choose:scrollbar");
    // The search emptied, every section back, the chosen one selected of
    // their items, past the search's last.
    settings_event(&mut fake, &mut app, own, None, "search", search(""));
    frames(&mut fake, &mut app, own);
    let (back, selected) = page_sidebar(&app, own);
    assert_eq!(back, all);
    let at = all.iter().position(|title| *title == first).unwrap();
    assert!(at >= rows.len(), "{at} of {rows:?}");
    assert_eq!(selected, Some(at));
    // Typed into, the search field holds its text; Escape empties it, its
    // keyboard kept, every section back; a second Escape goes out of it, to
    // the page, whose first field it is.
    assert_eq!(focused_key(&app, own), ("search".to_owned(), true));
    fake.send(
        &mut app,
        own,
        key_event(KeyCode::KeyX, "x", Modifiers::NONE, true),
    );
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "search"), "x");
    let escape = || key_event(KeyCode::Escape, "\u{1b}", Modifiers::NONE, true);
    fake.send(&mut app, own, escape());
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "search"), "");
    assert_eq!(focused_key(&app, own), ("search".to_owned(), true));
    assert_eq!(page_sidebar(&app, own).0, all);
    fake.send(&mut app, own, escape());
    frames(&mut fake, &mut app, own);
    assert_eq!(page_field(&app, own, "search"), "");
}

#[test]
fn the_keys_page_lists_the_defaults_and_a_default_changed_moves_its_shortcut() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let directory = super::installed::shelf("settings-bindings");
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n").unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    // The page of the keys, of its tab.
    click_tab(&mut fake, &mut app, own, 1);
    assert_eq!(page_shown(&app, own), "keys");
    assert_eq!(page_text(&app, own, "title"), "Keys");
    // The defaults, as the keymap has them, but those that a later one of
    // the same keys hides: New Tab's ⌘T among them.
    let rows = lokyr_kernel::config::schema::bindings(&app.config, &app.default_bindings, |_| None);
    let row = |command: &str, keys: &str| {
        rows.iter()
            .position(|binding| binding.command.as_deref() == Some(command) && binding.keys == keys)
    };
    let at = row("tabs.new", "cmd+t").expect("New Tab's default");
    assert_eq!(page_button(&app, own, &format!("keys:{at}")), "⌘T");
    assert_eq!(page_text(&app, own, &format!("command:{at}")), "New Tab");
    // ⌘W's, the tab's, the window's under it not listed.
    let close = row("tabs.close", "cmd+w").expect("Close Tab's default");
    assert_eq!(page_button(&app, own, &format!("keys:{close}")), "⌘W");
    assert_eq!(
        page_text(&app, own, &format!("command:{close}")),
        "Close Tab"
    );
    assert_eq!(row("window.close", "cmd+w"), None);
    assert!(row("window.close", "cmd+shift+w").is_some());
    // macOS's own, as Quit's, key caps of no change.
    let quit = row("app.quit", "cmd+q").expect("Quit's default");
    assert_eq!(page_text(&app, own, &format!("keys-text:{quit}")), "⌘Q");
    // Changed: its new keys and `false` for the old, in the file, and the
    // keymap's shortcut moved.
    keys_event(
        &mut fake,
        &mut app,
        own,
        &format!("keys:{at}"),
        UiEventKind::Click,
    );
    assert_eq!(
        focused_key(&app, own),
        (format!("keys-field:{at}"), true),
        "the recorder has the keyboard"
    );
    assert!(fake.recording_keys());
    // ⌥⌘T pressed, recorded and written.
    let alt_cmd = Modifiers {
        left_alt: true,
        ..super::CMD
    };
    fake.send(&mut app, own, key_event(KeyCode::KeyT, "t", alt_cmd, true));
    fake.send(&mut app, own, key_event(KeyCode::KeyT, "t", alt_cmd, false));
    frames(&mut fake, &mut app, own);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "# mine\n\n[keys]\n\"cmd+alt+t\" = \"tabs.new\"\n\"cmd+t\" = false\n"
    );
    let shortcut = app
        .keymap
        .shortcut("tabs.new")
        .map(|combo| combo.to_string());
    assert_eq!(shortcut.as_deref(), Some("cmd+alt+t"));
    let _ = std::fs::remove_dir_all(&directory);
}

/// The view of the settings' plugin's panel `id` in `window`.
fn panel_view<'a>(
    app: &'a App,
    window: WindowId,
    id: &str,
) -> Option<&'a super::super::chrome::SlotView> {
    app.windows[&window].chrome.iter().find(|view| {
        view.plugin == "lokyr/settings"
            && view.view == ViewId::Panel(lokyr_kernel::plugins::ui::PanelId(id.to_owned()))
    })
}

#[test]
fn add_records_a_shortcut_of_no_command_run_and_writes_the_binding_of_the_command_chosen() {
    use lokyr_kernel::plugins::view::UiEventKind;
    let directory = super::installed::shelf("settings-recorder");
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n").unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    // The page of the keys, of its tab.
    click_tab(&mut fake, &mut app, own, 1);
    assert_eq!(page_shown(&app, own), "keys");
    assert!(!fake.recording_keys());
    // Add opens the panel, whose recorder has the keyboard, the platform
    // recording the keys.
    keys_event(&mut fake, &mut app, own, "add-binding", UiEventKind::Click);
    frames(&mut fake, &mut app, own);
    let panel = panel_view(&app, own, "new-binding").expect("the panel");
    // In the middle of the window.
    let frame = panel.frame.expect("its place");
    let size = fake.window(own).unwrap().size.pixels;
    let middle = frame.x + frame.width / 2.0;
    assert!(
        (middle - size.width as f32 / 2.0).abs() <= 2.0,
        "{frame:?} of {size:?}"
    );
    let height = size.height as f32;
    let center = frame.y + frame.height / 2.0;
    assert!(
        center > height * 0.35 && center < height * 0.65,
        "{frame:?} of {size:?}"
    );
    assert_eq!(focused_key(&app, own), ("recorder".to_owned(), false));
    assert!(fake.recording_keys());
    // A terminal's window in front records nothing, its input method and
    // the menus' keys its own; the settings' window in front again records.
    fake.send(&mut app, own, WindowEvent::Focused(false));
    fake.send(&mut app, first, WindowEvent::Focused(true));
    assert!(!fake.recording_keys());
    fake.send(&mut app, first, WindowEvent::Focused(false));
    fake.send(&mut app, own, WindowEvent::Focused(true));
    assert!(fake.recording_keys());
    // ⌘N, New Window's, recorded and told as taken, no window opened.
    let windows = |app: &App| app.workspace.windows().count();
    let before = windows(&app);
    fake.send(
        &mut app,
        own,
        key_event(KeyCode::KeyN, "n", super::CMD, true),
    );
    fake.send(
        &mut app,
        own,
        key_event(KeyCode::KeyN, "n", super::CMD, false),
    );
    frames(&mut fake, &mut app, own);
    assert_eq!(windows(&app), before, "no window opened");
    let panel = panel_view(&app, own, "new-binding").unwrap();
    let recorder = panel.surface.fields.state(&"recorder".into()).unwrap();
    assert_eq!(recorder.text(), "⌘N");
    let tree = &panel.surface.tree;
    let taken = tree
        .by_key(&"taken".into())
        .and_then(|node| tree.kind(node))
        .map(|kind| format!("{kind:?}"));
    assert!(
        taken
            .as_deref()
            .is_some_and(|taken| taken.contains("New Window")),
        "{taken:?}"
    );
    // ⇧⌘Y, of no binding, and a command chosen: Add writes it.
    let shift_cmd = Modifiers {
        shift: true,
        ..super::CMD
    };
    fake.send(
        &mut app,
        own,
        key_event(KeyCode::KeyY, "Y", shift_cmd, true),
    );
    fake.send(
        &mut app,
        own,
        key_event(KeyCode::KeyY, "Y", shift_cmd, false),
    );
    frames(&mut fake, &mut app, own);
    let panel = panel_view(&app, own, "new-binding").unwrap();
    let recorder = panel.surface.fields.state(&"recorder".into()).unwrap();
    assert_eq!(recorder.text(), "⇧⌘Y");
    // The commands' menu, the platform's own, of a submenu each category,
    // whose Clear is chosen.
    settings_event(
        &mut fake,
        &mut app,
        own,
        Some("new-binding"),
        "choose-command",
        UiEventKind::Click,
    );
    frames(&mut fake, &mut app, own);
    let (shown, _, menu) = fake
        .context_menus()
        .last()
        .cloned()
        .expect("the commands' menu");
    assert_eq!(shown, own);
    let titles: Vec<String> = menu
        .items
        .iter()
        .filter_map(|item| match item {
            lokyr_platform_core::MenuItem::Submenu(menu) => Some(menu.title.clone()),
            _ => None,
        })
        .collect();
    assert!(titles.contains(&"Windows".to_owned()), "{titles:?}");
    fake.send(
        &mut app,
        own,
        WindowEvent::ContextCommand("command-item:pane.clear".to_owned()),
    );
    fake.send(&mut app, own, WindowEvent::ContextMenuClosed);
    frames(&mut fake, &mut app, own);
    settings_event(
        &mut fake,
        &mut app,
        own,
        Some("new-binding"),
        "confirm",
        UiEventKind::Click,
    );
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "# mine\n\n[keys]\n\"cmd+shift+y\" = \"pane.clear\"\n"
    );
    frames(&mut fake, &mut app, own);
    assert!(panel_view(&app, own, "new-binding").is_none(), "closed");
    assert!(!fake.recording_keys(), "the keys no longer recorded");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_settings_window_shows_no_notice_which_the_terminals_windows_do() {
    let (mut fake, mut app, first) = two_tabs();
    app.report(
        &mut fake,
        Diagnostic::new(
            lokyr_kernel::commands::Code::InvalidConfig,
            "line 1",
            lokyr_kernel::diagnostics::About::Config,
        ),
    );
    frames(&mut fake, &mut app, first);
    let card = |app: &App, window: WindowId| {
        app.windows[&window]
            .chrome
            .iter()
            .any(|view| view.view == super::super::notice_card::notice_view())
    };
    assert!(card(&app, first), "the terminal's window shows it");
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    frames(&mut fake, &mut app, own);
    assert!(!card(&app, own), "the settings' window shows none");
    frames(&mut fake, &mut app, first);
    assert!(card(&app, first), "the terminal's window shows it still");
}

#[test]
fn a_menu_s_highlighted_family_or_style_shows_in_the_panes_until_it_closes() {
    let (mut fake, mut app, _) = two_tabs();
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Font");
    // The families' pop-up button, whose menu is the platform's own: its
    // item highlighted shows in the panes, and goes as the menu closes of
    // no choice.
    click_page_node(&mut fake, &mut app, own, "choose:family");
    let (_, _, menu) = fake
        .context_menus()
        .last()
        .cloned()
        .expect("the platform's menu");
    assert!(menu.pop_up.is_some(), "a pop-up button's");
    let families = page_choices(&app, own, "choose:family");
    let at = families.len() - 1;
    fake.send(
        &mut app,
        own,
        WindowEvent::ContextHighlighted(Some(format!("pop-up:{at}"))),
    );
    frames(&mut fake, &mut app, own);
    assert_eq!(app.font_preview, None, "not before the item rests");
    let rested = || Instant::now() + Duration::from_millis(200);
    fake.fire_timers(&mut app, rested());
    frames(&mut fake, &mut app, own);
    assert_eq!(app.font_preview.as_deref(), Some(families[at].as_str()));
    fake.send(&mut app, own, WindowEvent::ContextHighlighted(None));
    fake.send(&mut app, own, WindowEvent::ContextMenuClosed);
    frames(&mut fake, &mut app, own);
    assert_eq!(app.font_preview, None, "the font in force back");
    // A style of the family in force, of the regular face.
    click_page_node(&mut fake, &mut app, own, "choose:style");
    let styles = page_choices(&app, own, "choose:style");
    let at = styles.len() - 1;
    fake.send(
        &mut app,
        own,
        WindowEvent::ContextHighlighted(Some(format!("pop-up:{at}"))),
    );
    fake.fire_timers(&mut app, rested());
    frames(&mut fake, &mut app, own);
    assert_eq!(
        app.font_in_force()
            .style
            .map(|style| style.to_string())
            .as_deref(),
        Some(styles[at].as_str())
    );
    fake.send(&mut app, own, WindowEvent::ContextMenuClosed);
    frames(&mut fake, &mut app, own);
    assert!(app.style_preview.is_empty(), "the style in force back");
}

#[test]
fn a_family_chosen_in_the_settings_comments_out_the_styles_that_it_lacks_and_shows() {
    use lokyr_kernel::plugins::view::UiEventKind;
    // Menlo, of a bold face, and the tests' Mono, of a regular one alone.
    let directory = super::installed::shelf("settings-family-styles");
    let path = directory.join("config.toml");
    std::fs::write(
        &path,
        "# mine\n[font]\nfamily = \"Menlo\"\nbold-style = \"Bold\"\n",
    )
    .unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    show_section(&mut fake, &mut app, own, "Font");
    let at = page_choices(&app, own, "choose:family")
        .iter()
        .position(|family| family == "Mono")
        .expect("the tests' Mono");
    // Chosen: its styles that Mono lacks commented out, the font in force
    // Mono's, the page's pop-up button too.
    settings_event(
        &mut fake,
        &mut app,
        own,
        None,
        "choose:family",
        UiEventKind::Select { item: at },
    );
    let written = std::fs::read_to_string(&path).unwrap();
    assert!(written.contains("family = \"Mono\""), "{written}");
    assert!(written.contains("# bold-style = \"Bold\""), "{written}");
    assert_eq!(
        app.config
            .font
            .family
            .as_ref()
            .map(ToString::to_string)
            .as_deref(),
        Some("Mono")
    );
    frames(&mut fake, &mut app, own);
    assert_eq!(page_button(&app, own, "choose:family"), "Mono");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_settings_window_is_opaque_whatever_the_config_s_opacity() {
    let directory = super::installed::shelf("settings-opaque");
    let path = directory.join("config.toml");
    std::fs::write(
        &path,
        "[window]\nbackground-opacity = 0.8\nbackground-blur = 20\n",
    )
    .unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, first, WindowEvent::Frame);
    assert!(
        fake.window(first).unwrap().translucent.is_some(),
        "a terminal's"
    );
    // The settings' window: of no backdrop, its background whole.
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    frames(&mut fake, &mut app, own);
    assert_eq!(fake.window(own).unwrap().translucent, None);
    let background = app.windows[&own]
        .shown
        .as_ref()
        .map(|shown| shown.background)
        .expect("drawn");
    assert_eq!(background.alpha, 1.0);
    // Nothing to show opaque there: View › Use Transparency dimmed, and
    // the command does nothing to it.
    assert!(!fake.command_enabled(OPACITY) && !fake.command_checked(OPACITY));
    fake.send_app(&mut app, AppEvent::Command(OPACITY.to_owned()));
    assert!(!app.windows[&own].opaque);
    // The terminal's window in front again, the item enabled and ticked.
    fake.send(&mut app, own, WindowEvent::Focused(false));
    fake.send(&mut app, first, WindowEvent::Focused(true));
    assert!(fake.command_enabled(OPACITY) && fake.command_checked(OPACITY));
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_themes_page_previews_each_theme_of_its_colors_and_a_card_names_it_in_the_config() {
    let directory = super::installed::shelf("settings-themes");
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n").unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    // The Themes page, the settings' plugin's second, by its tab.
    let at = app
        .settings
        .pages
        .iter()
        .position(|page| page.id == "themes")
        .expect("the themes' page");
    assert_eq!(app.settings.pages[at].title, "Themes");
    click_tab(&mut fake, &mut app, own, at);
    frames(&mut fake, &mut app, own);
    assert_eq!(page_shown(&app, own), "themes");
    // A progress while the list is read off the main thread, then the
    // cards of the appearance in force, whose previews' colors the app
    // keeps.
    let has = |app: &App, key: &str| {
        page_view(app, own).is_some_and(|view| view.surface.tree.by_key(&key.into()).is_some())
    };
    assert!(has(&app, "themes-loading"), "the progress");
    let deadline = Instant::now() + Duration::from_secs(10);
    while !has(&app, "theme:light:Lokyr Light") && Instant::now() < deadline {
        fake.send_app(&mut app, AppEvent::Wake);
        frames(&mut fake, &mut app, own);
        std::thread::sleep(Duration::from_millis(5));
    }
    // The light ones, as the tests' appearance is light.
    assert!(
        has(&app, "theme:light:Lokyr Light"),
        "the light themes' cards"
    );
    assert!(!has(&app, "themes-loading"));
    assert!(app.previews.contains_key("Lokyr Light"));
    // A card's click names its theme in `[theme]` for its appearance: at
    // once of the appearance in force, the light one.
    let click = |app: &mut App, card: &str| {
        app.ui_events.push((
            "lokyr/settings".to_owned(),
            UiEvent {
                view: ViewId::Page("themes".to_owned()),
                key: card.into(),
                kind: lokyr_kernel::plugins::view::UiEventKind::Click,
            },
        ));
    };
    click(&mut app, "theme:light:Lokyr Light");
    frames(&mut fake, &mut app, own);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "# mine\n\n[theme]\nlight = \"Lokyr Light\"\n"
    );
    // Of the other: a question on the settings window, of it alone or
    // both; for it alone, named for the dark appearance.
    let alerts = fake.alerts().len();
    click(&mut app, "theme:dark:Lokyr Dark");
    frames(&mut fake, &mut app, own);
    let asked = fake.alerts().last().cloned().expect("a question");
    assert_eq!(fake.alerts().len(), alerts + 1);
    assert_eq!(asked.window, Some(own));
    assert_eq!(
        asked.alert.message,
        "Use “Lokyr Dark” for the dark appearance alone, or for both?"
    );
    assert_eq!(
        asked.alert.buttons,
        ["Dark Only", "Light and Dark", "Cancel"]
    );
    fake.answer_alert(&mut app, asked.id, 0);
    frames(&mut fake, &mut app, own);
    assert_eq!(
        std::fs::read_to_string(&path).unwrap(),
        "# mine\n\n[theme]\nlight = \"Lokyr Light\"\ndark = \"Lokyr Dark\"\n"
    );
    // A card's context menu, the platform's own, at the pointer, of Use,
    // Edit, dimmed of a built-in theme, and Duplicate….
    let at = lokyr_platform_core::Point { x: 333.0, y: 222.0 };
    fake.set_pointer(own, at);
    app.ui_events.push((
        "lokyr/settings".to_owned(),
        UiEvent {
            view: ViewId::Page("themes".to_owned()),
            key: "theme:light:Lokyr Light".into(),
            kind: lokyr_kernel::plugins::view::UiEventKind::ContextMenu,
        },
    ));
    frames(&mut fake, &mut app, own);
    let (shown, point, menu) = fake.context_menus().last().cloned().expect("the menu");
    assert_eq!((shown, point), (own, at));
    let titles: Vec<&str> = menu
        .items
        .iter()
        .filter_map(|item| match item {
            lokyr_platform_core::MenuItem::Command { title, .. } => Some(title.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(titles, ["Use", "Edit", "Duplicate…", "Rename…"]);
    assert_eq!(menu.dimmed, ["theme-edit", "theme-rename"]);
    let _ = std::fs::remove_dir_all(&directory);
}

/// The manifest of [`Part`], of its page.
const PART: &str = concat!(
    "[plugin]\nname = \"lokyr/part\"\nkind = \"builtin\"\nlicense = \"MIT\"\n",
    "[contributes]\npages = [{ id = \"part\", icon = \"settings\" }]\n",
);

/// A plugin of a page of a part of the theme Other: a box of its terminal's
/// background round a text and a terminal's specimen; its command shows
/// Other's background of another color before it is written; it counts the
/// changes of the themes that it hears.
struct Part(Rc<RefCell<u32>>);

impl plugins::Plugin for Part {
    fn activate(&mut self, cx: &mut plugins::Cx<'_>) -> Result<(), Error> {
        cx.subscribe(&["theme-changed"])?;
        cx.register_command(Command {
            name: "part.preview".to_owned(),
            title: "Preview".to_owned(),
            category: Category::View,
            capabilities: Vec::new(),
            params: Vec::new(),
            when: None,
        })
    }

    fn on_command(&mut self, cx: &mut plugins::Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        cx.preview_theme_value("Other", "background", Some("#303030"))
    }

    fn on_event(
        &mut self,
        cx: &mut plugins::Cx<'_>,
        events: &[plugins::Event],
    ) -> Result<(), Error> {
        for event in events {
            match event {
                plugins::Event::PageShown(page) => {
                    cx.request_render(ViewId::Page(page.clone()))?;
                }
                plugins::Event::ThemeChanged => *self.0.borrow_mut() += 1,
                _ => {}
            }
        }
        Ok(())
    }

    fn render(&mut self, _: &mut plugins::Cx<'_>, _: &ViewId) -> Option<plugins::view::Node> {
        use plugins::view::{Node, Style, Token};
        let part = Node::themed("Other", vec![Node::text("part"), Node::terminal_specimen()])
            .style(Style {
                background: Some(Token::from("terminal.bg")),
                ..Style::default()
            });
        Some(part)
    }
}

#[test]
fn the_settings_window_draws_of_lokyr_s_own_theme_and_a_view_s_part_of_the_theme_that_it_names() {
    let theme = |background: &str| {
        format!(
            "[terminal]\nbackground = \"{background}\"\nforeground = \"#e0e0e0\"\npalette = [{}]\n",
            ["\"#000000\""; 16].join(", ")
        )
    };
    let directory =
        std::env::temp_dir().join(format!("lokyr-app-settings-part-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&directory);
    std::fs::create_dir_all(directory.join("themes")).unwrap();
    std::fs::write(directory.join("themes/Mine.toml"), theme("#102030")).unwrap();
    let other = directory.join("themes/Other.toml");
    std::fs::write(&other, theme("#405060")).unwrap();
    let path = directory.join("config.toml");
    std::fs::write(
        &path,
        concat!(
            "[theme]\nlight = \"Mine\"\ndark = \"Mine\"\n\n",
            "[plugins.plugin-manager]\nenabled = false\n\n[plugins.settings]\nenabled = false\n",
        ),
    )
    .unwrap();
    let heard = Rc::new(RefCell::new(0));
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    app.plugins
        .add_builtin(PART, Box::new(Part(Rc::clone(&heard))))
        .unwrap();
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    app.windows.get_mut(&window).unwrap().surface = Some(fakes::Surface::default());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    frames(&mut fake, &mut app, window);
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    let rgb = |hex: u32| Color::from_rgb8((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
    let fills = |app: &App| -> Vec<Color> {
        let shown = app.windows[&own].shown.as_ref().expect("a frame");
        shown
            .items
            .iter()
            .flat_map(|item| match item {
                Item::Shapes(shapes) => shapes.iter().map(|shape| shape.fill).collect(),
                _ => Vec::new(),
            })
            .collect()
    };
    // The terminal's window of the theme in force; the settings' of Lokyr's
    // own of the appearance, its background and its tokens.
    let terminal = app.windows[&window].shown.as_ref().expect("a frame");
    assert_eq!(terminal.background, rgb(0x102030));
    let built_in = lokyr_ui_core::theme::Theme::builtin();
    let lokyr = built_in.variant(fake.appearance() == Appearance::Dark);
    let background = lokyr.colors.background;
    let state = &app.windows[&own];
    assert_eq!(
        state.shown.as_ref().expect("a frame").background,
        Color::from_rgb8(background.r, background.g, background.b)
    );
    let tokens = &state.chrome_tokens.as_ref().expect("its tokens").1;
    for token in ["panel.bg", "text", "accent"] {
        assert_eq!(tokens.get(token), lokyr.tokens.get(token), "{token}");
    }
    // The part of the theme that it names: its box of that theme's
    // background, its specimen that theme's, and its file watched.
    assert!(fills(&app).contains(&rgb(0x405060)));
    assert!(!fills(&app).contains(&rgb(0x102030)));
    let shown = app.windows[&own].shown.as_ref().expect("a frame");
    assert!(
        shown
            .items
            .iter()
            .any(|item| matches!(item, Item::Cells(_)))
    );
    assert!(app.theme_files.paths.contains(&other));
    // Its file saved: the part of its new color, which the plugins hear
    // once.
    *heard.borrow_mut() = 0;
    std::fs::write(&other, theme("#506070")).unwrap();
    super::themes::changed(&mut fake, &mut app);
    frames(&mut fake, &mut app, own);
    assert!(fills(&app).contains(&rgb(0x506070)));
    assert_eq!(*heard.borrow(), 1);
    // A value shown before it is written, of the themes' list read, which
    // the request is checked against.
    let deadline = Instant::now() + Duration::from_secs(10);
    while app.theme_catalog.borrow().listed.is_none() && Instant::now() < deadline {
        pickers::theme_list(
            &app.theme_catalog,
            (&app.theme_places(), app.waker.as_ref()),
            fake.appearance(),
            &app.config.theme,
        );
        app.take_themes(&mut fake);
        std::thread::sleep(Duration::from_millis(5));
    }
    fake.send_app(&mut app, AppEvent::Command("part.preview".to_owned()));
    frames(&mut fake, &mut app, own);
    assert!(fills(&app).contains(&rgb(0x303030)));
    assert_eq!(*heard.borrow(), 2);
    // The terminal's window as it was.
    frames(&mut fake, &mut app, window);
    let terminal = app.windows[&window].shown.as_ref().expect("a frame");
    assert_eq!(terminal.background, rgb(0x102030));
    let _ = std::fs::remove_dir_all(&directory);
}

/// How far the nodes of the page's view in `window` spill past its right
/// edge, and past its bottom out of a scroll area, in points, and the key
/// of the node that spills most past its right edge.
fn page_spill(fake: &Fake, app: &App, window: WindowId) -> (f32, f32, String) {
    use lokyr_kernel::plugins::view::Kind;
    let view = page_view(app, window).expect("the page's view");
    let frame = view.frame.expect("its frame");
    let (tree, layout) = (&view.surface.tree, &view.surface.layout);
    let scale = fake.window(window).unwrap().size.scale as f32;
    let (mut right, mut bottom, mut worst) = (0.0_f32, 0.0_f32, String::new());
    let mut nodes: Vec<(lokyr_ui_core::tree::NodeId, bool)> =
        tree.root().into_iter().map(|root| (root, false)).collect();
    while let Some((id, scrolled)) = nodes.pop() {
        if let Some(at) = layout.frame(tree, id) {
            let past = (at.x + at.width - frame.width) / scale;
            if past > right {
                right = past;
                worst = tree.key(id).map_or_else(String::new, |key| key.0.clone());
            }
            if !scrolled {
                bottom = bottom.max((at.y + at.height - frame.height) / scale);
            }
        }
        let inside = scrolled || matches!(tree.kind(id), Some(Kind::Scroll | Kind::List(_)));
        nodes.extend(tree.children(id).iter().map(|&child| (child, inside)));
    }
    (right, bottom, worst)
}

#[test]
fn the_themes_page_s_cards_flow_to_the_window_s_width_each_as_wide_on_every_row() {
    let directory = super::installed::shelf("settings-cards");
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n").unwrap();
    // Ten light themes, of the built-in one, to fill some rows.
    std::fs::create_dir_all(directory.join("themes")).unwrap();
    for at in 1..10 {
        std::fs::write(
            directory.join(format!("themes/Paper {at}.toml")),
            format!(
                "[terminal]\nbackground = \"#f{at}f{at}f0\"\nforeground = \"#202020\"\npalette = [{}]\n",
                ["\"#000000\""; 16].join(", ")
            ),
        )
        .unwrap();
    }
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    let at = app
        .settings
        .pages
        .iter()
        .position(|page| page.id == "themes")
        .expect("the themes' page");
    click_tab(&mut fake, &mut app, own, at);
    let has = |app: &App, key: &str| {
        page_view(app, own).is_some_and(|view| view.surface.tree.by_key(&key.into()).is_some())
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    while !has(&app, "theme:light:Lokyr Light") && Instant::now() < deadline {
        fake.send_app(&mut app, AppEvent::Wake);
        frames(&mut fake, &mut app, own);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        has(&app, "theme:light:Lokyr Light"),
        "the light themes' cards"
    );
    // The cards' rows at a width: each card's left edge and width, by its
    // row's top, in points, and the room that they share.
    let rows = |fake: &mut Fake, app: &mut App, width: f64| {
        fake.send(
            app,
            own,
            WindowEvent::Resized(points(width, super::super::settings_tab::WINDOW.height)),
        );
        frames(fake, app, own);
        let scale = fake.window(own).unwrap().size.scale as f32;
        let view = page_view(app, own).expect("the page's view");
        let (tree, layout) = (&view.surface.tree, &view.surface.layout);
        let cards = tree
            .by_key(&"themes-cards:light".into())
            .expect("the cards");
        let room = layout.frame(tree, cards).unwrap().width / scale;
        let mut rows: Vec<(f32, Vec<(f32, f32)>)> = Vec::new();
        for &card in tree.children(cards) {
            let frame = layout.frame(tree, card).unwrap();
            let place = ((frame.x / scale).round(), frame.width / scale);
            match rows.last_mut() {
                Some((top, row)) if (*top - frame.y / scale).abs() < 0.5 => row.push(place),
                _ => rows.push((frame.y / scale, vec![place])),
            }
        }
        (room, rows)
    };
    // Two to a row at the window's least width, three at the width that
    // it opens at, more in a wide one: as many of 220 points at least, 12
    // apart, as the room takes, each as wide, on a short last row too.
    let mut across = Vec::new();
    for width in [
        super::super::settings_tab::LEAST.width,
        super::super::settings_tab::WINDOW.width,
        1600.0,
    ] {
        let (room, rows) = rows(&mut fake, &mut app, width);
        let count = ((room + 12.0) / (220.0 + 12.0)).floor();
        let each = (room - 12.0 * (count - 1.0)) / count;
        assert!(rows.len() > 1, "{width}: {rows:?}");
        for (top, row) in &rows {
            assert!(row.len() <= count as usize, "{width}: {top} {row:?}");
            for (column, &(x, card)) in row.iter().enumerate() {
                assert!((card - each).abs() < 0.5, "{width}: {card} of {each}");
                let left = rows[0].1[column].0;
                assert!((x - left).abs() < 0.5, "{width}: {x} under {left}");
            }
        }
        assert_eq!(rows[0].1.len(), count as usize, "{width}: {room}");
        across.push(count as usize);
    }
    assert_eq!(across[..2], [2, 3], "{across:?}");
    assert!(across[2] >= 5, "{across:?}");
    let _ = std::fs::remove_dir_all(&directory);
}

#[test]
fn the_settings_window_keeps_a_least_size_that_every_page_fits() {
    let directory = super::installed::shelf("settings-least");
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n").unwrap();
    let drawing = Drawing::new(FontConfig::default()).unwrap();
    let mut fake = Fake::default();
    let mut app = App::new(
        Some(drawing),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    // The platform keeps the window no smaller, by its edges or corners;
    // the terminals' windows of no least size.
    let least = super::super::settings_tab::LEAST;
    assert_eq!(fake.window(own).unwrap().min_size, Some(least));
    assert_eq!(fake.window(first).unwrap().min_size, None);
    // At that size each page shows whole: no node past its right edge,
    // nor past its bottom but in a scroll area. The Themes page of either
    // appearance, its cards loaded; not the Theme Editor, whose previews a
    // window narrower than it opens cuts.
    fake.send(
        &mut app,
        own,
        WindowEvent::Resized(points(least.width, least.height)),
    );
    frames(&mut fake, &mut app, own);
    let pages: Vec<String> = app
        .settings
        .pages
        .iter()
        .map(|page| page.id.clone())
        .collect();
    assert!(pages.len() >= 4, "{pages:?}");
    let has = |app: &App, key: &str| {
        page_view(app, own).is_some_and(|view| view.surface.tree.by_key(&key.into()).is_some())
    };
    for (at, id) in pages.iter().enumerate() {
        click_tab(&mut fake, &mut app, own, at);
        assert_eq!(&page_shown(&app, own), id);
        let sides: &[&str] = if id == "themes" {
            &["light", "dark"]
        } else {
            &[""]
        };
        for side in sides {
            if !side.is_empty() {
                app.ui_events.push((
                    "lokyr/settings".to_owned(),
                    UiEvent {
                        view: ViewId::Page("themes".to_owned()),
                        key: format!("themes-side:{side}").as_str().into(),
                        kind: lokyr_kernel::plugins::view::UiEventKind::Click,
                    },
                ));
                let card = format!(
                    "theme:{side}:Lokyr {}",
                    if *side == "light" { "Light" } else { "Dark" }
                );
                let deadline = Instant::now() + Duration::from_secs(10);
                while !has(&app, &card) && Instant::now() < deadline {
                    fake.send_app(&mut app, AppEvent::Wake);
                    frames(&mut fake, &mut app, own);
                    std::thread::sleep(Duration::from_millis(5));
                }
                assert!(has(&app, &card), "{card}");
            }
            let (right, bottom, worst) = page_spill(&fake, &app, own);
            assert!(
                right <= 0.0 && bottom <= 0.0,
                "{id} {side}: {right} past the right edge ({worst}), {bottom} past the bottom"
            );
        }
    }
    let _ = std::fs::remove_dir_all(&directory);
}

/// Opens the settings' window of an app whose terminal's font is `size`
/// points, on a screen of `room` where one is told, and shows the Theme
/// Editor; the app, its platform, and the window.
fn editor_at(size: f64, room: Option<Size>) -> (Fake, App, WindowId, std::path::PathBuf) {
    let directory = super::installed::shelf(&format!("settings-editor-{size}"));
    let path = directory.join("config.toml");
    std::fs::write(&path, "# mine\n").unwrap();
    let font = FontConfig {
        size: lokyr_text_core::Size::try_from(size).unwrap(),
        ..FontConfig::default()
    };
    let mut fake = Fake::default();
    fake.screen_room = room;
    let mut app = App::new(
        Some(Drawing::new(font).unwrap()),
        Config::read(&path).unwrap(),
        Some(path.clone()),
    )
    .with_program(idle());
    fake.start(&mut app);
    let first = fake.windows().next().unwrap();
    app.windows.get_mut(&first).unwrap().surface = Some(fakes::Surface::default());
    let own = open(&mut fake, &mut app, SETTINGS_TAB);
    let themes = app
        .settings
        .pages
        .iter()
        .position(|page| page.id == "themes")
        .expect("the Themes page");
    click_tab(&mut fake, &mut app, own, themes);
    app.ui_events.push((
        "lokyr/settings".to_owned(),
        UiEvent {
            view: ViewId::Page("themes".to_owned()),
            key: "themes-side:editor".into(),
            kind: lokyr_kernel::plugins::view::UiEventKind::Click,
        },
    ));
    let shown = |app: &App| {
        page_view(app, own).is_some_and(|view| {
            view.surface
                .tree
                .by_key(&"editor-terminal".into())
                .is_some()
        })
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    while !shown(&app) && Instant::now() < deadline {
        fake.send_app(&mut app, AppEvent::Wake);
        frames(&mut fake, &mut app, own);
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(shown(&app), "the Editor's terminal's specimen");
    (fake, app, own, directory)
}

/// How far the Theme Editor's terminal's specimen and the scroll bar
/// beside it go past their card's room, its padding of 4 points in, in
/// points: none of a specimen that shows whole.
fn specimen_spill(fake: &Fake, app: &App, window: WindowId) -> f32 {
    let view = page_view(app, window).expect("the page's view");
    let (tree, layout) = (&view.surface.tree, &view.surface.layout);
    let scale = fake.window(window).unwrap().size.scale as f32;
    let bar = tree
        .by_key(&"editor-part:scrollbar".into())
        .expect("the specimen's scroll bar");
    let row = tree.parent(bar).expect("the specimen's card");
    let card = layout.frame(tree, row).expect("its frame");
    let room = card.x + card.width - 4.0 * scale;
    tree.children(row)
        .iter()
        .filter_map(|&child| layout.frame(tree, child))
        .map(|at| (at.x + at.width - room) / scale)
        .fold(f32::MIN, f32::max)
}

#[test]
fn the_settings_window_opens_wide_enough_for_the_editor_s_specimen_of_the_font() {
    let window = super::super::settings_tab::WINDOW;
    // The default font's specimen fits the window of its own size; a
    // larger font's opens it wider, so that it shows whole, and no wider.
    for size in [13.0, 18.0, 24.0] {
        let (mut fake, mut app, own, directory) = editor_at(size, None);
        let opened = fake.window(own).unwrap().size.points;
        assert!(opened.width >= window.width, "{size}: {opened:?}");
        assert_eq!(opened.height, window.height, "{size}");
        let spill = specimen_spill(&fake, &app, own);
        assert!(spill <= 0.5, "{size} at {}: {spill} past", opened.width);
        if size == 13.0 {
            assert_eq!(opened.width, window.width);
        } else {
            assert!(opened.width > window.width, "{size}: {opened:?}");
            fake.send(
                &mut app,
                own,
                WindowEvent::Resized(points(opened.width - 2.0, opened.height)),
            );
            frames(&mut fake, &mut app, own);
            let spill = specimen_spill(&fake, &app, own);
            assert!(spill >= 1.0, "{size} at {}: {spill}", opened.width - 2.0);
        }
        let _ = std::fs::remove_dir_all(&directory);
    }
    // No wider than the screen that it opens on.
    let room = Size {
        width: 1100.0,
        height: 900.0,
    };
    let (fake, _app, own, directory) = editor_at(24.0, Some(room));
    assert_eq!(fake.window(own).unwrap().size.points.width, room.width);
    let _ = std::fs::remove_dir_all(&directory);
}
