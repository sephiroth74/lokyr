//! Quick Look of the link or the path under the pointer: the trackpad's
//! force click, its key and the context menu's item; the places where a
//! force click does nothing; and the preview's hold of the focus, which the
//! plugins hear of once it closes.

use lokyr_kernel::plugins::ui::{PanelId, ViewId};

use super::marks::{framed_until, plugin_notice};
use super::*;

/// The config of a force click bound to a command that would do something
/// everywhere, whose runs the font's size tells.
const ANYWHERE: &str = "[keys]\n\"force-click\" = \"font.bigger\"\n";

/// A force click at `position`, with `mods`.
fn force_click(position: Point, mods: Modifiers) -> WindowEvent {
    WindowEvent::ForceClick { position, mods }
}

/// The left button's press at `at`, harder, then its release.
fn press_harder(fake: &mut Fake, app: &mut App, window: WindowId, at: Point) {
    let none = Modifiers::NONE;
    fake.send(app, window, click(true, at, none, 1));
    fake.send(app, window, force_click(at, none));
    fake.send(app, window, click(false, at, none, 1));
}

/// The middle of the cell at `col` and `row` of the first pane of
/// `window`'s last layout, in points.
fn cell_of_first(fake: &Fake, app: &App, window: WindowId, (col, row): (u16, u16)) -> Point {
    let scale = fake.window(window).unwrap().size.scale;
    let first = app.windows[&window].views[0];
    let (rect, grid) = (first.rect, first.grid);
    let at = |start: i32, size: u16, count: u16| {
        (f64::from(start) + f64::from(size) * (f64::from(count) + 0.5)) / scale
    };
    Point {
        x: at(rect.x, grid.cell_width, col),
        y: at(rect.y, grid.cell_height, row),
    }
}

/// The path that `path`'s links lead to.
fn real(path: &str) -> String {
    std::fs::canonicalize(path).unwrap().display().to_string()
}

/// The places that the app showed in the preview, in their order.
fn previewed(fake: &Fake) -> Vec<String> {
    let shown = fake.previewed().iter();
    shown.map(|(_, place)| place.clone()).collect()
}

/// Whether the quick terminal `quick` shows.
fn shows_quick(fake: &Fake, quick: WindowId) -> bool {
    fake.window(quick).unwrap().quick.unwrap().is_some()
}

#[test]
fn a_force_click_shows_the_page_the_file_or_the_folder_under_it() {
    let (mut fake, mut app, window) = configured("", links());
    // Without the focus, whose click gives it, nothing.
    press_harder(&mut fake, &mut app, window, cell(3, 0));
    assert!(fake.previewed().is_empty());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // The URL, a file, a program, which does not run, and a folder: at
    // once, of no question, though the config asks before each opens.
    for col in [3, 22, 33, 46] {
        press_harder(&mut fake, &mut app, window, cell(col, 0));
        resolved(&mut fake, &mut app);
        // A click gives the window the keyboard back from the preview.
        fake.send(&mut app, window, WindowEvent::Focused(true));
    }
    let shown = [
        "https://lokyr.dev/x".to_owned(),
        real("/etc/hosts"),
        real("/usr/bin/true"),
        real("/usr"),
    ];
    assert_eq!(previewed(&fake), shown);
    assert!(fake.previewed().iter().all(|(over, _)| *over == window));
    assert!(fake.opened().is_empty() && fake.alerts().is_empty());
    assert_eq!(selected_text(&app, window), None);
    // On nothing, and with a modifier that no binding has, nothing, and no
    // notice of it.
    press_harder(&mut fake, &mut app, window, cell(60, 0));
    fake.send(&mut app, window, force_click(cell(3, 0), SHIFT));
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake).len(), shown.len());
    assert_eq!(plugin_notice(&app), None);
}

#[test]
fn a_force_click_shows_what_is_under_it_where_a_program_takes_the_mouse_too() {
    let program = shell(concat!(
        "stty raw -echo; printf '\\033[?1000h\\033[?1006h/etc/hosts\\r\\n'; ",
        "echo ready; cat -v"
    ));
    let (mut fake, mut app, window) = configured("", program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    press_harder(&mut fake, &mut app, window, cell(3, 0));
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake), [real("/etc/hosts")]);
    // The press and the release are the program's as ever, and no more.
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "^[[<0;4;1M^[[<0;4;1m")
    });
}

