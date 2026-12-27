//! tmux's windows shown as tabs, of a pane in a real control mode, whose
//! tmux reads its commands into nothing, and of what tmux would tell.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use lokyr_pty::Program;
use lokyr_session::ControlEvent;
use lokyr_tmux::{Event, Guard, Notification, Reply, SessionId};
use lokyr_vt_core::terminal::Colors;

use super::*;
use crate::l10n::Texts;
use crate::workspace::{Environment, FloatingFrame, Settings};

pub(super) fn grid() -> Grid {
    Grid {
        columns: 80,
        rows: 24,
        cell_width: 8,
        cell_height: 16,
    }
}

/// A layout's text of `body`, its checksum first.
pub(super) fn layout(body: &str) -> String {
    format!("{:04x},{body}", tmux::checksum(body.as_bytes()))
}

/// A workspace of a window of a pane in tmux's control mode, and the tmux
/// that the tests play, which reads the commands into a file, of tmux
/// 3.8a.
pub(super) fn gateway() -> (Workspace, Tmux) {
    let (mut workspace, mut tmux) = gateway_of_no_version();
    // tmux 3.8a, which Lokyr takes, and pauses the panes that it falls
    // behind; its server's socket is asked once its version came.
    let version = tmux.tag_of(&mut workspace, "display -p");
    tmux.reply(&mut workspace, version, &["3.8a"]);
    assert_eq!(
        tmux.acts(&mut workspace),
        [
            lokyr_tmux::Command::version().line(),
            lokyr_tmux::Command::pause_after(super::super::gateway::PAUSE_AFTER).line(),
            lokyr_tmux::Command::socket_path().line(),
            lokyr_tmux::Command::client_pid().line()
        ]
    );
    (workspace, tmux)
}

