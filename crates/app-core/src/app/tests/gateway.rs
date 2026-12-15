//! A pane whose program runs tmux's control mode: its gateway, which
//! accessibility tells by its band's title, Escape detaching tmux's
//! client and X ending the control mode, the pane a terminal again; and
//! tmux's windows, shown as the tabs of a window of their own; against
//! a script that speaks tmux's control mode, and against this machine's
//! tmux.

use accesskit::Role;
use lokyr_kernel::state::windows;
use lokyr_platform_core::KeyCode;
use lokyr_vt_core::terminal::{Options as TerminalOptions, Terminal};

use super::*;

mod real;

/// What accessibility calls `window`'s terminal.
fn label(fake: &Fake, window: WindowId) -> Option<String> {
    let tree = fake.window(window)?.accessibility.last().cloned()?;
    tree.nodes
        .iter()
        .find(|(_, node)| node.role() == Role::Terminal)
        .and_then(|(_, node)| node.label().map(str::to_owned))
}

#[test]
fn a_gateway_tells_its_session_detaches_of_escape_and_ends_of_x() {
    // As `tmux -CC`: the control mode's start, then tmux's session, of no
    // echo of the commands sent, which tmux reads.
    let (mut fake, mut app, window) = started_with(shell(
        r"echo ready; stty -echo; printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n%%session-changed $1 work\r\n'; exec sleep 60",
    ));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let pane = app.focused(window).unwrap();
    assert!(fake.ask_accessibility(&mut app, window));
    run_until(&mut fake, &mut app, |fake, _| {
        label(fake, window).as_deref() == Some("Terminal, tmux: work attached")
    });
    // Once the tab's marks of its output went and the window's tree that
    // they changed was told, so that the keys alone tell the band's title.
    run_until(&mut fake, &mut app, |fake, app| {
        !app.workspace.pane(pane).unwrap().printing()
            && app.access_timer.is_none()
            && !fake.window(window).unwrap().frame_requested
    });
    // Another key does nothing there; Escape detaches tmux's client.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    let gateway = app.workspace.pane(pane).unwrap().gateway().unwrap();
    assert!(!gateway.detaching());
    fake.send(&mut app, window, typed(KeyCode::Escape, "\u{1b}", false));
    run_until(&mut fake, &mut app, |fake, _| {
        label(fake, window).as_deref() == Some("Terminal, tmux: detaching…")
    });
    // X ends the control mode of Lokyr's side: a terminal again, which
    // tells it.
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    run_until(&mut fake, &mut app, |fake, app| {
        app.workspace.pane(pane).unwrap().gateway().is_none()
            && label(fake, window).as_deref() == Some("Terminal")
            && pane_shows(
                app,
                pane,
                "[tmux: control mode ended by Lokyr; tmux's client still runs]",
            )
    });
}

#[test]
fn a_gateway_s_band_lies_across_its_pane_s_middle() {
    let (mut fake, mut app, window) = super::scrollbars::drawn(
        Config::default(),
        shell(
            r"printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n%%session-changed $1 work\r\n'; exec sleep 60",
        ),
    );
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let pane = app.focused(window).unwrap();
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(pane)
            .and_then(|pane| pane.gateway())
            .is_some_and(|gateway| gateway.session() == Some("work"))
    });
    // The band's fill: across most of the window, some lines high, at the
    // pane's middle.
    let bands = |fake: &Fake, app: &App| {
        let size = fake.window(window).unwrap().size;
        let (width, height) = (f64::from(size.pixels.width), f64::from(size.pixels.height));
        let shown = app.windows[&window].shown.as_ref().unwrap();
        shown
            .items
            .iter()
            .filter_map(|item| match item {
                Item::Shapes(shapes) => Some(shapes),
                _ => None,
            })
            .flatten()
            .map(|shape| shape.rect)
            .filter(|rect| {
                let middle = f64::from(rect.y) + f64::from(rect.height) / 2.0;
                f64::from(rect.width) > 0.8 * width
                    && f64::from(rect.height) > 30.0 * size.scale
                    && f64::from(rect.height) < 100.0 * size.scale
                    && (middle - height / 2.0).abs() < height / 8.0
            })
            .collect::<Vec<_>>()
    };
    fake.send(&mut app, window, WindowEvent::Frame);
    assert_eq!(bands(&fake, &app).len(), 1, "{:?}", bands(&fake, &app));
    // Ended, the band goes.
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).unwrap().gateway().is_none()
    });
    fake.send(&mut app, window, WindowEvent::Frame);
    assert!(bands(&fake, &app).is_empty(), "{:?}", bands(&fake, &app));
}

