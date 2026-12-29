//! The window's controller of the Lokyr terminal, over any platform,
//! renderer and font backend: what each window holds, the input that it
//! routes to its panes, its questions, notices and menus, the frames that
//! it composes, and the benches that measure them. The app gives it the
//! platform's backend, which runs it, and its drawing's.

#![deny(unsafe_code)]

use std::sync::atomic::AtomicBool;

mod app;
mod clock;
mod dist;
mod drawing;
mod environment;
#[cfg(test)]
mod fakes;
mod icon;
mod keys;
mod latency;
pub mod log;
mod mouse;
mod output_bench;
mod performance;
mod quick;
#[cfg(feature = "sample-slots")]
mod sample;
#[cfg(any(test, feature = "sample-pages"))]
mod sample_pages;
#[cfg(feature = "sample-worker")]
mod sample_worker;
mod size_label;
mod watch;
mod window;

pub use app::images::ImagePainter;
pub use app::inline_images::{Grid as ImageGrid, InlineImages, Layers as ImageLayers};
pub use app::notice_card::{NoticeLook, notice_card, notice_heading_lines, notice_text_lines};
pub use app::{App, check, command_line_texts};
pub use drawing::{Backend, Drawing};
pub use environment::bundle_executable;

/// Whether the output bench could not start its program, which the app's
/// exit code tells; the other benches that give up tell it on stderr alone.
pub static BENCH_FAILED: AtomicBool = AtomicBool::new(false);
