//! The gateway against this machine's tmux, of a server of the test's own:
//! its socket and its config in a folder of their own, its panes running
//! `/bin/sh`, so that nothing of the machine's tmux nor of its shells'
//! startup files reaches it.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use lokyr_kernel::commands::{Args, Value};

use super::{layout, pane_shows, tabs, tmux_window};
use crate::app::DETACH_TMUX;
use crate::app::tests::*;

/// The variable that makes a machine of no tmux 3.2 or later fail these
/// tests rather than skip them, as CI and the container of Linux's checks
/// set it: `required`.
const REQUIRED: &str = "LOKYR_TEST_TMUX";

/// This machine's tmux, of version 3.2 or later, by its path; or none,
/// which a line tells, as the test skips; where [`REQUIRED`] is
/// `required`, none fails the test.
fn real_tmux() -> Option<PathBuf> {
    let found = Command::new("/bin/sh")
        .args(["-c", "command -v tmux"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .map(|out| PathBuf::from(String::from_utf8_lossy(&out.stdout).trim()))
        .filter(|path| path.is_absolute());
    let version = found
        .as_ref()
        .and_then(|path| Command::new(path).arg("-V").output().ok())
        .map(|out| String::from_utf8_lossy(&out.stdout).trim().to_owned());
    if version.as_deref().is_some_and(takes) {
        return found;
    }
    assert!(
        std::env::var(REQUIRED).as_deref() != Ok("required"),
        "{REQUIRED} is `required`, and this machine has no tmux 3.2 or later: {version:?}"
    );
    eprintln!("skipped: no tmux 3.2 or later on this machine ({version:?})");
    None
}

/// Whether `tmux -V`'s line, as `tmux 3.8a` or `tmux next-3.9`, tells
/// 3.2 or later.
fn takes(line: &str) -> bool {
    let version = line.trim_start_matches("tmux ").trim_start_matches("next-");
    let Some((major, minor)) = version.split_once('.') else {
        return false;
    };
    let minor: String = minor.chars().take_while(char::is_ascii_digit).collect();
    match (major.parse::<u32>(), minor.parse::<u32>()) {
        (Ok(major), Ok(minor)) => (major, minor) >= (3, 2),
        _ => false,
    }
}

/// A tmux server of the test's own, which goes as the test ends, however
/// it ends: its socket and its config in `folder`.
struct Server {
    tmux: PathBuf,
    folder: PathBuf,
}

impl Server {
    /// A folder of `name`'s own, of the server's config: its panes' shell
    /// `/bin/sh` of a prompt of its own, of no startup file.
    fn new(tmux: PathBuf, name: &str) -> Self {
        let folder = super::super::real_directory(name);
        std::fs::write(
            folder.join("tmux.conf"),
            "set -g default-shell /bin/sh\n\
             set -g default-command \"env -u ENV PS1='pane$ ' /bin/sh\"\n",
        )
        .unwrap();
        Self { tmux, folder }
    }

    /// The path of the server's socket.
    fn socket(&self) -> PathBuf {
        self.folder.join("s")
    }

    /// The path of the server's config.
    fn config(&self) -> PathBuf {
        self.folder.join("tmux.conf")
    }

    /// What `tmux` tells of `args`, run against the server, line by line.
    fn ask(&self, args: &[&str]) -> Vec<String> {
        let out = Command::new(&self.tmux)
            .arg("-S")
            .arg(self.socket())
            .args(args)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_owned)
            .collect()
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        let _ = Command::new(&self.tmux)
            .arg("-S")
            .arg(self.socket())
            .arg("kill-server")
            .output();
        let _ = std::fs::remove_dir_all(&self.folder);
    }
}

/// Whether `pane`'s screen, as its terminal has it, holds `text`: a pane
/// of a tab not shown yet has drawn no snapshot.
fn holds(app: &App, pane: PaneId, text: &str) -> bool {
    app.workspace
        .pane(pane)
        .and_then(lokyr_kernel::workspace::Pane::terminal)
        .is_some_and(|terminal| (0..terminal.rows()).any(|y| terminal.row_text(y).contains(text)))
}

/// `path` as a word of the shell, of single quotes.
fn quoted(path: &Path) -> String {
    format!("'{}'", path.display().to_string().replace('\'', r"'\''"))
}

#[test]
fn a_real_tmux_attaches_takes_lokyr_s_tabs_and_splits_detaches_and_attaches_again() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real");
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    // The gateway: `tmux -CC` of a new session; detached, a line, then
    // `tmux -CC attach` of the same once a line is typed.
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s real\n\
         echo once-detached\n\
         read go\n\
         {tmux} -S {socket} -CC attach -t '=real'\n\
         exec sleep 60",
        config = quoted(&server.config()),
    )));
    let gateway = app.focused(window).unwrap();
    // The attach: a window of tmux's tabs, of its one window.
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| tabs(app, tmux).0.len() == 1)
    });
    let shown = tmux_window(&fake, window).unwrap();
    assert_eq!(
        app.workspace
            .pane(gateway)
            .unwrap()
            .gateway()
            .unwrap()
            .session(),
        Some("real")
    );
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, shown, WindowEvent::Focused(true));
    // A pane's output: what is typed there goes to tmux's pane, whose shell
    // prints it.
    let first = layout(&app, shown, 0).first_pane();
    app.workspace
        .pane(first)
        .unwrap()
        .send_text("printf 'real-%s\\n' out\r");
    run_until(&mut fake, &mut app, |_, app| {
        pane_shows(app, first, "real-out")
    });
    // A split and a tab from Lokyr: tmux makes them, and Lokyr shows them.
    let right = Args::from([("direction".to_owned(), Value::String("right".to_owned()))]);
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        layout(app, shown, 0).panes().len() == 2
    });
    app.run(&mut fake, "tabs.new", Args::new());
    run_until(&mut fake, &mut app, |_, app| tabs(app, shown).0.len() == 2);
    let panes = server.ask(&["list-panes", "-s", "-t", "=real", "-F", "#{window_index}"]);
    assert_eq!(panes.len(), 3, "{panes:?}");
    // The detach: tmux's tabs close, its session runs on.
    fake.send_app(&mut app, AppEvent::Command(DETACH_TMUX.to_owned()));
    run_until_or(
        &mut fake,
        &mut app,
        |fake, app| {
            tmux_window(fake, window).is_none()
                && app.workspace.pane(gateway).unwrap().gateway().is_none()
                && pane_shows(app, gateway, "once-detached")
        },
        |app| {
            let pane = app.workspace.pane(gateway).unwrap();
            format!(
                "tmux's tabs {:?}, detaching {:?}, the gateway's {:?}, tmux's clients {:?}",
                app.workspace
                    .windows()
                    .map(|shown| shown.tabs().len())
                    .collect::<Vec<_>>(),
                pane.gateway()
                    .map(lokyr_kernel::workspace::Gateway::detaching),
                super::super::screen_of(pane),
                server.ask(&["list-clients"]),
            )
        },
    );
    assert!(pane_shows(&app, gateway, "[tmux: real detached;"));
    let windows = server.ask(&["list-windows", "-t", "=real"]);
    assert_eq!(windows.len(), 2, "{windows:?}");
    // The attach again: tmux's two windows as tabs, the first pane's screen
    // as tmux kept it.
    app.workspace.pane(gateway).unwrap().send_text("\n");
    let attached_again = |fake: &Fake, app: &App| {
        tmux_window(fake, window).is_some_and(|shown| {
            tabs(app, shown).0.len() == 2
                && holds(app, layout(app, shown, 0).first_pane(), "real-out")
        })
    };
    let seen = std::cell::RefCell::new(None);
    run_until_or(
        &mut fake,
        &mut app,
        |fake, app| {
            // What the window of tmux's tabs shows, as the failure tells it.
            *seen.borrow_mut() = tmux_window(fake, window).map(|shown| {
                let first = layout(app, shown, 0).first_pane();
                let screen = app.workspace.pane(first).map(super::super::screen_of);
                (tabs(app, shown).0.len(), screen)
            });
            attached_again(fake, app)
        },
        |app| {
            format!(
                "{:?}; the gateway's {:?}",
                seen.borrow(),
                app.workspace.pane(gateway).map(super::super::screen_of)
            )
        },
    );
}