#[test]
fn the_press_of_a_force_click_that_does_something_moves_no_prompt_s_cursor() {
    let (mut fake, mut app, window) = configured(ANYWHERE, prompt_shell(";cl=line"));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "$ echo hello")
    });
    let row = prompt_row(&app, window);
    press_harder(&mut fake, &mut app, window, cell(4, row));
    assert_eq!(app.font_size, Some(14.0));
    // The key alone reaches the shell, and no arrow before it.
    fake.send(&mut app, window, key());
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "sent "));
    assert!(
        screen(&app, window)
            .iter()
            .any(|line| line.trim_end() == "sent 61"),
        "{:?}",
        screen(&app, window)
    );
}

#[test]
fn a_force_click_on_nothing_leaves_the_press_a_click_of_the_prompt_s() {
    let (mut fake, mut app, window) = configured("", prompt_shell(";cl=line"));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "$ echo hello")
    });
    let row = prompt_row(&app, window);
    press_harder(&mut fake, &mut app, window, cell(11, row));
    // The cursor goes from after `hello` onto its last letter.
    run_until(&mut fake, &mut app, |_, app| {
        shows(app, window, "sent 1b5b44")
    });
    assert!(fake.previewed().is_empty());
}

/// The app of two panes side by side, each running [`links`], the right one
/// with the keyboard: with the window, the left one.
fn split_links() -> (Fake, App, WindowId, PaneId) {
    let (mut fake, mut app, window) = configured("", links());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let first = app.focused(window).unwrap();
    let right = Args::from([(
        "direction".to_owned(),
        lokyr_kernel::commands::Value::String("right".to_owned()),
    )]);
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        app.windows[&window].views.len() == 2 && shows(app, window, "ready")
    });
    assert_ne!(app.focused(window), Some(first));
    (fake, app, window, first)
}

#[test]
fn three_fingers_on_another_pane_give_it_the_keyboard_and_show_what_is_there() {
    let (mut fake, mut app, window, first) = split_links();
    // A tap, of no button, on the file of the pane without the keyboard.
    let file = cell_of_first(&fake, &app, window, (22, 0));
    fake.send(&mut app, window, force_click(file, Modifiers::NONE));
    resolved(&mut fake, &mut app);
    assert_eq!(app.focused(window), Some(first));
    assert_eq!(previewed(&fake), [real("/etc/hosts")]);
}

#[test]
fn quick_look_s_key_shows_a_link_of_another_pane_which_takes_no_keyboard() {
    let (mut fake, mut app, window, first) = split_links();
    let file = cell_of_first(&fake, &app, window, (22, 0));
    fake.send(&mut app, window, moved(file, CMD));
    fake.send(&mut app, window, command_key(KeyCode::KeyY, "y"));
    resolved(&mut fake, &mut app);
    assert_ne!(app.focused(window), Some(first));
    assert_eq!(previewed(&fake), [real("/etc/hosts")]);
}

#[test]
fn a_force_click_on_the_tab_bar_or_a_floating_pane_s_header_does_nothing() {
    let config = Config::parse(ANYWHERE, std::path::Path::new("config.toml")).unwrap();
    let (mut fake, mut app, window) = scrollbars::drawn(config, idle());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send_app(&mut app, AppEvent::Command("tabs.new".to_owned()));
    fake.send_app(&mut app, AppEvent::Command(NEW_FLOATING.to_owned()));
    framed_until(&mut fake, &mut app, window, |app| {
        !app.windows[&window].floating_rooms.is_empty()
    });
    let scale = fake.window(window).unwrap().size.scale;
    let middle = |rect: Rect| Point {
        x: (f64::from(rect.x) + f64::from(rect.width) / 2.0) / scale,
        y: (f64::from(rect.y) + f64::from(rect.height) / 2.0) / scale,
    };
    let (floating, room) = app.windows[&window].floating_rooms[0];
    let first = app.windows[&window].views[0];
    // The bar is over the first pane's rows, in the window's first points.
    let bar = Point {
        x: middle(first.rect).x,
        y: f64::from(first.rect.y) / scale / 2.0,
    };
    assert!(app.over_view(&fake, window, bar), "the tab bar at {bar:?}");
    for at in [bar, middle(room.header)] {
        press_harder(&mut fake, &mut app, window, at);
        assert_eq!(app.font_size, None, "{at:?}");
    }
    // Over the floating pane's rows, it does.
    assert_eq!(app.focused(window), Some(floating));
    press_harder(&mut fake, &mut app, window, middle(room.grid));
    assert_eq!(app.font_size, Some(14.0));
}

