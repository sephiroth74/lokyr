//! The acts on tmux's tabs and panes, of the commands that tmux reads, and
//! of what shows as tmux then tells it.

use lokyr_tmux::{Notification, SessionId};

use super::super::tests::{Tmux, attached, layout, show, titles, tmux_window, told};
use super::*;
use crate::workspace::{Edge, Ratio};

/// The session of [`attached`], its tmux window, its tabs `editor`, of
/// `%0` and `%1` side by side, zoomed on `%1`, and `logs`, of `%2`, the
/// current one.
struct Session {
    workspace: Workspace,
    gateway: PaneId,
    tmux: Tmux,
    window: WindowId,
    editor: TabId,
    logs: TabId,
}

impl Session {
    fn new() -> Self {
        let (mut workspace, gateway, mut tmux) = attached();
        let window = tmux_window(&workspace, gateway).unwrap();
        let (id, tabs) = (window.id(), window.tabs().to_vec());
        // What the attach sent, as the sizes, is not the acts'.
        tmux.acts(&mut workspace);
        Self {
            workspace,
            gateway,
            tmux,
            window: id,
            editor: tabs[0],
            logs: tabs[1],
        }
    }

    /// The pane of tab `tab` at `index` of its panes.
    fn pane(&self, tab: TabId, index: usize) -> PaneId {
        self.workspace.tab(tab).unwrap().layout().panes()[index]
    }

    /// The commands sent since the last call.
    fn acts(&mut self) -> Vec<String> {
        self.tmux.acts(&mut self.workspace)
    }

    /// Tells `events`.
    fn tell(&mut self, events: &[lokyr_session::ControlEvent]) {
        self.tmux.tell(&mut self.workspace, events);
    }

    fn show(&mut self) {
        show(&mut self.workspace, self.gateway);
    }
}

fn lines(commands: &[Command]) -> Vec<String> {
    commands
        .iter()
        .map(|command| command.line().to_owned())
        .collect()
}

#[test]
fn a_new_tab_is_a_new_window_beside_its_place_of_the_ids_lokyr_gave() {
    let mut session = Session::new();
    let start = Start {
        folder: Some("/tmp/a b".to_owned()),
        beside: true,
        environment: vec![("NAME".to_owned(), "value".to_owned())],
    };
    // Past the tabs: after the last window.
    let (tab, pane) = (TabId::new(), PaneId::new());
    let window = session.window;
    assert_eq!(
        session
            .workspace
            .tmux_new_tab(window, 2, (tab, pane), &start),
        Routed::Tmux
    );
    let new = Command::new_window_beside(tmux::WindowId(1), false, &start).unwrap();
    assert_eq!(session.acts(), lines(&[new]));
    // Before the first tab: before its window; between two, after the
    // window before, whose pane's folder it takes.
    let other = (TabId::new(), PaneId::new());
    session.workspace.tmux_new_tab(window, 0, other, &start);
    let between = (TabId::new(), PaneId::new());
    session.workspace.tmux_new_tab(window, 1, between, &start);
    let before = Command::new_window_beside(tmux::WindowId(0), true, &start).unwrap();
    let after = Command::new_window_beside(tmux::WindowId(0), false, &start).unwrap();
    assert_eq!(session.acts(), lines(&[before, after]));
    // tmux makes the first one, which shows of Lokyr's ids.
    let tag = session
        .tmux
        .tag_of(&mut session.workspace, "new-window -a -t @1");
    session.tmux.reply(&mut session.workspace, tag, &["@2 %3"]);
    session.tell(&[
        told(Notification::SessionWindowChanged {
            session: SessionId(0),
            window: tmux::WindowId(2),
        }),
        told(Notification::WindowAdd {
            window: tmux::WindowId(2),
        }),
    ]);
    session.tmux.list(
        &mut session.workspace,
        &[
            format!(
                "@0 0 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 1 0 80 24 {} logs", layout("80x24,0,0,2")),
            format!("@2 2 1 80 24 {} zsh", layout("80x24,0,0,3")),
        ],
        &["@0 %0 0 1", "@0 %1 1 1", "@1 %2 1 0", "@2 %3 1 0"],
    );
    session.show();
    // The listing that the new window asked for, not an act.
    session.acts();
    let shown = tmux_window(&session.workspace, session.gateway).unwrap();
    assert_eq!(shown.tabs()[2], tab);
    assert_eq!(shown.active_tab(), tab);
    assert_eq!(session.pane(tab, 0), pane);
    assert_eq!(
        titles(&session.workspace, session.gateway),
        ["editor", "logs", "zsh"]
    );
    // A window of Lokyr's own takes its new tab itself.
    let own = session
        .workspace
        .tab(session.workspace.tab_of(session.gateway).unwrap());
    let own = own.unwrap().window();
    assert_eq!(
        session
            .workspace
            .tmux_new_tab(own, 0, (TabId::new(), PaneId::new()), &start),
        Routed::Lokyr
    );
    assert_eq!(session.acts(), Vec::<String>::new());
}