/// A tmux of two windows, `editor` of the panes `%0` and `%1`, `logs` of
/// `%2`, the current one, whose captures tell `%0`'s two rows of history
/// above `left`, `%1`'s alternate screen `vim-like` over `$ vim`, its
/// cursor at its fourth column of its third row, and `logs-pane`; which
/// prints the keys that it takes in their pane:
/// `w` adds the window `build`, `l` splits `logs`, of a new pane `%4`
/// below, `p` has tmux pause `logs`, whose capture tells `caught-up` once
/// it goes on, and `q` has tmux exit; and the sizes that it is told in
/// `logs`, laying out no window anew of them. `split-window` splits `logs`
/// of `%4` at its right; `detach-client` exits; after an exit, the shell's
/// prompt `shell$`, which echoes the keys. It tells the version of a
/// variable `version` set before it, 3.8a of none, and the path of its
/// server's socket of a variable `socket`; of a variable `sent`, it writes
/// there each command other than a listing, a capture, keys or a size.
const TMUX: &str = r#"echo ready
stty -echo
n=0
added=0
paused=0
exited() { printf '%%exit\r\n\033\\'; stty echo; printf 'shell$ '; exec sleep 60; }
reply() { n=$((n+1)); printf '%%begin 1 %d 1\r\n' "$n"; for l in "$@"; do printf '%s\r\n' "$l"; done; printf '%%end 1 %d 1\r\n' "$n"; }
printf '\033P1000p%%begin 1 0 0\r\n%%end 1 0 0\r\n%%session-changed $0 work\r\n'
while IFS= read -r line; do
  case $line in
  list-windows*)
    if [ $added = 1 ]; then
      reply '@0 0 0 80 24 8205,80x24,0,0{40x24,0,0,0,39x24,41,0,1} editor' '@1 1 1 80 24 b25f,80x24,0,0,2 logs' '@2 2 0 80 24 b260,80x24,0,0,3 build'
    else
      reply '@0 0 0 80 24 8205,80x24,0,0{40x24,0,0,0,39x24,41,0,1} editor' '@1 1 1 80 24 b25f,80x24,0,0,2 logs'
    fi ;;
  list-panes*)
    if [ $added = 1 ]; then
      reply '@0 %0 0 0' '@0 %1 1 0' '@1 %2 1 0' '@2 %3 1 0'
    else
      reply '@0 %0 0 0' '@0 %1 1 0' '@1 %2 1 0'
    fi ;;
  "display -p '#{version}'") reply "${version-3.8a}" ;;
  "display -p '#{socket_path}'") reply "${socket-/tmp/tmux-0/default}" ;;
  display*)
    set -- $line
    case $4 in
    %0) reply '40 24 2 0 4294967295 4294967295 0 1 0 23 1 default 0 0 0 0 0 0 0 0 0 0 0 1' ;;
    %1) reply '39 24 0 1 0 1 3 2 0 23 1 bar 0 1 0 0 0 0 0 0 1 0 0 1' ;;
    *) reply '80 24 0 0 4294967295 4294967295 0 1 0 23 1 default 0 0 0 0 0 0 0 0 0 0 0 1' ;;
    esac ;;
  'capture-pane -p -e -C -J -t '*)
    set -- $line
    case $7 in
    %0) reply old-0 old-1 ;;
    *) reply ;;
    esac ;;
  'capture-pane -p -e -C -a -q -t '*)
    set -- $line
    case $8 in
    %1) reply '$ vim' ;;
    *) reply '' ;;
    esac ;;
  'capture-pane -p -e -C -t '*)
    set -- $line
    case $6 in
    %0) reply left ;;
    %1) reply vim-like ;;
    %2) if [ $paused = 1 ]; then reply caught-up; else reply logs-pane; fi ;;
    *) reply ;;
    esac ;;
  send-keys*)
    reply
    set -- $line
    printf '%%output %s keys:%s\\015\\012\r\n' "$4" "$5"
    case $5 in
    77) added=1; printf '%%window-add @2\r\n' ;;
    6c) printf '%%window-pane-changed @1 %%4\r\n%%layout-change @1 419f,80x24,0,0[80x12,0,0,2,80x11,0,13,4] 419f,80x24,0,0[80x12,0,0,2,80x11,0,13,4] *\r\n' ;;
    70) paused=1; printf '%%pause %%2\r\n' ;;
    71) exited ;;
    esac ;;
  'refresh-client -f '*) reply ;;
  'refresh-client -A '*)
    [ -n "${sent-}" ] && printf '%s\n' "$line" >> "$sent"
    reply
    printf '%%continue %%2\r\n' ;;
  detach-client)
    [ -n "${sent-}" ] && printf '%s\n' "$line" >> "$sent"
    reply
    exited ;;
  refresh-client*)
    reply
    printf '%%output %%2 %s\\015\\012\r\n' "$line" ;;
  split-window*)
    [ -n "${sent-}" ] && printf '%s\n' "$line" >> "$sent"
    reply '%4'
    printf '%%window-pane-changed @1 %%4\r\n%%layout-change @1 020f,80x24,0,0{40x24,0,0,2,39x24,41,0,4} 020f,80x24,0,0{40x24,0,0,2,39x24,41,0,4} *\r\n' ;;
  *)
    [ -n "${sent-}" ] && printf '%s\n' "$line" >> "$sent"
    reply ;;
  esac
done"#;

/// The window of tmux's tabs, beside the gateway's `window`.
fn tmux_window(fake: &Fake, window: WindowId) -> Option<WindowId> {
    fake.windows().find(|&other| other != window)
}

/// The titles of the tabs of `window` and the one that it shows.
fn tabs(app: &App, window: WindowId) -> (Vec<String>, usize) {
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    let titles = shown
        .tabs()
        .iter()
        .map(|&tab| app.workspace.tab(tab).unwrap().label().to_owned())
        .collect();
    let active = shown
        .tabs()
        .iter()
        .position(|&tab| tab == shown.active_tab())
        .unwrap();
    (titles, active)
}

/// The layout of the tab of `window` at `index`.
fn layout(app: &App, window: WindowId, index: usize) -> lokyr_kernel::workspace::Layout {
    let shown = app.workspace.window(app.windows[&window].window).unwrap();
    app.workspace
        .tab(shown.tabs()[index])
        .unwrap()
        .layout()
        .clone()
}

/// Whether `pane`'s screen shows `text`.
fn pane_shows(app: &App, pane: PaneId, text: &str) -> bool {
    app.workspace.pane(pane).is_some_and(|pane| {
        super::screen_of(pane)
            .iter()
            .any(|line| line.contains(text))
    })
}

#[test]
fn tmux_s_windows_show_as_tabs_of_their_splits_drawn_typed_into_and_followed() {
    let (mut fake, mut app, window) = started_with(shell(TMUX));
    // The attach: a window of a tab each of tmux's windows, the current
    // one shown, each pane drawing its output.
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| {
            let logs = layout(app, tmux, 1).first_pane();
            tabs(app, tmux).0.len() == 2 && pane_shows(app, logs, "logs-pane")
        })
    });
    let tmux = tmux_window(&fake, window).unwrap();
    assert_eq!(tabs(&app, tmux), (vec!["editor".into(), "logs".into()], 1));
    assert_eq!(layout(&app, tmux, 0).panes().len(), 2);
    let logs = layout(&app, tmux, 1).first_pane();
    assert!(app.workspace.pane(logs).unwrap().runs_elsewhere());
    // A key of the logs' pane goes to tmux as its keys, which print there,
    // and adds a window.
    fake.send(&mut app, tmux, WindowEvent::Focused(true));
    assert_eq!(app.focused(tmux), Some(logs));
    fake.send(&mut app, tmux, typed(KeyCode::KeyW, "w", false));
    run_until(&mut fake, &mut app, |_, app| {
        tabs(app, tmux).0.len() == 3 && pane_shows(app, logs, "keys:77")
    });
    assert_eq!(
        tabs(&app, tmux),
        (vec!["editor".into(), "logs".into(), "build".into()], 1)
    );
    // Another splits the logs, the new pane below taking the keyboard.
    fake.send(&mut app, tmux, typed(KeyCode::KeyL, "l", false));
    run_until(&mut fake, &mut app, |_, app| {
        layout(app, tmux, 1).panes().len() == 2 && pane_shows(app, logs, "keys:6c")
    });
    let split = layout(&app, tmux, 1);
    assert_eq!(split.first_pane(), logs);
    assert_eq!(app.focused(tmux), Some(split.last_pane()));
}

