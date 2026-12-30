//! The workspace's model, with real programs in its panes, and no window.

use std::cell::Cell;
use std::time::{Duration, Instant};

use lokyr_pty::Program;
use lokyr_vt_core::terminal::Colors;

use super::floating::LEAST_SHARE;
use super::pane::MOST_HOSTS;
use super::*;
use crate::l10n::Texts;
use lokyr_plugin_sdk::event::WorkspaceEvent as Change;

fn grid() -> Grid {
    Grid {
        columns: 80,
        rows: 24,
        cell_width: 8,
        cell_height: 16,
    }
}

/// A pane that runs `script` with `sh`.
fn pane(script: &str) -> Pane {
    let program = Program::command("/bin/sh", ["-c", script]);
    Pane::spawn(
        &program,
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &Texts::new("en", &crate::l10n::KERNEL),
        || {},
    )
}

/// Collects the sessions' events until `done` holds of those collected so
/// far, for ten seconds at most, and returns them.
fn collect_until(workspace: &mut Workspace, done: impl Fn(&[Event]) -> bool) -> Vec<Event> {
    collect_until_of(workspace, Instant::now, done)
}

/// Collects as [`collect_until`] does, at the times that `now` tells the
/// workspace.
fn collect_until_of(
    workspace: &mut Workspace,
    now: impl Fn() -> Instant,
    done: impl Fn(&[Event]) -> bool,
) -> Vec<Event> {
    let start = Instant::now();
    let mut events = Vec::new();
    loop {
        let ids = workspace.pane_ids();
        workspace.collect(&ids, now());
        events.extend(workspace.take_events());
        if done(&events) {
            return events;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{events:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn the_second_bell_of_a_pane_that_is_not_drawn_arrives() {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    let wakes = Arc::new(AtomicUsize::new(0));
    let woken = Arc::clone(&wakes);
    let program = Program::command(
        "/bin/sh",
        ["-c", "printf '\\a'; read line; printf 'more\\a'; read line"],
    );
    let pane = Pane::spawn(
        &program,
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &Texts::new("en", &crate::l10n::KERNEL),
        move || {
            woken.fetch_add(1, Ordering::SeqCst);
        },
    );
    let id = pane.id();
    let mut workspace = Workspace::new();
    workspace.open_window(pane);
    // The main thread's loop: it collects as it is woken, or as the pane
    // that waits for its turn has it, as the app's timer does, and draws
    // nothing.
    let mut seen = 0;
    let mut bells = 0;
    let mut due = None;
    let start = Instant::now();
    while bells < 2 {
        assert!(start.elapsed() < Duration::from_secs(10), "{bells} bells");
        let now = wakes.load(Ordering::SeqCst);
        let turn = due.is_some_and(|due| Instant::now() >= due);
        if now == seen && !turn {
            std::thread::sleep(Duration::from_millis(10));
            continue;
        }
        seen = now;
        let ids = workspace.pane_ids();
        due = workspace.collect(&ids, Instant::now());
        let rang = workspace
            .take_events()
            .iter()
            .filter(|event| **event == Event::Bell(id))
            .count();
        if rang > 0 && bells == 0 {
            workspace.pane(id).unwrap().text("\n");
        }
        bells += rang;
    }
}

/// The changes of the workspace that wait, oldest first.
fn changes(workspace: &mut Workspace) -> Vec<Change> {
    workspace
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Changed(change) => Some(change),
            _ => None,
        })
        .collect()
}

#[test]
fn a_window_opens_with_one_tab_whose_layout_is_its_pane() {
    let mut workspace = Workspace::new();
    let pane = pane("sleep 10");
    let id = pane.id();
    let window = workspace.open_window(pane);
    let tabs = workspace.window(window).unwrap().tabs().to_vec();
    assert_eq!(
        changes(&mut workspace),
        [
            Change::WindowOpened {
                window: window.into()
            },
            Change::TabCreated {
                tab: tabs[0].into(),
                window: window.into(),
                index: 0
            },
            Change::PaneCreated {
                pane: id.into(),
                tab: tabs[0].into()
            },
        ]
    );
    assert_eq!(tabs.len(), 1);
    let tab = workspace.tab(tabs[0]).unwrap();
    assert_eq!(tab.window(), window);
    assert_eq!(tab.layout(), &Layout::Leaf(id));
    assert_eq!(tab.layout().panes(), [id]);
    assert_eq!(workspace.window(window).unwrap().active_tab(), tab.id());
    assert_eq!(workspace.active_pane(window), Some(id));
    assert!(workspace.pane(id).is_some());
}

#[test]
fn tabs_open_show_move_and_close_with_their_windows() {
    let mut workspace = Workspace::new();
    let first = workspace.open_window(pane("sleep 10"));
    let one = workspace.window(first).unwrap().active_tab();
    changes(&mut workspace);
    let two = workspace.open_tab(first, pane("sleep 10"), 99).unwrap();
    let two_pane = workspace.tab(two).unwrap().active_pane();
    let tabs = |workspace: &Workspace, window| workspace.window(window).unwrap().tabs().to_vec();
    // A new tab goes last, and the window shows the one that it showed.
    assert_eq!(
        changes(&mut workspace),
        [
            Change::TabCreated {
                tab: two.into(),
                window: first.into(),
                index: 1
            },
            Change::PaneCreated {
                pane: two_pane.into(),
                tab: two.into()
            },
        ]
    );
    assert_eq!(tabs(&workspace, first), [one, two]);
    assert_eq!(workspace.window(first).unwrap().active_tab(), one);
    assert!(workspace.activate_tab(two));
    assert_eq!(workspace.window(first).unwrap().active_tab(), two);
    assert!(workspace.activate_tab(two));
    assert_eq!(
        changes(&mut workspace),
        [Change::TabActivated {
            tab: two.into(),
            window: first.into()
        }],
        "the second time, nothing changes"
    );
    // Reordered, then out to a window of its own, which shows it.
    assert!(workspace.move_tab(two, first, 0));
    assert!(workspace.move_tab(two, first, 0));
    assert_eq!(
        changes(&mut workspace),
        [Change::TabMoved {
            tab: two.into(),
            from: first.into(),
            window: first.into(),
            index: 0
        }]
    );
    assert_eq!(tabs(&workspace, first), [two, one]);
    let second = workspace.tab_to_new_window(one).unwrap();
    assert_eq!(
        changes(&mut workspace),
        [
            Change::WindowOpened {
                window: second.into()
            },
            Change::TabMoved {
                tab: one.into(),
                from: first.into(),
                window: second.into(),
                index: 0
            },
        ]
    );
    assert_eq!(tabs(&workspace, second), [one]);
    assert_eq!(workspace.tab(one).unwrap().window(), second);
    assert_eq!(workspace.window(second).unwrap().active_tab(), one);
    // A tab alone in its window stays there.
    assert_eq!(workspace.tab_to_new_window(one), Some(second));
    assert_eq!(changes(&mut workspace), []);
    // Back, and the window that it leaves without tabs closes.
    assert!(workspace.move_tab(one, first, 99));
    assert_eq!(
        changes(&mut workspace),
        [
            Change::TabMoved {
                tab: one.into(),
                from: second.into(),
                window: first.into(),
                index: 1
            },
            Change::WindowClosed {
                window: second.into()
            },
        ]
    );
    assert_eq!(tabs(&workspace, first), [two, one]);
    assert_eq!(workspace.window(first).unwrap().active_tab(), two);
    // Closed, with their panes: the shown one gives way to the one after
    // it, or before it, and the last one closes the window.
    let one_pane = workspace.tab(one).unwrap().active_pane();
    assert!(workspace.close_tab(two));
    assert!(workspace.pane(two_pane).is_none());
    assert_eq!(workspace.window(first).unwrap().active_tab(), one);
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneClosed {
                pane: two_pane.into(),
                tab: two.into()
            },
            Change::TabClosed {
                tab: two.into(),
                window: first.into()
            },
            Change::TabActivated {
                tab: one.into(),
                window: first.into()
            },
        ]
    );
    assert!(workspace.close_tab(one));
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneClosed {
                pane: one_pane.into(),
                tab: one.into()
            },
            Change::TabClosed {
                tab: one.into(),
                window: first.into()
            },
            Change::WindowClosed {
                window: first.into()
            },
        ]
    );
    assert!(workspace.window(first).is_none());
    assert!(!workspace.close_tab(one));
}

#[test]
fn the_settings_tab_of_no_pane_opens_once_moves_and_closes_as_a_tab() {
    let mut workspace = Workspace::new();
    let first = workspace.open_window(pane("sleep 10"));
    let one = workspace.window(first).unwrap().active_tab();
    let two = workspace.open_tab(first, pane("sleep 10"), 99).unwrap();
    changes(&mut workspace);
    let tabs = |workspace: &Workspace, window| workspace.window(window).unwrap().tabs().to_vec();
    // After the tab that the window shows, which it shows, of no pane.
    let settings = workspace.open_settings(first, "Settings").unwrap();
    assert_eq!(tabs(&workspace, first), [one, settings, two]);
    assert_eq!(workspace.window(first).unwrap().active_tab(), settings);
    assert_eq!(workspace.settings_tab(), Some((settings, first)));
    assert!(workspace.is_settings(settings) && !workspace.is_settings(one));
    assert!(workspace.tab(settings).is_none());
    assert_eq!(workspace.settings_title(), "Settings");
    assert_eq!(workspace.active_pane(first), None);
    assert!(workspace.focused(first).is_none());
    assert_eq!(
        changes(&mut workspace),
        [
            Change::TabCreated {
                tab: settings.into(),
                window: first.into(),
                index: 1
            },
            Change::TabActivated {
                tab: settings.into(),
                window: first.into()
            },
        ]
    );
    // Once: opened again, the one there shows.
    assert!(workspace.activate_tab(two));
    changes(&mut workspace);
    assert_eq!(workspace.open_settings(first, "Settings"), Some(settings));
    assert_eq!(tabs(&workspace, first), [one, settings, two]);
    assert_eq!(workspace.window(first).unwrap().active_tab(), settings);
    // Reordered, then to another window, then out to a window of its own.
    assert!(workspace.move_tab(settings, first, 99));
    assert_eq!(tabs(&workspace, first), [one, two, settings]);
    let second = workspace.open_window(pane("sleep 10"));
    assert!(workspace.move_tab(settings, second, 0));
    assert_eq!(workspace.settings_tab(), Some((settings, second)));
    assert_eq!(tabs(&workspace, first), [one, two]);
    let own = workspace.tab_to_new_window(settings).unwrap();
    assert_eq!(tabs(&workspace, own), [settings]);
    assert_eq!(workspace.settings_tab(), Some((settings, own)));
    changes(&mut workspace);
    // Closed as a tab: its window, of no tab left, closes.
    assert!(workspace.close_tab(settings));
    assert_eq!(workspace.settings_tab(), None);
    assert!(workspace.window(own).is_none());
    assert_eq!(
        changes(&mut workspace),
        [
            Change::TabClosed {
                tab: settings.into(),
                window: own.into()
            },
            Change::WindowClosed { window: own.into() },
        ]
    );
    assert!(!workspace.close_tab(settings));
    // Of its window too, which then opens a new one.
    let again = workspace.open_settings(first, "Settings").unwrap();
    assert_ne!(again, settings);
    assert!(workspace.close_window(first));
    assert_eq!(workspace.settings_tab(), None);
    assert!(workspace.open_settings(first, "Settings").is_none());
}

#[test]
fn the_settings_open_in_a_window_of_their_own_which_takes_no_tab_and_closes_with_them() {
    let mut workspace = Workspace::new();
    let first = workspace.open_window(pane("sleep 10"));
    let one = workspace.window(first).unwrap().active_tab();
    changes(&mut workspace);
    // A window of the settings tab alone, which shows it.
    let own = workspace.open_settings_window("Settings");
    assert_ne!(own, first);
    let (settings, of) = workspace.settings_tab().unwrap();
    assert_eq!(of, own);
    assert_eq!(workspace.settings_window(), Some(own));
    assert_eq!(workspace.window(own).unwrap().tabs(), [settings]);
    assert_eq!(workspace.window(own).unwrap().active_tab(), settings);
    assert_eq!(
        changes(&mut workspace),
        [
            Change::WindowOpened { window: own.into() },
            Change::TabCreated {
                tab: settings.into(),
                window: own.into(),
                index: 0
            },
            Change::TabActivated {
                tab: settings.into(),
                window: own.into()
            },
        ]
    );
    // Opened again: the same.
    assert_eq!(workspace.open_settings_window("Settings"), own);
    assert_eq!(workspace.settings_tab(), Some((settings, own)));
    // No other tab goes into it, new or moved, nor the settings tab out of
    // it.
    assert!(workspace.open_tab(own, pane("sleep 10"), 1).is_none());
    assert!(!workspace.move_tab(one, own, 0));
    assert!(!workspace.move_tab(settings, first, 0));
    assert_eq!(workspace.window(first).unwrap().tabs(), [one]);
    // Its tab closed, it closes.
    changes(&mut workspace);
    assert!(workspace.close_tab(settings));
    assert!(workspace.window(own).is_none());
    assert_eq!(workspace.settings_tab(), None);
    assert_eq!(workspace.settings_window(), None);
    // Closed as a window, the settings go too.
    let own = workspace.open_settings_window("Settings");
    assert!(workspace.close_window(own));
    assert_eq!(workspace.settings_tab(), None);
}

#[test]
fn the_keyboard_and_a_zoom_stay_on_one_pane() {
    let mut workspace = Workspace::new();
    let a = pane("sleep 10");
    let a_id = a.id();
    let window = workspace.open_window(a);
    let tab = workspace.window(window).unwrap().active_tab();
    let b = workspace
        .split(a_id, Direction::Horizontal, pane("sleep 10"), Side::Second)
        .unwrap();
    // Zoomed of the pane of the keyboard, which another takes: the zoom
    // ends, its tab laid out anew.
    assert!(workspace.focus_pane(b));
    assert!(workspace.zoom(tab, Some(b)));
    changes(&mut workspace);
    assert!(workspace.focus_pane(a_id));
    assert_eq!(workspace.tab(tab).unwrap().zoomed(), None);
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneFocused {
                pane: a_id.into(),
                tab: tab.into()
            },
            Change::LayoutChanged { tab: tab.into() },
        ]
    );
    // The zoomed pane's own keyboard keeps its zoom.
    assert!(workspace.zoom(tab, Some(a_id)));
    changes(&mut workspace);
    assert!(workspace.focus_pane(a_id));
    assert_eq!(workspace.tab(tab).unwrap().zoomed(), Some(a_id));
    assert!(changes(&mut workspace).is_empty());
    // A zoom of another pane takes the keyboard with it.
    assert!(workspace.zoom(tab, Some(b)));
    assert_eq!(workspace.active_pane(window), Some(b));
}

#[test]
fn panes_split_zoom_close_and_move_with_their_tabs() {
    let mut workspace = Workspace::new();
    let a = pane("sleep 10");
    let a_id = a.id();
    let window = workspace.open_window(a);
    let tab = workspace.window(window).unwrap().active_tab();
    changes(&mut workspace);
    let b = workspace
        .split(a_id, Direction::Horizontal, pane("sleep 10"), Side::Second)
        .unwrap();
    let laid_out = Change::LayoutChanged { tab: tab.into() };
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneCreated {
                pane: b.into(),
                tab: tab.into()
            },
            laid_out.clone(),
        ]
    );
    let layout = |workspace: &Workspace, tab| workspace.tab(tab).unwrap().layout().clone();
    assert_eq!(layout(&workspace, tab).panes(), [a_id, b]);
    assert_eq!(workspace.tab_of(b), Some(tab));
    // The keyboard stays where it was; a zoom takes it, and ends with a
    // split.
    assert_eq!(workspace.active_pane(window), Some(a_id));
    assert!(workspace.zoom(tab, Some(b)));
    assert!(workspace.zoom(tab, Some(b)));
    assert_eq!(
        changes(&mut workspace),
        [
            laid_out.clone(),
            Change::PaneFocused {
                pane: b.into(),
                tab: tab.into()
            },
        ]
    );
    assert_eq!(workspace.tab(tab).unwrap().zoomed(), Some(b));
    assert_eq!(workspace.active_pane(window), Some(b));
    let c = workspace
        .split(b, Direction::Vertical, pane("sleep 10"), Side::Second)
        .unwrap();
    assert_eq!(workspace.tab(tab).unwrap().zoomed(), None);
    // A closed pane's room to its sibling, and the keyboard to the
    // sibling's nearest pane.
    assert!(workspace.focus_pane(c));
    assert!(workspace.focus_pane(c));
    assert!(workspace.zoom(tab, Some(c)));
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneCreated {
                pane: c.into(),
                tab: tab.into()
            },
            laid_out.clone(),
            Change::PaneFocused {
                pane: c.into(),
                tab: tab.into()
            },
            laid_out.clone(),
        ]
    );
    assert!(workspace.close_pane(c));
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneClosed {
                pane: c.into(),
                tab: tab.into()
            },
            laid_out.clone(),
            Change::PaneFocused {
                pane: b.into(),
                tab: tab.into()
            },
        ]
    );
    assert!(workspace.pane(c).is_none());
    assert_eq!(workspace.active_pane(window), Some(b));
    assert_eq!(workspace.tab(tab).unwrap().zoomed(), None);
    assert_eq!(
        layout(&workspace, tab),
        Layout::Split {
            direction: Direction::Horizontal,
            ratio: None,
            first: Box::new(Layout::Leaf(a_id)),
            second: Box::new(Layout::Leaf(b)),
        }
    );
    // Resized, then equalized; equal already, it does not change.
    assert!(workspace.resize_pane(a_id, Edge::Right, 0.2));
    assert!((layout(&workspace, tab).share().unwrap() - 0.7).abs() < 1e-9);
    assert!(workspace.equalize(tab));
    assert_eq!(layout(&workspace, tab).share(), Some(0.5));
    assert!(workspace.equalize(tab));
    assert!(
        !workspace.resize_pane(a_id, Edge::Left, 0.2),
        "no edge there"
    );
    assert_eq!(
        changes(&mut workspace),
        [laid_out.clone(), laid_out.clone()]
    );
    // A ratio of cells, as tmux's, within its bounds in a tab of Lokyr's.
    assert!(workspace.set_ratio(tab, &[], Some(Ratio::of_cells(0.01))));
    assert_eq!(layout(&workspace, tab).share(), Some(Ratio::MIN.get()));
    assert!(workspace.resize_pane(a_id, Edge::Right, -0.2));
    assert_eq!(layout(&workspace, tab).share(), Some(Ratio::MIN.get()));
    changes(&mut workspace);
    // Out to a tab of its own, then a pane alone to a window of its own,
    // with its tab.
    let other = workspace.pane_to_new_tab(b, window, 99).unwrap();
    assert_eq!(layout(&workspace, tab), Layout::Leaf(a_id));
    assert_eq!(layout(&workspace, other), Layout::Leaf(b));
    assert_eq!(
        changes(&mut workspace),
        [
            laid_out.clone(),
            Change::PaneFocused {
                pane: a_id.into(),
                tab: tab.into()
            },
            Change::TabCreated {
                tab: other.into(),
                window: window.into(),
                index: 1
            },
            Change::PaneMoved {
                pane: b.into(),
                from: tab.into(),
                tab: other.into()
            },
        ]
    );
    let moved = workspace.pane_to_new_window(a_id).unwrap();
    assert_eq!(
        changes(&mut workspace),
        [
            Change::WindowOpened {
                window: moved.into()
            },
            Change::TabMoved {
                tab: tab.into(),
                from: window.into(),
                window: moved.into(),
                index: 0
            },
            Change::TabActivated {
                tab: other.into(),
                window: window.into()
            },
        ]
    );
    assert_eq!(workspace.tab_of(a_id), Some(tab));
    assert_eq!(workspace.window(moved).unwrap().tabs(), [tab]);
    // A tab's last pane closes it, and a window's last tab the window.
    assert!(workspace.close_pane(b));
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneClosed {
                pane: b.into(),
                tab: other.into()
            },
            Change::TabClosed {
                tab: other.into(),
                window: window.into()
            },
            Change::WindowClosed {
                window: window.into()
            },
        ]
    );
    assert!(workspace.tab(other).is_none());
    assert_eq!(workspace.tab_of(b), None);
}

#[test]
fn ids_are_never_reused() {
    let mut workspace = Workspace::new();
    let first = workspace.open_window(pane("sleep 10"));
    let first_pane = workspace.active_pane(first).unwrap();
    assert!(workspace.close_window(first));
    assert!(!workspace.close_window(first), "closed already");
    let second = workspace.open_window(pane("sleep 10"));
    let second_pane = workspace.active_pane(second).unwrap();
    assert!(second.get() > first.get());
    assert_ne!(second_pane, first_pane);
    // Another workspace of the process takes others too.
    let mut other = Workspace::new();
    let third = other.open_window(pane("sleep 10"));
    assert!(third.get() > second.get());
}

#[test]
fn closing_a_window_closes_its_tab_and_its_pane() {
    let mut workspace = Workspace::new();
    let kept = workspace.open_window(pane("sleep 10"));
    let window = workspace.open_window(pane("sleep 10"));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.active_pane(window).unwrap();
    changes(&mut workspace);
    assert!(workspace.close_window(window));
    assert_eq!(
        changes(&mut workspace),
        [
            Change::PaneClosed {
                pane: id.into(),
                tab: tab.into()
            },
            Change::TabClosed {
                tab: tab.into(),
                window: window.into()
            },
            Change::WindowClosed {
                window: window.into()
            },
        ]
    );
    assert!(workspace.window(window).is_none());
    assert!(workspace.tab(tab).is_none());
    assert!(workspace.pane(id).is_none());
    assert_eq!(workspace.active_pane(window), None);
    let open: Vec<WindowId> = workspace.windows().map(Window::id).collect();
    assert_eq!(open, [kept]);
    assert_eq!(workspace.panes().count(), 1);
}

#[test]
fn the_sessions_events_come_in_as_they_are_collected() {
    let mut workspace = Workspace::new();
    // A title, the bell, a write to the clipboard of `hi`, and the end.
    let window = workspace.open_window(pane(
        "printf '\\033]2;hello\\007\\007\\033]52;c;aGk=\\007'; sleep 0.2",
    ));
    let id = workspace.active_pane(window).unwrap();
    workspace.take_events();
    let events = collect_until(&mut workspace, |events| events.contains(&Event::Ended(id)));
    assert!(events.contains(&Event::TitleChanged(id)), "{events:?}");
    assert!(events.contains(&Event::Bell(id)), "{events:?}");
    let write = Event::ClipboardWrite {
        pane: id,
        target: ClipboardTarget {
            clipboard: true,
            primary: false,
        },
        data: b"hi".to_vec(),
    };
    assert!(events.contains(&write), "{events:?}");
    // The end, once, and after what the program wrote.
    let ended = events.iter().position(|event| *event == Event::Ended(id));
    assert!(ended > events.iter().position(|event| *event == Event::Bell(id)));
    let ids = workspace.pane_ids();
    workspace.collect(&ids, Instant::now());
    assert!(!workspace.take_events().contains(&Event::Ended(id)));
    // The tab takes its active pane's title.
    let tab = workspace.window(window).unwrap().active_tab();
    assert_eq!(workspace.tab(tab).unwrap().title(), "hello");
}

#[test]
fn a_command_is_timed_by_its_marks_from_the_look_at_its_start_to_the_one_at_its_end() {
    let mut workspace = Workspace::new();
    // A command that ends as the test says, of the status 3, then one whose
    // start and end come at once, which one look may find.
    let window = workspace.open_window(pane(concat!(
        "printf '\\033]133;A\\007$ \\033]133;B\\007sleep\\n\\033]133;C\\007'; read a; ",
        "printf '\\033]133;D;3\\007\\033]133;A\\007$ '; read b; ",
        "printf '\\033]133;B\\007x\\n\\033]133;C\\007\\033]133;D;0\\007'; sleep 30",
    )));
    let id = workspace.active_pane(window).unwrap();
    workspace.take_events();
    let ended = |events: &[Event]| -> Vec<(u64, Option<i32>, Option<Duration>)> {
        events
            .iter()
            .filter_map(|event| match *event {
                Event::CommandEnded {
                    pane,
                    command,
                    status,
                    took,
                } if pane == id => Some((command, status, took)),
                _ => None,
            })
            .collect()
    };
    // A clock of the test's own, which goes on by a pace at each look.
    let clock = Cell::new(Instant::now());
    let look = || {
        clock.set(clock.get() + TOLD_PACE);
        clock.get()
    };
    // The start goes to the plugins as the terminal told it.
    let started = |command| Event::Terminal {
        pane: id,
        event: terminal::Event::CommandStarted(command),
    };
    collect_until_of(&mut workspace, look, |events| events.contains(&started(1)));
    let start = clock.get();
    // Of the looks' times: from the one that found the start to the one
    // that finds the end.
    clock.set(start + Duration::from_secs(7));
    workspace.pane(id).unwrap().send_text("\n");
    let events = collect_until_of(&mut workspace, look, |events| !ended(events).is_empty());
    let took = clock.get() - start;
    assert_eq!(ended(&events), [(1, Some(3), Some(took))]);
    // A start and an end that come at once: of no time where one look finds
    // both.
    workspace.pane(id).unwrap().send_text("\n");
    let mut events = collect_until_of(&mut workspace, look, |events| events.contains(&started(2)));
    let start = clock.get();
    if ended(&events).is_empty() {
        events = collect_until_of(&mut workspace, look, |events| !ended(events).is_empty());
    }
    let took = clock.get() - start;
    assert_eq!(ended(&events), [(2, Some(0), Some(took))]);
}