#[test]
fn a_split_is_a_split_window_its_new_pane_of_the_id_lokyr_gave() {
    let mut session = Session::new();
    let logs = session.pane(session.logs, 0);
    let new = PaneId::new();
    let start = Start {
        folder: None,
        beside: true,
        environment: Vec::new(),
    };
    assert_eq!(
        session
            .workspace
            .tmux_split(logs, Direction::Vertical, Side::Second, new, &start),
        Routed::Tmux
    );
    let split =
        Command::split_window_beside(tmux::PaneId(2), tmux::Direction::Vertical, false, &start)
            .unwrap();
    assert_eq!(session.acts(), lines(&[split]));
    // Left of it: `-b`, side by side.
    session.workspace.tmux_split(
        logs,
        Direction::Horizontal,
        Side::First,
        PaneId::new(),
        &start,
    );
    let left =
        Command::split_window_beside(tmux::PaneId(2), tmux::Direction::Horizontal, true, &start)
            .unwrap();
    assert_eq!(session.acts(), lines(&[left]));
    // tmux makes the first, below.
    let tag = session
        .tmux
        .tag_of(&mut session.workspace, "split-window -v");
    session.tmux.reply(&mut session.workspace, tag, &["%3"]);
    let below = tmux::Layout::parse(&layout("80x24,0,0[80x12,0,0,2,80x11,0,13,3]")).unwrap();
    session.tell(&[
        told(Notification::WindowPaneChanged {
            window: tmux::WindowId(1),
            pane: tmux::PaneId(3),
        }),
        told(Notification::LayoutChange {
            window: tmux::WindowId(1),
            layout: below.clone(),
            visible: Some(below),
            flags: "*".to_owned(),
        }),
    ]);
    session.show();
    assert_eq!(
        session
            .workspace
            .tab(session.logs)
            .unwrap()
            .layout()
            .panes(),
        [logs, new]
    );
    // A pane of Lokyr's own splits itself.
    assert_eq!(
        session.workspace.tmux_split(
            session.gateway,
            Direction::Vertical,
            Side::Second,
            PaneId::new(),
            &start
        ),
        Routed::Lokyr
    );
    assert_eq!(session.acts(), Vec::<String>::new());
}

#[test]
fn closing_kills_tmux_s_pane_or_window_and_lokyr_s_own_stay_lokyr_s() {
    let mut session = Session::new();
    let left = session.pane(session.editor, 0);
    assert_eq!(session.workspace.tmux_close_pane(left), Routed::Tmux);
    let logs = session.logs;
    assert_eq!(session.workspace.tmux_close_tab(logs), Routed::Tmux);
    assert_eq!(
        session.acts(),
        lines(&[
            Command::kill_pane(tmux::PaneId(0)),
            Command::kill_window(tmux::WindowId(1))
        ])
    );
    // Nothing closes until tmux tells it.
    assert!(session.workspace.pane(left).is_some());
    assert!(session.workspace.tab(logs).is_some());
    let own = session.workspace.tab_of(session.gateway).unwrap();
    assert_eq!(
        session.workspace.tmux_close_pane(session.gateway),
        Routed::Lokyr
    );
    assert_eq!(session.workspace.tmux_close_tab(own), Routed::Lokyr);
    assert_eq!(session.acts(), Vec::<String>::new());
    // tmux's window closed goes once a listing finds it no more.
    session.tell(&[told(Notification::WindowClose {
        window: tmux::WindowId(1),
    })]);
    session.show();
    assert!(session.workspace.tab(logs).is_some(), "listing under way");
    session.tmux.list(
        &mut session.workspace,
        &[format!(
            "@0 0 1 80 24 {} editor",
            layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
        )],
        &["@0 %0 0 1", "@0 %1 1 1"],
    );
    session.show();
    assert!(session.workspace.tab(logs).is_none());
    assert_eq!(titles(&session.workspace, session.gateway), ["editor"]);
}

