//! Built-in plugin of the commands' blocks: each command that the shell
//! marks, its prompt, its line and its output, is a block. While a pane's
//! view shows a command's output and the command's line is above it, the
//! command's header sits at the pane's top, a pill of the line on a
//! hairline across the pane, which a click scrolls to the command's
//! prompt; while the view does not show the block's end, a button beside
//! the pill scrolls there. The header is `lokyr/command-header`'s, of the
//! module that both hold, which this plugin replaces while it runs. The
//! host draws the blocks as it asks: the gutter's bar of each command along
//! its block, a divider at each block's top, and a failed block's tint, as
//! its config says.
//!
//! A block is selected of the keyboard: ⌘↑ and ⌘↓ jump to the prompt before
//! or after, as the prompts' jumps do, and select its block, which the host
//! outlines; while one is selected, ↑ and ↓ move the selection and the view
//! to the block before or after, and Escape, a key typed or a click ends
//! it.
//!
//! Its commands act on a block: the one under a cell, as the pane's
//! context menu gives its `column` and `row`, or else the selected one, or
//! else the last command's.
//! They copy its line, or its line and its output, or select it whole, or
//! show its details in a panel: its line, its exit status, its start, its
//! duration and its folder, each copied of a click, or run its line again
//! at the shell's prompt, while the shell waits there of an empty command
//! line. The pane's context menu holds them in a submenu of their own,
//! with the commands of a command's output, and a context click on a
//! block's header, its prompt rows that the host pins or its pill, opens a
//! menu of them that acts on that block. Like every built-in plugin, it
//! depends only on the plugin SDK.

#![forbid(unsafe_code)]

use lokyr_plugin_sdk::command::{
    Args, Capability, Category, Code, Command, Error, Kind, Param, Value,
};
use lokyr_plugin_sdk::host::{
    self as host, BlockLooks, HeaderWhileRunning, LocalTime, MenuItem, MenuPlace, NoticeLevel,
    PaneId, Scroll, ShellCommand,
};
use lokyr_plugin_sdk::message::{CLICK, Data, Event, PROMPT_ROWS_MENU};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};
use lokyr_plugin_sdk::ui::{
    Anchor, Corner, PanelId, PanelOptions, Role as PanelRole, UiEvent, ViewId,
};
use lokyr_plugin_sdk::view::{
    Align, Border, Button, ControlSize, Direction, Edges, FontFamily, Hover, Kind as NodeKind,
    Layout, Length, Node, PointerShape, Role, Shadow, Style, Token, UiEventKind,
};

// The command's header, of `lokyr/command-header`'s source, and the text of
// a command's output, of `lokyr/core-actions`', as a built-in plugin
// depends on no crate but the SDK.
#[path = "../../command-header/src/header.rs"]
mod header;
#[path = "../../core-actions/src/output.rs"]
mod output;

use header::Headers;
use output::{Span, output_span, output_text, selected};

lokyr_plugin_sdk::export_plugin!(Blocks);

/// The plugin's catalogs, of the header's label and tooltips and of its
/// commands' titles.
static CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en/blocks.ftl")),
    ("it", include_str!("../locales/it/blocks.ftl")),
];

/// The prefix of a header's panel's id, of its pane's id.
const PANEL: &str = "block-header-";

/// The argument of a copy of the selected block alone, `true`, of none
/// selected nothing.
const SELECTED: &str = "selected";

/// Copy a block's command line; copy its command line and its output;
/// select it whole, from its prompt to its output's end. Each of the block
/// at the cell of its `column` and `row`, as the pane's context menu gives
/// them, or, of none, of the last command.
const COPY_COMMAND: &str = "blocks.copy-command";
const COPY_BLOCK: &str = "blocks.copy-block";
const SELECT_BLOCK: &str = "blocks.select-block";

/// Show a block's details in a panel at its cell, of `column` and `row`,
/// or, of none, the last command's at the cursor.
const DETAILS: &str = "blocks.details";

/// Run a block's command line again, at the shell's prompt, the block of
/// a cell, of `column` and `row`, or, of none, the last command's.
const RERUN: &str = "blocks.rerun";

/// Select the block before or after the selected one, or of the prompt
/// before or after the view's top, as the prompts' jumps go, at the view's
/// top; select none.
const SELECT_PREVIOUS: &str = "blocks.select-previous";
const SELECT_NEXT: &str = "blocks.select-next";
const DESELECT: &str = "blocks.deselect";

/// The prefix of a details' panel's id, of a number that each opening
/// takes, so that a panel that opens in place of another is not the one
/// whose closing the host tells.
const DETAILS_PANEL: &str = "block-details-";

/// The width of a details' panel, in points.
const DETAILS_WIDTH: f32 = 340.0;

/// The width of the names of a details' parts, in points.
const NAME_WIDTH: f32 = 72.0;

/// The most lines of a command's line that a details' panel shows.
const LINE_LINES: u16 = 3;

/// The context of the commands: a focused pane.
const PANE: &str = "pane.focused";

/// Copy or select a command's output, of `lokyr/core-actions`, of the cell
/// of its `column` and `row`.
const COPY_OUTPUT: &str = "pane.copy-output";
const SELECT_OUTPUT: &str = "pane.select-output";

/// A block's actions, in their order, in the pane's context menu's submenu
/// and in the block's menu, of its header's context click; a line before
/// those that do not copy nor select.
const ACTIONS: [&str; 7] = [
    COPY_COMMAND,
    COPY_OUTPUT,
    COPY_BLOCK,
    SELECT_OUTPUT,
    SELECT_BLOCK,
    DETAILS,
    RERUN,
];

/// The message of the title of the context menu's submenu of a block's
/// actions.
const BLOCK_SUBMENU: &str = "menu-block";

/// The panel of a block's menu.
const MENU: &str = "block-menu";

/// The rows that a copy of an output reads at most, as a read of rows
/// takes them.
const MOST_OUTPUT_ROWS: usize = lokyr_plugin_sdk::host::MOST_LINES;

/// The rows back from the screen whose commands a look for the last
/// command reads first, before every command's.
const RECENT_ROWS: i64 = 10_000;