#[test]
fn a_tab_takes_the_title_and_the_color_of_the_pane_that_takes_its_keyboard() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        "printf '\\033]2;first\\007\\033]6;1;bg;red;brightness;255\\007'; sleep 5",
    ));
    let first = workspace.active_pane(window).unwrap();
    let second = workspace
        .split(
            first,
            Direction::Horizontal,
            pane("printf '\\033]2;second\\007'; sleep 5"),
            Side::Second,
        )
        .unwrap();
    let titled = |events: &[Event], id| events.contains(&Event::TitleChanged(id));
    collect_until(&mut workspace, |events| {
        titled(events, first) && titled(events, second)
    });
    let tab = workspace.window(window).unwrap().active_tab();
    let look = |workspace: &Workspace| {
        let tab = workspace.tab(tab).unwrap();
        (tab.title().to_owned(), tab.color())
    };
    let red = Some(Rgb::new(255, 0, 0));
    // The second's title, set while the first had the keyboard, is kept.
    assert_eq!(look(&workspace), ("first".to_owned(), red));
    assert!(workspace.focus_pane(second));
    assert_eq!(look(&workspace), ("second".to_owned(), None));
    assert!(workspace.focus_pane(first));
    assert_eq!(look(&workspace), ("first".to_owned(), red));
    // A pane out to a tab of its own takes its title there; the tab that
    // it leaves, its other pane's.
    let moved = workspace.pane_to_new_tab(first, window, 1).unwrap();
    assert_eq!(workspace.tab(moved).unwrap().title(), "first");
    assert_eq!(look(&workspace), ("second".to_owned(), None));
}

/// Collects the sessions' events until `done` holds of the workspace, for
/// ten seconds at most, and returns the events collected.
fn collect_while_not(workspace: &mut Workspace, done: impl Fn(&Workspace) -> bool) -> Vec<Event> {
    let start = Instant::now();
    let mut events = Vec::new();
    while !done(workspace) {
        assert!(start.elapsed() < Duration::from_secs(10), "{events:?}");
        let ids = workspace.pane_ids();
        workspace.collect(&ids, Instant::now());
        events.extend(workspace.take_events());
        std::thread::sleep(Duration::from_millis(10));
    }
    events
}

/// A window of a shell's `script`, which reads a line before each of its
/// steps, its pane and its tab's title.
fn stepped(script: &str) -> (Workspace, PaneId, impl Fn(&Workspace) -> String + use<>) {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(script));
    let id = workspace.active_pane(window).unwrap();
    let tab = workspace.window(window).unwrap().active_tab();
    let title = move |workspace: &Workspace| workspace.tab(tab).unwrap().title().to_owned();
    (workspace, id, title)
}

#[test]
fn a_program_s_title_goes_as_the_shell_comes_back() {
    let (mut workspace, id, title) = stepped(
        "printf '\\033]2;local\\007'; read a; printf '\\033]2;remote\\007'; read b; printf 'back\\n'; sleep 30",
    );
    collect_while_not(&mut workspace, |workspace| title(workspace) == "local");
    // A program, as `ssh`, comes to the foreground and titles the tab.
    assert!(workspace.set_pane_running(id, true, false));
    workspace.pane(id).unwrap().send_text("\n");
    collect_while_not(&mut workspace, |workspace| title(workspace) == "remote");
    // It leaves: the shell's output, of no title, gives the title back,
    // told, and the terminal's own too.
    assert!(workspace.set_pane_running(id, false, false));
    workspace.pane(id).unwrap().send_text("\n");
    let events = collect_while_not(&mut workspace, |workspace| title(workspace) == "local");
    assert!(events.contains(&Event::TitleChanged(id)), "{events:?}");
    assert_eq!(
        workspace.pane(id).unwrap().terminal().unwrap().title(),
        "local"
    );
}

#[test]
fn a_shell_s_own_titles_stay() {
    // A title while no program other than a shell runs is the shell's.
    let (mut workspace, id, title) =
        stepped("printf '\\033]2;local\\007'; read a; printf '\\033]2;mine\\007'; sleep 30");
    collect_while_not(&mut workspace, |workspace| title(workspace) == "local");
    workspace.pane(id).unwrap().send_text("\n");
    collect_while_not(&mut workspace, |workspace| title(workspace) == "mine");
    // A program that sets none leaves the title as it was.
    assert!(workspace.set_pane_running(id, true, false));
    assert!(workspace.set_pane_running(id, false, false));
    std::thread::sleep(Duration::from_millis(100));
    let ids = workspace.pane_ids();
    workspace.collect(&ids, Instant::now());
    assert_eq!(title(&workspace), "mine");
    // The title that the shell sets as it comes back, as its prompt does,
    // stays over the program's.
    let (mut workspace, id, title) = stepped(
        "read a; printf '\\033]2;remote\\007'; read b; printf '\\033]2;prompt\\007back'; sleep 30",
    );
    assert!(workspace.set_pane_running(id, true, false));
    workspace.pane(id).unwrap().send_text("\n");
    collect_while_not(&mut workspace, |workspace| title(workspace) == "remote");
    assert!(workspace.set_pane_running(id, false, false));
    workspace.pane(id).unwrap().send_text("\n");
    collect_while_not(&mut workspace, |workspace| title(workspace) == "prompt");
    std::thread::sleep(Duration::from_millis(100));
    let ids = workspace.pane_ids();
    workspace.collect(&ids, Instant::now());
    assert_eq!(title(&workspace), "prompt");
}

#[test]
fn a_tab_s_label_is_its_title_or_its_place_and_its_changes_are_told() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 5"));
    let tab = workspace.window(window).unwrap().active_tab();
    workspace.take_events();
    let told = |workspace: &mut Workspace| {
        workspace
            .take_events()
            .iter()
            .filter(|event| **event == Event::Changed(Change::TabChanged { tab: tab.into() }))
            .count()
    };
    let label = |workspace: &Workspace| workspace.tab(tab).unwrap().label().to_owned();
    // Its place, without a title, told once.
    assert!(workspace.set_tab_place(tab, Some("src — vim".to_owned())));
    assert_eq!(
        (label(&workspace), told(&mut workspace)),
        ("src — vim".to_owned(), 1)
    );
    workspace.set_tab_place(tab, Some("src — vim".to_owned()));
    assert_eq!(told(&mut workspace), 0);
    // A title of its own before it, and back; a color.
    workspace.set_tab_title(tab, Some("work".to_owned()));
    assert_eq!(
        (label(&workspace), told(&mut workspace)),
        ("work".to_owned(), 1)
    );
    workspace.set_tab_color(tab, Some(Rgb::new(1, 2, 3)));
    assert_eq!(told(&mut workspace), 1);
    workspace.set_tab_title(tab, None);
    assert_eq!(
        (label(&workspace), told(&mut workspace)),
        ("src — vim".to_owned(), 1)
    );
    // Another pane's keyboard: its place goes, which the app gives anew.
    let first = workspace.active_pane(window).unwrap();
    let second = workspace
        .split(first, Direction::Horizontal, pane("sleep 5"), Side::Second)
        .unwrap();
    workspace.take_events();
    assert!(workspace.focus_pane(second));
    assert_eq!(
        (label(&workspace), told(&mut workspace)),
        (String::new(), 1)
    );
    assert!(!workspace.set_tab_place(TabId::of(999_999), None));
}