#[test]
fn tmux_s_panes_show_their_history_screens_and_cursors_as_tmux_kept_them() {
    let (mut fake, mut app, window) = started_with(shell(TMUX));
    // Row `y` of `pane`'s screen, as its terminal has it.
    let row = |app: &App, pane: PaneId, y: u16| {
        app.workspace
            .pane(pane)
            .and_then(lokyr_kernel::workspace::Pane::terminal)
            .map(|terminal| terminal.row_text(y))
    };
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| {
            let editor = layout(app, tmux, 0);
            tabs(app, tmux).0.len() == 2
                && row(app, editor.first_pane(), 0).as_deref() == Some("left")
                && row(app, editor.last_pane(), 0).as_deref() == Some("vim-like")
        })
    });
    let tmux = tmux_window(&fake, window).unwrap();
    let editor = layout(&app, tmux, 0);
    // A shell's pane: its history above its screen, its cursor on the row
    // after its prompt.
    let shell = app.workspace.pane(editor.first_pane()).unwrap();
    let terminal = shell.terminal().unwrap();
    assert!(!terminal.is_alternate_screen());
    assert_eq!(terminal.scrollback_rows(), 2);
    assert_eq!((terminal.cursor().x, terminal.cursor().y), (0, 1));
    let mut kept = Terminal::new(40, 30, TerminalOptions::default());
    kept.feed(&terminal.archive(usize::MAX));
    assert_eq!(kept.row_text(0), "old-0");
    assert_eq!(kept.row_text(1), "old-1");
    assert_eq!(kept.row_text(2), "left");
    drop(terminal);
    // A program's alternate screen over the shell's that it saved, its
    // cursor and its modes as tmux kept them.
    let program = app.workspace.pane(editor.last_pane()).unwrap();
    let terminal = program.terminal().unwrap();
    assert!(terminal.is_alternate_screen());
    assert_eq!((terminal.cursor().x, terminal.cursor().y), (3, 2));
    let modes = terminal.input_modes();
    assert!(modes.cursor_keys_application && modes.bracketed_paste);
    let mut saved = Terminal::new(39, 24, TerminalOptions::default());
    saved.feed(&terminal.archive(usize::MAX));
    assert_eq!(saved.row_text(0), "$ vim");
}

#[test]
fn a_tmux_window_is_told_its_room_and_drawn_at_its_own_size_within_it() {
    let (mut fake, mut app, window) = started_with(shell(TMUX));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| {
            let logs = layout(app, tmux, 1).first_pane();
            tabs(app, tmux).0.len() == 2 && pane_shows(app, logs, "logs-pane")
        })
    });
    let tmux = tmux_window(&fake, window).unwrap();
    let logs = layout(&app, tmux, 1).first_pane();
    // The room of the logs' tab, in cells of 8 by 16 pixels, as tmux is
    // told it for that window, and for the new ones.
    let told = |fake: &mut Fake, app: &mut App, size: WindowSize| {
        fake.send(app, tmux, WindowEvent::Resized(size));
        fake.send(app, tmux, WindowEvent::Frame);
        let room = app.windows[&tmux].panes_room.unwrap();
        let cells = format!("{}x{}", room.width / 8, room.height / 16);
        run_until(fake, app, |_, app| {
            pane_shows(app, logs, &format!("refresh-client -C @1:{cells}"))
                && pane_shows(app, logs, &format!("refresh-client -C {cells}"))
        });
        room
    };
    let view = |app: &App| {
        app.windows[&tmux]
            .views
            .iter()
            .find(|view| view.pane == logs)
            .copied()
            .unwrap()
    };
    // A room larger than tmux's window of 80 by 24: the pane lies at that
    // size, its grid tmux's, the rest of the room the window's.
    let room = told(&mut fake, &mut app, points(500.0, 400.0));
    assert!(room.width > 80 * 8 && room.height > 24 * 16, "{room:?}");
    let shown = view(&app);
    assert_eq!((shown.grid.columns, shown.grid.rows), (80, 24));
    assert_eq!((shown.rect.width, shown.rect.height), (80 * 8, 24 * 16));
    // A smaller one: until tmux lays its window out anew, the pane keeps
    // tmux's size, of its terminal and its prompt, cut at the room.
    let room = told(&mut fake, &mut app, points(200.0, 120.0));
    assert!(room.width < 80 * 8 && room.height < 24 * 16, "{room:?}");
    let shown = view(&app);
    assert_eq!((shown.grid.columns, shown.grid.rows), (80, 24));
    assert_eq!(shown.rect, room);
    let pane = app.workspace.pane(logs).unwrap();
    assert_eq!((pane.snapshot().cols(), pane.snapshot().rows()), (80, 24));
    assert!(pane_shows(&app, logs, "logs-pane"));
}

/// The sizes, as `80x24`, that tmux was told of its window `@1`, as its
/// pane `logs` prints them, from the first.
fn told_sizes(app: &App, logs: PaneId) -> Vec<String> {
    app.workspace.pane(logs).map_or_default(|pane| {
        super::screen_of(pane)
            .iter()
            .filter_map(|line| line.trim().strip_prefix("refresh-client -C @1:"))
            .map(str::to_owned)
            .collect()
    })
}

