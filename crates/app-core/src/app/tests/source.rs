//! A pane whose program runs elsewhere, of a source rather than a PTY: its
//! output drawn, the keys, the pastes, the plugins' text and the
//! terminal's replies given to its sink, and its closing, which asks
//! nothing and lets its source go.

use std::io::Write;
use std::sync::Mutex;

use lokyr_kernel::workspace::Source;
use lokyr_platform_core::KeyCode;

use super::*;

/// What a source's pane writes, as its sink takes it.
#[derive(Clone, Default)]
struct Sink(Arc<Mutex<Vec<u8>>>);

impl Sink {
    /// Whether what it took holds `wanted`.
    fn holds(&self, wanted: &[u8]) -> bool {
        self.0
            .lock()
            .unwrap()
            .windows(wanted.len())
            .any(|window| window == wanted)
    }
}

impl Write for Sink {
    fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
        self.0.lock().unwrap().extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

/// A pane of a source in a new tab of `window`, which shows it: its id,
/// its source, and its sink.
fn source_tab(fake: &mut Fake, app: &mut App, window: WindowId) -> (PaneId, Source, Sink) {
    let shown = app.windows[&window].window;
    let grid = app.pane(window).grid();
    let id = PaneId::new();
    let wake = Arc::new(PaneWake::default());
    let woken = Arc::clone(&wake);
    let waker = fake.waker();
    let sink = Sink::default();
    let (pane, source) = Pane::of_source(
        id,
        &Environment::default(),
        &app.settings(),
        grid,
        &lokyr_vt_core::terminal::Colors::default(),
        &app.texts,
        sink.clone(),
        |_| {},
        move || {
            woken.wake();
            waker.wake();
        },
    );
    app.pane_wakes.insert(id, wake);
    let tab = app.workspace.open_tab(shown, pane, 1).unwrap();
    app.workspace.activate_tab(tab);
    fake.send(app, window, WindowEvent::Frame);
    (id, source.expect("the source"), sink)
}

#[test]
fn a_pane_of_a_source_is_drawn_typed_into_and_closed() {
    let (mut fake, mut app, window) = focused_with(shell("echo ready; exec sleep 60"));
    let (pane, source, sink) = source_tab(&mut fake, &mut app, window);
    assert_eq!(app.focused(window), Some(pane));
    // Its output, drawn.
    assert!(source.push(b"from elsewhere\r\n"));
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, window)
            .iter()
            .any(|line| line.contains("from elsewhere"))
    });
    // A key, a paste and a plugin's text.
    fake.send(&mut app, window, typed(KeyCode::KeyK, "k", false));
    run_until(&mut fake, &mut app, |_, _| sink.holds(b"k"));
    fake.set_clipboard_text("pasted");
    fake.send(&mut app, window, command_key(KeyCode::KeyV, "v"));
    run_until(&mut fake, &mut app, |_, _| sink.holds(b"pasted"));
    app.workspace.pane(pane).unwrap().send_text("sent");
    run_until(&mut fake, &mut app, |_, _| sink.holds(b"sent"));
    // A query of its program's, which the terminal that the program runs
    // under answers, not this one.
    assert!(source.push(b"\x1b[c asked\r\n"));
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, window)
            .iter()
            .any(|line| line.contains("asked"))
    });
    fake.send(&mut app, window, typed(KeyCode::KeyQ, "q", false));
    run_until(&mut fake, &mut app, |_, _| sink.holds(b"q"));
    // No reply to DA1, of sixel or not.
    assert!(!sink.holds(b"\x1b[?62;"));
    // Nothing runs here that its closing would end: ⌘W asks nothing; kept
    // a while to give back, then closed for good, its source learns that
    // no one reads it.
    assert_eq!(app.workspace.pane(pane).unwrap().running(), None);
    fake.send(&mut app, window, command_key(KeyCode::KeyW, "w"));
    assert!(fake.alerts().is_empty());
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_none()
    });
    assert!(app.workspace.keeps_closed_pane(pane));
    assert!(source.push(b"read still"));
    // Its time up, as the app's timer closes it.
    let gone = app.workspace.drop_closed_tabs(Instant::now(), true);
    assert_eq!(gone, [pane]);
    app.forget_panes(&gone);
    run_until(&mut fake, &mut app, |_, _| !source.push(b"to no one"));
}

#[test]
fn a_pane_of_a_source_that_ended_keeps_its_screen_of_no_wait() {
    let (mut fake, mut app, window) = focused_with(shell("echo ready; exec sleep 60"));
    let (pane, source, _sink) = source_tab(&mut fake, &mut app, window);
    assert!(source.push(b"last words\r\n"));
    // Of no status, which a source may not know: no wait for one.
    source.end(None);
    let ended = app.texts.text("program-ended");
    run_until(&mut fake, &mut app, |_, app| {
        screen(app, window).iter().any(|line| line.contains(&ended))
    });
    let shown = screen(&app, window);
    assert!(
        shown.iter().any(|line| line.contains("last words")),
        "{shown:?}"
    );
    // A key closes it, as after a program that ended.
    fake.send(&mut app, window, typed(KeyCode::KeyK, "k", false));
    run_until(&mut fake, &mut app, |_, app| {
        app.workspace.pane(pane).is_none()
    });
}
