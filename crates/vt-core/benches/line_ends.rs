//! The time that a pane's triggers hold the terminal for, of a scrollback
//! full of rows at 1 GiB of limit against the default's 10 MiB: a slice of
//! 64 KiB of output of lines that an erase touched, as the colored output
//! of grep and compilers is, noted of their rows, taken, and each line's
//! rows found again as the triggers read them; and a frame's snapshot of
//! 1024 decorations, as the triggers' highlights of recent output.

use std::hint::black_box;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use lokyr_vt_core::page::{Scrollback, Underline};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{LineEnd, Look, Options, Snapshot, Terminal};

/// The limits measured: the default's, and a large one.
const LIMITS: [(&str, usize); 2] = [("10 MiB", 10 << 20), ("1 GiB", 1 << 30)];

/// A terminal of 120 columns and 40 rows of the scrollback's `limit`, of
/// two million lines of plain output written through it.
fn filled(limit: usize) -> Terminal {
    let options = Options {
        scrollback: Scrollback {
            limit,
            budget: None,
        },
        ..Options::default()
    };
    let mut terminal = Terminal::new(120, 40, options);
    let mut parser = Parser::new();
    let mut text = String::new();
    for block in 0..200 {
        text.clear();
        for line in 0..10_000 {
            text.push_str(&format!("line {line} of block {block}, plain output\r\n"));
        }
        parser.advance(&mut terminal, text.as_bytes());
    }
    terminal
}

/// A slice of 64 KiB of lines that an erase touched.
fn slice() -> Vec<u8> {
    let line = b"\x1b[31merror\x1b[0m: something failed here\x1b[K\r\n";
    line.iter()
        .copied()
        .cycle()
        .take(64 * 1024 / line.len() * line.len())
        .collect()
}

fn line_ends(c: &mut Criterion) {
    let mut group = c.benchmark_group("a slice's line ends");
    group.sample_size(20);
    let slice = slice();
    for (name, limit) in LIMITS {
        let mut terminal = filled(limit);
        terminal.set_noting_line_ends(true);
        let mut parser = Parser::new();
        group.bench_with_input(BenchmarkId::new("scrollback", name), &limit, |b, _| {
            b.iter(|| {
                parser.advance(&mut terminal, &slice);
                let taken = terminal.take_line_ends();
                // Each line's last row and the one before, as the triggers
                // walk back to its start and read it.
                let rows = terminal.screen_rows();
                let mut read = 0;
                for end in &taken.ends {
                    if let LineEnd::Row { index, .. } = end {
                        read += rows.rows_before(index + 1).take(2).count();
                        read += rows.rows_from(*index).take(1).count();
                    }
                }
                black_box((taken, read))
            });
        });
    }
    group.finish();
}

fn decorations(c: &mut Criterion) {
    let mut group = c.benchmark_group("a frame of 1024 decorations");
    for (name, limit) in LIMITS {
        let mut terminal = filled(limit);
        // Five on each row of the screen and of the recent scrollback.
        let last = terminal.row_number(terminal.screen_rows().total_rows() - 1);
        let look = Look {
            underline: Underline::Single,
            ..Look::default()
        };
        for id in 0..1024_u64 {
            let row = last - (id / 5) as i64;
            let col = (id % 5) as u16 * 20;
            assert!(terminal.decorate(id, (col, row), (col + 10, row), look));
        }
        let mut shown = Snapshot::default();
        group.bench_with_input(BenchmarkId::new("scrollback", name), &limit, |b, _| {
            b.iter(|| black_box(terminal.snapshot(&mut shown)));
        });
    }
    group.finish();
}

criterion_group!(benches, line_ends, decorations);
criterion_main!(benches);