/// The plugin: the panes' headers, of a button to their blocks' ends, the
/// read of a block's rows under way, and the details' panel that shows.
#[derive(Debug)]
pub struct Blocks {
    headers: Headers,
    reading: Option<Reading>,
    details: Option<Details>,
    /// The number of the last details' panel that opened.
    opened: u64,
    /// How the host draws the blocks, as the plugin last asked.
    looks: BlockLooks,
    /// The pane and the command of the block whose menu shows.
    menu: Option<(PaneId, u64)>,
}

/// A block's details that a panel shows: its panel, its pane, its command,
/// its line, the system's time as it opened or the command ended, and the
/// part that a click copied last.
#[derive(Debug)]
struct Details {
    panel: PanelId,
    pane: PaneId,
    command: ShellCommand,
    line: Option<String>,
    now: LocalTime,
    copied: Option<Part>,
}

/// A part of a block's details, which a click copies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Part {
    Line,
    Status,
    Started,
    Duration,
    Folder,
}

impl Part {
    /// The key of its row in the panel.
    fn key(self) -> &'static str {
        match self {
            Self::Line => "line",
            Self::Status => "status",
            Self::Started => "started",
            Self::Duration => "duration",
            Self::Folder => "folder",
        }
    }

    /// The part of a key of its row, or of its copy's button, `copy-` and
    /// its row's key.
    fn of(key: &str) -> Option<Self> {
        let key = key.strip_prefix("copy-").unwrap_or(key);
        [
            Self::Line,
            Self::Status,
            Self::Started,
            Self::Duration,
            Self::Folder,
        ]
        .into_iter()
        .find(|part| part.key() == key)
    }
}

/// A row of a block's details: its part, its name, the text that it shows,
/// an icon of its state, of a token, and the text that a click copies,
/// none of a row that copies nothing, and the label of its copy's button.
#[derive(Debug, PartialEq)]
struct Row {
    part: Part,
    name: String,
    shown: String,
    icon: Option<(&'static str, &'static str)>,
    copied: Option<String>,
    copy: String,
}

/// A read of a block's rows under way: the read's id, its pane, and what
/// its rows go to.
#[derive(Debug)]
struct Reading {
    id: u64,
    pane: PaneId,
    to: Destination,
}

/// What a block's rows that a read gives go to.
#[derive(Debug)]
enum Destination {
    /// The clipboard, of the command's line, if it has one, then of its
    /// output's cells.
    Copy { line: Option<String>, output: Span },
    /// A selection of the block's cells, its last row read for the mark of
    /// a missing newline.
    Select { block: Span },
}

impl Default for Blocks {
    fn default() -> Self {
        Self {
            headers: Headers::new(PANEL, true),
            reading: None,
            details: None,
            opened: 0,
            looks: BlockLooks::default(),
            menu: None,
        }
    }
}

