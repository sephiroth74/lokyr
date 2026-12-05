//! Terminal emulation core.
//!
//! Turns the bytes coming from the PTY into terminal state (grid, cursor,
//! modes), and keys and mouse events into the bytes sent back to the PTY.
//! The crate does no I/O and knows nothing about windows or GPUs, so it can
//! be tested headless and fuzzed.
//!
//! - [`parser`] turns bytes into calls on a [`parser::Handler`].
//! - [`terminal`] holds the screens, the cursor and the modes, and applies
//!   what the parser finds.
//! - [`page`] stores the grid and its scrollback.
//! - [`unicode`] splits text into grapheme clusters and measures their width.
//! - [`input`] encodes keys and mouse events for the program.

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

pub mod input;
pub mod page;
pub mod parser;
pub mod terminal;
pub mod unicode;