#[test]
fn a_tmux_window_holds_tmux_s_past_its_chrome_until_it_is_resized() {
    // A window of a status bar, and of a header over each pane, which take
    // room round its panes, rendered once it opens.
    let (mut fake, mut app, window) = super::chrome::barred(shell(TMUX));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| {
            let logs = layout(app, tmux, 1).first_pane();
            pane_shows(app, logs, "logs-pane")
        })
    });
    let tmux = tmux_window(&fake, window).unwrap();
    let logs = layout(&app, tmux, 1).first_pane();
    let status = |app: &App| {
        app.windows[&tmux].chrome.iter().any(|view| {
            view.view.slot() == Some(lokyr_kernel::plugins::ui::Slot::StatusBar)
                && view.frame.is_some()
        })
    };
    // The window grows to hold tmux's window of 80 by 24 cells below the
    // pane's header and above the status bar: its panes' room is the
    // pane's grid and its header, no more and no less.
    run_until(&mut fake, &mut app, |_, app| {
        let state = &app.windows[&tmux];
        let Some(view) = state.views.iter().find(|view| view.pane == logs) else {
            return false;
        };
        let room = state.panes_room.unwrap();
        let header = u32::try_from(view.rect.y - room.y).unwrap_or(0);
        let grid = view.grid;
        let whole = (
            u32::from(grid.columns) * u32::from(grid.cell_width),
            u32::from(grid.rows) * u32::from(grid.cell_height),
        );
        status(app)
            && header > 0
            && (view.rect.width, view.rect.height) == whole
            && (room.width, room.height) == (whole.0, whole.1 + header)
    });
    let shown = app.windows[&tmux]
        .views
        .iter()
        .find(|view| view.pane == logs)
        .copied()
        .unwrap();
    assert_eq!((shown.grid.columns, shown.grid.rows), (80, 24));
    // tmux is told its own size alone, so that the session attached again
    // finds it as it was.
    run_until(&mut fake, &mut app, |_, app| {
        !told_sizes(app, logs).is_empty()
    });
    assert!(
        told_sizes(&app, logs).iter().all(|size| size == "80x24"),
        "{:?}",
        told_sizes(&app, logs)
    );
    // Resized otherwise, the window tells tmux its room.
    let size = fake.window(tmux).unwrap().size;
    let larger = WindowSize {
        bar: size.bar,
        buttons: size.buttons,
        ..WindowSize::new(
            Size {
                width: size.points.width + 100.0,
                height: size.points.height + 100.0,
            },
            size.scale,
        )
    };
    fake.send(&mut app, tmux, WindowEvent::Resized(larger));
    run_until(&mut fake, &mut app, |_, app| {
        told_sizes(app, logs).iter().any(|size| size != "80x24")
    });
    assert_eq!(fake.window(tmux).unwrap().size, larger);
}

/// The text of Lokyr's own notice that shows.
fn own_notice(app: &App) -> Option<String> {
    match app.diagnostics.shown()? {
        lokyr_kernel::diagnostics::Notice::Own(own) => Some(own.notice.text.clone()),
        _ => None,
    }
}

#[test]
fn a_tab_of_tmux_s_takes_no_floating_pane_its_panes_float_not_and_a_notice_tells_it() {
    let (mut fake, mut app, window) = started_with(shell(TMUX));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| {
            let logs = layout(app, tmux, 1).first_pane();
            tabs(app, tmux).0.len() == 2 && pane_shows(app, logs, "logs-pane")
        })
    });
    let tmux = tmux_window(&fake, window).unwrap();
    let logs = layout(&app, tmux, 1).first_pane();
    fake.send(&mut app, tmux, WindowEvent::Focused(true));
    let tab = app.workspace.tab_of(logs).unwrap();
    let panes = app.workspace.pane_ids().len();
    // A new floating pane starts no shell, a notice telling why.
    super::floating::command(&mut fake, &mut app, NEW_FLOATING);
    assert!(app.workspace.tab(tab).unwrap().floating().is_empty());
    assert_eq!(app.workspace.pane_ids().len(), panes);
    assert_eq!(
        own_notice(&app).as_deref(),
        Some(
            "A tab of tmux's windows shows tmux's panes alone, so it takes no floating panes or \
             popups."
        )
    );
    // tmux splits the logs: its panes stay splits, of no Float Pane in the
    // context menu.
    fake.send(&mut app, tmux, typed(KeyCode::KeyL, "l", false));
    run_until(&mut fake, &mut app, |_, app| {
        layout(app, tmux, 1).panes().len() == 2
    });
    super::floating::command(&mut fake, &mut app, FLOAT_PANE);
    let held = app.workspace.tab(tab).unwrap();
    assert!(held.floating().is_empty());
    assert_eq!(held.layout().panes().len(), 2);
    assert_eq!(
        own_notice(&app).as_deref(),
        Some("tmux's panes stay splits, as tmux has no floating panes.")
    );
    let menus = fake.context_menus().len();
    right_click(
        &mut fake,
        &mut app,
        tmux,
        Point { x: 20.0, y: 60.0 },
        Modifiers::NONE,
    );
    run_until(&mut fake, &mut app, |fake, _| {
        fake.context_menus().len() > menus
    });
    let items = context_menu(&fake, tmux).1;
    assert!(!items.iter().any(|item| item == "Float Pane"), "{items:?}");
    assert!(items.iter().any(|item| item == "Copy"), "{items:?}");
}

/// The commands that the tmux of [`TMUX`] wrote to `sent`.
fn sent(sent: &std::path::Path) -> Vec<String> {
    std::fs::read_to_string(sent)
        .unwrap_or_default()
        .lines()
        .map(str::to_owned)
        .collect()
}