impl Plugin for Blocks {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        self.headers.activate(cx)?;
        // A click on a block selects it; a context click on its prompt
        // rows pinned at the pane's top opens its menu.
        cx.subscribe(&[CLICK, PROMPT_ROWS_MENU])?;
        self.looks = looks_of(&cx.config()?);
        cx.set_block_looks(self.looks)?;
        // The pill of the command's line, unless the host pins the block's
        // prompt rows in its place.
        self.headers.set_hidden(cx, self.looks.prompt_rows)?;
        // A block: its cell's, as the context menu gives it, or, of none,
        // the last command's.
        let cell = |name: &str| Param {
            name: name.to_owned(),
            kind: Kind::Integer,
            default: Some(Value::Integer(-1)),
        };
        let commands = [
            (
                COPY_COMMAND,
                "Copy Command",
                Category::Clipboard,
                vec![Capability::HistoryRead, Capability::ClipboardWrite],
            ),
            (
                COPY_BLOCK,
                "Copy Command and Output",
                Category::Clipboard,
                vec![
                    Capability::HistoryRead,
                    Capability::TerminalRead,
                    Capability::ClipboardWrite,
                ],
            ),
            (
                SELECT_BLOCK,
                "Select Block",
                Category::Edit,
                vec![Capability::HistoryRead, Capability::TerminalRead],
            ),
        ];
        let commands = commands.into_iter().chain([
            (
                DETAILS,
                "Block Details",
                Category::Edit,
                vec![
                    Capability::HistoryRead,
                    Capability::ProcessRead,
                    Capability::ClipboardWrite,
                ],
            ),
            (
                RERUN,
                "Run Command Again",
                Category::Edit,
                vec![
                    Capability::HistoryRead,
                    Capability::TerminalRead,
                    Capability::PtyWrite,
                ],
            ),
        ]);
        for (name, title, category, capabilities) in commands {
            let mut params = vec![cell("column"), cell("row")];
            // A copy of the selected block alone, as ⌘C asks of no text
            // selected, which copies nothing of none.
            if name == COPY_BLOCK {
                params.push(Param {
                    name: SELECTED.to_owned(),
                    kind: Kind::Boolean,
                    default: Some(Value::Boolean(false)),
                });
            }
            cx.register_command(Command {
                name: name.to_owned(),
                title: title.to_owned(),
                category,
                capabilities,
                params,
                when: Some(PANE.to_owned()),
            })?;
        }
        for (name, title) in [
            (SELECT_PREVIOUS, "Select Previous Block"),
            (SELECT_NEXT, "Select Next Block"),
            (DESELECT, "Deselect Block"),
        ] {
            cx.register_command(Command {
                name: name.to_owned(),
                title: title.to_owned(),
                category: Category::View,
                capabilities: vec![Capability::HistoryRead, Capability::PaneView],
                params: Vec::new(),
                when: Some(PANE.to_owned()),
            })?;
        }
        // The pane's context menu: a block's actions in a submenu of their
        // own, of the cell that the menu opened on.
        for name in ACTIONS {
            cx.add_menu_item(MenuItem {
                place: MenuPlace::PaneContext,
                command: name.to_owned(),
                args: Args::new(),
                title: None,
                submenu: Some(BLOCK_SUBMENU.to_owned()),
                ticked: false,
            })?;
        }
        Ok(())
    }

    fn catalogs(&self) -> lokyr_plugin_sdk::plugin::Catalogs {
        lokyr_plugin_sdk::plugin::built_in(&CATALOGS)
    }

    fn config_schema(&self) -> Option<std::borrow::Cow<'static, str>> {
        Some(include_str!("../blocks.schema.json").into())
    }

    /// The headers follow the panes' views and commands; the rows of a
    /// block that a command read go to the clipboard or the selection.
    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        self.headers.on_event(cx, events)?;
        self.follow_details(cx, events)?;
        if events.contains(&Event::ConfigChanged) {
            let looks = looks_of(&cx.config()?);
            if looks != self.looks {
                self.looks = looks;
                cx.set_block_looks(looks)?;
                self.headers.set_hidden(cx, looks.prompt_rows)?;
            }
        }
        for event in events {
            if let Event::Click { pane, at } = event {
                select_clicked(cx, *pane, at.1)?;
                continue;
            }
            if let Event::PromptRowsMenu {
                pane,
                window,
                command,
            } = event
            {
                self.open_menu(cx, *pane, *command, Anchor::Pointer(*window))?;
                continue;
            }
            let Event::Lines {
                id, pane, lines, ..
            } = event
            else {
                continue;
            };
            let Some(reading) = self.reading.take_if(|reading| reading.id == *id) else {
                continue;
            };
            if reading.pane != *pane {
                continue;
            }
            match reading.to {
                Destination::Copy { line, output } => {
                    let text = joined(line.as_deref(), &output_text(lines, output));
                    if !text.is_empty() {
                        cx.set_clipboard_text(&text)?;
                    }
                }
                Destination::Select { block } => {
                    let (columns, _) = cx.pane_grid(*pane)?;
                    if let Some((first, last)) = selected(lines, block, columns) {
                        cx.select_cells(*pane, first, last)?;
                    }
                }
            }
        }
        Ok(())
    }

    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        if *view == ViewId::Panel(PanelId::from(MENU)) {
            return Some(self.menu_tree(cx));
        }
        match &self.details {
            Some(details) if *view == ViewId::Panel(details.panel.clone()) => {
                let rows = rows(cx, details);
                let line = details.line.clone().unwrap_or_default();
                let label = cx
                    .message("details-label", &[("line", Data::Text(line))])
                    .unwrap_or_default();
                Some(details_tree(&rows, details.copied, &label))
            }
            _ => self.headers.render(cx, view),
        }
    }

    /// A click on a row of the details, or on its button, copies its part.
    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        // A block's menu's item chosen; the pointer's moves over the
        // platform's menu tell hovers, which choose nothing.
        if event.view == ViewId::Panel(PanelId::from(MENU)) {
            if event.kind != UiEventKind::Click {
                return Ok(());
            }
            let Some((pane, command)) = self.menu else {
                return Ok(());
            };
            let Some(&name) = ACTIONS.iter().find(|&&name| name == event.key.0) else {
                return Ok(());
            };
            let _ = cx.close_panel(PanelId::from(MENU));
            return self.act_on_block(cx, pane, command, name);
        }
        // A context click on a header's pill opens its block's menu.
        if event.kind == UiEventKind::ContextMenu
            && let ViewId::Panel(id) = &event.view
            && let Some((pane, command)) = self.headers.shown_command(id)
        {
            let anchor = Anchor::ViewPointer {
                view: event.view.clone(),
            };
            return self.open_menu(cx, pane, command, anchor);
        }
        let Some(details) = &self.details else {
            return self.headers.on_ui_event(cx, event);
        };
        if event.view != ViewId::Panel(details.panel.clone()) {
            return self.headers.on_ui_event(cx, event);
        }
        let (UiEventKind::Click, Some(part)) = (&event.kind, Part::of(&event.key.0)) else {
            return Ok(());
        };
        let Some(text) = rows(cx, details)
            .into_iter()
            .find(|row| row.part == part)
            .and_then(|row| row.copied)
        else {
            return Ok(());
        };
        cx.set_clipboard_text(&text)?;
        let panel = details.panel.clone();
        if let Some(details) = &mut self.details {
            details.copied = Some(part);
        }
        cx.request_render(ViewId::Panel(panel))
    }

    /// A command applies where its block has what it takes: a line to
    /// copy, or a command that ended.
    fn applies(&mut self, cx: &mut Cx<'_>, name: &str, args: &Args) -> bool {
        cx.focused_pane()
            .is_some_and(|pane| applies_in(cx, pane, name, args))
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, args: Args) -> Result<(), Error> {
        let Some(pane) = cx.focused_pane() else {
            return Ok(());
        };
        self.act(cx, pane, name, &args)
    }
}

impl Blocks {
    /// Runs the command `name` of `args` in `pane`, as its call does in the
    /// focused pane; the commands of a command's output too, as the block's
    /// menu runs them in its own pane.
    fn act(&mut self, cx: &mut Cx<'_>, pane: PaneId, name: &str, args: &Args) -> Result<(), Error> {
        match name {
            COPY_COMMAND => {
                let Some(command) = block(cx, pane, args, false)? else {
                    return Ok(());
                };
                if let Some(line) = cx.command_line(pane, command.id)? {
                    cx.set_clipboard_text(&line)?;
                }
                Ok(())
            }
            COPY_BLOCK => {
                let selected = matches!(args.get(SELECTED), Some(Value::Boolean(true)));
                if selected && cx.selected_block(pane)?.is_none() {
                    return Ok(());
                }
                let Some(command) = block(cx, pane, args, true)? else {
                    return Ok(());
                };
                let line = cx.command_line(pane, command.id)?;
                let (columns, _) = cx.pane_grid(pane)?;
                // An output whose mark left the scrollback starts at the
                // pane's oldest row.
                let oldest = cx.viewport(pane)?.oldest;
                let held = ShellCommand {
                    output: command.output.or(Some((0, oldest))),
                    ..command
                };
                match output_span(&held, columns) {
                    Some(output) => {
                        let ((_, first), (_, last)) = output;
                        let rows = usize::try_from(last - first + 1)
                            .unwrap_or(0)
                            .min(MOST_OUTPUT_ROWS);
                        let id = cx.read_lines(pane, first, rows)?;
                        self.reading = Some(Reading {
                            id,
                            pane,
                            to: Destination::Copy { line, output },
                        });
                    }
                    // A command of no output: its line alone.
                    None => {
                        if let Some(line) = line {
                            cx.set_clipboard_text(&line)?;
                        }
                    }
                }
                Ok(())
            }
            SELECT_BLOCK => {
                let Some(command) = block(cx, pane, args, true)? else {
                    return Ok(());
                };
                let (columns, _) = cx.pane_grid(pane)?;
                let oldest = cx.viewport(pane)?.oldest;
                let Some(block) = block_span(&command, columns, oldest) else {
                    return Ok(());
                };
                // Its last row alone, whose end may hold a shell's mark of
                // a missing newline.
                let id = cx.read_lines(pane, block.1.1, 1)?;
                self.reading = Some(Reading {
                    id,
                    pane,
                    to: Destination::Select { block },
                });
                Ok(())
            }
            DETAILS => {
                let Some(command) = block(cx, pane, args, false)? else {
                    return Ok(());
                };
                self.open_details(cx, pane, command, args)
            }
            RERUN => {
                let Some(command) = block(cx, pane, args, false)? else {
                    return Ok(());
                };
                rerun(cx, pane, &command)
            }
            COPY_OUTPUT | SELECT_OUTPUT => {
                let Some(command) = block(cx, pane, args, true)? else {
                    return Ok(());
                };
                let (columns, _) = cx.pane_grid(pane)?;
                let Some(output) = output_span(&command, columns) else {
                    return Ok(());
                };
                let ((_, first), (_, last)) = output;
                // A selection reads its last row alone, whose end may hold
                // a shell's mark of a missing newline.
                let (from, rows, to) = if name == SELECT_OUTPUT {
                    (last, 1, Destination::Select { block: output })
                } else {
                    let rows = usize::try_from(last - first + 1)
                        .unwrap_or(0)
                        .min(MOST_OUTPUT_ROWS);
                    (first, rows, Destination::Copy { line: None, output })
                };
                let id = cx.read_lines(pane, from, rows)?;
                self.reading = Some(Reading { id, pane, to });
                Ok(())
            }
            SELECT_PREVIOUS => select_step(cx, pane, false),
            SELECT_NEXT => select_step(cx, pane, true),
            DESELECT => cx.select_block(pane, None),
            _ => Err(Error::new(
                Code::NotFound,
                format!("blocks has no command `{name}`"),
            )),
        }
    }