#[test]
fn a_kept_screen_tells_how_its_program_ended_in_the_language_shown() {
    let program = Program::command("/bin/sh", ["-c", "exit 3"]);
    let texts = Texts::new("it", &crate::l10n::KERNEL);
    let mut pane = Pane::spawn(
        &program,
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &texts,
        || {},
    );
    let start = Instant::now();
    while pane
        .exited(crate::config::CloseOnExit::Clean, Instant::now(), &texts)
        .is_none()
    {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the program ends"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    pane.update();
    let snapshot = pane.snapshot();
    let shown: String = (0..snapshot.rows())
        .map(|row| {
            snapshot
                .line(row)
                .cells()
                .iter()
                .map(|cell| match cell.content() {
                    lokyr_vt_core::page::Content::Char(c) if c != '\0' => c,
                    _ => ' ',
                })
                .collect::<String>()
        })
        .collect();
    assert!(
        shown.contains("[il programma è uscito con codice 3; un tasto chiude il pannello]"),
        "{shown:?}"
    );
}

#[test]
fn a_pane_that_cannot_start_tells_nothing() {
    let program = Program::command("/nonexistent/program", [""; 0]);
    let pane = Pane::spawn(
        &program,
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &Texts::new("en", &crate::l10n::KERNEL),
        || {},
    );
    assert!(pane.is_kept());
    let mut workspace = Workspace::new();
    workspace.open_window(pane);
    workspace.take_events();
    let ids = workspace.pane_ids();
    workspace.collect(&ids, Instant::now());
    assert_eq!(workspace.take_events(), []);
}

#[test]
fn a_pane_tells_the_program_that_runs_but_a_shell() {
    // A program that the shell became.
    let busy = pane("exec sleep 30");
    let start = Instant::now();
    while busy.running().as_deref() != Some("sleep") {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            busy.running()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
    // A shell at its prompt, here waiting for a line, runs nothing.
    let idle = pane("printf ready; read line");
    let start = Instant::now();
    loop {
        idle.select_all();
        if idle
            .selection_text()
            .is_some_and(|text| text.contains("ready"))
        {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(idle.running(), None);
}

/// Waits until `pane` runs `wanted`, for ten seconds at most.
fn running_until(pane: &Pane, wanted: Option<&str>) {
    let start = Instant::now();
    while pane.running().as_deref() != wanted {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "{:?}",
            pane.running()
        );
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_pane_tells_the_jobs_behind_the_shell() {
    // A job in the background, and one stopped, at a shell that reads.
    running_until(&pane("sleep 30 & read line"), Some("sleep"));
    // Stopped once it is `sleep`, rather than the shell's copy that
    // becomes it.
    running_until(
        &pane("sleep 30 & sleep 0.3; kill -STOP $!; read line"),
        Some("sleep"),
    );
    // A program that started a shell, which reads.
    running_until(
        &pane("awk 'BEGIN { system(\"sh -c \\\"read line\\\"\") }'"),
        Some("awk"),
    );
}

#[test]
fn a_pane_tells_the_script_that_a_shell_runs() {
    let script = std::env::temp_dir().join(format!("lokyr-script-{}.sh", std::process::id()));
    std::fs::write(&script, "read answer\n").unwrap();
    // A shell that runs it as a job, whose file names it, then reads a line
    // of its own.
    let shell = format!("set -m; sh {}; read line", script.display());
    let waits = pane(&shell);
    let name = script.file_name().unwrap().to_str().unwrap();
    running_until(&waits, Some(name));
    waits.text("\n");
    running_until(&waits, None);
    std::fs::remove_file(script).unwrap();
}

/// The line `before`, the cursor at its end, of the shell of `host`.
fn line_of(before: &str, host: Option<&str>) -> lokyr_plugin_sdk::host::TypedLine {
    lokyr_plugin_sdk::host::TypedLine {
        before: before.to_owned(),
        host: host.map(str::to_owned),
        ..Default::default()
    }
}

#[test]
fn a_typed_line_tells_the_machine_of_its_shell_and_none_of_a_program_s_output() {
    use crate::ssh::Seen;
    let until = |pane: &mut Pane, what: &str, done: &dyn Fn(&Pane) -> bool| {
        let start = Instant::now();
        while !done(pane) {
            assert!(start.elapsed() < Duration::from_secs(10), "{what}");
            pane.update();
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let mut workspace = Workspace::new();
    // A shell at a prompt of a line typed; then, of the same marks, a
    // program that is no shell, whose output holds them, then a remote
    // shell's folder, as over `ssh`; then a prompt that hides its input.
    // The terminal echoes no Return, as under a line editor.
    let window = workspace.open_window(pane(concat!(
        "stty -icanon -echo; ",
        r"printf '\033]133;A\007$ \033]133;B\007git'; read line; ",
        "exec perl -e '$| = 1; ",
        r#"print "\e]133;C\a\n\e]133;D\a\e]133;A\a> \e]133;B\als"; <STDIN>; "#,
        r#"print "\e]7;file://far.example/srv\a -l"; <STDIN>; "#,
        r#"system "stty icanon"; print " -a"; <STDIN>'"#,
    )));
    let id = workspace.active_pane(window).unwrap();
    let shown = |pane: &Pane, text: &str| {
        pane.snapshot()
            .typed_line()
            .is_some_and(|line| line.before == text)
    };
    let pane = workspace.pane_mut(id).unwrap();
    pane.set_tells_line(true);
    until(pane, "the shell's line", &|pane| shown(pane, "git"));
    assert_eq!(pane.typed_line(), Some(line_of("git", None)));
    // The program's output, of no shell that the pane knows.
    pane.text("\n");
    until(pane, "the program's line", &|pane| shown(pane, "ls"));
    assert_eq!(pane.typed_line(), None);
    // An `ssh` in front: its host's, as typed.
    let ssh = Seen {
        program: "/usr/bin/ssh".into(),
        args: vec!["me@build".to_owned()],
        directory: None,
    };
    workspace.set_pane_ssh(id, Some(ssh));
    let pane = workspace.pane_mut(id).unwrap();
    assert_eq!(pane.typed_line(), Some(line_of("ls", Some("build"))));
    // The name that its shell told, first.
    pane.text("\n");
    until(pane, "the remote line", &|pane| shown(pane, "ls -l"));
    assert_eq!(
        pane.typed_line(),
        Some(line_of("ls -l", Some("far.example")))
    );
    // None while what is typed is hidden.
    pane.text("\n");
    until(pane, "the hidden line", &|pane| shown(pane, "ls -l -a"));
    assert!(pane.hides_input());
    assert_eq!(pane.typed_line(), None);
}

#[test]
fn the_commands_that_start_are_told_of_their_machine_and_none_of_a_program_s_marks() {
    use crate::history::{Machine, ShellFile, ShellKind};
    use crate::ssh::Seen;
    // The marks of a command of `line`, whose start tells `token`, then a
    // prompt of `ls` typed, of a shell in `folder`.
    let command = |folder: &str, line: &str, token: &str| {
        format!(
            "\\033]7;file://{folder}\\007\\033]133;A{token}\\007$ \\033]133;B\\007{line}\\r\\n\
             \\033]133;C{token}\\007\\033]133;D;0\\007\\033]133;A{token}\\007$ \\033]133;B\\007ls"
        )
    };
    let own = ";lokyr_token=t";
    let note = "\\033]133;E;lokyr_token=t;pid=1;shell=zsh;histfile_url=/home/me/.zsh\\007";
    let script = format!(
        "stty -icanon -echo; read line; printf '{}{note}'; read line; printf '{}'; read line; \
         printf '{}'; read line",
        command("/here", " make  test", own),
        command("/here", "a file", ""),
        command("far.example/srv", "uptime", ""),
    );
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(&script));
    let id = workspace.active_pane(window).unwrap();
    let pane = workspace.pane_mut(id).unwrap();
    pane.terminal().unwrap().set_shell_token(Some("t"));
    pane.set_tells_entered(true);
    assert_eq!(pane.history_place(), None);
    let commands = |pane: &Pane| {
        pane.terminal()
            .unwrap()
            .commands_meeting(-1000, 1000)
            .iter()
            .filter(|command| command.output.is_some())
            .count()
    };
    let at_ls = |pane: &Pane| {
        let line = pane.terminal().unwrap().typed_line();
        line.is_some_and(|line| line.before == "ls")
    };
    let next = |pane: &Pane| {
        let (start, before) = (Instant::now(), commands(pane));
        pane.text("\n");
        while commands(pane) == before || !at_ls(pane) {
            assert!(start.elapsed() < Duration::from_secs(10), "a command");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    next(pane);
    let started = pane.take_started();
    let [make] = &started[..] else {
        panic!("one command: {started:?}");
    };
    assert_eq!(make.line, " make  test");
    assert_eq!(make.run.pane, id.get());
    assert_eq!(make.machine, None);
    assert_eq!(make.folder.as_deref(), Some("/here"));
    assert_eq!(pane.take_started(), []);
    let place = pane.history_place().unwrap();
    assert_eq!((place.machine, place.folder), (None, Some("/here".into())));
    assert_eq!(
        place.shell,
        Some(ShellFile {
            path: "/home/me/.zsh".into(),
            kind: ShellKind::Zsh
        })
    );
    // Marks of no token, as of a file's output.
    next(pane);
    assert_eq!(pane.take_started(), []);
    // The same, over an `ssh`.
    let ssh = Seen {
        program: "/usr/bin/ssh".into(),
        args: vec!["me@box".to_owned()],
        directory: None,
    };
    workspace.set_pane_ssh(id, Some(ssh));
    let pane = workspace.pane_mut(id).unwrap();
    next(pane);
    let started = pane.take_started();
    let [uptime] = &started[..] else {
        panic!("one command: {started:?}");
    };
    let away = Machine {
        ssh: Some("box".to_owned()),
        host: Some("far.example".to_owned()),
    };
    assert_eq!(uptime.line, "uptime");
    assert_eq!(uptime.machine.as_ref(), Some(&away));
    assert_eq!(uptime.folder.as_deref(), Some("/srv"));
    let place = pane.history_place().unwrap();
    assert_eq!(place.machine, Some(away));
    assert_eq!(place.folder.as_deref(), Some("/srv"));
    assert_eq!(place.shell, None);
    // Unasked, the pane keeps none.
    pane.set_tells_entered(false);
    assert_eq!(pane.take_started(), []);
}

#[test]
fn a_word_is_completed_where_a_shell_of_this_machine_edits_its_line_but_fish_s() {
    use crate::ssh::Seen;
    let folder = std::env::temp_dir().canonicalize().unwrap();
    // A prompt of each shell that notes itself, then one of a list under it.
    let prompt = |shell: &str, after: &str| {
        format!(
            "printf '\\r\\n\\033]133;E;lokyr_token=t;pid=1;shell={shell};path_url=/{shell}/bin\\007\
             \\033]133;A;lokyr_token=t\\007$ \\033]133;B\\007ls {shell}{after}'; read line; "
        )
    };
    let script = format!(
        "cd '{}'; stty -icanon -echo; read line; printf '\\033]7;file:///told\\007'; {}{}{}",
        folder.display(),
        prompt("zsh", ""),
        prompt("fish", ""),
        prompt("bash", "\\0337\\r\\nbashrc\\0338"),
    );
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(&script));
    let id = workspace.active_pane(window).unwrap();
    let pane = workspace.pane_mut(id).unwrap();
    pane.terminal().unwrap().set_shell_token(Some("t"));
    assert_eq!(pane.completion_place(), None);
    let next = |pane: &Pane, before: &str| {
        let start = Instant::now();
        pane.text("\n");
        while pane.typed_line().is_none_or(|line| line.before != before) {
            assert!(start.elapsed() < Duration::from_secs(10), "{before}");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    next(pane, "ls zsh");
    let place = pane.completion_place().unwrap();
    let (column, row) = pane.terminal().unwrap().cursor_cell();
    assert_eq!(column, 8);
    assert_eq!(
        place,
        crate::completions::Place {
            line: "ls zsh".to_owned(),
            told: Some("/told".into()),
            folder: Some(folder),
            path: Some("/zsh/bin".to_owned()),
            shell: Some("zsh".to_owned()),
            cursor: Some(crate::completions::Cursor {
                cell: (column, row),
                columns: grid().columns,
                widths: pane.terminal().unwrap().widths(),
            }),
            completes: false,
        }
    );
    next(pane, "ls fish");
    assert_eq!(pane.completion_place(), None);
    next(pane, "ls bash");
    let start = Instant::now();
    while !pane.typed_line().unwrap().below {
        assert!(start.elapsed() < Duration::from_secs(10), "a list");
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(pane.completion_place(), None);
    // Nor of a shell on another machine, whose prompt tells no token.
    let window = workspace.open_window(self::pane(
        "stty -icanon -echo; printf '\\033]133;A\\007$ \\033]133;B\\007ls'; read line",
    ));
    let away = workspace.active_pane(window).unwrap();
    let start = Instant::now();
    let typed = |workspace: &Workspace| {
        let line = workspace.pane(away).unwrap().typed_line();
        line.is_some_and(|line| line.before == "ls")
    };
    while !typed(&workspace) {
        assert!(start.elapsed() < Duration::from_secs(10), "a prompt");
        std::thread::sleep(Duration::from_millis(5));
    }
    let place = |workspace: &Workspace| workspace.pane(away).unwrap().completion_place();
    assert_eq!(place(&workspace).unwrap().line, "ls");
    let ssh = Seen {
        program: "/usr/bin/ssh".into(),
        args: vec!["me@box".to_owned()],
        directory: None,
    };
    workspace.set_pane_ssh(away, Some(ssh));
    assert_eq!(place(&workspace), None);
}

#[test]
fn a_typed_line_of_a_source_s_pane_is_its_terminal_s_machine_s() {
    let (mut pane, source) = Pane::of_source(
        PaneId::new(),
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &Texts::new("en", &crate::l10n::KERNEL),
        std::io::sink(),
        |_| {},
        || {},
    );
    let source = source.expect("the source");
    let until = |pane: &mut Pane, text: &str| {
        let start = Instant::now();
        while pane
            .snapshot()
            .typed_line()
            .is_none_or(|line| line.before != text)
        {
            assert!(start.elapsed() < Duration::from_secs(10), "{text}");
            pane.update();
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    pane.set_tells_line(true);
    assert!(source.push(b"\x1b]133;A\x07$ \x1b]133;B\x07ls"));
    until(&mut pane, "ls");
    // A machine that nothing told: none. Of a terminal of this one, this
    // one's.
    assert_eq!(pane.typed_line(), None);
    pane.set_source_terminal(Some("/dev/null".into()));
    assert_eq!(pane.typed_line(), Some(line_of("ls", None)));
    // Of a folder that its shell told there, that machine's.
    assert!(source.push(b"\x1b]7;file://far.example/srv\x07 -l"));
    until(&mut pane, "ls -l");
    assert_eq!(
        pane.typed_line(),
        Some(line_of("ls -l", Some("far.example")))
    );
}

#[test]
fn a_prompt_that_its_shell_draws_again_is_where_the_last_frame_told_it() {
    let mut pane = pane(concat!(
        "stty -icanon -echo; ",
        r"printf '\033]133;A\007$ \033]133;B\007git'; read line; ",
        r"printf '\r\033[J\033]133;A\007$ '; read line",
    ));
    let until = |pane: &Pane, line: Option<lokyr_plugin_sdk::host::TypedLine>| {
        let start = Instant::now();
        while pane.typed_line() != line {
            assert!(start.elapsed() < Duration::from_secs(10), "{line:?}");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    until(&pane, Some(line_of("git", None)));
    let here = |pane: &Pane| pane.history_place().map(|place| place.machine);
    assert_eq!(here(&pane), Some(None));
    pane.set_tells_line(true);
    pane.update();
    assert_eq!(pane.line_changed(), Some(Some(line_of("git", None))));
    // Drawn again up to its input, the last frame's holds, until the next.
    pane.text("\n");
    until(&pane, None);
    assert_eq!(here(&pane), Some(None));
    pane.update();
    assert_eq!(pane.line_changed(), Some(None));
    assert_eq!(here(&pane), None);
}

#[test]
fn the_line_of_the_pane_s_own_shell_that_tells_completions_is_told_apart_from_any_other() {
    use crate::ssh::Seen;
    // A shell that notes itself as `note` tells, at a prompt of the text
    // `line`; then prompts of no note nor token, as a host's shell marks
    // its own.
    let own = |note: &str, line: &str| {
        format!(
            "printf '\\r\\n\\033]133;E;lokyr_token=t;pid=1;{note}\\007\\033]133;A;lokyr_token=t\\007$ \
             \\033]133;B\\007{line}'; read line; "
        )
    };
    let script = format!(
        "stty -icanon -echo; read line; {}{}{}printf '\\033]133;C;lokyr_token=t\\007\\r\\n\\033]133;A\\007> \
         \\033]133;B\\007far'; read line",
        own("shell=bash", "one"),
        own("shell=zsh", "two"),
        own("shell=zsh;completes=1", "three"),
    );
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(&script));
    let id = workspace.active_pane(window).unwrap();
    let pane = workspace.pane_mut(id).unwrap();
    pane.terminal().unwrap().set_shell_token(Some("t"));
    pane.set_tells_line(true);
    assert!(!pane.shown_line_completed());
    // The next line, as a frame tells it.
    let next = |pane: &mut Pane, text: &str| {
        pane.text("\n");
        let start = Instant::now();
        loop {
            pane.update();
            pane.line_changed();
            if pane.shown_line().is_some_and(|line| line.before == text) {
                return pane.shown_line_completed();
            }
            assert!(start.elapsed() < Duration::from_secs(10), "{text}");
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    assert!(!next(pane, "one"));
    assert!(!next(pane, "two"));
    assert!(next(pane, "three"));
    // The host's, of the same note of the pane's own shell.
    let ssh = Seen {
        program: "/usr/bin/ssh".into(),
        args: vec!["me@box".to_owned()],
        directory: None,
    };
    workspace.set_pane_ssh(id, Some(ssh));
    let pane = workspace.pane_mut(id).unwrap();
    assert!(!next(pane, "far"));
    assert_eq!(pane.shown_line(), Some(&line_of("far", Some("box"))));
    let note = pane.terminal().unwrap().shell_note();
    assert!(note.is_some_and(|note| note.completes));
}

#[test]
fn a_frame_tells_the_typed_line_once_as_it_changes_while_it_is_asked() {
    let mut pane = pane(concat!(
        "stty -icanon -echo; ",
        r"printf '\033]133;A\007$ \033]133;B\007git'; read line; printf ' st'; read line; ",
        r"printf '\r\n\033]133;A\007$ \033]133;B\007git st'; read line; ",
        r"printf '\033]133;C\007\r\ndone'; read line",
    ));
    // Frames until one tells a line, or ten seconds.
    let told = |pane: &mut Pane| {
        let start = Instant::now();
        loop {
            pane.update();
            if let Some(line) = pane.line_changed() {
                return line;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "a line");
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let git = || {
        let start = Instant::now();
        move |pane: &Pane| {
            assert!(start.elapsed() < Duration::from_secs(10), "the prompt");
            pane.typed_line() == Some(line_of("git", None))
        }
    };
    // Unasked, the frames tell none, whatever the shell edits.
    let shows = git();
    while !shows(&pane) {
        std::thread::sleep(Duration::from_millis(10));
    }
    pane.update();
    assert_eq!(pane.line_changed(), None);
    assert_eq!(pane.snapshot().typed_line(), None);
    // Asked, the next frame tells the line that shows, once.
    pane.set_tells_line(true);
    pane.update();
    assert_eq!(pane.line_changed(), Some(Some(line_of("git", None))));
    pane.update();
    assert_eq!(pane.line_changed(), None);
    // Told again to one that starts to listen.
    pane.tell_line_again();
    pane.update();
    assert_eq!(pane.line_changed(), Some(Some(line_of("git", None))));
    // As it changes, and gone as the command runs.
    pane.text("\n");
    while told(&mut pane) != Some(line_of("git st", None)) {}
    // The same, of a prompt on other rows.
    pane.text("\n");
    while told(&mut pane) != Some(line_of("git st", None)) {}
    pane.text("\n");
    while told(&mut pane).is_some() {}
    // Asked no more, none.
    pane.set_tells_line(false);
    pane.tell_line_again();
    pane.update();
    assert_eq!(pane.line_changed(), None);
}

#[test]
fn the_edited_command_line_is_a_shell_s_in_front_alone() {
    use lokyr_plugin_sdk::host::{PaneId, check_run_line};
    // A prompt's marks, A and B, then a line read.
    let prompt = r"printf '\033]133;A\007$ \033]133;B\007'";
    let until = |pane: &Pane, done: &dyn Fn(&Pane) -> bool| {
        let start = Instant::now();
        while !done(pane) {
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(20));
        }
    };
    // The shell in front, at its prompt of nothing typed: its line, which
    // a line run takes.
    let shell = pane(&format!("{prompt}; read line"));
    until(&shell, &|pane| pane.edited_command_line().is_some());
    assert_eq!(shell.edited_command_line().as_deref(), Some(""));
    let runs = |pane: &Pane| check_run_line(PaneId(1), pane.edited_command_line().as_deref(), "ls");
    assert_eq!(runs(&shell), Ok(()));
    // A program in front of the same marks, which reads its input: none,
    // and a line run refused.
    let program = pane(&format!("{prompt}; exec cat"));
    running_until(&program, Some("cat"));
    until(&program, &|pane| {
        pane.select_all();
        pane.selection_text().is_some_and(|text| text.contains('$'))
    });
    assert_eq!(program.edited_command_line(), None);
    assert!(runs(&program).is_err());
    // A program that the shell forked, as a script's `ssh` is, the shell
    // waiting for it in the same group: none either.
    let forked = pane(&format!("{prompt}; cat; true"));
    running_until(&forked, Some("cat"));
    until(&forked, &|pane| {
        pane.select_all();
        pane.selection_text().is_some_and(|text| text.contains('$'))
    });
    assert!(!forked.shell_in_front());
    assert_eq!(forked.edited_command_line(), None);
    assert!(runs(&forked).is_err());
}

#[test]
fn a_pane_tells_its_contexts() {
    // As its frames show them, but for the app's own changes.
    let mut pane = pane("printf 'ready'; sleep 10");
    assert!(pane.contexts().is_empty());
    // Once the program shows what it shows, so that no output moves the
    // selection's rows away.
    let start = Instant::now();
    loop {
        pane.select_all();
        if pane
            .selection_text()
            .is_some_and(|text| text.contains("ready"))
        {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    // The app's own change, as the terminal has it, before the frame;
    // then as the frame shows it.
    assert_eq!(pane.contexts(), ["selection"]);
    pane.update();
    assert_eq!(pane.contexts(), ["selection"]);
    pane.clear_selection();
    assert!(pane.contexts().is_empty());
    pane.update();
    assert!(pane.contexts().is_empty());
    let mut alternate = self::pane("printf '\\033[?1049h'; sleep 10");
    let start = Instant::now();
    while alternate.contexts().is_empty() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
        alternate.update();
    }
    assert_eq!(alternate.contexts(), ["alternate-screen"]);
}

#[test]
fn a_marked_cell_s_line_and_link_keep_its_row_s_number_as_output_scrolls_the_view() {
    let pane = pane(concat!(
        "stty -echo; printf '\\033]8;;https://lokyr.dev/osc\\033\\\\see\\033]8;;\\033\\\\ ",
        "https://lokyr.dev/x\\n'; read line; seq 1 60; echo done; read line"
    ));
    let text = |row| {
        pane.line_text(row, 4)
            .map(|(text, _)| text.trim_end().to_owned())
    };
    let wait = |done: &dyn Fn() -> bool| {
        let start = Instant::now();
        while !done() {
            assert!(start.elapsed() < Duration::from_secs(10));
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    let first = "see https://lokyr.dev/x".to_owned();
    wait(&|| text(0).as_deref() == Some(first.as_str()));
    // A menu's cell, on the OSC 8 link.
    pane.mark_cell((1, 0));
    assert_eq!(pane.marked_cell(), Some((1, 0)));
    assert_eq!(pane.origin().map(|origin| origin.top), Some(0));
    // Output scrolls the line into the scrollback: the view's first row
    // shows another, and the row numbered 0 is still the line.
    pane.send_text("\r");
    wait(&|| {
        pane.origin().is_some_and(|origin| origin.top > 0) && text(61).as_deref() == Some("done")
    });
    assert_eq!(pane.marked_cell(), Some((1, 0)));
    assert_eq!(text(0), Some(first));
    assert_eq!(pane.link_at(1, 0).as_deref(), Some("https://lokyr.dev/osc"));
    let (_, cells) = pane.line_text(0, 4).unwrap();
    assert_eq!(cells[0], (0, 0));
    assert_eq!(text(1).as_deref(), Some("1"));
    pane.unmark_cell();
    assert_eq!(pane.marked_cell(), None);
}

/// The workspace as its changes tell it, from the empty one.
mod told {
    use std::collections::{BTreeMap, BTreeSet};

    use lokyr_plugin_sdk::event::WorkspaceEvent as Change;
    use lokyr_plugin_sdk::host as sdk;
    use proptest::prelude::*;

    use super::{changes, pane};
    use crate::workspace::{
        Direction, Edge, Layout, PaneId, Ratio, Side, TabId, Window as Shown, Workspace,
    };

    /// A window's tabs, in their order, and the one that it shows.
    #[derive(Debug, Default, PartialEq, Eq)]
    struct Window {
        tabs: Vec<sdk::TabId>,
        shown: Option<sdk::TabId>,
    }

    /// A tab's window, its panes and the one that has its keyboard.
    #[derive(Debug, PartialEq, Eq)]
    struct Tab {
        window: sdk::WindowId,
        panes: BTreeSet<sdk::PaneId>,
        active: Option<sdk::PaneId>,
    }

    #[derive(Debug, Default, PartialEq, Eq)]
    struct Told {
        windows: BTreeMap<sdk::WindowId, Window>,
        tabs: BTreeMap<sdk::TabId, Tab>,
    }

    impl Told {
        /// What `workspace` holds, as its changes would tell it.
        fn of(workspace: &Workspace) -> Self {
            let mut told = Self::default();
            for window in workspace.windows() {
                let shown = Window {
                    tabs: window.tabs().iter().map(|&tab| tab.into()).collect(),
                    shown: Some(window.active_tab().into()),
                };
                told.windows.insert(window.id().into(), shown);
                for &tab in window.tabs() {
                    let tab = workspace.tab(tab).unwrap();
                    let panes = tab.layout().panes().into_iter().map(Into::into).collect();
                    let shown = Tab {
                        window: tab.window().into(),
                        panes,
                        active: Some(tab.active_pane().into()),
                    };
                    told.tabs.insert(tab.id().into(), shown);
                }
            }
            told
        }

        /// Takes `change`, which changes what it tells, and the tabs whose
        /// layouts it changed into `laid_out`.
        fn take(&mut self, change: &Change, laid_out: &mut BTreeSet<sdk::TabId>) {
            match *change {
                // A tab's look, a pane's title, a group and a session, which
                // the model does not keep.
                Change::TabChanged { .. }
                | Change::PaneChanged { .. }
                | Change::GroupChanged { .. }
                | Change::SessionChanged { .. }
                | Change::BroadcastChanged { .. } => {}
                Change::WindowOpened { window } => {
                    assert!(self.windows.insert(window, Window::default()).is_none());
                }
                Change::WindowClosed { window } => {
                    let closed = self.windows.remove(&window).unwrap();
                    assert!(closed.tabs.is_empty(), "its tabs before it");
                }
                Change::TabCreated { tab, window, index } => {
                    let into = self.window(window);
                    into.tabs.insert(index, tab);
                    into.shown.get_or_insert(tab);
                    let created = Tab {
                        window,
                        panes: BTreeSet::new(),
                        active: None,
                    };
                    assert!(self.tabs.insert(tab, created).is_none());
                }
                Change::TabClosed {
                    tab: id,
                    window: from,
                } => {
                    let closed = self.tabs.remove(&id).unwrap();
                    assert_eq!(closed.window, from);
                    assert!(closed.panes.is_empty(), "its panes before it");
                    let from = self.window(from);
                    from.tabs.retain(|&tab| tab != id);
                    if from.shown == Some(id) {
                        from.shown = None;
                    }
                }
                Change::TabActivated {
                    tab: id,
                    window: of,
                } => {
                    let of = self.window(of);
                    assert!(of.tabs.contains(&id));
                    assert_ne!(of.shown, Some(id));
                    of.shown = Some(id);
                }
                Change::TabMoved {
                    tab: id,
                    from,
                    window: into,
                    index,
                } => {
                    let left = self.window(from);
                    let at = left.tabs.iter().position(|&tab| tab == id).unwrap();
                    left.tabs.remove(at);
                    if from != into && left.shown == Some(id) {
                        left.shown = None;
                    }
                    assert!(from != into || at != index, "a move in place");
                    let taken = self.window(into);
                    taken.tabs.insert(index, id);
                    taken.shown.get_or_insert(id);
                    self.tab(id).window = into;
                }
                Change::PaneCreated { pane, tab: id } => {
                    let into = self.tab(id);
                    assert!(into.panes.insert(pane));
                    into.active.get_or_insert(pane);
                }
                Change::PaneClosed { pane, tab: id } => {
                    let from = self.tab(id);
                    assert!(from.panes.remove(&pane));
                    if from.active == Some(pane) {
                        from.active = None;
                    }
                }
                Change::PaneFocused { pane, tab: id } => {
                    let of = self.tab(id);
                    assert!(of.panes.contains(&pane));
                    assert_ne!(of.active, Some(pane));
                    of.active = Some(pane);
                }
                Change::PaneMoved {
                    pane,
                    from,
                    tab: id,
                } => {
                    let left = self.tab(from);
                    assert!(left.panes.remove(&pane));
                    if left.active == Some(pane) {
                        left.active = None;
                    }
                    let taken = self.tab(id);
                    assert!(taken.panes.insert(pane));
                    taken.active.get_or_insert(pane);
                }
                Change::LayoutChanged { tab } => {
                    laid_out.insert(tab);
                }
            }
        }
    }

    impl Told {
        fn window(&mut self, id: sdk::WindowId) -> &mut Window {
            self.windows.get_mut(&id).unwrap()
        }

        fn tab(&mut self, id: sdk::TabId) -> &mut Tab {
            self.tabs.get_mut(&id).unwrap()
        }
    }

    /// The item of `of` at `index`, round its length.
    fn pick<T: Copy>(of: &[T], index: usize) -> Option<T> {
        of.get(index % of.len().max(1)).copied()
    }

    #[derive(Clone, Debug)]
    enum Operation {
        OpenWindow,
        CloseWindow(usize),
        OpenTab(usize, usize),
        CloseTab(usize),
        ActivateTab(usize),
        MoveTab(usize, usize, usize),
        TabToNewWindow(usize),
        Split(usize, bool, bool),
        ClosePane(usize),
        FocusPane(usize),
        SetRatio(usize, Vec<bool>, Option<f64>),
        ResizePane(usize, u8, f64),
        Equalize(usize),
        Zoom(usize, Option<usize>),
        PaneToNewTab(usize, usize, usize),
        PaneToNewWindow(usize),
    }

    fn operation() -> impl Strategy<Value = Operation> {
        let index = || 0..4usize;
        prop_oneof![
            2 => Just(Operation::OpenWindow),
            1 => any::<usize>().prop_map(Operation::CloseWindow),
            3 => (any::<usize>(), index()).prop_map(|(window, at)| Operation::OpenTab(window, at)),
            1 => any::<usize>().prop_map(Operation::CloseTab),
            2 => any::<usize>().prop_map(Operation::ActivateTab),
            2 => (any::<usize>(), any::<usize>(), index())
                .prop_map(|(tab, window, at)| Operation::MoveTab(tab, window, at)),
            1 => any::<usize>().prop_map(Operation::TabToNewWindow),
            4 => (any::<usize>(), any::<bool>(), any::<bool>())
                .prop_map(|(pane, vertical, first)| Operation::Split(pane, vertical, first)),
            2 => any::<usize>().prop_map(Operation::ClosePane),
            2 => any::<usize>().prop_map(Operation::FocusPane),
            1 => (
                any::<usize>(),
                proptest::collection::vec(any::<bool>(), 0..3),
                proptest::option::of(0.0..1.0f64),
            )
                .prop_map(|(tab, path, share)| Operation::SetRatio(tab, path, share)),
            2 => (any::<usize>(), 0..4u8, -1.0..1.0f64)
                .prop_map(|(pane, edge, by)| Operation::ResizePane(pane, edge, by)),
            1 => any::<usize>().prop_map(Operation::Equalize),
            2 => (any::<usize>(), proptest::option::of(any::<usize>()))
                .prop_map(|(tab, pane)| Operation::Zoom(tab, pane)),
            1 => (any::<usize>(), any::<usize>(), index())
                .prop_map(|(pane, window, at)| Operation::PaneToNewTab(pane, window, at)),
            1 => any::<usize>().prop_map(Operation::PaneToNewWindow),
        ]
    }

    /// Makes `operation` on `workspace`, its targets picked among those
    /// that are open; whether it had them.
    fn make(workspace: &mut Workspace, operation: Operation) -> bool {
        let windows: Vec<_> = workspace.windows().map(Shown::id).collect();
        let tabs: Vec<TabId> = windows
            .iter()
            .flat_map(|&window| workspace.window(window).unwrap().tabs().to_vec())
            .collect();
        let panes: Vec<PaneId> = workspace.pane_ids();
        let window = |index| pick(&windows, index);
        let tab = |index| pick(&tabs, index);
        let pane_at = |index| pick(&panes, index);
        match operation {
            Operation::OpenWindow => {
                workspace.open_window(pane("exec sleep 30"));
            }
            Operation::CloseWindow(at) => {
                let Some(window) = window(at) else {
                    return false;
                };
                assert!(workspace.close_window(window));
            }
            Operation::OpenTab(at, index) => {
                let Some(window) = window(at) else {
                    return false;
                };
                assert!(
                    workspace
                        .open_tab(window, pane("exec sleep 30"), index)
                        .is_some()
                );
            }
            Operation::CloseTab(at) => {
                let Some(tab) = tab(at) else { return false };
                assert!(workspace.close_tab(tab));
            }
            Operation::ActivateTab(at) => {
                let Some(tab) = tab(at) else { return false };
                assert!(workspace.activate_tab(tab));
            }
            Operation::MoveTab(at, to, index) => {
                let (Some(tab), Some(window)) = (tab(at), window(to)) else {
                    return false;
                };
                assert!(workspace.move_tab(tab, window, index));
            }
            Operation::TabToNewWindow(at) => {
                let Some(tab) = tab(at) else { return false };
                assert!(workspace.tab_to_new_window(tab).is_some());
            }
            Operation::Split(at, vertical, first) => {
                let Some(target) = pane_at(at) else {
                    return false;
                };
                let direction = if vertical {
                    Direction::Vertical
                } else {
                    Direction::Horizontal
                };
                let side = if first { Side::First } else { Side::Second };
                let split = workspace.split(target, direction, pane("exec sleep 30"), side);
                assert!(split.is_some());
            }
            Operation::ClosePane(at) => {
                let Some(target) = pane_at(at) else {
                    return false;
                };
                assert!(workspace.close_pane(target));
            }
            Operation::FocusPane(at) => {
                let Some(target) = pane_at(at) else {
                    return false;
                };
                assert!(workspace.focus_pane(target));
            }
            Operation::SetRatio(at, path, share) => {
                let Some(tab) = tab(at) else { return false };
                let path: Vec<Side> = path
                    .into_iter()
                    .map(|first| if first { Side::First } else { Side::Second })
                    .collect();
                workspace.set_ratio(tab, &path, share.map(Ratio::of_cells));
            }
            Operation::ResizePane(at, edge, by) => {
                let Some(target) = pane_at(at) else {
                    return false;
                };
                let edge = [Edge::Left, Edge::Right, Edge::Top, Edge::Bottom][usize::from(edge)];
                workspace.resize_pane(target, edge, by);
            }
            Operation::Equalize(at) => {
                let Some(tab) = tab(at) else { return false };
                assert!(workspace.equalize(tab));
            }
            Operation::Zoom(at, zoomed) => {
                let Some(tab) = tab(at) else { return false };
                // Any pane, one of another tab's too, which it refuses.
                workspace.zoom(tab, zoomed.and_then(pane_at));
            }
            Operation::PaneToNewTab(at, to, index) => {
                let (Some(target), Some(window)) = (pane_at(at), window(to)) else {
                    return false;
                };
                assert!(workspace.pane_to_new_tab(target, window, index).is_some());
            }
            Operation::PaneToNewWindow(at) => {
                let Some(target) = pane_at(at) else {
                    return false;
                };
                assert!(workspace.pane_to_new_window(target).is_some());
            }
        }
        true
    }

    /// Each tab's layout and zoom.
    fn layouts(workspace: &Workspace) -> BTreeMap<sdk::TabId, (Layout, Option<PaneId>)> {
        workspace
            .windows()
            .flat_map(|window| window.tabs().to_vec())
            .map(|id| {
                let tab = workspace.tab(id).unwrap();
                (id.into(), (tab.layout().clone(), tab.zoomed()))
            })
            .collect()
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(24))]

        #[test]
        fn the_changes_tell_every_change_and_nothing_else(
            operations in proptest::collection::vec(operation(), 1..24),
        ) {
            let mut workspace = Workspace::new();
            let mut told = Told::default();
            for operation in operations {
                let before = layouts(&workspace);
                let made = format!("{operation:?}");
                make(&mut workspace, operation);
                let mut laid_out = BTreeSet::new();
                for change in changes(&mut workspace) {
                    told.take(&change, &mut laid_out);
                }
                prop_assert_eq!(&told, &Told::of(&workspace), "after {}", made);
                let panes: BTreeSet<sdk::PaneId> =
                    workspace.pane_ids().into_iter().map(Into::into).collect();
                let told_panes: BTreeSet<sdk::PaneId> =
                    told.tabs.values().flat_map(|tab| tab.panes.iter().copied()).collect();
                prop_assert_eq!(panes, told_panes, "after {}", made);
                // A layout changed if and only if its change is told.
                for (tab, now) in layouts(&workspace) {
                    if let Some(was) = before.get(&tab) {
                        prop_assert_eq!(
                            was != &now,
                            laid_out.contains(&tab),
                            "{:?} after {}",
                            tab,
                            made
                        );
                    }
                }
            }
        }
    }
}

/// Collects until the marks of `tab` of `workspace` hold `done`, for ten
/// seconds at most, and returns the events collected.
fn collect_marks(
    workspace: &mut Workspace,
    tab: TabId,
    done: impl Fn(&Marks) -> bool,
) -> Vec<Event> {
    let start = Instant::now();
    let mut events = Vec::new();
    loop {
        let ids = workspace.pane_ids();
        workspace.collect(&ids, Instant::now());
        events.extend(workspace.take_events());
        let marks = workspace.tab(tab).unwrap().marks();
        if done(&marks) {
            return events;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{marks:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

#[test]
fn a_hidden_tab_s_output_and_bell_mark_it_until_it_shows() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("read line"));
    let shown = workspace.window(window).unwrap().active_tab();
    // A tab behind the first, which prints, then rings.
    let hidden = workspace
        .open_tab(
            window,
            pane("sleep 0.2; echo out; read line; printf '\\a'; read line"),
            1,
        )
        .unwrap();
    let hidden_pane = workspace.tab(hidden).unwrap().active_pane();
    let events = collect_marks(&mut workspace, hidden, |marks| marks.activity);
    assert!(!workspace.tab(hidden).unwrap().marks().bell);
    let told = |events: &[Event], tab: TabId| {
        events
            .iter()
            .any(|event| *event == Event::Changed(Change::TabChanged { tab: tab.into() }))
    };
    assert!(told(&events, hidden), "{events:?}");
    workspace.pane(hidden_pane).unwrap().text("\n");
    collect_marks(&mut workspace, hidden, |marks| marks.bell);
    // Shown, they are seen; the tab that showed marks nothing of its own.
    assert!(workspace.activate_tab(hidden));
    let marks = workspace.tab(hidden).unwrap().marks();
    assert!(!marks.activity && !marks.bell, "{marks:?}");
    assert!(told(&workspace.take_events(), hidden));
    assert_eq!(workspace.tab(shown).unwrap().marks(), Marks::default());
}

#[test]
fn a_shown_tab_s_bell_marks_it_while_its_window_has_not_the_focus() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        "read line; printf '\\a'; read line; printf '\\a'; read line",
    ));
    let shown = workspace.window(window).unwrap().active_tab();
    let shown_pane = workspace.tab(shown).unwrap().active_pane();
    let hidden = workspace
        .open_tab(window, pane("read line; printf '\\a'; read line"), 1)
        .unwrap();
    let hidden_pane = workspace.tab(hidden).unwrap().active_pane();
    assert!(workspace.activate_tab(shown));
    // The rings of a pane, of the events until its bell.
    let rang = |workspace: &mut Workspace, pane: PaneId| {
        workspace.pane(pane).unwrap().text("\n");
        let start = Instant::now();
        let mut events = Vec::new();
        while !events.contains(&Event::Bell(pane)) {
            assert!(start.elapsed() < Duration::from_secs(10), "{events:?}");
            std::thread::sleep(Duration::from_millis(10));
            let ids = workspace.pane_ids();
            workspace.collect(&ids, Instant::now());
            events.extend(workspace.take_events());
        }
        events
    };
    // Its window has the focus: the shown tab's bell is seen.
    rang(&mut workspace, shown_pane);
    assert!(!workspace.tab(shown).unwrap().marks().bell);
    // Behind, its bell marks it, which `tab-changed` tells, as the tab
    // behind's does.
    assert!(workspace.set_window_focused(window, false));
    let events = rang(&mut workspace, shown_pane);
    assert!(workspace.tab(shown).unwrap().marks().bell);
    assert!(
        events.contains(&Event::Changed(Change::TabChanged { tab: shown.into() })),
        "{events:?}"
    );
    rang(&mut workspace, hidden_pane);
    assert!(workspace.tab(hidden).unwrap().marks().bell);
    // The window takes the focus: its shown tab's bell is seen, the tab
    // behind's stays until it shows.
    assert!(workspace.set_window_focused(window, true));
    assert!(!workspace.tab(shown).unwrap().marks().bell);
    assert!(workspace.tab(hidden).unwrap().marks().bell);
    assert!(workspace.activate_tab(hidden));
    assert!(!workspace.tab(hidden).unwrap().marks().bell);
}

#[test]
fn a_shown_tab_s_output_marks_nothing_and_its_progress_marks_it() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        "printf 'out\\033]9;4;1;40\\a'; read line; printf '\\033]9;4;2\\a'; read line; printf '\\033]9;4;0\\a'; read line",
    ));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    collect_marks(&mut workspace, tab, |marks| {
        marks.progress == Some(terminal::Progress::Set(40))
    });
    assert!(!workspace.tab(tab).unwrap().marks().activity);
    workspace.pane(id).unwrap().text("\n");
    collect_marks(&mut workspace, tab, |marks| {
        marks.progress == Some(terminal::Progress::Error(None))
    });
    workspace.pane(id).unwrap().text("\n");
    collect_marks(&mut workspace, tab, |marks| marks.progress.is_none());
}

#[test]
fn a_tab_runs_a_program_while_any_of_its_panes_does_whichever_has_the_keyboard() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("read line"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let b = workspace
        .split(a, Direction::Horizontal, pane("read line"), Side::Second)
        .unwrap();
    let marks = |workspace: &Workspace| workspace.tab(tab).unwrap().marks();
    // A build in the first pane, full screen; the keyboard in the second's
    // shell: the tab runs it, of the second's screen.
    assert!(workspace.focus_pane(a));
    assert!(workspace.set_pane_running(a, true, true));
    assert!(marks(&workspace).running && marks(&workspace).alternate);
    assert!(workspace.focus_pane(b));
    assert!(workspace.set_pane_running(b, false, false));
    assert!(marks(&workspace).running);
    assert!(!marks(&workspace).alternate);
    // Back to the first, its screen again; its build ends, the tab runs
    // nothing.
    assert!(workspace.focus_pane(a));
    assert!(marks(&workspace).alternate);
    assert!(workspace.set_pane_running(a, false, false));
    assert!(!marks(&workspace).running);
    // A pane of a program that goes takes it with it.
    assert!(workspace.set_pane_running(b, true, false));
    assert!(marks(&workspace).running);
    assert!(workspace.close_pane(b));
    assert!(!marks(&workspace).running);
    assert!(!workspace.set_pane_running(b, true, false));
}

#[test]
fn a_tab_is_marked_of_what_runs_its_protected_input_and_its_agent_each_told_once() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("read line"));
    let tab = workspace.window(window).unwrap().active_tab();
    workspace.take_events();
    let told = |workspace: &mut Workspace| {
        changes(workspace)
            .iter()
            .filter(|change| **change == Change::TabChanged { tab: tab.into() })
            .count()
    };
    assert!(workspace.set_tab_running(tab, true, false));
    assert!(workspace.set_tab_running(tab, true, false));
    assert_eq!(told(&mut workspace), 1);
    // A full-screen program's, one change more.
    assert!(workspace.set_tab_running(tab, true, true));
    assert_eq!(told(&mut workspace), 1);
    assert!(workspace.set_tab_secure(tab, true));
    assert!(workspace.set_tab_agent(tab, Some(sdk::AgentState::Waiting)));
    assert_eq!(told(&mut workspace), 2);
    let marks = workspace.tab(tab).unwrap().marks();
    assert!(marks.running && marks.alternate && marks.secure);
    assert_eq!(marks.agent, Some(sdk::AgentState::Waiting));
    assert!(!workspace.set_tab_secure(TabId::of(u64::MAX), true));
    assert!(is_shell("-zsh") && is_shell("tmux") && !is_shell("vim"));
}

#[test]
fn a_pane_s_header_is_told_as_its_title_or_its_place_changes_and_not_of_the_same_title() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        r#"printf '\033]0;same\007'; read line; printf '\033]0;same\007\a'; read line; printf '\033]0;\007'; read line; cd /tmp; exec sleep 30"#,
    ));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    let told = Change::PaneChanged {
        pane: id.into(),
        tab: tab.into(),
    };
    let header = |workspace: &Workspace| workspace.pane(id).unwrap().header_title(true);
    // Its program's title.
    let start = Instant::now();
    while !changes(&mut workspace).contains(&told) {
        assert!(start.elapsed() < Duration::from_secs(10), "no title");
        workspace.collect(&workspace.pane_ids(), Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(header(&workspace).as_deref(), Some("same"));
    // The same again, with a bell, tells nothing.
    workspace.pane(id).unwrap().text("\n");
    let events = collect_until(&mut workspace, |events| events.contains(&Event::Bell(id)));
    assert!(
        !events.contains(&Event::Changed(told.clone())),
        "{events:?}"
    );
    // No title: its folder and its program, which follow as the app looks.
    workspace.pane(id).unwrap().text("\n");
    let start = Instant::now();
    let mut seen = Vec::new();
    while header(&workspace).is_none_or(|header| !header.contains("sleep")) {
        assert!(start.elapsed() < Duration::from_secs(10), "{seen:?}");
        workspace.collect(&workspace.pane_ids(), Instant::now());
        workspace.look_at_headers(&[id]);
        seen.extend(changes(&mut workspace));
        if seen.iter().filter(|change| **change == told).count() == 1 {
            // Past its title's end, to the folder of `cd`.
            workspace.pane(id).unwrap().text("\n");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    workspace.look_at_headers(&[id]);
    seen.extend(changes(&mut workspace));
    assert_eq!(header(&workspace).as_deref(), Some("tmp — sleep"));
    assert!(
        seen.iter().filter(|change| **change == told).count() >= 2,
        "{seen:?}"
    );
    // Looked at again, the same, it tells nothing.
    workspace.look_at_headers(&[id]);
    assert!(!changes(&mut workspace).contains(&told));
}

#[test]
fn a_pane_s_header_shows_the_title_that_the_app_gave_it_whatever_its_program_s_and_its_places() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        r#"cd /tmp; read line; printf '\033]2;Theirs\007'; exec sleep 30"#,
    ));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    let told = Change::PaneChanged {
        pane: id.into(),
        tab: tab.into(),
    };
    let header = |workspace: &Workspace, places| workspace.pane(id).unwrap().header_title(places);
    // The app's own title, in place of its folder and its program, told
    // as the workspace looks, with its places and without.
    workspace.look_at_headers(&[id]);
    changes(&mut workspace);
    workspace.pane_mut(id).unwrap().set_own_title("Ours");
    workspace.look_at_headers(&[id]);
    assert!(changes(&mut workspace).contains(&told));
    assert_eq!(workspace.pane(id).unwrap().kept_header(), Some("Ours"));
    assert_eq!(header(&workspace, true).as_deref(), Some("Ours"));
    assert_eq!(header(&workspace, false).as_deref(), Some("Ours"));
    // Its program gives it a title, which its label tells: its header
    // keeps the app's.
    workspace.pane(id).unwrap().text("\n");
    let start = Instant::now();
    while workspace.pane(id).unwrap().label().title.as_deref() != Some("Theirs") {
        assert!(start.elapsed() < Duration::from_secs(10), "no title");
        workspace.collect(&workspace.pane_ids(), Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    workspace.look_at_headers(&[id]);
    assert_eq!(workspace.pane(id).unwrap().kept_header(), Some("Ours"));
    assert_eq!(header(&workspace, true).as_deref(), Some("Ours"));
    assert_eq!(header(&workspace, false).as_deref(), Some("Ours"));
}

#[test]
fn a_pane_s_label_holds_its_program_its_title_and_its_folder_and_tells_their_changes() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(concat!(
        r#"printf '\033]2;Build\007\033]7;file://localhost/tmp/one\007'; read line; "#,
        r#"printf '\033]7;file://far.example/srv\007'; cd /; read line; "#,
        r#"printf '\033]2;\007'; exec sleep 30"#,
    )));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    let told = Change::PaneChanged {
        pane: id.into(),
        tab: tab.into(),
    };
    let label = |workspace: &Workspace| workspace.pane(id).unwrap().label();
    // Its program's title, and the folder that its shell told, of this
    // machine, as the path that it named.
    let start = Instant::now();
    loop {
        let now = label(&workspace);
        if now.title.as_deref() == Some("Build") && now.folder.as_deref() == Some("/tmp/one") {
            break;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{now:?}");
        workspace.collect(&workspace.pane_ids(), Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    workspace.look_at_headers(&[id]);
    changes(&mut workspace);
    // A folder of another host's while the shell is in front: the one that
    // the system tells, of no host, told as it changes though its header's
    // title, its program's, stays.
    let until = |workspace: &mut Workspace,
                 folder: &str,
                 program: fn(&str) -> bool,
                 title: Option<&str>| {
        let start = Instant::now();
        let mut seen = Vec::new();
        loop {
            let now = workspace.pane(id).unwrap().label();
            if now.folder.as_deref() == Some(folder)
                && now.program.as_deref().is_some_and(program)
                && now.title.as_deref() == title
            {
                break;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "{now:?}");
            workspace.collect(&workspace.pane_ids(), Instant::now());
            workspace.look_at_headers(&[id]);
            seen.extend(changes(workspace));
            std::thread::sleep(Duration::from_millis(10));
        }
        workspace.look_at_headers(&[id]);
        seen.extend(changes(workspace));
        seen
    };
    workspace.pane(id).unwrap().text("\n");
    let seen = until(&mut workspace, "/", is_shell, Some("Build"));
    assert_eq!(label(&workspace).host, None);
    assert_eq!(
        workspace.pane(id).unwrap().header_title(true).as_deref(),
        Some("Build")
    );
    assert!(seen.contains(&told), "{seen:?}");
    let here = lokyr_pty::host_name();
    assert_eq!(workspace.pane(id).unwrap().told_host(&here, "bash"), None);
    // While a program other than a shell runs, as `ssh`, the place on that
    // host, its whole path, which its header names of no title.
    workspace.pane(id).unwrap().text("\n");
    let seen = until(&mut workspace, "/srv", |program| program == "sleep", None);
    assert_eq!(label(&workspace).host.as_deref(), Some("far.example"));
    assert_eq!(
        workspace.pane(id).unwrap().header_title(true).as_deref(),
        Some("far.example: srv")
    );
    assert!(seen.contains(&told), "{seen:?}");
    let remote = workspace.pane(id).unwrap().told_host(&here, "sleep");
    assert_eq!(
        remote
            .as_ref()
            .map(|remote| (remote.host.as_str(), remote.path.as_str())),
        Some(("far.example", "/srv"))
    );
    // Of this machine by its name, or of no program that the system names,
    // none.
    for (here, program) in [("far.example", "sleep"), (here.as_str(), "")] {
        assert_eq!(workspace.pane(id).unwrap().told_host(here, program), None);
    }
    // Looked at again, the same, it tells nothing.
    workspace.look_at_headers(&[id]);
    assert!(!changes(&mut workspace).contains(&told));
}

#[test]
fn a_folder_told_of_a_name_that_this_mac_had_as_the_pane_started_is_this_mac_s() {
    // The shell tells the name of its own start, which the system gave the
    // Mac then, the network changing it since, from `x.fritz.box` to
    // `x.local`: its folder and a command of its own; then a remote
    // shell's folder, as over `ssh`.
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(concat!(
        r"cd /tmp; printf '\033]7;file://x.fritz.box/tmp\007\033]133;A\007$ \033]133;B\007",
        r"\033]133;C\007\r\n\033]133;D;0\007'; read line; ",
        r"printf '\033]7;file://x.fritz.box/tmp\007'; read line; ",
        r"printf '\033]7;file://far.example/srv\007'; read line",
    )));
    let id = workspace.active_pane(window).unwrap();
    let here = "x.local";
    let place = |workspace: &Workspace| {
        workspace
            .pane(id)
            .unwrap()
            .told_host(here, "sleep")
            .map(|place| (place.host, place.path))
    };
    let commands = |workspace: &Workspace| {
        workspace
            .pane(id)
            .unwrap()
            .commands_meeting(i64::MIN, i64::MAX)
            .into_iter()
            .map(|command| (command.remote, command.host))
            .collect::<Vec<_>>()
    };
    collect_while_not(&mut workspace, |workspace| {
        place(workspace).is_some() && commands(workspace).len() == 1
    });
    // Of a name that the pane never kept, another machine's.
    let fritz = || Some("x.fritz.box".to_owned());
    assert_eq!(
        place(&workspace),
        Some((fritz().unwrap(), "/tmp".to_owned()))
    );
    assert_eq!(commands(&workspace), [(true, fritz())]);
    assert!(workspace.recent_folders().is_empty());
    // Of the name that the system gave the Mac as the pane started, this
    // Mac's while a program runs, and its command's too.
    workspace.pane_mut(id).unwrap().saw_host("x.fritz.box");
    assert_eq!(place(&workspace), None);
    assert_eq!(
        workspace.pane(id).unwrap().told_directory(here),
        Some(std::path::PathBuf::from("/tmp"))
    );
    assert_eq!(commands(&workspace), [(false, None)]);
    // Told again, a recent folder of this Mac's.
    workspace.pane(id).unwrap().text("\n");
    collect_while_not(&mut workspace, |workspace| {
        !workspace.recent_folders().is_empty()
    });
    let real = |folder: &str| std::fs::canonicalize(folder).unwrap();
    assert_eq!(workspace.recent_folders().len(), 1);
    assert_eq!(real(&workspace.recent_folders()[0]), real("/tmp"));
    // A remote shell's folder, another machine's still.
    workspace.pane(id).unwrap().text("\n");
    collect_while_not(&mut workspace, |workspace| {
        place(workspace).is_some_and(|(host, _)| host == "far.example")
    });
    assert_eq!(
        place(&workspace),
        Some(("far.example".to_owned(), "/srv".to_owned()))
    );
}

#[test]
fn a_restored_command_of_this_mac_s_old_name_stays_this_mac_s() {
    // A command of this Mac's marks, its folder told of a name that the
    // Mac had as the pane started, and one of another machine's.
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(concat!(
        r"printf '\033]7;file://old-name.local/tmp\007\033]133;A\007$ \033]133;B\007",
        r"\033]133;C\007\r\n\033]133;D;0\007\033]133;A\007$ \033]133;B\007",
        r"\033]7;file://far.example/srv\007\033]133;C\007\r\n\033]133;D;0\007'; read line",
    )));
    let id = workspace.active_pane(window).unwrap();
    let commands = |workspace: &Workspace, id| {
        workspace
            .pane(id)
            .unwrap()
            .commands_meeting(i64::MIN, i64::MAX)
            .into_iter()
            .map(|command| (command.remote, command.host))
            .collect::<Vec<_>>()
    };
    workspace.pane_mut(id).unwrap().saw_host("old-name.local");
    collect_while_not(&mut workspace, |workspace| {
        commands(workspace, id).len() == 2
    });
    let far = || Some("far.example".to_owned());
    assert_eq!(commands(&workspace, id), [(false, None), (true, far())]);
    // Kept at the quit, then read back into a pane that never had the old
    // name, as after a rename between two runs: this Mac's command takes
    // no host, and Run Command Again stays offered; the other machine's
    // keeps its own.
    let archive = workspace.pane(id).unwrap().archive(usize::MAX).unwrap();
    let text = String::from_utf8_lossy(&archive);
    assert!(text.contains("\x1b]7;file:///tmp\x1b\\"), "{text:?}");
    assert!(!text.contains("old-name"), "{text:?}");
    let window = workspace.open_window(pane("read line"));
    let restored = workspace.active_pane(window).unwrap();
    {
        let pane = workspace.pane(restored).unwrap();
        let mut terminal = pane.terminal().unwrap();
        terminal.set_reading_archive(true);
        lokyr_vt_core::parser::Parser::new().advance(&mut *terminal, &archive);
        terminal.end_reading_archive();
    }
    assert!(
        !workspace
            .pane(restored)
            .unwrap()
            .is_here("old-name.local", "")
    );
    assert_eq!(
        commands(&workspace, restored),
        [(false, None), (true, far())]
    );
}

#[test]
fn a_pane_keeps_this_mac_s_names_from_its_start_on() {
    // The system's name as the pane starts, which its shell tells.
    let here = lokyr_pty::host_name();
    if here.is_empty() {
        return;
    }
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(&format!(
        r"printf '\033]7;file://{here}/tmp\007'; read line"
    )));
    let id = workspace.active_pane(window).unwrap();
    // Kept as the pane started, before its shell tells anything.
    assert!(
        workspace
            .pane(id)
            .unwrap()
            .is_here(&here, "renamed.example")
    );
    let place =
        |workspace: &Workspace, now: &str| workspace.pane(id).unwrap().told_host(now, "sleep");
    collect_while_not(&mut workspace, |workspace| {
        place(workspace, "renamed.example").is_none()
            && workspace.pane(id).unwrap().told_directory(&here).is_some()
    });
    // Of a name never this Mac's, another machine's.
    assert!(place(&workspace, "renamed.example").is_none());
    let pane = workspace.pane_mut(id).unwrap();
    assert!(!pane.is_here("renamed.example", ""));
    assert!(pane.is_here(&here, "renamed.example"));
    // The names kept, of a case, at most `MOST_HOSTS`, the first staying.
    let names: Vec<String> = (0..MOST_HOSTS + 4).map(|n| format!("n{n}")).collect();
    for name in &names {
        pane.saw_host(name);
        pane.saw_host(&name.to_uppercase());
    }
    assert!(pane.is_here(&here, ""));
    let kept = MOST_HOSTS + 4 - (MOST_HOSTS - 1);
    for (n, name) in names.iter().enumerate() {
        assert_eq!(pane.is_here(name, ""), n >= kept, "{name}");
    }
}

#[test]
fn a_place_on_another_machine_is_titled_of_its_host_and_its_folder_s_last_part() {
    let place = |host: &str, path: &str| RemotePlace {
        host: host.to_owned(),
        path: path.to_owned(),
    };
    assert_eq!(place("box", "/home/me/src").title(), "box: src");
    assert_eq!(place("box", "/home/me/src/").title(), "box: src");
    assert_eq!(place("box.lan", "/").title(), "box.lan: /");
}

#[test]
fn a_program_s_progress_goes_as_it_leaves_the_foreground_however_it_ended() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        "printf '\\033]9;4;1;40\\a'; read line; printf '\\033]9;4;1;60\\a'; read line",
    ));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    // A program other than a shell tells a progress, then leaves of none
    // told, as a build's Ctrl-C: its tab's progress goes at once.
    workspace.set_pane_running(id, true, false);
    collect_marks(&mut workspace, tab, |marks| {
        marks.progress == Some(terminal::Progress::Set(40))
    });
    workspace.set_pane_running(id, false, false);
    assert_eq!(workspace.tab(tab).unwrap().marks().progress, None);
    // Its last progress in the output that the app takes after it left,
    // with the shell's prompt: none either.
    workspace.set_pane_running(id, true, false);
    workspace.pane(id).unwrap().text("\n");
    std::thread::sleep(Duration::from_millis(300));
    workspace.set_pane_running(id, false, false);
    let ids = workspace.pane_ids();
    workspace.collect(&ids, Instant::now());
    assert_eq!(workspace.pane(id).unwrap().progress(), None);
    assert_eq!(workspace.tab(tab).unwrap().marks().progress, None);
}

#[test]
fn a_command_s_progress_goes_at_its_end_mark_and_one_told_after_stays() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(concat!(
        "printf '\\033]133;A\\a$ \\033]133;B\\a\\033]133;C\\a\\033]9;4;3\\a'; read line; ",
        "printf '\\033]133;D;130\\a\\033]133;A\\a$ \\033]133;B\\a'; read line; ",
        "printf '\\033]133;C\\a\\033]133;D;0\\a\\033]9;4;1;20\\a'; read line",
    )));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    collect_marks(&mut workspace, tab, |marks| {
        marks.progress == Some(terminal::Progress::Indeterminate)
    });
    // The command ends of no end of its progress told: none at its mark.
    workspace.pane(id).unwrap().text("\n");
    collect_marks(&mut workspace, tab, |marks| marks.progress.is_none());
    // A progress told after a command's end mark, as the shell's own,
    // stays.
    workspace.pane(id).unwrap().text("\n");
    collect_marks(&mut workspace, tab, |marks| {
        marks.progress == Some(terminal::Progress::Set(20))
    });
}

#[test]
fn a_tab_s_progress_goes_with_the_pane_that_told_it_and_comes_with_a_pane_moved_in() {
    let mut workspace = Workspace::new();
    let quiet = pane("read line");
    let quiet_id = quiet.id();
    let window = workspace.open_window(quiet);
    let tab = workspace.window(window).unwrap().active_tab();
    let telling = || pane("printf '\\033]9;4;1;40\\a'; read line");
    let told = Some(terminal::Progress::Set(40));
    let first = workspace
        .split(quiet_id, Direction::Horizontal, telling(), Side::Second)
        .unwrap();
    collect_marks(&mut workspace, tab, |marks| marks.progress == told);
    // Closed, its tab's outline goes.
    workspace.take_events();
    assert!(workspace.close_pane(first));
    assert_eq!(workspace.tab(tab).unwrap().marks().progress, None);
    assert!(changes(&mut workspace).contains(&Change::TabChanged { tab: tab.into() }));
    // Out to a tab of its own, its progress goes with it.
    let second = workspace
        .split(quiet_id, Direction::Horizontal, telling(), Side::Second)
        .unwrap();
    collect_marks(&mut workspace, tab, |marks| marks.progress == told);
    let moved = workspace
        .pane_to_new_tab(second, window, 1)
        .expect("a tab of its own");
    assert_eq!(workspace.tab(tab).unwrap().marks().progress, None);
    assert_eq!(workspace.tab(moved).unwrap().marks().progress, told);
}

#[test]
fn a_tab_is_marked_while_its_program_prints_of_its_own_and_not_of_its_input_s_echo() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        r#"read line; printf 'got %s\a' "$line"; sleep 0.8; echo late; read line"#,
    ));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    // As the app finds a program other than a shell.
    assert!(workspace.set_tab_running(tab, true, false));
    // The echo of a line typed, and the program's answer to it, are not
    // its own.
    workspace.pane(id).unwrap().text("x\n");
    collect_until(&mut workspace, |events| events.contains(&Event::Bell(id)));
    assert!(!workspace.tab(tab).unwrap().marks().printing);
    assert!(!workspace.pane(id).unwrap().printing());
    // What it prints a while after, as nothing asked for it, is, which
    // marks the tab for a while.
    let events = collect_marks(&mut workspace, tab, |marks| marks.printing);
    assert!(
        events
            .iter()
            .any(|event| *event == Event::Changed(Change::TabChanged { tab: tab.into() })),
        "{events:?}"
    );
    let now = Instant::now();
    let due = workspace.collect(&[], now).expect("when it may be quiet");
    assert!(due > now && due <= now + PRINTING, "{due:?}");
    assert!(workspace.tab(tab).unwrap().marks().printing);
    // A shell's output marks nothing, as its prompt.
    assert!(workspace.set_tab_running(tab, false, false));
    assert!(!workspace.tab(tab).unwrap().marks().printing);
    assert!(workspace.set_tab_running(tab, true, false));
    assert!(workspace.tab(tab).unwrap().marks().printing);
    // Quiet once its time is up, as told.
    workspace.take_events();
    let later = Instant::now() + PRINTING;
    assert_eq!(workspace.collect(&[], later), None);
    assert!(!workspace.tab(tab).unwrap().marks().printing);
    assert_eq!(
        changes(&mut workspace),
        [Change::TabChanged { tab: tab.into() }]
    );
}

#[test]
fn an_agent_works_is_done_and_waits_as_its_program_and_the_user_tell() {
    use sdk::AgentState::{Done, Waiting, Working};
    let mut workspace = Workspace::new();
    // An agent's start, a request's work a while after its echo, then a
    // notification that asks for the user, and the title's spinner.
    let window = workspace.open_window(pane(concat!(
        "read line; sleep 0.8; echo working; read line; ",
        r"printf '\033]9;Claude needs your permission\007'; read line; ",
        r"sleep 0.8; printf '\033]2;⠋ Fixing\007'; sleep 0.3; ",
        r"printf '\033]2;⠙ Fixing\007'; read line",
    )));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    // As the app finds `claude` in its foreground: of no state yet.
    assert!(workspace.set_pane_agent(id, Some("claude")));
    assert_eq!(
        workspace.pane(id).unwrap().agent().unwrap().name(),
        "claude"
    );
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, None);
    // Asked, it works.
    workspace.typed(id);
    workspace.pane(id).unwrap().text("fix it\n");
    let events = collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Agent { pane, name, before: None, now: Some(Working), told: false } if *pane == id && name == "claude"
        )),
        "{events:?}"
    );
    // Done once quiet for a while.
    std::thread::sleep(Duration::from_millis(300));
    let later = Instant::now() + AgentSettings::default().done_after;
    workspace.collect(&[], later);
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Done));
    assert_eq!(workspace.agents_waiting(), 0);
    // Seen as the user types, then a notification asks for the user.
    workspace.typed(id);
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, None);
    workspace.pane(id).unwrap().text("go on\n");
    let events = collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Waiting));
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Agent {
                now: Some(Waiting),
                told: true,
                ..
            }
        )),
        "{events:?}"
    );
    assert_eq!(workspace.agents_waiting(), 1);
    // Its tab tells its message.
    assert_eq!(
        workspace.tab(tab).unwrap().marks().agent_message.as_deref(),
        Some("Claude needs your permission")
    );
    // Waiting holds, past any time, until the user answers.
    workspace.collect(&[], Instant::now() + Duration::from_secs(60));
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Waiting));
    workspace.typed(id);
    let marks = workspace.tab(tab).unwrap().marks();
    assert_eq!((marks.agent, marks.agent_message), (None, None));
    // Its title's spinner tells its work too.
    workspace.pane(id).unwrap().text("yes\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    // Gone from the foreground: no agent.
    workspace.take_events();
    assert!(workspace.set_pane_agent(id, None));
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, None);
    assert!(workspace.take_events().iter().any(|event| matches!(
        event,
        Event::Agent {
            before: Some(Working),
            now: None,
            ..
        }
    )));
}