#[test]
fn a_force_click_on_a_scroll_bar_does_nothing() {
    let mut config = Config::parse(ANYWHERE, std::path::Path::new("config.toml")).unwrap();
    config.window = unpadded().window;
    config.window.scrollbar = lokyr_kernel::config::Scrollbar::Always;
    let (mut fake, mut app, window) = scrollbars::drawn(
        config,
        shell("seq 1 200; echo ready; stty raw -echo; cat -v"),
    );
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    framed_until(&mut fake, &mut app, window, |app| {
        !app.windows[&window].bars.is_empty()
    });
    let scale = fake.window(window).unwrap().size.scale;
    let area = app.windows[&window].bars[0].area;
    let bar = Point {
        x: (f64::from(area.x) + f64::from(area.width) / 2.0) / scale,
        y: (f64::from(area.y) + f64::from(area.height) / 2.0) / scale,
    };
    fake.send(&mut app, window, force_click(bar, Modifiers::NONE));
    assert_eq!(app.font_size, None);
    let beside = Point {
        x: f64::from(area.x) / scale - 20.0,
        ..bar
    };
    fake.send(&mut app, window, force_click(beside, Modifiers::NONE));
    assert_eq!(app.font_size, Some(14.0));
}

#[test]
fn a_force_click_over_a_bar_that_overlays_the_rows_or_as_its_knob_is_held_does_nothing() {
    let mut config = Config::parse(ANYWHERE, std::path::Path::new("config.toml")).unwrap();
    config.window = unpadded().window;
    let (mut fake, mut app, window) = scrollbars::drawn(
        config,
        shell("seq 1 200; echo ready; stty raw -echo; cat -v"),
    );
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    framed_until(&mut fake, &mut app, window, |app| {
        !app.windows[&window].bars.is_empty()
    });
    let none = Modifiers::NONE;
    let knob = scrollbars::knob_middle(&fake, &app, window);
    let rows = app.windows[&window].views[0].rect;
    let right = f64::from(rows.x) + f64::from(rows.width);
    assert!(knob.x * fake.window(window).unwrap().size.scale < right);
    // The pointer over it shows it.
    fake.send(&mut app, window, moved(knob, none));
    framed_until(&mut fake, &mut app, window, |app| {
        app.windows[&window].bars[0].look.opacity == 1.0
    });
    fake.send(&mut app, window, force_click(knob, none));
    assert_eq!(app.font_size, None);
    // The knob held, the pointer over the rows, then up.
    let beside = cell_of_first(&fake, &app, window, (3, 3));
    fake.send(&mut app, window, click(true, knob, none, 1));
    assert!(app.windows[&window].bar_drag.is_some());
    fake.send(&mut app, window, moved(beside, none));
    fake.send(&mut app, window, force_click(beside, none));
    assert_eq!(app.font_size, None);
    fake.send(&mut app, window, click(false, beside, none, 1));
    fake.send(&mut app, window, force_click(beside, none));
    assert_eq!(app.font_size, Some(14.0));
}

#[test]
fn a_panel_over_a_link_hides_it_from_a_force_click_and_a_key() {
    // A path all along the first rows, which the find bar lies over.
    let program = shell(concat!(
        "for r in 1 2 3 4 5 6; do for n in $(seq 18); do printf '/etc/hosts '; done; echo; done; ",
        "echo ready; stty raw -echo; cat -v",
    ));
    let config = all_plugins("[keys]\n\"ctrl+y\" = \"links.quick-look\"\n");
    let (mut fake, mut app, window) = scrollbars::drawn(config, program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, window, "ready"));
    app.run(&mut fake, "search.open", Args::new());
    let find = ViewId::Panel(PanelId::from("find"));
    let frame = |app: &App| {
        let chrome = &app.windows[&window].chrome;
        chrome
            .iter()
            .find(|view| view.view == find)
            .and_then(|view| view.frame)
    };
    framed_until(&mut fake, &mut app, window, |app| frame(app).is_some());
    let (frame, scale) = (
        frame(&app).unwrap(),
        fake.window(window).unwrap().size.scale,
    );
    let over = Point {
        x: f64::from(frame.x + frame.width / 2.0) / scale,
        y: f64::from(frame.y + frame.height / 2.0) / scale,
    };
    let beside = cell_of_first(&fake, &app, window, (3, 1));
    // The keyboard back to the pane, whose keys these are.
    fake.send(&mut app, window, click(true, beside, Modifiers::NONE, 1));
    fake.send(&mut app, window, click(false, beside, Modifiers::NONE, 1));
    let control = Modifiers {
        control: true,
        ..Modifiers::NONE
    };
    for (at, shown) in [(over, 0), (beside, 1)] {
        fake.send(&mut app, window, moved(at, Modifiers::NONE));
        fake.send(&mut app, window, force_click(at, Modifiers::NONE));
        resolved(&mut fake, &mut app);
        assert_eq!(previewed(&fake).len(), shown, "a force click at {at:?}");
        fake.send(&mut app, window, WindowEvent::Focused(true));
        fake.send(
            &mut app,
            window,
            key_event(KeyCode::KeyY, "y", control, true),
        );
        resolved(&mut fake, &mut app);
        assert_eq!(previewed(&fake).len(), shown * 2, "a key at {at:?}");
        fake.send(&mut app, window, WindowEvent::Focused(true));
    }
}

