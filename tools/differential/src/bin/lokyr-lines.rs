//! Feeds a terminal of 120 by 40 lines of a short text, each followed by
//! CR LF, in reads of 64 KiB, as a PTY hands output over, and nothing else:
//! a harness for counting what a line costs, run under
//! `/usr/bin/time -l` (instructions retired) or a profiler. The setup of
//! each scenario is vtebench's, and the difference between two runs of
//! different line counts leaves the start and the setup out.
//!
//! ```sh
//! lokyr-lines [--core lokyr|alacritty] [--scenario <name>] [--text <text>] [--lines <n>]
//! ```
//!
//! The scenarios: `scrolling`, the primary screen, its scrollback filling;
//! `bottom_region`, the alternate screen of a region of every row but the
//! last; `top_region`, of every row but the first; `bottom_small_region`
//! and `top_small_region`, of the top half and of the bottom half.

use std::process::ExitCode;

use alacritty_terminal::event::VoidListener;
use alacritty_terminal::term::test::TermSize;
use alacritty_terminal::term::{Config, Term};
use alacritty_terminal::vte::ansi::Processor;
use anyhow::{Context, Result, bail};
use lokyr_differential::vtebench::{COLS, READ, ROWS};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{Options, Terminal};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("lokyr-lines: {error:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let mut core = String::from("lokyr");
    let mut scenario = String::from("scrolling");
    let mut text = String::from("y");
    let mut lines: u64 = 10_000_000;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let mut value = |name: &str| args.next().with_context(|| format!("{name} needs a value"));
        match arg.as_str() {
            "--core" => core = value("--core")?,
            "--scenario" => scenario = value("--scenario")?,
            "--text" => text = value("--text")?,
            "--lines" => lines = value("--lines")?.parse().context("--lines")?,
            _ => bail!(
                "usage: lokyr-lines [--core lokyr|alacritty] [--scenario <name>] [--text <text>] [--lines <n>]"
            ),
        }
    }
    let setup = setup(&scenario)?;
    let line = format!("{text}\r\n");
    // One read's worth of whole lines, fed as many times as the lines ask,
    // and the lines left over at the end.
    let per_read = (READ / line.len()).max(1);
    let read = line.repeat(per_read).into_bytes();
    let reads = lines / per_read as u64;
    let rest = line.repeat((lines % per_read as u64) as usize).into_bytes();
    match core.as_str() {
        "lokyr" => {
            let mut parser = Parser::new();
            let mut terminal = Terminal::new(COLS as u16, ROWS as u16, Options::default());
            parser.advance(&mut terminal, &setup);
            for _ in 0..reads {
                parser.advance(&mut terminal, &read);
            }
            parser.advance(&mut terminal, &rest);
            std::hint::black_box(terminal.cursor());
        }
        "alacritty" => {
            let mut processor: Processor = Processor::new();
            let mut term = Term::new(Config::default(), &TermSize::new(COLS, ROWS), VoidListener);
            processor.advance(&mut term, &setup);
            for _ in 0..reads {
                processor.advance(&mut term, &read);
            }
            processor.advance(&mut term, &rest);
            std::hint::black_box(term.grid().cursor.point);
        }
        other => bail!("no core {other}: lokyr or alacritty"),
    }
    Ok(())
}

/// The bytes that vtebench's setup of `scenario` writes, its line feeds
/// as a PTY turns them into CR LF.
fn setup(scenario: &str) -> Result<Vec<u8>> {
    let region =
        |top: usize, bottom: usize| format!("\x1b[?1049h\x1b[{top};{bottom}r").into_bytes();
    Ok(match scenario {
        "scrolling" => Vec::new(),
        "bottom_region" => region(1, ROWS - 1),
        "top_region" => region(2, ROWS),
        "bottom_small_region" => region(1, ROWS / 2),
        "top_small_region" => region(ROWS / 2, ROWS),
        other => bail!("no scenario {other}"),
    })
}