#[test]
fn a_pane_keeps_the_ssh_session_of_its_foreground_until_it_leaves() {
    use crate::ssh::Seen;
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("read line"));
    let id = workspace.active_pane(window).unwrap();
    let seen = |line: &str| Seen {
        program: "/usr/bin/ssh".into(),
        args: line.split(' ').map(str::to_owned).collect(),
        directory: Some("/tmp".into()),
    };
    let kept = |workspace: &Workspace| workspace.pane(id).unwrap().ssh().cloned();
    assert_eq!(kept(&workspace), None);
    // The session that the app finds, told once.
    assert!(workspace.set_pane_ssh(id, Some(seen("-p 2222 me@build"))));
    assert!(!workspace.set_pane_ssh(id, Some(seen("-p 2222 me@build"))));
    assert_eq!(kept(&workspace), Some(seen("-p 2222 me@build")));
    // Another session takes its place.
    assert!(workspace.set_pane_ssh(id, Some(seen("me@other"))));
    assert_eq!(kept(&workspace), Some(seen("me@other")));
    // Gone from the foreground: none.
    assert!(workspace.set_pane_ssh(id, None));
    assert!(!workspace.set_pane_ssh(id, None));
    assert_eq!(kept(&workspace), None);
    // A pane that closed keeps nothing.
    assert!(workspace.close_window(window));
    assert!(!workspace.set_pane_ssh(id, Some(seen("me@build"))));
    // Nor does one that keeps the screen of a program that ended, as an
    // ssh that was the pane's own program and failed: its foreground holds
    // nothing.
    let texts = Texts::new("en", &crate::l10n::KERNEL);
    let mut ended = pane("exit 3");
    ended.ssh = Some(seen("me@build"));
    assert_eq!(ended.ssh(), Some(&seen("me@build")));
    let start = Instant::now();
    while ended
        .exited(crate::config::CloseOnExit::Clean, Instant::now(), &texts)
        .is_none()
    {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the program ends"
        );
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(ended.is_kept());
    assert_eq!(ended.ssh(), None);
}

#[test]
fn a_command_whose_prompt_came_of_a_program_other_than_the_pane_s_own_shell_is_remote() {
    // bash, of job control, marks `ls` and the prompt of `ssh`, here, in
    // `/tmp`; then `ssh`'s remote shell, a job of its own group, marks its
    // prompts, the first of no folder of its own, the second's of OSC 7
    // of no machine; then bash again, once the job ended.
    let script = concat!(
        r"set -m; printf '\e]7;file:///tmp\a\e]133;A\a$ \e]133;B\a\e]133;C\a\r\nout\r\n",
        r"\e]133;D;0\a\e]133;A\a$ \e]133;B\a'; read line; printf '\e]133;C\a\r\n'; ",
        r#"/bin/sh -c "printf '\033]133;A\007far$ \033]133;B\007\033]133;C\007\r\n"#,
        r"\033]133;D;0\007\033]133;A\007far$ \033]133;B\007\033]7;file:///srv\007",
        r"\033]133;C\007\r\n\033]133;D;0\007\033]133;A\007far$ \033]133;B\007'; ",
        r#"read line"; printf '\e]133;D;0\a\e]133;A\a$ \e]133;B\a'; read line"#,
    );
    let program = Program::command("/bin/bash", ["-c", script]);
    let pane = Pane::spawn(
        &program,
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &Texts::new("en", &crate::l10n::KERNEL),
        || {},
    );
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane);
    let id = workspace.active_pane(window).unwrap();
    let commands = |workspace: &Workspace| {
        workspace
            .pane(id)
            .unwrap()
            .commands_meeting(i64::MIN, i64::MAX)
            .into_iter()
            .map(|command| (command.id, command.remote, command.folder, command.host))
            .collect::<Vec<_>>()
    };
    let until = |workspace: &mut Workspace, count: usize| {
        collect_while_not(workspace, |workspace| commands(workspace).len() == count);
    };
    let tmp = || Some("/tmp".to_owned());
    // bash's own: this machine's.
    until(&mut workspace, 2);
    assert_eq!(
        commands(&workspace),
        [(1, false, tmp(), None), (2, false, None, None)]
    );
    // The remote shell's: another machine's, of this machine's folder told
    // before them, or of OSC 7 of no machine.
    workspace.pane(id).unwrap().text("\n");
    until(&mut workspace, 5);
    assert_eq!(
        commands(&workspace),
        [
            (1, false, tmp(), None),
            (2, false, tmp(), None),
            (3, true, tmp(), None),
            (4, true, Some("/srv".to_owned()), None),
            (5, true, None, None),
        ]
    );
    // bash's own again, its prompt of no output's in place of the last.
    workspace.pane(id).unwrap().text("\n");
    collect_while_not(&mut workspace, |workspace| {
        commands(workspace)
            .last()
            .is_some_and(|command| command.0 == 6)
    });
    assert_eq!(commands(&workspace)[4], (6, false, None, None));
}