/// A workspace as [`gateway`]'s, whose tmux told no version yet.
fn gateway_of_no_version() -> (Workspace, Tmux) {
    static NEXT: AtomicU64 = AtomicU64::new(0);
    let file = std::env::temp_dir().join(format!(
        "lokyr-tmux-sent-{}-{}",
        std::process::id(),
        NEXT.fetch_add(1, Ordering::Relaxed)
    ));
    let program = Program::command(
        "/bin/sh",
        [
            "-c",
            r#"stty raw -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n'; exec cat >"$0""#,
            file.to_str().unwrap(),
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
    let tmux = Tmux {
        gateway: id,
        file,
        marks: 0,
        seen: 0,
    };
    (workspace, tmux)
}

/// What tmux tells the gateway, which sends its commands through its
/// session, each of the tag of its line in the file.
pub(super) struct Tmux {
    pub(super) gateway: PaneId,
    file: std::path::PathBuf,
    /// How many marks were sent, of [`Tmux::sent`].
    marks: usize,
    /// How many commands [`Tmux::acts`] gave.
    seen: usize,
}

impl Drop for Tmux {
    fn drop(&mut self) {
        let _ = std::fs::remove_file(&self.file);
    }
}

impl Tmux {
    /// A command that no test sends but to mark where the commands sent
    /// before it end.
    fn mark() -> lokyr_tmux::Command {
        lokyr_tmux::Command::select_window(tmux::WindowId(999_999))
    }

    /// Tells `events`.
    pub(super) fn tell(&mut self, workspace: &mut Workspace, events: &[ControlEvent]) {
        workspace
            .panes
            .get_mut(&self.gateway)
            .unwrap()
            .take_control(events);
    }

    /// Every command sent so far, each at its tag, once tmux read them.
    pub(super) fn sent(&mut self, workspace: &mut Workspace) -> Vec<String> {
        let mark = Self::mark();
        assert!(
            workspace
                .panes
                .get_mut(&self.gateway)
                .unwrap()
                .send_tmux(&mark, None)
        );
        self.marks += 1;
        let start = Instant::now();
        loop {
            let text = std::fs::read_to_string(&self.file).unwrap_or_default();
            let lines: Vec<String> = text.lines().map(str::to_owned).collect();
            if lines.iter().filter(|line| *line == mark.line()).count() == self.marks {
                return lines;
            }
            assert!(start.elapsed() < Duration::from_secs(10), "{lines:?}");
            std::thread::sleep(Duration::from_millis(10));
        }
    }

    /// The commands sent since the last call, the marks left out, and the
    /// panes' sizes that the session asks of its own.
    pub(super) fn acts(&mut self, workspace: &mut Workspace) -> Vec<String> {
        let sent = self.sent(workspace);
        let asked = lokyr_tmux::Command::pane_size(tmux::PaneId(0));
        let sizes = &asked.line()[asked.line().find(" '").unwrap()..];
        let acts = sent[self.seen..]
            .iter()
            .filter(|line| **line != Self::mark().line() && !line.ends_with(sizes))
            .cloned()
            .collect();
        self.seen = sent.len();
        acts
    }

    /// The tag of the last command sent that starts with `start`.
    pub(super) fn tag_of(&mut self, workspace: &mut Workspace, start: &str) -> u64 {
        let sent = self.sent(workspace);
        let index = sent
            .iter()
            .rposition(|line| line.starts_with(start))
            .unwrap_or_else(|| panic!("no {start} in {sent:?}"));
        index as u64
    }

    /// Answers the command of `tag` of `lines`.
    pub(super) fn reply(&mut self, workspace: &mut Workspace, tag: u64, lines: &[&str]) {
        self.tell(workspace, &[reply(tag, lines)]);
    }

    /// Answers the last listing of `windows` and `panes`, as tmux 3.8a
    /// writes them.
    pub(super) fn list(&mut self, workspace: &mut Workspace, windows: &[String], panes: &[&str]) {
        let windows_tag = self.tag_of(workspace, "list-windows");
        let panes_tag = self.tag_of(workspace, "list-panes");
        let windows: Vec<&str> = windows.iter().map(String::as_str).collect();
        self.tell(
            workspace,
            &[reply(windows_tag, &windows), reply(panes_tag, panes)],
        );
    }
}

/// tmux's reply to the command of `tag`, of `lines`.
pub(super) fn reply(tag: u64, lines: &[&str]) -> ControlEvent {
    ControlEvent::Told(Event::Reply {
        tag,
        reply: Reply {
            guard: Guard {
                time: 1,
                number: tag,
                flags: 1,
            },
            failed: false,
            lines: lines.iter().map(|line| line.as_bytes().to_vec()).collect(),
            cut: false,
        },
    })
}

pub(super) fn told(notification: Notification) -> ControlEvent {
    ControlEvent::Told(Event::Notification(notification))
}

/// Shows what tmux told, each pane of no PTY.
pub(super) fn show(workspace: &mut Workspace, gateway: PaneId) {
    let texts = Texts::new("en", &crate::l10n::KERNEL);
    workspace.show_tmux(gateway, &mut |id, grid, input| {
        Pane::of_source(
            id,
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
pub(super) fn tmux_window(workspace: &Workspace, gateway: PaneId) -> Option<&super::super::Window> {
    let of_gateway = workspace.tab(workspace.tab_of(gateway)?)?.window();
    workspace.windows().find(|window| window.id() != of_gateway)
}

/// The titles of the tabs of tmux's window.
pub(super) fn titles(workspace: &Workspace, gateway: PaneId) -> Vec<String> {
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
pub(super) fn attached() -> (Workspace, PaneId, Tmux) {
    let (mut workspace, mut tmux) = gateway();
    let gateway = tmux.gateway;
    tmux.tell(
        &mut workspace,
        &[told(Notification::SessionChanged {
            session: SessionId(0),
            name: "work".to_owned(),
        })],
    );
    let sent = tmux.acts(&mut workspace);
    assert_eq!(
        sent,
        [
            lokyr_tmux::Command::list_windows().line(),
            lokyr_tmux::Command::list_panes().line(),
            lokyr_tmux::Command::subscribe_programs().line(),
            lokyr_tmux::Command::subscribe_ttys().line()
        ],
        "a listing of the windows and their panes, their programs and terminals"
    );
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
    assert_captured(&tmux.acts(&mut workspace), &[(0, 40), (1, 39), (2, 80)]);
    (workspace, gateway, tmux)
}

/// Checks that `sent` captures `panes`, tmux's numbers and their widths,
/// in order: each pane's state, its history, of the rows that a
/// scrollback of the default limit holds at its width, and its screens.
pub(super) fn assert_captured(sent: &[String], panes: &[(u32, u16)]) {
    let expected: Vec<String> = panes
        .iter()
        .flat_map(|&(pane, columns)| {
            let page = lokyr_vt_core::page::Capacity::standard(columns);
            let rows = Settings::default().scrollback.limit / page.bytes() * usize::from(page.rows);
            lokyr_tmux::capture_commands(tmux::PaneId(pane), u32::try_from(rows).unwrap())
                .map(|command| command.line().to_owned())
        })
        .collect();
    assert_eq!(sent, expected, "each pane kept before the attach captured");
}

/// A workspace of a gateway attached to the session of [`attached`], and
/// the window of tmux's tabs, for the other modules' tests.
pub(crate) fn tmux_tabs() -> (Workspace, super::super::WindowId) {
    let (workspace, gateway, _) = attached();
    let window = tmux_window(&workspace, gateway).unwrap().id();
    (workspace, window)
}

/// The terminals of the panes of tmux's `logs` window and of `editor`'s,
/// of [`attached`], once tmux told the `logs` pane's terminal and its
/// client's id, `client` of the gateway's foreground group, as the
/// workspace settles them.
fn terminals_of_client(client: fn(u32) -> u32) -> Vec<Option<std::path::PathBuf>> {
    let (mut workspace, gateway, mut tmux) = attached();
    tmux.tell(
        &mut workspace,
        &[told(Notification::SubscriptionChanged {
            name: tmux::TTYS.to_owned(),
            session: SessionId(0),
            window: Some(tmux::WindowId(1)),
            pane: Some(tmux::PaneId(2)),
            value: "/dev/ttys004".to_owned(),
        })],
    );
    let group = workspace
        .pane(gateway)
        .and_then(Pane::foreground_group)
        .expect("the gateway's foreground");
    let tag = tmux.tag_of(&mut workspace, lokyr_tmux::Command::client_pid().line());
    tmux.reply(&mut workspace, tag, &[&client(group).to_string()]);
    workspace.settle_tmux_terminals(gateway);
    let tabs = tmux_window(&workspace, gateway).unwrap().tabs().to_vec();
    tabs.iter()
        .rev()
        .flat_map(|&tab| workspace.tab(tab).unwrap().layout().panes())
        .map(|pane| {
            workspace
                .pane(pane)
                .unwrap()
                .source_terminal()
                .map(std::path::Path::to_path_buf)
        })
        .collect()
}

#[test]
fn a_tmux_pane_reads_its_terminal_of_a_client_on_this_mac_alone() {
    // tmux's client in the gateway's foreground, as this test's tmux, the
    // `cat` that leads its group: the pane told of its terminal, those of
    // none told none.
    assert_eq!(
        terminals_of_client(|group| group),
        [Some(std::path::PathBuf::from("/dev/ttys004")), None, None]
    );
    // A client elsewhere, as over ssh, of a process that is not in the
    // gateway's foreground here: none, its devices another machine's.
    assert_eq!(
        terminals_of_client(|_| std::process::id()),
        [None, None, None]
    );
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
fn a_tmux_pane_s_terminal_is_made_within_the_area_bound() {
    let (mut workspace, mut tmux) = gateway();
    let gateway = tmux.gateway;
    tmux.tell(
        &mut workspace,
        &[told(Notification::SessionChanged {
            session: SessionId(0),
            name: "work".to_owned(),
        })],
    );
    tmux.acts(&mut workspace);
    // A peer's window of tmux's whole bound, of one pane.
    tmux.list(
        &mut workspace,
        &[format!(
            "@0 0 1 10000 10000 {} huge",
            layout("10000x10000,0,0,0")
        )],
        &["@0 %0 1 0"],
    );
    show(&mut workspace, gateway);
    let tabs = tmux_window(&workspace, gateway).unwrap().tabs().to_vec();
    let pane = workspace.tab(tabs[0]).unwrap().layout().first_pane();
    let grid = workspace.pane(pane).unwrap().grid();
    assert_eq!(
        (grid.columns, grid.rows),
        lokyr_tmux::terminal_size(10_000, 10_000)
    );
    assert!(u32::from(grid.columns) * u32::from(grid.rows) <= lokyr_tmux::MOST_AREA);
    // And the sizes that the tab gives its panes.
    let tab = workspace.tmux_tab(tabs[0]).unwrap();
    assert_eq!(tab.sizes[&pane], lokyr_tmux::terminal_size(10_000, 10_000));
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
fn a_pane_told_active_before_its_layout_takes_the_keyboard_once_it_shows() {
    let (mut workspace, gateway, mut tmux) = attached();
    let logs = tmux_window(&workspace, gateway).unwrap().tabs()[1];
    let split = tmux::Layout::parse(&layout("80x24,0,0[80x12,0,0,2,80x11,0,13,4]")).unwrap();
    let before = workspace.tab(logs).unwrap().active_pane();
    // Each read shows what it told, the pane's place in a later one.
    tmux.tell(
        &mut workspace,
        &[told(Notification::WindowPaneChanged {
            window: tmux::WindowId(1),
            pane: tmux::PaneId(4),
        })],
    );
    show(&mut workspace, gateway);
    assert_eq!(workspace.tab(logs).unwrap().active_pane(), before);
    tmux.tell(
        &mut workspace,
        &[told(Notification::LayoutChange {
            window: tmux::WindowId(1),
            layout: split.clone(),
            visible: Some(split),
            flags: "*".to_owned(),
        })],
    );
    show(&mut workspace, gateway);
    let tab = workspace.tab(logs).unwrap();
    assert_eq!(tab.layout().panes().len(), 2);
    assert_eq!(tab.active_pane(), tab.layout().last_pane());
    // Lokyr's own move of the keyboard stays as tmux tells something else.
    workspace.focus_pane(before);
    tmux.tell(
        &mut workspace,
        &[told(Notification::WindowRenamed {
            window: tmux::WindowId(1),
            name: "split".to_owned(),
        })],
    );
    show(&mut workspace, gateway);
    assert_eq!(titles(&workspace, gateway), ["editor", "split"]);
    assert_eq!(workspace.tab(logs).unwrap().active_pane(), before);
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
    // A window closed goes once a listing finds it no more.
    tmux.list(
        &mut workspace,
        &[
            format!(
                "@0 1 1 80 24 {} vim",
                layout("80x24,0,0{40x24,0,0,0,39x24,41,0,1}")
            ),
            format!("@1 2 0 80 24 {} logs", layout("80x24,0,0,2")),
        ],
        &["@0 %0 0 0", "@0 %1 1 0", "@1 %2 1 0"],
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
    let (mut workspace, tmux) = gateway();
    let gateway = tmux.gateway;
    // Ended of Lokyr's side: no pane can take tmux's output.
    assert!(workspace.pane_mut(gateway).unwrap().end_control_mode());
    // A listing that reached tmux before the end, of the tags 0 and 1.
    let mut tags = 0;
    super::super::gateway::take(
        &mut workspace.panes.get_mut(&gateway).unwrap().gateway,
        &mut |_| {
            tags += 1;
            Some(tags - 1)
        },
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
    let windows = format!("@0 0 1 80 24 {} one", layout("80x24,0,0,0"));
    super::super::gateway::take(
        &mut workspace.panes.get_mut(&gateway).unwrap().gateway,
        &mut |_| None,
        &[reply(0, &[&windows]), reply(1, &["@0 %0 1 0"])],
    );
    show(&mut workspace, gateway);
    assert!(tmux_window(&workspace, gateway).is_none());
}

#[test]
fn a_tmux_older_than_3_2_shows_no_window_and_captures_nothing() {
    let (mut workspace, mut tmux) = gateway_of_no_version();
    let gateway = tmux.gateway;
    tmux.acts(&mut workspace);
    tmux.tell(
        &mut workspace,
        &[told(Notification::SessionChanged {
            session: SessionId(0),
            name: "work".to_owned(),
        })],
    );
    tmux.list(
        &mut workspace,
        &[format!("@0 0 1 80 24 {} one", layout("80x24,0,0,0"))],
        &["@0 %0 1 0"],
    );
    let version = tmux.tag_of(&mut workspace, "display -p");
    tmux.reply(&mut workspace, version, &["3.1"]);
    show(&mut workspace, gateway);
    assert!(tmux_window(&workspace, gateway).is_none());
    let state = workspace.pane(gateway).unwrap().gateway().unwrap();
    assert_eq!(state.refused(), Some("3.1"));
    // The listing alone went, and no capture.
    assert_eq!(
        tmux.acts(&mut workspace),
        [
            lokyr_tmux::Command::list_windows().line(),
            lokyr_tmux::Command::list_panes().line(),
            lokyr_tmux::Command::subscribe_programs().line(),
            lokyr_tmux::Command::subscribe_ttys().line()
        ]
    );
}

#[test]
fn the_control_mode_s_end_closes_tmux_s_window_and_the_gateway_stays() {
    let (mut workspace, gateway, _tmux) = attached();
    let window = tmux_window(&workspace, gateway).unwrap().id();
    workspace.take_events();
    // Of Lokyr's side, as X ends it; tmux's `%exit` ends it alike.
    assert!(workspace.pane_mut(gateway).unwrap().end_control_mode());
    let start = Instant::now();
    while workspace.pane(gateway).unwrap().gateway().is_some() {
        assert!(start.elapsed() < Duration::from_secs(10), "no end");
        workspace.collect(&[gateway], Instant::now());
        std::thread::sleep(Duration::from_millis(10));
    }
    assert!(tmux_window(&workspace, gateway).is_none());
    assert!(workspace.windows().all(|shown| shown.id() != window));
    let events = workspace.take_events();
    assert!(
        events.contains(&crate::workspace::Event::Changed(
            WorkspaceEvent::WindowClosed {
                window: window.into(),
            }
        )),
        "{events:?}"
    );
    assert!(workspace.pane(gateway).is_some());
}

#[test]
fn a_gateway_s_pane_that_closes_closes_tmux_s_window() {
    // Its pane, its tab, kept or not, and its window.
    for close in 0..4 {
        let (mut workspace, gateway, _tmux) = attached();
        let window = tmux_window(&workspace, gateway).unwrap().id();
        let tab = workspace.tab_of(gateway).unwrap();
        let own = workspace.tab(tab).unwrap().window();
        // A tab beside it, so that the tab kept is kept as any other.
        let program = Program::command("/bin/sh", ["-c", "exec sleep 60"]);
        let beside = Pane::spawn(
            &program,
            &Environment::default(),
            &Settings::default(),
            grid(),
            &Colors::default(),
            &Texts::new("en", &crate::l10n::KERNEL),
            || {},
        );
        workspace.open_tab(own, beside, 1).unwrap();
        workspace.take_events();
        assert!(match close {
            0 => workspace.close_pane(gateway),
            1 => workspace.close_tab(tab),
            2 => workspace.close_tab_kept(tab, Instant::now() + Duration::from_secs(60)),
            _ => workspace.close_window(own),
        });
        assert!(workspace.pane(gateway).is_none(), "{close}");
        assert!(
            workspace.windows().all(|shown| shown.id() != window),
            "{close}: tmux's window stays"
        );
        assert!(
            workspace.panes().all(|pane| pane.gateway().is_none()),
            "{close}"
        );
        // Of no tab kept to give it back.
        assert!(
            workspace.drop_closed_tabs(Instant::now(), true).is_empty(),
            "{close}"
        );
        let events = workspace.take_events();
        assert!(
            events.contains(&crate::workspace::Event::Changed(
                WorkspaceEvent::WindowClosed {
                    window: window.into(),
                }
            )),
            "{close}: {events:?}"
        );
    }
}

#[test]
fn a_paused_pane_goes_on_and_is_captured_again() {
    let (mut workspace, _, mut tmux) = attached();
    let rows = |columns| {
        let page = lokyr_vt_core::page::Capacity::standard(columns);
        let rows = Settings::default().scrollback.limit / page.bytes() * usize::from(page.rows);
        u32::try_from(rows).unwrap()
    };
    let continued = |pane, history| {
        let mut lines = vec![
            lokyr_tmux::Command::continue_pane(tmux::PaneId(pane))
                .line()
                .to_owned(),
        ];
        lines.extend(
            lokyr_tmux::capture_commands(tmux::PaneId(pane), history)
                .map(|command| command.line().to_owned()),
        );
        lines
    };
    let pause = |pane| {
        told(Notification::Pause {
            pane: tmux::PaneId(pane),
        })
    };
    // Paused before its capture came, which this tmux never answers:
    // captured whole again, of its width's history. The session draws
    // the screens alone of a pane whose capture came.
    tmux.tell(&mut workspace, &[pause(1), pause(2)]);
    let mut expected = continued(1, rows(39));
    expected.extend(continued(2, rows(80)));
    assert_eq!(tmux.acts(&mut workspace), expected);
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
