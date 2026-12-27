//! Lokyr's themes for a page of the web, built to WebAssembly: a theme's
//! text of the native format resolved into the colors that the app gives
//! it, of the app's own parser and rules; its keys, its name and its variant
//! set in the text; what each token colors and its rule; an `.itermcolors`
//! file made texts of the native format; and the built-in themes' own texts.
//!
//! The module imports nothing, and its interface is C's. A caller takes a
//! room of memory for each text or file that it passes, [`lokyr_room`],
//! writes it there and passes the room's address and length, which the
//! function takes back with it. Each function answers in JSON, of UTF-8, of
//! the length that it returns, at [`lokyr_answer`] until the next call:
//! what it was asked for, or `{"error": …}` of what is wrong and where. The
//! site's `theme-editor/themes.mjs` calls it.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::path::Path;

use lokyr_plugin_sdk::theme::builtin;
use lokyr_plugin_sdk::theme::rules::{self, Rgba};
use lokyr_themes::{
    Credits, Error, MOST_THEME_BYTES, Resolved, TerminalColors, Theme, ThemeColor, ThemeVariant,
    TokenValue, extended, is_name, itermcolors, named, native, of_variant, refused, resolve_text,
    set_value,
};
use serde::Serialize;

/// The name of a theme whose text gives it none.
const UNTITLED: &str = "Untitled";

/// A theme as the page shows it.
#[derive(Serialize)]
struct Shown {
    name: String,
    variant: ThemeVariant,
    /// Whether its tokens take their rules' dark expressions.
    dark: bool,
    terminal: TerminalColors,
    /// Every token's color, of the theme or of its rule.
    tokens: BTreeMap<String, ThemeColor>,
    /// The tokens that the theme gives, or the one that it extends, of their
    /// values as it writes them.
    values: BTreeMap<String, TokenValue>,
    /// What colors nothing in its text, each at its place.
    problems: Vec<Problem>,
}

/// A token as Lokyr's rules have it.
#[derive(Serialize)]
struct Token {
    name: &'static str,
    /// What it colors.
    about: &'static str,
    /// Its rule in a light theme, and in a dark one.
    light: &'static str,
    dark: &'static str,
}

/// What is wrong in a text, and where, if at a place of it.
#[derive(Serialize)]
struct Problem {
    message: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    line: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    column: Option<usize>,
}

impl From<Error> for Problem {
    fn from(error: Error) -> Self {
        Self {
            message: error.message,
            line: error.position.map(|position| position.line),
            column: error.position.map(|position| position.column),
        }
    }
}

impl Problem {
    /// Of no place in the text.
    fn of(message: &str) -> Self {
        Self {
            message: message.to_owned(),
            line: None,
            column: None,
        }
    }
}

/// A theme's text of the native format, and its name.
#[derive(Serialize)]
struct Text {
    name: String,
    text: String,
}

/// The built-in themes.
fn builtins() -> [Theme; 2] {
    [builtin::light(), builtin::dark()]
}

/// The theme of `text`, of those that it extends and that are no built-in
/// ones in `bases`, a JSON object of their texts by their names, or empty of
/// none.
fn resolved(text: &str, bases: &str) -> Result<Resolved, Problem> {
    let bases: BTreeMap<String, String> = if bases.is_empty() {
        BTreeMap::new()
    } else {
        serde_json::from_str(bases)
            .map_err(|_| Problem::of("the themes extended are no texts by their names"))?
    };
    let texts = |name: &str| bases.get(name).cloned();
    Ok(resolve_text(text, UNTITLED, &texts, &builtins())?)
}

/// The theme of `text` as the page shows it, of `bases` as [`resolved`]
/// takes them.
fn shown(text: &str, bases: &str) -> Result<Shown, Problem> {
    let Resolved { theme, notices, .. } = resolved(text, bases)?;
    let tokens = rules::resolve(&theme.terminal, &theme.tokens)
        .into_iter()
        .map(|(token, color)| (token, in_bytes(color)))
        .collect();
    Ok(Shown {
        name: theme.name,
        variant: theme.variant,
        dark: rules::is_dark(&theme.terminal),
        terminal: theme.terminal,
        tokens,
        values: theme.tokens,
        problems: notices.into_iter().map(Problem::from).collect(),
    })
}

/// `color` of its components' nearest bytes, as a page writes it.
fn in_bytes(color: Rgba) -> ThemeColor {
    let byte = |component: f32| (component.clamp(0.0, 1.0) * 255.0).round() as u8;
    ThemeColor {
        red: byte(color.red),
        green: byte(color.green),
        blue: byte(color.blue),
        alpha: byte(color.alpha),
    }
}

