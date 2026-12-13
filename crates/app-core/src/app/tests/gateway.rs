//! A pane whose program runs tmux's control mode: its gateway, which
//! accessibility tells by its band's title, Escape detaching tmux's
//! client and X ending the control mode, the pane a terminal again.

use accesskit::Role;
use lokyr_platform_core::KeyCode;

use super::*;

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
    // As `tmux -CC`: the control mode's start, then tmux's session.
    let (mut fake, mut app, window) = started_with(shell(
        r"echo ready; printf '\033P1000p%%session-changed $1 work\r\n'; exec sleep 60",
    ));
    fake.send(&mut app, window, WindowEvent::Focused(true));
    let pane = app.focused(window).unwrap();
    assert!(fake.ask_accessibility(&mut app, window));
    run_until(&mut fake, &mut app, |fake, _| {
        label(fake, window).as_deref() == Some("Terminal, tmux: work attached")
    });
    // Another key does nothing there; Escape detaches tmux's client.
    fake.send(&mut app, window, typed(KeyCode::KeyA, "a", false));
    let gateway = app.workspace.pane(pane).unwrap().gateway().unwrap();
    assert!(!gateway.detaching());
    fake.send(&mut app, window, typed(KeyCode::Escape, "\u{1b}", false));
    run_until(&mut fake, &mut app, |fake, _| {
        label(fake, window).as_deref() == Some("Terminal, tmux: detaching…")
    });
    // X ends the control mode of Lokyr's side: a terminal again.
    fake.send(&mut app, window, typed(KeyCode::KeyX, "x", false));
    run_until(&mut fake, &mut app, |fake, app| {
        app.workspace.pane(pane).unwrap().gateway().is_none()
            && label(fake, window).as_deref() == Some("Terminal")
    });
}

#[test]
fn a_gateway_s_band_lies_across_its_pane_s_middle() {
    let (mut fake, mut app, window) = super::scrollbars::drawn(
        Config::default(),
        shell(r"printf '\033P1000p%%session-changed $1 work\r\n'; exec sleep 60"),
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