#[test]
fn lokyr_s_acts_in_tmux_s_tabs_ask_tmux_and_show_as_tmux_tells_them() {
    let file = std::env::temp_dir().join(format!("lokyr-app-tmux-acts-{}", std::process::id()));
    let _ = std::fs::remove_file(&file);
    let script = format!("sent='{}'\n{TMUX}", file.display());
    let (mut fake, mut app, window) = started_with(shell(&script));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| {
            let logs = layout(app, tmux, 1).first_pane();
            tabs(app, tmux).0.len() == 2 && pane_shows(app, logs, "logs-pane")
        })
    });
    let tmux = tmux_window(&fake, window).unwrap();
    let logs = layout(&app, tmux, 1).first_pane();
    fake.send(&mut app, tmux, WindowEvent::Focused(true));
    assert_eq!(app.focused(tmux), Some(logs));
    let wrote = |fake: &mut Fake, app: &mut App, line: &str| {
        run_until(fake, app, |_, _| {
            sent(&file).iter().any(|sent| sent.starts_with(line))
        });
    };
    let direction = |towards: &str| {
        Args::from([(
            "direction".to_owned(),
            lokyr_kernel::commands::Value::String(towards.to_owned()),
        )])
    };
    // A split asks tmux, whose layout shows it, the new pane at the right
    // taking the keyboard.
    app.run(&mut fake, "splits.split", direction("right"));
    wrote(
        &mut fake,
        &mut app,
        "split-window -h -t %2 -c '#{pane_current_path}' -P -F",
    );
    run_until(&mut fake, &mut app, |_, app| {
        layout(app, tmux, 1).panes().len() == 2
    });
    let right = layout(&app, tmux, 1).last_pane();
    assert_eq!(layout(&app, tmux, 1).first_pane(), logs);
    assert_eq!(app.focused(tmux), Some(right));
    // A divider moved from the keyboard, a zoom, a new tab, a pane's close
    // and a tab's: each asks tmux, which changes nothing here.
    let cells = Args::from([
        (
            "direction".to_owned(),
            lokyr_kernel::commands::Value::String("left".to_owned()),
        ),
        (
            "cells".to_owned(),
            lokyr_kernel::commands::Value::Integer(5),
        ),
    ]);
    app.run(&mut fake, "splits.resize", cells);
    wrote(&mut fake, &mut app, "resize-pane -t %2 -x ");
    app.run(&mut fake, "splits.zoom-toggle", Args::new());
    wrote(&mut fake, &mut app, "resize-pane -Z -t %4");
    app.run(&mut fake, "tabs.new", Args::new());
    wrote(
        &mut fake,
        &mut app,
        "new-window -a -t @1 -c '#{pane_current_path}' -P -F",
    );
    app.run(&mut fake, "splits.close", Args::new());
    wrote(&mut fake, &mut app, "kill-pane -t %4");
    // The tab whole, as its close button asks.
    let tab = app.workspace.tab_of(logs).unwrap();
    app.ask_close_part(&mut fake, lokyr_kernel::plugins::Closing::Tab(tab));
    wrote(&mut fake, &mut app, "kill-window -t @1");
    assert_eq!(tabs(&app, tmux), (vec!["editor".into(), "logs".into()], 1));
    assert_eq!(layout(&app, tmux, 1).panes(), [logs, right]);
    assert!(
        app.workspace
            .tab(app.workspace.tab_of(logs).unwrap())
            .unwrap()
            .zoomed()
            .is_none()
    );
    // The tab to a window of its own stays, a notice telling why.
    app.run(&mut fake, "tabs.detach", Args::new());
    run_until(&mut fake, &mut app, |_, app| {
        own_notice(app).as_deref()
            == Some(
                "tmux's tabs and panes move only within tmux's window, and other tabs and \
                 panes can't move into it.",
            )
    });
    assert_eq!(fake.windows().count(), 2);
    assert_eq!(tabs(&app, tmux).0.len(), 2);
    // A pane of another tab given the keyboard: tmux's window and pane.
    let left = layout(&app, tmux, 0).first_pane();
    app.focus_pane(&mut fake, tmux, left);
    wrote(&mut fake, &mut app, "select-window -t @0");
    wrote(&mut fake, &mut app, "select-pane -t %0");
    let _ = std::fs::remove_file(&file);
}

/// A file of its own for the commands that the tmux of [`TMUX`] writes,
/// of `name`, and the script that writes there, of `before` set first.
fn sending(name: &str, before: &str) -> (std::path::PathBuf, String) {
    let file = std::env::temp_dir().join(format!("lokyr-app-tmux-{name}-{}", std::process::id()));
    let _ = std::fs::remove_file(&file);
    let script = format!("{before}sent='{}'\n{TMUX}", file.display());
    (file, script)
}

/// Runs until tmux's tabs beside `window` show both of tmux's windows.
fn attached(fake: &mut Fake, app: &mut App, window: WindowId) -> WindowId {
    run_until_or(
        fake,
        app,
        |fake, app| {
            tmux_window(fake, window).is_some_and(|tmux| {
                let logs = layout(app, tmux, 1).first_pane();
                tabs(app, tmux).0.len() == 2 && pane_shows(app, logs, "logs-pane")
            })
        },
        |app| {
            let gateway = app.workspace.pane_ids().first().copied();
            format!(
                "{:?}",
                gateway.map(|pane| super::screen_of(app.workspace.pane(pane).unwrap()))
            )
        },
    );
    tmux_window(fake, window).unwrap()
}

/// Runs until the control mode of `gateway`, the pane of `window`, ended
/// and tmux's client gave its pane back to the shell, which shows its
/// prompt; then whether the pane tells `line` on the row above the prompt.
fn ended_of(fake: &mut Fake, app: &mut App, window: WindowId, gateway: PaneId, line: &str) {
    run_until(fake, app, |fake, app| {
        tmux_window(fake, window).is_none()
            && app.workspace.pane(gateway).unwrap().gateway().is_none()
            && pane_shows(app, gateway, "shell$")
    });
    let rows = super::screen_of(app.workspace.pane(gateway).unwrap());
    let told = rows
        .iter()
        .position(|row| row.trim_end() == line)
        .unwrap_or_else(|| panic!("{rows:?}"));
    assert!(rows[told + 1].starts_with("shell$"), "{rows:?}");
}

#[test]
fn escape_at_the_gateway_detaches_tmux_closes_its_tabs_and_the_pane_tells_it() {
    let (file, script) = sending("escape", "");
    let (mut fake, mut app, window) = started_with(shell(&script));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    attached(&mut fake, &mut app, window);
    fake.send(&mut app, window, typed(KeyCode::Escape, "\u{1b}", false));
    ended_of(
        &mut fake,
        &mut app,
        window,
        gateway,
        "[tmux: work detached; its programs run on in tmux]",
    );
    assert_eq!(sent(&file), ["detach-client"]);
    let _ = std::fs::remove_file(&file);
}