    /// Opens the menu of the block of `command`, of `pane`, at `anchor`, of
    /// its actions, in place of a menu that shows.
    fn open_menu(
        &mut self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        command: u64,
        anchor: Anchor,
    ) -> Result<(), Error> {
        self.menu = Some((pane, command));
        let _ = cx.close_panel(PanelId::from(MENU));
        cx.open_panel(
            PanelId::from(MENU),
            PanelOptions {
                anchor,
                role: PanelRole::Menu,
                close_outside: true,
                close_escape: true,
                takes_keys: false,
                close_typing: false,
            },
        )
    }

    /// The block's menu: its actions, each dimmed where it would do
    /// nothing to the block, of its command's titles.
    fn menu_tree(&self, cx: &mut Cx<'_>) -> Node {
        let args = self
            .menu
            .and_then(|(pane, command)| Some((pane, block_cell(cx, pane, command)?)));
        let mut items = Vec::new();
        for name in ACTIONS {
            if name == DETAILS {
                items.push(Node::separator());
            }
            let (message, english) = match name {
                COPY_OUTPUT => ("menu-copy-output".to_owned(), "Copy Command Output"),
                SELECT_OUTPUT => ("menu-select-output".to_owned(), "Select Command Output"),
                COPY_COMMAND => (title_message(name), "Copy Command"),
                COPY_BLOCK => (title_message(name), "Copy Command and Output"),
                SELECT_BLOCK => (title_message(name), "Select Block"),
                DETAILS => (title_message(name), "Block Details"),
                _ => (title_message(name), "Run Command Again"),
            };
            // The catalogs' title, or English's where they lack it.
            let title = cx
                .message(&message, &[])
                .ok()
                .filter(|text| !text.is_empty() && *text != message)
                .unwrap_or_else(|| english.to_owned());
            let applies = args
                .as_ref()
                .is_some_and(|(pane, args)| applies_in(cx, *pane, name, args));
            items.push(
                Node::new(NodeKind::Button(Button {
                    label: title,
                    disabled: !applies,
                    ..Button::default()
                }))
                .key(name),
            );
        }
        Node::container(items)
    }

    /// Runs `name` on the block of `command`, of `pane`, as its menu
    /// chose it: of the block's cell, its details at the pane's top.
    fn act_on_block(
        &mut self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        command: u64,
        name: &str,
    ) -> Result<(), Error> {
        let Some(args) = block_cell(cx, pane, command) else {
            return Ok(());
        };
        if name == DETAILS {
            let Some(shown) = block(cx, pane, &args, false)? else {
                return Ok(());
            };
            let anchor = Anchor::PaneCorner {
                pane,
                corner: Corner::Top,
            };
            return self.open_details_at(cx, pane, shown, anchor);
        }
        self.act(cx, pane, name, &args)
    }

    /// Opens the details of `command`, of `pane`, in a panel below the cell
    /// of `args`, or, of none, below the cursor while the view shows the
    /// screen, at the pane's top otherwise; in place of the details that
    /// show.
    fn open_details(
        &mut self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        command: ShellCommand,
        args: &Args,
    ) -> Result<(), Error> {
        let anchor = match cell_of(args) {
            Some((column, row)) => Anchor::Cell { pane, column, row },
            None => {
                let view = cx.viewport(pane)?;
                if view.at_screen() {
                    Anchor::Cursor(pane)
                } else {
                    Anchor::PaneCorner {
                        pane,
                        corner: Corner::Top,
                    }
                }
            }
        };
        self.open_details_at(cx, pane, command, anchor)
    }

    /// Opens the details of `command`, of `pane`, in a panel at `anchor`,
    /// in place of the details that show.
    fn open_details_at(
        &mut self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        command: ShellCommand,
        anchor: Anchor,
    ) -> Result<(), Error> {
        let line = cx.command_line(pane, command.id)?;
        let now = cx.now()?;
        if let Some(shown) = self.details.take() {
            cx.close_panel(shown.panel)?;
        }
        self.opened += 1;
        let panel = PanelId(format!("{DETAILS_PANEL}{}", self.opened));
        cx.open_panel(
            panel.clone(),
            PanelOptions {
                anchor,
                role: PanelRole::Dialog,
                close_outside: true,
                close_escape: true,
                takes_keys: false,
                close_typing: false,
            },
        )?;
        self.details = Some(Details {
            panel,
            pane,
            command,
            line,
            now,
            copied: None,
        });
        Ok(())
    }

