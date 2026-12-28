//! Golden images of the screen: a terminal's snapshot laid out in cells, as
//! a window's frame lays it out, and a view tree of the interface, laid out
//! and painted in the theme's light and dark tokens, drawn by the GPU into
//! an offscreen texture, and compared with the image in `tests/golden/`,
//! within a tolerance for the GPU's and the rasterizer's rounding.
//!
//! `LOKYR_GOLDEN_UPDATE=1 cargo test -p lokyr-app --test golden` writes the
//! images afresh, to look at before they are committed. An image that
//! differs is written next to the target's other files, with a map of the
//! pixels that differ, as the failure tells.

#![cfg(target_os = "macos")]

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::BufWriter;
use std::path::{Path, PathBuf};
use std::time::Instant;

use lokyr_app_core::{ImageGrid, InlineImages};
use lokyr_font_coretext::CoreText;
use lokyr_platform_core::fake::Fake;
use lokyr_plugin_sdk::host::{Color, GroupId, GroupInfo, PaneId, TabId, TabInfo, WindowId};
use lokyr_plugin_sdk::message::Data;
use lokyr_plugin_sdk::view::{
    self, Align, Border, ControlSize, Direction, Edges, Kind, Layout as Box, Length, ListItem,
    Node, Shadow, Style,
};
use lokyr_render_core::{CellBatch, CursorShape, DisplayList, Item, Rect, Renderer};
use lokyr_render_metal::{Gpu, MetalRenderer};
use lokyr_text_core::{FontBackend, FontConfig, Size, sample};
use lokyr_ui_core::animation::Animations;
use lokyr_ui_core::field::Fields;
use lokyr_ui_core::font::Font;
use lokyr_ui_core::layout::{Layout, Measure, Room};
use lokyr_ui_core::list::Lists;
use lokyr_ui_core::paint::{Fills, Shown, paint, tooltip};
use lokyr_ui_core::pane::{self as cells, CursorLook, Selection, TextLook};
use lokyr_ui_core::scrollbar::{self, Look, Mark, Rows};
use lokyr_ui_core::theme::Theme;
use lokyr_ui_core::tree::{NodeId, Tree};
use lokyr_vt_core::parser::Parser;
use lokyr_vt_core::terminal::{
    MatchCells, Options, Placed, Scroll, SelectionShape, SelectionUnit, Snapshot, Terminal,
};

/// The pixels around the cells, as a window's padding.
const MARGIN: u32 = 4;

/// The font's size, in points.
const POINTS: f64 = 13.0;

/// A pixel differs when one of its components differs by more than this,
/// past the GPU's rounding and the rasterizer's small changes between
/// releases of macOS.
const CHANNEL: u8 = 24;

/// The share of an image's pixels that can differ, in a scene of text: a
/// glyph moved by a pixel changes many more.
const SHARE: f64 = 0.002;

/// The pixels that can differ, at a scale of 1, in a scene of the shapes
/// that the renderer draws itself, without text, as a cursor or a dotted
/// line: as many times the scale's square at another.
const SHAPES: usize = 2;

/// What a scene draws: a screen's columns and rows, what a program writes
/// to it, the cursor's shape where it shows, and the cells that are
/// selected, from one to another.
struct Scene {
    name: &'static str,
    columns: u16,
    rows: u16,
    text: String,
    cursor: Option<CursorShape>,
    selection: Option<((u16, i64), (u16, i64))>,
    /// Whether it draws shapes alone, without text, which the GPU draws
    /// the same wherever it runs.
    shapes: bool,
    /// The share by which its colors fade toward its background, as a pane's
    /// that has not the keyboard.
    fade: Option<f32>,
    /// A search's matches that it highlights, if any.
    highlights: Option<Highlights>,
    /// The commands' blocks that it draws, as Blocks asks the panes, in
    /// the light variant or the dark one, if any.
    blocks: Option<(lokyr_plugin_sdk::host::BlockLooks, bool)>,
}

/// A search's matches highlighted over a scene's cells, of the theme's
/// variant of the light appearance or of the dark one.
struct Highlights {
    matches: Vec<MatchCells>,
    current: Option<MatchCells>,
    light: bool,
}

/// The GPU, its renderer and a font of `POINTS` at `scale`, as a window of
/// that scale has them; `None` without a Metal device.
struct Drawing {
    _gpu: Gpu,
    renderer: MetalRenderer,
    font: Font<CoreText>,
}

impl Drawing {
    fn new(scale: f32) -> Option<Self> {
        let Ok(gpu) = Gpu::new() else {
            eprintln!("no Metal device: the golden images are not compared");
            return None;
        };
        let config = FontConfig {
            size: Size::try_from(POINTS).unwrap(),
            ..FontConfig::default()
        };
        // The system's default, which smooths fonts; Han's characters in
        // Simplified Chinese's faces, as the images have them, whatever the
        // system's languages, which choose Japanese's or Chinese's.
        let fonts = CoreText::with_font_smoothing(true).with_language("zh-Hans");
        let font = Font::new(fonts, config, scale).unwrap();
        let (coverage, color) = font.texture_sizes();
        let renderer = MetalRenderer::new(&gpu, coverage, color).unwrap();
        Some(Self {
            _gpu: gpu,
            renderer,
            font,
        })
    }

    /// The snapshot of `scene`'s terminal, fed its text.
    fn snapshot(&self, scene: &Scene) -> Snapshot {
        let mut terminal = Terminal::new(scene.columns, scene.rows, Options::default());
        Parser::new().advance(&mut terminal, scene.text.as_bytes());
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        snapshot
    }

    /// The cells of `scene`'s screen, from `(x, y)`, in the dark variant of
    /// the built-in theme, as a frame lays them out.
    fn batch(
        &mut self,
        scene: &Scene,
        origin: (i32, i32),
    ) -> (CellBatch, lokyr_render_core::Color) {
        let (batch, background, _) = self.batch_and_images(scene, origin);
        (batch, background)
    }

    /// [`Drawing::batch`], and the images that the screen shows, placed
    /// in cells of the font's cell.
    fn batch_and_images(
        &mut self,
        scene: &Scene,
        (x, y): (i32, i32),
    ) -> (CellBatch, lokyr_render_core::Color, Vec<Placed>) {
        let theme = Theme::builtin();
        let light = scene.highlights.as_ref().is_some_and(|shown| shown.light)
            || scene.blocks.is_some_and(|(_, light)| light);
        let variant = theme.variant(!light);
        let mut terminal = Terminal::new(scene.columns, scene.rows, Options::default());
        terminal.set_default_colors(variant.colors.clone());
        let cell = *self.font.cell();
        terminal.set_cell_size(cell.width as u16, cell.height as u16);
        Parser::new().advance(&mut terminal, scene.text.as_bytes());
        if let Some((from, to)) = scene.selection {
            terminal.select(from, to, SelectionShape::Cells, SelectionUnit::Cell, "");
        }
        if let Some(shown) = &scene.highlights {
            let pins = shown
                .matches
                .iter()
                .map(|&(from, to)| {
                    (
                        terminal.pin_cell(from).unwrap(),
                        terminal.pin_cell(to).unwrap(),
                    )
                })
                .collect();
            terminal.add_matches(1, 0, pins);
            assert!(terminal.show_matches(1, true, shown.current));
        }
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        self.font.begin_frame();
        let cell = *self.font.cell();
        let cursor = scene.cursor.map(|shape| CursorLook {
            shape,
            thickness: cell.underline_thickness.max(1),
            length: 1.0,
        });
        let selected = snapshot.selection();
        let contains =
            |column: u16, row: u16| selected.is_some_and(|shown| shown.contains(column, row));
        let selection = selected.map(|_| Selection {
            colors: variant.selection,
            contains: &contains,
        });
        let mut batch = cells::cells_with(
            &snapshot,
            &cell,
            (x, y),
            selection.as_ref(),
            cursor,
            TextLook::default(),
            &mut self.font,
        );
        cells::highlight(&mut batch, &snapshot, variant.match_colors());
        (
            batch,
            cells::background(&snapshot),
            snapshot.images().to_vec(),
        )
    }

    /// `scenes`, one under the other, drawn offscreen: the image's width,
    /// its height, and its pixels.
    fn draw(&mut self, scenes: &[Scene]) -> (u32, u32, Vec<u8>) {
        let mut items = Vec::new();
        let mut background = None;
        let mut y = MARGIN;
        let mut width = 0;
        for scene in scenes {
            let (mut batch, color) = self.batch(scene, (MARGIN as i32, y as i32));
            if let Some(share) = scene.fade {
                cells::fade(&mut batch, color, share);
            }
            let (columns, cell_height) = (
                u32::from(scene.columns) * batch.cell_width,
                batch.cell_height,
            );
            width = width.max(columns);
            background.get_or_insert(color);
            let blocks = scene.blocks.map(|(looks, light)| {
                // The blocks across the scene and its margins, and their
                // bars in the margin at the cells' left, as a pane's
                // padding.
                let tokens = Theme::builtin().variant(!light).tokens.clone();
                let snapshot = self.snapshot(scene);
                let scale = f64::from(self.font.scale());
                let top = y as i32;
                let mut shapes = cells::block_shapes(
                    &snapshot,
                    top,
                    cell_height,
                    (0, columns + 2 * MARGIN),
                    scale,
                    &tokens,
                    (looks, None),
                );
                shapes.extend(cells::gutter_marks(
                    &snapshot,
                    (MARGIN as i32, top),
                    (MARGIN, cell_height),
                    scale,
                    &tokens,
                    looks.bars,
                ));
                Item::Shapes(shapes)
            });
            y += u32::from(scene.rows) * cell_height;
            items.push(Item::Cells(batch));
            items.extend(blocks);
        }
        let (width, height) = (width + 2 * MARGIN, y + MARGIN);
        let list = DisplayList {
            background: background.unwrap_or_default(),
            items,
            frame: self.font.atlas_frame(),
        };
        let updates = self.font.texture_updates();
        self.renderer.update_textures(&updates).unwrap();
        let pixels = self.renderer.draw_offscreen(&list, width, height).unwrap();
        (width, height, pixels)
    }
}

/// The scenes of the text: Latin, its styles, CJK, emoji, combining marks,
/// box drawing, blocks and powerline symbols, which the terminal draws
/// itself.
fn text() -> Vec<Scene> {
    vec![Scene {
        name: "text",
        columns: 40,
        rows: 8,
        text: concat!(
            "The quick brown fox, 0O 1lI| {}[]()\r\n",
            "\x1b[1mbold\x1b[0m \x1b[3mitalic\x1b[0m \x1b[1;3mbold italic\x1b[0m \x1b[2mdim\x1b[0m\r\n",
            "日本語のテキスト|한국어|中文\r\n",
            "😀|👍🏽|🇮🇹|❤️|1️⃣ e\u{301} n\u{303} o\u{308}\u{301}\r\n",
            "┌─┬─┐ ╔═╗ ╭─╮ ░▒▓█ ▀▄▌▐ ▁▂▃▄▅▆▇█\r\n",
            "└─┴─┘ ╚═╝ ╰─╯ ⣿⡇⠁ \u{e0b0}\u{e0b1}\u{e0b2}\u{e0b3}\u{e0b4}\u{e0b6}\r\n",
            "\x1b[30;44m ~/lokyr \x1b[34;42m\u{e0b0}\x1b[30m main \x1b[32;49m\u{e0b0}\x1b[0m",
        )
        .to_owned(),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        blocks: None,
        highlights: None,
    }]
}

/// The palette, 256 colors, true colors, reverse video and dim text.
fn colors() -> Vec<Scene> {
    let mut text = String::new();
    for base in [40, 100] {
        for n in 0..8 {
            text.push_str(&format!("\x1b[{}m   ", base + n));
        }
        text.push_str("\x1b[0m\r\n");
    }
    for n in 0..8 {
        text.push_str(&format!("\x1b[{}mAa \x1b[1mAa\x1b[0m ", 30 + n));
    }
    text.push_str("\r\n");
    for n in (16..232).step_by(6) {
        text.push_str(&format!("\x1b[48;5;{n}m "));
    }
    text.push_str("\x1b[0m\r\n");
    for n in 0..36_u32 {
        let (r, g, b) = (255 - n * 7, n * 7, 128);
        text.push_str(&format!("\x1b[48;2;{r};{g};{b}m "));
    }
    text.push_str("\x1b[0m\r\n");
    text.push_str(
        "\x1b[7m reverse \x1b[0m \x1b[31;7m red reverse \x1b[0m \x1b[2;32mdim green\x1b[0m",
    );
    vec![Scene {
        name: "colors",
        columns: 48,
        rows: 6,
        text,
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        blocks: None,
        highlights: None,
    }]
}

/// Every underline's style, colored underlines, the strike and the
/// overline, under descenders and wide characters too.
fn decorations() -> Vec<Scene> {
    vec![Scene {
        name: "decorations",
        columns: 40,
        rows: 4,
        text: concat!(
            "\x1b[4msingle\x1b[0m \x1b[4:2mdouble\x1b[0m \x1b[4:3mcurly\x1b[0m \x1b[4:4mdotted\x1b[0m\r\n",
            "\x1b[4:5mdashed\x1b[0m \x1b[9mstrike\x1b[0m \x1b[53moverline\x1b[0m \x1b[4;9;53mall\x1b[0m\r\n",
            "\x1b[4:3;58;5;196mred curly\x1b[0m \x1b[4;58;2;0;160;255mblue line\x1b[0m\r\n",
            "\x1b[4mgjpqy\x1b[0m \x1b[4m日本\x1b[0m \x1b[9;31mred strike\x1b[0m",
        )
        .to_owned(),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        blocks: None,
        highlights: None,
    }]
}

/// The cursor's shapes, each on a screen of its own: a block over a
/// letter, a bar, an underline, and the hollow block of a window without
/// the focus, over a wide character.
fn cursors() -> Vec<Scene> {
    [
        ("block", CursorShape::Block, "abc\x1b[D"),
        ("bar", CursorShape::Bar, "abc\x1b[D"),
        ("underline", CursorShape::Underline, "abc\x1b[D"),
        ("hollow", CursorShape::Hollow, "a日\x1b[2D"),
    ]
    .into_iter()
    .map(|(_, shape, text)| Scene {
        name: "cursor",
        columns: 8,
        rows: 1,
        text: text.to_owned(),
        cursor: Some(shape),
        selection: None,
        shapes: false,
        fade: None,
        blocks: None,
        highlights: None,
    })
    .collect()
}

/// A search's matches highlighted, the current one apart: over the default
/// background, over a cell's own color, under a selection, and around wide
/// characters, of the dark variant or the light one.
fn highlights(light: bool) -> Vec<Scene> {
    vec![Scene {
        name: if light {
            "highlights-light"
        } else {
            "highlights-dark"
        },
        columns: 32,
        rows: 3,
        text: concat!(
            "find the needle in the stack\r\n",
            "\x1b[42mneedle\x1b[0m on green, needle again\r\n",
            "日本 needle 日本",
        )
        .to_owned(),
        cursor: None,
        selection: Some(((10, 0), (12, 0))),
        shapes: false,
        fade: None,
        blocks: None,
        highlights: Some(Highlights {
            matches: vec![
                ((9, 0), (14, 0)),
                ((0, 1), (5, 1)),
                ((17, 1), (22, 1)),
                ((5, 2), (10, 2)),
            ],
            current: Some(((17, 1), (22, 1))),
            light,
        }),
    }]
}

/// The commands' blocks as Blocks shows them, in the light variant or the
/// dark one: `ls`, which succeeded, `make`, which failed, of its rows
/// tinted, and `seq`, which runs, each of its gutter's bar along it and a
/// divider at its top, and the prompt where the user types.
fn blocks(light: bool) -> Vec<Scene> {
    vec![Scene {
        name: if light { "blocks-light" } else { "blocks-dark" },
        columns: 32,
        rows: 10,
        text: concat!(
            "\x1b]133;A\x07$ \x1b]133;B\x07ls\r\n\x1b]133;C\x07src  docs  README.md\r\n",
            "\x1b]133;D;0\x07\x1b]133;A\x07$ \x1b]133;B\x07make\r\n\x1b]133;C\x07",
            "error: build failed\r\nmake: *** [all] Error 1\r\n",
            "\x1b]133;D;2\x07\x1b]133;A\x07$ \x1b]133;B\x07seq 3\r\n\x1b]133;C\x071\r\n2\r\n3\r\n",
            "\x1b]133;D;0\x07\x1b]133;A\x07$ \x1b]133;B\x07",
        )
        .to_owned(),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        highlights: None,
        blocks: Some((
            lokyr_plugin_sdk::host::BlockLooks {
                bars: true,
                dividers: true,
                failed_tint: true,
                prompt_rows: false,
                spacing: false,
                header_while_running: lokyr_plugin_sdk::host::HeaderWhileRunning::Auto,
            },
            light,
        )),
    }]
}

/// A selection across two rows, over colored text and a wide character.
fn selection() -> Vec<Scene> {
    vec![Scene {
        name: "selection",
        columns: 30,
        rows: 3,
        text: "plain \x1b[31mred\x1b[0m \x1b[42mon green\x1b[0m\r\n日本語 and more\r\nafter"
            .to_owned(),
        cursor: None,
        selection: Some(((2, 0), (5, 1))),
        shapes: false,
        fade: None,
        blocks: None,
        highlights: None,
    }]
}

/// A pane's text, and the same faded toward its background, as a pane's
/// that has not the keyboard, of the splits' default fade: an emoji of its
/// own colors too, faded as an opacity over its cell.
fn dimmed() -> Vec<Scene> {
    let text = "plain \x1b[31mred\x1b[0m \x1b[1;32mbold green\x1b[0m \x1b[44m on blue \x1b[0m 🍎";
    [None, Some(0.15)]
        .into_iter()
        .map(|fade| Scene {
            name: "dim",
            columns: 36,
            rows: 1,
            text: text.to_owned(),
            cursor: None,
            selection: None,
            shapes: false,
            fade,
            blocks: None,
            highlights: None,
        })
        .collect()
}

/// The shapes that the renderer draws itself, without text: the cursor's
/// four shapes on empty cells, and every line on spaces, each style of
/// underline, the strike and the overline.
fn shapes() -> Vec<Scene> {
    let mut scenes: Vec<Scene> = [
        CursorShape::Block,
        CursorShape::Bar,
        CursorShape::Underline,
        CursorShape::Hollow,
    ]
    .into_iter()
    .map(|shape| Scene {
        name: "shapes",
        columns: 8,
        // A row of its own, and an empty one after it, which keeps it apart
        // from the next.
        rows: 2,
        text: "  \x1b[D".to_owned(),
        cursor: Some(shape),
        selection: None,
        shapes: true,
        fade: None,
        blocks: None,
        highlights: None,
    })
    .collect();
    let lines = ["4", "4:2", "4:3", "4:4", "4:5", "9", "53"]
        .map(|style| format!("\x1b[{style}m{}\x1b[0m\r\n", " ".repeat(12)))
        .concat();
    scenes.push(Scene {
        name: "shapes",
        columns: 12,
        rows: 7,
        text: lines.trim_end_matches("\r\n").to_owned(),
        cursor: None,
        selection: None,
        shapes: true,
        fade: None,
        blocks: None,
        highlights: None,
    });
    scenes
}

/// The width of the view tree's image, in points.
const VIEW_WIDTH: f32 = 480.0;

/// A tab of the bar, of a terminal's icon, its title and its close button,
/// in its colors of the active tab or of another.
fn tab(title: &str, active: bool) -> Node {
    let (background, color) = if active {
        ("tabs.active.bg", "tabs.active.fg")
    } else {
        ("tabs.inactive.bg", "tabs.inactive.fg")
    };
    Node::container(vec![
        Node::icon("terminal"),
        Node::text(title),
        Node::icon("close").style(Style {
            color: Some("text.secondary".into()),
            ..Style::default()
        }),
    ])
    .key(title)
    .layout(Box {
        gap: 6.0,
        padding: Edges {
            top: 4.0,
            right: 8.0,
            bottom: 4.0,
            left: 10.0,
        },
        align: Align::Center,
        ..Box::default()
    })
    .style(Style {
        background: Some(background.into()),
        radius: 6.0,
        color: Some(color.into()),
        ..Style::default()
    })
}