#[test]
fn the_keyboard_and_the_tab_shown_are_told_where_tmux_has_them_not() {
    let mut session = Session::new();
    let (left, right) = (
        session.pane(session.editor, 0),
        session.pane(session.editor, 1),
    );
    // %1 has the editor's keyboard, @1 is current.
    session.workspace.tell_tmux_focus(right);
    session.workspace.tell_tmux_tab(session.logs);
    assert_eq!(session.acts(), Vec::<String>::new());
    session.workspace.tell_tmux_focus(left);
    session.workspace.tell_tmux_tab(session.editor);
    assert_eq!(
        session.acts(),
        lines(&[
            Command::select_pane(tmux::PaneId(0)),
            Command::select_window(tmux::WindowId(0))
        ])
    );
    // Lokyr's own tell tmux nothing.
    let own = session.workspace.tab_of(session.gateway).unwrap();
    session.workspace.tell_tmux_focus(session.gateway);
    session.workspace.tell_tmux_tab(own);
    assert_eq!(session.acts(), Vec::<String>::new());
}

#[test]
fn a_rename_names_tmux_s_window_and_none_its_program_again() {
    let mut session = Session::new();
    let editor = session.editor;
    assert_eq!(
        session.workspace.tmux_rename(editor, Some("it's vim")),
        Routed::Tmux
    );
    assert_eq!(session.workspace.tmux_rename(editor, None), Routed::Tmux);
    assert_eq!(
        session.workspace.tmux_rename(editor, Some("bell\u{7}")),
        Routed::Refused
    );
    assert_eq!(
        session.acts(),
        lines(&[
            Command::rename_window(tmux::WindowId(0), "it's vim").unwrap(),
            Command::automatic_rename(tmux::WindowId(0))
        ])
    );
    // The title shows as tmux tells it.
    assert_eq!(
        titles(&session.workspace, session.gateway),
        ["editor", "logs"]
    );
    session.tell(&[told(Notification::WindowRenamed {
        window: tmux::WindowId(0),
        name: "it's vim".to_owned(),
    })]);
    session.show();
    assert_eq!(
        titles(&session.workspace, session.gateway),
        ["it's vim", "logs"]
    );
}

#[test]
fn a_zoom_is_tmux_s_of_the_pane_wanted_ending_the_zoom_that_shows() {
    let mut session = Session::new();
    let (editor, logs) = (session.editor, session.logs);
    let (left, right) = (session.pane(editor, 0), session.pane(editor, 1));
    // The editor zoomed on %1: as asked, nothing to do.
    assert_eq!(
        session.workspace.tmux_zoom(editor, Some(right)),
        Routed::Tmux
    );
    assert_eq!(session.acts(), Vec::<String>::new());
    // Another pane: the zoom ends, then that pane zooms.
    session.workspace.tmux_zoom(editor, Some(left));
    assert_eq!(
        session.acts(),
        lines(&[
            Command::zoom_pane(tmux::PaneId(1)),
            Command::zoom_pane(tmux::PaneId(0))
        ])
    );
    // None: the zoom ends.
    session.workspace.tmux_zoom(editor, None);
    assert_eq!(
        session.acts(),
        lines(&[Command::zoom_pane(tmux::PaneId(1))])
    );
    // The logs not zoomed: its pane zooms, and none asks nothing.
    let pane = session.pane(logs, 0);
    session.workspace.tmux_zoom(logs, Some(pane));
    session.workspace.tmux_zoom(logs, None);
    assert_eq!(
        session.acts(),
        lines(&[Command::zoom_pane(tmux::PaneId(2))])
    );
    // A pane of another window zooms not in this one.
    assert_eq!(
        session.workspace.tmux_zoom(editor, Some(pane)),
        Routed::Refused
    );
    assert_eq!(session.acts(), Vec::<String>::new());
}