    /// The details follow their command: its end shows in them as it comes.
    /// They go as their panel closes.
    fn follow_details(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        for event in events {
            let Some(details) = &self.details else {
                return Ok(());
            };
            match event {
                Event::PanelClosed(id) if *id == details.panel => self.details = None,
                Event::CommandEnded { pane, command, .. }
                    if *pane == details.pane && *command == details.command.id =>
                {
                    let (pane, panel) = (details.pane, details.panel.clone());
                    let Some(ended) = cx.shell_command(pane, *command)? else {
                        continue;
                    };
                    let now = cx.now()?;
                    if let Some(details) = &mut self.details {
                        details.command = ended;
                        details.now = now;
                    }
                    cx.request_render(ViewId::Panel(panel))?;
                }
                _ => {}
            }
        }
        Ok(())
    }
}

/// Runs `command`'s line again in `pane`, at the shell's prompt, while
/// the shell edits an empty command line there; a notice of why not
/// otherwise, of nothing sent: of a command of another machine, of a block
/// of no line, of a shell that is not at its prompt, as a command runs or
/// as `exec` put a program of no prompt's marks in its place, of a command
/// line that holds text, which the run would add to, and of a read-only
/// pane, which takes no input. The line of a command that may not be this
/// Mac's shell's, as one that a program's output forged, is pasted at the
/// prompt alone, of a notice, so that the user reads it before it runs:
/// of several lines, asked first where the shell would run each line as
/// it comes.
fn rerun(cx: &mut Cx<'_>, pane: PaneId, command: &ShellCommand) -> Result<(), Error> {
    let mut args = Vec::new();
    let mut title = "rerun-title";
    let why = if let Some(host) = &command.host {
        // A command of another machine, as of a shell over ssh, which this
        // Mac's shell would run in its place once that session ends.
        args.push(("host", Data::Text(shown_host(host))));
        "rerun-remote"
    } else {
        match cx.command_line(pane, command.id)? {
            None => "rerun-no-line",
            Some(line) => match cx.edited_line(pane)? {
                None if replaced_shell(cx, pane)? => "rerun-exec",
                // A command that may be another machine's, as a remote
                // shell's over ssh that tells no machine's name.
                None if command.remote => "rerun-remote-unnamed",
                None => "rerun-busy",
                Some(edited) if !edited.is_empty() => "rerun-typed",
                // A command whose marks this Mac's shell may not have made:
                // a nested shell's, a remote one's, or a program's output.
                Some(_) if command.remote => match cx.paste_asking(pane, &line) {
                    Ok(()) => {
                        title = "rerun-pasted-title";
                        "rerun-pasted"
                    }
                    Err(error) if error.message == host::read_only_pane(pane) => "rerun-read-only",
                    Err(error) => return Err(error),
                },
                Some(_) => match cx.run_line(pane, &line) {
                    Ok(()) => return Ok(()),
                    // The prompt went between the read and the run.
                    Err(error) if error.code == Code::Unavailable => "rerun-busy",
                    Err(error) if error.message == host::read_only_pane(pane) => "rerun-read-only",
                    Err(error) => return Err(error),
                },
            },
        }
    };
    let text = cx.message(why, &args)?;
    let title = cx.message(title, &[])?;
    match cx.notify(&text, NoticeLevel::Warning, Some(&title)) {
        // The notice of a second ago, of the same why, still shows.
        Err(error) if error.code == Code::Unavailable => Ok(()),
        done => done,
    }
}

/// Whether `pane`'s last command still runs and its line ran `exec`, which
/// puts a program in the shell's place: a shell that marks no prompt of
/// its own, as one of no integration, leaves that command running.
fn replaced_shell(cx: &mut Cx<'_>, pane: PaneId) -> Result<bool, Error> {
    let view = cx.viewport(pane)?;
    // A command that runs meets the screen's last rows.
    let last = cx
        .shell_commands(pane, view.screen.saturating_sub(RECENT_ROWS), i64::MAX / 2)?
        .into_iter()
        .max_by_key(|command| command.id);
    match last {
        Some(last) if started(&last) && last.end.is_none() => Ok(cx
            .command_line(pane, last.id)?
            .is_some_and(|line| runs_exec(&line))),
        _ => Ok(false),
    }
}

/// Whether the command line `line` runs `exec`: as the first word of one of
/// its commands, which a line break, `;`, `&` or `|` part, as `exec zsh` or
/// `cd /tmp && exec zsh`, and not an argument of another, as `docker exec`.
fn runs_exec(line: &str) -> bool {
    line.split(['\n', ';', '&', '|'])
        .any(|command| command.split_whitespace().next() == Some("exec"))
}

/// The most characters of a machine's name that a notice shows.
const MOST_HOST_SHOWN: usize = 64;

/// The machine's name `host`, as a shell told it, as a notice names it: of
/// no control character, its first [`MOST_HOST_SHOWN`] characters, and an
/// ellipsis past them.
fn shown_host(host: &str) -> String {
    let mut characters = host.chars().filter(|character| !character.is_control());
    let mut shown: String = characters.by_ref().take(MOST_HOST_SHOWN).collect();
    if characters.next().is_some() {
        shown.push('…');
    }
    shown
}

/// How the host draws the blocks, as `config` says: the gutter's bars along
/// them, their dividers, `dividers`, a failed block's tint, `failed-tint`,
/// the block's prompt rows pinned at the view's top, unless `header` asks
/// for the pill, and while a command runs, `header-while-running`, and a
/// blank row before each prompt, `spacing`, of the schema's defaults where
/// it says nothing.
fn looks_of(config: &Data) -> BlockLooks {
    let switch = |key: &str, default: bool| match config {
        Data::Map(config) => match config.get(key) {
            Some(Data::Boolean(on)) => *on,
            _ => default,
        },
        _ => default,
    };
    BlockLooks {
        bars: true,
        dividers: switch("dividers", true),
        failed_tint: switch("failed-tint", false),
        prompt_rows: !matches!(
            config,
            Data::Map(config) if matches!(config.get("header"), Some(Data::Text(header)) if header == "pill")
        ),
        spacing: switch("spacing", false),
        header_while_running: match config {
            Data::Map(config) => match config.get("header-while-running") {
                Some(Data::Text(mode)) if mode == "always" => HeaderWhileRunning::Always,
                Some(Data::Text(mode)) if mode == "never" => HeaderWhileRunning::Never,
                _ => HeaderWhileRunning::Auto,
            },
            _ => HeaderWhileRunning::Auto,
        },
    }
}