#[test]
fn a_pane_s_remote_host_is_its_ssh_s_destination_and_the_name_its_shell_told_until_each_leaves() {
    use crate::ssh::{Destination, Seen};
    let mut workspace = Workspace::new();
    // A shell, then a program other than a shell that tells a folder of
    // another machine, as a shell over ssh does, then a shell again.
    let window = workspace.open_window(pane(concat!(
        "read line; exec perl -e '$| = 1; ",
        r#"print "\e]7;file://far.example/srv\a"; <STDIN>; "#,
        r#"exec "/bin/sh", "-c", "read line"'"#,
    )));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    let told = Change::PaneChanged {
        pane: id.into(),
        tab: tab.into(),
    };
    let seen = |line: &str| Seen {
        program: "/usr/bin/ssh".into(),
        args: line.split(' ').map(str::to_owned).collect(),
        directory: Some("/tmp".into()),
    };
    let build = || Destination {
        user: Some("me".to_owned()),
        host: "build".to_owned(),
    };
    let remote = |workspace: &Workspace| workspace.pane(id).unwrap().remote();
    let names = |workspace: &Workspace| {
        remote(workspace).map(|remote| remote.names().map(str::to_owned).collect::<Vec<_>>())
    };
    // Until `done` holds of the pane, its output read, its label looked at
    // again; the changes that the looks told.
    let until = |workspace: &mut Workspace, done: &dyn Fn(&Workspace) -> bool| {
        let start = Instant::now();
        let mut changed = Vec::new();
        while !done(workspace) {
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "{:?} {:?}",
                remote(workspace),
                workspace.pane(id).unwrap().foreground_program()
            );
            workspace.collect(&workspace.pane_ids(), Instant::now());
            workspace.look_at_headers(&[id]);
            changed.extend(changes(workspace));
            std::thread::sleep(Duration::from_millis(10));
        }
        workspace.look_at_headers(&[id]);
        changed.extend(changes(workspace));
        changed
    };
    let shell = |workspace: &Workspace| {
        workspace
            .pane(id)
            .unwrap()
            .foreground_program()
            .is_some_and(|program| is_shell(&program))
    };
    // A shell here: none.
    until(&mut workspace, &shell);
    assert_eq!(remote(&workspace), None);
    assert_eq!(workspace.pane(id).unwrap().label().ssh_host, None);
    // Of an ssh in front, its destination as typed, its options' values
    // skipped, its user apart; its label's ssh host, told as it changes.
    assert!(workspace.set_pane_ssh(id, Some(seen("-p 2222 -l me build"))));
    assert_eq!(
        remote(&workspace),
        Some(RemoteHost {
            told: None,
            ssh: Some(build()),
        })
    );
    assert_eq!(names(&workspace), Some(vec!["build".to_owned()]));
    workspace.look_at_headers(&[id]);
    assert!(changes(&mut workspace).contains(&told));
    let label = workspace.pane(id).unwrap().kept_label().clone();
    assert_eq!(
        (label.ssh_host.as_deref(), label.host.as_deref()),
        (Some("build"), None)
    );
    // A shell there tells its name, of OSC 7, while a program other than
    // a shell runs here: both, the told one first.
    workspace.pane(id).unwrap().text("\n");
    let changed = until(&mut workspace, &|workspace| {
        remote(workspace).is_some_and(|remote| remote.told.is_some())
    });
    assert!(changed.contains(&told), "{changed:?}");
    assert_eq!(
        remote(&workspace),
        Some(RemoteHost {
            told: Some("far.example".to_owned()),
            ssh: Some(build()),
        })
    );
    assert_eq!(
        names(&workspace),
        Some(vec!["far.example".to_owned(), "build".to_owned()])
    );
    let label = workspace.pane(id).unwrap().kept_label().clone();
    assert_eq!(
        (label.ssh_host.as_deref(), label.host.as_deref()),
        (Some("build"), Some("far.example"))
    );
    // A shell in front again: the told name goes, ssh's stays while the
    // app finds it.
    workspace.pane(id).unwrap().text("\n");
    let changed = until(&mut workspace, &|workspace| {
        shell(workspace) && remote(workspace).is_some_and(|remote| remote.told.is_none())
    });
    assert!(changed.contains(&told), "{changed:?}");
    assert_eq!(names(&workspace), Some(vec!["build".to_owned()]));
    // The ssh gone from the foreground: none, told.
    assert!(workspace.set_pane_ssh(id, None));
    assert_eq!(remote(&workspace), None);
    workspace.look_at_headers(&[id]);
    assert!(changes(&mut workspace).contains(&told));
    assert_eq!(workspace.pane(id).unwrap().kept_label().ssh_host, None);
    // An ssh of no session's destination that the pane kept: none.
    assert!(workspace.set_pane_ssh(id, Some(seen("-p"))));
    assert_eq!(remote(&workspace), None);
}

#[test]
fn a_remote_host_s_names_are_the_told_one_then_ssh_s_where_it_is_another() {
    use crate::ssh::Destination;
    let remote = |told: Option<&str>, ssh: Option<&str>| RemoteHost {
        told: told.map(str::to_owned),
        ssh: ssh.map(|host| Destination {
            user: None,
            host: host.to_owned(),
        }),
    };
    let names = |remote: RemoteHost| remote.names().map(str::to_owned).collect::<Vec<_>>();
    assert_eq!(names(remote(Some("box"), Some("prod"))), ["box", "prod"]);
    assert_eq!(names(remote(Some("box"), None)), ["box"]);
    assert_eq!(names(remote(None, Some("prod"))), ["prod"]);
    // The same machine of any case, once.
    assert_eq!(names(remote(Some("Box.lan"), Some("box.LAN"))), ["Box.lan"]);
}

#[test]
fn a_tab_shows_its_most_urgent_agent_and_its_done_agents_are_seen_as_it_shows() {
    use sdk::AgentState::{Done, Waiting};
    let mut workspace = Workspace::new();
    let first = pane(r"read line; printf '\a'; read line");
    let first_id = first.id();
    let window = workspace.open_window(first);
    let tab = workspace.window(window).unwrap().active_tab();
    let second = workspace
        .split(
            first_id,
            Direction::Horizontal,
            pane("read line; sleep 0.8; echo done; read line"),
            Side::Second,
        )
        .unwrap();
    for (id, name) in [(first_id, "codex"), (second, "gemini")] {
        assert!(workspace.set_pane_agent(id, Some(name)));
        workspace.typed(id);
        workspace.pane(id).unwrap().text("x\n");
    }
    // One waits, of its bell, which it does not tell of its own, and one
    // is done: the tab shows the first.
    let events = collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Waiting));
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Agent { pane, now: Some(Waiting), told: false, .. } if *pane == first_id
        )),
        "{events:?}"
    );
    // The other worked, of an output that came apart from the keys' echo.
    let state = |workspace: &Workspace, id| workspace.pane(id).unwrap().agent().unwrap().state();
    let start = Instant::now();
    while state(&workspace, second).is_none() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
        workspace.collect(&workspace.pane_ids(), Instant::now());
    }
    workspace.collect(&[], Instant::now() + Duration::from_secs(4));
    assert_eq!(state(&workspace, second), Some(Done));
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Waiting));
    // Another tab, then this one again: done is seen, waiting is not.
    let other = workspace.open_tab(window, pane("sleep 10"), 1).unwrap();
    workspace.activate_tab(other);
    workspace.activate_tab(tab);
    assert_eq!(state(&workspace, second), None);
    assert_eq!(state(&workspace, first_id), Some(Waiting));
    // Out of the tab, its agent goes with its pane, told gone, as the
    // Dock's badge counts it.
    workspace.take_events();
    assert!(workspace.close_pane(first_id));
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, None);
    assert!(workspace.take_events().iter().any(|event| matches!(
        event,
        Event::Agent { pane, before: Some(Waiting), now: None, .. } if *pane == first_id
    )));
    assert_eq!(workspace.agents_waiting(), 0);
}

#[test]
fn a_hooked_agent_asks_by_its_hooks_alone_and_an_unknown_hook_shows_nothing() {
    use sdk::AgentState::{Done, Working};
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(concat!(
        r"read line; printf '\033]777;notify;lokyr-agent:working;\007'; read line; ",
        r"printf '\033]777;notify;lokyr-agent:done;\007'; read line; ",
        r"printf '\a\033]9;Claude is waiting for your input\007\033]2;asked\007'; read line; ",
        r"printf '\033]777;notify;lokyr-agent:other;x\007\033]2;told\007'; read line",
    )));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    assert!(workspace.set_pane_agent(id, Some("claude")));
    workspace.typed(id);
    workspace.pane(id).unwrap().text("go\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    workspace.pane(id).unwrap().text("x\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Done));
    // The events up to the next title's change, of the pane's next line.
    let until_titled = |workspace: &mut Workspace, line: &str| {
        workspace.take_events();
        workspace.pane(id).unwrap().text(line);
        let start = Instant::now();
        let mut events = Vec::new();
        while !events
            .iter()
            .any(|event| matches!(event, Event::TitleChanged(pane) if *pane == id))
        {
            assert!(start.elapsed() < Duration::from_secs(10), "{events:?}");
            workspace.collect(&workspace.pane_ids(), Instant::now());
            events.extend(workspace.take_events());
            std::thread::sleep(Duration::from_millis(10));
        }
        events
    };
    // Its idle prompt's bell and notification, later: done still, as its
    // hooks alone tell its asking.
    until_titled(&mut workspace, "y\n");
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Done));
    assert_eq!(workspace.agents_waiting(), 0);
    // A hook of a state that this version does not know: no notification.
    let events = until_titled(&mut workspace, "z\n");
    assert!(
        !events.iter().any(|event| matches!(
            event,
            Event::Terminal {
                event: terminal::Event::Notification { .. },
                ..
            }
        )),
        "{events:?}"
    );
}

/// Collects the sessions' events until `done` holds of the agent of
/// `pane`, for ten seconds at most, and returns them.
fn collect_agent(
    workspace: &mut Workspace,
    pane: PaneId,
    done: impl Fn(Option<&Agent>) -> bool,
) -> Vec<Event> {
    let start = Instant::now();
    let mut events = Vec::new();
    loop {
        let ids = workspace.pane_ids();
        workspace.collect(&ids, Instant::now());
        events.extend(workspace.take_events());
        let agent = workspace.pane(pane).unwrap().agent();
        if done(agent) {
            return events;
        }
        assert!(start.elapsed() < Duration::from_secs(10), "{agent:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
}

/// The reports of OSC 7501 that Claude Code 2.1.325 writes through a turn,
/// as its own code builds them once the terminal answers its query: idle
/// as it starts; its turn's prompt mark, then at work, of a task of a
/// subagent; a permission asked, its bell rung; at work again; the turn's
/// end, of its marks, done; and every record cleared as it exits.
const CLAUDE_CODE: &str = concat!(
    r"read l; printf '\033]7501;state=idle:app=claude-code\033\\'; ",
    r"read l; printf '\033]133;A;redraw=0\033\\\033]7501;state=working:app=claude-code:progress=0:msg=UmVhZGluZyBmaWxlcw==\033\\'; ",
    r"printf '\033]7501;state=working:app=claude-code:id=a1:title=RXhwbG9yZSB0aGUgcGFyc2Vy\033\\'; ",
    r"read l; printf '\033]7501;state=clear:id=a1\033\\\033]7501;state=blocked:app=claude-code:kind=permission:progress=50:msg=QWxsb3cgQmFzaDogbnBtIHRlc3Q/\033\\\a'; ",
    r"read l; printf '\033]7501;state=working:app=claude-code:progress=50\033\\'; ",
    r"read l; printf '\033]133;C\033\\\033]133;D\033\\\033]7501;state=done:app=claude-code:msg=VGVzdHMgcGFzcw==\033\\'; ",
    r"read l; printf '\033]777;notify;lokyr-agent:working;\007\033]7501;state=working:app=claude-code\033\\\033]777;notify;lokyr-agent:done;\007'; ",
    r"read l; printf '\033]7501;state=clear\033\\'; read l",
);

#[test]
fn claude_code_s_status_tells_its_agent_every_state_of_no_guess() {
    use sdk::AgentState::{Done, Waiting, Working};
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(CLAUDE_CODE));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    // As the app finds `claude` in its foreground; idle as it starts, of
    // the name that it tells.
    assert!(workspace.set_pane_agent(id, Some("claude")));
    workspace.pane(id).unwrap().text("\n");
    collect_agent(&mut workspace, id, |agent| {
        agent.is_some_and(Agent::is_told)
    });
    let agent = workspace.pane(id).unwrap().agent().unwrap();
    assert_eq!((agent.name(), agent.state()), ("claude-code", None));
    // At work: of its turn's progress and detail, rather than its
    // subagent's, the root before its tasks.
    workspace.typed(id);
    workspace.pane(id).unwrap().text("go\n");
    let events = collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Agent { pane, name, before: None, now: Some(Working), told: false }
                if *pane == id && name == "claude-code"
        )),
        "{events:?}"
    );
    let marks = workspace.tab(tab).unwrap().marks();
    assert_eq!(marks.progress, Some(terminal::Progress::Set(0)));
    assert_eq!(
        workspace.pane(id).unwrap().agent().unwrap().message(),
        Some("Reading files")
    );
    // A permission asked: waiting, of its kind and message, its bell
    // telling nothing more, its progress paused.
    workspace.pane(id).unwrap().text("x\n");
    let events = collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Waiting));
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Agent {
                now: Some(Waiting),
                told: false,
                ..
            }
        )),
        "{events:?}"
    );
    let marks = workspace.tab(tab).unwrap().marks();
    assert_eq!(
        marks.agent_message.as_deref(),
        Some("Allow Bash: npm test?")
    );
    assert_eq!(marks.progress, Some(terminal::Progress::Paused(Some(50))));
    assert_eq!(
        workspace.pane(id).unwrap().agent().unwrap().kind(),
        Some(sdk::AgentKind::Permission)
    );
    assert_eq!(workspace.agents_waiting(), 1);
    // The user's keys answer nothing that it does not tell.
    workspace.typed(id);
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Waiting));
    // At work again, past any time that a guess would end.
    workspace.pane(id).unwrap().text("y\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    workspace.collect(&[], Instant::now() + Duration::from_secs(60));
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Working));
    assert_eq!(
        workspace.tab(tab).unwrap().marks().progress,
        Some(terminal::Progress::Set(50))
    );
    // Done, of its turn's end, its progress gone.
    workspace.pane(id).unwrap().text("z\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Done));
    assert_eq!(workspace.tab(tab).unwrap().marks().progress, None);
    assert_eq!(
        workspace.pane(id).unwrap().agent().unwrap().message(),
        Some("Tests pass")
    );
    // Seen as its tab shows anew: its record goes, and it keeps telling
    // its status, of no state.
    let other = workspace.open_tab(window, pane("sleep 10"), 1).unwrap();
    workspace.activate_tab(other);
    workspace.activate_tab(tab);
    let agent = workspace.pane(id).unwrap().agent().unwrap();
    assert_eq!((agent.state(), agent.is_told()), (None, true));
    assert!(
        workspace
            .pane(id)
            .unwrap()
            .terminal()
            .unwrap()
            .statuses()
            .is_empty()
    );
    // Its hooks and its status both: the newer holds.
    workspace.pane(id).unwrap().text("h\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Done));
    // Every record cleared as it exits: its guesses back, of no state.
    workspace.typed(id);
    workspace.pane(id).unwrap().text("q\n");
    collect_agent(&mut workspace, id, |agent| {
        agent.is_some_and(|agent| !agent.is_told())
    });
    let agent = workspace.pane(id).unwrap().agent().unwrap();
    assert_eq!((agent.name(), agent.state()), ("claude", None));
}

/// The reports of OSC 7501 that Codex 0.169.0 writes, as its own code
/// builds them: at work, a permission asked, of no message, and every
/// record cleared as it exits.
const CODEX: &str = concat!(
    r"read l; printf '\033]7501;state=working:app=codex\033\\'; ",
    r"read l; printf '\033]7501;state=blocked:app=codex:kind=permission\033\\'; ",
    r"read l; printf '\033]7501;state=working:app=codex\033\\'; ",
    r"read l; printf '\033]7501;state=clear\033\\'; read l",
);

#[test]
fn a_program_that_tells_its_status_is_an_agent_whether_the_config_lists_it_or_not() {
    use sdk::AgentState::{Waiting, Working};
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(CODEX));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    workspace.pane(id).unwrap().text("\n");
    let events = collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Agent { name, now: Some(Working), .. } if name == "codex"
        )),
        "{events:?}"
    );
    // The app's look finds no agent of the config's while it holds the
    // foreground: it stays.
    assert!(workspace.set_pane_agent(id, None));
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Working));
    workspace.pane(id).unwrap().text("x\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Waiting));
    let marks = workspace.tab(tab).unwrap().marks();
    assert_eq!((marks.agent_message, marks.progress), (None, None));
    let agent = workspace.pane(id).unwrap().agent().unwrap();
    assert_eq!(agent.kind(), Some(sdk::AgentKind::Permission));
    workspace.pane(id).unwrap().text("y\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    // Its records cleared as it exits: the agent goes.
    workspace.take_events();
    workspace.pane(id).unwrap().text("z\n");
    let events = collect_agent(&mut workspace, id, |agent| agent.is_none());
    assert!(
        events.iter().any(|event| matches!(
            event,
            Event::Agent {
                before: Some(Working),
                now: None,
                ..
            }
        )),
        "{events:?}"
    );
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, None);
}

#[test]
fn no_program_is_an_agent_while_the_agents_are_off_whatever_it_tells() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(CODEX));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    workspace.pane(id).unwrap().text("\n");
    collect_agent(&mut workspace, id, |agent| agent.is_some());
    // Off, as the config lists no agent's program: the agent goes, and
    // none comes of what its program tells next.
    workspace.set_agent_settings(AgentSettings {
        on: false,
        ..AgentSettings::default()
    });
    assert!(workspace.set_pane_agent(id, None));
    assert!(workspace.pane(id).unwrap().agent().is_none());
    workspace.pane(id).unwrap().text("x\n");
    let start = Instant::now();
    while workspace.pane(id).unwrap().terminal().unwrap().statuses()[0].state
        != terminal::StatusState::Blocked
    {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    workspace.collect(&workspace.pane_ids(), Instant::now());
    assert!(workspace.pane(id).unwrap().agent().is_none());
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, None);
}

#[test]
fn a_program_s_session_status_marks_its_tab_and_goes_with_it() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(concat!(
        r"read l; printf '\033]21337;status=Working;indicator=#ff9500;detail=Running the tests\007'; ",
        r"read l; printf '\033]21337;status=Waiting\007'; read l",
    )));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    // As the app finds a program other than a shell in its foreground.
    assert!(workspace.set_pane_running(id, true, false));
    workspace.pane(id).unwrap().text("\n");
    collect_marks(&mut workspace, tab, |marks| marks.status.is_some());
    let status = workspace.tab(tab).unwrap().marks().status.unwrap();
    assert_eq!(
        (
            status.status.as_deref(),
            status.indicator,
            status.detail.as_deref()
        ),
        (
            Some("Working"),
            Some(Rgb::new(0xff, 0x95, 0x00)),
            Some("Running the tests")
        )
    );
    // A report of one key keeps the others.
    workspace.pane(id).unwrap().text("\n");
    collect_marks(&mut workspace, tab, |marks| {
        marks
            .status
            .as_ref()
            .and_then(|status| status.status.as_deref())
            == Some("Waiting")
    });
    assert!(
        workspace
            .tab(tab)
            .unwrap()
            .marks()
            .status
            .unwrap()
            .indicator
            .is_some()
    );
    // The program left: its status goes, the terminal's too.
    workspace.take_events();
    assert!(workspace.set_pane_running(id, false, false));
    assert_eq!(workspace.tab(tab).unwrap().marks().status, None);
    assert!(changes(&mut workspace).contains(&Change::TabChanged { tab: tab.into() }));
    assert!(
        workspace
            .pane(id)
            .unwrap()
            .terminal()
            .unwrap()
            .session_status()
            .is_empty()
    );
}

#[test]
fn a_told_program_that_left_the_foreground_keeps_what_it_did_until_seen() {
    use sdk::AgentState::{Done, Working};
    let mut workspace = Workspace::new();
    // A program of a job of its own, as a shell of job control runs it,
    // which tells its work, then its end, and exits.
    let window = workspace.open_window(pane(concat!(
        "set -m; ",
        r#"sh -c 'read l; printf "\033]7501;state=working:app=make\033\\\\"; "#,
        r#"read l; printf "\033]7501;state=done:app=make\033\\\\"'; "#,
        "read l",
    )));
    let tab = workspace.window(window).unwrap().active_tab();
    let id = workspace.tab(tab).unwrap().active_pane();
    workspace.pane(id).unwrap().text("\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Working));
    let group = workspace.pane(id).unwrap().foreground_group();
    workspace.pane(id).unwrap().text("x\n");
    collect_marks(&mut workspace, tab, |marks| marks.agent == Some(Done));
    // The shell's group takes the foreground back, which the app's look
    // finds: done stays.
    let start = Instant::now();
    while workspace.pane(id).unwrap().foreground_group() == group {
        assert!(start.elapsed() < Duration::from_secs(10), "{group:?}");
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(workspace.set_pane_agent(id, None));
    assert_eq!(workspace.tab(tab).unwrap().marks().agent, Some(Done));
    // Seen as its tab shows anew: the agent goes.
    let other = workspace.open_tab(window, pane("sleep 10"), 1).unwrap();
    workspace.activate_tab(other);
    workspace.take_events();
    workspace.activate_tab(tab);
    assert!(workspace.pane(id).unwrap().agent().is_none());
    assert!(workspace.take_events().iter().any(|event| matches!(
        event,
        Event::Agent {
            before: Some(Done),
            now: None,
            ..
        }
    )));
}

#[test]
fn a_tab_of_a_source_s_pane_is_marked_while_its_output_comes_of_its_own() {
    let mut workspace = Workspace::new();
    let (pane, source) = Pane::of_source(
        PaneId::new(),
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &Texts::new("en", &crate::l10n::KERNEL),
        std::io::sink(),
        |_| {},
        || {},
    );
    let source = source.expect("the source");
    let id = pane.id();
    let window = workspace.open_window(pane);
    let tab = workspace.window(window).unwrap().active_tab();
    // No program that the app could find runs here.
    assert!(workspace.pane(id).unwrap().runs_elsewhere());
    assert!(!workspace.pane(id).unwrap().runs_program());
    assert!(!workspace.tab(tab).unwrap().marks().printing);
    // Output that nothing asked for marks it, of the output alone.
    assert!(source.push(b"tail of a log\r\n"));
    collect_marks(&mut workspace, tab, |marks| marks.printing);
    // Quiet once its time is up.
    let later = Instant::now() + PRINTING;
    assert_eq!(workspace.collect(&[], later), None);
    assert!(!workspace.tab(tab).unwrap().marks().printing);
}

#[test]
fn a_tab_is_marked_of_the_printing_of_its_active_pane_alone() {
    let mut workspace = Workspace::new();
    let quiet = pane("read line");
    let quiet_id = quiet.id();
    let window = workspace.open_window(quiet);
    let tab = workspace.window(window).unwrap().active_tab();
    assert!(workspace.set_tab_running(tab, true, false));
    let printing = workspace
        .split(
            quiet_id,
            Direction::Horizontal,
            pane("echo one; read line"),
            Side::Second,
        )
        .unwrap();
    // Its program, as the app finds it, runs too.
    assert!(workspace.set_pane_running(printing, true, false));
    let start = Instant::now();
    while !workspace.pane(printing).unwrap().printing() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "it never printed"
        );
        workspace.collect(&workspace.pane_ids(), Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    // The keyboard stays where it was, in the quiet pane.
    assert!(!workspace.tab(tab).unwrap().marks().printing);
    workspace.take_events();
    assert!(workspace.focus_pane(printing));
    assert!(workspace.tab(tab).unwrap().marks().printing);
    assert!(changes(&mut workspace).contains(&Change::TabChanged { tab: tab.into() }));
    assert!(workspace.focus_pane(quiet_id));
    assert!(!workspace.tab(tab).unwrap().marks().printing);
}

#[test]
fn two_panes_of_a_tab_swap_their_rooms_and_its_keyboard_stays_with_its_pane() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("read line"));
    let tab = workspace.window(window).unwrap().active_tab();
    let first = workspace.tab(tab).unwrap().active_pane();
    let second = workspace
        .split(
            first,
            Direction::Horizontal,
            pane("read line"),
            Side::Second,
        )
        .unwrap();
    let third = workspace
        .split(second, Direction::Vertical, pane("read line"), Side::Second)
        .unwrap();
    workspace.focus_pane(third);
    workspace.take_events();
    assert!(workspace.swap_panes(first, third));
    let shown = workspace.tab(tab).unwrap();
    assert_eq!(shown.layout().panes(), [third, second, first]);
    assert_eq!(shown.active_pane(), third);
    assert_eq!(
        changes(&mut workspace),
        [Change::LayoutChanged { tab: tab.into() }]
    );
    // A pane with itself, or of another tab, does not swap.
    assert!(!workspace.swap_panes(first, first));
    let other = workspace.open_tab(window, pane("read line"), 1).unwrap();
    let alone = workspace.tab(other).unwrap().active_pane();
    assert!(!workspace.swap_panes(first, alone));
    assert!(
        changes(&mut workspace)
            .iter()
            .all(|change| !matches!(change, Change::LayoutChanged { .. }))
    );
}