#[test]
fn a_swap_is_tmux_s_the_keyboard_staying_on_its_pane() {
    let mut session = Session::new();
    let editor = session.editor;
    let (left, right) = (session.pane(editor, 0), session.pane(editor, 1));
    assert!(session.workspace.swap_panes(left, right));
    assert_eq!(
        session.acts(),
        lines(&[
            Command::swap_pane(tmux::PaneId(0), tmux::PaneId(1)),
            Command::select_pane(tmux::PaneId(1))
        ])
    );
    // Lokyr's layout is tmux's, which tells the swap.
    assert_eq!(
        session.workspace.tab(editor).unwrap().layout().panes(),
        [left, right]
    );
    let swapped = tmux::Layout::parse(&layout("80x24,0,0{40x24,0,0,1,39x24,41,0,0}")).unwrap();
    session.tell(&[told(Notification::LayoutChange {
        window: tmux::WindowId(0),
        layout: swapped.clone(),
        visible: Some(swapped),
        flags: "*Z".to_owned(),
    })]);
    session.show();
    assert_eq!(
        session.workspace.tab(editor).unwrap().layout().panes(),
        [right, left]
    );
    // Panes of two windows swap not.
    let logs = session.pane(session.logs, 0);
    assert!(!session.workspace.swap_panes(left, logs));
    assert_eq!(session.acts(), Vec::<String>::new());
}

#[test]
fn a_divider_moved_resizes_tmux_s_pane_of_its_cells() {
    let mut session = Session::new();
    let editor = session.editor;
    // 79 columns past the divider, a quarter of them.
    assert!(
        session
            .workspace
            .set_ratio(editor, &[], Some(Ratio::new(0.25)))
    );
    assert_eq!(
        session.acts(),
        lines(&[Command::resize_pane_width(tmux::PaneId(0), 20)])
    );
    // The layout stays tmux's until tmux tells it.
    let ratio = |session: &Session| {
        session
            .workspace
            .tab(editor)
            .unwrap()
            .layout()
            .share()
            .unwrap()
    };
    assert!((ratio(&session) - 0.5).abs() < 0.02);
    // Half of it, as it is: nothing to do.
    assert!(session.workspace.set_ratio(editor, &[], Some(Ratio::HALF)));
    assert_eq!(session.acts(), Vec::<String>::new());
    // Of a column within a row: the column's divider, by rows.
    let nested = tmux::Layout::parse(&layout(
        "80x24,0,0{40x24,0,0,2,39x24,41,0[39x12,41,0,3,39x11,41,13,4]}",
    ))
    .unwrap();
    session.tell(&[told(Notification::LayoutChange {
        window: tmux::WindowId(1),
        layout: nested.clone(),
        visible: Some(nested),
        flags: "*".to_owned(),
    })]);
    session.show();
    session.acts();
    let logs = session.logs;
    assert!(
        session
            .workspace
            .set_ratio(logs, &[Side::Second], Some(Ratio::new(0.25)))
    );
    // 23 rows past the divider, a quarter of them.
    assert_eq!(
        session.acts(),
        lines(&[Command::resize_pane_height(tmux::PaneId(3), 6)])
    );
}

