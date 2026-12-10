//! Prints the screen that a program's output makes, as text: no PTY and no
//! window, the bytes from stdin and the screen to stdout.
//!
//! ```sh
//! printf '\033[1;31mred\033[0m and plain\n\033[5Cfive to the right' | cargo run --example screen
//! ls --color=always | cargo run --example screen -- 40 10
//! cargo run --example screen -- --raw < bytes-from-a-pty.bin
//! ```
//!
//! A terminal's size is 80 columns by 24 rows unless two numbers give
//! another. A program that writes to a pipe ends its lines with a line feed
//! alone, which a PTY would turn into a carriage return and a line feed:
//! the example does it too, and `--raw` gives the bytes as they are, for
//! what a PTY recorded.

use std::io::{self, Read as _, Write as _};

use lokyr_vt_core::terminal::{Options, Terminal};

fn main() -> io::Result<()> {
    let mut raw = false;
    let mut size = Vec::new();
    for arg in std::env::args().skip(1) {
        match arg.parse::<u16>() {
            Ok(number) => size.push(number),
            Err(_) if arg == "--raw" => raw = true,
            Err(_) => {
                eprintln!("usage: screen [--raw] [<columns> <rows>] < bytes");
                std::process::exit(2);
            }
        }
    }
    let (cols, rows) = match size[..] {
        [cols, rows] => (cols, rows),
        _ => (80, 24),
    };

    let mut bytes = Vec::new();
    io::stdin().read_to_end(&mut bytes)?;

    let mut terminal = Terminal::new(cols, rows, Options::default());
    if raw {
        terminal.feed(&bytes);
    } else {
        // A line feed that no carriage return comes before takes one, as
        // a PTY's output does.
        for line in bytes.split_inclusive(|byte| *byte == b'\n') {
            match line {
                [.., b'\r', b'\n'] => terminal.feed(line),
                [text @ .., b'\n'] => {
                    terminal.feed(text);
                    terminal.feed(b"\r\n");
                }
                _ => terminal.feed(line),
            }
        }
    }

    // The screen, a line a row, without the empty rows at its end.
    let mut screen: Vec<String> = (0..terminal.rows()).map(|y| terminal.row_text(y)).collect();
    while screen.last().is_some_and(String::is_empty) {
        screen.pop();
    }
    let mut out = io::stdout().lock();
    for row in &screen {
        writeln!(out, "{row}")?;
    }

    let cursor = terminal.cursor();
    eprintln!(
        "{} x {}, the cursor at column {} of row {}, the title {:?}",
        terminal.cols(),
        terminal.rows(),
        cursor.x + 1,
        cursor.y + 1,
        terminal.title(),
    );
    Ok(())
}
