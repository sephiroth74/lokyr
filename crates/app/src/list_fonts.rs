//! The list of the system's fonts, `lokyr +list-fonts`: each family's name,
//! and, in a terminal that shows pictures, a line of text drawn in it.

use std::io::{self, Write};
use std::process::ExitCode;

use lokyr_kernel::config::{self, Config};
use lokyr_text_core::catalog::{self, Family, Filter};
use lokyr_text_core::sample::{self, Sample};
use lokyr_text_core::{FaceId, FontBackend};
use unicode_width::UnicodeWidthChar;

use crate::pager::{Go, Pager};
use crate::pictures::{self, Screen, Told};

/// The rows of a family's sample, and its text's size, in rows of the
/// terminal's: larger than the text around it, of some room about it.
const FAMILY: (u16, f32) = (2, 1.5);

/// A style's, on the row of its name: as large as the terminal's own text.
const STYLE: (u16, f32) = (1, 1.0);

/// The code of a command that ⌃C ended, as a shell tells it.
const INTERRUPTED: u8 = 130;

/// How high a line of most fonts is, in sizes of its text.
const LINE: f32 = 1.2;

/// What the list shows.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Options<'a> {
    /// The families that it keeps.
    filter: Filter<'a>,
    /// Whether it shows their styles, as it does of a family named.
    styles: bool,
    /// Whether it is of text alone, wherever it shows.
    text: bool,
}