/// A toggle of a find bar, of its icon, its background shown when `on`.
fn toggle(icon: &str, on: bool) -> Node {
    Node::container(vec![Node::icon(icon)])
        .key(icon)
        .layout(Box {
            padding: Edges::all(2.0),
            ..Box::default()
        })
        .style(Style {
            background: on.then(|| "button.bg".into()),
            radius: 4.0,
            ..Style::default()
        })
}

/// A text marked as a match of a search, the current one or another.
fn mark(text: &str, token: &str) -> Node {
    Node::container(vec![Node::text(text)]).style(Style {
        background: Some(token.into()),
        radius: 2.0,
        ..Style::default()
    })
}

/// The view tree of the images: a tab bar of two tabs and a button; a find
/// bar floating in its panel, of a border, rounded corners and a shadow, of
/// a field of the focus's border that clips its text, its count and its
/// toggles; a line of the search's matches; and a box that clips a title
/// too long, beside a badge of the accent's color, whose corners show
/// apart from the background.
fn view_tree() -> Node {
    let secondary = || Style {
        color: Some("text.secondary".into()),
        ..Style::default()
    };
    let bar = Node::container(vec![
        tab("~/lokyr", true),
        tab("cargo test", false),
        Node::spacer(),
        Node::icon("add").style(secondary()),
    ])
    .layout(Box {
        gap: 4.0,
        padding: Edges::all(4.0),
        align: Align::Center,
        ..Box::default()
    })
    .style(Style {
        background: Some("tabs.bar.bg".into()),
        ..Style::default()
    });
    let field = Node::container(vec![Node::text("fn main\\(")])
        .layout(Box {
            padding: Edges {
                top: 3.0,
                right: 6.0,
                bottom: 3.0,
                left: 6.0,
            },
            width: Length::Points(160.0),
            ..Box::default()
        })
        .style(Style {
            background: Some("field.bg".into()),
            border: Some(Border {
                color: "field.focus".into(),
                width: 2.0,
            }),
            radius: 5.0,
            clip: true,
            ..Style::default()
        });
    let find = Node::container(vec![
        Node::icon("search").style(secondary()),
        field,
        Node::text("3 of 12").style(secondary()),
        toggle("case-sensitive", false),
        toggle("regex", true),
        toggle("whole-word", false),
        Node::icon("chevron-up"),
        Node::icon("chevron-down"),
        Node::icon("close"),
    ])
    .layout(Box {
        gap: 6.0,
        padding: Edges::all(8.0),
        align: Align::Center,
        ..Box::default()
    })
    .style(Style {
        background: Some("panel.bg".into()),
        border: Some(Border {
            color: "panel.border".into(),
            width: 1.0,
        }),
        radius: 8.0,
        shadow: Some(Shadow::default()),
        ..Style::default()
    });
    let line = Node::container(vec![
        Node::text("let"),
        mark("main", "search.match"),
        Node::text("= run(||"),
        mark("main", "search.match.current"),
        Node::text(")"),
    ])
    .layout(Box {
        gap: 4.0,
        ..Box::default()
    });
    let clipped = Node::container(vec![Node::text("a title that its box clips at its edge")])
        .layout(Box {
            width: Length::Points(150.0),
            padding: Edges::all(4.0),
            ..Box::default()
        })
        .style(Style {
            border: Some(Border {
                color: "separator".into(),
                width: 1.0,
            }),
            radius: 4.0,
            clip: true,
            ..Style::default()
        });
    let badge = Node::container(vec![Node::text("beta")])
        .layout(Box {
            padding: Edges {
                top: 2.0,
                right: 8.0,
                bottom: 2.0,
                left: 8.0,
            },
            ..Box::default()
        })
        .style(Style {
            background: Some("accent".into()),
            radius: 9.0,
            color: Some("panel.bg".into()),
            ..Style::default()
        });
    let last = Node::container(vec![clipped, badge]).layout(Box {
        gap: 12.0,
        align: Align::Center,
        ..Box::default()
    });
    Node::container(vec![bar, find, line, last]).layout(Box {
        direction: Direction::Column,
        gap: 14.0,
        padding: Edges::all(16.0),
        ..Box::default()
    })
}

/// The buttons, the toggles and the separators of the images, in their
/// states: a button at rest, one pressed, one disabled, one of an icon
/// alone, which has the focus, one of an icon and a label; a toggle of an
/// icon off, one on, one off under the pointer, a disabled one on, one of
/// a label off; pop-up buttons of a choice, small, of none and disabled;
/// search fields of a text, empty, and small of a text; a group box of two
/// rows; a shortcut of key caps, tags, and a callout;
/// upright separators between the groups, and a flat one under them; room
/// below for the tooltip of the toggle under the pointer.
fn widgets_tree() -> Node {
    let button = |key: &str, label: &str, icon: &str, disabled: bool| {
        Node::new(Kind::Button(view::Button {
            label: label.to_owned(),
            icon: icon.to_owned(),
            disabled,
            link: false,
            size: Default::default(),
            variant: Default::default(),
            keycaps: false,
        }))
        .key(key)
    };
    let toggle = |key: &str, label: &str, icon: &str, (on, disabled): (bool, bool)| {
        Node::new(Kind::Toggle(view::Toggle {
            label: label.to_owned(),
            icon: icon.to_owned(),
            on,
            disabled,
            size: Default::default(),
        }))
        .key(key)
    };
    let row = |children| {
        Node::container(children).layout(Box {
            gap: 8.0,
            align: Align::Center,
            ..Box::default()
        })
    };
    let variant = |key: &str, label: &str, variant: view::ButtonVariant| {
        Node::new(Kind::Button(view::Button {
            label: label.to_owned(),
            variant,
            ..view::Button::default()
        }))
        .key(key)
    };
    let buttons = row(vec![
        button("replace", "Replace", "", false),
        button("pressed", "Replace", "", false),
        button("all", "Replace All", "", true),
        Node::separator(),
        button("add", "", "add", false),
        button("settings", "Settings", "settings", false),
    ]);
    let actions = row(vec![
        variant("remove", "Remove", view::ButtonVariant::Destructive),
        variant("cancel", "Cancel", view::ButtonVariant::Plain),
        variant("back-up", "Back Up", view::ButtonVariant::Default),
    ]);
    let toggles = row(vec![
        toggle("case", "", "case-sensitive", (false, false)),
        toggle("regex", "", "regex", (true, false)),
        toggle("word", "", "whole-word", (false, false)).tooltip("Whole Word"),
        Node::separator(),
        toggle("pin", "", "pin", (true, true)),
        toggle("wrap", "Wrap Around", "", (false, false)),
    ]);
    let switch = |key: &str, label: &str, (on, disabled, size): (bool, bool, ControlSize)| {
        Node::new(Kind::Switch(view::Switch {
            label: label.to_owned(),
            on,
            disabled,
            size,
        }))
        .key(key)
    };
    let switches = row(vec![
        switch("notify", "Notify", (true, false, ControlSize::Regular)),
        switch("sound", "Sound", (false, false, ControlSize::Regular)),
        switch("compact", "", (true, false, ControlSize::Small)),
        Node::separator(),
        switch("locked", "Locked", (true, true, ControlSize::Regular)),
        switch("held", "", (false, true, ControlSize::Small)),
    ]);
    let checkbox = |key: &str, label: &str, (on, disabled): (bool, bool)| {
        Node::new(Kind::Checkbox(view::Checkbox {
            label: label.to_owned(),
            on,
            disabled,
            ..view::Checkbox::default()
        }))
        .key(key)
    };
    let mut every = Node::radios(
        vec![
            view::RadioOption::new("Daily"),
            view::RadioOption::new("Weekly"),
            view::RadioOption {
                label: "Monthly".to_owned(),
                disabled: true,
            },
        ],
        Some(1),
    )
    .key("every");
    if let Kind::Radios(radios) = &mut every.kind {
        radios.across = true;
    }
    let checks = row(vec![
        checkbox("compress", "Compress", (true, false)),
        checkbox("encrypt", "Encrypt", (false, false)),
        Node::new(Kind::Checkbox(view::Checkbox {
            label: "Both".to_owned(),
            mixed: true,
            ..view::Checkbox::default()
        }))
        .key("both"),
        checkbox("verify", "", (true, true)),
    ]);
    let pop_up = |key: &str, choices: &[&str], chosen: Option<usize>, size: ControlSize| {
        Node::new(Kind::PopUp(view::PopUp {
            choices: choices.iter().map(|&choice| choice.to_owned()).collect(),
            chosen,
            placeholder: "Not set".to_owned(),
            size,
            ..view::PopUp::default()
        }))
        .key(key)
    };
    let mut held = pop_up("never", &["Never"], Some(0), ControlSize::Regular);
    if let Kind::PopUp(own) = &mut held.kind {
        own.disabled = true;
    }
    let small = Style {
        text_size: Some(lokyr_plugin_sdk::view::TextSize::Small),
        ..Style::default()
    };
    let searches = row(vec![
        Node::field("Search")
            .key("search")
            .search()
            .holding("needle")
            .layout(Box {
                width: Length::Points(140.0),
                ..Box::default()
            }),
        Node::field("Search")
            .key("search-empty")
            .search()
            .layout(Box {
                width: Length::Points(120.0),
                ..Box::default()
            }),
        Node::field("Search")
            .key("search-small")
            .search()
            .holding("small")
            .style(small)
            .layout(Box {
                width: Length::Points(120.0),
                ..Box::default()
            }),
    ]);
    let detail = |name: &str, value: &str| {
        Node::container(vec![
            Node::text(name),
            Node::spacer(),
            Node::text(value).style(Style {
                color: Some("text.secondary".into()),
                ..Style::default()
            }),
        ])
        .layout(Box {
            align: Align::Center,
            height: Length::Points(32.0),
            padding: Edges {
                top: 2.0,
                right: 10.0,
                bottom: 2.0,
                left: 10.0,
            },
            ..Box::default()
        })
    };
    let notes = row(vec![
        Node::keys("⇧⌘P"),
        Node::tag(view::Tone::Success, "Active"),
        Node::tag(view::Tone::Neutral, "Disabled"),
        Node::tag(view::Tone::Info, "Replaced"),
    ]);
    let callout = Node::callout(
        view::Tone::Warning,
        "config.toml does not read at line 3: expected a value.",
    );
    let grouped = Node::group(vec![
        detail("Version", "1.4.0"),
        detail("Theme", "Lokyr Dark"),
    ])
    .key("grouped");
    let pop_ups = row(vec![
        pop_up(
            "cadence",
            &["Day", "Week", "Month"],
            Some(1),
            ControlSize::Regular,
        ),
        pop_up("font", &["SF Mono", "Menlo"], Some(0), ControlSize::Small),
        pop_up("unset", &["Menlo"], None, ControlSize::Small),
        held,
    ]);
    let slider = |key: &str, value: f64, size: ControlSize, disabled: bool| {
        Node::new(Kind::Slider(view::Slider {
            value,
            size,
            disabled,
            ..view::Slider::default()
        }))
        .key(key)
        .layout(Box {
            width: Length::Points(90.0),
            ..Box::default()
        })
    };
    let sliders = row(vec![
        slider("large", 0.3, ControlSize::Large, false),
        slider("regular", 0.0, ControlSize::Regular, false),
        slider("small", 1.0, ControlSize::Small, false),
        slider("dimmed", 0.6, ControlSize::Mini, true),
    ]);
    let panel = Node::container(vec![
        buttons,
        actions,
        switches,
        checks,
        row(vec![every]),
        pop_ups,
        sliders,
        searches,
        toggles,
        Node::separator(),
        grouped,
        notes,
        callout,
    ])
    .layout(Box {
        direction: Direction::Column,
        gap: 10.0,
        padding: Edges::all(12.0),
        ..Box::default()
    })
    .style(Style {
        background: Some("panel.bg".into()),
        border: Some(Border {
            color: "panel.border".into(),
            width: 1.0,
        }),
        radius: 8.0,
        ..Style::default()
    });
    Node::container(vec![panel]).layout(Box {
        direction: Direction::Column,
        padding: Edges {
            top: 16.0,
            right: 16.0,
            bottom: 48.0,
            left: 16.0,
        },
        ..Box::default()
    })
}

/// A panel of the window's theme over the same within a part of the theme
/// Other: a title, a secondary text, a button, one under the pointer, a
/// toggle on, a link, a line and a progress's bar.
fn themed_tree() -> Node {
    use lokyr_plugin_sdk::view::{Progress, ProgressState};
    let panel = |prefix: &str, title: &str| {
        let key = |name: &str| format!("{prefix}-{name}");
        let button = |name: &str, label: &str, link: bool| {
            Node::new(Kind::Button(view::Button {
                label: label.to_owned(),
                icon: String::new(),
                disabled: false,
                link,
                size: Default::default(),
                variant: Default::default(),
                keycaps: false,
            }))
            .key(key(name).as_str())
        };
        let controls = Node::container(vec![
            button("apply", "Apply", false),
            button("hovered", "Cancel", false),
            Node::new(Kind::Toggle(view::Toggle {
                label: "Wrap Around".to_owned(),
                icon: String::new(),
                on: true,
                disabled: false,
                size: Default::default(),
            }))
            .key(key("toggle").as_str()),
            button("link", "More Info", true),
        ])
        .layout(Box {
            gap: 8.0,
            align: Align::Center,
            ..Box::default()
        });
        let progress = Node::new(Kind::Progress(Progress {
            state: ProgressState::Normal,
            value: 0.6,
            ..Progress::default()
        }))
        .layout(Box {
            width: Length::Points(200.0),
            ..Box::default()
        });
        vec![
            Node::text(title),
            Node::text("Of its own theme's colors").style(Style {
                color: Some("text.secondary".into()),
                ..Style::default()
            }),
            controls,
            Node::separator(),
            progress,
        ]
    };
    let boxed = |node: Node| {
        node.layout(Box {
            direction: Direction::Column,
            gap: 10.0,
            padding: Edges::all(12.0),
            ..Box::default()
        })
        .style(Style {
            background: Some("panel.bg".into()),
            border: Some(Border {
                color: "panel.border".into(),
                width: 1.0,
            }),
            radius: 8.0,
            ..Style::default()
        })
    };
    Node::container(vec![
        boxed(Node::container(panel("window", "The Window's"))),
        boxed(Node::themed("Other", panel("part", "A Part's"))),
    ])
    .layout(Box {
        direction: Direction::Column,
        gap: 12.0,
        padding: Edges::all(16.0),
        ..Box::default()
    })
}

/// The progresses of the images, of the states that the GPU draws, the
/// indeterminate one's moving part the window server's: bars normal, in
/// error and paused, of their pills, and one of its own colors, square and
/// 10 points high; rings of each, of lines 2, 3 and 4 points thick.
fn progress_tree() -> Node {
    use lokyr_plugin_sdk::view::{Progress, ProgressShape, ProgressState};
    let states = [
        (ProgressState::Normal, 0.4),
        (ProgressState::Error, 0.7),
        (ProgressState::Paused, 0.55),
    ];
    let mut bars: Vec<Node> = states
        .into_iter()
        .map(|(state, value)| {
            Node::new(Kind::Progress(Progress {
                state,
                value,
                ..Progress::default()
            }))
        })
        .collect();
    bars.push(
        Node::new(Kind::Progress(Progress {
            value: 0.65,
            radius: Some(0.0),
            ..Progress::default()
        }))
        .layout(Box {
            height: Length::Points(10.0),
            ..Box::default()
        })
        .style(Style {
            background: Some("field.border".into()),
            color: Some("accent".into()),
            ..Style::default()
        }),
    );
    let rings: Vec<Node> = states
        .into_iter()
        .zip([(16.0, 2.0), (24.0, 3.0), (32.0, 4.0)])
        .map(|((state, value), (side, thickness))| {
            Node::new(Kind::Progress(Progress {
                state,
                value,
                shape: ProgressShape::Ring,
                thickness,
                ..Progress::default()
            }))
            .layout(Box {
                width: Length::Points(side),
                height: Length::Points(side),
                ..Box::default()
            })
        })
        .collect();
    let rings = Node::container(rings).layout(Box {
        gap: 16.0,
        align: Align::Center,
        ..Box::default()
    });
    bars.push(rings);
    // Dots of the states' values, and an indeterminate one's track.
    let dots: Vec<Node> = states
        .into_iter()
        .chain([(ProgressState::Indeterminate, 0.0)])
        .zip([10.0, 16.0, 24.0, 16.0])
        .map(|((state, value), side)| {
            Node::new(Kind::Progress(Progress {
                state,
                value,
                shape: ProgressShape::Dots,
                ..Progress::default()
            }))
            .layout(Box {
                width: Length::Points(side),
                height: Length::Points(side),
                ..Box::default()
            })
        })
        .collect();
    bars.push(Node::container(dots).layout(Box {
        gap: 16.0,
        align: Align::Center,
        ..Box::default()
    }));
    Node::container(bars).layout(Box {
        direction: Direction::Column,
        gap: 12.0,
        padding: Edges::all(16.0),
        ..Box::default()
    })
}

/// The node of `key` in `tree`.
fn find(tree: &Tree, key: &str) -> NodeId {
    tree.by_key(&key.into()).unwrap()
}

/// Draws the view tree at `scale`, in the dark variant or the light one,
/// and compares the image with its golden one.
fn check_view(dark: bool, scale: u32) {
    check_tree("view", &view_tree(), (dark, scale), |_| {
        (None, None, None, None)
    });
}

/// Draws the widgets' tree at `scale`, in the dark variant or the light
/// one, of the focus on the button of an icon, the pointer over the
/// toggle off and pressing a button, and the toggle's tooltip, and of
/// switches on and off, small and disabled, and compares the image with
/// its golden one.
fn check_widgets(dark: bool, scale: u32) {
    check_tree("widgets", &widgets_tree(), (dark, scale), |tree| {
        (
            Some(find(tree, "add")),
            Some(find(tree, "word")),
            Some(find(tree, "pressed")),
            Some("Whole Word"),
        )
    });
}

/// Draws `root` at `scale`, in the dark variant or the light one, of the
/// node with the focus, the one under the pointer, the one pressed and a
/// tooltip under that one, as `states` gives them of the tree, and
/// compares the image with its golden one, `{name}-{appearance}-{scale}x`.
fn check_tree(
    name: &str,
    root: &Node,
    look: (bool, u32),
    states: impl Fn(
        &Tree,
    ) -> (
        Option<NodeId>,
        Option<NodeId>,
        Option<NodeId>,
        Option<&'static str>,
    ),
) {
    check_tree_of(
        name,
        root,
        (look.0, look.1, VIEW_WIDTH),
        states,
        &lokyr_ui_core::paint::NO_PREVIEWS,
    );
}