/// The cell that `args` names, of its `column` and `row`, if it names one.
fn cell_of(args: &Args) -> Option<(u16, i64)> {
    let column = match args.get("column") {
        Some(&Value::Integer(column)) => u16::try_from(column).ok()?,
        _ => return None,
    };
    match args.get("row") {
        Some(&Value::Integer(row)) if row >= 0 => Some((column, row)),
        _ => None,
    }
}

/// The rows of `details`: its line; its exit status, or that it runs; the
/// time of its start, its time of day of the local time zone, of its date
/// too where it is not today's; its duration, once it ended; and its
/// folder, of its machine where it is another one, as the shell told it.
fn rows(cx: &mut Cx<'_>, details: &Details) -> Vec<Row> {
    let mut text = |id: &str, args: &[(&str, Data)]| cx.message(id, args).unwrap_or_default();
    let command = &details.command;
    let mut rows = Vec::new();
    if let Some(line) = &details.line {
        rows.push(Row {
            part: Part::Line,
            name: text("details-line", &[]),
            shown: line.clone(),
            icon: None,
            copied: Some(line.clone()),
            copy: text("details-copy-line", &[]),
        });
    }
    let status = |status: i32| [("status", Data::Integer(i64::from(status)))];
    let (shown, icon, copied) = match (command.end, command.status) {
        (None, _) => (
            text("details-running", &[]),
            ("circle-filled", "gutter.running"),
            None,
        ),
        (Some(_), Some(0)) => (
            text("details-succeeded", &status(0)),
            ("check", "gutter.succeeded"),
            Some("0".to_owned()),
        ),
        (Some(_), Some(code)) => (
            text("details-failed", &status(code)),
            ("error", "gutter.failed"),
            Some(code.to_string()),
        ),
        (Some(_), None) => (
            text("details-ended", &[]),
            ("circle-filled", "gutter.succeeded"),
            None,
        ),
    };
    rows.push(Row {
        part: Part::Status,
        name: text("details-status", &[]),
        shown,
        icon: Some(icon),
        copied,
        copy: text("details-copy-status", &[]),
    });
    if let Some(started) = command.started {
        let shown = clock_time(details.now, started);
        rows.push(Row {
            part: Part::Started,
            name: text("details-started", &[]),
            shown: shown.clone(),
            icon: None,
            copied: Some(shown),
            copy: text("details-copy-started", &[]),
        });
    }
    if let (Some(started), Some(ended), Some(_)) = (command.started, command.ended, command.end) {
        let shown = duration(&mut text, ended.saturating_sub(started));
        rows.push(Row {
            part: Part::Duration,
            name: text("details-duration", &[]),
            shown: shown.clone(),
            icon: None,
            copied: Some(shown),
            copy: text("details-copy-duration", &[]),
        });
    }
    if let Some(folder) = &command.folder {
        let shown = match &command.host {
            Some(host) => format!("{host}:{folder}"),
            None => folder.clone(),
        };
        rows.push(Row {
            part: Part::Folder,
            name: text("details-folder", &[]),
            shown: shown.clone(),
            icon: None,
            copied: Some(shown),
            copy: text("details-copy-folder", &[]),
        });
    }
    rows
}

/// The local time of day of `time`, in milliseconds since 1970 in UTC, as
/// `24:00:00`, of `now`'s time zone, its date first, as `2026-11-19`, where
/// it is not `now`'s day.
fn clock_time(now: LocalTime, time: u64) -> String {
    let at = now.civil(time);
    let today = now.civil(now.time);
    let clock = format!("{:02}:{:02}:{:02}", at.hour, at.minute, at.second);
    if (at.year, at.month, at.day) == (today.year, today.month, today.day) {
        clock
    } else {
        format!("{:04}-{:02}-{:02} {clock}", at.year, at.month, at.day)
    }
}

/// A duration of `millis` milliseconds, as the catalogs write it: its
/// milliseconds below a second, its seconds and tenths below a minute, its
/// minutes and seconds below an hour, and its hours and minutes past it.
fn duration(text: &mut impl FnMut(&str, &[(&str, Data)]) -> String, millis: u64) -> String {
    let number = |value: u64| Data::Integer(i64::try_from(value).unwrap_or(i64::MAX));
    let seconds = millis / 1000;
    if millis < 1000 {
        text("details-milliseconds", &[("count", number(millis))])
    } else if seconds < 60 {
        let tenths = millis / 100;
        text(
            "details-seconds",
            &[
                ("whole", number(tenths / 10)),
                ("tenths", number(tenths % 10)),
            ],
        )
    } else if seconds < 3600 {
        text(
            "details-minutes",
            &[
                ("minutes", number(seconds / 60)),
                ("seconds", number(seconds % 60)),
            ],
        )
    } else {
        text(
            "details-hours",
            &[
                ("hours", number(seconds / 3600)),
                ("minutes", number(seconds % 3600 / 60)),
            ],
        )
    }
}