/// The columns and rows of `pane`'s terminal.
fn grid_of(app: &App, pane: PaneId) -> Option<(u16, u16)> {
    app.workspace
        .pane(pane)
        .and_then(lokyr_kernel::workspace::Pane::terminal)
        .map(|terminal| (terminal.cols(), terminal.rows()))
}

/// A file in `folder` of what a program writes to show an image of 4 cells
/// by 2 in tmux, its number 42: the image, of a pixel, wrapped for the
/// terminal around tmux, whose cells the text shows, one more to the left
/// of its second row.
fn wrapped_image(folder: &Path) -> PathBuf {
    let cells = |marks: [char; 2], columns: usize| {
        let first = format!("\u{10EEEE}{}{}", marks[0], marks[1]);
        first + &"\u{10EEEE}".repeat(columns - 1)
    };
    let text = format!(
        "\x1bPtmux;\x1b\x1b_Ga=T,q=2,f=24,s=1,v=1,i=42,U=1,c=4,r=2;/wAA\x1b\x1b\\\x1b\\\
         \x1b[H\x1b[J\x1b[38;5;42m{}\r\n{}\x1b[0m\r\nimage-shown\r\n",
        cells(['\u{305}', '\u{305}'], 4),
        cells(['\u{30D}', '\u{30D}'], 3),
    );
    let file = folder.join("image");
    std::fs::write(&file, text).unwrap();
    file
}