#[test]
fn a_small_pane_keeps_its_rows_as_another_divider_moves_and_its_own_from_its_place() {
    let mut session = Session::new();
    // The logs' window of a column at the right: a pane of a row over one
    // of 46, a share of the column's room below a twentieth.
    let small = tmux::Layout::parse(&layout(
        "80x48,0,0{40x48,0,0,2,39x48,41,0[39x1,41,0,3,39x46,41,2,4]}",
    ))
    .unwrap();
    session.tell(&[told(Notification::LayoutChange {
        window: tmux::WindowId(1),
        layout: small.clone(),
        visible: Some(small),
        flags: "*".to_owned(),
    })]);
    session.show();
    session.acts();
    let logs = session.logs;
    let share = |session: &Session, path: &[Side]| {
        session
            .workspace
            .tab(logs)
            .unwrap()
            .layout()
            .at(path)
            .and_then(Layout::share)
            .unwrap()
    };
    // The column's divider where tmux has it, not a twentieth down.
    assert!((share(&session, &[Side::Second]) - 1.0 / 47.0).abs() < 1e-4);
    // Another divider's drag: the column wider, its pane of a row still
    // of a row.
    assert!(
        session
            .workspace
            .set_ratio(logs, &[], Some(Ratio::of_cells(0.25)))
    );
    assert_eq!(
        session.acts(),
        lines(&[
            Command::resize_pane_width(tmux::PaneId(2), 20),
            Command::resize_pane_height(tmux::PaneId(3), 1),
        ])
    );
    // The keys' resize of the pane at the left, alike.
    let left = session.pane(logs, 0);
    assert!(session.workspace.resize_pane(left, Edge::Right, 0.1));
    assert_eq!(
        session.acts(),
        lines(&[
            Command::resize_pane_width(tmux::PaneId(2), 48),
            Command::resize_pane_height(tmux::PaneId(3), 1),
        ])
    );
    // Its own divider's drag from its place: a row down, a row more; up
    // past its least, a row still, as tmux keeps it.
    let from = share(&session, &[Side::Second]);
    assert!(session.workspace.set_ratio(
        logs,
        &[Side::Second],
        Some(Ratio::of_cells(from + 1.0 / 47.0))
    ));
    assert_eq!(
        session.acts(),
        lines(&[Command::resize_pane_height(tmux::PaneId(3), 2)])
    );
    assert!(session.workspace.set_ratio(
        logs,
        &[Side::Second],
        Some(Ratio::of_cells(from - 1.0 / 47.0))
    ));
    assert_eq!(session.acts(), Vec::<String>::new());
    // The keys' resize of the small pane, a row up: a row still.
    let small = session.pane(logs, 1);
    assert!(
        session
            .workspace
            .resize_pane(small, Edge::Bottom, -1.0 / 47.0)
    );
    assert_eq!(session.acts(), Vec::<String>::new());
}