#[test]
fn a_force_click_on_a_block_s_pinned_rows_does_nothing() {
    let program = shell(concat!(
        "m() { printf '\\033]133;%s\\007' \"$1\"; }\n",
        "m A; printf 'user ~/dir\\r\\n$ '; m B; echo 'seq 80'; m C; seq 80; m 'D;0'; ",
        "m A; printf '$ '; m B; sleep 30\n",
    ));
    let (mut fake, mut app, window) = scrollbars::drawn(all_plugins(ANYWHERE), program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    framed_until(&mut fake, &mut app, window, |app| {
        app.pane(window)
            .snapshot()
            .sticky()
            .is_some_and(|sticky| sticky.rows() == 2)
    });
    // Its two rows, then the first below them.
    for row in [0, 1] {
        let at = cell_of_first(&fake, &app, window, (1, row));
        fake.send(&mut app, window, force_click(at, Modifiers::NONE));
        assert_eq!(app.font_size, None);
    }
    let below = cell_of_first(&fake, &app, window, (1, 2));
    fake.send(&mut app, window, force_click(below, Modifiers::NONE));
    assert_eq!(app.font_size, Some(14.0));
}

#[test]
fn quick_look_s_keys_and_its_menu_s_item_show_what_is_under_the_pointer() {
    let (mut fake, mut app, window) =
        configured("[keys]\n\"ctrl+y\" = \"links.quick-look\"\n", links());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, moved(cell(22, 0), CMD));
    fake.send(&mut app, window, command_key(KeyCode::KeyY, "y"));
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake), [real("/etc/hosts")]);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // The config's key too, whichever modifier it has.
    fake.send(&mut app, window, moved(cell(3, 0), Modifiers::NONE));
    let control = Modifiers {
        control: true,
        ..Modifiers::NONE
    };
    fake.send(
        &mut app,
        window,
        key_event(KeyCode::KeyY, "y", control, true),
    );
    assert_eq!(fake.previewed()[1].1, "https://lokyr.dev/x");
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // No other menu has it: the pointer would be on its item.
    assert!(
        !menu_items(&fake, 3)
            .iter()
            .any(|item| item.contains("Quick Look"))
    );
    // On nothing, a notice.
    fake.send(&mut app, window, moved(cell(60, 0), CMD));
    fake.send(&mut app, window, command_key(KeyCode::KeyY, "y"));
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake).len(), 2);
    let told = plugin_notice(&app).expect("a notice");
    assert!(told.starts_with("No link or path"), "{told}");
    // The context menu's item, of the cell that the menu opened on.
    right_click(&mut fake, &mut app, window, cell(46, 0), Modifiers::NONE);
    let id = "links.quick-look".to_owned();
    assert!(!context_menu(&fake, window).2.contains(&id));
    fake.send(&mut app, window, WindowEvent::ContextCommand(id.clone()));
    fake.send(&mut app, window, WindowEvent::ContextMenuClosed);
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake).last(), Some(&real("/usr")));
    right_click(&mut fake, &mut app, window, cell(60, 0), Modifiers::NONE);
    assert!(context_menu(&fake, window).2.contains(&id));
}