#[test]
fn a_tab_goes_into_a_pane_of_another_whole_in_the_half_at_its_edge() {
    let mut workspace = Workspace::new();
    // A first window of a tab of one pane, and of a tab of two, one over
    // the other; a second window of a tab of one pane.
    let first = workspace.open_window(pane("sleep 10"));
    let alone = workspace.window(first).unwrap().active_tab();
    let a = workspace.tab(alone).unwrap().active_pane();
    let pair = workspace.open_tab(first, pane("sleep 10"), 99).unwrap();
    let top = workspace.tab(pair).unwrap().active_pane();
    let bottom = workspace
        .split(top, Direction::Vertical, pane("sleep 10"), Side::Second)
        .unwrap();
    let second = workspace.open_window(pane("sleep 10"));
    let target = workspace.window(second).unwrap().active_tab();
    let c = workspace.tab(target).unwrap().active_pane();
    workspace.take_events();
    let layout = |workspace: &Workspace| workspace.tab(target).unwrap().layout().clone();
    // The pair on the left of the second's pane, whole, half and half: the
    // first window shows its other tab, the keyboard goes to the pair's.
    assert!(workspace.tab_into_pane(pair, c, Edge::Left));
    let pair_layout = Layout::Split {
        direction: Direction::Vertical,
        ratio: None,
        first: Box::new(Layout::Leaf(top)),
        second: Box::new(Layout::Leaf(bottom)),
    };
    assert_eq!(
        layout(&workspace),
        Layout::Split {
            direction: Direction::Horizontal,
            ratio: Some(Ratio::HALF),
            first: Box::new(pair_layout.clone()),
            second: Box::new(Layout::Leaf(c)),
        }
    );
    assert!(workspace.tab(pair).is_none());
    assert_eq!(workspace.tab_of(top), Some(target));
    assert_eq!(workspace.tab_of(bottom), Some(target));
    assert_eq!(workspace.tab(target).unwrap().active_pane(), top);
    assert_eq!(workspace.window(first).unwrap().tabs(), [alone]);
    assert_eq!(workspace.window(first).unwrap().active_tab(), alone);
    let events = workspace.take_events();
    let moved = |pane: PaneId| {
        Event::Changed(Change::PaneMoved {
            pane: pane.into(),
            from: pair.into(),
            tab: target.into(),
        })
    };
    assert!(events.contains(&moved(top)) && events.contains(&moved(bottom)));
    assert!(events.contains(&Event::Changed(Change::TabClosed {
        tab: pair.into(),
        window: first.into(),
    })));
    // The first window's last tab below the second's pane: the window
    // closes.
    assert!(workspace.tab_into_pane(alone, c, Edge::Bottom));
    assert_eq!(
        layout(&workspace),
        Layout::Split {
            direction: Direction::Horizontal,
            ratio: Some(Ratio::HALF),
            first: Box::new(pair_layout),
            second: Box::new(Layout::Split {
                direction: Direction::Vertical,
                ratio: Some(Ratio::HALF),
                first: Box::new(Layout::Leaf(c)),
                second: Box::new(Layout::Leaf(a)),
            }),
        }
    );
    assert!(workspace.window(first).is_none());
    assert!(
        workspace
            .take_events()
            .contains(&Event::Changed(Change::WindowClosed {
                window: first.into()
            }))
    );
    // Not into a pane of its own, nor of a tab not there.
    assert!(!workspace.tab_into_pane(target, c, Edge::Right));
    assert!(!workspace.tab_into_pane(pair, c, Edge::Right));
    assert_eq!(workspace.panes_of(second).len(), 4);
}

#[test]
fn a_window_s_tabs_go_in_the_order_of_their_use_which_holds_while_control_is_held() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 10"));
    let first = workspace.window(window).unwrap().active_tab();
    let second = workspace.open_tab(window, pane("sleep 10"), 1).unwrap();
    let third = workspace.open_tab(window, pane("sleep 10"), 2).unwrap();
    workspace.activate_tab(second);
    workspace.activate_tab(third);
    let recent = |workspace: &Workspace| workspace.recent_tabs(window).unwrap();
    assert_eq!(recent(&workspace), [third, second, first]);
    // Held, as Control-Tab steps: the order stays, whatever shows.
    workspace.hold_tab_order(true);
    workspace.activate_tab(second);
    workspace.activate_tab(first);
    assert_eq!(recent(&workspace), [third, second, first]);
    // Let go: the tab that shows is the one used last.
    workspace.hold_tab_order(false);
    assert_eq!(recent(&workspace), [first, third, second]);
    // A closed tab leaves the order; a window not there has none.
    workspace.close_tab(third);
    assert_eq!(recent(&workspace), [first, second]);
    assert_eq!(workspace.recent_tabs(WindowId::of(999_999)), None);
}

#[test]
fn a_pinned_tab_goes_first_and_stays_before_the_tabs_moved_and_opened_later() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 10"));
    let first = workspace.window(window).unwrap().active_tab();
    let second = workspace.open_tab(window, pane("sleep 10"), 1).unwrap();
    let third = workspace.open_tab(window, pane("sleep 10"), 2).unwrap();
    let tabs = |workspace: &Workspace| workspace.window(window).unwrap().tabs().to_vec();
    // Pinned: the third first, then the second after it.
    workspace.take_events();
    assert!(workspace.set_tab_pinned(third, true));
    assert_eq!(tabs(&workspace), [third, first, second]);
    assert!(workspace.tab(third).unwrap().marks().pinned);
    assert!(changes(&mut workspace).contains(&Change::TabChanged { tab: third.into() }));
    assert!(workspace.set_tab_pinned(second, true));
    assert_eq!(tabs(&workspace), [third, second, first]);
    // A tab opened or moved before them goes after them.
    let fourth = workspace.open_tab(window, pane("sleep 10"), 0).unwrap();
    assert_eq!(tabs(&workspace), [third, second, fourth, first]);
    assert!(workspace.move_tab(first, window, 0));
    assert_eq!(tabs(&workspace), [third, second, first, fourth]);
    // A pinned tab moves among the pinned ones alone.
    assert!(workspace.move_tab(third, window, 3));
    assert_eq!(tabs(&workspace), [second, third, first, fourth]);
    // Unpinned: right after the pinned ones.
    assert!(workspace.set_tab_pinned(second, false));
    assert_eq!(tabs(&workspace), [third, second, first, fourth]);
    assert!(!workspace.tab(second).unwrap().marks().pinned);
    // Of a tab not there, nothing.
    assert!(!workspace.set_tab_pinned(TabId::of(999_999), true));
}

#[test]
fn a_kept_tab_s_agent_comes_back_before_it_is_seen_and_its_panes_are_told_back() {
    use lokyr_plugin_sdk::host::AgentState::Done;
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let first = workspace.window(window).unwrap().active_tab();
    let told = pane(r"printf '\033]7501;state=done\033\\'; sleep 30");
    let id = told.id();
    let second = workspace.open_tab(window, told, 1).unwrap();
    workspace.activate_tab(first);
    // Done behind another tab, until it shows.
    collect_marks(&mut workspace, second, |marks| marks.agent == Some(Done));
    workspace.take_events();
    let until = Instant::now() + Duration::from_secs(60);
    assert!(workspace.close_tab_kept(second, until));
    let agents = |events: &[Event]| {
        events
            .iter()
            .filter_map(|event| match event {
                Event::Agent {
                    pane, before, now, ..
                } if *pane == id => Some((*before, *now)),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(agents(&workspace.take_events()), [(Some(Done), None)]);
    // Given back: it comes back to the windows, then its tab shows, which
    // sees it, once each; its panes told back last.
    assert_eq!(workspace.reopen_tab(window), Some(second));
    let events = workspace.take_events();
    assert_eq!(agents(&events), [(None, Some(Done)), (Some(Done), None)]);
    assert!(
        matches!(events.last(), Some(Event::Reopened(panes)) if panes == &[id]),
        "{events:?}"
    );
}

#[test]
fn a_closed_tab_kept_reads_its_output_and_comes_back_at_its_place_until_its_time() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 10"));
    let first = workspace.window(window).unwrap().active_tab();
    let kept = pane("printf 'one\\n'; sleep 0.5; printf 'two\\n'; sleep 30");
    let kept_pane = kept.id();
    let second = workspace.open_tab(window, kept, 1).unwrap();
    let third = workspace.open_tab(window, pane("sleep 10"), 2).unwrap();
    workspace.activate_tab(second);
    // Closed and kept: out of its window, as its plugins hear.
    workspace.take_events();
    let until = Instant::now() + Duration::from_secs(10);
    assert!(workspace.close_tab_kept(second, until));
    assert_eq!(workspace.window(window).unwrap().tabs(), [first, third]);
    assert!(workspace.tab(second).is_none() && workspace.pane(kept_pane).is_none());
    assert!(workspace.keeps_closed_pane(kept_pane));
    assert_eq!(workspace.next_closed_due(), Some(until));
    let heard = changes(&mut workspace);
    assert!(heard.contains(&Change::TabClosed {
        tab: second.into(),
        window: window.into()
    }));
    // Its program prints meanwhile, which comes back with it, at its
    // place, shown.
    let start = Instant::now();
    let printed = |workspace: &Workspace| {
        let pane = workspace.kept_pane(kept_pane).unwrap();
        pane.terminal().unwrap().row_text(1) == "two"
    };
    while !printed(&workspace) {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    assert_eq!(workspace.reopen_tab(window), Some(second));
    assert_eq!(
        workspace.window(window).unwrap().tabs(),
        [first, second, third]
    );
    assert_eq!(workspace.window(window).unwrap().active_tab(), second);
    assert!(changes(&mut workspace).contains(&Change::TabCreated {
        tab: second.into(),
        window: window.into(),
        index: 1
    }));
    let shown = |workspace: &Workspace| {
        let terminal = workspace.pane(kept_pane).unwrap().terminal().unwrap();
        (0..3).map(|y| terminal.row_text(y)).collect::<Vec<_>>()
    };
    assert_eq!(shown(&workspace)[..2], ["one", "two"]);
    // None kept to give back now; closed again, it goes for good once its
    // time is up, or all of them as the app quits.
    assert_eq!(workspace.reopen_tab(window), None);
    // Soon, of a margin that a loaded machine keeps before the next look.
    let soon = Instant::now() + Duration::from_secs(2);
    workspace.close_tab_kept(second, soon);
    workspace.close_tab_kept(third, soon + Duration::from_secs(60));
    assert!(workspace.drop_closed_tabs(Instant::now(), false).is_empty());
    assert_eq!(workspace.drop_closed_tabs(soon, false), [kept_pane]);
    assert!(!workspace.keeps_closed_pane(kept_pane));
    assert_eq!(workspace.drop_closed_tabs(soon, true).len(), 1);
    assert!(!workspace.keeps_closed_tabs());
    // A window's last tab closes the window, kept or not.
    assert!(workspace.close_tab_kept(first, soon));
    assert!(workspace.window(window).is_none());
    assert!(!workspace.keeps_closed_tabs());
}

#[test]
fn past_the_most_closed_tabs_kept_the_oldest_is_due_at_once() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let closing: Vec<(TabId, PaneId)> = (0..=sdk::MOST_CLOSED_TABS)
        .map(|index| {
            let kept = pane("sleep 30");
            let id = kept.id();
            (workspace.open_tab(window, kept, index + 1).unwrap(), id)
        })
        .collect();
    let until = Instant::now() + Duration::from_secs(60);
    for &(tab, _) in &closing[..sdk::MOST_CLOSED_TABS] {
        assert!(workspace.close_tab_kept(tab, until));
    }
    // As many as it keeps: none due.
    assert!(workspace.next_closed_due().is_some_and(|due| due == until));
    // One more: the oldest is due now, the others kept for their time.
    let (last, _) = closing[sdk::MOST_CLOSED_TABS];
    assert!(workspace.close_tab_kept(last, until));
    assert!(
        workspace
            .next_closed_due()
            .is_some_and(|due| due <= Instant::now())
    );
    assert_eq!(
        workspace.drop_closed_tabs(Instant::now(), false),
        [closing[0].1]
    );
    assert!(!workspace.keeps_closed_pane(closing[0].1));
    assert!(workspace.keeps_closed_pane(closing[1].1));
    assert_eq!(workspace.next_closed_due(), Some(until));
}

#[test]
fn a_pinned_tab_behind_the_settings_tab_unpins_of_no_underflow() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let first = workspace.window(window).unwrap().active_tab();
    let other = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    assert!(workspace.set_tab_pinned(first, true));
    assert!(workspace.set_tab_pinned(other, true));
    workspace.activate_tab(first);
    // The settings tab after the first, the other pinned one behind it,
    // which the first's close leaves first of no pinned tab before it.
    let settings = workspace.open_settings(window, "Settings").unwrap();
    assert!(workspace.close_tab(first));
    assert_eq!(workspace.window(window).unwrap().tabs(), [settings, other]);
    assert!(workspace.set_tab_pinned(other, false));
    assert!(!workspace.tab(other).unwrap().marks().pinned);
    assert_eq!(workspace.window(window).unwrap().tabs(), [other, settings]);
}

/// The groups that `workspace`'s events since the last take told of.
fn told_groups(workspace: &mut Workspace) -> Vec<sdk::GroupId> {
    workspace
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Changed(Change::GroupChanged { group, .. }) => Some(group),
            _ => None,
        })
        .collect()
}

#[test]
fn a_group_is_made_changed_folded_and_taken_apart_its_tabs_together() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let a = workspace.window(window).unwrap().active_tab();
    let b = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    let c = workspace.open_tab(window, pane("sleep 30"), 2).unwrap();
    let d = workspace.open_tab(window, pane("sleep 30"), 3).unwrap();
    let tabs = |workspace: &Workspace| workspace.window(window).unwrap().tabs().to_vec();
    workspace.take_events();
    // Of two tabs apart: next to one another at the first's place.
    let group = workspace.new_group(&[c, a], "", None).unwrap();
    assert_eq!(tabs(&workspace), [a, c, b, d]);
    assert_eq!(workspace.group_tabs(group), [a, c]);
    assert_eq!(workspace.tab(c).unwrap().group(), Some(group));
    assert_eq!(told_groups(&mut workspace), [group.into()]);
    // Named and colored.
    assert!(workspace.rename_group(group, "work"));
    let red = Rgb::new(200, 30, 40);
    assert!(workspace.set_group_color(group, Some(red)));
    let shown = workspace.groups_of(window);
    assert_eq!(shown.len(), 1);
    assert_eq!((shown[0].name(), shown[0].color()), ("work", Some(red)));
    assert_eq!(told_groups(&mut workspace).len(), 2);
    // Folded, its shown tab gives way to the tab after it; shown again, it
    // unfolds.
    assert_eq!(workspace.window(window).unwrap().active_tab(), a);
    assert!(workspace.fold_group(group, true));
    assert!(workspace.group(group).unwrap().folded());
    assert_eq!(workspace.window(window).unwrap().active_tab(), b);
    assert!(workspace.activate_tab(c));
    assert!(!workspace.group(group).unwrap().folded());
    // A tab added goes to its end; one taken out right after it.
    assert!(workspace.add_to_group(d, group));
    assert_eq!(tabs(&workspace), [a, c, d, b]);
    assert!(workspace.remove_from_group(a));
    assert_eq!(tabs(&workspace), [c, d, a, b]);
    assert_eq!(workspace.group_tabs(group), [c, d]);
    // Pinned, a tab leaves it.
    assert!(workspace.set_tab_pinned(c, true));
    assert_eq!(workspace.group_tabs(group), [d]);
    assert_eq!(workspace.tab(c).unwrap().group(), None);
    // A group of the window's every tab folds not.
    let all = workspace.new_group(&[d, a, b], "all", None).unwrap();
    assert_eq!(workspace.group(group), None, "its last tab left it");
    assert!(workspace.set_tab_pinned(c, false));
    assert_eq!(workspace.group_tabs(all), [d, a, b]);
    assert!(workspace.add_to_group(c, all));
    assert_eq!(workspace.group_tabs(all).len(), 4);
    assert!(!workspace.fold_group(all, true));
    assert!(!workspace.group(all).unwrap().folded());
    // Of a tab out of it, it folds.
    assert!(workspace.remove_from_group(c));
    assert!(workspace.fold_group(all, true));
    // Taken apart, its tabs stay.
    workspace.take_events();
    assert!(workspace.ungroup(all));
    assert!(workspace.groups_of(window).is_empty());
    assert_eq!(workspace.tab(a).unwrap().group(), None);
    assert_eq!(told_groups(&mut workspace), [all.into()]);
    // Of a pinned tab, none.
    assert!(workspace.set_tab_pinned(a, true));
    assert_eq!(workspace.new_group(&[a, b], "", None), None);
}

#[test]
fn the_shown_tab_that_joins_a_folded_group_unfolds_it() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let a = workspace.window(window).unwrap().active_tab();
    let b = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    let c = workspace.open_tab(window, pane("sleep 30"), 2).unwrap();
    let group = workspace.new_group(&[b, c], "", None).unwrap();
    workspace.activate_tab(a);
    assert!(workspace.fold_group(group, true));
    // `a`, shown, moved between the group's tabs: it joins, and the group
    // unfolds, as a folded group would hide it.
    assert!(workspace.move_tab(a, window, 1));
    assert_eq!(workspace.group_tabs(group), [b, a, c]);
    assert!(!workspace.group(group).unwrap().folded());
    // Taken out, the group folded again, then added to it, shown: the
    // same.
    assert!(workspace.remove_from_group(a));
    assert!(workspace.fold_group(group, true));
    assert_eq!(workspace.window(window).unwrap().active_tab(), a);
    assert!(workspace.add_to_group(a, group));
    assert!(!workspace.group(group).unwrap().folded());
    // A tab that its window does not show leaves a folded group folded.
    let d = workspace.open_tab(window, pane("sleep 30"), 4).unwrap();
    workspace.activate_tab(d);
    assert!(workspace.fold_group(group, true));
    let e = workspace.open_tab(window, pane("sleep 30"), 5).unwrap();
    workspace.activate_tab(d);
    assert!(workspace.add_to_group(e, group));
    assert!(workspace.group(group).unwrap().folded());
}

#[test]
fn a_group_is_told_of_the_tabs_that_close_and_come_back() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let a = workspace.window(window).unwrap().active_tab();
    let b = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    let c = workspace.open_tab(window, pane("sleep 30"), 2).unwrap();
    let d = workspace.open_tab(window, pane("sleep 30"), 3).unwrap();
    let group = workspace.new_group(&[b, c, d], "", None).unwrap();
    workspace.activate_tab(a);
    workspace.take_events();
    // A tab closed: its group, which stays, is told.
    assert!(workspace.close_tab(d));
    assert_eq!(told_groups(&mut workspace), [group.into()]);
    // Closed and kept, then given back: told each time.
    assert!(workspace.close_tab_kept(c, Instant::now() + Duration::from_secs(60)));
    assert_eq!(told_groups(&mut workspace), [group.into()]);
    assert_eq!(workspace.group_tabs(group), [b]);
    assert_eq!(workspace.reopen_tab(window), Some(c));
    assert_eq!(workspace.group_tabs(group), [b, c]);
    assert!(told_groups(&mut workspace).contains(&group.into()));
    // A tab that closes of its last pane, as its shell exits: told.
    let e = workspace.open_tab(window, pane("sleep 30"), 4).unwrap();
    assert!(workspace.add_to_group(e, group));
    workspace.take_events();
    let last = workspace.tab(e).unwrap().active_pane();
    assert!(workspace.close_pane(last));
    assert_eq!(told_groups(&mut workspace), [group.into()]);
    assert_eq!(workspace.group_tabs(group), [b, c]);
    // One that goes into another tab's pane: told.
    let into = workspace.tab(a).unwrap().active_pane();
    assert!(workspace.tab_into_pane(c, into, Edge::Right));
    assert!(told_groups(&mut workspace).contains(&group.into()));
    assert_eq!(workspace.group_tabs(group), [b]);
}

#[test]
fn a_new_group_keeps_the_order_of_the_tabs_that_it_takes_from_another() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let a = workspace.window(window).unwrap().active_tab();
    let b = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    let c = workspace.open_tab(window, pane("sleep 30"), 2).unwrap();
    let d = workspace.open_tab(window, pane("sleep 30"), 3).unwrap();
    let old = workspace.new_group(&[a, b, c], "", None).unwrap();
    // All of it, in another order given.
    let new = workspace.new_group(&[c, a, b], "", None).unwrap();
    assert_eq!(workspace.window(window).unwrap().tabs(), [a, b, c, d]);
    assert_eq!(workspace.group_tabs(new), [a, b, c]);
    assert_eq!(workspace.group(old), None);
    // Some of it: they leave it after its tabs, in their order.
    let again = workspace.new_group(&[a, b, c], "", None).unwrap();
    let part = workspace.new_group(&[b, a], "", None).unwrap();
    assert_eq!(workspace.group_tabs(part), [a, b]);
    assert_eq!(workspace.group_tabs(again), [c]);
    assert_eq!(workspace.window(window).unwrap().tabs(), [c, a, b, d]);
}

#[test]
fn a_group_keeps_its_tabs_together_through_moves_and_goes_with_its_last() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let a = workspace.window(window).unwrap().active_tab();
    let b = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    let c = workspace.open_tab(window, pane("sleep 30"), 2).unwrap();
    let d = workspace.open_tab(window, pane("sleep 30"), 3).unwrap();
    let e = workspace.open_tab(window, pane("sleep 30"), 4).unwrap();
    let group = workspace.new_group(&[b, c, d], "", None).unwrap();
    // A tab moved between two of its tabs joins it.
    assert!(workspace.move_tab(e, window, 2));
    assert_eq!(workspace.group_tabs(group), [b, e, c, d]);
    // One moved out of its run leaves it.
    assert!(workspace.move_tab(c, window, 0));
    assert_eq!(workspace.group_tabs(group), [b, e, d]);
    assert_eq!(workspace.tab(c).unwrap().group(), None);
    // Moved within it, it stays.
    assert!(workspace.move_tab(d, window, 2));
    assert_eq!(workspace.group_tabs(group), [d, b, e]);
    // A tab opened between two of its tabs joins it.
    let f = workspace.open_tab(window, pane("sleep 30"), 3).unwrap();
    assert_eq!(workspace.group_tabs(group), [d, f, b, e]);
    // A group of one tab goes with it to another window; one of several
    // moved there leaves it.
    let alone = workspace.new_group(&[a], "alone", None).unwrap();
    let other = workspace.tab_to_new_window(a).unwrap();
    assert_eq!(workspace.group(alone).unwrap().window(), other);
    assert_eq!(workspace.group_tabs(alone), [a]);
    assert!(workspace.move_tab(f, other, 1));
    assert_eq!(workspace.tab(f).unwrap().group(), None);
    assert_eq!(workspace.group_tabs(group), [d, b, e]);
    // Its tabs closed, it goes; its window closed, its groups go.
    workspace.take_events();
    for tab in [d, b, e] {
        assert!(workspace.close_tab(tab));
    }
    assert_eq!(workspace.group(group), None);
    assert!(told_groups(&mut workspace).contains(&group.into()));
    assert!(workspace.close_window(other));
    assert_eq!(workspace.group(alone), None);
}

/// The sessions that `workspace`'s events since the last take told of.
fn told_sessions(workspace: &mut Workspace) -> Vec<sdk::SessionId> {
    workspace
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Changed(Change::SessionChanged { session }) => Some(session),
            _ => None,
        })
        .collect()
}

/// The ids of `workspace`'s sessions, in the order of their use.
fn session_ids(workspace: &Workspace) -> Vec<SessionId> {
    workspace
        .sessions()
        .iter()
        .map(|session| session.id())
        .collect()
}

#[test]
fn lokyr_starts_in_a_session_of_no_name_whose_windows_show() {
    let mut workspace = Workspace::new();
    let first = workspace.active_session();
    assert_eq!(session_ids(&workspace), [first]);
    assert_eq!(workspace.session(first).unwrap().name(), "");
    assert_eq!(workspace.last_session(), None);
    let window = workspace.open_window(pane("sleep 30"));
    assert_eq!(workspace.window(window).unwrap().session(), Some(first));
    assert_eq!(workspace.session_windows(first), [window]);
    assert!(workspace.in_active_session(window));
    // The quick windows and the settings' are of none, and show whichever
    // session is active.
    let quick = workspace.open_quick_window(pane("sleep 30"), WindowId::new());
    let settings = workspace.open_settings_window("Settings");
    for window in [quick, settings] {
        assert_eq!(workspace.window(window).unwrap().session(), None);
    }
    assert_eq!(workspace.session_windows(first), [window]);
    let other = workspace.new_session("work").unwrap();
    assert!(workspace.in_active_session(quick) && workspace.in_active_session(settings));
    assert!(!workspace.in_active_session(window));
    // A session of no window goes as a switch leaves it; the only one
    // closes not as its last window goes.
    assert!(workspace.switch_session(first));
    assert!(workspace.session(other).is_none());
    workspace.close_window(window);
    assert_eq!(session_ids(&workspace), [first]);
}

#[test]
fn a_tab_or_a_pane_out_of_a_window_of_no_session_joins_the_active_one() {
    let mut workspace = Workspace::new();
    let first = workspace.active_session();
    workspace.open_window(pane("sleep 30"));
    let work = workspace.new_session("work").unwrap();
    // The quick terminal's window, of two tabs, the second of two panes.
    let quick = workspace.open_quick_window(pane("sleep 30"), WindowId::new());
    let tab = workspace.open_tab(quick, pane("sleep 30"), 1).unwrap();
    let alone = workspace.window(quick).unwrap().tabs()[0];
    let shown = workspace.tab(tab).unwrap().active_pane();
    let split = workspace
        .split(shown, Direction::Horizontal, pane("sleep 30"), Side::Second)
        .unwrap();
    // A pane out of it, and a tab, each in a window of the session that
    // shows, which a switch hides.
    let of_pane = workspace.pane_to_new_window(split).unwrap();
    let of_tab = workspace.tab_to_new_window(alone).unwrap();
    for window in [of_pane, of_tab] {
        assert_eq!(workspace.window(window).unwrap().session(), Some(work));
    }
    assert_eq!(workspace.window(quick).unwrap().session(), None);
    assert!(workspace.switch_session(first));
    assert!(!workspace.in_active_session(of_pane) && !workspace.in_active_session(of_tab));
    // A man page's window, of no session too: a tab out of it joins the
    // session that shows then.
    let man = workspace.open_window(pane("sleep 30"));
    assert!(workspace.leave_sessions(man));
    workspace.open_tab(man, pane("sleep 30"), 1).unwrap();
    let out = workspace.window(man).unwrap().tabs()[1];
    let moved = workspace.tab_to_new_window(out).unwrap();
    assert_eq!(workspace.window(moved).unwrap().session(), Some(first));
}