#[test]
fn closing_tmux_s_window_detaches_tmux_whose_programs_run_on() {
    let (file, script) = sending("close", "");
    let (mut fake, mut app, window) = started_with(shell(&script));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    let tmux = attached(&mut fake, &mut app, window);
    fake.send(&mut app, tmux, WindowEvent::CloseRequested);
    ended_of(
        &mut fake,
        &mut app,
        window,
        gateway,
        "[tmux: work detached; its programs run on in tmux]",
    );
    // Closing the window asked tmux to kill nothing.
    assert_eq!(sent(&file), ["detach-client"]);
    let _ = std::fs::remove_file(&file);
}

#[test]
fn closing_the_gateway_s_pane_tab_or_window_closes_tmux_s_window() {
    // Its pane beside a split, its tab beside another, which would be kept
    // to give back, and its window.
    for close in 0..3 {
        // tmux's script in the first pane alone: a split or a tab runs the
        // app's program too, which would be a gateway of its own.
        let once = std::env::temp_dir().join(format!(
            "lokyr-app-tmux-once-{close}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&once);
        let before = format!(
            "[ -e '{once}' ] && exec sleep 60\n: > '{once}'\n",
            once = once.display()
        );
        let (file, script) = sending(&format!("gone-{close}"), &before);
        let (mut fake, mut app, window) = started_with(shell(&script));
        fake.send(&mut app, window, WindowEvent::Focused(true));
        let gateway = app.focused(window).unwrap();
        let tmux = attached(&mut fake, &mut app, window);
        // The gateway's window in front, which the commands act in.
        fake.send(&mut app, tmux, WindowEvent::Focused(false));
        fake.send(&mut app, window, WindowEvent::Focused(true));
        let closing = match close {
            0 => {
                let right =
                    Args::from([("direction".to_owned(), Value::String("right".to_owned()))]);
                app.run(&mut fake, "splits.split", right);
                Some(lokyr_kernel::plugins::Closing::Pane(gateway))
            }
            1 => {
                app.run(&mut fake, "tabs.new", Args::new());
                None
            }
            _ => None,
        };
        run_until(&mut fake, &mut app, |_, app| {
            app.workspace.panes_of(app.windows[&window].window).len() == 2 || close == 2
        });
        match (closing, close) {
            (Some(closing), _) => app.ask_close_part(&mut fake, closing),
            // The tab as ⌘W closes it, kept to give back.
            (None, 1) => {
                app.run(&mut fake, "tabs.prev", Args::new());
                run_until(&mut fake, &mut app, |_, app| {
                    app.focused(window) == Some(gateway)
                });
                app.run(&mut fake, "tabs.close", Args::new());
            }
            (None, _) => {
                fake.send(&mut app, window, WindowEvent::CloseRequested);
            }
        }
        // tmux's window closes with the gateway, whose tmux client is hung
        // up of its PTY; the gateway's window stays of its other pane.
        let left = usize::from(close < 2);
        let closed = |fake: &Fake, app: &App| {
            fake.windows().count() == left
                && app.workspace.pane(gateway).is_none()
                && app.workspace.panes().all(|pane| pane.gateway().is_none())
        };
        let told = |app: &App| {
            let pane = app.workspace.pane(gateway);
            format!(
                "{close}: {:?}, the gateway's pane {}, its gateway {}, of the window {:?}, its window's panes {}",
                app.workspace
                    .windows()
                    .map(|shown| shown.tabs().len())
                    .collect::<Vec<_>>(),
                pane.is_some(),
                pane.and_then(lokyr_kernel::workspace::Pane::gateway)
                    .is_some(),
                app.window_of(gateway),
                app.windows
                    .get(&window)
                    .map_or_default(|state| app.workspace.panes_of(state.window).len()),
            )
        };
        run_until_or(&mut fake, &mut app, closed, told);
        let _ = std::fs::remove_file(&file);
        let _ = std::fs::remove_file(&once);
    }
}

#[test]
fn tmux_s_own_exit_closes_its_tabs_and_the_pane_tells_it() {
    let (file, script) = sending("exit", "");
    let (mut fake, mut app, window) = started_with(shell(&script));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    let tmux = attached(&mut fake, &mut app, window);
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, tmux, WindowEvent::Focused(true));
    fake.send(&mut app, tmux, typed(KeyCode::KeyQ, "q", false));
    ended_of(
        &mut fake,
        &mut app,
        window,
        gateway,
        "[tmux: work detached or ended]",
    );
    assert!(sent(&file).is_empty(), "{:?}", sent(&file));
    let _ = std::fs::remove_file(&file);
}

#[test]
fn a_tmux_pane_paused_goes_on_and_shows_its_screen_as_tmux_has_it() {
    let (file, script) = sending("pause", "");
    let (mut fake, mut app, window) = started_with(shell(&script));
    let tmux = attached(&mut fake, &mut app, window);
    let logs = layout(&app, tmux, 1).first_pane();
    fake.send(&mut app, tmux, WindowEvent::Focused(true));
    assert_eq!(app.focused(tmux), Some(logs));
    fake.send(&mut app, tmux, typed(KeyCode::KeyP, "p", false));
    run_until(&mut fake, &mut app, |_, app| {
        sent(&file)
            .iter()
            .any(|line| line == "refresh-client -A '%2:continue'")
            && pane_shows(app, logs, "caught-up")
    });
    // Its screen as tmux has it, of nothing it printed before the pause.
    assert!(!pane_shows(&app, logs, "logs-pane"));
    assert!(!pane_shows(&app, logs, "keys:70"));
    let _ = std::fs::remove_file(&file);
}

#[test]
fn tmux_s_integration_off_detaches_tmux_as_it_starts_and_the_pane_tells_it() {
    let (file, script) = sending("off", "");
    let mut config = unpadded();
    config.terminal.tmux_integration = false;
    let (mut fake, mut app, window) = super::started_with_config(config, shell(&script));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    // No window of tmux's tabs opens meanwhile.
    let mut opened = false;
    run_until(&mut fake, &mut app, |fake, app| {
        opened |= fake.windows().count() > 1;
        app.workspace.pane(gateway).unwrap().gateway().is_none()
    });
    assert!(!opened);
    ended_of(
        &mut fake,
        &mut app,
        window,
        gateway,
        "[tmux: integration off, so its session runs on in tmux; set [terminal] \
         tmux-integration = true to turn it on]",
    );
    assert_eq!(sent(&file), ["detach-client"]);
    let _ = std::fs::remove_file(&file);
}

#[test]
fn a_tmux_session_attached_stays_as_tmux_s_integration_turns_off() {
    let (file, script) = sending("stays", "");
    let (mut fake, mut app, window) = started_with(shell(&script));
    let gateway = app.focused(window).unwrap();
    let tmux = attached(&mut fake, &mut app, window);
    app.config.terminal.tmux_integration = false;
    // tmux adds a window, which shows as a tab: the session stays.
    fake.send(&mut app, tmux, WindowEvent::Focused(true));
    fake.send(&mut app, tmux, typed(KeyCode::KeyW, "w", false));
    run_until(&mut fake, &mut app, |_, app| tabs(app, tmux).0.len() == 3);
    let state = app.workspace.pane(gateway).unwrap().gateway().unwrap();
    assert!(!state.detaching() && !state.off());
    assert!(
        !sent(&file).iter().any(|line| line == "detach-client"),
        "{:?}",
        sent(&file)
    );
    let _ = std::fs::remove_file(&file);
}

#[test]
fn a_tmux_older_than_3_2_is_detached_shows_no_tab_and_the_pane_tells_its_version() {
    let (file, script) = sending("old", "version=3.1\n");
    let (mut fake, mut app, window) = started_with(shell(&script));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    // No window of tmux's tabs opens meanwhile.
    let mut opened = false;
    run_until(&mut fake, &mut app, |fake, app| {
        opened |= fake.windows().count() > 1;
        app.workspace.pane(gateway).unwrap().gateway().is_none()
    });
    assert!(!opened);
    ended_of(
        &mut fake,
        &mut app,
        window,
        gateway,
        "[tmux 3.1 is older than 3.2, which Lokyr needs; its session runs on in tmux]",
    );
    assert_eq!(sent(&file), ["detach-client"]);
    let _ = std::fs::remove_file(&file);
}

/// A program that runs the tmux of [`TMUX`] as this machine's tmux, which
/// the system names `tmux`: of a link of that name to `/bin/sh`, in
/// `folder`, running its script there, of the variables `before` set
/// first, writing the commands to `sent`; and the script's path.
fn named_tmux(folder: &std::path::Path, before: &str, sent: &std::path::Path) -> Program {
    let link = folder.join("tmux");
    std::os::unix::fs::symlink("/bin/sh", &link).unwrap();
    let script = folder.join("tmux.sh");
    std::fs::write(
        &script,
        format!("{before}sent='{}'\n{TMUX}", sent.display()),
    )
    .unwrap();
    Program::command(link.to_str().unwrap(), [script.to_str().unwrap()])
}

/// The config that keeps the windows, whatever the system's settings say.
fn restoring() -> Config {
    let mut config = unpadded();
    config.app.restore_windows = lokyr_kernel::config::RestoreWindows::Always;
    config
}

/// The kept frame of `frame`.
fn kept_frame(frame: lokyr_platform_core::ScreenRect) -> windows::Frame {
    windows::Frame {
        x: frame.x,
        y: frame.y,
        width: frame.width,
        height: frame.height,
    }
}

#[test]
fn a_quit_detaches_tmux_and_keeps_this_machine_s_session_to_attach_again() {
    let base = super::real_directory("tmux-quit");
    let (state, file) = (base.join("state"), base.join("sent"));
    let program = named_tmux(&base, "socket=/tmp/lokyr-tests/tmux-quit\n", &file);
    let mut fake = Fake::default();
    let mut app = app(restoring(), program).with_state(Some(state.clone()));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    let tmux = attached(&mut fake, &mut app, window);
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(gateway)
            .unwrap()
            .gateway()
            .unwrap()
            .socket()
            == Some("/tmp/lokyr-tests/tmux-quit")
    });
    let frame = fake.window_frame(tmux).unwrap();
    // The quit asks nothing of tmux, whose session runs on.
    fake.send_app(&mut app, AppEvent::QuitRequested);
    assert!(fake.has_quit());
    assert!(fake.alerts().is_empty());
    // The gateway's window alone is kept, its pane of the session to
    // attach again and the frame of tmux's window; tmux's tabs are not.
    let kept = windows::read(&state).unwrap().unwrap();
    assert_eq!(kept.windows.len(), 1, "{kept:?}");
    assert_eq!(kept.windows[0].tabs.len(), 1);
    let windows::Layout::Pane {
        tmux: Some(session),
        ..
    } = &kept.windows[0].tabs[0].layout
    else {
        panic!("{kept:?}");
    };
    assert_eq!(
        *session,
        windows::Tmux {
            session: "work".to_owned(),
            socket: Some("/tmp/lokyr-tests/tmux-quit".to_owned()),
            frame: Some(kept_frame(frame)),
        }
    );
    // tmux's client detached, its session running on.
    run_until(&mut fake, &mut app, |_, _| {
        sent(&file).iter().any(|line| line == "detach-client")
    });
    assert_eq!(sent(&file), ["detach-client"]);
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn a_quit_keeps_no_session_of_a_gateway_of_another_program_and_asks_nothing() {
    // As `ssh host tmux -CC`: tmux under another program, here `perl`,
    // which no question names, and whose session no start attaches.
    let base = super::real_directory("tmux-quit-elsewhere");
    let (state, file) = (base.join("state"), base.join("sent"));
    let script = base.join("tmux.sh");
    std::fs::write(&script, format!("sent='{}'\n{TMUX}", file.display())).unwrap();
    let program = Program::command(
        "perl",
        [
            "-e",
            "system('/bin/sh', $ARGV[0]); sleep 60",
            script.to_str().unwrap(),
        ],
    );
    let mut fake = Fake::default();
    let mut app = app(restoring(), program).with_state(Some(state.clone()));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    attached(&mut fake, &mut app, window);
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace
            .pane(gateway)
            .is_some_and(|pane| pane.running().as_deref() == Some("perl"))
    });
    fake.send_app(&mut app, AppEvent::QuitRequested);
    assert!(fake.has_quit());
    assert!(fake.alerts().is_empty());
    let kept = windows::read(&state).unwrap().unwrap();
    assert_eq!(kept.windows.len(), 1, "{kept:?}");
    assert!(
        matches!(
            kept.windows[0].tabs[0].layout,
            windows::Layout::Pane { tmux: None, .. }
        ),
        "{kept:?}"
    );
    run_until(&mut fake, &mut app, |_, _| {
        sent(&file).iter().any(|line| line == "detach-client")
    });
    let _ = std::fs::remove_dir_all(base);
}

