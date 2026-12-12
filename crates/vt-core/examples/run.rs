//! Runs a program in a PTY of 80 columns by 24 rows, and prints its screen
//! as text once it exits, or after a time: what a test of a terminal
//! program, or an agent that drives one, reads.
//!
//! ```sh
//! cargo run --example run -- ls -C /
//! cargo run --example run -- htop
//! cargo run --example run -- --wait 5 vim -u NONE README.md
//! ```
//!
//! A program that does not exit, as `htop`, is ended after two seconds, or
//! after `--wait`'s. The PTY's side is in `common/mod.rs`. Unix alone.

#[cfg(unix)]
mod common;

#[cfg(unix)]
fn main() -> std::io::Result<()> {
    use std::ffi::OsString;
    use std::time::Duration;

    let mut command: Vec<OsString> = std::env::args_os().skip(1).collect();
    let mut wait = Duration::from_secs(2);
    if command.first().is_some_and(|arg| arg == "--wait") {
        let seconds = command
            .get(1)
            .and_then(|arg| arg.to_str()?.parse::<f64>().ok());
        let Some(seconds) = seconds.filter(|seconds| seconds.is_finite() && *seconds >= 0.0) else {
            eprintln!("usage: run [--wait <seconds>] <program> [<argument>…]");
            std::process::exit(2);
        };
        wait = Duration::from_secs_f64(seconds);
        command.drain(..2);
    }
    if command.is_empty() {
        eprintln!("usage: run [--wait <seconds>] <program> [<argument>…]");
        std::process::exit(2);
    }

    let (terminal, exited) = common::run(&command, 80, 24, wait)?;
    print!("{}", common::screen(&terminal));
    match exited {
        Some(status) => eprintln!("the program exited: {status}"),
        None => eprintln!("the program still ran after {wait:?}, and was ended"),
    }
    Ok(())
}

#[cfg(not(unix))]
fn main() {
    eprintln!("this example runs a program in a PTY, on Unix alone");
}