/// [`check_tree`], in a room `across` points wide, of the themes of the
/// tree's parts that name one, `previews`.
fn check_tree_of(
    name: &str,
    root: &Node,
    (dark, scale, across): (bool, u32, f32),
    states: impl Fn(
        &Tree,
    ) -> (
        Option<NodeId>,
        Option<NodeId>,
        Option<NodeId>,
        Option<&'static str>,
    ),
    previews: &lokyr_ui_core::paint::Previews,
) {
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let variant = Theme::builtin().variant(dark).clone();
    let mut tree = Tree::new();
    let changes = tree.update(root).unwrap();
    let mut layout = Layout::new(scale as f32);
    layout.update(&tree, &changes);
    let width = across * scale as f32;
    layout.compute(&tree, Some(width), None, &mut drawing.font);
    let frame = layout.frame(&tree, tree.root().unwrap()).unwrap();
    let (width, height) = (frame.width as u32, frame.height as u32);
    let (focused, hovered, pressed, tip) = states(&tree);
    // The texts that the fields' nodes give, and the lists' rows that
    // show.
    let mut fields = Fields::new();
    fields.updated(&tree);
    let mut lists = Lists::new();
    lists.lay_out(&tree, &layout, &mut drawing.font);
    drawing.font.begin_frame();
    let mut items = paint(
        &tree,
        &layout,
        &mut drawing.font,
        &variant.tokens,
        (0.0, 0.0),
        Shown {
            dark,
            focused,
            fields: &fields,
            hovered,
            pressed,
            slid: None,
            lists: &lists,
            motion: None,
            fills: Fills::All,
            pictures: &lokyr_ui_core::paint::NO_PICTURES,
            previews,
        },
    );
    // The tooltip, as the pointer rested at the middle of the node under
    // it.
    if let (Some(text), Some(node)) = (tip, hovered) {
        let over = layout.frame(&tree, node).unwrap();
        let at = (over.x + over.width / 2.0, over.y + over.height / 2.0);
        items.extend(tooltip(
            &mut drawing.font,
            &variant.tokens,
            text,
            (at, (frame.width, frame.height)),
            (scale as f32, dark),
        ));
    }
    let list = DisplayList {
        background: lokyr_render_core::Color::from_rgb8(
            variant.colors.background.r,
            variant.colors.background.g,
            variant.colors.background.b,
        ),
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let appearance = if dark { "dark" } else { "light" };
    let most = (f64::from(width * height) * SHARE) as usize;
    compare(
        &format!("{name}-{appearance}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

/// The directory of the golden images.
fn golden() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden")
}

/// Writes `pixels`, RGBA, `width` by `height`, as a PNG at `path`.
fn write_png(path: &Path, width: u32, height: u32, pixels: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let mut encoder = png::Encoder::new(BufWriter::new(File::create(path).unwrap()), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::High);
    encoder
        .write_header()
        .unwrap()
        .write_image_data(pixels)
        .unwrap();
}

/// The PNG at `path`: its width, its height and its RGBA pixels.
fn read_png(path: &Path) -> Option<(u32, u32, Vec<u8>)> {
    let decoder = png::Decoder::new(std::io::BufReader::new(File::open(path).ok()?));
    let mut reader = decoder.read_info().ok()?;
    let mut pixels = vec![0; reader.output_buffer_size()?];
    let info = reader.next_frame(&mut pixels).ok()?;
    if info.color_type != png::ColorType::Rgba || info.bit_depth != png::BitDepth::Eight {
        return None;
    }
    pixels.truncate(info.buffer_size());
    Some((info.width, info.height, pixels))
}

/// How many of the pixels of two images of the same size differ by more
/// than `CHANNEL` in one of their components, and a map of them, red on
/// the expected image faded.
fn differences(expected: &[u8], actual: &[u8]) -> (usize, Vec<u8>) {
    let mut count = 0;
    let mut map = Vec::with_capacity(expected.len());
    for (want, got) in expected
        .as_chunks::<4>()
        .0
        .iter()
        .zip(actual.as_chunks::<4>().0)
    {
        let differs = want.iter().zip(got).any(|(a, b)| a.abs_diff(*b) > CHANNEL);
        if differs {
            count += 1;
            map.extend_from_slice(&[255, 0, 0, 255]);
        } else {
            map.extend(want[..3].iter().map(|c| c / 4));
            map.push(255);
        }
    }
    (count, map)
}

/// Draws `scenes` at `scale`, and compares the image with its golden one.
fn check(scenes: &[Scene], scale: u32) {
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let (width, height, pixels) = drawing.draw(scenes);
    let most = if scenes[0].shapes {
        SHAPES * (scale * scale) as usize
    } else {
        (f64::from(width * height) * SHARE) as usize
    };
    let name = format!("{}-{scale}x", scenes[0].name);
    compare(&name, (width, height, &pixels), most);
}

/// Compares the image `name` drawn, its width, its height and its pixels,
/// with its golden one, of which `most` pixels can differ; or writes it as
/// the golden one, when asked.
fn compare(name: &str, (width, height, pixels): (u32, u32, &[u8]), most: usize) {
    let path = golden().join(format!("{name}.png"));
    if std::env::var_os("LOKYR_GOLDEN_UPDATE").is_some() {
        write_png(&path, width, height, pixels);
        return;
    }
    let failed = Path::new(env!("CARGO_TARGET_TMPDIR")).join("golden");
    let actual = failed.join(format!("{name}.png"));
    let Some((want_width, want_height, expected)) = read_png(&path) else {
        write_png(&actual, width, height, pixels);
        panic!(
            "{} is not there, or is not an RGBA image: the image drawn is {}; \
             LOKYR_GOLDEN_UPDATE=1 writes the golden images",
            path.display(),
            actual.display()
        );
    };
    if (want_width, want_height) != (width, height) {
        write_png(&actual, width, height, pixels);
        panic!(
            "{name} is {width} by {height} pixels, where {} is {want_width} by {want_height}: \
             the image drawn is {}",
            path.display(),
            actual.display()
        );
    }
    let (count, map) = differences(&expected, pixels);
    if count > most {
        write_png(&actual, width, height, pixels);
        let map_path = failed.join(format!("{name}-differences.png"));
        write_png(&map_path, width, height, &map);
        panic!(
            "{name}: {count} pixels differ from {}, more than {most}: the image drawn is {}, \
             and the pixels that differ are red in {}",
            path.display(),
            actual.display(),
            map_path.display()
        );
    }
}

#[test]
fn text_draws_as_its_golden_image() {
    for scale in [1, 2] {
        check(&text(), scale);
    }
}

#[test]
fn colors_draw_as_their_golden_image() {
    for scale in [1, 2] {
        check(&colors(), scale);
    }
}

#[test]
fn decorations_draw_as_their_golden_image() {
    for scale in [1, 2] {
        check(&decorations(), scale);
    }
}

/// The scroll bars over a pane of text, in the light variant or the dark
/// one, at `scale`, one under the other: thin, as the view scrolls; wide
/// over its track, as the pointer is over it, of a search's marks, the
/// current one apart; and pressed, as a drag holds it, at the screen.
fn check_bars(light: bool, scale: u32) {
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let lines: Vec<String> = (1..=8).map(|n| format!("line {n} of the output")).collect();
    let scene = Scene {
        name: if light {
            "scrollbar-light"
        } else {
            "scrollbar-dark"
        },
        columns: 32,
        rows: 8,
        text: lines.join("\r\n"),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        blocks: None,
        highlights: Some(Highlights {
            matches: Vec::new(),
            current: None,
            light,
        }),
    };
    let tokens = Theme::builtin().variant(!light).tokens.clone();
    let rows = |top: u64| Rows {
        total: 400,
        top,
        share: 0.0,
        shown: 8,
    };
    let mark = |at: f32, current: bool| Mark { at, current };
    let bars = [
        (
            rows(120),
            Look {
                opacity: 1.0,
                wide: false,
                pressed: false,
            },
            Vec::new(),
        ),
        (
            rows(300),
            Look {
                opacity: 1.0,
                wide: true,
                pressed: false,
            },
            vec![mark(0.1, false), mark(0.35, false), mark(0.8, true)],
        ),
        (
            rows(392),
            Look {
                opacity: 1.0,
                wide: true,
                pressed: true,
            },
            Vec::new(),
        ),
    ];
    let (mut items, mut background, mut y, mut width) = (Vec::new(), None, MARGIN, 0);
    for (rows, look, marks) in &bars {
        let (batch, color) = drawing.batch(&scene, (MARGIN as i32, y as i32));
        let pane = Rect {
            x: MARGIN as i32,
            y: y as i32,
            width: u32::from(scene.columns) * batch.cell_width,
            height: u32::from(scene.rows) * batch.cell_height,
        };
        width = width.max(pane.width);
        y += pane.height;
        background.get_or_insert(color);
        items.push(Item::Cells(batch));
        let area = scrollbar::area(pane, scale as f32);
        items.push(Item::Shapes(scrollbar::shapes(
            area,
            *rows,
            *look,
            marks,
            &tokens,
            scale as f32,
        )));
    }
    let (width, height) = (width + 2 * MARGIN, y + MARGIN);
    let list = DisplayList {
        background: background.unwrap_or_default(),
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    compare(
        &format!("{}-{scale}x", scene.name),
        (width, height, &pixels),
        most,
    );
}

#[test]
fn the_scroll_bars_draw_as_their_golden_images() {
    for light in [false, true] {
        for scale in [1, 2] {
            check_bars(light, scale);
        }
    }
}

#[test]
fn a_search_s_matches_draw_highlighted_as_their_golden_images() {
    for light in [false, true] {
        for scale in [1, 2] {
            check(&highlights(light), scale);
        }
    }
}

#[test]
fn the_commands_blocks_draw_as_their_golden_images() {
    for light in [false, true] {
        for scale in [1, 2] {
            check(&blocks(light), scale);
        }
    }
}

#[test]
fn the_cursor_s_shapes_draw_as_their_golden_image() {
    for scale in [1, 2] {
        check(&cursors(), scale);
    }
}

#[test]
fn the_cursor_s_lock_draws_as_its_golden_image() {
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        // A password's prompt, whose block shows the lock in its place.
        let scene = Scene {
            name: "cursor-lock",
            columns: 13,
            rows: 1,
            text: "Password: ".to_owned(),
            cursor: Some(CursorShape::Block),
            selection: None,
            shapes: false,
            fade: None,
            blocks: None,
            highlights: None,
        };
        let origin = (MARGIN as i32, MARGIN as i32);
        let (mut batch, background) = drawing.batch(&scene, origin);
        let cell = *drawing.font.cell();
        cells::lock_cursor(&mut batch, &cell, &mut drawing.font);
        assert!(batch.cursor.is_none(), "the font has no lock");
        let width = u32::from(scene.columns) * batch.cell_width + 2 * MARGIN;
        let height = u32::from(scene.rows) * batch.cell_height + 2 * MARGIN;
        let list = DisplayList {
            background,
            items: vec![Item::Cells(batch)],
            frame: drawing.font.atlas_frame(),
        };
        let updates = drawing.font.texture_updates();
        drawing.renderer.update_textures(&updates).unwrap();
        let pixels = drawing
            .renderer
            .draw_offscreen(&list, width, height)
            .unwrap();
        let most = (f64::from(width * height) * SHARE) as usize;
        compare(
            &format!("{}-{scale}x", scene.name),
            (width, height, &pixels),
            most,
        );
    }
}

#[test]
fn the_shapes_draw_as_their_golden_image() {
    for scale in [1, 2] {
        check(&shapes(), scale);
    }
}

/// An image of 2 by 2 pixels, red, green, blue and white, opaque, and one
/// of a pixel of white of half an opacity, premultiplied.
const IMAGE: [u8; 16] = [
    255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
];
const VEIL: [u8; 4] = [128, 128, 128, 128];

#[test]
fn inline_images_draw_under_the_text_and_over_it_as_their_golden_images() {
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        let scene = Scene {
            name: "inline-images",
            columns: 10,
            rows: 3,
            text: " Lokyr\r\n images".to_owned(),
            cursor: None,
            selection: None,
            shapes: false,
            fade: None,
            blocks: None,
            highlights: None,
        };
        let origin = (MARGIN as i32, MARGIN as i32);
        let (batch, background) = drawing.batch(&scene, origin);
        let (cell_width, cell_height) = (batch.cell_width, batch.cell_height);
        let under = drawing
            .renderer
            .picture_of_pixels(&IMAGE, 2, 2)
            .unwrap()
            .expect("a picture");
        let over = drawing
            .renderer
            .picture_of_pixels(&VEIL, 1, 1)
            .unwrap()
            .expect("a picture");
        // The image over the first two rows' first six cells, under the
        // text; the veil over the last row's last four, over it.
        let rect = |column: u32, row: u32, columns: u32, rows: u32| lokyr_render_core::Rect {
            x: origin.0 + (column * cell_width) as i32,
            y: origin.1 + (row * cell_height) as i32,
            width: columns * cell_width,
            height: rows * cell_height,
        };
        let width = u32::from(scene.columns) * cell_width + 2 * MARGIN;
        let height = u32::from(scene.rows) * cell_height + 2 * MARGIN;
        let list = DisplayList {
            background,
            items: vec![
                Item::Picture {
                    rect: rect(0, 0, 6, 2),
                    picture: under,
                },
                Item::Cells(batch),
                Item::Picture {
                    rect: rect(6, 1, 4, 2),
                    picture: over,
                },
            ],
            frame: drawing.font.atlas_frame(),
        };
        let updates = drawing.font.texture_updates();
        drawing.renderer.update_textures(&updates).unwrap();
        let pixels = drawing
            .renderer
            .draw_offscreen(&list, width, height)
            .unwrap();
        let most = (f64::from(width * height) * SHARE) as usize;
        compare(
            &format!("inline-images-{scale}x"),
            (width, height, &pixels),
            most,
        );
    }
}

#[test]
fn an_image_under_the_text_draws_over_the_cells_backgrounds_as_its_golden_images() {
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        // The first row of a blue background, under the image.
        let scene = Scene {
            name: "inline-images-backgrounds",
            columns: 10,
            rows: 3,
            text: "\x1b[44m Lokyr    \x1b[0m\r\n images".to_owned(),
            cursor: None,
            selection: None,
            shapes: false,
            fade: None,
            blocks: None,
            highlights: None,
        };
        let origin = (MARGIN as i32, MARGIN as i32);
        let (mut batch, background) = drawing.batch(&scene, origin);
        let (cell_width, cell_height) = (batch.cell_width, batch.cell_height);
        let under = drawing
            .renderer
            .picture_of_pixels(&IMAGE, 2, 2)
            .unwrap()
            .expect("a picture");
        // The backgrounds alone, the image over the first two rows' first
        // six cells, then the text of no background over it.
        let backgrounds = lokyr_render_core::CellBatch {
            backgrounds: std::mem::take(&mut batch.backgrounds),
            glyphs: Vec::new(),
            lines: Vec::new(),
            cursor: None,
            ..batch
        };
        let width = u32::from(scene.columns) * cell_width + 2 * MARGIN;
        let height = u32::from(scene.rows) * cell_height + 2 * MARGIN;
        let list = DisplayList {
            background,
            items: vec![
                Item::Cells(backgrounds),
                Item::Picture {
                    rect: lokyr_render_core::Rect {
                        x: origin.0,
                        y: origin.1,
                        width: 6 * cell_width,
                        height: 2 * cell_height,
                    },
                    picture: under,
                },
                Item::Cells(batch),
            ],
            frame: drawing.font.atlas_frame(),
        };
        let updates = drawing.font.texture_updates();
        drawing.renderer.update_textures(&updates).unwrap();
        let pixels = drawing
            .renderer
            .draw_offscreen(&list, width, height)
            .unwrap();
        let most = (f64::from(width * height) * SHARE) as usize;
        compare(
            &format!("inline-images-backgrounds-{scale}x"),
            (width, height, &pixels),
            most,
        );
    }
}

/// A picture as a photo's: a sky that fades down to a sea, a sun and two
/// hills, of 96 by 60 pixels.
fn landscape() -> (u32, u32, Vec<u8>) {
    let (width, height) = (96, 60);
    let mut pixels = Vec::new();
    for y in 0..height {
        for x in 0..width {
            let (across, down) = (x as f32, y as f32);
            let hill = |top: f32, middle: f32, steep: f32| {
                down > top + (across - middle).powi(2) * steep && down < 42.0
            };
            let sun = (across - 70.0).hypot(down - 14.0) < 8.0;
            let color = if down >= 42.0 {
                [30, 90, 140 + (y as u8 - 42) * 3]
            } else if hill(20.0, 24.0, 0.03) {
                [60, 120, 70]
            } else if hill(28.0, 58.0, 0.02) {
                [90, 150, 90]
            } else if sun {
                [255, 210, 90]
            } else {
                [120 + y as u8 * 3, 170 + y as u8, 230]
            };
            pixels.extend(color);
            pixels.push(255);
        }
    }
    (width, height, pixels)
}

#[test]
fn a_background_image_draws_under_the_cells_as_its_golden_images_of_each_fit() {
    use lokyr_ui_core::wallpaper::{Fit, Wallpaper};
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        let scene = Scene {
            name: "background-image",
            columns: 34,
            rows: 9,
            text: "$ ls\r\n\x1b[34mcrates\x1b[0m  Cargo.toml  README.md\r\n$ \x1b[7m git log \x1b[0m\r\n\x1b[33m264eb2a\x1b[0m A budget\r\n\x1b[33m579feca\x1b[0m A check\r\n\x1b[42;30m done \x1b[0m\r\n$ ".to_owned(),
            cursor: Some(CursorShape::Block),
            selection: None,
            shapes: false,
            fade: None,
            blocks: None,
            highlights: None,
        };
        let origin = (MARGIN as i32, MARGIN as i32);
        let (batch, background) = drawing.batch(&scene, origin);
        let width = u32::from(scene.columns) * batch.cell_width + 2 * MARGIN;
        let height = u32::from(scene.rows) * batch.cell_height + 2 * MARGIN;
        let (own_width, own_height, pixels) = landscape();
        let picture = drawing
            .renderer
            .picture_of_pixels(&pixels, own_width, own_height)
            .unwrap()
            .expect("a picture");
        let updates = drawing.font.texture_updates();
        drawing.renderer.update_textures(&updates).unwrap();
        for (name, fit) in [
            ("cover", Fit::Cover),
            ("contain", Fit::Contain),
            ("tile", Fit::Tile),
            ("center", Fit::Center),
        ] {
            let image = Wallpaper {
                picture,
                copy: fit
                    .copy((own_width, own_height), (width, height), f64::from(scale))
                    .unwrap(),
                repeats: fit == Fit::Tile,
                opacity: 0.3,
            };
            let window = lokyr_render_core::Rect {
                x: 0,
                y: 0,
                width,
                height,
            };
            let list = DisplayList {
                background,
                items: vec![image.over(window).unwrap(), Item::Cells(batch.clone())],
                frame: drawing.font.atlas_frame(),
            };
            let pixels = drawing
                .renderer
                .draw_offscreen(&list, width, height)
                .unwrap();
            let most = (f64::from(width * height) * SHARE) as usize;
            compare(
                &format!("{}-{name}-{scale}x", scene.name),
                (width, height, &pixels),
                most,
            );
        }
    }
}

/// A sixel string of an image of `cell`'s 8 columns by a row and a half,
/// of a transparent background: bands of two columns each, red, green and
/// blue of RGB registers, and yellow of an HLS register drawn on every
/// other row of pixels, so that the cells' background shows through.
fn sixel_bands((cell_width, cell_height): (u32, u32)) -> String {
    let (width, height) = (8 * cell_width, cell_height * 3 / 2);
    let mut sixel = format!(
        "\x1bP0;1q\"1;1;{width};{height}#1;2;100;0;0#2;2;0;100;0#3;2;0;0;100#4;1;180;50;100"
    );
    let bands = height.div_ceil(6);
    for band in 0..bands {
        // The rows of pixels of the last band that the image takes.
        let rows = (height - band * 6).min(6);
        let full = (1_u8 << rows) - 1;
        for color in 1..=4_u32 {
            let bits = if color == 4 { full & 0b01_0101 } else { full };
            let skip = (color - 1) * 2 * cell_width;
            sixel.push_str(&format!(
                "#{color}!{skip}?!{}{}$",
                2 * cell_width,
                char::from(b'?' + bits)
            ));
        }
        sixel.push('-');
    }
    sixel.push_str("\x1b\\");
    sixel
}

#[test]
fn a_sixel_image_draws_under_the_text_that_carves_it_as_its_golden_images() {
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        let cell = *drawing.font.cell();
        // The first row of a blue background, the image after `ab` on it,
        // text written over its second row, then a row after it.
        let text = format!(
            "\x1b[44m\x1b[Kab\x1b[0m{}\x1b[2;5Hxy\x1b[3;1Hafter",
            sixel_bands((cell.width, cell.height))
        );
        let scene = Scene {
            name: "sixel",
            columns: 12,
            rows: 3,
            text,
            cursor: None,
            selection: None,
            shapes: false,
            fade: None,
            blocks: None,
            highlights: None,
        };
        let origin = (MARGIN as i32, MARGIN as i32);
        let (batch, background, placed) = drawing.batch_and_images(&scene, origin);
        // The image, and the pieces around the two cells that the text
        // took out of it.
        assert_eq!(
            placed
                .iter()
                .map(|placed| (placed.column, placed.row, placed.columns, placed.rows))
                .collect::<Vec<_>>(),
            [(2, 0, 8, 1), (2, 1, 2, 1), (6, 1, 4, 1)]
        );
        compare_images(&mut drawing, &scene, scale, (batch, background), &placed);
    }
}