/// `text` of the key `name`, a terminal's color or a token, set to `value`,
/// or taken away of none, as the app's editor writes it, and refused as it
/// refuses it; of `bases` as [`resolved`] takes them.
fn edited(text: &str, bases: &str, name: &str, value: Option<&str>) -> Result<String, Problem> {
    let theme = resolved(text, bases)?.theme;
    if let Some(why) = value.and_then(|value| refused(&theme, name, value)) {
        return Err(Problem::of(&why));
    }
    Ok(set_value(text, Path::new(UNTITLED), name, value, &theme)?)
}

/// `text` of the name `name`, which names a theme's file too.
fn renamed(text: &str, name: &str) -> Result<String, Problem> {
    if !is_name(name) {
        return Err(Problem::of(
            "a theme's name is its file's too: it can't be empty, hold `/` or `\\`, or start with a period",
        ));
    }
    Ok(named(text, Path::new(UNTITLED), name)?)
}

/// `text` of the appearance `variant`, `light` or `dark`.
fn varied(text: &str, variant: &str) -> Result<String, Problem> {
    let variant = match variant {
        "light" => ThemeVariant::Light,
        "dark" => ThemeVariant::Dark,
        _ => return Err(Problem::of("a theme is `light` or `dark`")),
    };
    Ok(of_variant(text, Path::new(UNTITLED), variant)?)
}

/// Lokyr's tokens, in their rules' order.
fn tokens() -> Vec<Token> {
    rules::tokens()
        .filter_map(|name| {
            let rule = rules::rule(name)?;
            Some(Token {
                name,
                about: rule
                    .description
                    .split(" · ")
                    .next()
                    .unwrap_or_default()
                    .trim_end_matches('.'),
                light: rule.text(false),
                dark: rule.text(true),
            })
        })
        .collect()
}

/// The themes of the `.itermcolors` file of `bytes`, named `name`: one, or
/// two of a file of both appearances' colors, as texts of the native
/// format.
fn converted(bytes: &[u8], name: &str) -> Result<Vec<Text>, Problem> {
    if bytes.len() as u64 > MOST_THEME_BYTES {
        return Err(Problem::of(&format!(
            "a theme's file is {} KiB at most",
            MOST_THEME_BYTES / 1024
        )));
    }
    Ok(itermcolors::read(bytes, name, Path::new(name))?
        .into_iter()
        .map(|theme| Text {
            text: native(&theme, Credits::default()),
            name: theme.name,
        })
        .collect())
}

/// `bytes` as a text.
fn text_of(bytes: &[u8]) -> Result<&str, Problem> {
    std::str::from_utf8(bytes).map_err(|_| Problem::of("it is no UTF-8 text"))
}

thread_local! {
    /// The last answer, which the caller reads at [`lokyr_answer`].
    static ANSWER: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Holds the JSON of `result`, or of its error, as the answer: its length.
fn answer<T: Serialize>(result: Result<T, Problem>) -> usize {
    #[derive(Serialize)]
    struct Failed {
        error: Problem,
    }
    let json = match result {
        Ok(value) => serde_json::to_vec(&value),
        Err(error) => serde_json::to_vec(&Failed { error }),
    }
    .unwrap_or_else(|_| br#"{"error":{"message":"the answer is no JSON"}}"#.to_vec());
    ANSWER.with_borrow_mut(|answer| {
        *answer = json;
        answer.len()
    })
}

/// A room of `length` bytes, its address, for a text or a file that the
/// caller passes, which the function that takes it frees.
#[unsafe(no_mangle)]
pub extern "C" fn lokyr_room(length: usize) -> *mut u8 {
    Box::into_raw(vec![0_u8; length].into_boxed_slice()).cast()
}

/// Where the last call's answer is, until the next call.
#[unsafe(no_mangle)]
pub extern "C" fn lokyr_answer() -> *const u8 {
    ANSWER.with_borrow(Vec::as_ptr)
}

/// The room at `at` of `length` bytes, taken back.
///
/// # Safety
///
/// `at` is a room of [`lokyr_room`] of `length` bytes, passed once.
unsafe fn taken(at: *mut u8, length: usize) -> Box<[u8]> {
    // SAFETY: the room was made of a boxed slice of this length, and its
    // caller passes it once, so that it is freed here alone.
    unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(at, length)) }
}

/// The theme of a text resolved: its name, its variant, its terminal's
/// colors, every token's color and its problems; `bases` a JSON object of
/// the texts of the themes that it extends, by their names, but the
/// built-in ones', empty of none.
///
/// # Safety
///
/// Each address is a room of [`lokyr_room`] of its length, passed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lokyr_resolve(
    text: *mut u8,
    text_length: usize,
    bases: *mut u8,
    bases_length: usize,
) -> usize {
    // SAFETY: as this function's own.
    let (text, bases) = unsafe { (taken(text, text_length), taken(bases, bases_length)) };
    answer(text_of(&text).and_then(|text| shown(text, text_of(&bases)?)))
}