/// The images that `pane` shows, each its id, its column and row, its
/// columns and rows, and its column and row in its whole.
#[expect(clippy::type_complexity, reason = "a tuple to compare")]
fn images_of(app: &App, pane: PaneId) -> Vec<(u32, (u16, i32), (u16, u16), Option<(u16, u16)>)> {
    let snapshot = app.workspace.pane(pane).unwrap().snapshot();
    snapshot
        .images()
        .iter()
        .map(|it| {
            let part = it.part.map(|part| (part.column, part.row));
            (
                it.image.id,
                (it.column, it.row),
                (it.columns, it.rows),
                part,
            )
        })
        .collect()
}

#[test]
fn a_real_tmux_pane_of_the_control_mode_shows_an_image_wrapped_for_its_terminal() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-image");
    let image = wrapped_image(&server.folder);
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s image\n\
         exec sleep 60",
        config = quoted(&server.config()),
    )));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| tabs(app, tmux).0.len() == 1)
    });
    let shown = tmux_window(&fake, window).unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, shown, WindowEvent::Focused(true));
    let pane = layout(&app, shown, 0).first_pane();
    app.workspace
        .pane(pane)
        .unwrap()
        .send_text(&format!("cat {}\r", quoted(&image)));
    run_until(&mut fake, &mut app, |_, app| {
        pane_shows(app, pane, "image-shown")
    });
    assert_eq!(
        images_of(&app, pane),
        [
            (42, (0, 0), (4, 1), Some((0, 0))),
            (42, (0, 1), (3, 1), Some((1, 1))),
        ]
    );
}