/// Keeps, in `state`, a window of a pane whose control mode attached
/// `session` of the server of `socket`, whose tmux window was at `frame`.
fn keep_gateway(state: &std::path::Path, session: &str, socket: &str, frame: windows::Frame) {
    let kept = windows::Kept::new(
        vec![windows::Window {
            frame: None,
            tabs: vec![windows::Tab {
                title: None,
                color: None,
                layout: windows::Layout::Pane {
                    directory: None,
                    scrollback: None,
                    command: None,
                    read_only: false,
                    tmux: Some(windows::Tmux {
                        session: session.to_owned(),
                        socket: Some(socket.to_owned()),
                        frame: Some(frame),
                    }),
                },
                active: 0,
                zoomed: None,
                pinned: false,
                group: None,
                floating: Vec::new(),
                floating_shown: true,
            }],
            active: 0,
            groups: Vec::new(),
            session: None,
        }],
        None,
    );
    windows::write(state, &kept).unwrap();
}

/// A program that keeps the first line typed into it in `typed`, then
/// runs the tmux of [`TMUX`], writing its commands to `sent`.
fn typed_then_tmux(
    folder: &std::path::Path,
    typed: &std::path::Path,
    sent: &std::path::Path,
) -> Program {
    let script = folder.join("tmux.sh");
    std::fs::write(&script, format!("sent='{}'\n{TMUX}", sent.display())).unwrap();
    shell(&format!(
        "IFS= read -r line; printf '%s\\n' \"$line\" > '{}'; exec /bin/sh '{}'",
        typed.display(),
        script.display()
    ))
}