/// The details' panel of `rows`, which `label` names to accessibility: a
/// card of the command's line, in the terminal's font, of three lines at
/// most, above a hairline and the other parts' rows, each of its name, its
/// state's icon and its text, and of a button that copies it, as a click
/// on its row does, whose icon is a tick once it copied, as `copied` says.
fn details_tree(rows: &[Row], copied: Option<Part>, label: &str) -> Node {
    let copy_button = |row: &Row| {
        let done = copied == Some(row.part);
        Node::new(NodeKind::Button(Button {
            icon: if done { "check" } else { "copy" }.to_owned(),
            size: ControlSize::Small,
            ..Button::default()
        }))
        .key(format!("copy-{}", row.part.key()).as_str())
        .label(row.copy.as_str())
        .tooltip(row.copy.as_str())
    };
    let row_node = |row: &Row| {
        let line = row.part == Part::Line;
        let mut children = Vec::new();
        if !line {
            children.push(
                Node::text(row.name.as_str())
                    .layout(Layout {
                        width: Length::Points(NAME_WIDTH),
                        ..Layout::default()
                    })
                    .style(Style {
                        color: Some(Token::from("text.secondary")),
                        ..Style::default()
                    }),
            );
        }
        if let Some((icon, color)) = row.icon {
            children.push(Node::icon(icon).style(Style {
                color: Some(Token::from(color)),
                ..Style::default()
            }));
        }
        // Of no least width, so that the layout shrinks it within the card,
        // which the host's ellipsis cuts.
        children.push(
            Node::text(row.shown.as_str())
                .layout(Layout {
                    grow: 1.0,
                    min_width: Length::Points(0.0),
                    lines: line.then_some(LINE_LINES),
                    ..Layout::default()
                })
                .style(Style {
                    font_family: line.then_some(FontFamily::Terminal),
                    ..Style::default()
                }),
        );
        let copies = row.copied.is_some();
        if copies {
            children.push(copy_button(row));
        }
        let node = Node::container(children)
            .layout(Layout {
                direction: Direction::Row,
                gap: 6.0,
                align: if line { Align::Start } else { Align::Center },
                padding: Edges {
                    top: 3.0,
                    right: 4.0,
                    bottom: 3.0,
                    left: 6.0,
                },
                ..Layout::default()
            })
            .style(Style {
                radius: 6.0,
                pointer: copies.then_some(PointerShape::PointingHand),
                hover: copies.then(|| Hover {
                    background: Some(Token::from("button.hover.bg")),
                    ..Hover::default()
                }),
                ..Style::default()
            });
        if copies {
            node.key(row.part.key())
        } else {
            node
        }
    };
    let mut children = Vec::new();
    for row in rows {
        children.push(row_node(row));
        if row.part == Part::Line {
            children.push(
                Node::container(Vec::new())
                    .layout(Layout {
                        height: Length::Points(1.0),
                        ..Layout::default()
                    })
                    .style(Style {
                        background: Some(Token::from("separator")),
                        ..Style::default()
                    }),
            );
        }
    }
    Node::container(children)
        .key("details")
        .role(Role::Group)
        .label(label)
        .layout(Layout {
            direction: Direction::Column,
            gap: 4.0,
            width: Length::Points(DETAILS_WIDTH),
            padding: Edges::all(8.0),
            ..Layout::default()
        })
        .style(Style {
            background: Some(Token::from("panel.bg")),
            border: Some(Border {
                color: Token::from("panel.border"),
                width: 1.0,
            }),
            radius: 10.0,
            shadow: Some(Shadow::default()),
            ..Style::default()
        })
}

/// Whether the command `name` of `args` would do something in `pane`:
/// its block has what it takes, a line to copy, a command that ended, or
/// an output of some rows.
fn applies_in(cx: &mut Cx<'_>, pane: PaneId, name: &str, args: &Args) -> bool {
    match name {
        COPY_COMMAND => block(cx, pane, args, false)
            .ok()
            .flatten()
            .and_then(|command| cx.command_line(pane, command.id).ok().flatten())
            .is_some(),
        COPY_BLOCK | SELECT_BLOCK => block(cx, pane, args, true).ok().flatten().is_some(),
        COPY_OUTPUT | SELECT_OUTPUT => {
            let Ok((columns, _)) = cx.pane_grid(pane) else {
                return false;
            };
            block(cx, pane, args, true)
                .ok()
                .flatten()
                .is_some_and(|command| output_span(&command, columns).is_some())
        }
        DETAILS | RERUN => block(cx, pane, args, false).ok().flatten().is_some(),
        DESELECT => cx.selected_block(pane).ok().flatten().is_some(),
        _ => true,
    }
}

/// The message of the plugin's catalogs that titles its command `name`.
fn title_message(name: &str) -> String {
    format!("command-{}", name.replace('.', "-"))
}

/// The arguments of a cell of the block of `command`, of `pane`, its
/// prompt's or, of none, its first mark's, if the pane keeps it.
fn block_cell(cx: &mut Cx<'_>, pane: PaneId, command: u64) -> Option<Args> {
    let shown = cx.shell_command(pane, command).ok().flatten()?;
    let (_, row) = shown.prompt.or(shown.input).or(shown.output)?;
    Some(Args::from([
        ("column".to_owned(), Value::Integer(0)),
        ("row".to_owned(), Value::Integer(row)),
    ]))
}

/// The block that `args` names in `pane`: of the command whose block holds
/// the cell of its `column` and `row`, or, of none, the last command's,
/// each of an output's mark, as a command that started, and of an end too
/// if `ended`; none on the alternate screen, as vim's or less's, which
/// hides the commands' rows, nor of a pane whose shell marks none.
fn block(
    cx: &mut Cx<'_>,
    pane: PaneId,
    args: &Args,
    ended: bool,
) -> Result<Option<ShellCommand>, Error> {
    let number = |name: &str| match args.get(name) {
        Some(&Value::Integer(value)) if value >= 0 => Some(value),
        _ => None,
    };
    let view = cx.viewport(pane)?;
    if view.alternate {
        return Ok(None);
    }
    let takes = |command: &ShellCommand| started(command) && (!ended || command.end.is_some());
    if let Some(row) = number("column").and(number("row")) {
        return Ok(cx.command_at(pane, row)?.filter(takes));
    }
    if let Some(selected) = cx.selected_block(pane)? {
        return Ok(Some(selected).filter(takes));
    }
    // The recent commands first, as the menus ask at each look.
    let recent = cx.shell_commands(pane, view.screen.saturating_sub(RECENT_ROWS), i64::MAX / 2)?;
    if let Some(found) = recent.into_iter().rev().find(takes) {
        return Ok(Some(found));
    }
    let commands = cx.shell_commands(pane, i64::MIN / 2, i64::MAX / 2)?;
    Ok(commands.into_iter().rev().find(takes))
}

/// Selects the block of `pane` whose rows hold the row numbered `row`, as a
/// click there selects it: of a command that ended, or none, as at the
/// prompt where one types, in a command that runs, as a click that gives a
/// remote shell or a REPL the keyboard, past an end or above the first
/// command; none on the alternate screen, which hides the commands' rows.
fn select_clicked(cx: &mut Cx<'_>, pane: PaneId, row: i64) -> Result<(), Error> {
    if cx.viewport(pane)?.alternate {
        return Ok(());
    }
    let command = cx
        .command_at(pane, row)?
        .filter(|command| started(command) && command.end.is_some());
    cx.select_block(pane, command.map(|command| command.id))
}