#[test]
fn a_real_tmux_in_a_pane_draws_the_cells_of_an_image_where_its_own_pane_is() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-cells");
    let image = wrapped_image(&server.folder);
    // Of 3.3 on, tmux passes nothing on unless it is told to.
    let mut config = std::fs::read_to_string(server.config()).unwrap();
    config.push_str("set -gq allow-passthrough on\n");
    std::fs::write(server.config(), config).unwrap();
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         read go\n\
         unset TMUX\n\
         exec {tmux} -u -S {socket} -f {config} new-session -s cells \\\n\
         \"echo inside; read go; cat {image}; exec sleep 60\"",
        tmux = quoted(&tmux),
        socket = quoted(&server.socket()),
        config = quoted(&server.config()),
        image = quoted(&image),
    )));
    // tmux takes the whole screen, once the window has started.
    let pane = app.focused(window).unwrap();
    app.workspace.pane(pane).unwrap().send_text("\n");
    // It drops what a program wraps for the terminal around it while none
    // is attached yet.
    run_until(&mut fake, &mut app, |_, app| {
        pane_shows(app, pane, "inside")
    });
    app.workspace.pane(pane).unwrap().send_text("\n");
    let whole = [
        (42, (0, 0), (4, 1), Some((0, 0))),
        (42, (0, 1), (3, 1), Some((1, 1))),
    ];
    let shows = |fake: &mut Fake, app: &mut App, expected: &[_]| {
        run_until_or(
            fake,
            app,
            |_, app| pane_shows(app, pane, "image-shown") && images_of(app, pane) == expected,
            |app| format!("{:?}", images_of(app, pane)),
        );
    };
    shows(&mut fake, &mut app, &whole);
    // A pane of tmux's before it, of 10 columns and a border: the image
    // goes with its text.
    server.ask(&[
        "split-window",
        "-h",
        "-b",
        "-l",
        "10",
        "-t",
        "=cells:",
        "sleep 60",
    ]);
    shows(
        &mut fake,
        &mut app,
        &whole.map(|(id, (column, row), size, part)| (id, (column + 11, row), size, part)),
    );
}

#[test]
fn a_real_tmux_pane_s_terminal_is_of_tmux_s_size_less_than_its_cell() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-border");
    // A status line on each pane's top border, which takes a row of the
    // panes at the window's top.
    let mut config = std::fs::read_to_string(server.config()).unwrap();
    config.push_str("set -g pane-border-status top\n");
    std::fs::write(server.config(), config).unwrap();
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s border\n\
         exec sleep 60",
        config = quoted(&server.config()),
    )));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| tabs(app, tmux).0.len() == 1)
    });
    let shown = tmux_window(&fake, window).unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, shown, WindowEvent::Focused(true));
    // Each pane, the first and one split after the attach, of tmux's
    // size, which its program is told.
    let right = Args::from([("direction".to_owned(), Value::String("right".to_owned()))]);
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        layout(app, shown, 0).panes().len() == 2
    });
    // tmux's panes' sizes, which its own client gives no room to, are
    // Lokyr's terminals' sizes, each told to its program.
    let tmux_sizes = |server: &Server| {
        let mut sizes: Vec<(u16, u16)> = server
            .ask(&["list-panes", "-a", "-F", "#{pane_width} #{pane_height}"])
            .iter()
            .map(|line| {
                let (columns, rows) = line.split_once(' ').unwrap();
                (columns.parse().unwrap(), rows.parse().unwrap())
            })
            .collect();
        sizes.sort_unstable();
        sizes
    };
    let lokyr_sizes = |app: &App| {
        let mut sizes: Vec<(u16, u16)> = layout(app, shown, 0)
            .panes()
            .into_iter()
            .filter_map(|pane| grid_of(app, pane))
            .collect();
        sizes.sort_unstable();
        sizes
    };
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| {
            let tmux = tmux_sizes(&server);
            tmux.len() == 2 && lokyr_sizes(app) == tmux
        },
        |app| format!("{:?} of tmux's {:?}", lokyr_sizes(app), tmux_sizes(&server)),
    );
    // tmux gives a pane's terminal its size after its layout, a while
    // later on Linux: the program sees it once tmux did. The line's echo
    // holds no `sized-N`, which its arithmetic makes.
    for (n, pane) in layout(&app, shown, 0).panes().into_iter().enumerate() {
        let (columns, rows) = grid_of(&app, pane).unwrap();
        app.workspace.pane(pane).unwrap().send_text(&format!(
            "until [ \"$(stty size)\" = '{rows} {columns}' ]; do sleep 0.1; done; echo sized-$((40 + {n}))\r"
        ));
        let told = format!("sized-{}", 40 + n);
        run_until_or(
            &mut fake,
            &mut app,
            |_, app| pane_shows(app, pane, &told),
            |app| {
                format!(
                    "{told}: {:?}",
                    app.workspace.pane(pane).map(super::super::screen_of)
                )
            },
        );
    }
}

