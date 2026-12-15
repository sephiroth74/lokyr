//! tmux's layouts: any text after a checksum of its own, so that the
//! parser reads past the checksum; a layout that reads reads back of its
//! own text, and its splits hold its panes in order, of shares within 0 and 1.

#![no_main]

use libfuzzer_sys::fuzz_target;
use lokyr_tmux::{Layout, Split, checksum};

fuzz_target!(|data: &[u8]| {
    let Ok(body) = std::str::from_utf8(data) else {
        return;
    };
    let text = format!("{:04x},{body}", checksum(body.as_bytes()));
    let Ok(layout) = Layout::parse(&text) else {
        return;
    };
    // Its own text, of no leading zeros, reads as it.
    assert_eq!(Layout::parse(&layout.to_string()).as_ref(), Ok(&layout));
    let mut panes = Vec::new();
    let mut splits = vec![layout.splits()];
    while let Some(split) = splits.pop() {
        match split {
            Split::Pane(pane) => panes.push(pane),
            Split::Parts {
                share, first, second, ..
            } => {
                assert!(share > 0.0 && share < 1.0, "{share}");
                splits.push(*second);
                splits.push(*first);
            }
        }
    }
    assert_eq!(panes, layout.panes());
});