/// Selects the block after the selected one, `forward`, or before it, and
/// takes the view to its first row; past the last, none, and the view to
/// the screen. Of none selected: before, the last block while the view
/// shows the screen, as the prompt where the user types follows it, else
/// the block of the prompt before the view's top, as the prompts' jumps
/// go; after, the block of the prompt after the view's top, else the
/// screen.
fn select_step(cx: &mut Cx<'_>, pane: PaneId, forward: bool) -> Result<(), Error> {
    let view = cx.viewport(pane)?;
    if view.alternate {
        return Ok(());
    }
    // The newest command, whose first row bounds a walk forward.
    let Some(newest) = cx
        .shell_commands(pane, view.screen, i64::MAX / 2)?
        .last()
        .and_then(first_row)
    else {
        return Ok(());
    };
    // From the command `from`, whose block starts at `row`, or of none from
    // the row, to the next command that the pane keeps that `takes` takes:
    // one read a command, past the lines of no command, whatever the ids
    // between them, which every prompt drawn again takes.
    let walk = |cx: &mut Cx<'_>,
                from: Option<&ShellCommand>,
                row: i64,
                takes: &dyn Fn(&ShellCommand) -> bool|
     -> Result<Option<ShellCommand>, Error> {
        let (mut from, mut row) = (from.map(|command| command.id), row);
        loop {
            let Some(command) = neighbor(cx, pane, (from, row), forward, newest)? else {
                return Ok(None);
            };
            if takes(&command) {
                return Ok(Some(command));
            }
            let Some(next) = first_row(&command) else {
                return Ok(None);
            };
            (from, row) = (Some(command.id), next);
        }
    };
    let found = match cx.selected_block(pane)? {
        Some(selected) => {
            let row = first_row(&selected).unwrap_or(view.oldest);
            walk(cx, Some(&selected), row, &started)?
        }
        None => {
            // The command whose block holds the view's top row: before it,
            // its own if its prompt is above the top; after it, the next.
            let top = cx.shell_commands(pane, view.top, view.top + 1)?;
            let at = top.first().cloned();
            let above =
                |command: &ShellCommand| first_row(command).is_some_and(|row| row < view.top);
            let below =
                |command: &ShellCommand| first_row(command).is_some_and(|row| row > view.top);
            match (at, forward) {
                (_, false) if view.at_screen() => walk(cx, None, i64::MAX / 2, &started)?,
                (Some(at), false) if above(&at) && started(&at) => Some(at),
                (Some(at), false) => {
                    let row = first_row(&at).unwrap_or(view.top);
                    walk(cx, Some(&at), row, &|command| {
                        started(command) && above(command)
                    })?
                }
                (Some(at), true) => {
                    let row = first_row(&at).unwrap_or(view.top);
                    walk(cx, Some(&at), row, &|command| {
                        started(command) && below(command)
                    })?
                }
                (None, false) => None,
                // The view's top above the first prompt, as a login's line.
                (None, true) => walk(cx, None, view.top, &|command| {
                    started(command) && below(command)
                })?,
            }
        }
    };
    match found {
        Some(command) => {
            cx.select_block(pane, Some(command.id))?;
            if let Some(row) = first_row(&command) {
                cx.scroll(pane, Scroll::Row(row))?;
            }
            Ok(())
        }
        // Past the last block, back to the prompt where the user types.
        None if forward => {
            cx.select_block(pane, None)?;
            cx.scroll(pane, Scroll::Bottom)
        }
        None => Ok(()),
    }
}

/// The command that `pane` keeps right before or after, `forward`, the
/// command of the id `from`, whose block starts at the row `row`, or, of
/// none, before or after that row, by their first rows: before, of a read
/// of the commands that meet the row before it, the last whose first row
/// is at it or above; after, of reads of a window that doubles from the
/// row up to the newest command's first row, `newest`.
fn neighbor(
    cx: &mut Cx<'_>,
    pane: PaneId,
    (from, row): (Option<u64>, i64),
    forward: bool,
    newest: i64,
) -> Result<Option<ShellCommand>, Error> {
    if !forward {
        let found = cx.shell_commands(pane, row.saturating_sub(1), row)?;
        return Ok(found
            .into_iter()
            .rev()
            .find(|command| from.is_none_or(|id| command.id < id)));
    }
    let mut height: i64 = 64;
    loop {
        let to = row.saturating_add(height);
        let found = cx
            .shell_commands(pane, row, to)?
            .into_iter()
            .find(|command| match from {
                Some(id) => command.id > id,
                None => first_row(command).is_some_and(|first| first > row),
            });
        if found.is_some() || to > newest {
            return Ok(found);
        }
        height = height.saturating_mul(2);
    }
}

/// The first row of `command`'s block that the pane holds: its prompt's, or
/// its first mark's.
fn first_row(command: &ShellCommand) -> Option<i64> {
    command
        .prompt
        .or(command.input)
        .or(command.output)
        .or(command.end)
        .map(|(_, row)| row)
}

/// Whether `command` started: of its output's mark, or of no mark before
/// its end that the pane holds, as its output's mark left the scrollback
/// with them.
fn started(command: &ShellCommand) -> bool {
    command.output.is_some()
        || (command.prompt.is_none() && command.input.is_none() && command.end.is_some())
}

/// The first and the last cells of `command`'s block, of a grid of
/// `columns`, whose oldest row is `oldest`: from its prompt, or its first
/// mark that the pane holds, or the oldest row of a block whose marks before
/// its end left, to the cell before its end's; none of a command that has
/// not ended.
fn block_span(command: &ShellCommand, columns: u16, oldest: i64) -> Option<Span> {
    let first = command
        .prompt
        .or(command.input)
        .or(command.output)
        .unwrap_or((0, oldest));
    let (end_column, end_row) = command.end?;
    let last = if end_column == 0 {
        (columns.saturating_sub(1), end_row - 1)
    } else {
        (end_column - 1, end_row)
    };
    (last.1 > first.1 || (last.1 == first.1 && last.0 >= first.0)).then_some((first, last))
}

/// A block's text: its command's `line`, if it has one, and its `output`,
/// if it has some, a line apart.
fn joined(line: Option<&str>, output: &str) -> String {
    match (line, output.is_empty()) {
        (Some(line), false) => format!("{line}\n{output}"),
        (Some(line), true) => line.to_owned(),
        (None, _) => output.to_owned(),
    }
}

#[cfg(test)]
mod tests;