#[test]
fn a_switch_takes_away_the_session_that_it_leaves_of_no_window_but_one_waited_for() {
    let mut workspace = Workspace::new();
    let first = workspace.active_session();
    workspace.open_window(pane("sleep 30"));
    // A session made, then another before a window opens in it.
    let one = workspace.new_session("one").unwrap();
    let two = workspace.new_session("two").unwrap();
    assert_eq!(session_ids(&workspace), [two, first]);
    assert!(workspace.session(one).is_none());
    // A session whose windows wait to open, as the app keeps them, stays.
    let kept = workspace.add_session("kept");
    assert!(workspace.set_session_waiting(kept, true));
    assert!(workspace.switch_session(kept));
    assert!(workspace.session(two).is_none());
    assert!(workspace.switch_session(first));
    assert_eq!(session_ids(&workspace), [first, kept]);
    // Its windows open: of none left, it goes as the others.
    assert!(workspace.set_session_waiting(kept, false));
    assert!(workspace.switch_session(kept));
    assert!(workspace.switch_session(first));
    assert_eq!(session_ids(&workspace), [first]);
}

#[test]
fn a_closed_tab_comes_back_into_a_window_that_shows() {
    let mut workspace = Workspace::new();
    let first = workspace.active_session();
    let shown = workspace.open_window(pane("sleep 30"));
    let work = workspace.new_session("work").unwrap();
    let hidden = workspace.open_window(pane("sleep 30"));
    let tab = workspace.open_tab(hidden, pane("sleep 30"), 1).unwrap();
    assert!(workspace.close_tab_kept(tab, Instant::now() + Duration::from_secs(60)));
    // Its window hides with its session: the tab comes back into the
    // window that shows, which the app gives.
    assert!(workspace.switch_session(first));
    let back = workspace.reopen_tab(shown).unwrap();
    assert_eq!(workspace.window_of_tab(back), Some(shown));
    // Of a window that shows, into it.
    assert!(workspace.close_tab_kept(back, Instant::now() + Duration::from_secs(60)));
    let again = workspace.reopen_tab(hidden).unwrap();
    assert_eq!(workspace.window_of_tab(again), Some(shown));
    let _ = work;
}

#[test]
fn a_new_session_is_switched_to_and_the_last_two_toggle() {
    let mut workspace = Workspace::new();
    let first = workspace.active_session();
    let window = workspace.open_window(pane("sleep 30"));
    workspace.take_events();
    // Made, it is the active one, the window of the one before it hidden;
    // each session's change told, the one left first.
    let work = workspace.new_session("work").unwrap();
    assert_eq!(workspace.active_session(), work);
    assert_eq!(told_sessions(&mut workspace), [first.into(), work.into()]);
    assert!(workspace.session_windows(work).is_empty());
    let shell = workspace.open_window(pane("sleep 30"));
    assert_eq!(workspace.window(shell).unwrap().session(), Some(work));
    assert!(workspace.in_active_session(shell) && !workspace.in_active_session(window));
    // The last two toggle, in the order of their use.
    let notes = workspace.new_session("notes").unwrap();
    workspace.open_window(pane("sleep 30"));
    assert_eq!(session_ids(&workspace), [notes, work, first]);
    assert_eq!(workspace.last_session(), Some(work));
    workspace.take_events();
    assert!(workspace.switch_to_last_session());
    assert_eq!(session_ids(&workspace), [work, notes, first]);
    assert_eq!(told_sessions(&mut workspace), [notes.into(), work.into()]);
    assert!(workspace.switch_to_last_session());
    assert_eq!(workspace.active_session(), notes);
    workspace.take_events();
    // The active one again, or one not there, tells nothing.
    assert!(workspace.switch_session(notes));
    assert!(!workspace.switch_session(SessionId::of(999_999)));
    assert!(told_sessions(&mut workspace).is_empty());
    // Renamed.
    assert!(workspace.rename_session(first, "home"));
    assert_eq!(workspace.session(first).unwrap().name(), "home");
    assert_eq!(told_sessions(&mut workspace), [first.into()]);
    assert!(workspace.rename_session(first, "home"));
    assert!(told_sessions(&mut workspace).is_empty());
    assert_eq!(workspace.new_session_as(work, "again"), None);
}

#[test]
fn a_session_goes_with_its_last_window_the_one_before_it_active_again() {
    let mut workspace = Workspace::new();
    let first = workspace.active_session();
    let window = workspace.open_window(pane("sleep 30"));
    let work = workspace.new_session("work").unwrap();
    let shell = workspace.open_window(pane("sleep 30"));
    let tab = workspace.open_tab(shell, pane("sleep 30"), 1).unwrap();
    // A tab moved to a window of its own takes the session of its window,
    // whichever is active.
    assert!(workspace.switch_session(first));
    let moved = workspace.tab_to_new_window(tab).unwrap();
    assert_eq!(workspace.window(moved).unwrap().session(), Some(work));
    assert_eq!(workspace.session_windows(work), [shell, moved]);
    // A hidden session that loses its last window goes, told.
    workspace.close_window(shell);
    assert_eq!(session_ids(&workspace).len(), 2);
    workspace.take_events();
    let last = workspace.tab(tab).unwrap().active_pane();
    assert!(workspace.close_pane(last));
    assert_eq!(session_ids(&workspace), [first]);
    assert_eq!(told_sessions(&mut workspace), [work.into()]);
    // The active one that goes leaves the one used before it active.
    let notes = workspace.new_session("notes").unwrap();
    let other = workspace.open_window(pane("sleep 30"));
    workspace.take_events();
    workspace.close_window(other);
    assert_eq!(workspace.active_session(), first);
    assert_eq!(workspace.session(notes), None);
    assert_eq!(
        told_sessions(&mut workspace),
        [notes.into(), first.into(), notes.into()]
    );
    assert!(workspace.in_active_session(window));
}

#[test]
fn closing_a_session_closes_its_windows() {
    let mut workspace = Workspace::new();
    let first = workspace.active_session();
    let window = workspace.open_window(pane("sleep 30"));
    let work = workspace.new_session("work").unwrap();
    let shells = [
        workspace.open_window(pane("sleep 30")),
        workspace.open_window(pane("sleep 30")),
    ];
    let panes: Vec<PaneId> = workspace.pane_ids();
    assert!(workspace.close_session(work));
    for shell in shells {
        assert!(workspace.window(shell).is_none());
    }
    assert_eq!(workspace.pane_ids().len(), panes.len() - 2);
    assert_eq!(session_ids(&workspace), [first]);
    assert_eq!(workspace.active_session(), first);
    assert!(!workspace.close_session(work));
    // A session of no window yet goes as it closes, the one before it
    // active again.
    let empty = workspace.new_session("").unwrap();
    assert!(workspace.close_session(empty));
    assert_eq!(session_ids(&workspace), [first]);
    // The only one stays, of no window.
    assert!(workspace.close_session(first));
    assert!(workspace.window(window).is_none());
    assert_eq!(session_ids(&workspace), [first]);
}

#[test]
fn the_folders_that_the_shells_tell_are_the_recent_ones_the_latest_first() {
    let base = std::env::temp_dir().join(format!("lokyr-recent-{}", std::process::id()));
    let (one, two, told) = (base.join("one"), base.join("two"), base.join("told"));
    for folder in [&one, &two, &told] {
        std::fs::create_dir_all(folder).unwrap();
    }
    let real =
        |folder: &std::path::Path| std::fs::canonicalize(folder).unwrap().display().to_string();
    let (one, two, told) = (real(&one), real(&two), real(&told));
    // A remote shell's folder is no recent one; the same folder told again
    // goes first once; a folder told where the shell does not work, as a
    // file shown may print, gives the one where it works. The terminal keeps
    // the last folder of a batch: each step waits for the one before it to
    // be collected, as its title tells.
    let (mut workspace, id, title) = stepped(&format!(
        "tell() {{ printf '\\033]7;file://%s%s\\033\\\\\\033]2;step %s\\007' \"$1\" \"$2\" \"$3\"; read a; }}; \
         cd {one:?}; tell '' {one:?} 1; \
         tell elsewhere.example /far 2; \
         cd {two:?}; tell localhost {two:?} 3; \
         tell '' {told:?} 4; \
         cd {one:?}; tell '' {one:?} 5"
    ));
    for (step, recent) in [
        vec![&one],
        vec![&one],
        vec![&two, &one],
        vec![&two, &one],
        vec![&one, &two],
    ]
    .into_iter()
    .enumerate()
    {
        let step = format!("step {}", step + 1);
        collect_while_not(&mut workspace, |workspace| title(workspace) == step);
        assert_eq!(
            workspace.recent_folders().iter().collect::<Vec<_>>(),
            recent,
            "{step}"
        );
        workspace.pane(id).unwrap().send_text("\n");
    }
    let _ = std::fs::remove_dir_all(&base);
    // Those of a run before come after this run's, each once, 50 at most.
    let before: Vec<String> = (0..60).map(|n| format!("/kept/{n}")).collect();
    workspace.set_recent_folders(
        std::iter::once("/tmp/two".to_owned())
            .chain(before)
            .collect(),
    );
    let recent = workspace.recent_folders();
    assert_eq!(recent.len(), MOST_RECENT_FOLDERS);
    assert_eq!(
        recent[..4],
        [one.as_str(), two.as_str(), "/tmp/two", "/kept/0"]
    );
}

#[test]
fn a_broadcast_takes_the_tab_s_or_the_window_s_panes_but_those_left_out() {
    use lokyr_plugin_sdk::host::BroadcastTo;
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let first = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(first).unwrap().active_pane();
    let b = workspace
        .split(a, Direction::Horizontal, pane("sleep 30"), Side::Second)
        .unwrap();
    let other = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    let c = workspace.tab(other).unwrap().active_pane();
    workspace.take_events();
    // Off: the pane alone.
    assert_eq!(workspace.broadcast(window), BroadcastTo::Off);
    assert_eq!(workspace.broadcast_panes(a), [a]);
    // The tab's, then the window's, the pane typed into first.
    assert!(workspace.set_broadcast(window, BroadcastTo::Tab));
    assert_eq!(workspace.broadcast_panes(b), [b, a]);
    assert!(workspace.set_broadcast(window, BroadcastTo::Window));
    assert_eq!(workspace.broadcast_panes(a), [a, b, c]);
    // A pane left out takes its own input alone, and no other's.
    assert!(workspace.set_pane_broadcast(b, true));
    assert_eq!(workspace.broadcast_panes(a), [a, c]);
    assert_eq!(workspace.broadcast_panes(b), [b]);
    assert_eq!(workspace.broadcast_left_out(window), [b]);
    // Each change told once, of the window; the same again tells nothing.
    assert!(workspace.set_pane_broadcast(b, true));
    let told: Vec<sdk::WindowId> = workspace
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Changed(Change::BroadcastChanged { window }) => Some(window),
            _ => None,
        })
        .collect();
    assert_eq!(told, [window.into(); 3]);
    // Of no window there, nothing.
    assert!(!workspace.set_broadcast(WindowId::new(), BroadcastTo::Tab));
}

#[test]
fn a_broadcast_reaches_the_panes_that_show_but_popups_and_a_zoom_s_hidden_ones() {
    use lokyr_plugin_sdk::host::BroadcastTo;
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let first = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(first).unwrap().active_pane();
    let b = workspace
        .split(a, Direction::Horizontal, pane("sleep 30"), Side::Second)
        .unwrap();
    let floating = workspace
        .float_pane(first, pane("sleep 30"), FloatingFrame::centered(0.5, 0.5))
        .unwrap();
    let popup = workspace
        .open_popup(first, pane("sleep 30"), FloatingFrame::centered(0.8, 0.7))
        .unwrap();
    let other = workspace.open_tab(window, pane("sleep 30"), 1).unwrap();
    let c = workspace.tab(other).unwrap().active_pane();
    workspace.activate_tab(first);
    assert!(workspace.set_broadcast(window, BroadcastTo::Tab));
    // A shown floating pane takes it; a popup neither takes it nor sends
    // what is typed into it beyond itself.
    assert_eq!(workspace.broadcast_panes(a), [a, b, floating]);
    assert_eq!(workspace.broadcast_panes(popup), [popup]);
    assert!(!workspace.takes_broadcast(popup));
    // Of a tab that does not broadcast, as a plugin's paste of a pane of a
    // tab behind, the pane alone.
    assert_eq!(workspace.broadcast_panes(c), [c]);
    // A zoom hides the other split pane, which takes none, the floating
    // pane over it showing still.
    assert!(workspace.zoom(first, Some(a)));
    assert_eq!(workspace.broadcast_panes(a), [a, floating]);
    assert!(!workspace.takes_broadcast(b));
    assert_eq!(workspace.broadcast_panes(b), [b]);
    assert!(workspace.zoom(first, None));
    // The window's: every tab's panes but the popup.
    assert!(workspace.set_broadcast(window, BroadcastTo::Window));
    assert_eq!(workspace.broadcast_panes(a), [a, b, floating, c]);
}

#[test]
fn a_read_only_pane_s_program_takes_no_input_until_it_takes_input_again() {
    use lokyr_vt_core::input::{MouseAction, MouseButton, MouseEvent};
    // The program learns of the focus and takes the mouse's presses, says
    // so in its title, then names its title of the first line that it
    // reads.
    let (mut workspace, id, title) = stepped(
        "printf '\\033[?1004h\\033[?1000h\\033]2;ready\\007'; read a; printf '\\033]2;%s\\007' \"$a\"; sleep 30",
    );
    collect_while_not(&mut workspace, |workspace| title(workspace) == "ready");
    let press = MouseEvent {
        action: MouseAction::Press(MouseButton::Left),
        mods: lokyr_vt_core::input::Mods::NONE,
        col: 2,
        row: 1,
        x: 20,
        y: 20,
    };
    assert!(workspace.pane(id).unwrap().takes_mouse(&press));
    assert!(workspace.set_read_only(id, true));
    let pane = workspace.pane(id).unwrap();
    assert!(pane.read_only());
    assert!(pane.contexts().contains(&"pane.read-only"));
    // Neither the keys, the input method's text, a paste, a plugin's text,
    // the focus, the mouse nor a click at the prompt reach it.
    crate::typed::send(pane, lokyr_plugin_sdk::keys::Combo::parse("k").unwrap());
    pane.text("text");
    pane.paste("paste");
    pane.send_text("sent\n");
    pane.focus(false);
    pane.focus(true);
    assert!(!pane.takes_mouse(&press));
    assert!(!pane.mouse(&press));
    assert!(!pane.prompt_click(0, 0));
    // Taken back, what it takes next is its first line.
    assert!(workspace.set_read_only(id, false));
    let pane = workspace.pane(id).unwrap();
    assert!(!pane.contexts().contains(&"pane.read-only"));
    assert!(pane.takes_mouse(&press));
    pane.send_text("open\n");
    collect_while_not(&mut workspace, |workspace| title(workspace) != "ready");
    assert_eq!(title(&workspace), "open");
}

#[test]
fn a_read_only_pane_takes_no_broadcast_and_its_change_is_told_once() {
    use lokyr_plugin_sdk::host::BroadcastTo;
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let b = workspace
        .split(a, Direction::Horizontal, pane("sleep 30"), Side::Second)
        .unwrap();
    assert!(workspace.set_broadcast(window, BroadcastTo::Tab));
    workspace.take_events();
    assert!(workspace.set_read_only(b, true));
    // What is typed into the other pane reaches it alone; it takes none.
    assert_eq!(workspace.broadcast_panes(a), [a]);
    assert!(!workspace.takes_broadcast(b));
    assert!(workspace.takes_broadcast(a));
    // Its pane, its tab and its window's broadcast told, once; the same
    // again tells nothing.
    assert!(workspace.set_read_only(b, true));
    let told: Vec<Change> = workspace
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Changed(change) => Some(change),
            _ => None,
        })
        .collect();
    assert_eq!(
        told,
        [
            Change::PaneChanged {
                pane: b.into(),
                tab: tab.into(),
            },
            Change::TabChanged { tab: tab.into() },
            Change::BroadcastChanged {
                window: window.into(),
            },
        ]
    );
    // Taken back, it takes the broadcast again.
    assert!(workspace.set_read_only(b, false));
    assert_eq!(workspace.broadcast_panes(a), [a, b]);
    // Of no pane there, nothing.
    assert!(!workspace.set_read_only(PaneId::new(), true));
}

#[test]
fn a_plugin_s_popup_takes_the_keyboard_once_the_user_pauses() {
    let frame = FloatingFrame::centered(0.8, 0.7);
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let active = |workspace: &Workspace| workspace.tab(tab).unwrap().active_pane();
    // At rest, it takes the keyboard at once, and nothing waits.
    let now = Instant::now();
    let at_rest = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, now)
        .unwrap();
    assert_eq!(active(&workspace), at_rest);
    assert_eq!(workspace.popups_due(now), None);
    assert!(workspace.close_pane(at_rest));
    assert!(workspace.focus_pane(a));
    // Right after a key, it shows in front of no keyboard, which it takes
    // at the pause after the key.
    workspace.typed(a);
    let typed = Instant::now();
    let popup = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, typed)
        .unwrap();
    assert_eq!(active(&workspace), a);
    assert_eq!(
        workspace
            .tab(tab)
            .unwrap()
            .shown_floating()
            .last()
            .map(|front| front.pane),
        Some(popup)
    );
    let due = workspace.popups_due(typed).unwrap();
    assert!(
        due > typed && due <= typed + POPUP_PAUSE,
        "{:?}",
        due - typed
    );
    assert_eq!(workspace.popups_ready(typed), []);
    assert_eq!(workspace.popups_ready(due), [popup]);
    assert_eq!(workspace.popups_due(due), None);
    // A click on it gives it the keyboard before the pause.
    assert!(workspace.close_pane(popup));
    workspace.typed(a);
    let clicked = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, Instant::now())
        .unwrap();
    assert!(workspace.focus_pane(clicked));
    assert_eq!(active(&workspace), clicked);
    assert_eq!(workspace.popups_due(Instant::now()), None);
    // A popup that closed as it waited waits no more.
    assert!(workspace.focus_pane(a));
    workspace.typed(a);
    let gone = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, Instant::now())
        .unwrap();
    assert!(workspace.close_pane(gone));
    assert_eq!(workspace.popups_ready(Instant::now() + POPUP_PAUSE), []);
    assert_eq!(workspace.popups_due(Instant::now()), None);
    // The user's own popup takes the keyboard at once, whatever was typed.
    workspace.typed(a);
    let own = workspace.open_popup(tab, pane("sleep 30"), frame).unwrap();
    assert_eq!(active(&workspace), own);
}

/// A terminal elsewhere, as tmux's pane's: a PTY of a prompt that hides
/// its input, then of one that shows it at a line, then of one that hides
/// it again at the next, as [`next_prompt`] types them.
fn terminal_elsewhere() -> lokyr_pty::Pty {
    let script = "stty -echo; read line; stty echo; read line; stty -echo; sleep 30";
    let program = Program::command("/bin/sh", ["-c", script]);
    let terminal = lokyr_pty::spawn(&lokyr_pty::Options::new(program, "xterm-256color")).unwrap();
    hides_until(&terminal, true);
    terminal
}

/// Types a line at the prompt of `terminal`, as [`terminal_elsewhere`]
/// made it, whose next prompt hides the input or shows it as `hides`.
fn next_prompt(terminal: &lokyr_pty::Pty, hides: bool) {
    std::io::Write::write_all(&mut terminal.writer().unwrap(), b"\r").unwrap();
    hides_until(terminal, hides);
}

/// Waits until `terminal`'s settings hide the input or show it as `hides`.
fn hides_until(terminal: &lokyr_pty::Pty, hides: bool) {
    let start = Instant::now();
    while terminal.hides_input() != hides {
        assert!(start.elapsed() < Duration::from_secs(10), "the prompt");
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn a_terminal_elsewhere_is_looked_at_once_until_output_a_key_or_another_device() {
    let terminal = terminal_elsewhere();
    let device = terminal.tty_name().to_path_buf();
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("read line; echo told; sleep 30"));
    let id = workspace.focused(window).unwrap().id();
    let shown = workspace.pane_mut(id).unwrap();
    shown.set_source_terminal(Some(device.clone()));
    // A turn's looks, as a frame's, its secure input's and each view's
    // ring: the device opened once.
    assert!((0..5).all(|_| shown.hides_input()));
    assert_eq!(shown.source_looks(), 1);
    // The input shown again of no output: the last look holds until a
    // key's.
    next_prompt(&terminal, false);
    assert!(shown.hides_input());
    shown.look_at_input_again();
    assert!((0..5).all(|_| !shown.hides_input()));
    assert_eq!(shown.source_looks(), 2);
    // The same device told again: no new look.
    shown.set_source_terminal(Some(device.clone()));
    assert!(!shown.hides_input());
    assert_eq!(shown.source_looks(), 2);
    // Output looks again, as a password's prompt follows its echo off.
    next_prompt(&terminal, true);
    shown.send_text("x\r");
    let start = Instant::now();
    while !shown.update() {
        assert!(start.elapsed() < Duration::from_secs(10), "the output");
        std::thread::sleep(Duration::from_millis(20));
    }
    assert!((0..5).all(|_| shown.hides_input()));
    assert_eq!(shown.source_looks(), 3);
    // Of no device, none; another device, a new look.
    shown.set_source_terminal(None);
    assert!(!shown.hides_input());
    shown.set_source_terminal(Some(device));
    assert!(shown.hides_input());
    assert_eq!(shown.source_looks(), 4);
}

#[test]
fn a_broadcast_looks_again_at_the_terminals_elsewhere_as_input_comes() {
    let terminal = terminal_elsewhere();
    let device = terminal.tty_name().to_path_buf();
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let typing = workspace.focused(window).unwrap().id();
    let other = workspace
        .split(
            typing,
            Direction::Horizontal,
            pane("sleep 30"),
            Side::Second,
        )
        .unwrap();
    assert!(workspace.focus_pane(typing));
    assert!(workspace.set_broadcast(window, BroadcastTo::Tab));
    for id in [typing, other] {
        workspace
            .pane_mut(id)
            .unwrap()
            .set_source_terminal(Some(device.clone()));
    }
    let looks = |workspace: &Workspace| {
        [typing, other].map(|id| workspace.pane(id).unwrap().source_looks())
    };
    // The input of a pane that hides it goes to those that hide theirs,
    // of a look at each.
    assert_eq!(workspace.broadcast_panes(typing), [typing, other]);
    assert_eq!(looks(&workspace), [1, 1]);
    // A ring a view, each frame: the last looks.
    assert!((0..5).all(|_| workspace.hears_broadcast(other)));
    assert_eq!(looks(&workspace), [1, 1]);
    // The next input a fresh look, of no output: the input shows again,
    // and goes to every pane.
    next_prompt(&terminal, false);
    assert_eq!(workspace.broadcast_panes(typing), [typing, other]);
    assert_eq!(looks(&workspace), [2, 1]);
}

#[test]
fn a_plugin_s_popup_waits_for_the_keyboard_while_the_input_hides() {
    let frame = FloatingFrame::centered(0.8, 0.7);
    let mut workspace = Workspace::new();
    // A password's prompt: no echo, a line read.
    let window = workspace.open_window(pane("stty -echo; read line; stty echo; sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let start = Instant::now();
    while !workspace.pane(a).unwrap().hides_input() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    // Long after any key, it waits, looking again a while later.
    let now = Instant::now();
    let popup = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, now)
        .unwrap();
    assert_eq!(workspace.tab(tab).unwrap().active_pane(), a);
    let later = now + POPUP_PAUSE * 10;
    assert!(
        workspace
            .popups_due(now)
            .is_some_and(|due| due > now && due < now + POPUP_PAUSE)
    );
    assert_eq!(workspace.popups_ready(later), []);
    // The line read, the input shows again: it takes the keyboard.
    workspace.pane(a).unwrap().send_text("secret\r");
    let start = Instant::now();
    while workspace.pane(a).unwrap().hides_input() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    assert_eq!(workspace.popups_ready(later), [popup]);
}

#[test]
fn a_command_that_the_user_runs_ends_the_typing_that_a_plugin_s_popup_waits_for() {
    let frame = FloatingFrame::centered(0.8, 0.7);
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let active = |workspace: &Workspace| workspace.tab(tab).unwrap().active_pane();
    // A binding run right after a key: its popup takes the keyboard at once.
    workspace.typed(a);
    workspace.commanded();
    let now = Instant::now();
    let bound = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, now)
        .unwrap();
    assert_eq!(active(&workspace), bound);
    assert!(!workspace.waits_for_keyboard(bound));
    assert_eq!(workspace.popups_due(now), None);
    // A key typed after the command is typing again, a paste too.
    assert!(workspace.close_pane(bound));
    assert!(workspace.focus_pane(a));
    workspace.commanded();
    workspace.typed(a);
    let waits = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, Instant::now())
        .unwrap();
    assert_eq!(active(&workspace), a);
    assert!(workspace.waits_for_keyboard(waits));
}

