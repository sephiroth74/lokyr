//! A terminal emulator's core: the bytes that programs write go in, and a
//! screen comes out, with the bytes to send back for the keys and the
//! mouse. The crate does no I/O and knows nothing about windows or GPUs, so
//! it runs headless, in a test, a fuzzer or an agent. It is the core of
//! [Lokyr](https://lokyr.dev), a terminal for macOS.
//!
//! ```
//! use lokyr_vt_core::terminal::{Options, Snapshot, Terminal};
//!
//! let mut terminal = Terminal::new(80, 24, Options::default());
//!
//! // What a program wrote, as it comes from the PTY, split anywhere.
//! terminal.feed(b"\x1b[1;31mhello\x1b[0m, wor");
//! terminal.feed(b"ld\r\n\x1b[6n");
//!
//! assert_eq!(terminal.row_text(0), "hello, world");
//! // The program asked where the cursor is: the answer goes back to it.
//! assert_eq!(terminal.take_replies(), b"\x1b[2;1R");
//!
//! // What to draw: the rows, their cells and each cell's style.
//! let mut snapshot = Snapshot::default();
//! terminal.snapshot(&mut snapshot);
//! let line = snapshot.line(0);
//! let first = &line.cells()[0];
//! assert!(line.style(first.style()).bold);
//! ```
//!
//! - [`terminal`] holds the screens, the cursor and the modes:
//!   [`terminal::Terminal::feed`] takes the bytes,
//!   [`terminal::Terminal::snapshot`] gives the rows to draw,
//!   [`terminal::Terminal::take_replies`] what to write back to the program
//!   and [`terminal::Terminal::take_events`] what to act on.
//! - [`input`] encodes keys, the mouse, pastes and the focus for the
//!   program, as its modes ask.
//! - [`parser`] turns bytes into calls on a [`parser::Handler`], for
//!   whoever wants the sequences and not the screen.
//! - [`page`] has the cells, their styles and their colors, and the
//!   scrollback's bounds.
//! - [`unicode`] has how the terminal counts the cells of text.
//!
//! # The `unstable` feature
//!
//! What Lokyr, the terminal that this crate is the core of, builds on the
//! grid comes with the `unstable` feature, and the grid's own storage with
//! it: the search's matches, the folds, the decorations, the selection, the
//! programs' statuses, the page list. It is outside semver's promise, and
//! changes as Lokyr does.
//!
//! Without it, the enums and the structs of public fields are
//! non-exhaustive, but those closed by what they are, as a color's three
//! channels: a `match` takes a `_` arm, and a struct is built from its
//! `Default` or its `new`, its fields set after, so that a new variant or
//! field breaks nothing. With the feature they are exhaustive, for Lokyr's
//! own crates.
//!
//! # Panics
//!
//! Whatever bytes a program writes, [`terminal::Terminal::feed`] and
//! [`parser::Parser::advance`] do not panic. Three fuzz targets hold it,
//! run before each release: the parser's, the terminal's, with every
//! option that lets programs do more turned on and a resize halfway, and
//! one that compares the terminal's screen with another emulator's core
//! after each byte. The crate's own `expect`s tell its invariants, of the
//! page list and its pins: one that fails is a bug to report, not an input
//! to avoid.

#![forbid(unsafe_code)]
#![cfg_attr(docsrs, feature(doc_cfg))]
// Without the feature, what Lokyr alone reads is the crate's own, and no
// code of the crate reads it: the build with the feature tells what is dead.
#![cfg_attr(not(feature = "unstable"), allow(dead_code))]

/// Makes an item public with the `unstable` feature, and the crate's own
/// without it: one item, a definition, a method or a re-export, whose `pub`
/// the macro takes.
macro_rules! unstable {
    ($(#[$meta:meta])* pub $($item:tt)*) => {
        #[cfg(feature = "unstable")]
        #[cfg_attr(docsrs, doc(cfg(feature = "unstable")))]
        $(#[$meta])*
        pub $($item)*

        #[cfg(not(feature = "unstable"))]
        // What clippy tells of an item that is not public, and leaves a
        // public one, whose name and whose arguments are its API's.
        #[allow(
            unused_imports,
            clippy::upper_case_acronyms,
            clippy::trivially_copy_pass_by_ref
        )]
        $(#[$meta])*
        pub(crate) $($item)*
    };
}

/// The README's examples, run as the crate's doctests are.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct Readme;

pub mod input;
pub mod page;
pub mod parser;
pub mod terminal;
pub mod unicode;

unstable! {
/// The source of the terminfo entry that describes the terminal,
/// `xterm-lokyr`, as `tic -x` compiles it.
pub const TERMINFO_SOURCE: &str = include_str!("../terminfo/xterm-lokyr.terminfo");
}