#[test]
fn a_tab_moves_within_tmux_s_window_and_not_out_of_it_nor_in() {
    let mut session = Session::new();
    let (window, editor, logs) = (session.window, session.editor, session.logs);
    // The logs first: before the editor's window, the current one staying
    // so.
    assert_eq!(
        session.workspace.tmux_move_tab(logs, window, 0),
        Routed::Tmux
    );
    // The editor last: after the logs', not the current one.
    assert_eq!(
        session.workspace.tmux_move_tab(editor, window, 1),
        Routed::Tmux
    );
    assert_eq!(
        session.acts(),
        [
            "move-window -b -s @1 -t @0",
            "move-window -d -a -s @0 -t @1"
        ]
    );
    // Out of tmux's window, to another or one of its own, refused.
    let own = session.workspace.tab_of(session.gateway).unwrap();
    let other = session.workspace.tab(own).unwrap().window();
    assert_eq!(
        session.workspace.tmux_move_tab(logs, other, 0),
        Routed::Refused
    );
    assert!(session.workspace.tmux_keeps_tab(logs, None));
    assert!(!session.workspace.tmux_keeps_tab(logs, Some(window)));
    // Lokyr's tab into tmux's window, refused; into its own, Lokyr's.
    assert_eq!(
        session.workspace.tmux_move_tab(own, window, 0),
        Routed::Refused
    );
    assert!(!session.workspace.tmux_keeps_tab(own, None));
    assert_eq!(
        session.workspace.tmux_move_tab(own, other, 0),
        Routed::Lokyr
    );
    // Panes alike, and a tab into a pane of either.
    let left = session.pane(editor, 0);
    assert!(session.workspace.tmux_keeps_pane(left, None));
    assert!(session.workspace.tmux_keeps_pane(left, Some(other)));
    assert!(!session.workspace.tmux_keeps_pane(left, Some(window)));
    assert!(
        session
            .workspace
            .tmux_keeps_pane(session.gateway, Some(window))
    );
    assert!(!session.workspace.tmux_keeps_pane(session.gateway, None));
    assert!(session.workspace.tmux_keeps_tab_from_pane(logs, left));
    assert!(session.workspace.tmux_keeps_tab_from_pane(own, left));
    assert!(
        session
            .workspace
            .tmux_keeps_tab_from_pane(logs, session.gateway)
    );
    assert_eq!(session.acts(), Vec::<String>::new());
    // tmux tells a window that moves as added, then closed; its tab stays.
    session.tell(&[
        told(Notification::WindowAdd {
            window: tmux::WindowId(1),
        }),
        told(Notification::WindowClose {
            window: tmux::WindowId(1),
        }),
    ]);
    session.tmux.list(
        &mut session.workspace,
        &[
            format!("@1 0 1 80 24 {} logs", layout("80x24,0,0,2")),
            format!(
                "@0 1 0 80 24 {} editor",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
        ],
        &["@1 %2 1 0", "@0 %0 0 1", "@0 %1 1 1"],
    );
    session.show();
    let shown = tmux_window(&session.workspace, session.gateway).unwrap();
    assert_eq!(shown.tabs(), [logs, editor]);
}

#[test]
fn a_pane_to_a_new_tab_is_tmux_s_break_pane_keeping_lokyr_s_pane() {
    let mut session = Session::new();
    let (window, editor) = (session.window, session.editor);
    let (left, right) = (session.pane(editor, 0), session.pane(editor, 1));
    assert_eq!(
        session.workspace.tmux_pane_to_new_tab(left, window),
        Routed::Tmux
    );
    assert_eq!(
        session.acts(),
        lines(&[Command::break_pane(tmux::PaneId(0), tmux::WindowId(0))])
    );
    // tmux 3.8a's order: the reply, the old window's pane and layout, the
    // new window, which becomes current.
    let tag = session.tmux.tag_of(&mut session.workspace, "break-pane");
    session.tmux.reply(&mut session.workspace, tag, &["@2 %0"]);
    let one = tmux::Layout::parse(&layout("80x24,0,0,1")).unwrap();
    session.tell(&[
        told(Notification::WindowPaneChanged {
            window: tmux::WindowId(0),
            pane: tmux::PaneId(1),
        }),
        told(Notification::LayoutChange {
            window: tmux::WindowId(0),
            layout: one.clone(),
            visible: Some(one),
            flags: "*".to_owned(),
        }),
        told(Notification::WindowAdd {
            window: tmux::WindowId(2),
        }),
        told(Notification::SessionWindowChanged {
            session: SessionId(0),
            window: tmux::WindowId(2),
        }),
    ]);
    // Nothing shows of the old window without the pane until the new
    // window is known.
    session.show();
    assert_eq!(
        session.workspace.tab(editor).unwrap().layout().panes(),
        [left, right]
    );
    session.tmux.list(
        &mut session.workspace,
        &[
            format!("@0 0 0 80 24 {} editor", layout("80x24,0,0,1")),
            format!("@2 1 1 80 24 {} zsh", layout("80x24,0,0,0")),
            format!("@1 2 0 80 24 {} logs", layout("80x24,0,0,2")),
        ],
        &["@0 %1 1 0", "@2 %0 1 0", "@1 %2 1 0"],
    );
    session.show();
    // The listing that the new window asked for, not an act.
    session.acts();
    assert_eq!(
        titles(&session.workspace, session.gateway),
        ["editor", "zsh", "logs"]
    );
    assert_eq!(
        session.workspace.tab(editor).unwrap().layout().panes(),
        [right]
    );
    // The pane moved, the same, its tab the new window's, which shows of
    // the pane's keyboard.
    let tab = session.workspace.tab_of(left).unwrap();
    assert_ne!(tab, editor);
    let shown = tmux_window(&session.workspace, session.gateway).unwrap();
    assert_eq!(shown.tabs()[1], tab);
    assert_eq!(shown.active_tab(), tab);
    assert_eq!(session.workspace.active_pane(window), Some(left));
    // To another window, refused.
    let own = session.workspace.tab_of(session.gateway).unwrap();
    let other = session.workspace.tab(own).unwrap().window();
    assert_eq!(
        session.workspace.tmux_pane_to_new_tab(right, other),
        Routed::Refused
    );
    assert_eq!(session.acts(), Vec::<String>::new());
}

#[test]
fn a_tmux_pane_s_program_is_tmux_s_a_shell_none() {
    let mut session = Session::new();
    let logs = session.pane(session.logs, 0);
    assert_eq!(session.workspace.running(logs), None);
    let program = |value: &str| {
        told(Notification::SubscriptionChanged {
            name: tmux::PROGRAMS.to_owned(),
            session: SessionId(0),
            window: Some(tmux::WindowId(1)),
            pane: Some(tmux::PaneId(2)),
            value: value.to_owned(),
        })
    };
    session.tell(&[program("vim")]);
    assert_eq!(session.workspace.running(logs).as_deref(), Some("vim"));
    session.tell(&[program("zsh")]);
    assert_eq!(session.workspace.running(logs), None);
    session.tell(&[program("")]);
    assert_eq!(session.workspace.running(logs), None);
}