#[test]
fn a_key_of_a_command_that_does_without_a_cell_takes_none_from_the_pointer() {
    // Two commands, each of an output of a row.
    let program = shell(concat!(
        "m() { printf '\\033]133;%s\\007' \"$1\"; }\n",
        "for c in one two; do m A; printf '$ '; m B; echo \"$c\"; m C; ",
        "echo \"out $c\"; m 'D;0'; done; m A; printf '$ '; m B; echo ready; sleep 30\n",
    ));
    let (mut fake, mut app, window) =
        configured("[keys]\n\"cmd+y\" = \"pane.copy-output\"\n", program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    // Over the first one's output, the key copies the last one's.
    fake.send(&mut app, window, moved(cell(1, 1), Modifiers::NONE));
    fake.send(&mut app, window, command_key(KeyCode::KeyY, "y"));
    run_until(&mut fake, &mut app, |fake, _| {
        fake.clipboard_text().is_some()
    });
    assert_eq!(fake.clipboard_text().as_deref(), Some("out two"));
}

#[test]
fn a_file_whose_name_does_not_tell_a_text_shows_its_own() {
    let name = format!("lokyr-quick-look-text-{}", std::process::id());
    let folder = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&folder).unwrap();
    // A source file, a program's bytes in one of the same name, and a file
    // that the system knows.
    for (name, bytes) in [
        ("a.rs", &b"fn main() {}\n"[..]),
        ("b.rs", b"\0\x01"),
        ("c.txt", b"known\n"),
    ] {
        std::fs::write(folder.join(name), bytes).unwrap();
    }
    let program = shell(&format!(
        "cd '{}'; for f in a.rs b.rs c.txt; do echo ./$f; done; echo ready; sleep 30",
        folder.display()
    ));
    let (mut fake, mut app, window) = configured("", program);
    for (row, text) in [(0, Some("fn main() {}\n")), (1, None), (2, None)] {
        fake.send(&mut app, window, WindowEvent::Focused(true));
        press_harder(&mut fake, &mut app, window, cell(3, row));
        resolved(&mut fake, &mut app);
        assert_eq!(fake.previewed().len(), usize::from(row) + 1);
        assert_eq!(fake.preview_text().as_deref(), text, "the row {row}");
    }
    std::fs::remove_dir_all(&folder).unwrap();
}

#[test]
fn a_preview_that_comes_after_the_window_lost_the_focus_does_not_show() {
    let (mut fake, mut app, window) = configured("", links());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.hold_targets(true);
    press_harder(&mut fake, &mut app, window, cell(22, 0));
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.hold_targets(false);
    resolved(&mut fake, &mut app);
    assert!(fake.previewed().is_empty() && app.quick_look.is_none());
    // Back in it, the next one does.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    press_harder(&mut fake, &mut app, window, cell(22, 0));
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake), [real("/etc/hosts")]);
}

#[test]
fn of_two_previews_asked_for_the_last_shows_whichever_answers_first() {
    let (mut fake, mut app, window) = configured("", links());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.hold_targets(true);
    for col in [22, 33] {
        press_harder(&mut fake, &mut app, window, cell(col, 0));
    }
    fake.hold_targets(false);
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake), [real("/usr/bin/true")]);
    // A page, which nothing waits for, comes before the file asked first.
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.hold_targets(true);
    for col in [22, 3] {
        press_harder(&mut fake, &mut app, window, cell(col, 0));
    }
    fake.hold_targets(false);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    resolved(&mut fake, &mut app);
    let page = "https://lokyr.dev/x".to_owned();
    assert_eq!(previewed(&fake), [real("/usr/bin/true"), page]);
}

#[test]
fn a_preview_that_comes_after_a_key_or_a_press_takes_no_keyboard() {
    let (mut fake, mut app, window) = configured("", links());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let press = |pressed| click(pressed, cell(60, 0), Modifiers::NONE, 1);
    let shift = key_event(KeyCode::ShiftLeft, "", SHIFT, true);
    let mut shown = 0;
    for (events, shows) in [
        (vec![key()], false),
        (vec![press(true), press(false)], false),
        (vec![WindowEvent::Ime(Ime::Commit("è".to_owned()))], false),
        // Neither of them goes on to something else.
        (vec![shift], true),
        (vec![moved(cell(50, 0), Modifiers::NONE)], true),
    ] {
        fake.hold_targets(true);
        press_harder(&mut fake, &mut app, window, cell(22, 0));
        for event in &events {
            fake.send(&mut app, window, event.clone());
        }
        fake.hold_targets(false);
        resolved(&mut fake, &mut app);
        shown += usize::from(shows);
        assert_eq!(fake.previewed().len(), shown, "{events:?}");
        fake.send(&mut app, window, WindowEvent::Focused(true));
    }
}