#[test]
fn a_real_tmux_program_of_a_newline_in_its_name_leaves_the_control_mode_on() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-name");
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s name\n\
         exec sleep 60",
        config = quoted(&server.config()),
    )));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| tabs(app, tmux).0.len() == 1)
    });
    let shown = tmux_window(&fake, window).unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, shown, WindowEvent::Focused(true));
    // A program that names itself of a newline and tmux's end: its
    // `argv[0]`, which tmux tells on Linux, of its executable's name, such
    // as `perl5.34`, on macOS.
    let pane = layout(&app, shown, 0).first_pane();
    app.workspace
        .pane(pane)
        .unwrap()
        .send_text("perl -e '$0 = \"named\\n%exit\"; sleep 60'\r");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| {
            app.workspace
                .running(pane)
                .is_some_and(|name| name == "named%exit" || name.starts_with("perl"))
        },
        |app| format!("{:?}", app.workspace.running(pane)),
    );
    // The control mode on: a split goes to tmux, and shows.
    let right = Args::from([("direction".to_owned(), Value::String("right".to_owned()))]);
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        layout(app, shown, 0).panes().len() == 2
    });
    let gateway = app.focused(window).unwrap();
    assert_eq!(
        app.workspace
            .pane(gateway)
            .unwrap()
            .gateway()
            .unwrap()
            .session(),
        Some("name")
    );
}

#[test]
fn a_real_tmux_pane_s_query_has_tmux_s_answer_alone() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-query");
    // A script that asks the terminal's attributes, then reads the line
    // that the answers and the keys typed after them make, and counts the
    // answers, each ending in `c`.
    let script = server.folder.join("ask.sh");
    std::fs::write(
        &script,
        "stty -echo\n\
         printf '\\033[c'\n\
         echo asked\n\
         IFS= read -r line\n\
         stty echo\n\
         n=$(printf '%s' \"$line\" | tr -cd c | wc -c | tr -d ' ')\n\
         echo \"answers:$n\"\n",
    )
    .unwrap();
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s query\n\
         exec sleep 60",
        config = quoted(&server.config()),
    )));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| tabs(app, tmux).0.len() == 1)
    });
    let shown = tmux_window(&fake, window).unwrap();
    let pane = layout(&app, shown, 0).first_pane();
    app.workspace
        .pane(pane)
        .unwrap()
        .send_text(&format!("sh {}\r", quoted(&script)));
    run_until(&mut fake, &mut app, |_, app| pane_shows(app, pane, "asked"));
    app.workspace.pane(pane).unwrap().send_text("Z\r");
    run_until(&mut fake, &mut app, |_, app| {
        pane_shows(app, pane, "answers:")
    });
    assert!(pane_shows(&app, pane, "answers:1"));
}

#[test]
fn a_real_tmux_s_gateway_closed_closes_its_tabs_and_its_session_runs_on() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-closed");
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s closed\n\
         exec sleep 60",
        config = quoted(&server.config()),
    )));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| tabs(app, tmux).0.len() == 1)
    });
    // The gateway's window closed: tmux's tabs close with it, and tmux's
    // client goes of its PTY's end, its session running on.
    let gateway = app.focused(window);
    fake.send(&mut app, window, WindowEvent::CloseRequested);
    run_until_or(
        &mut fake,
        &mut app,
        |fake, _| fake.windows().next().is_none(),
        |app| {
            format!(
                "{:?}, the gateway's program {:?}",
                app.workspace
                    .windows()
                    .map(|shown| shown.tabs().len())
                    .collect::<Vec<_>>(),
                gateway.and_then(|pane| app.workspace.running(pane)),
            )
        },
    );
    let start = Instant::now();
    while !server.ask(&["list-clients"]).is_empty() {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "tmux's client stays"
        );
        std::thread::sleep(Duration::from_millis(50));
    }
    let sessions = server.ask(&["list-sessions", "-F", "#{session_name}"]);
    assert_eq!(sessions, ["closed"]);
}

