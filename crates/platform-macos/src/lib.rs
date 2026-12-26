//! macOS platform backend, built on AppKit.
//!
//! [`run`] starts the application and hands the app's
//! [`Handler`](lokyr_platform_core::Handler) what happens in it, on the main
//! thread's run loop: its windows, and their frames at their displays' pace;
//! its main menu, the clipboard and alerts; and the wakes of other threads,
//! through a source of that run loop.

#![cfg(target_os = "macos")]

mod about;
mod access;
mod accessory;
mod alert;
mod app;
mod appearance;
mod awake;
mod backend;
mod clients;
mod color_panel;
mod default_terminal;
mod definition;
mod double_taps;
mod drag_image;
mod drag_out;
mod drops;
mod fill;
mod frame;
mod full_screen;
mod global_keys;
mod image_files;
mod intents;
mod keys;
mod layer;
mod menu;
mod notify;
mod open;
mod open_panel;
mod quick;
mod quick_look;
mod save;
mod screens;
mod script_commands;
mod scripting;
mod secure;
mod services;
mod shared;
mod sweep;
mod text_input;
mod timer;
mod tools;
mod trail;
mod updates;
mod wake;
mod window;

pub use app::{post_automation, run, run_with};
