//! What the examples `run` and `snapshot` share: a program run in a PTY,
//! its output fed to a terminal until it exits or a time passes.

use std::ffi::OsString;
use std::io::{self, Read as _, Write as _};
use std::process::ExitStatus;
use std::sync::{Arc, mpsc};
use std::time::{Duration, Instant};

use lokyr_vt_core::terminal::{Options, Terminal};
use pty_process::Size;
use pty_process::blocking::Command;

/// Runs `command`, a program and its arguments, in a PTY of `cols` columns
/// and `rows` rows, and gives the terminal that its output made, with its
/// exit status, or none if it still ran after `wait`, which ends it.
pub fn run(
    command: &[OsString],
    cols: u16,
    rows: u16,
    wait: Duration,
) -> io::Result<(Terminal, Option<ExitStatus>)> {
    let (program, arguments) = command
        .split_first()
        .ok_or_else(|| io::Error::other("no program to run"))?;
    let (pty, pts) = pty_process::blocking::open().map_err(io::Error::other)?;
    pty.resize(Size::new(rows, cols))
        .map_err(io::Error::other)?;
    let mut child = Command::new(program)
        .args(arguments)
        .env("TERM", "xterm-256color")
        .spawn(pts)
        .map_err(io::Error::other)?;

    // A thread reads the PTY, so that the wait for the program has an end.
    let pty = Arc::new(pty);
    let (sender, receiver) = mpsc::channel::<Vec<u8>>();
    let reader = Arc::clone(&pty);
    std::thread::spawn(move || {
        let mut buffer = [0; 64 * 1024];
        // The read fails once the program exited and its output is read.
        while let Ok(read @ 1..) = (&*reader).read(&mut buffer) {
            if sender.send(buffer[..read].to_vec()).is_err() {
                break;
            }
        }
    });

    let mut terminal = Terminal::new(cols, rows, Options::default());
    let until = Instant::now() + wait;
    let exited = loop {
        match receiver.recv_timeout(until.saturating_duration_since(Instant::now())) {
            Ok(bytes) => {
                terminal.feed(&bytes);
                // What the program asked of the terminal, its size, its
                // colors, where the cursor is: many wait for the answer.
                let replies = terminal.take_replies();
                if !replies.is_empty() {
                    (&*pty).write_all(&replies)?;
                }
                // Titles, bells and the rest: an embedder acts on them.
                terminal.take_events();
            }
            Err(mpsc::RecvTimeoutError::Disconnected) => break Some(child.wait()?),
            Err(mpsc::RecvTimeoutError::Timeout) => {
                child.kill()?;
                child.wait()?;
                break None;
            }
        }
    };
    Ok((terminal, exited))
}

/// The screen of `terminal` as text, a line a row, without the empty rows
/// at its end.
pub fn screen(terminal: &Terminal) -> String {
    let mut rows: Vec<String> = (0..terminal.rows()).map(|y| terminal.row_text(y)).collect();
    while rows.last().is_some_and(String::is_empty) {
        rows.pop();
    }
    rows.iter().map(|row| format!("{row}\n")).collect()
}