/// What woke the app in a turn of its loop: a thread's wake, the timers
/// that fired, the windows that asked for a frame, each drawn.
fn turn(fake: &mut Fake, app: &mut App) -> Option<String> {
    let woke = fake.deliver_wake(app);
    let fired = fake.fire_timers(app, Instant::now());
    let asked: Vec<WindowId> = fake
        .windows()
        .filter(|&window| fake.window(window).unwrap().frame_requested)
        .collect();
    for &window in &asked {
        fake.send(app, window, WindowEvent::Frame);
    }
    (woke || fired > 0 || !asked.is_empty())
        .then(|| format!("woken: {woke}, timers fired: {fired}, frames: {asked:?}"))
}

/// Runs the app until it is at rest: no timer armed, and nothing woke it
/// for half a second; what still woke it, after 30 seconds.
fn rested(fake: &mut Fake, app: &mut App) {
    let deadline = Instant::now() + Duration::from_secs(30);
    let mut quiet = Instant::now();
    let mut last = None;
    loop {
        if let Some(woke) = turn(fake, app) {
            quiet = Instant::now();
            last = Some(woke);
        }
        if fake.timers().next().is_none() && quiet.elapsed() >= Duration::from_millis(500) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "never at rest: last {last:?}, timers {:?}",
            fake.timers().collect::<Vec<_>>()
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Runs the app for `long`, failing at the first thing that wakes it.
fn stays_at_rest(fake: &mut Fake, app: &mut App, long: Duration) {
    let end = Instant::now() + long;
    while Instant::now() < end {
        if let Some(woke) = turn(fake, app) {
            panic!("woken at rest: {woke}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_real_tmux_session_at_rest_wakes_lokyr_no_more_than_a_plain_pane() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-rest");
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    // A plain pane first, its shell waiting for a line; then `tmux -CC`.
    // The cursor blinks for a while after each key or output, of a pane of
    // tmux's as of any: not blinking, an app at rest wakes for nothing.
    let mut config = unpadded();
    config.cursor.blink = false;
    let program = shell(&format!(
        "echo ready\n\
         read go\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s rest\n\
         exec sleep 60",
        config = quoted(&server.config()),
    ));
    let (mut fake, mut app, window) = started_with_config(config, program);
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let gateway = app.focused(window).unwrap();
    // The plain pane: at rest, no timer armed and nothing that wakes it.
    rested(&mut fake, &mut app);
    stays_at_rest(&mut fake, &mut app, Duration::from_secs(2));
    // tmux's session, attached and settled, its window focused: alike.
    app.workspace.pane(gateway).unwrap().send_text("\n");
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|shown| {
            tabs(app, shown).0.len() == 1 && holds(app, layout(app, shown, 0).first_pane(), "pane$")
        })
    });
    let shown = tmux_window(&fake, window).unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, shown, WindowEvent::Focused(true));
    rested(&mut fake, &mut app);
    stays_at_rest(&mut fake, &mut app, Duration::from_secs(2));
}

#[test]
fn tmux_s_version_line_is_taken_from_3_2() {
    assert!(takes("tmux 3.8a"));
    assert!(takes("tmux 3.2"));
    assert!(takes("tmux next-3.9"));
    assert!(takes("tmux 10.0"));
    assert!(!takes("tmux 3.1c"));
    assert!(!takes("tmux 2.9"));
    assert!(!takes("tmux master"));
    assert!(!takes(""));
}