impl<'a> Options<'a> {
    /// The options of the command line, `--monospace`, `--styles`, `--text`
    /// and `--family <name>`; none of a wrong one.
    pub(crate) fn of(options: &[&'a str]) -> Option<Self> {
        let mut own = Self::default();
        let mut options = options.iter();
        while let Some(option) = options.next() {
            match *option {
                "--monospace" => own.filter.monospaced = true,
                "--styles" => own.styles = true,
                "--text" => own.text = true,
                "--family" => own.filter.family = Some(options.next()?),
                _ => return None,
            }
        }
        own.styles |= own.filter.family.is_some();
        Some(own)
    }
}

/// Prints the families of fonts that the system has, by the names that the
/// config's `family` takes, those that `options` keep, the config's marked,
/// each with its styles if they ask, by the names that `style` takes; in a
/// terminal that shows pictures, a line of text drawn in each face, a screen
/// at a time.
pub(crate) fn run(options: &Options<'_>) -> ExitCode {
    // A config that does not read leaves its family unmarked.
    let configured =
        config::path()
            .filter(|path| path.exists())
            .and_then(|path| match Config::read(&path) {
                Ok(config) => config.font.family.map(|name| name.as_str().to_owned()),
                Err(error) => {
                    eprintln!("lokyr: {error}; the list does not mark the config's family");
                    None
                }
            });
    let Some(mut backend) = backend() else {
        eprintln!("lokyr: this platform has no font backend yet");
        return ExitCode::FAILURE;
    };
    let families = catalog::list(&mut *backend, configured.as_deref(), &options.filter);
    if let Some(family) = options.filter.family
        && families.is_empty()
    {
        let kind = if options.filter.monospaced {
            "monospaced family"
        } else {
            "family"
        };
        eprintln!(
            "lokyr: no {kind} `{family}` is installed; `lokyr +list-fonts` lists those that are"
        );
        return ExitCode::FAILURE;
    }
    let screen = if options.text {
        None
    } else {
        match pictures::ask() {
            Told::Shows(screen) => Some(screen),
            Told::Text => None,
            Told::Interrupted => return ExitCode::from(INTERRUPTED),
        }
    };
    let mut out = io::stdout().lock();
    let written = match &screen {
        Some(screen) => draw(&mut *backend, (&families, options.styles), screen, &mut out),
        None => catalog::write(&families, options.styles, &mut out).map(|()| Go::On),
    };
    match written {
        Ok(Go::Interrupted) => ExitCode::from(INTERRUPTED),
        // A reader that stops early, as `head` does, ends the list.
        Err(error) if error.kind() != io::ErrorKind::BrokenPipe => {
            eprintln!("lokyr: the list does not write, {error}");
            ExitCode::FAILURE
        }
        _ => ExitCode::SUCCESS,
    }
}

/// The columns and the rows of the terminal; of one that tells none, more
/// rows than any list has, as nobody knows where its screen ends.
fn window() -> (u16, u16) {
    lokyr_pty::output_size().unwrap_or((80, u16::MAX))
}

/// The rows that `text` takes in a terminal of `columns`, which moves what
/// does not fit in one to the next: a character of two columns whole.
fn rows_of(text: &str, columns: u16) -> u16 {
    let (mut rows, mut at) = (1_u16, 0);
    for char in text.chars() {
        let wide = char.width().unwrap_or(0);
        if at + wide > usize::from(columns) {
            rows = rows.saturating_add(1);
            at = 0;
        }
        at += wide;
    }
    rows
}

/// The columns of the longest style's name of `family`.
fn longest_style(family: &Family) -> usize {
    let lengths = family.styles.iter().map(|style| style.chars().count());
    lengths.max().unwrap_or(0)
}

/// What comes before a style's sample on its row: its `name`, of `longest`
/// columns.
fn before_sample(name: &str, longest: usize) -> String {
    format!("  {name:longest$}  ")
}

/// Writes `families` to `out`, a terminal of `screen`: under the line of
/// each, a sample of its regular face; with `styles`, a line of each of its
/// styles in its place, the sample after its name. A list longer than the
/// screen stops at each screen's end, and may end there.
fn draw(
    backend: &mut dyn FontBackend,
    (families, styles): (&[Family], bool),
    screen: &Screen,
    out: &mut dyn Write,
) -> io::Result<Go> {
    let (wide, tall) = screen.cell;
    let mut sample = |face: FaceId, column: usize, (rows, large): (u16, f32)| -> Option<Sample> {
        let left = usize::from(window().0).checked_sub(column + 1)?;
        let room = (u32::try_from(left).ok()? * wide, u32::from(rows) * tall);
        let size = tall as f32 * large / LINE;
        let text = sample::text_of(backend, face);
        sample::draw(backend, face, (&text, size), screen.foreground, room)
    };
    // The samples of all, and the rows that they take with the families'
    // names.
    let columns = window().0;
    let named = |family: &Family| rows_of(&family.line(), columns);
    let styled = |style: &str, longest| rows_of(&before_sample(style, longest), columns);
    let all = if styles {
        families.iter().map(|family| family.styles.len()).sum()
    } else {
        families.len()
    };
    let samples = |family: &Family| {
        let longest = longest_style(family);
        let each = family.styles.iter().map(|style| styled(style, longest));
        each.map(usize::from).sum::<usize>()
    };
    let rows: usize = families
        .iter()
        .map(|family| {
            let under = if styles {
                samples(family)
            } else {
                usize::from(FAMILY.0)
            };
            usize::from(named(family)) + under
        })
        .sum();
    // The keys of a list that fits stay the shell's.
    let mut pager =
        (rows >= usize::from(window().1)).then(|| Pager::new(lokyr_pty::Keys::of_input(), window));
    let mut shown = 0;
    let mut turn = |rows: u16, out: &mut dyn Write| -> io::Result<Go> {
        let go = match &mut pager {
            Some(pager) => pager.turn(rows, (shown, all), out)?,
            None => Go::On,
        };
        shown += 1;
        Ok(go)
    };
    for family in families {
        let name = format!("\x1b[1m{}\x1b[m", family.line());
        if styles {
            let longest = longest_style(family);
            for (at, (style, &face)) in family.styles.iter().zip(&family.faces).enumerate() {
                // The family's name with its first style.
                let named = if at == 0 { named(family) } else { 0 };
                let go = turn(named + styled(style, longest), out)?;
                if go != Go::On {
                    return Ok(go);
                }
                if at == 0 {
                    writeln!(out, "{name}")?;
                }
                let before = before_sample(style, longest);
                let sample = sample(face, longest + 4, STYLE);
                screen.show(&before, sample.as_ref(), STYLE.0, out)?;
            }
        } else {
            let go = turn(named(family) + FAMILY.0, out)?;
            if go != Go::On {
                return Ok(go);
            }
            writeln!(out, "{name}")?;
            let sample = sample(family.regular, 2, FAMILY);
            screen.show("  ", sample.as_ref(), FAMILY.0, out)?;
        }
        out.flush()?;
    }
    Ok(Go::On)
}

/// The system's fonts, of CoreText.
#[cfg(target_os = "macos")]
fn backend() -> Option<Box<dyn FontBackend>> {
    Some(Box::new(lokyr_font_coretext::CoreText::new()))
}

/// No fonts, without a backend.
#[cfg(not(target_os = "macos"))]
fn backend() -> Option<Box<dyn FontBackend>> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_longer_than_the_terminal_takes_the_rows_that_it_wraps_to() {
        for (text, columns, rows) in [
            ("", 10, 1),
            ("Menlo", 5, 1),
            ("Menlo", 4, 2),
            ("Menlo  (monospaced)", 5, 4),
            // Of two columns each, whole on a row.
            ("ヒラギノ", 8, 1),
            ("ヒラギノ", 7, 2),
            ("ヒラギノ", 3, 4),
        ] {
            assert_eq!(rows_of(text, columns), rows, "{text} in {columns}");
        }
        assert_eq!(before_sample("Bold", 6), "  Bold    ");
    }

    #[test]
    fn the_list_of_fonts_takes_the_monospaced_ones_a_family_and_text_alone() {
        let of = |options: &[&str]| {
            Options::of(options).map(|options| {
                (
                    options.filter.monospaced,
                    options.filter.family.map(str::to_owned),
                    options.styles,
                    options.text,
                )
            })
        };
        // The families' names alone, but with `--styles` or of one family.
        assert_eq!(of(&[]), Some((false, None, false, false)));
        assert_eq!(of(&["--monospace"]), Some((true, None, false, false)));
        assert_eq!(
            of(&["--styles", "--monospace", "--text"]),
            Some((true, None, true, true))
        );
        assert_eq!(
            of(&["--family", "SF Mono", "--monospace"]),
            Some((true, Some("SF Mono".to_owned()), true, false))
        );
        for options in [&["--family"][..], &["--mono"], &["Menlo"]] {
            assert_eq!(of(options), None, "{options:?}");
        }
    }
}