/// The name of the theme that a text extends, or `null` of none, and of a
/// text that does not read.
///
/// # Safety
///
/// The address is a room of [`lokyr_room`] of its length, passed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lokyr_extended(text: *mut u8, text_length: usize) -> usize {
    // SAFETY: as this function's own.
    let text = unsafe { taken(text, text_length) };
    answer(text_of(&text).map(|text| extended(text, Path::new(UNTITLED))))
}

/// A text of the key `name`, as `background`, `red` or `tabs.active.bg`,
/// set to `value`, its comments and its order kept: a string; `bases` as
/// [`lokyr_resolve`]'s.
///
/// # Safety
///
/// Each address is a room of [`lokyr_room`] of its length, passed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lokyr_set(
    text: *mut u8,
    text_length: usize,
    bases: *mut u8,
    bases_length: usize,
    name: *mut u8,
    name_length: usize,
    value: *mut u8,
    value_length: usize,
) -> usize {
    // SAFETY: as this function's own.
    let (text, bases, name, value) = unsafe {
        (
            taken(text, text_length),
            taken(bases, bases_length),
            taken(name, name_length),
            taken(value, value_length),
        )
    };
    answer(text_of(&text).and_then(|text| {
        let value = text_of(&value)?;
        edited(text, text_of(&bases)?, text_of(&name)?, Some(value))
    }))
}

/// A text of the key `name` taken away, so that it takes its rule or the
/// value of the theme that it extends: a string; `bases` as
/// [`lokyr_resolve`]'s.
///
/// # Safety
///
/// Each address is a room of [`lokyr_room`] of its length, passed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lokyr_unset(
    text: *mut u8,
    text_length: usize,
    bases: *mut u8,
    bases_length: usize,
    name: *mut u8,
    name_length: usize,
) -> usize {
    // SAFETY: as this function's own.
    let (text, bases, name) = unsafe {
        (
            taken(text, text_length),
            taken(bases, bases_length),
            taken(name, name_length),
        )
    };
    answer(text_of(&text).and_then(|text| edited(text, text_of(&bases)?, text_of(&name)?, None)))
}

/// A text of the name `name`: a string.
///
/// # Safety
///
/// Each address is a room of [`lokyr_room`] of its length, passed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lokyr_name(
    text: *mut u8,
    text_length: usize,
    name: *mut u8,
    name_length: usize,
) -> usize {
    // SAFETY: as this function's own.
    let (text, name) = unsafe { (taken(text, text_length), taken(name, name_length)) };
    answer(text_of(&text).and_then(|text| renamed(text, text_of(&name)?)))
}

/// A text of the appearance `variant`, `light` or `dark`: a string.
///
/// # Safety
///
/// Each address is a room of [`lokyr_room`] of its length, passed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lokyr_variant(
    text: *mut u8,
    text_length: usize,
    variant: *mut u8,
    variant_length: usize,
) -> usize {
    // SAFETY: as this function's own.
    let (text, variant) = unsafe { (taken(text, text_length), taken(variant, variant_length)) };
    answer(text_of(&text).and_then(|text| varied(text, text_of(&variant)?)))
}

/// Lokyr's tokens: a list of each one's `name`, what it colors, `about`,
/// and its rule in a `light` theme and in a `dark` one.
#[unsafe(no_mangle)]
pub extern "C" fn lokyr_tokens() -> usize {
    answer(Ok(tokens()))
}

/// The themes of an `.itermcolors` file of the name `name`, its own without
/// its extension: a list of each one's `name` and its `text` of the native
/// format, two of a file of both appearances' colors.
///
/// # Safety
///
/// Each address is a room of [`lokyr_room`] of its length, passed once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn lokyr_itermcolors(
    file: *mut u8,
    file_length: usize,
    name: *mut u8,
    name_length: usize,
) -> usize {
    // SAFETY: as this function's own.
    let (file, name) = unsafe { (taken(file, file_length), taken(name, name_length)) };
    answer(text_of(&name).and_then(|name| converted(&file, name)))
}

/// The built-in themes, the light one first: a list as
/// [`lokyr_itermcolors`]'s.
#[unsafe(no_mangle)]
pub extern "C" fn lokyr_builtins() -> usize {
    answer(Ok(builtins()
        .iter()
        .map(|theme| Text {
            name: theme.name.clone(),
            text: native(theme, Credits::default()),
        })
        .collect::<Vec<_>>()))
}

#[cfg(test)]
mod tests;