/// Compares `scene`, of its `batch` and its background, with its golden
/// image at `scale`, its images as `placed` tells them drawn as the app
/// draws them: over the cells' backgrounds, and under the text or over it.
fn compare_images(
    drawing: &mut Drawing,
    scene: &Scene,
    scale: u32,
    (mut batch, background): (CellBatch, lokyr_render_core::Color),
    placed: &[Placed],
) {
    let (cell_width, cell_height) = (batch.cell_width, batch.cell_height);
    let mut layers = InlineImages::default().items(
        &mut drawing.renderer,
        &Fake::default(),
        placed,
        ImageGrid {
            pane: 1,
            corner: (batch.x, batch.y),
            up: 0,
            cell: (cell_width, cell_height),
            size: (scene.columns, scene.rows),
        },
        Instant::now(),
    );
    assert!(layers.below.is_empty());
    let backgrounds = lokyr_render_core::CellBatch {
        backgrounds: std::mem::take(&mut batch.backgrounds),
        glyphs: Vec::new(),
        lines: Vec::new(),
        cursor: None,
        ..batch
    };
    let width = u32::from(scene.columns) * cell_width + 2 * MARGIN;
    let height = u32::from(scene.rows) * cell_height + 2 * MARGIN;
    let mut items = vec![Item::Cells(backgrounds)];
    items.append(&mut layers.under);
    items.push(Item::Cells(batch));
    items.append(&mut layers.over);
    let list = DisplayList {
        background,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let name = format!("{}-{scale}x", scene.name);
    compare(&name, (width, height, &pixels), most);
}

/// kitty's command that keeps the image `id`, of `columns` by `rows` cells
/// of `cell` pixels, each half of its columns of a color, in base64.
fn halves(id: u32, (columns, rows): (u32, u32), cell: (u32, u32), colors: [&str; 2]) -> String {
    let (width, height) = (columns * cell.0, rows * cell.1);
    let half = width as usize / 2;
    let row = format!(
        "{}{}",
        colors[0].repeat(half),
        colors[1].repeat(width as usize - half)
    );
    format!(
        "\x1b_Ga=t,q=2,f=24,i={id},s={width},v={height};{}\x1b\\",
        row.repeat(height as usize)
    )
}

#[test]
fn an_image_beside_the_one_it_is_relative_to_draws_as_its_golden_images() {
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        let cell = (drawing.font.cell().width, drawing.font.cell().height);
        // An image of 4 cells by 2, red and blue, under the text; a green
        // and yellow one on its lower right corner, over the text; and one
        // whose left half is left of the screen, of which the right, cyan,
        // shows.
        let text = format!(
            "{}{}{}\x1b[1;3H\x1b_Ga=p,q=2,i=1,z=-1,C=1\x1b\\\
             \x1b_Ga=p,q=2,i=2,P=1,H=3,V=1\x1b\\\
             \x1b_Ga=p,q=2,i=3,P=1,H=-4,V=1\x1b\\\
             \x1b[Hrelative\x1b[2Hto another\x1b[3Hafter",
            halves(1, (4, 2), cell, ["/wAA", "AAD/"]),
            halves(2, (2, 1), cell, ["AP8A", "//8A"]),
            halves(3, (4, 1), cell, ["/wD/", "AP//"]),
        );
        let scene = Scene {
            name: "relative-images",
            columns: 12,
            rows: 3,
            text,
            cursor: None,
            selection: None,
            shapes: false,
            fade: None,
            blocks: None,
            highlights: None,
        };
        let origin = (MARGIN as i32, MARGIN as i32);
        let (batch, background, placed) = drawing.batch_and_images(&scene, origin);
        assert_eq!(
            placed
                .iter()
                .map(|placed| (placed.column, placed.row, placed.columns, placed.rows))
                .collect::<Vec<_>>(),
            [(2, 0, 4, 2), (5, 1, 2, 1), (0, 1, 2, 1)]
        );
        compare_images(&mut drawing, &scene, scale, (batch, background), &placed);
    }
}

#[test]
fn the_images_that_the_text_shows_draw_as_their_golden_images() {
    // A cell of an image, of its row and its column in it.
    let shown = |row: usize, column: usize| {
        let number = [
            '\u{305}', '\u{30D}', '\u{30E}', '\u{310}', '\u{312}', '\u{33D}', '\u{33E}',
        ];
        format!("\u{10EEEE}{}{}", number[row], number[column])
    };
    let row = |row: usize, columns: std::ops::Range<usize>| -> String {
        columns.map(|column| shown(row, column)).collect()
    };
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        let cell = (drawing.font.cell().width, drawing.font.cell().height);
        // An image of 4 cells by 2, red and blue: its first row after `ab`,
        // of a letter over a cell of it, and the second row's last three
        // cells, elsewhere. Then one of 2 cells by 1, green and yellow,
        // twice as large in the middle of 7 cells by 2 of a gray
        // background, a cell and a half each side of it, and text over two
        // cells of its second row.
        let text = format!(
            "{}{}\x1b_Ga=p,q=2,U=1,i=1,c=4,r=2\x1b\\\x1b_Ga=p,q=2,U=1,i=2,c=7,r=2\x1b\\\
             \x1b[Hab\x1b[38;5;1m{}\x1b[0mx\x1b[38;5;1m{}\x1b[2;8H{}\
             \x1b[3H\x1b[38;5;2;48;5;240m{}\x1b[4H{}\x1b[39mok\x1b[38;5;2m{}\x1b[0mend",
            halves(1, (4, 2), cell, ["/wAA", "AAD/"]),
            halves(2, (2, 1), cell, ["AP8A", "//8A"]),
            row(0, 0..1),
            row(0, 2..4),
            row(1, 1..4),
            row(0, 0..7),
            row(1, 0..3),
            row(1, 5..7),
        );
        let scene = Scene {
            name: "text-images",
            columns: 12,
            rows: 4,
            text,
            cursor: None,
            selection: None,
            shapes: false,
            fade: None,
            blocks: None,
            highlights: None,
        };
        let origin = (MARGIN as i32, MARGIN as i32);
        let (batch, background, placed) = drawing.batch_and_images(&scene, origin);
        assert_eq!(
            placed
                .iter()
                .map(|placed| (placed.column, placed.row, placed.columns, placed.rows))
                .collect::<Vec<_>>(),
            [
                (2, 0, 1, 1),
                (4, 0, 2, 1),
                (7, 1, 3, 1),
                (0, 2, 7, 1),
                (0, 3, 3, 1),
                (5, 3, 2, 1),
            ]
        );
        // The placeholders' own glyphs are none.
        assert_eq!(batch.glyphs.len(), "abxokend".len());
        compare_images(&mut drawing, &scene, scale, (batch, background), &placed);
    }
}

/// The pane of a scene of the commands' blocks, 16 columns by 4 rows, in
/// the built-in theme's dark variant: `seq 1 6`, which failed, then the
/// prompt's row, a selection over `6` and the prompt; scrolled as `scroll`
/// moves its view, then drawn as a frame draws a pane, within a margin as
/// its padding: through where its rows draw as the view is scrolled a share
/// of a row, `scrolled`, or in their place as before, which draw the same
/// at no share. Its rows' cells, its blocks' tint and dividers, their bars
/// in the margin, an image over the view's first two rows' last cells, and
/// the cursor's layer, a block, at its place, as much of it as shows.
fn draw_scrolled(
    drawing: &mut Drawing,
    scroll: impl FnOnce(&mut Terminal),
    scrolled: bool,
) -> (u32, u32, Vec<u8>) {
    let variant = Theme::builtin().variant(true).clone();
    let mut terminal = Terminal::new(16, 4, Options::default());
    terminal.set_default_colors(variant.colors.clone());
    let mut text = String::from("\x1b]133;A\x07$ \x1b]133;B\x07seq 1 6\r\n\x1b]133;C\x07");
    for at in 1..=6 {
        text.push_str(&format!("{at}\r\n"));
    }
    text.push_str("\x1b]133;D;1\x07\x1b]133;A\x07$ \x1b]133;B\x07");
    Parser::new().advance(&mut terminal, text.as_bytes());
    terminal.select(
        (0, 6),
        (1, 7),
        SelectionShape::Cells,
        SelectionUnit::Cell,
        "",
    );
    scroll(&mut terminal);
    let mut snapshot = Snapshot::default();
    terminal.snapshot(&mut snapshot);
    drawing.font.begin_frame();
    let cell = *drawing.font.cell();
    let (cell_width, cell_height) = (cell.width, cell.height);
    let width = 16 * cell_width + 2 * MARGIN;
    let height = 4 * cell_height + 2 * MARGIN;
    let corner = (MARGIN as i32, MARGIN as i32);
    let rows = if scrolled {
        cells::rows_at(&snapshot, &cell, corner, (0, width))
    } else {
        cells::Rows::default()
    };
    let at = rows.corner(corner);
    let selected = snapshot.selection();
    let contains =
        |column: u16, row: u16| selected.is_some_and(|shown| shown.contains(column, row));
    let selection = selected.map(|_| Selection {
        colors: variant.selection,
        contains: &contains,
    });
    let batch = cells::cells_with(
        &snapshot,
        &cell,
        at,
        selection.as_ref(),
        None,
        TextLook::default(),
        &mut drawing.font,
    );
    let look = CursorLook {
        shape: CursorShape::Block,
        thickness: cell.underline_thickness.max(1),
        length: 1.0,
    };
    let cursor = cells::cursor_cells(&batch, &snapshot, look, &cell, None);
    let picture = drawing
        .renderer
        .picture_of_pixels(&IMAGE, 2, 2)
        .unwrap()
        .expect("a picture");
    let image = Item::Picture {
        rect: lokyr_render_core::Rect {
            x: at.0 + (11 * cell_width) as i32,
            y: at.1,
            width: 4 * cell_width,
            height: 2 * cell_height,
        },
        picture,
    };
    let tokens = &variant.tokens;
    let looks = lokyr_plugin_sdk::host::BlockLooks {
        bars: true,
        dividers: true,
        failed_tint: true,
        prompt_rows: false,
        spacing: false,
        header_while_running: lokyr_plugin_sdk::host::HeaderWhileRunning::Auto,
    };
    let scale = f64::from(drawing.font.scale());
    let mut shapes = cells::block_shapes(
        &snapshot,
        at.1,
        cell_height,
        (0, width),
        scale,
        tokens,
        (looks, None),
    );
    shapes.extend(cells::gutter_marks(
        &snapshot,
        at,
        (MARGIN, cell_height),
        scale,
        tokens,
        true,
    ));
    let mut items = rows.clipped(vec![Item::Cells(batch), image]);
    items.extend(rows.clipped(vec![Item::Shapes(shapes)]));
    // The cursor's layer over the frame, of the part of it that shows, as
    // its own list draws it.
    if let Some((column, row, mut cells)) = cursor {
        let place = (
            f64::from(at.0) + f64::from(u32::from(column) * cell_width),
            f64::from(at.1) + f64::from(u32::from(row) * cell_height),
        );
        let size = (
            u32::from(cells.columns) * cell_width,
            u32::from(cells.rows) * cell_height,
        );
        (cells.x, cells.y) = (place.0 as i32, place.1 as i32);
        match rows.layer(place, size) {
            cells::Shows::All => items.push(Item::Cells(cells)),
            cells::Shows::Part(part) => items.extend([
                Item::PushClip(lokyr_render_core::Rect {
                    x: part.x + cells.x,
                    y: part.y + cells.y,
                    ..part
                }),
                Item::Cells(cells),
                Item::PopClip,
            ]),
            cells::Shows::Nothing => {}
        }
    }
    let list = DisplayList {
        background: cells::background(&snapshot),
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    (width, height, pixels)
}

#[test]
fn a_pane_scrolled_a_share_of_a_row_draws_as_its_golden_images() {
    for scale in [1, 2] {
        let Some(mut drawing) = Drawing::new(scale as f32) else {
            return;
        };
        // Half a row up from the screen: the rows of `3` to `6` half a row
        // up, the top one cut, the prompt's row below them, half of it, its
        // selection and the cursor's layer too.
        let (width, height, pixels) = draw_scrolled(
            &mut drawing,
            |terminal| terminal.scroll_viewport_by(0.5),
            true,
        );
        let most = (f64::from(width * height) * SHARE) as usize;
        compare(
            &format!("scrolled-fraction-{scale}x"),
            (width, height, &pixels),
            most,
        );
        // Of no share, as the view scrolls by whole rows, the rows draw as
        // they did before, to the pixel.
        let whole = |terminal: &mut Terminal| terminal.scroll_viewport(Scroll::Up(1));
        let (_, _, through) = draw_scrolled(&mut drawing, whole, true);
        let (_, _, before) = draw_scrolled(&mut drawing, whole, false);
        assert!(through == before, "a view of whole rows draws as before");
    }
}

#[test]
fn a_pane_without_the_keyboard_draws_faded_as_its_golden_image() {
    for scale in [1, 2] {
        check(&dimmed(), scale);
    }
}

#[test]
fn panes_headers_draw_as_their_golden_images() {
    // The header of the pane that has the keyboard, then another's.
    let root = Node::container(vec![
        lokyr_splits::title_header("src — vim", true),
        lokyr_splits::title_header("~ — cargo test", false),
    ])
    .layout(Box {
        direction: Direction::Column,
        width: Length::Points(320.0),
        gap: 8.0,
        padding: Edges::all(8.0),
        ..Box::default()
    });
    for dark in [false, true] {
        for scale in [1, 2] {
            check_tree("pane-headers", &root, (dark, scale), |_| {
                (None, None, None, None)
            });
        }
    }
}

#[test]
fn cards_headers_draw_as_their_golden_images() {
    use lokyr_splits::{CardTitle, HeaderTexts, card_header};
    let texts = HeaderTexts::default();
    let title = |icon: &str, title: &str, folder: Option<&str>| CardTitle {
        icon: icon.to_owned(),
        title: title.to_owned(),
        folder: folder.map(str::to_owned),
    };
    // Of keys of its own, as each header is a tree of its own in the app.
    fn rekeyed(mut node: Node, at: usize) -> Node {
        node.key = node
            .key
            .map(|key| lokyr_plugin_sdk::view::Key::from(format!("{at}-{}", key.0).as_str()));
        node.children = node
            .children
            .into_iter()
            .map(|child| rekeyed(child, at))
            .collect();
        node
    }
    // The card that has the keyboard, of its buttons, an agent's; another's,
    // of its program's mark; one of a title too long for its room, cut of an
    // ellipsis; one of a folder alone, a shell's.
    let root = Node::container(
        [
            card_header(
                &title("sparkle", "Review the charts", Some("~/…/lokyr")),
                true,
                &texts,
            ),
            card_header(&title("rust", "cargo test", Some("lokyr")), false, &texts),
            card_header(
                &title(
                    "python",
                    "A title much too long for the room of its card's header",
                    Some("~/src"),
                ),
                true,
                &texts,
            ),
            card_header(&title("terminal", "", Some("~")), false, &texts),
        ]
        .into_iter()
        .enumerate()
        .map(|(at, header)| rekeyed(header, at))
        .collect(),
    )
    .layout(Box {
        direction: Direction::Column,
        width: Length::Points(360.0),
        gap: 8.0,
        padding: Edges::all(8.0),
        ..Box::default()
    });
    for dark in [false, true] {
        for scale in [1, 2] {
            check_tree("card-headers", &root, (dark, scale), |_| {
                (None, None, None, None)
            });
        }
    }
}

/// Every icon of the host, sixteen a row, in the text's color.
#[test]
fn the_host_s_icons_draw_as_their_golden_images() {
    let rows = view::ICONS
        .chunks(16)
        .map(|row| {
            Node::container(row.iter().map(|&name| Node::icon(name)).collect()).layout(Box {
                gap: 8.0,
                ..Box::default()
            })
        })
        .collect();
    let root = Node::container(rows).layout(Box {
        direction: Direction::Column,
        gap: 8.0,
        padding: Edges::all(8.0),
        ..Box::default()
    });
    for dark in [false, true] {
        for scale in [1, 2] {
            check_tree("icons", &root, (dark, scale), |_| (None, None, None, None));
        }
    }
}

#[test]
fn the_find_bar_draws_as_its_golden_images() {
    use lokyr_search_plugin::{BarTexts, BarView, Options, find_bar};
    // Of no option, of no result, its field's placeholder showing; then
    // of case, regex and the filter, a count, its clear button, the
    // pointer over the up arrow.
    let quiet = find_bar(
        &BarView {
            count: "No results".to_owned(),
            ..BarView::default()
        },
        &BarTexts::default(),
    );
    let mut busy = find_bar(
        &BarView {
            options: Options {
                sensitive: true,
                regex: true,
                whole_word: false,
                filter: true,
            },
            count: "3 of 12".to_owned(),
            filled: true,
            alternate: false,
        },
        &BarTexts::default(),
    );
    // Its field's text, as the host holds it.
    let mut left = vec![&mut busy];
    while let Some(node) = left.pop() {
        if node.key.as_ref().is_some_and(|key| key.0 == "query")
            && let Kind::Field(field) = &mut node.kind
        {
            field.text = Some("needle".to_owned());
        }
        left.extend(node.children.iter_mut());
    }
    let room = |bar: Node| {
        Node::container(vec![bar]).layout(Box {
            width: Length::Points(470.0),
            padding: Edges::all(8.0),
            ..Box::default()
        })
    };
    for dark in [false, true] {
        for scale in [1, 2] {
            check_tree("find-bar", &room(quiet.clone()), (dark, scale), |_| {
                (None, None, None, None)
            });
            check_tree(
                "find-bar-options",
                &room(busy.clone()),
                (dark, scale),
                |tree| (None, tree.by_key(&"up".into()), None, None),
            );
        }
    }
}

#[test]
fn the_completions_popup_draws_as_its_golden_images() {
    use lokyr_plugin_sdk::host::{Completion, CompletionKind, PastCommand};
    let of = |kind, name: &str| Completion {
        kind,
        name: name.to_owned(),
        erase: 0,
        insert: name[1..].to_owned(),
        goes_on: kind == CompletionKind::Folder,
        description: None,
    };
    let completions = [
        of(CompletionKind::Folder, "make"),
        of(CompletionKind::Command, "makewhatis"),
        of(CompletionKind::File, "my file.txt"),
    ];
    let past = [PastCommand {
        line: "make test --all".to_owned(),
        here: true,
        time: None,
    }];
    // Its first item selected, as its key opens it, and none, as typing
    // does.
    let popup = |selected| {
        let texts = ("Completions", "History");
        let popup =
            lokyr_completions::popup_view("m", &completions, &past, selected, texts, POINTS as f32);
        Node::container(vec![popup]).layout(Box {
            padding: Edges::all(16.0),
            ..Box::default()
        })
    };
    for dark in [false, true] {
        for scale in [1, 2] {
            for (name, selected) in [("completions", Some(0)), ("completions-typed", None)] {
                check_tree(name, &popup(selected), (dark, scale), |_| {
                    (None, None, None, None)
                });
            }
        }
    }
}

#[test]
fn the_completions_of_a_shell_draw_their_descriptions_as_their_golden_images() {
    use lokyr_plugin_sdk::host::{Completion, CompletionKind, PastCommand};
    let of = |kind, name: &str, description: &str| Completion {
        kind,
        name: name.to_owned(),
        erase: 0,
        insert: name.to_owned(),
        goes_on: false,
        description: Some(description.to_owned()).filter(|text| !text.is_empty()),
    };
    use CompletionKind::{Argument, Option as Flag};
    let completions = [
        of(Argument, "checkout", "switch branches or restore files"),
        of(
            Argument,
            "cherry-pick",
            "apply the changes that some commits made",
        ),
        of(Argument, "clone", ""),
        of(
            Flag,
            "--exec-path",
            "the folder of git's own programs, or where they are kept, whatever it is that calls",
        ),
        of(Flag, "-C", "run as if git was started in a folder"),
    ];
    let past = [PastCommand {
        line: "git commit --all --message 'A message that goes over both of the columns'"
            .to_owned(),
        here: true,
        time: None,
    }];
    let texts = ("Completions", "History");
    let popup =
        lokyr_completions::popup_view("git ", &completions, &past, Some(0), texts, POINTS as f32);
    let popup = Node::container(vec![popup]).layout(Box {
        padding: Edges::all(16.0),
        ..Box::default()
    });
    for dark in [false, true] {
        for scale in [1, 2] {
            check_tree_of(
                "completions-described",
                &popup,
                (dark, scale, 680.0),
                |_| (None, None, None, None),
                &lokyr_ui_core::paint::NO_PREVIEWS,
            );
        }
    }
}

#[test]
fn a_selection_draws_as_its_golden_image() {
    for scale in [1, 2] {
        check(&selection(), scale);
    }
}

#[test]
fn a_view_tree_draws_as_its_golden_images_light_and_dark() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_view(dark, scale);
        }
    }
}

