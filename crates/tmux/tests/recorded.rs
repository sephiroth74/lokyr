//! The client against sessions of tmux's control mode, recorded of tmux
//! 3.8a: `tests/data/README.md` tells how.

use lokyr_tmux::{
    Client, Command, CursorShape, Direction, Event, Notification, PaneId, PaneState, Reply,
    SessionId, WindowId, capture_commands, captured_of, drawn, new_pane_of, new_window_of,
    windows_of,
};

/// A recording's bytes between the control mode's start and its end, and
/// its command lines.
fn recording(n: u32) -> (Vec<u8>, Vec<String>) {
    let data = std::fs::read(format!(
        "{}/tests/data/control-mode-{n}.bin",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    let data = data
        .strip_prefix(b"\x1bP1000p")
        .expect("the control mode's start")
        .to_vec();
    let data = data
        .strip_suffix(b"\x1b\\")
        .expect("the control mode's end")
        .to_vec();
    let commands = std::fs::read_to_string(format!(
        "{}/tests/data/control-mode-{n}.commands",
        env!("CARGO_MANIFEST_DIR")
    ))
    .unwrap();
    (data, commands.lines().map(str::to_owned).collect())
}

/// The events of recording `n`, its bytes fed `chunk` at a time, each
/// reply of its command's line.
fn events_of(n: u32, chunk: usize) -> Vec<Event<String>> {
    let (data, commands) = recording(n);
    let mut client = Client::new();
    for line in commands {
        // The recording wrote its own lines; the tag alone matters here.
        client.send(&Command::select_pane(PaneId(0)), line);
    }
    let mut events = Vec::new();
    for bytes in data.chunks(chunk) {
        client.feed(bytes, |event| events.push(event));
    }
    assert_eq!(
        client.waiting(),
        0,
        "every command of recording {n} has its reply"
    );
    events
}

fn reply_of<'a>(events: &'a [Event<String>], command: &str) -> &'a lokyr_tmux::Reply {
    events
        .iter()
        .find_map(|event| match event {
            Event::Reply { tag, reply } if tag == command => Some(reply),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no reply of {command}"))
}

fn notifications(events: &[Event<String>]) -> Vec<&Notification> {
    events
        .iter()
        .filter_map(|event| match event {
            Event::Notification(notification) => Some(notification),
            _ => None,
        })
        .collect()
}

/// The bytes of `pane`'s output, of `%output` and `%extended-output`.
fn output_of(events: &[Event<String>], of: PaneId) -> Vec<u8> {
    let mut bytes = Vec::new();
    for notification in notifications(events) {
        match notification {
            Notification::Output { pane, data }
            | Notification::ExtendedOutput { pane, data, .. }
                if *pane == of =>
            {
                bytes.extend_from_slice(data);
            }
            _ => {}
        }
    }
    bytes
}

#[test]
fn every_line_of_every_recording_reads() {
    for n in 1..=4 {
        let events = events_of(n, usize::MAX);
        let mut unasked = 0;
        for event in &events {
            match event {
                Event::Unasked(reply) => {
                    assert!(!reply.guard.sent(), "recording {n}: {reply:?}");
                    unasked += 1;
                }
                Event::Malformed { line, why } => {
                    panic!("recording {n}: {why}: {:?}", String::from_utf8_lossy(line))
                }
                Event::Stray(line) => panic!("recording {n}: {:?}", String::from_utf8_lossy(line)),
                Event::Notification(Notification::Other { name, .. }) => {
                    panic!("recording {n}: %{name}")
                }
                Event::Reply { .. } | Event::Notification(_) => {}
            }
        }
        // The command that started the client.
        assert_eq!(unasked, 1, "recording {n}");
        assert!(
            matches!(
                events.last(),
                Some(Event::Notification(Notification::Exit { reason: None }))
            ),
            "recording {n}"
        );
    }
}

#[test]
fn bytes_read_alike_however_they_come() {
    for n in 1..=4 {
        let whole = events_of(n, usize::MAX);
        for chunk in [1, 2, 3, 7, 64, 1000] {
            assert_eq!(
                events_of(n, chunk),
                whole,
                "recording {n} in chunks of {chunk}"
            );
        }
    }
}

#[test]
fn the_first_recording_s_replies_and_notifications() {
    let events = events_of(1, usize::MAX);
    let failed = reply_of(&events, "not-a-command");
    assert!(failed.failed);
    assert_eq!(
        failed.lines,
        [b"parse error: unknown command: not-a-command".to_vec()]
    );
    assert_eq!(
        reply_of(
            &events,
            "display-message -p '#{pane_id} #{pane_width}x#{pane_height}'"
        )
        .lines,
        [b"%1 30x30".to_vec()]
    );
    assert_eq!(
        new_window_of(&reply_of(&events, "new-window -P -F '#{window_id} #{pane_id}'").lines),
        Some((WindowId(1), PaneId(1)))
    );
    assert_eq!(
        new_pane_of(&reply_of(&events, "split-window -v -t %2 -P -F '#{pane_id}'").lines),
        Some(PaneId(3))
    );
    let notifications = notifications(&events);
    let nested = notifications
        .iter()
        .find_map(|notification| match notification {
            Notification::LayoutChange { window, layout, .. } if layout.panes().len() == 3 => {
                Some((*window, layout))
            }
            _ => None,
        })
        .unwrap();
    assert_eq!(nested.0, WindowId(1));
    assert_eq!(nested.1.panes(), [PaneId(1), PaneId(2), PaneId(3)]);
    for expected in [
        Notification::WindowRenamed {
            window: WindowId(1),
            name: "two words".into(),
        },
        Notification::WindowPaneChanged {
            window: WindowId(1),
            pane: PaneId(1),
        },
        Notification::PaneModeChanged { pane: PaneId(1) },
        Notification::UnlinkedWindowAdd {
            window: WindowId(3),
        },
        Notification::SessionRenamed {
            session: SessionId(0),
            name: "renamed".into(),
        },
        Notification::WindowClose {
            window: WindowId(1),
        },
        Notification::Pause { pane: PaneId(0) },
        Notification::Continue { pane: PaneId(0) },
    ] {
        assert!(notifications.contains(&&expected), "{expected:?}");
    }
    let output = output_of(&events, PaneId(0));
    let text = String::from_utf8_lossy(&output);
    assert!(text.contains("\t\x1b[1mb\x1b[0m\\\r\n"), "{text:?}");
    assert!(
        text.contains("y\r\ny\r\n"),
        "the held output, of %extended-output"
    );
}

#[test]
fn the_second_recording_s_sessions() {
    let events = events_of(2, usize::MAX);
    assert_eq!(
        reply_of(&events, "new-session -d -s other").lines,
        [b"duplicate session: other".to_vec()]
    );
    assert_eq!(
        reply_of(&events, "list-sessions -F '#{session_id} #{session_name}'")
            .lines
            .len(),
        4
    );
    let notifications = notifications(&events);
    for expected in [
        Notification::UnlinkedWindowClose {
            window: WindowId(2),
        },
        Notification::SessionChanged {
            session: SessionId(3),
            name: "third".into(),
        },
        Notification::SessionChanged {
            session: SessionId(2),
            name: "rec".into(),
        },
    ] {
        assert!(notifications.contains(&&expected), "{expected:?}");
    }
}

#[test]
fn the_third_recording_s_text_comes_as_it_was_written() {
    let events = events_of(3, usize::MAX);
    assert!(
        String::from_utf8(output_of(&events, PaneId(0)))
            .unwrap()
            .contains("é ✔\r\n")
    );
}

#[test]
fn the_builders_write_the_recorded_lines_and_read_their_replies() {
    let (_, commands) = recording(4);
    let built = [
        Command::send_keys(
            PaneId(0),
            b"printf '\\303\\251\\t\\033[1mb\\033[0m\\\\\\n'\r",
        )
        .remove(0),
        Command::new_window(),
        Command::split_window(PaneId(1), Direction::Horizontal),
        Command::split_window(PaneId(2), Direction::Vertical),
        Command::rename_window(WindowId(1), "it's #1; $HOME ~ {x}").unwrap(),
    ];
    for (command, line) in built.iter().zip(&commands) {
        assert_eq!(command.line(), line);
    }
    // The capture's line, of the history and the screen at once, is the
    // recording's own; the attach's captures are recording 5's.
    let capture = "capture-pane -p -e -C -J -t %0 -S -5";
    for (command, line) in [
        Command::list_windows().line(),
        Command::resize_pane(PaneId(1), 30, 12).line(),
        Command::select_window(WindowId(0)).line(),
        capture,
        Command::kill_pane(PaneId(3)).line(),
        Command::kill_window(WindowId(1)).line(),
    ]
    .iter()
    .zip(&commands[6..])
    {
        assert_eq!(command, line);
    }

    let events = events_of(4, usize::MAX);
    assert_eq!(
        new_window_of(&reply_of(&events, Command::new_window().line()).lines),
        Some((WindowId(1), PaneId(1)))
    );
    assert_eq!(
        new_pane_of(
            &reply_of(
                &events,
                Command::split_window(PaneId(1), Direction::Horizontal).line()
            )
            .lines
        ),
        Some(PaneId(2))
    );
    let windows = windows_of(&reply_of(&events, Command::list_windows().line()).lines).unwrap();
    assert_eq!(windows.len(), 2);
    assert_eq!(
        (
            windows[0].window,
            windows[0].active,
            windows[0].name.as_str()
        ),
        (WindowId(0), false, "a@0b")
    );
    assert_eq!(windows[1].name, "it's #1; $HOME ~ {x}");
    assert_eq!((windows[1].width, windows[1].height), (80, 24));
    assert_eq!(windows[1].layout.panes(), [PaneId(1), PaneId(2), PaneId(3)]);
    let rows = captured_of(&reply_of(&events, capture).lines);
    assert_eq!(rows.len(), 24);
    assert_eq!(rows[1], "é\t\x1b[1mb\x1b[0m\\".as_bytes());
    assert!(
        notifications(&events).contains(&&Notification::WindowRenamed {
            window: WindowId(1),
            name: "it's #1; $HOME ~ {x}".into()
        })
    );
}

/// The replies of the captures of `pane` in `events`, as
/// [`capture_commands`] writes them, of 2000 rows of history.
fn captures_of(events: &[Event<String>], pane: PaneId) -> Vec<Reply> {
    capture_commands(pane, 2000)
        .iter()
        .map(|command| reply_of(events, command.line()).clone())
        .collect()
}

#[test]
fn a_pane_s_captures_tell_its_history_its_screens_and_its_modes() {
    let (_, commands) = recording(5);
    for (pane, at) in [(PaneId(0), 5), (PaneId(1), 9)] {
        for (command, line) in capture_commands(pane, 2000).iter().zip(&commands[at..]) {
            assert_eq!(command.line(), line);
        }
    }
    let events = events_of(5, 7);
    // A shell's pane, of nine rows of history.
    let shell = captures_of(&events, PaneId(0));
    let state = PaneState::of(&shell[0].lines).unwrap();
    assert_eq!((state.width, state.height, state.history), (80, 24, 9));
    assert!(!state.alternate);
    assert_eq!(state.cursor, (2, 23));
    assert_eq!(state.scroll_region, (0, 23));
    assert_eq!(state.cursor_shape, None);
    assert!(state.cursor_visible && state.wrap && !state.mouse_button);
    let bytes = drawn(&shell).unwrap();
    assert!(bytes.starts_with(b"$ seq 1 30; printf"));
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("\r\n8\r\n9\r\n"), "{text}");
    assert!(text.contains("\x1b[1m\x1b[31mred\x1b[0m \x1b[44mblue\x1b[49m\x1b[0m\r\n$"));
    assert!(text.ends_with("\x1b[24;3H"), "{text}");
    // A program's alternate screen and its modes, of no history: tmux's
    // row in its place is not drawn.
    let program = captures_of(&events, PaneId(1));
    let state = PaneState::of(&program[0].lines).unwrap();
    assert_eq!(state.history, 0);
    assert!(state.alternate);
    assert_eq!(state.saved_cursor, (0, 2));
    assert_eq!(state.cursor, (8, 6));
    assert_eq!(state.scroll_region, (1, 19));
    assert_eq!(state.cursor_shape, Some((CursorShape::Bar, true)));
    assert!(state.cursor_keys && state.keypad && state.bracketed_paste);
    assert!(state.mouse_button && state.mouse_sgr && !state.mouse_standard);
    let bytes = drawn(&program).unwrap();
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.starts_with("$ printf"), "{text}");
    // The typed command's and the alternate screen's, not the history's.
    assert_eq!(text.matches("vim-like").count(), 2, "{text}");
    assert!(
        text.contains("\x1b[3;1H\x1b[?1049h\x1b[Hvim-like\r\n"),
        "{text}"
    );
    assert!(
        text.ends_with(concat!(
            "\x1b[2;20r\x1b[7;9H\x1b[5 q\x1b[?1h\x1b=",
            "\x1b[?1002h\x1b[?1006h\x1b[?2004h"
        )),
        "{text}"
    );
}
