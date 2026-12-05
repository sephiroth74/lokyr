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
- inline images, of a part of the kitty graphics protocol and of iTerm2's;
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

- **Over 860 tests**, property tests among them, and three fuzz targets run before each release: the parser's, the terminal's, and one that feeds the same bytes to this crate and to `alacritty_terminal` and compares the two screens after each byte.
- **`#![forbid(unsafe_code)]`**, and three dependencies: `miniz_oxide`, `thiserror` and `unicode-normalization`.
- **No panic of the bytes fed**: whatever a program writes, `Terminal::feed` does not panic, as the fuzz targets hold. The crate's own `expect`s tell its invariants: one that fails is a bug to report.

## How fast

Both cores fed the same bytes in reads of 64 KiB, as a PTY hands them over, into a terminal of 120 by 40 of 10 000 lines of scrollback, the feeding alone timed: the scenarios of [vtebench](https://github.com/alacritty/vtebench), and a file of 1 GiB of source code, as `cat` prints it. The median of 5 runs, the two cores taken in turn. Measured on 5 December 2026 on an Apple M5 Pro, macOS 27.2, Rust 1.100.1, release builds, against `alacritty_terminal` 0.26.0, on a machine that ran other builds meanwhile: a second run gave the same ratios within 0.05.

| Scenario | `lokyr-vt-core` | `alacritty_terminal` | `lokyr-vt-core` is |
|---|---:|---:|---|
| light_cells | 4,478.7 MiB/s | 331.4 MiB/s | 13.5× faster |
| scrolling_fullscreen | 3,825.4 MiB/s | 285.1 MiB/s | 13.4× faster |
| `cat` of 1 GiB | 878.0 MiB/s | 191.3 MiB/s | 4.6× faster |
| scrolling_top_region | 141.6 MiB/s | 44.8 MiB/s | 3.2× faster |
| scrolling | 167.0 MiB/s | 101.0 MiB/s | 1.7× faster |
| scrolling_bottom_small_region | 119.3 MiB/s | 75.6 MiB/s | 1.6× faster |
| scrolling_top_small_region | 121.9 MiB/s | 78.5 MiB/s | 1.6× faster |
| dense_cells | 552.2 MiB/s | 409.2 MiB/s | 1.3× faster |
| medium_cells | 339.1 MiB/s | 278.4 MiB/s | 1.2× faster |
| cursor_motion | 434.4 MiB/s | 366.9 MiB/s | 1.2× faster |
| sync_medium_cells | 337.3 MiB/s | 285.4 MiB/s | 1.2× faster |
| unicode | 390.1 MiB/s | 388.6 MiB/s | as fast |
| scrolling_bottom_region | 152.6 MiB/s | 237.6 MiB/s | **1.6× slower** |

Thirteen measures, from the best to the worst: **faster in eleven**, from 1.2 to 13.5 times, **as fast in one**, `unicode`, and **slower in one**, `scrolling_bottom_region`, where the screen scrolls inside a region that leaves its last row out.

The tool is [`lokyr-throughput`](https://github.com/sephiroth74/lokyr/tree/main/tools/differential) of Lokyr's repository, and `just bench` runs it.

## Beside other crates

What each crate has, as its source tells at the version named, read on 5 December 2026. Each has something that the others lack: `alacritty_terminal` brings the PTY and its event loop, on Unix and Windows, a regex search and a vi mode; `vt100` is the smallest, and writes a screen back as escape sequences, with the difference of two screens. A correction is welcome, as [an issue](https://github.com/sephiroth74/lokyr/issues).

| | `lokyr-vt-core` 0.1 | `alacritty_terminal` 0.26 | `vt100` 0.18 |
|---|---|---|---|
| What it is | a terminal's core, of no I/O | a terminal's core, its PTY and its event loop | a parser and a screen, of no I/O |
| `unsafe` code | forbidden | used | none |
| Direct dependencies | 3 | 11, and each system's own | 3 |
| A program's queries answered | **yes** | **yes** | the embedder's, through callbacks |
| Keys and the mouse encoded for the program | **yes** | no | no |
| The kitty keyboard protocol | **yes** | its modes kept, the encoding the embedder's | no |
| Hyperlinks (OSC 8) | **yes** | **yes** | no |
| The shell's marks of prompts and commands (OSC 133) | **yes** | no | no |
| Synchronized output (mode 2026) | **yes** | **yes** | no |
| Inline images | **a part of the kitty graphics protocol, and iTerm2's** | no | no |
| Left and right margins (DECSLRM) | **yes** | no | no |
| Scrollback | **yes**, bounded in bytes | **yes**, bounded in lines | **yes**, bounded in lines |
| Lines rewrapped on a resize | **yes** | **yes** | no |
| Grapheme clusters | **yes**, as Unicode 18 segments them | zero-width characters joined to their cell | combining characters joined to their cell |
| A selection | with `unstable` | **yes** | no |
| A search of the screen | no | **yes**, by regex | no |
| A screen written back as escape sequences | with `unstable` | no | **yes**, and the difference of two |

## The `unstable` feature

What Lokyr builds on the grid comes with the feature `unstable`, and the grid's own storage with it: the search's matches, the folds, the decorations, the selection, the commands' marks, the page list. It is outside semver's promise, and changes as Lokyr does.

Without it, the enums and the structs of public fields are non-exhaustive, but the few closed by what they are: a `match` takes a `_` arm, and a struct is built from its `Default` or its `new`, its fields set after.

## Rust

The oldest Rust that builds the crate is 1.99, which its CI checks.

## License

MIT.