#[test]
fn a_list_s_headings_draw_as_their_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_tree_of(
                "list-headings",
                &headings_tree(),
                (dark, scale, 180.0),
                |_| (None, None, None, None),
                &lokyr_ui_core::paint::NO_PREVIEWS,
            );
        }
    }
}

/// A sidebar's list of three groups, each under its heading, as the
/// settings window's: rows of an icon and a title, the first item after
/// the first heading selected, as a menu's list selects it.
fn headings_tree() -> Node {
    use lokyr_plugin_sdk::view::TextSize;
    let row = Node::container(vec![
        Node::icon("").style(Style {
            color: Some("accent".into()),
            ..Style::default()
        }),
        Node::text("").style(Style {
            text_size: Some(TextSize::Title),
            ..Style::default()
        }),
    ])
    .layout(Box {
        gap: 8.0,
        align: Align::Center,
        height: Length::Points(28.0),
        padding: Edges {
            top: 0.0,
            right: 12.0,
            bottom: 0.0,
            left: 10.0,
        },
        ..Box::default()
    });
    let heading = |title: &str| ListItem {
        texts: vec![title.to_owned()],
        heading: true,
        ..ListItem::default()
    };
    let item = |icon: &str, title: &str| ListItem {
        texts: vec![icon.to_owned(), title.to_owned()],
        ..ListItem::default()
    };
    let items = vec![
        heading("Lokyr"),
        item("text-size", "Font"),
        item("symbol-color", "Theme"),
        item("window", "Window"),
        heading("Built-In Plugins"),
        item("browser", "Tabs"),
        heading("Third-Party Plugins"),
        item("extensions", "Snippets"),
    ];
    let count = items.len();
    let mut list = Node::list(row, count, (0, items))
        .key("sections")
        .layout(Box {
            width: Length::Fraction(1.0),
            height: Length::Points(28.0 * count as f32),
            ..Box::default()
        });
    if let Kind::List(list) = &mut list.kind {
        list.row_height = Some(28.0);
        list.menu = true;
    }
    Node::container(vec![list]).layout(Box {
        direction: Direction::Column,
        padding: Edges {
            top: 6.0,
            right: 0.0,
            bottom: 6.0,
            left: 0.0,
        },
        ..Box::default()
    })
}

#[test]
fn buttons_toggles_switches_separators_and_a_tooltip_draw_as_their_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_widgets(dark, scale);
        }
    }
}

#[test]
fn a_part_of_a_theme_draws_in_it_beside_the_window_s_as_its_golden_images() {
    use lokyr_ui_core::paint::{Previews, Themed};
    for dark in [false, true] {
        // The part of the other appearance's theme.
        let other = Theme::builtin().variant(!dark).clone();
        let previews = Previews {
            parts: BTreeMap::from([(
                "Other".to_owned(),
                Themed {
                    specimen: lokyr_ui_core::specimen::Specimen {
                        colors: other.colors.clone(),
                        selection: other.selection,
                        matches: other.match_colors(),
                        labels: other.label_colors(),
                        text: TextLook::default(),
                        cursor: CursorLook {
                            shape: CursorShape::Block,
                            thickness: 2,
                            length: 1.0,
                        },
                    },
                    tokens: other.tokens,
                    dark: !dark,
                },
            )]),
            ..Previews::new()
        };
        for scale in [1, 2] {
            check_tree_of(
                "themed",
                &themed_tree(),
                (dark, scale, VIEW_WIDTH),
                |tree| (None, Some(find(tree, "part-hovered")), None, None),
                &previews,
            );
        }
    }
}

#[test]
fn the_theme_editor_s_previews_draw_in_the_theme_shown_as_their_golden_images() {
    use lokyr_ui_core::paint::{Previews, Themed};
    // The texts of the plugin's English catalog.
    let catalog = include_str!("../../../plugins/settings/locales/en/settings.ftl");
    let words = |name: &str| {
        catalog
            .lines()
            .find_map(|line| line.strip_prefix(&format!("{name} = ")))
            .unwrap_or(name)
            .to_owned()
    };
    for dark in [false, true] {
        // The settings window of Lokyr's own theme of the appearance, the
        // previews of the other's, as a theme edited that is not the
        // window's.
        let other = Theme::builtin().variant(!dark).clone();
        let background = other.colors.background;
        let mut tokens = other.tokens.clone();
        tokens.set(
            "terminal.bg",
            lokyr_render_core::Color::from_rgb8(background.r, background.g, background.b),
        );
        let previews = Previews {
            parts: BTreeMap::from([(
                "Edited".to_owned(),
                Themed {
                    specimen: lokyr_ui_core::specimen::Specimen {
                        colors: other.colors.clone(),
                        selection: other.selection,
                        matches: other.match_colors(),
                        labels: other.label_colors(),
                        text: TextLook::default(),
                        cursor: CursorLook {
                            shape: CursorShape::Block,
                            thickness: 2,
                            length: 1.0,
                        },
                    },
                    tokens,
                    dark: !dark,
                },
            )]),
            ..Previews::new()
        };
        let (window, panel) = lokyr_settings::theme_previews("Edited", &words);
        let root = Node::container(vec![window, panel]).layout(Box {
            direction: Direction::Column,
            gap: 12.0,
            padding: Edges::all(10.0),
            ..Box::default()
        });
        // In a room as wide as the Editor's for them, of the settings
        // window's first size.
        for scale in [1, 2] {
            check_tree_of(
                "editor-previews",
                &root,
                (dark, scale, 560.0),
                |tree| {
                    (
                        None,
                        Some(find(tree, "editor-sample:buttons:cancel")),
                        None,
                        None,
                    )
                },
                &previews,
            );
        }
    }
}

#[test]
fn the_themes_page_s_cards_flow_narrow_and_wide_as_their_golden_images() {
    use lokyr_plugin_sdk::theme::ThemeColor;
    use lokyr_ui_core::paint::{PreviewColors, Previews};
    // Five themes of their own backgrounds, the third the one in force, the
    // last one lacking the theme that it extends; two to a row in a narrow
    // page, four in a wide one, the last row of one card as wide as the
    // others.
    let themes = [
        ("Lokyr Light", false, None),
        ("Lokyr Dark", true, None),
        ("Paper", false, Some((0xf4, 0xec, 0xd8))),
        ("Ink", true, Some((0x10, 0x18, 0x30))),
        ("Moss", true, Some((0x1c, 0x2a, 0x1e))),
    ];
    let previews = Previews {
        themes: themes
            .iter()
            .map(|&(name, dark, background)| {
                let mut spec = if dark {
                    lokyr_ui_core::theme::dark_spec()
                } else {
                    lokyr_ui_core::theme::light_spec()
                };
                if let Some((red, green, blue)) = background {
                    spec.terminal.background = ThemeColor::rgb(red, green, blue);
                }
                (name.to_owned(), Some(PreviewColors::of(&spec.terminal)))
            })
            .collect(),
        ..Previews::new()
    };
    let names: Vec<(&str, Option<String>)> = themes
        .iter()
        .map(|&(name, ..)| {
            let lacks = "Extends “Harbor at Night”, which Lokyr doesn't have";
            (name, (name == "Moss").then(|| lacks.to_owned()))
        })
        .collect();
    let root = Node::container(vec![lokyr_settings::theme_cards(
        "dark",
        &names,
        Some("Paper"),
    )])
    .layout(Box {
        direction: Direction::Column,
        padding: Edges::all(10.0),
        ..Box::default()
    });
    for dark in [false, true] {
        for scale in [1, 2] {
            for (name, across) in [("theme-cards-narrow", 500.0), ("theme-cards-wide", 980.0)] {
                check_tree_of(
                    name,
                    &root,
                    (dark, scale, across),
                    |tree| (None, Some(find(tree, "theme:dark:Ink")), None, None),
                    &previews,
                );
            }
        }
    }
}

#[test]
fn a_plugin_s_notice_draws_its_name_first_and_whole_as_its_golden_images() {
    use lokyr_app_core::{NoticeLook, notice_card, notice_heading_lines};
    // A title as long as a plugin gives one, which ends cut under its
    // plugin's name; and a name longer than a line, in two, its title and
    // its text under them.
    let long = "Lokyr: an update is ready, and it restarts every terminal that is open now";
    let name = "an-organization-of-a-long-name/a-plugin-of-a-name-that-goes-on";
    let lines = [
        "Three lines matched in the last command's".to_owned(),
        "output, and the build went on.".to_owned(),
    ];
    for dark in [false, true] {
        for scale in [1, 2] {
            let Some(mut drawing) = Drawing::new(scale as f32) else {
                return;
            };
            let mut card = |plugin: &str, title: &str, look| {
                let heading = notice_heading_lines(&mut drawing.font, plugin);
                notice_card(
                    &NoticeLook {
                        heading: &heading,
                        title: Some(title),
                        lines: &lines,
                        text: &lines.join(" "),
                        more: None,
                        look,
                        named: plugin,
                        buttons: ("Copy the details", "Close"),
                        actions: &[],
                    },
                    false,
                )
            };
            let room = |card: Node| {
                Node::container(vec![card]).layout(Box {
                    padding: Edges::all(8.0),
                    ..Box::default()
                })
            };
            let titled = room(card("acme/triggers", long, ("warning", "progress.paused")));
            let named = room(card(name, "Build", ("info", "accent")));
            check_tree("notice-title", &titled, (dark, scale), |_| {
                (None, None, None, None)
            });
            check_tree("notice-name", &named, (dark, scale), |_| {
                (None, None, None, None)
            });
        }
    }
}

#[test]
fn lokyr_s_own_notice_draws_its_action_s_button_under_its_text_as_its_golden_images() {
    use lokyr_app_core::{NoticeLook, notice_card, notice_heading_lines};
    let lines = [
        "Sent 2 files to box. Receive Here moves what waits in its".to_owned(),
        "Taildrop inbox into the pane's folder.".to_owned(),
    ];
    for dark in [false, true] {
        for scale in [1, 2] {
            let Some(mut drawing) = Drawing::new(scale as f32) else {
                return;
            };
            let heading = notice_heading_lines(&mut drawing.font, "Taildrop");
            let card = notice_card(
                &NoticeLook {
                    heading: &heading,
                    title: None,
                    lines: &lines,
                    text: &lines.join(" "),
                    more: None,
                    look: ("check", "text.success"),
                    named: "Taildrop",
                    buttons: ("Copy the details", "Close"),
                    actions: &[("taildrop-receive:taildrop-1", "Receive Here")],
                },
                false,
            );
            let room = Node::container(vec![card]).layout(Box {
                padding: Edges::all(8.0),
                ..Box::default()
            });
            check_tree("notice-action", &room, (dark, scale), |_| {
                (None, None, None, None)
            });
        }
    }
}

#[test]
fn lokyr_s_own_notice_draws_its_actions_buttons_in_a_row_as_its_golden_images() {
    use lokyr_app_core::{NoticeLook, notice_card, notice_heading_lines};
    let lines = [
        "This host lacks Lokyr's terminfo entry, so this".to_owned(),
        "session's TERM is xterm-256color.".to_owned(),
    ];
    for dark in [false, true] {
        for scale in [1, 2] {
            let Some(mut drawing) = Drawing::new(scale as f32) else {
                return;
            };
            let heading = notice_heading_lines(&mut drawing.font, "build");
            let card = notice_card(
                &NoticeLook {
                    heading: &heading,
                    title: None,
                    lines: &lines,
                    text: &lines.join(" "),
                    more: None,
                    look: ("info", "accent"),
                    named: "build",
                    buttons: ("Copy the details", "Close"),
                    actions: &[
                        ("ssh-install:1:build", "Install on Host"),
                        ("ssh-ignore:build", "Ignore This Host"),
                    ],
                },
                false,
            );
            let room = Node::container(vec![card]).layout(Box {
                padding: Edges::all(8.0),
                ..Box::default()
            });
            check_tree("notice-actions", &room, (dark, scale), |_| {
                (None, None, None, None)
            });
        }
    }
}

#[test]
fn a_long_notice_ends_its_second_line_of_show_more_and_shows_whole_as_its_golden_images() {
    use lokyr_app_core::{NoticeLook, notice_card, notice_heading_lines, notice_text_lines};
    let text = "unknown key `fonts` at line 12, column 1 of config.toml, which the config \
                does not know, as no section of it holds such a key at all: the keys of \
                the font are in the section [font], as family, size and weight, and the \
                file's other keys apply as they are";
    for dark in [false, true] {
        for scale in [1, 2] {
            let Some(mut drawing) = Drawing::new(scale as f32) else {
                return;
            };
            let heading = notice_heading_lines(&mut drawing.font, "The config file does not apply");
            for (name, more) in [("notice-more", Some("Show More")), ("notice-whole", None)] {
                let (lines, cut) = notice_text_lines(&mut drawing.font, text, more);
                assert_eq!(cut.is_some(), more.is_some(), "{lines:?}");
                assert!(lines.iter().all(|line| !line.ends_with('…')), "{lines:?}");
                let card = notice_card(
                    &NoticeLook {
                        heading: &heading,
                        title: None,
                        lines: &lines,
                        text,
                        more: more.zip(cut),
                        look: ("warning", "progress.paused"),
                        named: "The config file does not apply",
                        buttons: ("Copy the details", "Close"),
                        actions: &[],
                    },
                    false,
                );
                let room = Node::container(vec![card]).layout(Box {
                    padding: Edges::all(8.0),
                    ..Box::default()
                });
                check_tree(name, &room, (dark, scale), |_| (None, None, None, None));
            }
        }
    }
}

#[test]
fn a_notice_of_a_long_path_shows_more_and_the_path_whole_as_its_golden_images() {
    use lokyr_app_core::{NoticeLook, notice_card, notice_heading_lines, notice_text_lines};
    let path = "/Users/someone/Library/Application Support/Lokyr/themes/\
                a-theme-of-a-rather-long-name-for-its-folder/variants/dark.toml";
    let path = path.replace(' ', "-");
    let text = format!("This theme cannot be read: {path}");
    for dark in [false, true] {
        for scale in [1, 2] {
            let Some(mut drawing) = Drawing::new(scale as f32) else {
                return;
            };
            let heading = notice_heading_lines(&mut drawing.font, "The theme does not apply");
            for (name, more) in [
                ("notice-path-more", Some("Show More")),
                ("notice-path-whole", None),
            ] {
                let (lines, cut) = notice_text_lines(&mut drawing.font, &text, more);
                assert_eq!(cut.is_some(), more.is_some(), "{lines:?}");
                assert!(lines.iter().all(|line| !line.ends_with('…')), "{lines:?}");
                if more.is_none() {
                    // The path whole, across lines of its own.
                    assert!(lines.len() > 2, "{lines:?}");
                    assert_eq!(lines[1..].concat(), path, "{lines:?}");
                }
                let card = notice_card(
                    &NoticeLook {
                        heading: &heading,
                        title: None,
                        lines: &lines,
                        text: &text,
                        more: more.zip(cut),
                        look: ("warning", "progress.paused"),
                        named: "The theme does not apply",
                        buttons: ("Copy the details", "Close"),
                        actions: &[],
                    },
                    false,
                );
                let room = Node::container(vec![card]).layout(Box {
                    padding: Edges::all(8.0),
                    ..Box::default()
                });
                check_tree(name, &room, (dark, scale), |_| (None, None, None, None));
            }
        }
    }
}

#[test]
fn a_notice_s_heading_breaks_by_the_width_of_its_own_face_and_leaves_the_font_as_it_was() {
    use lokyr_plugin_sdk::view::FontWeight;
    use lokyr_ui_core::tree::Typeset;
    let Some(mut drawing) = Drawing::new(2.0) else {
        return;
    };
    let font = &mut drawing.font;
    let width = |font: &mut Font<CoreText>, text: &str| {
        font.interface_carets(text)
            .last()
            .map_or(0.0, |&(_, end)| end)
    };
    // The card's room for its heading, in points.
    let room = 264.0;
    // The longest name of narrow letters that the regular face holds in
    // a line: the heading's own face, a heavier one, holds it not.
    let mut name = "owner/".to_owned();
    while width(font, &format!("{name}l")) <= room {
        name.push('l');
    }
    let regular = width(font, &name);
    let lines = lokyr_app_core::notice_heading_lines(font, &name);
    assert_eq!(lines.len(), 2, "{lines:?}");
    assert_eq!(lines.concat(), name);
    // The font measures as before it, of the regular face.
    assert_eq!(width(font, &name), regular);
    // Each line within the room, of the heading's face.
    font.set_typeset(Typeset {
        weight: FontWeight::Semibold,
        ..Typeset::default()
    });
    for line in &lines {
        assert!(width(font, line) <= room, "{line}");
    }
    assert!(width(font, &name) > room);
}

#[test]
fn progresses_draw_as_their_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_tree("progress", &progress_tree(), (dark, scale), |_| {
                (None, None, None, None)
            });
        }
    }
}

/// The tabs of a tab bar's images: a tab of its program's color, the
/// active one, and one of a title too long for its room.
fn bar_tabs() -> Vec<TabInfo> {
    let tab = |id: u64, title: &str, active: bool| TabInfo {
        id: TabId(id),
        window: WindowId(1),
        kind: lokyr_plugin_sdk::host::TabKind::Terminal,
        title: title.to_owned(),
        color: None,
        active,
        panes: vec![PaneId(id)],
        focused: PaneId(id),
        zoomed: None,
        activity: false,
        bell: false,
        progress: None,
        printing: false,
        running: false,
        alternate: false,
        secure: false,
        agent: None,
        agent_message: None,
        status: None,
        pinned: false,
        group: None,
        broadcast: false,
        read_only: Vec::new(),
        tmux: false,
    };
    let mut colored = tab(1, "lokyr — vim", false);
    colored.color = Some(Color::Rgb(0x3a, 0x7b, 0xe6));
    vec![
        colored,
        tab(2, "-zsh", true),
        tab(
            3,
            "~/Documents/git/sephiroth74/rust/lokyr — cargo test",
            false,
        ),
    ]
}

/// The room of a titlebar of tabs over a sidebar's top, its height and
/// the width of the window's buttons, in points.
const SIDEBAR_ROOM: (f32, f32) = (40.0, 84.0);

/// The tabs of a bar's image: the three of [`bar_tabs`], of the keys of
/// the default bindings; one alone, which the config shows a bar for;
/// twelve, more than the keys' nine; the three, of keys of the user's
/// bindings, one of none; four of their marks; one alone, whose bar
/// hides, of its title in the titlebar; or five in groups, two of them
/// named and colored, or one of them folded and one of no name nor color.
#[derive(Clone, Copy)]
enum BarTabs {
    Grouped,
    GroupedFolded,
    Three,
    One,
    Many,
    Bound,
    Marked,
    Title,
    TitleProgress,
    Broadcast,
    TitleBroadcast,
}