#[test]
fn quick_look_s_key_held_shows_once() {
    let (mut fake, mut app, window) = configured("", links());
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, moved(cell(22, 0), Modifiers::NONE));
    let WindowEvent::Key(down) = command_key(KeyCode::KeyY, "y") else {
        panic!("a key");
    };
    let held = WindowEvent::Key(KeyEvent {
        state: KeyState::Repeated,
        ..down.clone()
    });
    // Its repeats, whose press closed the preview before.
    fake.send(&mut app, window, held.clone());
    resolved(&mut fake, &mut app);
    assert!(fake.previewed().is_empty());
    fake.send(&mut app, window, WindowEvent::Key(down));
    fake.send(&mut app, window, held.clone());
    resolved(&mut fake, &mut app);
    fake.send(&mut app, window, held);
    resolved(&mut fake, &mut app);
    assert_eq!(previewed(&fake), [real("/etc/hosts")]);
}

#[test]
fn the_quick_terminal_hides_as_another_app_takes_the_keyboard_it_took_back_from_a_preview() {
    let (mut fake, mut app, _) = configured("", links());
    toggle(&mut fake, &mut app);
    let quick = quick_window(&fake).unwrap();
    fake.send(&mut app, quick, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, quick, "ready"));
    press_harder(&mut fake, &mut app, quick, cell(22, 0));
    resolved(&mut fake, &mut app);
    fake.send(&mut app, quick, WindowEvent::Focused(false));
    // A click in the terminal takes the keyboard back; to the preview
    // again, the terminal stays, and to another app it hides.
    fake.send(&mut app, quick, WindowEvent::Focused(true));
    fake.send(&mut app, quick, WindowEvent::Focused(false));
    assert!(shows_quick(&fake, quick));
    // Told late, once the terminal has it once more: nothing.
    fake.send(&mut app, quick, WindowEvent::Focused(true));
    fake.send_app(&mut app, AppEvent::QuickLookLeft);
    assert!(shows_quick(&fake, quick));
    fake.send(&mut app, quick, WindowEvent::Focused(false));
    fake.send_app(&mut app, AppEvent::QuickLookLeft);
    assert!(!shows_quick(&fake, quick));
}

#[test]
fn the_quick_terminal_stays_under_a_preview_and_hides_if_its_close_gives_the_focus_elsewhere() {
    let (mut fake, mut app, window) = configured("", links());
    toggle(&mut fake, &mut app);
    let quick = quick_window(&fake).unwrap();
    fake.send(&mut app, quick, WindowEvent::Focused(true));
    run_until(&mut fake, &mut app, |_, app| shows(app, quick, "ready"));
    let preview = |fake: &mut Fake, app: &mut App, over: WindowId| {
        let shown = fake.previewed().len();
        press_harder(fake, app, over, cell(22, 0));
        resolved(fake, app);
        assert_eq!(fake.previewed().len(), shown + 1);
        assert_eq!(fake.previewed()[shown].0, over);
        // The preview takes the keyboard.
        fake.send(app, over, WindowEvent::Focused(false));
    };
    preview(&mut fake, &mut app, quick);
    assert!(shows_quick(&fake, quick));
    // Another item of its own, in place of the first.
    fake.send(&mut app, quick, WindowEvent::Focused(true));
    preview(&mut fake, &mut app, quick);
    assert!(shows_quick(&fake, quick));
    // Closed, it gives it back, and the terminal stays; it hides as it
    // loses the focus after that, as ever.
    fake.send(&mut app, quick, WindowEvent::Focused(true));
    fake.send_app(&mut app, AppEvent::QuickLookClosed);
    assert!(shows_quick(&fake, quick));
    fake.send(&mut app, quick, WindowEvent::Focused(false));
    assert!(!shows_quick(&fake, quick));
    // Closed as another app has the keyboard, the terminal hides then.
    let again = |fake: &mut Fake, app: &mut App| {
        toggle(fake, app);
        fake.send(app, quick, WindowEvent::Focused(true));
        preview(fake, app, quick);
        assert!(shows_quick(fake, quick));
    };
    again(&mut fake, &mut app);
    fake.send_app(&mut app, AppEvent::QuickLookClosed);
    assert!(!shows_quick(&fake, quick));
    // As another window shows its own in the same preview, too.
    again(&mut fake, &mut app);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    assert!(shows_quick(&fake, quick));
    preview(&mut fake, &mut app, window);
    assert!(!shows_quick(&fake, quick));
    // A close of none says nothing.
    fake.send_app(&mut app, AppEvent::QuickLookClosed);
    fake.send_app(&mut app, AppEvent::QuickLookClosed);
}