#[test]
fn a_real_tmux_pane_s_password_prompt_hides_its_input_from_the_broadcast() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-hidden");
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -f {config} -CC new-session -s hidden\n\
         exec sleep 60",
        config = quoted(&server.config()),
    )));
    run_until(&mut fake, &mut app, |fake, app| {
        tmux_window(fake, window).is_some_and(|tmux| tabs(app, tmux).0.len() == 1)
    });
    let shown = tmux_window(&fake, window).unwrap();
    fake.send(&mut app, window, WindowEvent::Focused(false));
    fake.send(&mut app, shown, WindowEvent::Focused(true));
    let right = Args::from([("direction".to_owned(), Value::String("right".to_owned()))]);
    app.run(&mut fake, "splits.split", right);
    run_until(&mut fake, &mut app, |_, app| {
        layout(app, shown, 0).panes().len() == 2
    });
    let tab_window = app.windows[&shown].window;
    let typing = app.workspace.focused(tab_window).unwrap().id();
    let panes = layout(&app, shown, 0).panes();
    let other = *panes.iter().find(|&&pane| pane != typing).unwrap();
    // The tab's broadcast takes both of tmux's panes.
    assert!(
        app.workspace
            .set_broadcast(tab_window, lokyr_kernel::plugins::host::BroadcastTo::Tab)
    );
    let mut both = app.workspace.broadcast_panes(typing);
    both.sort_unstable();
    let mut expected = panes.clone();
    expected.sort_unstable();
    assert_eq!(both, expected);
    // A password's prompt in tmux's pane, as tmux's terminal tells it once
    // tmux told the pane's device: hidden, of secure input as a key comes,
    // and the broadcast holds the keys back from the pane that hides not.
    // The line's echo holds no `hidden`, which the quotes break.
    app.workspace
        .pane(typing)
        .unwrap()
        .send_text("stty -echo; echo hid''den; read line; stty echo; echo sh''own\r");
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| {
            pane_shows(app, typing, "hidden") && app.workspace.pane(typing).unwrap().hides_input()
        },
        |app| {
            format!(
                "hides {:?}: {:?}",
                app.workspace
                    .pane(typing)
                    .map(lokyr_kernel::workspace::Pane::hides_input),
                app.workspace.pane(typing).map(super::super::screen_of)
            )
        },
    );
    assert!(!app.workspace.pane(other).unwrap().hides_input());
    assert_eq!(app.workspace.broadcast_panes(typing), [typing]);
    fake.send(&mut app, shown, typed(KeyCode::KeyX, "x", false));
    assert!(fake.secure_input().0);
    // The prompt's end: shown again, of no secure input.
    fake.send(&mut app, shown, typed(KeyCode::Enter, "\r", false));
    run_until(&mut fake, &mut app, |fake, app| {
        pane_shows(app, typing, "shown")
            && !app.workspace.pane(typing).unwrap().hides_input()
            && !fake.secure_input().0
    });
}

#[test]
fn a_real_tmux_attach_of_a_session_that_is_gone_tells_tmux_s_words() {
    let Some(tmux) = real_tmux() else {
        return;
    };
    let server = Server::new(tmux.clone(), "tmux-real-gone");
    // A server of another session, as one that outlived the attached one.
    let config = server.config();
    let config = config.to_str().unwrap();
    server.ask(&["-f", config, "new-session", "-d", "-s", "other"]);
    let (tmux, socket) = (quoted(&tmux), quoted(&server.socket()));
    let (mut fake, mut app, window) = started_with(shell(&format!(
        "echo ready\n\
         unset TMUX\n\
         {tmux} -S {socket} -CC attach -t '=gone'\n\
         echo after\n\
         exec sleep 60",
    )));
    let gateway = app.focused(window).unwrap();
    run_until_or(
        &mut fake,
        &mut app,
        |_, app| pane_shows(app, gateway, "after"),
        |app| {
            format!(
                "{:?}",
                app.workspace.pane(gateway).map(super::super::screen_of)
            )
        },
    );
    assert!(
        pane_shows(&app, gateway, "[tmux: can't find session: gone]"),
        "{:?}",
        app.workspace.pane(gateway).map(super::super::screen_of)
    );
}