/// A bar's tabs, the keys of each, and the config's keys past the look's.
type ShownTabs = (Vec<TabInfo>, Vec<Option<String>>, Vec<(&'static str, Data)>);

impl BarTabs {
    /// The tabs, the keys of each, and the config's keys past the look's.
    fn shown(self) -> ShownTabs {
        let keys = |keys: &[&str]| keys.iter().map(|keys| Some((*keys).to_owned())).collect();
        match self {
            Self::Three => (bar_tabs(), keys(&["⌘1", "⌘2", "⌘3"]), Vec::new()),
            // The active tab's panes take the window's broadcast of the
            // typed input.
            Self::Broadcast => {
                let mut tabs = bar_tabs();
                tabs[1].broadcast = true;
                (tabs, keys(&["⌘1", "⌘2", "⌘3"]), Vec::new())
            }
            // A single tab's title, its panes taking the broadcast.
            Self::TitleBroadcast => {
                let mut tab = bar_tabs().swap_remove(1);
                tab.id = TabId(1);
                tab.broadcast = true;
                (vec![tab], keys(&["⌘1"]), Vec::new())
            }
            // A single tab whose bar hides, of its title in the titlebar,
            // of the protected input and a program that runs and prints.
            Self::Title => {
                let mut tab = bar_tabs().swap_remove(1);
                tab.id = TabId(1);
                tab.secure = true;
                tab.running = true;
                tab.printing = true;
                (vec![tab], keys(&["⌘1"]), Vec::new())
            }
            // A single tab's title of its program's progress, 40 percent,
            // in a ring.
            Self::TitleProgress => {
                use lokyr_plugin_sdk::host::TabProgress;
                use lokyr_plugin_sdk::view::ProgressState;
                let mut tab = bar_tabs().swap_remove(1);
                tab.id = TabId(1);
                tab.running = true;
                tab.printing = true;
                tab.progress = Some(TabProgress {
                    state: ProgressState::Normal,
                    value: Some(0.4),
                });
                (vec![tab], keys(&["⌘1"]), Vec::new())
            }
            Self::One => {
                let mut tab = bar_tabs().swap_remove(1);
                tab.id = TabId(1);
                (
                    vec![tab],
                    keys(&["⌘1"]),
                    vec![("hide-when-single", Data::Boolean(false))],
                )
            }
            Self::Many => {
                let titles = [
                    "-zsh",
                    "vim",
                    "htop",
                    "lokyr — cargo test",
                    "ssh pi",
                    "-zsh",
                    "man ls",
                    "git log",
                    "~/Downloads",
                    "python3",
                    "-zsh",
                    "tail -f lokyr.log",
                ];
                let tabs = titles
                    .iter()
                    .enumerate()
                    .map(|(at, title)| {
                        let id = at as u64 + 1;
                        TabInfo {
                            id: TabId(id),
                            window: WindowId(1),
                            kind: lokyr_plugin_sdk::host::TabKind::Terminal,
                            title: (*title).to_owned(),
                            color: (id == 2).then_some(Color::Rgb(0xd9, 0x4a, 0x38)),
                            active: id == 5,
                            panes: vec![PaneId(id)],
                            focused: PaneId(id),
                            zoomed: None,
                            activity: false,
                            bell: false,
                            progress: None,
                            printing: false,
                            running: false,
                            alternate: false,
                            secure: false,
                            agent: None,
                            agent_message: None,
                            status: None,
                            pinned: false,
                            group: None,
                            broadcast: false,
                            read_only: Vec::new(),
                            tmux: false,
                        }
                    })
                    .collect();
                let keys = (1..=titles.len())
                    .map(|at| (at <= 9).then(|| format!("⌘{at}")))
                    .collect();
                (tabs, keys, Vec::new())
            }
            Self::Bound => {
                let keys = vec![Some("⌃1".to_owned()), Some("⌥⌘2".to_owned()), None];
                (bar_tabs(), keys, Vec::new())
            }
            Self::Marked => {
                use lokyr_plugin_sdk::host::{AgentState, TabProgress};
                use lokyr_plugin_sdk::view::ProgressState;
                let mut tabs = bar_tabs();
                // The first: output and a bell while it did not show, and
                // its program's progress, 40 percent.
                tabs[0].activity = true;
                tabs[0].bell = true;
                tabs[0].progress = Some(TabProgress {
                    state: ProgressState::Normal,
                    value: Some(0.4),
                });
                // The active one: the protected input, of a program that
                // runs and prints.
                tabs[1].secure = true;
                tabs[1].running = true;
                tabs[1].printing = true;
                // The third: an agent that waits, whose task failed.
                tabs[2].agent = Some(AgentState::Waiting);
                tabs[2].progress = Some(TabProgress {
                    state: ProgressState::Error,
                    value: Some(0.7),
                });
                // A fourth: an agent at work, of no known end.
                let mut working = bar_tabs().swap_remove(1);
                working.id = TabId(4);
                working.title = "claude".to_owned();
                working.active = false;
                working.agent = Some(AgentState::Working);
                working.progress = Some(TabProgress {
                    state: ProgressState::Paused,
                    value: Some(0.55),
                });
                tabs.push(working);
                let keys = vec![
                    Some("⌘1".to_owned()),
                    Some("⌘2".to_owned()),
                    Some("⌘3".to_owned()),
                    Some("⌘4".to_owned()),
                ];
                (tabs, keys, Vec::new())
            }
            Self::Grouped | Self::GroupedFolded => {
                let titles = ["-zsh", "vim", "lokyr — cargo test", "htop", "ssh pi"];
                let groups = self.groups();
                let mut tabs = bar_tabs();
                let model = tabs.swap_remove(1);
                let tabs = titles
                    .iter()
                    .enumerate()
                    .map(|(at, title)| {
                        let id = at as u64 + 1;
                        TabInfo {
                            id: TabId(id),
                            title: (*title).to_owned(),
                            active: id == 2,
                            panes: vec![PaneId(id)],
                            focused: PaneId(id),
                            group: groups
                                .iter()
                                .find(|group| group.tabs.contains(&TabId(id)))
                                .map(|group| group.id),
                            ..model.clone()
                        }
                    })
                    .collect();
                let keys = (1..=titles.len())
                    .map(|at| Some(format!("⌘{at}")))
                    .collect();
                (tabs, keys, Vec::new())
            }
        }
    }

    /// The groups of the tabs: of five, the second and the third in a blue
    /// group, `work`, and the fourth in an orange one, `ops`, folded of
    /// [`BarTabs::GroupedFolded`], whose fifth is in a group of no name nor
    /// color; none of the others.
    fn groups(self) -> Vec<GroupInfo> {
        let group = |id: u64, name: &str, color, tabs: &[u64], folded| GroupInfo {
            id: GroupId(id),
            window: WindowId(1),
            name: name.to_owned(),
            color,
            folded,
            tabs: tabs.iter().map(|&id| TabId(id)).collect(),
        };
        let work = group(
            10,
            "work",
            Some(Color::Rgb(0x00, 0x7a, 0xff)),
            &[2, 3],
            false,
        );
        let orange = Some(Color::Rgb(0xff, 0x95, 0x00));
        match self {
            Self::Grouped => vec![work, group(11, "ops", orange, &[4], false)],
            Self::GroupedFolded => vec![
                work,
                group(11, "ops", orange, &[4], true),
                group(12, "", None, &[5], false),
            ],
            _ => Vec::new(),
        }
    }

    /// The tabs that the bar shows of `tabs`: those of no folded group.
    fn shown_tabs(self, tabs: &[TabInfo]) -> Vec<TabId> {
        let groups = self.groups();
        tabs.iter()
            .filter(|tab| {
                !tab.group
                    .is_some_and(|id| groups.iter().any(|group| group.id == id && group.folded))
            })
            .map(|tab| tab.id)
            .collect()
    }
}

/// A tab bar's image: its name, its config's `style` and `position`, the
/// room that a window gives it, its width and its height, in points, its
/// height its own without one, and its tabs.
type Bar = (
    &'static str,
    &'static str,
    &'static str,
    (f32, Option<f32>),
    BarTabs,
);

/// The images of the tab bar: each of its looks at each of its places, as
/// `[plugins.tabs]` asks for them, of their width and, in the titlebar and
/// down a column, of their height, in points, the pointer over the third
/// tab; a single tab, many, and the keys of the user's bindings.
const BARS: [Bar; 34] = [
    (
        "unified-groups",
        "unified",
        "top",
        (860.0, Some(40.0)),
        BarTabs::Grouped,
    ),
    (
        "standard-bottom-groups-folded",
        "standard",
        "bottom",
        (860.0, None),
        BarTabs::GroupedFolded,
    ),
    (
        "seamless-top-groups",
        "seamless",
        "top",
        (860.0, Some(40.0)),
        BarTabs::Grouped,
    ),
    (
        "seamless-bottom-groups-folded",
        "seamless",
        "bottom",
        (860.0, None),
        BarTabs::GroupedFolded,
    ),
    (
        "standard-left-groups",
        "standard",
        "left",
        (200.0, Some(240.0)),
        BarTabs::Grouped,
    ),
    (
        "unified-left-groups-folded",
        "unified",
        "left",
        (200.0, Some(240.0)),
        BarTabs::GroupedFolded,
    ),
    (
        "seamless-right-groups",
        "seamless",
        "right",
        (200.0, Some(240.0)),
        BarTabs::Grouped,
    ),
    (
        "standard-top",
        "standard",
        "top",
        (640.0, None),
        BarTabs::Three,
    ),
    (
        "standard-bottom",
        "standard",
        "bottom",
        (640.0, None),
        BarTabs::Three,
    ),
    (
        "unified",
        "unified",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Three,
    ),
    (
        "seamless-top",
        "seamless",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Three,
    ),
    (
        "seamless-bottom",
        "seamless",
        "bottom",
        (640.0, None),
        BarTabs::Three,
    ),
    (
        "standard-left",
        "standard",
        "left",
        (200.0, Some(180.0)),
        BarTabs::Three,
    ),
    (
        "unified-left",
        "unified",
        "left",
        (200.0, Some(180.0)),
        BarTabs::Three,
    ),
    (
        "seamless-left",
        "seamless",
        "left",
        (200.0, Some(180.0)),
        BarTabs::Three,
    ),
    (
        "unified-single",
        "unified",
        "top",
        (640.0, Some(40.0)),
        BarTabs::One,
    ),
    (
        "seamless-left-single",
        "seamless",
        "left",
        (200.0, Some(120.0)),
        BarTabs::One,
    ),
    (
        "unified-many",
        "unified",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Many,
    ),
    (
        "seamless-many",
        "seamless",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Many,
    ),
    (
        "standard-many",
        "standard",
        "top",
        (640.0, None),
        BarTabs::Many,
    ),
    (
        "unified-left-many",
        "unified",
        "left",
        (200.0, Some(420.0)),
        BarTabs::Many,
    ),
    (
        "unified-bound",
        "unified",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Bound,
    ),
    (
        "unified-bottom",
        "unified",
        "bottom",
        (640.0, None),
        BarTabs::Three,
    ),
    (
        "unified-right",
        "unified",
        "right",
        (200.0, Some(180.0)),
        BarTabs::Three,
    ),
    (
        "seamless-right",
        "seamless",
        "right",
        (200.0, Some(180.0)),
        BarTabs::Three,
    ),
    // At the top with no titlebar, as in full screen, of its own height.
    (
        "seamless-full-screen",
        "seamless",
        "top",
        (640.0, None),
        BarTabs::Three,
    ),
    // The tabs' marks: what came while they did not show, what runs, the
    // protected input, agents' states and programs' progress.
    (
        "unified-marks",
        "unified",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Marked,
    ),
    (
        "seamless-marks",
        "seamless",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Marked,
    ),
    (
        "unified-left-marks",
        "unified",
        "left",
        (200.0, Some(200.0)),
        BarTabs::Marked,
    ),
    // The tabs' mark of the panes that take the window's broadcast of the
    // typed input, and a single tab's title of it.
    (
        "unified-broadcast",
        "unified",
        "top",
        (640.0, Some(40.0)),
        BarTabs::Broadcast,
    ),
    (
        "unified-title-broadcast",
        "unified",
        "top",
        (640.0, Some(28.0)),
        BarTabs::TitleBroadcast,
    ),
    // A single tab's title, across a titlebar of the system's height; of
    // its program's progress.
    (
        "unified-title",
        "unified",
        "top",
        (640.0, Some(28.0)),
        BarTabs::Title,
    ),
    (
        "unified-title-progress",
        "unified",
        "top",
        (640.0, Some(28.0)),
        BarTabs::TitleProgress,
    ),
    // More rows than the column holds, which scroll.
    (
        "standard-left-scrolled",
        "standard",
        "left",
        (200.0, Some(200.0)),
        BarTabs::Many,
    ),
];

/// Draws the tab bar of `style` at `position`, laid out as a window lays
/// it out in a room of `size` points, its height its own without one, at
/// `scale`, in the dark variant or the light one, the pointer over the
/// third tab, which shows its close button, and compares the image with
/// its golden one, `tabs-{name}-{appearance}-{scale}x`.
fn check_tab_bar((name, style, position, (width, height), shown): Bar, (dark, scale): (bool, u32)) {
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let variant = Theme::builtin().variant(dark).clone();
    let (tabs, keys, more) = shown.shown();
    let mut config = BTreeMap::from([
        ("style".to_owned(), Data::Text(style.to_owned())),
        ("position".to_owned(), Data::Text(position.to_owned())),
    ]);
    config.extend(more.into_iter().map(|(key, value)| (key.to_owned(), value)));
    let config = Data::Map(config);
    let groups = shown.groups();
    let (root, place) = lokyr_tabs::tab_bar(&tabs, &groups, &keys, Some("⌥⌘1"), &config);
    let mut tree = Tree::new();
    let changes = tree.update(&root.unwrap()).unwrap();
    let pixels = scale as f32;
    let mut layout = Layout::new(pixels);
    layout.update(&tree, &changes);
    // A sidebar under a titlebar of tabs, and the window's buttons at its
    // left, as macOS's are; a title between their room on either side.
    if matches!(
        place,
        lokyr_plugin_sdk::host::BarPlace::Sidebar { .. } | lokyr_plugin_sdk::host::BarPlace::Title
    ) {
        let room = Room {
            titlebar: SIDEBAR_ROOM.0 * pixels,
            buttons: SIDEBAR_ROOM.1 * pixels,
        };
        layout.set_room(&tree, room);
    }
    layout.compute(
        &tree,
        Some(width * pixels),
        height.map(|height| height * pixels),
        &mut drawing.font,
    );
    let frame = layout.frame(&tree, tree.root().unwrap()).unwrap();
    // Down a column, each row of its height, however many, but those of a
    // folded group, which shows none.
    let visible = shown.shown_tabs(&tabs);
    if matches!(position, "left" | "right") {
        for tab in &visible {
            let key = view::Key::from(format!("tab-{}", tab.0).as_str());
            let row = tree.by_key(&key).and_then(|id| layout.frame(&tree, id));
            assert_eq!(row.map(|row| row.height), Some(28.0 * pixels), "{name}");
        }
    }
    // In the titlebar, the tabs and the button of a new tab take its
    // presses, the window's keys and the room around them the window's.
    if place == lokyr_plugin_sdk::host::BarPlace::Titlebar && height.is_some() {
        let areas = lokyr_ui_core::chrome::titlebar_areas(&tree, &layout);
        // Of many tabs, those that the bar's scroll shows alone; each
        // group's pill too.
        if matches!(shown, BarTabs::Many) {
            assert!(areas.len() < tabs.len() + 1, "{name}: {areas:?}");
        } else {
            let pills = groups.len();
            assert_eq!(areas.len(), visible.len() + pills + 1, "{name}: {areas:?}");
        }
        assert!(areas.iter().all(|area| area.x > 0.0), "{name}: {areas:?}");
    }
    let (width, height) = (frame.width as u32, frame.height as u32);
    // The pointer over the third tab, its hover shown whole.
    let now = Instant::now();
    let mut animations = Animations::new();
    animations.laid_out(&tree, &layout, now, true);
    let hovered = view::Key::from("tab-3");
    animations.hovered([&hovered], now);
    drawing.font.begin_frame();
    let items = paint(
        &tree,
        &layout,
        &mut drawing.font,
        &variant.tokens,
        (0.0, 0.0),
        Shown {
            dark,
            focused: None,
            fields: &Fields::new(),
            hovered: tree.by_key(&hovered),
            pressed: None,
            slid: None,
            lists: &Lists::new(),
            motion: Some((&animations, now)),
            fills: Fills::All,
            pictures: &lokyr_ui_core::paint::NO_PICTURES,
            previews: &lokyr_ui_core::paint::NO_PREVIEWS,
        },
    );
    let list = DisplayList {
        background: lokyr_render_core::Color::from_rgb8(
            variant.colors.background.r,
            variant.colors.background.g,
            variant.colors.background.b,
        ),
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let appearance = if dark { "dark" } else { "light" };
    // Twelve tabs cut each title near a cluster's end, which a release of
    // macOS's fonts measures a little apart: a cut a cluster sooner or
    // later moves a glyph, of a share of their own.
    let share = if matches!(shown, BarTabs::Many) {
        4.0 * SHARE
    } else {
        SHARE
    };
    let most = (f64::from(width * height) * share) as usize;
    compare(
        &format!("tabs-{name}-{appearance}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

#[test]
fn a_title_of_either_direction_is_shortened_within_its_room() {
    let Some(mut drawing) = Drawing::new(2.0) else {
        return;
    };
    let font = &mut drawing.font;
    let room = 80.0;
    for text in [
        "~/Documents/git/sephiroth74/rust/lokyr — cargo test",
        "שלום עולם, זוהי כותרת ארוכה מאוד של לשונית",
        "ab שלום עולם cd ef gh ij kl mn",
        "🇮🇹 👨‍👩‍👧 a family 🧑🏽‍💻 at work, of flags",
    ] {
        let shortened = font.interface_shortened(text, room);
        // Of an ellipsis, after a prefix of the text that ends at a
        // cluster's end, within the room.
        let prefix = shortened.strip_suffix('…').expect("an ellipsis");
        assert!(
            text.starts_with(prefix) && prefix.len() < text.len(),
            "{text}: {shortened}"
        );
        let width = Measure::text(font, &shortened).0;
        assert!(width <= room + 0.5, "{text}: {shortened}, {width}");
        assert!(!prefix.is_empty(), "{text}: {shortened}");
        // The next frame's is the same, of no shaping again.
        assert!(std::rc::Rc::ptr_eq(
            &shortened,
            &font.interface_shortened(text, room)
        ));
    }
}

#[test]
fn the_tab_bar_draws_as_its_golden_images_of_each_look_and_place() {
    for bar in BARS {
        for dark in [false, true] {
            for scale in [1, 2] {
                check_tab_bar(bar, (dark, scale));
            }
        }
    }
}

#[test]
fn a_pixel_differs_past_the_tolerance_alone() {
    let expected = [10, 20, 30, 255, 0, 0, 0, 255];
    let close = [10 + CHANNEL, 20, 30 - CHANNEL, 255, 0, 0, 0, 255];
    assert_eq!(differences(&expected, &close).0, 0);
    let far = [10, 20, 31 + CHANNEL, 255, 0, 0, 0, 255];
    let (count, map) = differences(&expected, &far);
    assert_eq!(count, 1);
    assert_eq!(map, [255, 0, 0, 255, 0, 0, 0, 255]);
}

/// The drawing of the images' tests: Metal's GPU, and CoreText's fonts as
/// the other golden images have them, smoothed, Han's characters of
/// Simplified Chinese's faces.
#[derive(Debug)]
struct Images {
    gpu: Gpu,
}

impl lokyr_app_core::Backend for Images {
    type Fonts = CoreText;
    type Surface = lokyr_render_metal::Surface;
    type Renderer = MetalRenderer;

    fn new() -> Result<Self, String> {
        Gpu::new()
            .map(|gpu| Self { gpu })
            .map_err(|error| error.to_string())
    }

    fn fonts() -> CoreText {
        CoreText::with_font_smoothing(true).with_language("zh-Hans")
    }

    fn renderer(&self, coverage: u32, color: u32) -> Result<MetalRenderer, String> {
        MetalRenderer::new(&self.gpu, coverage, color).map_err(|error| error.to_string())
    }

    fn surface(
        &self,
        handle: lokyr_platform_core::WindowHandle<'_>,
    ) -> Result<lokyr_render_metal::Surface, String> {
        lokyr_render_metal::Surface::new(&self.gpu, handle).map_err(|error| error.to_string())
    }
}

/// The rows of an image's tests: a prompt, a command's colored output of
/// several styles, wide characters and a combining mark, and a status bar
/// whose background runs past its text.
fn image_rows() -> Vec<lokyr_plugin_sdk::image::CellRow> {
    use lokyr_plugin_sdk::host::{StyleRun, TextStyle, Underline};
    use lokyr_plugin_sdk::image::CellRow;
    let style = |first: u16, last: u16, style: TextStyle| StyleRun { first, last, style };
    let green = TextStyle {
        foreground: Some(Color::Palette(2)),
        bold: true,
        ..TextStyle::default()
    };
    let blue = TextStyle {
        foreground: Some(Color::Palette(4)),
        ..TextStyle::default()
    };
    vec![
        CellRow {
            text: "~/lokyr ❯ ls -la src".to_owned(),
            runs: vec![style(0, 6, blue), style(8, 8, green)],
        },
        CellRow {
            text: "drwxr-xr-x  app.rs  日本語  e\u{301}tude".to_owned(),
            runs: vec![
                style(
                    0,
                    9,
                    TextStyle {
                        foreground: Some(Color::Palette(3)),
                        faint: true,
                        ..TextStyle::default()
                    },
                ),
                style(
                    12,
                    17,
                    TextStyle {
                        italic: true,
                        underline: Some(Underline::Curly),
                        underline_color: Some(Color::Rgb(255, 80, 80)),
                        ..TextStyle::default()
                    },
                ),
                style(
                    20,
                    25,
                    TextStyle {
                        foreground: Some(Color::Rgb(255, 160, 0)),
                        ..TextStyle::default()
                    },
                ),
            ],
        },
        CellRow {
            text: String::new(),
            runs: Vec::new(),
        },
        CellRow {
            text: " NORMAL  main.rs".to_owned(),
            runs: vec![
                style(
                    0,
                    7,
                    TextStyle {
                        foreground: Some(Color::Palette(0)),
                        background: Some(Color::Palette(4)),
                        bold: true,
                        ..TextStyle::default()
                    },
                ),
                style(
                    8,
                    39,
                    TextStyle {
                        background: Some(Color::Rgb(60, 64, 72)),
                        ..TextStyle::default()
                    },
                ),
            ],
        },
    ]
}

/// Renders `image` of the built-in theme's variant, light or dark, as the
/// app renders a plugin's, and compares its PNG with its golden image.
fn check_image(name: &str, image: &lokyr_plugin_sdk::image::ImageSpec, dark: bool) {
    use lokyr_kernel::plugins::Images as _;
    let Ok(mut drawing) = lokyr_app_core::Drawing::<Images>::new(FontConfig {
        size: Size::try_from(POINTS).unwrap(),
        ..FontConfig::default()
    }) else {
        eprintln!("no Metal device: the golden images are not compared");
        return;
    };
    let theme = Theme::builtin();
    let window = lokyr_kernel::config::WindowConfig::default();
    let scale = image.scale.unwrap();
    let (mut kept, mut last) = (std::collections::BTreeMap::new(), 0);
    let mut painter = lokyr_app_core::ImagePainter {
        drawing: Some(&mut drawing),
        kept: (&mut kept, &mut last),
        colors: &theme.variant(dark).colors,
        widths: lokyr_vt_core::unicode::Widths::default(),
        look: TextLook::default(),
        padding: (window.padding_x, window.padding_y),
        scale: 1.0,
    };
    let rendered = painter.render("acme/snap", image).unwrap();
    // Kept as it asks, a picture of the renderer's of its size.
    assert_eq!(rendered.id.is_some(), image.keep);
    if let Some(id) = rendered.id {
        assert_eq!(
            kept["acme/snap"][&id].size,
            (rendered.width, rendered.height)
        );
    }
    assert_eq!(
        (rendered.scale, &rendered.png.0[1..4]),
        (scale, &b"PNG"[..])
    );
    let decoder = png::Decoder::new(std::io::Cursor::new(&rendered.png.0));
    let mut reader = decoder.read_info().unwrap();
    // Of the resolution of its scale, 72 points an inch.
    let dims = reader.info().pixel_dims.unwrap();
    assert_eq!(dims.xppu, (f64::from(scale) * 72.0 / 0.0254).round() as u32);
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    pixels.truncate(info.buffer_size());
    assert_eq!((info.width, info.height), (rendered.width, rendered.height));
    let most = (f64::from(info.width * info.height) * SHARE) as usize;
    let name = format!("{name}-{}x", scale as u32);
    compare(&name, (info.width, info.height, &pixels), most);
}

#[test]
fn an_icon_and_a_text_draw_in_the_middle_of_their_card() {
    use lokyr_plugin_sdk::image::{CellRow, ImageBackground, ImageSpec};
    let Ok(mut drawing) = lokyr_app_core::Drawing::<Images>::new(FontConfig::default()) else {
        eprintln!("no Metal device: the card is not looked at");
        return;
    };
    let theme = Theme::builtin();
    let window = lokyr_kernel::config::WindowConfig::default();
    // A file's icon and a folder's, a letter, a wide character, a name.
    for (text, scale, alone) in [
        ("\u{f0219}", 4.0, true),
        ("\u{f115}", 8.0, true),
        ("A", 4.0, true),
        ("漢", 4.0, true),
        ("una nota.txt", 3.0, false),
    ] {
        let (mut kept, mut last) = (std::collections::BTreeMap::new(), 0);
        let mut painter = lokyr_app_core::ImagePainter {
            drawing: Some(&mut drawing),
            kept: (&mut kept, &mut last),
            colors: &theme.variant(true).colors,
            widths: lokyr_vt_core::unicode::Widths::default(),
            look: TextLook::default(),
            padding: (window.padding_x, window.padding_y),
            scale,
        };
        let card = ImageSpec {
            rows: vec![CellRow {
                text: text.to_owned(),
                runs: Vec::new(),
            }],
            background: ImageBackground::Clear,
            ..ImageSpec::default()
        };
        let pixels = painter.draw_centered(&card).unwrap().pixels;
        let (width, height) = (pixels.width as usize, pixels.height as usize);
        // Within the card's border, what is not of its color.
        let inset = (scale as usize) * 2;
        let rgba = pixels.rgba.as_chunks::<4>().0;
        let card = rgba[inset * width + inset];
        let shows = |x: usize, y: usize| {
            let pixel = rgba[y * width + x];
            pixel.iter().zip(card).any(|(&a, b)| a.abs_diff(b) > 16)
        };
        let (across, down) = (inset..width - inset, inset..height - inset);
        let columns: Vec<_> = across
            .clone()
            .filter(|&x| down.clone().any(|y| shows(x, y)))
            .collect();
        let rows: Vec<_> = down
            .clone()
            .filter(|&y| across.clone().any(|x| shows(x, y)))
            .collect();
        let sides = |shown: &[usize], size: usize| {
            let (first, last) = (shown[0], shown[shown.len() - 1]);
            (first, size - 1 - last)
        };
        // Of a pixel or two, as a glyph's edges fade.
        let (left, right) = sides(&columns, width);
        assert!(left.abs_diff(right) <= 3, "{text:?}: {left} and {right}");
        let (over, under) = sides(&rows, height);
        assert!(
            !alone || over.abs_diff(under) <= 3,
            "{text:?}: {over} over and {under} under"
        );
    }
}

#[test]
fn an_image_of_cells_renders_to_a_png_as_its_golden_images() {
    use lokyr_plugin_sdk::image::{ImageBackground, ImageSpec};
    for scale in [1.0, 2.0] {
        // The window of its buttons, its title, rounded corners and a
        // shadow, on the dark theme's background darker.
        let framed = ImageSpec {
            rows: image_rows(),
            title: Some("~/lokyr — zsh".to_owned()),
            buttons: true,
            rounded: true,
            shadow: true,
            padding: 32.0,
            background: ImageBackground::Theme,
            scale: Some(scale),
            keep: true,
            min_columns: None,
            min_rows: None,
        };
        check_image("image-framed-dark", &framed, true);
        // The window alone, of square corners, no bar, no shadow, clear
        // around it, in the light theme.
        let alone = ImageSpec {
            rows: image_rows(),
            padding: 0.0,
            background: ImageBackground::Clear,
            scale: Some(scale),
            ..ImageSpec::default()
        };
        check_image("image-alone-light", &alone, false);
        // A title wider than the cells, of no buttons, on a color of its
        // own, clear past its rounded corners.
        let titled = ImageSpec {
            rows: vec![lokyr_plugin_sdk::image::CellRow {
                text: "ok".to_owned(),
                runs: Vec::new(),
            }],
            title: Some("cargo test --workspace — a title wider than its cells".to_owned()),
            rounded: true,
            padding: 16.0,
            background: ImageBackground::Rgb(171, 184, 195),
            scale: Some(scale),
            ..ImageSpec::default()
        };
        check_image("image-titled-dark", &titled, true);
    }
}

#[test]
fn an_image_past_the_most_is_drawn_smaller_and_the_kept_pictures_are_bounded_in_pixels() {
    use lokyr_kernel::plugins::Images as _;
    use lokyr_plugin_sdk::image::{
        CellRow, ImageSpec, LEAST_FITTED_SCALE, MOST_COLUMNS, MOST_KEPT_PIXELS, MOST_PIXELS,
        MOST_SIDE,
    };
    let Ok(mut drawing) = lokyr_app_core::Drawing::<Images>::new(FontConfig {
        size: Size::try_from(POINTS).unwrap(),
        ..FontConfig::default()
    }) else {
        eprintln!("no Metal device: the images are not drawn");
        return;
    };
    let theme = Theme::builtin();
    let window = lokyr_kernel::config::WindowConfig::default();
    let (mut kept, mut last) = (std::collections::BTreeMap::new(), 0);
    let mut painter = lokyr_app_core::ImagePainter {
        drawing: Some(&mut drawing),
        kept: (&mut kept, &mut last),
        colors: &theme.variant(true).colors,
        widths: lokyr_vt_core::unicode::Widths::default(),
        look: TextLook::default(),
        padding: (window.padding_x, window.padding_y),
        scale: 2.0,
    };
    let row = CellRow {
        text: "cargo build --release".to_owned(),
        runs: Vec::new(),
    };
    // A selection of 1000 rows, past a side at 2: drawn smaller, within
    // the most, as its scale tells.
    let tall = ImageSpec {
        rows: vec![row.clone(); 1000],
        title: Some("zsh".to_owned()),
        buttons: true,
        keep: true,
        ..ImageSpec::default()
    };
    let rendered = painter.render("acme/snap", &tall).unwrap();
    assert!(
        rendered.scale < 2.0 && rendered.scale >= LEAST_FITTED_SCALE,
        "{}",
        rendered.scale
    );
    assert!(rendered.height <= MOST_SIDE && rendered.width <= MOST_SIDE);
    assert!(u64::from(rendered.width) * u64::from(rendered.height) <= MOST_PIXELS);
    // Kept again and again: the oldest let go past the pixels' most.
    for _ in 0..3 {
        painter.render("acme/snap", &tall).unwrap();
    }
    let pixels: u64 = painter.kept.0["acme/snap"]
        .values()
        .map(|picture| u64::from(picture.size.0) * u64::from(picture.size.1))
        .sum();
    assert!(pixels <= MOST_KEPT_PIXELS, "{pixels}");
    // Past the most even at the least scale: refused.
    let huge = ImageSpec {
        min_columns: Some(MOST_COLUMNS),
        ..tall
    };
    let error = painter.render("acme/snap", &huge).unwrap_err();
    assert!(error.contains("past the most"), "{error}");
}

/// Two panes side by side, a divider between them, and a floating pane over
/// both, of its box, its shadow, its header of its title, and its text, in
/// the dark theme or the light one.
fn check_floating(dark: bool, scale: u32) {
    use lokyr_ui_core::floating::{self, Shares};
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let scene = |name, columns, text: &str| Scene {
        name,
        columns,
        rows: 10,
        text: text.to_owned(),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        highlights: Some(Highlights {
            matches: Vec::new(),
            current: None,
            light: !dark,
        }),
        blocks: None,
    };
    let lines = |prefix: &str| -> String {
        (1..=10)
            .map(|n| format!("{prefix} line {n} of the output"))
            .collect::<Vec<_>>()
            .join("\r\n")
    };
    let (left, right) = (
        scene("left", 32, &lines("left")),
        scene("right", 32, &lines("right")),
    );
    let tokens = Theme::builtin().variant(dark).tokens.clone();
    let (left_batch, background) = drawing.batch(&left, (MARGIN as i32, MARGIN as i32));
    let (cell_width, cell_height) = (left_batch.cell_width, left_batch.cell_height);
    let pane_width = 32 * cell_width;
    let divider = scale;
    let (right_batch, _) = drawing.batch(
        &right,
        ((MARGIN + pane_width + divider) as i32, MARGIN as i32),
    );
    let content = Rect {
        x: MARGIN as i32,
        y: MARGIN as i32,
        width: 2 * pane_width + divider,
        height: 10 * cell_height,
    };
    let mut items = vec![
        Item::Cells(left_batch),
        Item::Cells(right_batch),
        Item::Rect {
            rect: Rect {
                x: (MARGIN + pane_width) as i32,
                y: MARGIN as i32,
                width: divider,
                height: content.height,
            },
            color: tokens.get("pane.divider").unwrap(),
        },
    ];
    // The floating pane, in the middle, half of the room each way.
    let room = floating::room(
        Shares {
            x: 0.25,
            y: 0.2,
            width: 0.5,
            height: 0.6,
        },
        content,
        (cell_width, cell_height),
        f64::from(scale),
        false,
    );
    let columns = u16::try_from(room.grid.width / cell_width).unwrap();
    let inner = Scene {
        rows: u16::try_from(room.grid.height / cell_height).unwrap(),
        ..scene("floating", columns, "$ lazygit\r\nfloating over the splits")
    };
    let (inner_batch, fill) = drawing.batch(&inner, (room.grid.x, room.grid.y));
    let look = floating::Look {
        fill,
        border: tokens.get("panel.border").unwrap(),
        separator: tokens.get("separator").unwrap(),
        shadow: tokens.get("shadow"),
        title: tokens.get("text").unwrap(),
        close: tokens.get("text.secondary").unwrap(),
        close_lit: tokens.get("text").unwrap(),
        close_hover: tokens.get("button.hover.bg").unwrap(),
        close_pressed: tokens.get("button.pressed.bg").unwrap(),
    };
    let cell = *drawing.font.cell();
    let font = &mut drawing.font;
    items.extend(floating::frame(
        &room,
        "~/src — zsh",
        look,
        &cell,
        f64::from(scale),
        floating::Close::Rest,
        |shown| font.glyph(shown),
    ));
    items.push(Item::Cells(inner_batch));
    let (width, height) = (content.width + 2 * MARGIN, content.height + 2 * MARGIN);
    let list = DisplayList {
        background,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let variant = if dark { "dark" } else { "light" };
    compare(
        &format!("floating-{variant}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

/// A read-only pane of a few lines of output, in the dark theme or the
/// light one: its lock's badge over its grid's top right corner, of a
/// panel's background and border.
fn check_read_only(dark: bool, scale: u32) {
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let text = (1..=6)
        .map(|n| format!("12:00:0{n} GET /api/items 200 in {n} ms"))
        .collect::<Vec<_>>()
        .join("\r\n");
    let scene = Scene {
        name: "read-only",
        columns: 44,
        rows: 6,
        text,
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        // No match: the theme's terminal colors of the variant alone.
        highlights: Some(Highlights {
            matches: Vec::new(),
            current: None,
            light: !dark,
        }),
        blocks: None,
    };
    let tokens = Theme::builtin().variant(dark).tokens.clone();
    let (batch, background) = drawing.batch(&scene, (MARGIN as i32, MARGIN as i32));
    let grid = Rect {
        x: MARGIN as i32,
        y: MARGIN as i32,
        width: 44 * batch.cell_width,
        height: 6 * batch.cell_height,
    };
    let look = lokyr_ui_core::badge::Look {
        fill: tokens.get("panel.bg").unwrap(),
        border: tokens.get("panel.border").unwrap(),
        icon: tokens.get("text.secondary").unwrap(),
    };
    let mut items = vec![Item::Cells(batch)];
    items.extend(lokyr_ui_core::badge::badge(
        grid,
        "lock",
        look,
        &mut drawing.font,
        (f64::from(scale), dark),
    ));
    let (width, height) = (grid.width + 2 * MARGIN, grid.height + 2 * MARGIN);
    let list = DisplayList {
        background,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let variant = if dark { "dark" } else { "light" };
    compare(
        &format!("read-only-{variant}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

/// The line suggested at three prompts, one under the other, in the dark
/// theme or the light one, each faint after the cursor: one that its row
/// holds, with the caps of the keys that take it; one that goes on to the
/// next row; and one that a right prompt and the screen's end cut short.
fn check_suggestion(dark: bool, scale: u32) {
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let theme = Theme::builtin();
    let variant = theme.variant(dark);
    let prompt = |typed: &str| format!("\x1b[32m~/lokyr\x1b[0m $ {typed}");
    let scenes = [
        (1, prompt("git com"), "mit -m \"Fix the build\"", "→"),
        (
            2,
            prompt("rsync"),
            " --archive --verbose ./target/site/ lokyr.dev:site",
            "⌃F",
        ),
        (
            1,
            format!("{}\x1b[s\x1b[1;40H\x1b[36mmain\x1b[0m\x1b[u", prompt("car")),
            "go test --workspace --no-fail-fast",
            "→",
        ),
    ];
    let (columns, cell) = (44, *drawing.font.cell());
    drawing.font.begin_frame();
    let (mut items, mut y) = (Vec::new(), MARGIN);
    let mut background = lokyr_render_core::Color::CLEAR;
    for (rows, text, rest, keys) in scenes {
        let mut terminal = Terminal::new(columns, rows, Options::default());
        terminal.set_default_colors(variant.colors.clone());
        Parser::new().advance(&mut terminal, text.as_bytes());
        let mut snapshot = Snapshot::default();
        terminal.snapshot(&mut snapshot);
        let cursor = CursorLook {
            shape: CursorShape::Block,
            thickness: cell.underline_thickness.max(1),
            length: 1.0,
        };
        let corner = (MARGIN as i32, y as i32);
        let look = TextLook::default();
        let font = &mut drawing.font;
        let mut batch = cells::cells_with(&snapshot, &cell, corner, None, Some(cursor), look, font);
        let width = cells::key_width(font, keys, scale as f32);
        let key = (width / cell.width as f32).ceil() as u16;
        let faint = (look.config.faint_opacity.value(), key);
        let drew = cells::suggest(&mut batch, &snapshot, &cell, rest, faint, font);
        let drew = drew.expect("a suggestion with room");
        assert_eq!(drew.cut, rows == 1 && text.contains("main"));
        background = cells::background(&snapshot);
        items.push(Item::Cells(batch));
        if let Some((column, row)) = drew.key {
            let left = MARGIN + u32::from(column) * cell.width;
            let top = y + u32::from(row) * cell.height;
            let place = (left as i32, top as i32, cell.height);
            let look = (scale as f32, dark);
            items.extend(cells::key_caps(font, &variant.tokens, keys, place, look).0);
        }
        y += u32::from(rows) * cell.height;
    }
    let (width, height) = (u32::from(columns) * cell.width + 2 * MARGIN, y + MARGIN);
    let list = DisplayList {
        background,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let variant = if dark { "dark" } else { "light" };
    compare(
        &format!("suggestion-{variant}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

/// Three panes as cards, one at the left and two one over the other at the
/// right, in the dark theme or the light one: their boxes of rounded
/// corners, the first of the keyboard, the others of the inactive
/// background, their rims and the lines round them, the gap's color round
/// them, the keyboard's card's shadow, a selected block's tint across the
/// first one's top, which its corners cut, and a broadcast's ring along the
/// last one's edges.
fn check_cards(dark: bool, scale: u32) {
    use lokyr_ui_core::cards::{self, Card};
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let scene = |name, columns, rows, text: &str| Scene {
        name,
        columns,
        rows,
        text: text.to_owned(),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        highlights: Some(Highlights {
            matches: Vec::new(),
            current: None,
            light: !dark,
        }),
        blocks: None,
    };
    let tokens = Theme::builtin().variant(dark).tokens.clone();
    let gap = cards::gap(f64::from(scale));
    let padding = 4 * scale;
    let cell = *drawing.font.cell();
    let (cell_width, cell_height) = (cell.width, cell.height);
    let at = |pixels: u32| i32::try_from(pixels).unwrap();
    // The left pane's grid, of 30 columns and 10 rows; the right ones', of
    // 26 columns, sharing its height.
    let left_grid = Rect {
        x: at(gap + padding),
        y: at(gap + padding),
        width: 30 * cell_width,
        height: 10 * cell_height,
    };
    let left_room = cards::room_of(left_grid, (padding, padding), 0);
    let right_x = left_room.x + at(left_room.width + gap + padding);
    let top_grid = Rect {
        x: right_x,
        y: left_grid.y,
        width: 26 * cell_width,
        height: 4 * cell_height,
    };
    let top_room = cards::room_of(top_grid, (padding, padding), 0);
    let bottom_y = top_room.y + at(top_room.height + gap);
    let bottom_room = Rect {
        y: bottom_y,
        height: left_room.height - top_room.height - gap,
        ..top_room
    };
    let bottom_grid = Rect {
        y: bottom_y + at(padding),
        height: bottom_room.height - 2 * padding,
        ..top_grid
    };
    let (left, top, bottom) = (
        scene(
            "left",
            30,
            10,
            "$ cargo test -p lokyr-vt-core\r\n   Compiling lokyr-vt-core\r\n    Finished `test` profile\r\n\r\nrunning 1284 tests\r\ntest result: ok.\r\n$ ",
        ),
        scene(
            "top",
            26,
            4,
            "$ git log --oneline -2\r\n579feca A check\r\n264eb2a A budget\r\n$ ",
        ),
        scene(
            "bottom",
            26,
            u16::try_from(bottom_grid.height / cell_height).unwrap(),
            "$ ls\r\nCargo.toml  crates  docs\r\n$ ",
        ),
    );
    let (left_batch, background) = drawing.batch(&left, (left_grid.x, left_grid.y));
    let (top_batch, _) = drawing.batch(&top, (top_grid.x, top_grid.y));
    let (bottom_batch, _) = drawing.batch(&bottom, (bottom_grid.x, bottom_grid.y));
    let look = cards::Look {
        gap: tokens.get("pane.gap").unwrap(),
        border: tokens.get("pane.card.border").unwrap(),
        focused_border: tokens.get("pane.card.focus").unwrap(),
        outline: tokens.get("pane.card.outline").unwrap(),
        shadow: tokens.get("shadow").unwrap(),
        sides: if dark { cards::SIDES } else { 1.0 },
        knockout: false,
    };
    let inactive = tokens.get("pane.card.bg.inactive").unwrap();
    let shown: Vec<Card> = [left_room, top_room, bottom_room]
        .into_iter()
        .enumerate()
        .map(|(at, room)| Card {
            room,
            fill: if at == 0 { background } else { inactive },
            focused: at == 0,
        })
        .collect();
    let scale_of = f64::from(scale);
    // The selected block's tint across the first card's top two rows and
    // its paddings, as Blocks draws it.
    let tint = lokyr_render_core::Shape::filled(
        Rect {
            x: left_room.x,
            y: left_room.y,
            width: left_room.width,
            height: padding + 2 * cell_height,
        },
        tokens.get("blocks.selected.bg").unwrap(),
    );
    let ring = cards::border(
        bottom_room,
        2.0 * scale as f32,
        tokens.get("broadcast.ring").unwrap(),
        scale_of,
    );
    let items = vec![
        cards::boxes(&shown, look, scale_of),
        Item::Cells(left_batch),
        Item::Cells(top_batch),
        Item::Cells(bottom_batch),
        Item::Shapes(vec![tint]),
        cards::edges(&shown, look, scale_of),
        Item::Shapes(vec![ring]),
    ];
    let width = left_room.width + top_room.width + 3 * gap;
    let height = left_room.height + 2 * gap;
    let list = DisplayList {
        background: look.gap,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let variant = if dark { "dark" } else { "light" };
    compare(
        &format!("cards-{variant}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

/// A split half-way through its slide, of cards or of plain panes, in the
/// dark theme or the light one: the pane that is split in its room, whose
/// right edge slides from the tab's to the divider's place, of its grid at
/// the end already, the rest of its room its background; and the new pane
/// in the room that opens at its right, half clear and smaller than it,
/// its text of its own size, cut where its room ends.
fn check_split_mid_way(as_cards: bool, dark: bool, scale: u32) {
    use lokyr_render_core::Shape;
    use lokyr_ui_core::cards::{self, Card};
    use lokyr_ui_core::motion::{self, Transform};
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let scene = |name, text: &str| Scene {
        name,
        columns: 26,
        rows: 8,
        text: text.to_owned(),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        highlights: Some(Highlights {
            matches: Vec::new(),
            current: None,
            light: !dark,
        }),
        blocks: None,
    };
    let tokens = Theme::builtin().variant(dark).tokens.clone();
    let scale_of = f64::from(scale);
    // The gap round the cards and between them; a divider's line between
    // plain panes.
    let gap = if as_cards { cards::gap(scale_of) } else { 0 };
    let between = if as_cards { gap } else { scale };
    let padding = 4 * scale;
    let cell = *drawing.font.cell();
    let at = |pixels: u32| i32::try_from(pixels).unwrap();
    // Each pane's room at the end: 26 columns and 8 rows, its padding
    // round them.
    let (room_width, room_height) = (26 * cell.width + 2 * padding, 8 * cell.height + 2 * padding);
    let (width, height) = (2 * room_width + between + 2 * gap, room_height + 2 * gap);
    let to_first = Rect {
        x: at(gap),
        y: at(gap),
        width: room_width,
        height: room_height,
    };
    let to_second = Rect {
        x: to_first.x + at(room_width + between),
        ..to_first
    };
    // The first had the tab's whole room, of no card; the second's opens
    // at its right edge.
    let whole = Rect {
        x: 0,
        y: 0,
        width,
        height,
    };
    let opens = Rect {
        x: to_second.x + at(to_second.width),
        width: 0,
        ..to_second
    };
    let part = motion::COMES.curve.at(0.5);
    let first_room = Transform::filling(whole)
        .toward(Transform::filling(to_first), part)
        .room;
    let small = Transform {
        room: opens,
        fills: true,
        opacity: 0.0,
        scale: motion::SMALL,
    };
    let shows = small.toward(Transform::filling(to_second), part);
    let second_room = shows.room;
    assert!(first_room.width > to_first.width && second_room.width < to_second.width);
    let (first, second) = (
        scene(
            "first",
            "$ cargo build --release\r\n   Compiling lokyr-app\r\n    Finished `release`\r\n$ ls\r\nCargo.toml  crates  docs\r\n$ ",
        ),
        scene(
            "second",
            "$ git status --short\r\n M crates/app/src/main.rs\r\n$ ",
        ),
    );
    let corner = |room: Rect| (room.x + at(padding), room.y + at(padding));
    let (first_batch, background) = drawing.batch(&first, corner(first_room));
    let (second_batch, _) = drawing.batch(&second, corner(second_room));
    let shadow = (lokyr_ui_core::floating::SHADOW_REACH * scale_of).ceil() as u32;
    let group = shows.frame(shadow).expect("a pane that comes");
    let held =
        |room: Rect, batch: CellBatch| [Item::PushClip(room), Item::Cells(batch), Item::PopClip];
    let mut items = Vec::new();
    let under = if as_cards {
        let look = cards::Look {
            gap: tokens.get("pane.gap").unwrap(),
            border: tokens.get("pane.card.border").unwrap(),
            focused_border: tokens.get("pane.card.focus").unwrap(),
            outline: tokens.get("pane.card.outline").unwrap(),
            shadow: tokens.get("shadow").unwrap(),
            sides: if dark { cards::SIDES } else { 1.0 },
            knockout: false,
        };
        let (first, second) = (
            Card {
                room: first_room,
                fill: tokens.get("pane.card.bg.inactive").unwrap(),
                focused: false,
            },
            Card {
                room: second_room,
                fill: background,
                focused: true,
            },
        );
        items.push(cards::boxes(&[first], look, scale_of));
        items.extend(held(first_room, first_batch));
        items.push(cards::edges(&[first], look, scale_of));
        items.push(group);
        items.push(cards::boxes(&[second], look, scale_of));
        items.extend(held(second_room, second_batch));
        items.push(cards::edges(&[second], look, scale_of));
        items.push(Item::PopGroup);
        look.gap
    } else {
        items.push(Item::Shapes(vec![Shape::filled(first_room, background)]));
        items.extend(held(first_room, first_batch));
        // The divider's line along the first one's right edge.
        items.push(Item::Rect {
            rect: Rect {
                x: first_room.x + at(first_room.width),
                y: 0,
                width: scale,
                height,
            },
            color: tokens.get("pane.divider").unwrap(),
        });
        items.push(group);
        items.push(Item::Shapes(vec![Shape::filled(second_room, background)]));
        items.extend(held(second_room, second_batch));
        items.push(Item::PopGroup);
        background
    };
    let list = DisplayList {
        background: under,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let panes = if as_cards { "cards" } else { "plain" };
    let variant = if dark { "dark" } else { "light" };
    compare(
        &format!("split-mid-way-{panes}-{variant}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

/// Two cards side by side and, over them, a floating pane that has the
/// keyboard and a popup, each a card of a header of its program's icon,
/// its title and its folder, the popup's close button under the pointer, in
/// the dark theme or the light one.
fn check_floating_cards(dark: bool, scale: u32) {
    use lokyr_ui_core::cards::{self, Card};
    use lokyr_ui_core::floating::{self, CardLook, Header, Shares};
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let scene = |name, columns, rows, text: &str| Scene {
        name,
        columns,
        rows,
        text: text.to_owned(),
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        highlights: Some(Highlights {
            matches: Vec::new(),
            current: None,
            light: !dark,
        }),
        blocks: None,
    };
    let lines = |prefix: &str| -> String {
        (1..=12)
            .map(|n| format!("{prefix} line {n} of the output"))
            .collect::<Vec<_>>()
            .join("\r\n")
    };
    let tokens = Theme::builtin().variant(dark).tokens.clone();
    let scale_of = f64::from(scale);
    let gap = cards::gap(scale_of);
    let padding = 4 * scale;
    let cell = *drawing.font.cell();
    let (cell_width, cell_height) = (cell.width, cell.height);
    let at = |pixels: u32| i32::try_from(pixels).unwrap();
    let left_grid = Rect {
        x: at(gap + padding),
        y: at(gap + padding),
        width: 32 * cell_width,
        height: 12 * cell_height,
    };
    let left_room = cards::room_of(left_grid, (padding, padding), 0);
    let right_grid = Rect {
        x: left_room.x + at(left_room.width + gap + padding),
        ..left_grid
    };
    let right_room = cards::room_of(right_grid, (padding, padding), 0);
    let (left_batch, background) = drawing.batch(
        &scene("left", 32, 12, &lines("left")),
        (left_grid.x, left_grid.y),
    );
    let (right_batch, _) = drawing.batch(
        &scene("right", 32, 12, &lines("right")),
        (right_grid.x, right_grid.y),
    );
    let look = cards::Look {
        gap: tokens.get("pane.gap").unwrap(),
        border: tokens.get("pane.card.border").unwrap(),
        focused_border: tokens.get("pane.card.focus").unwrap(),
        outline: tokens.get("pane.card.outline").unwrap(),
        shadow: tokens.get("shadow").unwrap(),
        sides: if dark { cards::SIDES } else { 1.0 },
        knockout: false,
    };
    let inactive = tokens.get("pane.card.bg.inactive").unwrap();
    let shown = [
        Card {
            room: left_room,
            fill: inactive,
            focused: false,
        },
        Card {
            room: right_room,
            fill: inactive,
            focused: false,
        },
    ];
    let mut items = vec![
        cards::boxes(&shown, look, scale_of),
        Item::Cells(left_batch),
        Item::Cells(right_batch),
        cards::edges(&shown, look, scale_of),
    ];
    let width = left_room.width + right_room.width + 3 * gap;
    let height = left_room.height + 2 * gap;
    let content = Rect {
        x: at(gap),
        y: at(gap),
        width: width - 2 * gap,
        height: height - 2 * gap,
    };
    let secondary = tokens.get("text.secondary").unwrap();
    // The floating pane, of the keyboard, at the left, its close button
    // pressed; the popup, at the right, lower, its close button under the
    // pointer.
    let panes = [
        (
            Shares {
                x: 0.08,
                y: 0.1,
                width: 0.5,
                height: 0.6,
            },
            Header {
                icon: "neovim",
                title: "nvim",
                folder: Some("~/…/lokyr"),
            },
            "~ src/main.rs\r\nfn main() {}",
            true,
        ),
        (
            Shares {
                x: 0.5,
                y: 0.38,
                width: 0.44,
                height: 0.55,
            },
            Header {
                icon: "git",
                title: "lazygit",
                folder: Some("~/src"),
            },
            "Status  Files  Branches\r\n> main",
            false,
        ),
    ];
    for (shares, header, text, focused) in panes {
        let room = floating::room(shares, content, (cell_width, cell_height), scale_of, true);
        let inner = scene(
            "floating",
            u16::try_from(room.grid.width / cell_width).unwrap(),
            u16::try_from(room.grid.height / cell_height).unwrap(),
            text,
        );
        let (batch, fill) = drawing.batch(&inner, (room.grid.x, room.grid.y));
        let card = CardLook {
            fill,
            cards: look,
            shadow: tokens.get("shadow"),
            title: if focused {
                tokens.get("text").unwrap()
            } else {
                secondary
            },
            secondary,
            close_lit: tokens.get("text").unwrap(),
            close_hover: tokens.get("button.hover.bg").unwrap(),
            close_pressed: tokens.get("button.pressed.bg").unwrap(),
        };
        items.extend(floating::card_frame(
            &room,
            header,
            card,
            &mut drawing.font,
            (scale_of, focused),
            (
                if focused {
                    floating::Close::Pressed
                } else {
                    floating::Close::Hovered
                },
                dark,
            ),
        ));
        items.push(Item::Cells(batch));
    }
    let list = DisplayList {
        background: look.gap,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let _ = background;
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let variant = if dark { "dark" } else { "light" };
    compare(
        &format!("floating-cards-{variant}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

#[test]
fn floating_cards_draw_over_the_cards_as_their_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_floating_cards(dark, scale);
        }
    }
}

#[test]
fn panes_as_cards_draw_as_their_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_cards(dark, scale);
        }
    }
}

#[test]
fn a_split_half_way_through_its_slide_draws_as_its_golden_images() {
    for as_cards in [false, true] {
        for dark in [false, true] {
            for scale in [1, 2] {
                check_split_mid_way(as_cards, dark, scale);
            }
        }
    }
}

#[test]
fn a_suggestion_draws_faint_after_the_cursor_as_its_golden_images() {
    for dark in [true, false] {
        for scale in [1, 2] {
            check_suggestion(dark, scale);
        }
    }
}

#[test]
fn a_read_only_pane_s_lock_draws_as_its_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_read_only(dark, scale);
        }
    }
}

#[test]
fn a_floating_pane_draws_over_the_splits_as_its_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_floating(dark, scale);
        }
    }
}

/// A pane of a few lines, and two floating panes over it, side by side, of
/// their scroll bars within their boxes, at their grids' right, in the dark
/// theme or the light one: the left one's bar shown always, wide over its
/// track in the room that its cells leave it; the right one's thin, over
/// its cells, as the view scrolls.
fn check_floating_bars(dark: bool, scale: u32) {
    use lokyr_ui_core::floating::{self, Shares};
    let Some(mut drawing) = Drawing::new(scale as f32) else {
        return;
    };
    let scene = |name, columns, rows, text: String| Scene {
        name,
        columns,
        rows,
        text,
        cursor: None,
        selection: None,
        shapes: false,
        fade: None,
        highlights: Some(Highlights {
            matches: Vec::new(),
            current: None,
            light: !dark,
        }),
        blocks: None,
    };
    let lines = |prefix: &str, first: u32| -> String {
        (first..first + 12)
            .map(|n| format!("{prefix} line {n}"))
            .collect::<Vec<_>>()
            .join("\r\n")
    };
    let tokens = Theme::builtin().variant(dark).tokens.clone();
    let under = scene("under", 64, 12, lines("under", 1));
    let (under_batch, background) = drawing.batch(&under, (MARGIN as i32, MARGIN as i32));
    let (cell_width, cell_height) = (under_batch.cell_width, under_batch.cell_height);
    let content = Rect {
        x: MARGIN as i32,
        y: MARGIN as i32,
        width: 64 * cell_width,
        height: 12 * cell_height,
    };
    let mut items = vec![Item::Cells(under_batch)];
    let cell = *drawing.font.cell();
    let bar_room = scrollbar::width(scale as f32);
    let boxes = [
        (
            0.02,
            bar_room,
            210,
            Look {
                opacity: 1.0,
                wide: true,
                pressed: false,
            },
        ),
        (
            0.52,
            0,
            60,
            Look {
                opacity: 1.0,
                wide: false,
                pressed: false,
            },
        ),
    ];
    for (x, bar, top, look) in boxes {
        let room = floating::room(
            Shares {
                x,
                y: 0.12,
                width: 0.46,
                height: 0.8,
            },
            content,
            (cell_width, cell_height),
            f64::from(scale),
            false,
        );
        let cells = room.cells(bar);
        let shown = cells.height / cell_height;
        let inner = scene(
            "floating",
            u16::try_from(cells.width / cell_width).unwrap(),
            u16::try_from(shown).unwrap(),
            lines("floating", top),
        );
        let rows = Rows {
            total: 300,
            top: u64::from(top),
            share: 0.0,
            shown: u64::from(shown),
        };
        let (inner_batch, fill) = drawing.batch(&inner, (cells.x, cells.y));
        let look_of_box = floating::Look {
            fill,
            border: tokens.get("panel.border").unwrap(),
            separator: tokens.get("separator").unwrap(),
            shadow: tokens.get("shadow"),
            title: tokens.get("text").unwrap(),
            close: tokens.get("text.secondary").unwrap(),
            close_lit: tokens.get("text").unwrap(),
            close_hover: tokens.get("button.hover.bg").unwrap(),
            close_pressed: tokens.get("button.pressed.bg").unwrap(),
        };
        let font = &mut drawing.font;
        items.extend(floating::frame(
            &room,
            "~/src — zsh",
            look_of_box,
            &cell,
            f64::from(scale),
            floating::Close::Rest,
            |shown| font.glyph(shown),
        ));
        items.push(Item::Cells(inner_batch));
        items.push(Item::Shapes(scrollbar::shapes(
            room.bar(scale as f32),
            rows,
            look,
            &[],
            &tokens,
            scale as f32,
        )));
    }
    let (width, height) = (content.width + 2 * MARGIN, content.height + 2 * MARGIN);
    let list = DisplayList {
        background,
        items,
        frame: drawing.font.atlas_frame(),
    };
    let updates = drawing.font.texture_updates();
    drawing.renderer.update_textures(&updates).unwrap();
    let pixels = drawing
        .renderer
        .draw_offscreen(&list, width, height)
        .unwrap();
    let most = (f64::from(width * height) * SHARE) as usize;
    let variant = if dark { "dark" } else { "light" };
    compare(
        &format!("floating-bars-{variant}-{scale}x"),
        (width, height, &pixels),
        most,
    );
}

#[test]
fn floating_panes_bars_draw_within_their_boxes_as_their_golden_images() {
    for dark in [false, true] {
        for scale in [1, 2] {
            check_floating_bars(dark, scale);
        }
    }
}

#[test]
fn a_font_s_samples_draw_as_their_golden_images() {
    // A line of each face that the system has on every Mac: of a fixed
    // width, bold and slanted, of a proportional one, of one whose ink goes
    // far past its line, smaller, and of another script's letters.
    const FACES: &[(&str, &str)] = &[
        ("Menlo", "Regular"),
        ("Menlo", "Bold Italic"),
        ("Times New Roman", "Regular"),
        ("Zapfino", "Regular"),
        ("Geeza Pro", "Regular"),
    ];
    for scale in [1, 2] {
        let mut fonts = CoreText::with_font_smoothing(true);
        let (width, height) = (560 * scale, 32 * scale);
        let mut pixels = Vec::new();
        for &(family, style) in FACES {
            let faces = fonts.family(family).unwrap();
            let face = faces.iter().find(|face| face.style == style).unwrap().id;
            let text = sample::text_of(&mut fonts, face);
            let color = [0x20, 0x40, 0x80];
            let size = 20.0 * scale as f32;
            let line =
                sample::draw(&mut fonts, face, (&text, size), color, (width, height)).unwrap();
            assert_eq!(line.height, height);
            assert!(line.width <= width, "{family}: {}", line.width);
            // On white, as a terminal's background shows through it.
            for row in line.pixels.chunks_exact(line.width as usize) {
                for &[red, green, blue, alpha] in row {
                    let over = |part: u8| {
                        let alpha = u32::from(alpha);
                        ((u32::from(part) * alpha + 255 * (255 - alpha)) / 255) as u8
                    };
                    pixels.extend([over(red), over(green), over(blue), 255]);
                }
                pixels.resize(pixels.len() + 4 * (width - line.width) as usize, 255);
            }
        }
        let height = height * FACES.len() as u32;
        let most = (f64::from(width * height) * SHARE) as usize;
        compare(
            &format!("font-samples-{scale}x"),
            (width, height, &pixels),
            most,
        );
    }
}
