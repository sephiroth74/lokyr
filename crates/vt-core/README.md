# lokyr-vt-core

A terminal emulator's core, as a library: the bytes that programs write go in, and a screen comes out, with the bytes to send back for the keys and the mouse. No window, no GPU, no PTY and no I/O of its own, so that it runs headless, in a test, a fuzzer or an agent.

It is the core of [Lokyr](https://lokyr.dev), a terminal for macOS, which draws what this crate holds.

```rust
use lokyr_vt_core::terminal::{Options, Snapshot, Terminal};

let mut terminal = Terminal::new(80, 24, Options::default());

// What a program wrote, as it comes from the PTY, split anywhere.
terminal.feed(b"\x1b[1;31mhello\x1b[0m, wor");
terminal.feed(b"ld\r\n\x1b[6n");

assert_eq!(terminal.row_text(0), "hello, world");
// The program asked where the cursor is: the answer goes back to it.
assert_eq!(terminal.take_replies(), b"\x1b[2;1R");

// What to draw: the rows, their cells and each cell's style.
let mut snapshot = Snapshot::default();
terminal.snapshot(&mut snapshot);
let line = snapshot.line(0);
let first = &line.cells()[0];
assert!(line.style(first.style()).bold);
```

## What is in it

- **A terminal**: `Terminal::feed` takes the bytes, `Terminal::snapshot` gives the rows to draw, their cells, styles and colors, `take_replies` what to write back to the program, and `take_events` what to act on, a title, a notification, the clipboard, a program's progress, a command's start and end.
- **The input's encoders**: `encode_key`, `encode_mouse`, `encode_paste` and `encode_focus` turn a key, the mouse, a paste and the focus into the bytes that the program's modes ask for.
- **A parser alone**: `Parser` and the `Handler` trait, the state machine of DEC's ANSI-compatible terminals adapted to UTF-8, for whoever wants the sequences and not the screen.

What it understands:

- xterm's sequences, as vim, Neovim, tmux, htop, less, fzf and the shells use them, held to vttest and esctest;
- the kitty keyboard protocol, and xterm's `modifyOtherKeys`;
- hyperlinks (OSC 8), the shell's marks of prompts and commands (OSC 133), synchronized output (mode 2026), the clipboard (OSC 52), the mouse's reports, bracketed paste and focus;
- inline images, sixel's, iTerm2's and of the kitty graphics protocol, its animations among them;
- Unicode 18: grapheme clusters, wide and combining characters, emoji sequences;
- a resize that rewraps the lines, and a scrollback bounded in bytes, of about 8 bytes a cell.

## Examples

```sh
# The screen that a program's output makes, as text: no PTY.
ls --color=always | cargo run --example screen

# A program in a PTY of 80 by 24, its screen once it exits or after a wait.
cargo run --example run -- htop

# A program's screen held to a text kept in a file: a snapshot test.
UPDATE=1 cargo run --example snapshot -- /tmp/ls.txt ls -C /
cargo run --example snapshot -- /tmp/ls.txt ls -C /
```

`run` and `snapshot` are for Unix, as they open a PTY; the crate itself has no system's code.

## How it is checked

- **Over 1,000 tests**, property tests among them, and three fuzz targets, of the parser and of the terminal, run before each release.
- **`#![forbid(unsafe_code)]`**, and four dependencies: `miniz_oxide`, `png`, `thiserror` and `unicode-normalization`.
- **No panic of the bytes fed**: whatever a program writes, `Terminal::feed` does not panic, as the fuzz targets hold. The crate's own `expect`s tell its invariants: one that fails is a bug to report.

## How fast

The bytes fed in reads of 64 KiB, as a PTY hands them over, into a terminal of 120 by 40 of 10 000 lines of scrollback, the feeding alone timed: a file of 1 GiB of source code, as `cat` prints it, and the scenarios of vtebench, a suite of terminals' benchmarks. The median of 5 runs, the mean of two passes of them. Measured of version 0.1.3 on 29 December 2026, on an Apple M5 Pro, macOS 27.3.1, Rust 1.100.1, a release build, on a machine left alone.

| Scenario | Throughput, higher is better |
|---|---:|
| `cat` of 1 GiB of source code | 1,071.9 MiB/s |
| light_cells | 4,786.1 MiB/s |
| medium_cells | 367.8 MiB/s |
| dense_cells | 604.3 MiB/s |
| sync_medium_cells | 366.5 MiB/s |
| unicode | 379.9 MiB/s |
| cursor_motion | 482.4 MiB/s |
| scrolling | 242.8 MiB/s |
| scrolling_fullscreen | 4,527.1 MiB/s |
| scrolling_top_region | 198.2 MiB/s |
| scrolling_bottom_region | 229.6 MiB/s |
| scrolling_top_small_region | 164.5 MiB/s |
| scrolling_bottom_small_region | 159.4 MiB/s |

The tool is [`lokyr-throughput`](https://github.com/sephiroth74/lokyr/tree/main/tools/differential) of Lokyr's repository, and `just bench` runs it.

## The `unstable` feature

What Lokyr builds on the grid comes with the feature `unstable`, and the grid's own storage with it: the search's matches, the folds, the decorations, the selection, the commands' marks, the page list. It is outside semver's promise, and changes as Lokyr does.

Without it, the enums and the structs of public fields are non-exhaustive, but the few closed by what they are: a `match` takes a `_` arm, and a struct is built from its `Default` or its `new`, its fields set after.

## Rust

The oldest Rust that builds the crate is 1.99, which its CI checks.

## License

MIT.
