//! tmux's windows shown as tabs, of a pane in a real control mode, whose
//! tmux reads its commands into nothing, and of what tmux would tell.

use std::time::{Duration, Instant};

use lokyr_pty::Program;
use lokyr_session::ControlEvent;
use lokyr_tmux::{Event, Guard, Notification, Reply, SessionId};
use lokyr_vt_core::terminal::Colors;

use super::*;
use crate::l10n::Texts;
use crate::workspace::{Environment, FloatingFrame, Settings};

fn grid() -> Grid {
    Grid {
        columns: 80,
        rows: 24,
        cell_width: 8,
        cell_height: 16,
    }
}

/// A layout's text of `body`, its checksum first.
fn layout(body: &str) -> String {
    format!("{:04x},{body}", tmux::checksum(body.as_bytes()))
}

/// A workspace of a window of a pane in tmux's control mode, and that pane.
fn gateway() -> (Workspace, PaneId) {
    let program = Program::command(
        "/bin/sh",
        [
            "-c",
            r"stty -echo; printf '\033P1000p'; exec cat >/dev/null",
        ],
    );
    let pane = Pane::spawn(
        &program,
        &Environment::default(),
        &Settings::default(),
        grid(),
        &Colors::default(),
        &Texts::new("en", &crate::l10n::KERNEL),
        || {},
    );
    let id = pane.id();
    let mut workspace = Workspace::new();
    workspace.open_window(pane);
    let start = Instant::now();
    while workspace.pane(id).unwrap().gateway().is_none() {
        assert!(start.elapsed() < Duration::from_secs(10), "no control mode");
        workspace.collect(&[id], Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    workspace.take_events();
    (workspace, id)
}

/// What tmux tells the gateway, its commands of the tags that follow.
struct Tmux {
    gateway: PaneId,
    tags: u64,
}

impl Tmux {
    /// Tells `events`.
    fn tell(&mut self, workspace: &mut Workspace, events: &[ControlEvent]) {
        let pane = workspace.panes.get_mut(&self.gateway).unwrap();
        let tags = &mut self.tags;
        super::super::gateway::take(
            &mut pane.gateway,
            &mut |_| {
                *tags += 1;
                Some(*tags - 1)
            },
            events,
        );
    }

    /// Answers the last listing of `windows` and `panes`, as tmux 3.8a
    /// writes them.
    fn list(&mut self, workspace: &mut Workspace, windows: &[String], panes: &[&str]) {
        let reply = |tag: u64, lines: Vec<Vec<u8>>| {
            ControlEvent::Told(Event::Reply {
                tag,
                reply: Reply {
                    guard: Guard {
                        time: 1,
                        number: tag,
                        flags: 1,
                    },
                    failed: false,
                    lines,
                    cut: false,
                },
            })
        };
        let events = [
            reply(
                self.tags - 2,
                windows
                    .iter()
                    .map(|line| line.as_bytes().to_vec())
                    .collect(),
            ),
            reply(
                self.tags - 1,
                panes.iter().map(|line| line.as_bytes().to_vec()).collect(),
            ),
        ];
        self.tell(workspace, &events);
    }
}

fn told(notification: Notification) -> ControlEvent {
    ControlEvent::Told(Event::Notification(notification))
}

/// Shows what tmux told, each pane of no PTY.
fn show(workspace: &mut Workspace, gateway: PaneId) {
    let texts = Texts::new("en", &crate::l10n::KERNEL);
    workspace.show_tmux(gateway, &mut |grid, input| {
        Pane::of_source(
            PaneId::new(),
            &Environment::default(),
            &Settings::default(),
            grid,
            &Colors::default(),
            &texts,
            input,
            |_| {},
            || {},
        )
    });
}

/// The window of tmux's tabs.
fn tmux_window(workspace: &Workspace, gateway: PaneId) -> Option<&super::super::Window> {
    let of_gateway = workspace.tab(workspace.tab_of(gateway)?)?.window();
    workspace.windows().find(|window| window.id() != of_gateway)
}

/// The titles of the tabs of tmux's window.
fn titles(workspace: &Workspace, gateway: PaneId) -> Vec<String> {
    tmux_window(workspace, gateway).map_or_else(Vec::new, |window| {
        window
            .tabs()
            .iter()
            .map(|&tab| workspace.tab(tab).unwrap().label().to_owned())
            .collect()
    })
}

/// A session of two windows: `editor` of two panes side by side, zoomed,
/// and `logs`, the current one, of one.
fn attached() -> (Workspace, PaneId, Tmux) {
    let (mut workspace, gateway) = gateway();
    let mut tmux = Tmux { gateway, tags: 0 };
    tmux.tell(
        &mut workspace,
        &[told(Notification::SessionChanged {
            session: SessionId(0),
            name: "work".to_owned(),
        })],
    );
    assert_eq!(tmux.tags, 2, "a listing of the windows and their panes");
    tmux.list(
        &mut workspace,
        &[
            format!(
                "@0 0 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 1 1 80 24 {} logs", layout("80x24,0,0,2")),
        ],
        &["@0 %0 0 1", "@0 %1 1 1", "@1 %2 1 0"],
    );
    show(&mut workspace, gateway);
    (workspace, gateway, tmux)
}

/// A workspace of a gateway attached to the session of [`attached`], and
/// the window of tmux's tabs, for the other modules' tests.
pub(crate) fn tmux_tabs() -> (Workspace, super::super::WindowId) {
    let (workspace, gateway, _) = attached();
    let window = tmux_window(&workspace, gateway).unwrap().id();
    (workspace, window)
}

#[test]
fn a_tab_of_tmux_s_tells_its_panes_sizes_the_zoomed_one_the_window_s() {
    let (workspace, gateway, _) = attached();
    let tabs = tmux_window(&workspace, gateway).unwrap().tabs().to_vec();
    let editor = workspace.tmux_tab(tabs[0]).expect("tmux's tab");
    assert_eq!(
        (editor.gateway, editor.window),
        (gateway, tmux::WindowId(0))
    );
    let panes = workspace.tab(tabs[0]).unwrap().layout().panes();
    assert_eq!(
        editor.sizes,
        BTreeMap::from([(panes[0], (40, 24)), (panes[1], (80, 24))])
    );
    let logs = workspace.tmux_tab(tabs[1]).expect("tmux's tab");
    assert_eq!(logs.window, tmux::WindowId(1));
    assert_eq!(logs.sizes.values().collect::<Vec<_>>(), [&(80, 24)]);
    // The gateway's own tab shows none of tmux's windows.
    assert_eq!(workspace.tmux_tab(workspace.tab_of(gateway).unwrap()), None);
}

#[test]
fn a_tmux_pane_s_grid_places_it_alone_its_size_tmux_s() {
    let (mut workspace, gateway, _) = attached();
    let tabs = tmux_window(&workspace, gateway).unwrap().tabs().to_vec();
    let pane = workspace.tab(tabs[1]).unwrap().layout().first_pane();
    let pane = workspace.pane_mut(pane).unwrap();
    let wider = Grid {
        columns: 100,
        ..grid()
    };
    // Taken at once, its program told nothing, its terminal resized of no
    // pace.
    let now = Instant::now();
    assert_eq!(pane.resize(wider, now), None);
    assert_eq!(pane.grid(), wider);
    assert_eq!(pane.told().columns, 80);
    assert_eq!(pane.pace(now + Duration::from_secs(1)), None);
    assert_eq!(pane.answer_due(), None);
}

#[test]
fn an_attach_opens_a_window_of_a_tab_each_window_of_its_splits() {
    let (workspace, gateway, _) = attached();
    let window = tmux_window(&workspace, gateway).expect("tmux's window");
    assert_eq!(titles(&workspace, gateway), ["editor", "logs"]);
    // The current window shows.
    let tabs = window.tabs().to_vec();
    assert_eq!(window.active_tab(), tabs[1]);
    // The first, of its two panes side by side, of tmux's shares, zoomed
    // on its active pane.
    let editor = workspace.tab(tabs[0]).unwrap();
    let Layout::Split {
        direction,
        ratio,
        first,
        second,
    } = editor.layout()
    else {
        panic!("{:?}", editor.layout());
    };
    assert_eq!(*direction, Direction::Horizontal);
    assert_eq!(*ratio, Some(Ratio::new(40.0 / 79.0)));
    let (Layout::Leaf(left), Layout::Leaf(right)) = (&**first, &**second) else {
        panic!("{:?}", editor.layout());
    };
    assert_eq!(editor.active_pane(), *right);
    assert_eq!(editor.zoomed(), Some(*right));
    // Each pane a terminal of no PTY, of its cells.
    let left = workspace.pane(*left).unwrap();
    assert!(left.runs_elsewhere());
    assert_eq!((left.grid().columns, left.grid().rows), (40, 24));
    let logs = workspace.tab(tabs[1]).unwrap();
    assert!(matches!(logs.layout(), Layout::Leaf(_)));
    // Nothing shows again of no change.
    let before = workspace.pane_ids().len();
    let (mut workspace, gateway) = (workspace, gateway);
    show(&mut workspace, gateway);
    assert_eq!(workspace.pane_ids().len(), before);
}

#[test]
fn the_tabs_follow_tmux_s_windows_their_layouts_names_and_keyboards() {
    let (mut workspace, gateway, mut tmux) = attached();
    let tabs = tmux_window(&workspace, gateway).unwrap().tabs().to_vec();
    // A window added, before the others, which a listing tells.
    tmux.tell(
        &mut workspace,
        &[told(Notification::WindowAdd {
            window: tmux::WindowId(2),
        })],
    );
    tmux.list(
        &mut workspace,
        &[
            format!("@2 0 0 80 24 {} build", layout("80x24,0,0,3")),
            format!(
                "@0 1 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 2 1 80 24 {} logs", layout("80x24,0,0,2")),
        ],
        &["@2 %3 1 0", "@0 %0 0 1", "@0 %1 1 1", "@1 %2 1 0"],
    );
    show(&mut workspace, gateway);
    assert_eq!(titles(&workspace, gateway), ["build", "editor", "logs"]);
    // The logs split, its new pane below and active; the editor renamed
    // and unzoomed; the editor current.
    let split = tmux::Layout::parse(&layout("80x24,0,0[80x12,0,0,2,80x11,0,13,4]")).unwrap();
    let editor = tmux::Layout::parse(&layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")).unwrap();
    tmux.tell(
        &mut workspace,
        &[
            told(Notification::WindowPaneChanged {
                window: tmux::WindowId(1),
                pane: tmux::PaneId(4),
            }),
            told(Notification::LayoutChange {
                window: tmux::WindowId(1),
                layout: split.clone(),
                visible: Some(split),
                flags: String::new(),
            }),
            told(Notification::WindowRenamed {
                window: tmux::WindowId(0),
                name: "vim".to_owned(),
            }),
            told(Notification::LayoutChange {
                window: tmux::WindowId(0),
                layout: editor.clone(),
                visible: Some(editor),
                flags: "*".to_owned(),
            }),
            told(Notification::SessionWindowChanged {
                session: SessionId(0),
                window: tmux::WindowId(0),
            }),
        ],
    );
    show(&mut workspace, gateway);
    assert_eq!(titles(&workspace, gateway), ["build", "vim", "logs"]);
    let window = tmux_window(&workspace, gateway).unwrap();
    assert_eq!(window.active_tab(), tabs[0]);
    assert_eq!(workspace.tab(tabs[0]).unwrap().zoomed(), None);
    let logs = workspace.tab(tabs[1]).unwrap();
    let Layout::Split {
        direction, second, ..
    } = logs.layout()
    else {
        panic!("{:?}", logs.layout());
    };
    assert_eq!(*direction, Direction::Vertical);
    assert_eq!(logs.active_pane(), second.first_pane());
    let below = workspace.pane(second.first_pane()).unwrap();
    assert_eq!((below.grid().columns, below.grid().rows), (80, 11));
    // A pane closed in tmux goes, and a window closed its tab.
    let one = tmux::Layout::parse(&layout("80x24,0,0,2")).unwrap();
    tmux.tell(
        &mut workspace,
        &[
            told(Notification::LayoutChange {
                window: tmux::WindowId(1),
                layout: one.clone(),
                visible: Some(one),
                flags: String::new(),
            }),
            told(Notification::WindowClose {
                window: tmux::WindowId(2),
            }),
        ],
    );
    let panes = workspace.pane_ids().len();
    show(&mut workspace, gateway);
    assert_eq!(titles(&workspace, gateway), ["vim", "logs"]);
    assert!(matches!(
        workspace.tab(tabs[1]).unwrap().layout(),
        Layout::Leaf(_)
    ));
    assert_eq!(workspace.pane_ids().len(), panes - 2);
}

#[test]
fn what_lokyr_closed_opens_not_again() {
    let (mut workspace, gateway, mut tmux) = attached();
    let tabs = tmux_window(&workspace, gateway).unwrap().tabs().to_vec();
    // A tab closed stays closed as its window changes.
    workspace.close_tab(tabs[1]);
    tmux.tell(
        &mut workspace,
        &[told(Notification::WindowRenamed {
            window: tmux::WindowId(1),
            name: "again".to_owned(),
        })],
    );
    show(&mut workspace, gateway);
    assert_eq!(titles(&workspace, gateway), ["editor"]);
    // The window closed, nothing opens again.
    let window = tmux_window(&workspace, gateway).unwrap().id();
    workspace.close_window(window);
    tmux.tell(
        &mut workspace,
        &[told(Notification::WindowRenamed {
            window: tmux::WindowId(0),
            name: "again".to_owned(),
        })],
    );
    show(&mut workspace, gateway);
    assert!(tmux_window(&workspace, gateway).is_none());
    assert_eq!(workspace.pane_ids(), [gateway]);
}

#[test]
fn a_listing_sent_once_the_control_mode_ended_shows_nothing() {
    let (mut workspace, gateway) = gateway();
    // Ended of Lokyr's side: no pane can take tmux's output.
    assert!(workspace.pane(gateway).unwrap().end_control_mode());
    let mut tmux = Tmux { gateway, tags: 0 };
    tmux.tell(
        &mut workspace,
        &[told(Notification::SessionChanged {
            session: SessionId(0),
            name: "work".to_owned(),
        })],
    );
    let start = Instant::now();
    while workspace
        .pane(gateway)
        .unwrap()
        .tmux_input(tmux::PaneId(0))
        .is_some()
    {
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(10));
    }
    tmux.list(
        &mut workspace,
        &[format!("@0 0 1 80 24 {} one", layout("80x24,0,0,0"))],
        &["@0 %0 1 0"],
    );
    show(&mut workspace, gateway);
    assert!(tmux_window(&workspace, gateway).is_none());
}

#[test]
fn a_new_current_window_shows_once_its_tab_opens_as_tmux_tells_it_first() {
    let (mut workspace, gateway, mut tmux) = attached();
    // tmux 3.8a tells the session's new current window before the window.
    tmux.tell(
        &mut workspace,
        &[told(Notification::SessionWindowChanged {
            session: SessionId(0),
            window: tmux::WindowId(2),
        })],
    );
    show(&mut workspace, gateway);
    tmux.tell(
        &mut workspace,
        &[told(Notification::WindowAdd {
            window: tmux::WindowId(2),
        })],
    );
    show(&mut workspace, gateway);
    tmux.list(
        &mut workspace,
        &[
            format!(
                "@0 0 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 1 0 80 24 {} logs", layout("80x24,0,0,2")),
            format!("@2 2 1 80 24 {} build", layout("80x24,0,0,3")),
        ],
        &["@0 %0 0 1", "@0 %1 1 1", "@1 %2 1 0", "@2 %3 1 0"],
    );
    show(&mut workspace, gateway);
    let window = tmux_window(&workspace, gateway).unwrap();
    let tabs = window.tabs().to_vec();
    assert_eq!(titles(&workspace, gateway), ["editor", "logs", "build"]);
    assert_eq!(window.active_tab(), tabs[2], "the new window shows");
    // A window chosen in tmux shows, and the one before again.
    for (window, tab) in [(0, tabs[0]), (2, tabs[2])] {
        tmux.tell(
            &mut workspace,
            &[told(Notification::SessionWindowChanged {
                session: SessionId(0),
                window: tmux::WindowId(window),
            })],
        );
        show(&mut workspace, gateway);
        let shown = tmux_window(&workspace, gateway).unwrap();
        assert_eq!(shown.active_tab(), tab, "@{window} shows");
    }
}

#[test]
fn a_tab_of_tmux_s_takes_no_floating_pane_nor_popup_and_its_panes_float_not() {
    let (mut workspace, gateway, _) = attached();
    let texts = Texts::new("en", &crate::l10n::KERNEL);
    let lone = || {
        Pane::of_source(
            PaneId::new(),
            &Environment::default(),
            &Settings::default(),
            grid(),
            &Colors::default(),
            &texts,
            std::io::sink(),
            |_| {},
            || {},
        )
        .0
    };
    let frame = FloatingFrame::centered(0.5, 0.5);
    let tabs = tmux_window(&workspace, gateway).unwrap().tabs().to_vec();
    let editor = tabs[0];
    assert!(workspace.is_tmux_tab(editor));
    let left = workspace.tab(editor).unwrap().layout().first_pane();
    // tmux's pane stays a split.
    assert!(!workspace.float_split_pane(left, frame));
    assert!(workspace.tab(editor).unwrap().layout().contains(left));
    // No pane floats over the tab, a popup neither.
    assert_eq!(workspace.float_pane(editor, lone(), frame), None);
    assert_eq!(workspace.open_popup(editor, lone(), frame), None);
    let now = Instant::now();
    assert_eq!(
        workspace.open_plugin_popup(editor, lone(), frame, now),
        None
    );
    assert!(workspace.tab(editor).unwrap().floating().is_empty());
    // The gateway's own tab is Lokyr's, which takes them.
    let own = workspace.tab_of(gateway).unwrap();
    assert!(!workspace.is_tmux_tab(own));
    assert!(workspace.float_pane(own, lone(), frame).is_some());
}