#[test]
fn a_view_that_waits_for_the_keyboard_looks_again_as_a_pane_does_and_takes_it_at_the_pause() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let user = workspace.tab(tab).unwrap().active_pane();
    assert!(workspace.set_window_focused(window, false));
    assert!(workspace.set_window_focused(window, true));
    // Nothing waits: no look, and the keyboard free of no key typed.
    let start = Instant::now();
    assert_eq!(workspace.popups_due(start), None);
    assert!(workspace.keyboard_free(window, start));
    // Looks in vain before, which space the next ones out.
    for _ in 0..4 {
        assert_eq!(workspace.popups_ready(start), []);
    }
    // A view waits as the user types: a look at the pause after the key,
    // the keyboard the user's until then.
    workspace.typed(user);
    let typed = Instant::now();
    assert_eq!(workspace.popups_due(typed), None);
    workspace.set_view_waiting(true);
    let due = workspace.popups_due(typed).unwrap();
    assert!(due > typed && due <= typed + POPUP_PAUSE, "{due:?}");
    assert!(!workspace.keyboard_free(window, typed));
    assert!(!workspace.keyboard_free(window, due - Duration::from_millis(1)));
    assert!(workspace.keyboard_free(window, due));
    // Past the pause it looks soon, as one that began to wait, of a view
    // that waits on, as for a panel of the window that holds the keyboard.
    let later = workspace.popups_due(due).unwrap();
    assert!(later > due && later <= due + POPUP_PAUSE, "{later:?}");
    // The user away, it looks no more, and the keyboard stays theirs, of
    // their window and of any other; back, a pause after.
    workspace.commanded();
    assert!(workspace.set_window_focused(window, false));
    let long_after = typed + POPUP_PAUSE * 100;
    assert_eq!(workspace.popups_due(long_after), None);
    assert!(!workspace.keyboard_free(window, long_after));
    let back = Instant::now();
    assert!(workspace.set_window_focused(window, true));
    assert!(!workspace.keyboard_free(window, back));
    let due = workspace.popups_due(back).unwrap();
    assert!(due >= back + POPUP_PAUSE, "{due:?}");
    assert!(workspace.keyboard_free(window, due));
    // A window that is none of the workspace's has no keyboard to give.
    let gone = workspace.open_window(pane("sleep 30"));
    workspace.close_window(gone);
    assert!(!workspace.keyboard_free(gone, due));
    // None waits any more: no look.
    workspace.set_view_waiting(false);
    assert_eq!(workspace.popups_due(due), None);
    // A quick window's pane that waits waits no more once its window
    // hides, which takes no keyboard; another window's waits on.
    let quick = workspace.open_quick_window(pane("sleep 30"), WindowId::new());
    let quick_pane = workspace.active_pane(quick).unwrap();
    let other = workspace.open_window(pane("sleep 30"));
    let other_pane = workspace.active_pane(other).unwrap();
    workspace.wait_for_keyboard(quick_pane);
    workspace.wait_for_keyboard(other_pane);
    assert!(workspace.set_window_hidden(quick, false));
    assert!(workspace.waits_for_keyboard(quick_pane));
    assert!(workspace.set_window_hidden(quick, true));
    assert!(!workspace.waits_for_keyboard(quick_pane));
    assert!(workspace.waits_for_keyboard(other_pane));
}

#[test]
fn what_waits_for_the_keyboard_waits_while_the_user_is_away_and_a_pause_after() {
    let frame = FloatingFrame::centered(0.8, 0.7);
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let active = |workspace: &Workspace| workspace.tab(tab).unwrap().active_pane();
    // No window had the focus yet: none that the user left, of one told
    // to have none as it opens either.
    assert_eq!(workspace.left_window(), None);
    assert!(workspace.set_window_focused(window, false));
    assert_eq!(workspace.left_window(), None);
    assert!(workspace.set_window_focused(window, true));
    assert_eq!(workspace.left_window(), None);
    // A popup that waits as the user types; the user leaves for another
    // app: it waits on, long past the pause, of no look meanwhile.
    workspace.typed(a);
    let typed = Instant::now();
    let popup = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, typed)
        .unwrap();
    assert!(workspace.waits_for_keyboard(popup));
    // A command that the user runs before leaving ends the typing, which
    // holds nothing from here on.
    workspace.commanded();
    workspace.turn_ended();
    assert!(workspace.set_window_focused(window, false));
    assert_eq!(workspace.left_window(), Some(window));
    let long_after = typed + POPUP_PAUSE * 100;
    assert_eq!(workspace.popups_due(long_after), None);
    assert_eq!(workspace.popups_ready(long_after), []);
    assert_eq!(active(&workspace), a);
    // A session that waits shows no sooner.
    let session = workspace
        .new_waiting_session_as(SessionId::new(), "away")
        .unwrap();
    workspace.wait_for_session(WaitingSession {
        session,
        first_window: true,
        directory: None,
    });
    assert_eq!(workspace.session_ready(long_after), None);
    // A popup that comes while the user is away waits too, of no key
    // typed: the user's next keys there may come unseen.
    let away = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, long_after)
        .unwrap();
    assert!(workspace.waits_for_keyboard(away));
    assert_eq!(active(&workspace), a);
    assert!(workspace.keyboard_held(window, long_after));
    // A command that the user runs while away, as of a global key, is the
    // user's ask: what comes of it in its turn takes the keyboard; what
    // waited waits on. A turn later, what comes waits again: the user is
    // away still.
    workspace.commanded();
    assert!(!workspace.keyboard_held(window, long_after));
    let asked = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, long_after)
        .unwrap();
    assert!(!workspace.waits_for_keyboard(asked));
    assert_eq!(workspace.popups_ready(long_after), []);
    workspace.turn_ended();
    assert!(workspace.keyboard_held(window, long_after));
    let later = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, long_after)
        .unwrap();
    assert!(workspace.waits_for_keyboard(later));
    assert!(workspace.close_pane(asked));
    assert!(workspace.close_pane(later));
    assert!(workspace.focus_pane(a));
    // The calls of the command's chain keep its ask, as
    // [`Workspace::set_asked`] gives it them.
    assert!(workspace.set_asked(Some(Instant::now())).is_none());
    assert!(!workspace.keyboard_held(window, long_after));
    assert!(workspace.set_asked(None).is_some());
    assert!(workspace.keyboard_held(window, long_after));
    // Back, the user's command takes what waited; the next time that the
    // user leaves, it holds again.
    assert!(workspace.set_window_focused(window, true));
    workspace.commanded();
    assert_eq!(workspace.popups_ready(long_after), [popup, away]);
    workspace.turn_ended();
    workspace.wait_for_keyboard(popup);
    workspace.wait_for_keyboard(away);
    assert!(workspace.set_window_focused(window, false));
    assert!(workspace.keyboard_held(window, long_after));
    // The settings' window in front is none of the terminals': the user is
    // away still.
    let settings = workspace.open_settings_window("Settings");
    assert!(workspace.set_window_focused(settings, true));
    assert_eq!(workspace.left_window(), Some(window));
    assert_eq!(workspace.popups_ready(long_after), []);
    assert!(workspace.set_window_focused(settings, false));
    assert_eq!(workspace.left_window(), Some(window));
    // The user is back: the pause from then, whatever the last key's time.
    assert!(workspace.set_window_focused(window, true));
    let back = Instant::now();
    assert_eq!(workspace.left_window(), None);
    assert_eq!(workspace.popups_ready(back), []);
    assert_eq!(workspace.session_ready(back), None);
    let due = workspace.popups_due(back).unwrap();
    assert!(due > back && due <= back + POPUP_PAUSE, "{:?}", due - back);
    assert_eq!(workspace.popups_ready(back + POPUP_PAUSE), [popup, away]);
    assert!(workspace.session_ready(back + POPUP_PAUSE).is_some());
    // A command that the user runs once back ends that pause.
    workspace.wait_for_keyboard(popup);
    assert!(workspace.set_window_focused(window, false));
    assert!(workspace.set_window_focused(window, true));
    assert_eq!(workspace.popups_ready(Instant::now()), []);
    workspace.commanded();
    assert_eq!(workspace.popups_ready(Instant::now()), [popup]);
    workspace.turn_ended();
    // A window whose pane waits for the keyboard, as a plugin opened it,
    // takes the focus and leaves it: the user left the other one.
    assert!(workspace.set_window_focused(window, false));
    let opened = workspace.open_window(pane("sleep 30"));
    let waiting = workspace.active_pane(opened).unwrap();
    workspace.begin_waiting_for_keyboard(waiting);
    assert!(workspace.set_window_focused(opened, true));
    assert_eq!(workspace.left_window(), None);
    assert!(workspace.set_window_focused(opened, false));
    assert_eq!(workspace.left_window(), Some(window));
    // The window that the user left closes, as a third party may close
    // it: the user is away still, what waits waiting on, of no look, the
    // window that is open holding the keyboard for the user.
    assert!(workspace.close_window(window));
    assert_eq!(workspace.left_window(), Some(opened));
    let later = Instant::now() + POPUP_PAUSE * 100;
    assert_eq!(workspace.popups_due(later), None);
    assert_eq!(workspace.popups_ready(later), []);
    assert!(workspace.waits_for_keyboard(waiting));
    let opened_tab = workspace.window(opened).unwrap().active_tab();
    let popup = workspace
        .open_plugin_popup(opened_tab, pane("sleep 30"), frame, later)
        .unwrap();
    assert!(workspace.waits_for_keyboard(popup));
    assert!(workspace.keyboard_held(opened, later));
}

#[test]
fn the_window_left_closed_leaves_the_one_that_had_the_focus_before_it() {
    let mut workspace = Workspace::new();
    // A window that never had the focus, opened first.
    let behind = workspace.open_window(pane("sleep 30"));
    assert!(workspace.set_window_focused(behind, false));
    let first = workspace.open_window(pane("sleep 30"));
    let second = workspace.open_window(pane("sleep 30"));
    // The user goes from one to the other, many times: each kept once.
    for _ in 0..10 {
        assert!(workspace.set_window_focused(second, false));
        assert!(workspace.set_window_focused(first, true));
        assert!(workspace.set_window_focused(first, false));
        assert!(workspace.set_window_focused(second, true));
    }
    assert_eq!(workspace.fronted, [first, second]);
    assert!(workspace.set_window_focused(second, false));
    assert_eq!(workspace.left_window(), Some(second));
    // A third party closes the window that the user left: the user is
    // away still, from the one that they had before it, whose keyboard
    // stays where they left it.
    assert!(workspace.close_window(second));
    assert_eq!(workspace.left_window(), Some(first));
    let later = Instant::now() + POPUP_PAUSE * 100;
    assert!(workspace.keyboard_held(first, later));
    // Back, of the focus of any of them.
    assert!(workspace.set_window_focused(first, true));
    assert_eq!(workspace.left_window(), None);
    assert!(!workspace.keyboard_held(first, later));
}

#[test]
fn nothing_looks_again_while_no_window_ever_had_the_focus() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    // The app starts behind another: its window, told to have no focus,
    // is none that the user left, whose pane waits for the keyboard all
    // the same, of no look until a window has the focus.
    assert!(workspace.set_window_focused(window, false));
    assert_eq!(workspace.left_window(), None);
    workspace.begin_waiting_for_keyboard(a);
    let now = Instant::now();
    assert_eq!(workspace.popups_due(now), None);
    assert!(workspace.set_window_focused(window, true));
    assert!(workspace.popups_due(now).is_some());
}

#[test]
fn the_popups_that_wait_as_the_input_hides_look_again_less_and_less_often() {
    let frame = FloatingFrame::centered(0.8, 0.7);
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("stty -echo; read line; stty echo; sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let start = Instant::now();
    while !workspace.pane(a).unwrap().hides_input() {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    }
    let now = Instant::now();
    let popup = workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, now)
        .unwrap();
    let mut looks = Vec::new();
    for _ in 0..6 {
        let due = workspace.popups_due(now).unwrap();
        looks.push((due - now).as_millis());
        assert_eq!(workspace.popups_ready(due), []);
    }
    assert_eq!(looks, [250, 500, 1000, 2000, 2000, 2000]);
    // Put back to wait, as a panel holds its window's keyboard, it looks
    // on as seldom.
    workspace.wait_for_keyboard(popup);
    assert_eq!(
        workspace.popups_due(now),
        Some(now + Duration::from_secs(2))
    );
    // A new popup that waits looks soon.
    workspace
        .open_plugin_popup(tab, pane("sleep 30"), frame, now)
        .unwrap();
    assert_eq!(
        workspace.popups_due(now),
        Some(now + Duration::from_millis(250))
    );
}

#[test]
fn a_popup_stays_over_its_tab_and_closes_with_its_last_split_pane() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let popup = workspace
        .open_popup(tab, pane("sleep 30"), FloatingFrame::centered(0.8, 0.7))
        .unwrap();
    // No move into the splits, a tab or a window.
    assert!(!workspace.dock_floating(popup));
    assert_eq!(workspace.pane_to_new_tab(popup, window, 1), None);
    assert_eq!(workspace.pane_to_new_window(popup), None);
    assert!(workspace.is_popup(popup));
    // A floating pane takes the last split pane's place, the popup not.
    let floating = workspace
        .float_pane(tab, pane("sleep 30"), FloatingFrame::centered(0.5, 0.5))
        .unwrap();
    assert!(workspace.focus_pane(popup));
    assert!(workspace.close_pane(a));
    let held = workspace.tab(tab).unwrap();
    assert_eq!(held.layout().panes(), [floating]);
    assert!(workspace.is_popup(popup));
    // Of popups alone, the tab closes with its last split pane, its popups
    // told closed.
    workspace.take_events();
    assert!(workspace.close_pane(floating));
    assert!(workspace.tab(tab).is_none());
    assert!(workspace.pane(popup).is_none());
    let closed: Vec<sdk::PaneId> = workspace
        .take_events()
        .into_iter()
        .filter_map(|event| match event {
            Event::Changed(Change::PaneClosed { pane, .. }) => Some(pane),
            _ => None,
        })
        .collect();
    assert_eq!(closed, [floating.into(), popup.into()]);
}

#[test]
fn a_floating_pane_or_a_popup_with_the_keyboard_leaves_the_tab_its_split_panes_look() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane(
        "printf '\\033]2;split\\007\\033]6;1;bg;red;brightness;255\\007'; sleep 30",
    ));
    let tab = workspace.window(window).unwrap().active_tab();
    let split = workspace.active_pane(window).unwrap();
    let titled = |events: &[Event], id| events.contains(&Event::TitleChanged(id));
    collect_until(&mut workspace, |events| titled(events, split));
    assert!(workspace.set_tab_place(tab, Some("src — zsh".to_owned())));
    let look = |workspace: &Workspace| {
        let shown = workspace.tab(tab).unwrap();
        (
            shown.title().to_owned(),
            shown.color(),
            shown.place.clone(),
            shown.marks().alternate,
        )
    };
    let red = Some(Rgb::new(255, 0, 0));
    let of_split = ("split".to_owned(), red, Some("src — zsh".to_owned()), false);
    assert_eq!(look(&workspace), of_split);
    // A floating pane takes the keyboard, its program setting its title
    // and its tab's color, and showing the alternate screen, as a clock's
    // would: the tab keeps its split pane's look and place.
    let floating = workspace
        .float_pane(
            tab,
            pane("printf '\\033]2;clock\\007\\033]6;1;bg;blue;brightness;255\\007'; sleep 30"),
            FloatingFrame::centered(0.5, 0.5),
        )
        .unwrap();
    collect_until(&mut workspace, |events| titled(events, floating));
    assert!(workspace.set_pane_running(floating, true, true));
    assert_eq!(workspace.active_pane(window), Some(floating));
    assert_eq!(workspace.split_pane(window).map(Pane::id), Some(split));
    assert_eq!(look(&workspace), of_split);
    // A popup too.
    let popup = workspace
        .open_popup(
            tab,
            pane("printf '\\033]2;popup\\007'; sleep 30"),
            FloatingFrame::centered(0.8, 0.7),
        )
        .unwrap();
    collect_until(&mut workspace, |events| titled(events, popup));
    assert_eq!(workspace.active_pane(window), Some(popup));
    assert_eq!(look(&workspace), of_split);
    assert!(workspace.close_pane(popup));
    // A pane of the layout that takes the keyboard gives the tab its look,
    // which a floating pane that takes it from it leaves.
    let second = workspace
        .split(
            split,
            Direction::Horizontal,
            pane("printf '\\033]2;second\\007'; sleep 30"),
            Side::Second,
        )
        .unwrap();
    collect_until(&mut workspace, |events| titled(events, second));
    assert_eq!(look(&workspace), of_split);
    assert!(workspace.focus_pane(second));
    let of_second = ("second".to_owned(), None, None, false);
    assert_eq!(look(&workspace), of_second);
    assert!(workspace.focus_pane(floating));
    assert_eq!(look(&workspace), of_second);
    // The split pane floated: the tab takes the one that gets its room.
    assert!(workspace.focus_pane(second));
    assert!(workspace.float_split_pane(second, FloatingFrame::centered(0.4, 0.4)));
    assert_eq!(workspace.active_pane(window), Some(second));
    assert_eq!(workspace.split_pane(window).map(Pane::id), Some(split));
    assert_eq!(look(&workspace).0, "split");
    // Moved back into the splits, with the keyboard.
    assert!(workspace.dock_floating(second));
    assert_eq!(look(&workspace).0, "second");
    // The split pane closed under the floating pane with the keyboard: the
    // tab takes the one that gets its room.
    assert!(workspace.focus_pane(floating));
    assert!(workspace.close_pane(second));
    assert_eq!(workspace.active_pane(window), Some(floating));
    assert_eq!(workspace.split_pane(window).map(Pane::id), Some(split));
    assert_eq!(look(&workspace).0, "split");
    assert_eq!(look(&workspace).1, red);
}

#[test]
fn a_tab_dropped_on_a_pane_keeps_its_keyboard_on_a_pane_that_shows() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    // A tab whose floating panes hide, and a tab dropped on its pane.
    let hidden = |workspace: &mut Workspace, index: usize| {
        let tab = workspace.open_tab(window, pane("sleep 30"), index).unwrap();
        let split = workspace.tab(tab).unwrap().active_pane();
        let floating = workspace
            .float_pane(tab, pane("sleep 30"), FloatingFrame::centered(0.5, 0.5))
            .unwrap();
        assert!(workspace.set_floating_shown(tab, false));
        (tab, split, floating)
    };
    // Its keyboard on a floating pane: the floating panes show, the
    // target's and its own, so that the keys go to a pane drawn.
    let (target, into, below) = hidden(&mut workspace, 1);
    let moving = workspace.open_tab(window, pane("sleep 30"), 2).unwrap();
    let keyboard = workspace
        .float_pane(moving, pane("sleep 30"), FloatingFrame::centered(0.4, 0.4))
        .unwrap();
    assert_eq!(workspace.tab(moving).unwrap().active_pane(), keyboard);
    assert!(workspace.tab_into_pane(moving, into, Edge::Right));
    let shown = workspace.tab(target).unwrap();
    assert_eq!(shown.active_pane(), keyboard);
    assert!(shown.floating_shown());
    assert!(shown.shown_panes().contains(&keyboard));
    assert!(shown.shown_panes().contains(&below));
    // Its keyboard on a popup, which shows of its own: the target's other
    // floating panes stay hidden.
    let (target, into, below) = hidden(&mut workspace, 3);
    let moving = workspace.open_tab(window, pane("sleep 30"), 4).unwrap();
    let popup = workspace
        .open_popup(moving, pane("sleep 30"), FloatingFrame::centered(0.8, 0.7))
        .unwrap();
    assert_eq!(workspace.tab(moving).unwrap().active_pane(), popup);
    assert!(workspace.tab_into_pane(moving, into, Edge::Right));
    let shown = workspace.tab(target).unwrap();
    assert_eq!(shown.active_pane(), popup);
    assert!(!shown.floating_shown());
    assert!(shown.shown_panes().contains(&popup));
    assert!(!shown.shown_panes().contains(&below));
    // Its keyboard on its split pane: they stay hidden too.
    let (target, into, below) = hidden(&mut workspace, 5);
    let moving = workspace.open_tab(window, pane("sleep 30"), 6).unwrap();
    let split = workspace.tab(moving).unwrap().active_pane();
    let floating = workspace
        .float_pane(moving, pane("sleep 30"), FloatingFrame::centered(0.4, 0.4))
        .unwrap();
    assert!(workspace.focus_pane(split));
    assert!(workspace.tab_into_pane(moving, into, Edge::Right));
    let shown = workspace.tab(target).unwrap();
    assert_eq!(shown.active_pane(), split);
    assert!(!shown.floating_shown());
    assert!(!shown.shown_panes().contains(&below));
    assert!(!shown.shown_panes().contains(&floating));
}

#[test]
fn floating_panes_float_take_the_keyboard_hide_together_and_close() {
    let mut workspace = Workspace::new();
    let window = workspace.open_window(pane("sleep 30"));
    let tab = workspace.window(window).unwrap().active_tab();
    let a = workspace.tab(tab).unwrap().active_pane();
    let b = workspace
        .split(a, Direction::Horizontal, pane("sleep 30"), Side::Second)
        .unwrap();
    workspace.take_events();
    // A floating pane over the split: in front, of the keyboard, among the
    // tab's panes after its layout's.
    let c = workspace
        .float_pane(tab, pane("sleep 30"), FloatingFrame::centered(0.5, 0.5))
        .unwrap();
    let shown = workspace.tab(tab).unwrap();
    assert_eq!(shown.active_pane(), c);
    assert_eq!(shown.panes(), [a, b, c]);
    assert_eq!(shown.layout().panes(), [a, b]);
    assert_eq!(workspace.tab_of(c), Some(tab));
    let told: Vec<&str> = workspace
        .take_events()
        .iter()
        .filter_map(|event| match event {
            Event::Changed(change) => Some(change.name()),
            _ => None,
        })
        .collect();
    assert!(
        told.starts_with(&["pane-created", "layout-changed"]) && told.contains(&"pane-focused"),
        "{told:?}"
    );
    // Another, in front; the first focused comes in front again.
    let d = workspace
        .float_pane(
            tab,
            pane("sleep 30"),
            FloatingFrame::new(0.1, 0.1, 0.3, 0.3),
        )
        .unwrap();
    assert!(workspace.focus_pane(c));
    let order: Vec<PaneId> = workspace
        .tab(tab)
        .unwrap()
        .floating()
        .iter()
        .map(|floating| floating.pane)
        .collect();
    assert_eq!(order, [d, c]);
    // Hidden together: the layout's pane that had the keyboard takes it
    // back, and the panes that show are the layout's.
    assert!(workspace.set_floating_shown(tab, false));
    let shown = workspace.tab(tab).unwrap();
    assert_eq!(shown.active_pane(), a);
    assert_eq!(shown.shown_panes(), [a, b]);
    // A floating pane focused shows them again.
    assert!(workspace.focus_pane(d));
    assert!(workspace.tab(tab).unwrap().floating_shown());
    // Moved within the tab's room, and no zoom of one.
    assert!(workspace.move_floating(d, FloatingFrame::new(0.9, -1.0, 0.5, f64::NAN)));
    let frame = workspace.tab(tab).unwrap().floating()[1].frame;
    assert_eq!(
        (frame.x(), frame.y(), frame.width(), frame.height()),
        (0.5, 0.0, 0.5, LEAST_SHARE)
    );
    assert!(!workspace.zoom(tab, Some(d)));
    // Closed, the keyboard to the one in front of those left.
    assert!(workspace.close_pane(d));
    assert_eq!(workspace.tab(tab).unwrap().active_pane(), c);
    // The layout's last pane closed: the floating pane takes its place, and
    // the tab stays.
    assert!(workspace.close_pane(a));
    assert!(workspace.close_pane(b));
    let shown = workspace.tab(tab).unwrap();
    assert_eq!(shown.layout().panes(), [c]);
    assert!(shown.floating().is_empty());
    assert_eq!(shown.active_pane(), c);
    // A floating pane moved out to a window takes no tab along.
    let e = workspace
        .float_pane(tab, pane("sleep 30"), FloatingFrame::centered(0.4, 0.4))
        .unwrap();
    let out = workspace.pane_to_new_window(e).unwrap();
    assert_ne!(out, window);
    assert_eq!(workspace.tab(tab).unwrap().panes(), [c]);
}

#[test]
fn a_pane_s_gateway_lasts_while_its_program_runs_tmux_s_control_mode() {
    let mut workspace = Workspace::new();
    // A control mode that names its session, then whose client was
    // killed, as no `%exit` comes.
    let window = workspace.open_window(pane(
        "printf '\\033P1000p%%begin 1 1 0\\r\\n%%end 1 1 0\\r\\n%%session-changed $3 work\\r\\n'; exec sleep 60",
    ));
    let id = workspace.active_pane(window).unwrap();
    workspace.take_events();
    collect_while_not(&mut workspace, |workspace| {
        workspace
            .pane(id)
            .and_then(Pane::gateway)
            .and_then(Gateway::session)
            == Some("work")
    });
    // The pane's keys detach the client, which tmux would end.
    let pane = workspace.pane_mut(id).unwrap();
    assert!(pane.detach_tmux());
    assert!(pane.gateway().is_some_and(Gateway::detaching));
    // Its end of Lokyr's side.
    assert!(pane.end_control_mode());
    let events = collect_while_not(&mut workspace, |workspace| {
        workspace.pane(id).and_then(Pane::gateway).is_none()
    });
    assert!(events.contains(&Event::Gateway(id)), "{events:?}");
    assert!(!workspace.pane_mut(id).unwrap().detach_tmux());
    assert!(!workspace.pane_mut(id).unwrap().end_control_mode());
}

#[test]
fn a_pane_tells_when_its_animated_image_has_another_frame_but_while_its_screen_is_held() {
    let hour = Duration::from_secs(3600);
    // An image of two pixels, an hour each; then, of a line, updates begun
    // again and again, which each hold the screen until its deadline.
    let mut pane = pane(concat!(
        "printf '\\033_Ga=T,i=1,q=2,f=24,s=1,v=1;/wAA\\033\\\\'; ",
        "printf '\\033_Ga=f,i=1,q=2,f=24,s=1,v=1,z=3600000;AP8A\\033\\\\'; ",
        "printf '\\033_Ga=a,i=1,q=2,r=1,z=3600000,s=3\\033\\\\'; ",
        "read line; while :; do printf '\\033[?2026h'; sleep 0.05; done",
    ));
    let start = Instant::now();
    let next = |what: &str| {
        assert!(start.elapsed() < Duration::from_secs(20), "{what}");
        std::thread::sleep(Duration::from_millis(5));
    };
    while pane.images_due().is_none() {
        next("no frame due");
        pane.update();
    }
    let due = pane.images_due().expect("a frame due");
    assert!(due > Instant::now() && due <= Instant::now() + hour);
    // Its own time stays as the screen changes no more.
    assert!(!pane.update());
    assert_eq!(pane.images_due(), Some(due));
    pane.send_text("\n");
    let held = |pane: &Pane| {
        let terminal = pane.terminal().expect("a session");
        let updates = terminal.synchronized_updates();
        terminal.synchronized_output().then_some(updates)
    };
    loop {
        next("no update holds the screen");
        let before = held(&pane);
        pane.update();
        // One that ended meanwhile let the screen show.
        if before.is_some() && before == held(&pane) {
            break;
        }
    }
    assert_eq!(pane.images_due(), None);
}
