//! tmux's control mode: any bytes, in reads of any length, read by a
//! client that waits for replies, every reply read as each command's;
//! each read taken whole until `%exit`, which ends what the client takes.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lokyr_tmux::{
    Client, Command, Direction, Event, Layout, Notification, PaneId, captured_of, new_pane_of,
    new_window_of, windows_of,
};

fuzz_target!(|data: &[u8]| {
    // The first byte, the length of each read.
    let Some((&chunk, data)) = data.split_first() else {
        return;
    };
    let mut client = Client::new();
    let commands = [
        Command::list_windows(),
        Command::new_window(),
        Command::split_window(PaneId(0), Direction::Horizontal),
        Command::capture_pane(PaneId(0), 10),
    ];
    for round in 0..4 {
        for (index, command) in commands.iter().enumerate() {
            client.send(command, (round, index));
        }
    }
    for bytes in data.chunks(usize::from(chunk).max(1)) {
        let exited = client.exited();
        let taken = client.feed(bytes, |event| match event {
            Event::Reply { tag: (_, index), reply } => match index {
                0 => {
                    if let Some(windows) = windows_of(&reply.lines) {
                        for window in windows {
                            again(&window.layout);
                        }
                    }
                }
                1 => {
                    let _ = new_window_of(&reply.lines);
                }
                2 => {
                    let _ = new_pane_of(&reply.lines);
                }
                _ => {
                    let rows = captured_of(&reply.lines);
                    assert_eq!(rows.len(), reply.lines.len());
                }
            },
            Event::Notification(Notification::LayoutChange { layout, visible, .. }) => {
                again(&layout);
                if let Some(visible) = visible {
                    again(&visible);
                }
            }
            _ => {}
        });
        if exited {
            assert_eq!(taken, 0);
        } else if !client.exited() {
            assert_eq!(taken, bytes.len());
        } else {
            assert!(taken <= bytes.len());
        }
    }
    // A client that exited took no line's start after its `%exit`.
    if client.exited() {
        assert!(client.take_partial().is_empty());
    }
});

/// A layout read back of its own text, alike.
fn again(layout: &Layout) {
    assert_eq!(Layout::parse(&layout.to_string()).as_ref(), Ok(layout));
}