#[test]
fn a_start_attaches_a_kept_tmux_session_again_its_window_where_it_was() {
    let base = super::real_directory("tmux-restore");
    let (state, typed_file, file) = (base.join("state"), base.join("typed"), base.join("sent"));
    let frame = windows::Frame {
        x: 310.0,
        y: 220.0,
        width: 700.0,
        height: 400.0,
    };
    keep_gateway(&state, "work", "/tmp/lokyr-tests/tmux-restore", frame);
    let program = typed_then_tmux(&base, &typed_file, &file);
    let mut fake = Fake::default();
    let mut app = app(restoring(), program).with_state(Some(state.clone()));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    // Its pane typed tmux's attach, as a shell reads it, which started the
    // control mode: tmux's window opens where it was.
    let tmux = attached(&mut fake, &mut app, window);
    assert_eq!(
        std::fs::read_to_string(&typed_file).unwrap(),
        "tmux -S /tmp/lokyr-tests/tmux-restore -CC attach -t '=work'\n"
    );
    let shown = fake.window_frame(tmux).unwrap();
    assert_eq!((shown.x, shown.y), (frame.x, frame.y));
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn a_start_attaches_no_kept_tmux_session_of_tmux_s_integration_off() {
    // Nothing is typed: the first line is ours.
    let frame = windows::Frame {
        x: 310.0,
        y: 220.0,
        width: 700.0,
        height: 400.0,
    };
    let base = super::real_directory("tmux-restore-off");
    let (state, typed_file, file) = (base.join("state"), base.join("typed"), base.join("sent"));
    keep_gateway(&state, "work", "/tmp/lokyr-tests/tmux-restore", frame);
    let mut config = restoring();
    config.terminal.tmux_integration = false;
    let program = typed_then_tmux(&base, &typed_file, &file);
    let mut fake = Fake::default();
    let mut app = app(config, program).with_state(Some(state.clone()));
    fake.start(&mut app);
    let window = fake.windows().next().unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(true));
    fake.send(&mut app, window, typed(KeyCode::KeyZ, "z", false));
    fake.send(&mut app, window, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |_, _| {
        std::fs::read_to_string(&typed_file).is_ok_and(|typed| typed.ends_with('\n'))
    });
    assert_eq!(std::fs::read_to_string(&typed_file).unwrap(), "z\n");
    let _ = std::fs::remove_dir_all(base);
}

#[test]
fn the_shell_menu_s_tmux_detaches_and_shows_the_gateway_and_the_title_names_the_session() {
    let (file, script) = sending("menu", "");
    let (mut fake, mut app, window) = started_with(shell(&script));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    fake.send(&mut app, window, WindowEvent::Frame);
    // The gateway's own window shows no tmux windows: dimmed.
    assert!(!fake.command_enabled(DETACH_TMUX));
    assert!(!fake.command_enabled(SHOW_TMUX_GATEWAY));
    let tmux = attached(&mut fake, &mut app, window);
    // tmux's window: the session's name, then its tab's, then tmux's size.
    let title = std::cell::RefCell::new(String::new());
    run_until_or(
        &mut fake,
        &mut app,
        |fake, _| {
            title.replace(fake.window(tmux).unwrap().title.clone());
            *title.borrow() == "work — logs — 80×24"
        },
        |_| title.borrow().clone(),
    );
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, tmux, WindowEvent::Focused(true));
    fake.send(&mut app, tmux, WindowEvent::Frame);
    assert!(fake.command_enabled(DETACH_TMUX));
    assert!(fake.command_enabled(SHOW_TMUX_GATEWAY));
    // Show Gateway brings the gateway's window forward, its pane with the
    // keyboard.
    fake.send_app(&mut app, AppEvent::Command(SHOW_TMUX_GATEWAY.to_owned()));
    assert_eq!(fake.focus_requests().last(), Some(&window));
    assert_eq!(app.focused(window), Some(gateway));
    // Detach detaches tmux's client, as Escape at the gateway does.
    fake.send_app(&mut app, AppEvent::Command(DETACH_TMUX.to_owned()));
    ended_of(
        &mut fake,
        &mut app,
        window,
        gateway,
        "[tmux: work detached; its programs run on in tmux]",
    );
    assert_eq!(sent(&file), ["detach-client"]);
    let _ = std::fs::remove_file(&file);
}
