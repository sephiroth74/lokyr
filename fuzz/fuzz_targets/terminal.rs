//! Feeds arbitrary bytes to the VT core's terminal, with every option that
//! lets programs do more turned on, so that no input makes it panic: the
//! strings, the reports and the window's operations too, which the
//! differential target leaves out or cannot compare.
//!
//! The input's first byte picks the size, and the terminal is resized
//! halfway, so that the reflow meets the input too. A snapshot is taken at
//! each end, and the animations play between them. The user drags from the
//! terminal after its first quarter, and a drag that the input asks for
//! starts.

#![no_main]

use std::time::{Duration, Instant};

use libfuzzer_sys::fuzz_target;
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{Options, Snapshot, Terminal, uri_list};

fuzz_target!(|data: &[u8]| {
    let Some((&size, rest)) = data.split_first() else {
        return;
    };
    let (cols, rows) = (u16::from(size % 32) + 1, u16::from(size / 32) + 1);
    let options = Options {
        title_reports: true,
        clipboard_reads: true,
        rectangle_checksums: true,
        window_ops: true,
        image_files: true,
        ..Options::default()
    };
    let mut terminal = Terminal::new(cols, rows, options);
    terminal.set_cell_size(8, 16);
    terminal.set_display_size(800, 480);
    terminal.set_takes_drops(true);
    let mut parser = Parser::new();
    let (first, second) = rest.split_at(rest.len() / 2);
    let (offers, dragged) = first.split_at(first.len() / 2);
    parser.advance(&mut terminal, offers);
    terminal.pull_drag();
    parser.advance(&mut terminal, dragged);
    // The file of an image that the input names, of the input's own bytes.
    if terminal.take_image_file().is_some() {
        terminal.give_image_file(Some(second.to_vec()));
    }
    terminal.take_replies();
    terminal.take_events();
    terminal.take_drop_requests();
    terminal.take_drag_requests();
    terminal.start_drag(&[0, 1], 0);
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    let start = Instant::now();
    terminal.play_images(start);
    terminal.resize(cols + 5, rows + 3);
    parser.advance(&mut terminal, second);
    terminal.play_images(start + Duration::from_millis(500));
    terminal.snapshot(&mut snapshot);
    terminal.take_replies();
    terminal.take_events();
    terminal.take_drop_requests();
    terminal.take_drag_requests();
    // The data of its types, of the input's own again.
    if terminal.start_drag(&[0, 1], 0) {
        parser.advance(&mut terminal, rest);
        terminal.take_drag_requests();
        terminal.end_drag();
    }
    uri_list(second);
    terminal.forget_drops();
});
