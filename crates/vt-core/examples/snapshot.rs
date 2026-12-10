//! Holds a program's screen to a text kept in a file: a snapshot test of a
//! terminal program, of what its user sees rather than of the bytes that it
//! writes.
//!
//! ```sh
//! # Keeps the screen that the program makes now.
//! UPDATE=1 cargo run --example snapshot -- /tmp/ls.txt ls -C /
//! # Compares with it, later: no output and success if the screen is the
//! # same, the rows that differ and a failure if not.
//! cargo run --example snapshot -- /tmp/ls.txt ls -C /
//! ```
//!
//! In a test of your own, `common::run` and `common::screen` are the two
//! functions to take, and `assert_eq!` against the kept text the rest. The
//! program runs in a PTY of 80 columns by 24 rows, for two seconds at most.
//! Unix alone.

#[cfg(unix)]
mod common;

#[cfg(unix)]
fn main() -> std::io::Result<()> {
    use std::ffi::OsString;
    use std::path::PathBuf;
    use std::time::Duration;

    let mut args = std::env::args_os().skip(1);
    let (Some(file), command) = (
        args.next().map(PathBuf::from),
        args.collect::<Vec<OsString>>(),
    ) else {
        eprintln!("usage: [UPDATE=1] snapshot <file> <program> [<argument>…]");
        std::process::exit(2);
    };
    if command.is_empty() {
        eprintln!("usage: [UPDATE=1] snapshot <file> <program> [<argument>…]");
        std::process::exit(2);
    }

    let (terminal, _) = common::run(&command, 80, 24, Duration::from_secs(2))?;
    let screen = common::screen(&terminal);

    if std::env::var_os("UPDATE").is_some() {
        std::fs::write(&file, &screen)?;
        eprintln!("kept {} rows in {}", screen.lines().count(), file.display());
        return Ok(());
    }

    let kept = std::fs::read_to_string(&file)?;
    if kept == screen {
        return Ok(());
    }
    // The rows that differ, the kept one then the screen's.
    let (kept, now): (Vec<&str>, Vec<&str>) = (kept.lines().collect(), screen.lines().collect());
    for row in 0..kept.len().max(now.len()) {
        let (was, is) = (kept.get(row), now.get(row));
        if was != is {
            println!("row {}:", row + 1);
            println!("  - {}", was.copied().unwrap_or("(no row)"));
            println!("  + {}", is.copied().unwrap_or("(no row)"));
        }
    }
    std::process::exit(1);
}

#[cfg(not(unix))]
fn main() {
    eprintln!("this example runs a program in a PTY, on Unix alone");
}
