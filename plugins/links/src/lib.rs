//! Built-in plugin that opens links with a click of the mouse.
//!
//! Its command, which the system's keymap binds to ⌘-click, opens the OSC 8
//! link at the cell that the click was on; else the URL, or the path, that the cell's line holds
//! around it, a relative path from the working directory of the program in
//! the pane's foreground. A file opens in its application, a directory in
//! the file manager. Its other commands of a cell, which the pane's context
//! menu lists, copy what would open, show it in the system's preview, which
//! a force click and a key do too, and open a window or a tab in the folder
//! of the path there. Its hints label what the focused pane shows
//! that the keyboard may pick, URLs, paths, a path's line, hashes of git's
//! and IP addresses, of one or two letters each, the shortest for those
//! nearest the cursor, which the letters typed pick and Escape leaves.
//! Its smart selection, which the system's keymap binds to four clicks,
//! selects what the cell is part of, whole: a link's text, a URL, a path and
//! its line, a mail or an IP address, a hash, a match of the config's
//! patterns, or the text between quotes. It depends on the plugin SDK, and
//! on `regex-automata` for the patterns of the config.

#![forbid(unsafe_code)]

mod hints;
mod scan;
mod smart;

use lokyr_plugin_sdk::command::{
    Args, Capability, Category, Code, Command, Error, Kind, Param, Value,
};
use lokyr_plugin_sdk::host::{
    DecorationLook, LONGEST_NOTICE, MOST_REACH, NoticeLevel, OPEN_SCHEMES, PaneId, Underline,
    file_host, is_previewed, scheme_opens, url_scheme,
};
use lokyr_plugin_sdk::message::Data;
use lokyr_plugin_sdk::message::{Event, POINTER};
use lokyr_plugin_sdk::plugin::{Cx, Plugin};
use lokyr_plugin_sdk::ui::{Anchor, Corner, PanelId, PanelOptions, Role, UiEvent, ViewId};
use lokyr_plugin_sdk::view::{Edges, Layout, Length, Node, Style, Token, UiEventKind};
use regex_automata::meta::Regex;

pub use scan::{Found, Place, find};

lokyr_plugin_sdk::export_plugin!(Links);

/// Opens the link at the cell of its `column` and `row`, the row's number,
/// in the focused pane.
const OPEN: &str = "links.open";
/// Copies what [`OPEN`] would open at the cell: the link, the URL, or the
/// path from its folder.
const COPY: &str = "links.copy";
/// Opens a window whose shell starts in the folder of the path at the
/// cell, or in the folder that holds its file.
const NEW_WINDOW: &str = "links.new-window";
/// Opens a tab after the others, as [`NEW_WINDOW`] does a window.
const NEW_TAB: &str = "links.new-tab";
/// Labels what the focused pane shows that the keyboard may pick, which
/// the letters typed pick, to do its `action`: open, copy, type or select.
const HINTS: &str = "links.hints";
/// Moves the hints' action by its `delta` through open, copy, type and
/// select, around, while the hints show.
const HINTS_ACTION: &str = "links.hints-action";

/// Shows the file or the folder of the path at the cell in the file
/// manager, selected.
const REVEAL: &str = "links.reveal";
/// Shows the file, the folder or the page at the cell in the system's
/// preview; of none, as a key gives it over another pane, at the pointer's
/// while Command is held.
const QUICK_LOOK: &str = "links.quick-look";
/// Selects what the cell of its `column` and `row` is part of, in the
/// focused pane.
const SMART_SELECT: &str = "links.smart-select";

/// The panel of the hints, whose field takes the letters typed, and its
/// field's key.
const HINTS_PANEL: &str = "hints";
const HINTS_FIELD: &str = "letters";

/// The most hints that a screen shows, the nearest the cursor's first.
const MOST_HINTS: usize = 26 * 26;

/// The rows before the clicked one and after it that the read of its line
/// takes: a URL or a path of thousands of characters, and no more of a line
/// of many rows.
const REACH: usize = 32;

/// The plugin's catalogs, of its command's title.
static CATALOGS: [(&str, &str); 2] = [
    ("en", include_str!("../locales/en/links.ftl")),
    ("it", include_str!("../locales/it/links.ftl")),
];

/// The English of the messages that the plugin shows, where the host gives
/// none, as English's catalog has them.
const ENGLISH: [(&str, &str); 14] = [
    ("hints-placeholder", "Type a hint"),
    ("hints-action-open", "Open"),
    ("hints-action-copy", "Copy"),
    ("hints-action-type", "Type"),
    ("hints-action-select", "Select"),
    (
        "hints-pattern-refused",
        "The hint `{ $name }` has a pattern that doesn't read: { $error }",
    ),
    (
        "hints-url-refused",
        "The hint `{ $name }` has a URL that doesn't open, `{ $url }`: only { $schemes } URLs open",
    ),
    (
        "hints-alphabet-refused",
        "The hints' alphabet `{ $alphabet }` isn't lowercase letters and digits, each once: the hints keep the default",
    ),
    (
        "smart-pattern-refused",
        "The smart selection `{ $name }` has a pattern that doesn't read: { $error }",
    ),
    (
        "smart-url-refused",
        "The smart selection `{ $name }` has a URL that doesn't open, `{ $url }`: only { $schemes } URLs open",
    ),
    (
        "hints-pick-failed",
        "Couldn't use the hint `{ $hint }`: { $error }",
    ),
    (
        "path-elsewhere",
        "`{ $path }` is on { $host }, not on this Mac. A file's line opens there in an editor \
         that reaches it over ssh, such as VS Code, when `[links] editor` names it",
    ),
    (
        "quick-look-elsewhere",
        "`{ $path }` is on { $host }, not on this Mac: Quick Look shows this Mac's files alone",
    ),
    (
        "quick-look-nothing",
        "No link or path under the pointer. Point at one, then use Quick Look's shortcut",
    ),
];

/// The capabilities of the hints' commands: their reads of the screen and
/// of the folder, their labels and their panel, and what a pick does.
fn hints_capabilities() -> Vec<Capability> {
    vec![
        Capability::TerminalRead,
        Capability::ProcessRead,
        Capability::Decorate,
        Capability::PaneView,
        Capability::Open,
        Capability::ClipboardWrite,
        Capability::PtyWrite,
    ]
}

/// How a link under the pointer looks while Command is held: underlined,
/// in its text's color, with the pointing hand over it.
const UNDERLINED: DecorationLook = DecorationLook {
    underline: Some(Underline::Single),
    underline_color: None,
    background: None,
    pointing: true,
    label: None,
};

/// The most cells around the pointer's that an OSC 8 link's underline
/// takes, so that a link of many cells costs no more.
const MOST_LINK_CELLS: usize = 512;

/// The cells of a link's text, its first and its last, each by its column
/// and its row's number.
type Span = ((u16, i64), (u16, i64));

/// What a click could open: its target, the cells of its text where the
/// line holds it, and the line and the column after a path.
type Candidate = (String, Option<Span>, Option<Place>);

/// The plugin of the links, and the link that it underlines, while
/// Command is held over it: its pane, its cells and its decoration; the
/// cell under the pointer meanwhile; the hints that it shows; and the
/// patterns of its config, of the hints and
/// of the smart selection.
///
/// A call that fails loses its writes, and the plugin's state stays as the
/// call found it: each call changes the state last, once nothing more can
/// fail.
#[derive(Debug, Default)]
pub struct Links {
    underlined: Option<(PaneId, Span, u64)>,
    /// The pane and the cell under the pointer while Command is held, as the
    /// host tells every move of it alone meanwhile.
    pointed: Option<(PaneId, (u16, i64))>,
    hints: Option<Shown>,
    /// The closes of the hints' panel that the plugin made itself, whose
    /// events it skips, as the hints that show then are new ones.
    closing: usize,
    patterns: Vec<hints::Pattern>,
    smart: Vec<hints::Pattern>,
    /// The letters of the labels, of the config's `alphabet`; the
    /// default's of none.
    alphabet: Option<String>,
    /// The notice of the config's problems last shown, which a change of
    /// the config shows again only when they change.
    told: Option<String>,
}

/// The hints that a pane shows: the pane, each hint, what a pick does, and
/// the revision of the letters typed in their field.
#[derive(Debug)]
struct Shown {
    pane: PaneId,
    hints: Vec<Hint>,
    action: Action,
    revision: u64,
}

/// A hint that a pane shows: its label, its cells, its text, what it
/// opens, and its decoration while it shows.
#[derive(Debug)]
struct Hint {
    label: String,
    span: Span,
    text: String,
    opens: Opens,
    decoration: Option<u64>,
}

/// What a hint opens: a URL, of a pattern's template too, a path that is
/// there and its place, or a file of another machine at its place, by its
/// absolute path there, which the editor opens over ssh; nothing, as a
/// hash or an address, which its opening copies.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Opens {
    Url(String),
    Path(String, Option<Place>),
    Remote(String, Place),
    Nothing,
}

/// What a hint's pick does: opens it, as a ⌘-click; copies its text;
/// types it into the pane, as the keyboard would; or selects it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Action {
    #[default]
    Open,
    Copy,
    Type,
    Select,
}

impl Action {
    /// The actions, in the order that the hints' action moves through.
    const ALL: [Self; 4] = [Self::Open, Self::Copy, Self::Type, Self::Select];

    /// Its name, as `links.hints`' `action` gives it.
    fn name(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Copy => "copy",
            Self::Type => "type",
            Self::Select => "select",
        }
    }

    /// The action of `name`, if it is one's.
    fn of(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|action| action.name() == name)
    }

    /// Its title's message.
    fn title(self) -> &'static str {
        match self {
            Self::Open => "hints-action-open",
            Self::Copy => "hints-action-copy",
            Self::Type => "hints-action-type",
            Self::Select => "hints-action-select",
        }
    }

    /// The action `delta` places from it, around.
    fn moved(self, delta: i64) -> Self {
        let count = Self::ALL.len() as i64;
        let at = Self::ALL
            .iter()
            .position(|&action| action == self)
            .unwrap_or(0) as i64;
        Self::ALL[(at + delta).rem_euclid(count) as usize]
    }
}

impl Plugin for Links {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let param = |name: &str| Param {
            name: name.to_owned(),
            kind: Kind::Integer,
            default: None,
        };
        let reads = [Capability::TerminalRead, Capability::ProcessRead];
        let commands = [
            (OPEN, "Open Link", Category::View, Some(Capability::Open)),
            (
                COPY,
                "Copy Link Address",
                Category::Clipboard,
                Some(Capability::ClipboardWrite),
            ),
            (
                SMART_SELECT,
                "Make Smart Selection",
                Category::Edit,
                Some(Capability::PaneView),
            ),
            // A page loads with no question: the user's own keys and menus,
            // and a plugin that runs commands as the user does, alone.
            (
                QUICK_LOOK,
                "Quick Look",
                Category::View,
                Some(Capability::UserCommands),
            ),
            (
                REVEAL,
                "Show in Finder",
                Category::View,
                Some(Capability::Open),
            ),
            (NEW_WINDOW, "New Window at Folder", Category::Windows, None),
            (NEW_TAB, "New Tab at Folder", Category::Tabs, None),
        ];
        for (name, title, category, capability) in commands {
            cx.register_command(Command {
                name: name.to_owned(),
                title: title.to_owned(),
                category,
                capabilities: reads.iter().cloned().chain(capability).collect(),
                params: vec![param("column"), param("row")],
                when: None,
            })?;
        }
        cx.register_command(Command {
            name: HINTS.to_owned(),
            title: "Show Hints".to_owned(),
            category: Category::View,
            capabilities: hints_capabilities(),
            params: vec![Param {
                name: "action".to_owned(),
                kind: Kind::String,
                default: Some(Value::String(Action::Open.name().to_owned())),
            }],
            when: None,
        })?;
        // Of a delta that the keys give, so that no menu lists it; of the
        // hints' capabilities, as the action that it moves picks with them.
        cx.register_command(Command {
            name: HINTS_ACTION.to_owned(),
            title: "Next Hint Action".to_owned(),
            category: Category::View,
            capabilities: hints_capabilities(),
            params: vec![param("delta")],
            when: None,
        })?;
        self.configure(cx);
        cx.subscribe(&[POINTER])
    }

    fn config_schema(&self) -> Option<std::borrow::Cow<'static, str>> {
        Some(include_str!("../links.schema.json").into())
    }

    fn catalogs(&self) -> lokyr_plugin_sdk::plugin::Catalogs {
        lokyr_plugin_sdk::plugin::built_in(&CATALOGS)
    }

    /// The pointer over a link that opens, with Command held, underlines
    /// it, as long as both stay; the underline goes as either does.
    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        // The hints' panel closed, of Escape or a click away: they go. The
        // closes that the plugin made come first, of the hints before.
        let closed = events
            .iter()
            .filter(
                |event| matches!(event, Event::PanelClosed(id) if *id == PanelId::from(HINTS_PANEL)),
            )
            .count();
        let skipped = closed.min(self.closing);
        self.closing -= skipped;
        if closed > skipped {
            self.end_hints(cx);
        }
        if events
            .iter()
            .any(|event| matches!(event, Event::ConfigChanged))
        {
            self.configure(cx);
        }
        let Some((pane, at, mods)) = events.iter().rev().find_map(|event| match event {
            Event::Pointer { pane, at, mods } => Some((*pane, *at, *mods)),
            _ => None,
        }) else {
            return Ok(());
        };
        self.pointed = at.filter(|_| mods.command).map(|at| (pane, at));
        let wanted = match at {
            Some(at) if mods.command => self.hovered(cx, pane, at)?.map(|span| (pane, span)),
            _ => None,
        };
        if self.underlined.map(|(pane, span, _)| (pane, span)) == wanted {
            return Ok(());
        }
        if let Some((pane, _, id)) = self.underlined.take() {
            // A pane that closed took its decorations.
            let _ = cx.undecorate(pane, id);
        }
        if let Some((pane, (from, to))) = wanted {
            let id = cx.decorate(pane, from, to, UNDERLINED)?;
            self.underlined = Some((pane, (from, to), id));
        }
        Ok(())
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, args: Args) -> Result<(), Error> {
        match name {
            // A path's line opens in the editor at it.
            OPEN => match self.aimed(cx, &args)? {
                Aimed::Opens(target, Some(place)) => cx.open_at(&target, place.line, place.column),
                Aimed::Opens(target, None) => cx.open(&target),
                // A file's line of another machine's opens there, in an
                // editor that reaches it over ssh.
                Aimed::Remote(pane, path, place) => {
                    cx.open_remote_at(pane, &path, place.line, place.column)
                }
                // A path of another machine's that opens nothing: told.
                Aimed::Elsewhere(path, host) => {
                    let text = message(cx, "path-elsewhere", &[("path", &path), ("host", &host)]);
                    let _ = cx.notify(&notice_text(&text), NoticeLevel::Info, None);
                    Ok(())
                }
                Aimed::Nothing => Ok(()),
            },
            COPY => match self.opening(cx, &args)? {
                Some(target) => cx.set_clipboard_text(&target),
                None => Ok(()),
            },
            NEW_WINDOW => match self.local(cx, &args)? {
                Some(folder) => cx.open_window_in(&folder),
                None => Ok(()),
            },
            NEW_TAB => {
                let (Some(folder), Some(window)) = (self.local(cx, &args)?, cx.focused_window())
                else {
                    return Ok(());
                };
                let (tab, _) = cx.new_tab_in(window, None, &folder)?;
                cx.activate_tab(tab)
            }
            SMART_SELECT => match self.around(cx, &args)? {
                Some((pane, (first, last))) => cx.select_cells(pane, first, last),
                None => Ok(()),
            },
            REVEAL => match self.local(cx, &args)? {
                Some(path) => cx.reveal_file(&path),
                None => Ok(()),
            },
            QUICK_LOOK => {
                let told = match self.previewed(cx, &args)? {
                    Previewed::Shows(target) => return cx.quick_look(&target),
                    Previewed::Elsewhere(path, host) => message(
                        cx,
                        "quick-look-elsewhere",
                        &[("path", &path), ("host", &host)],
                    ),
                    Previewed::Nothing => message(cx, "quick-look-nothing", &[]),
                };
                let _ = cx.notify(&notice_text(&told), NoticeLevel::Info, None);
                Ok(())
            }
            HINTS => {
                let action = match args.get("action") {
                    Some(Value::String(name)) => Action::of(name).ok_or_else(|| {
                        Error::new(
                            Code::Failed,
                            format!("`{name}` is not a hints' action: open, copy, type or select"),
                        )
                    })?,
                    _ => Action::Open,
                };
                self.show_hints(cx, action)
            }
            HINTS_ACTION => {
                let Some(shown) = &mut self.hints else {
                    return Ok(());
                };
                let delta = match args.get("delta") {
                    Some(&Value::Integer(delta)) => delta,
                    _ => 1,
                };
                shown.action = shown.action.moved(delta);
                cx.request_render(ViewId::Panel(PanelId::from(HINTS_PANEL)))
            }
            _ => Err(Error::new(
                Code::NotFound,
                format!("links has no command `{name}`"),
            )),
        }
    }

    /// Whether the cell holds a link, a URL or a path that is there, or a
    /// match that opens a URL, which opening and its copy take; a path
    /// there, of a folder or of a file, which the file manager shows and a
    /// window or a tab opens in; what the preview shows; and what the smart
    /// selection takes.
    fn applies(&mut self, cx: &mut Cx<'_>, name: &str, args: &Args) -> bool {
        match name {
            OPEN => match self.aimed(cx, args) {
                Ok(Aimed::Opens(target, _)) => cx.opens(&target).unwrap_or(false),
                Ok(Aimed::Remote(..)) => true,
                _ => false,
            },
            COPY => self.opening(cx, args).ok().flatten().is_some(),
            REVEAL | NEW_WINDOW | NEW_TAB => self.local(cx, args).ok().flatten().is_some(),
            QUICK_LOOK => matches!(self.previewed(cx, args), Ok(Previewed::Shows(_))),
            SMART_SELECT => self.around(cx, args).ok().flatten().is_some(),
            HINTS => cx.focused_pane().is_some(),
            HINTS_ACTION => self.hints.is_some(),
            _ => false,
        }
    }

    /// The hints' panel: a field of the letters typed, small, at the pane's
    /// bottom right.
    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        if *view != ViewId::Panel(PanelId::from(HINTS_PANEL)) || self.hints.is_none() {
            return None;
        }
        let action = self
            .hints
            .as_ref()
            .map_or(Action::Open, |shown| shown.action);
        let placeholder = message(cx, "hints-placeholder", &[]);
        let title = format!("{} ▸", message(cx, action.title(), &[]));
        Some(
            Node::container(vec![
                Node::text(title.as_str()).key("action"),
                Node::field(placeholder.as_str())
                    .key(HINTS_FIELD)
                    .layout(Layout {
                        width: Length::Points(140.0),
                        ..Layout::default()
                    }),
            ])
            .layout(Layout {
                gap: 6.0,
                align: lokyr_plugin_sdk::view::Align::Center,
                padding: Edges::all(6.0),
                ..Layout::default()
            })
            .style(Style {
                background: Some(Token::from("panel.bg")),
                radius: 8.0,
                ..Style::default()
            }),
        )
    }

    /// The letters typed pick the hint of their label, or narrow the labels
    /// to those that start with them.
    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        if event.view != ViewId::Panel(PanelId::from(HINTS_PANEL)) || event.key.0 != HINTS_FIELD {
            return Ok(());
        }
        match &event.kind {
            UiEventKind::InputChanged { text, revision } => self.typed(cx, text, *revision),
            _ => Ok(()),
        }
    }
}

impl Links {
    /// Shows the hints of the focused pane: what its view shows that the
    /// keyboard may pick, labeled, the shortest labels for the hints
    /// nearest the cursor; and the panel of the letters typed. Of none,
    /// nothing.
    fn show_hints(&mut self, cx: &mut Cx<'_>, action: Action) -> Result<(), Error> {
        // Shown already, of their panel open: shown anew, of the screen and
        // the config of now, in the same panel where the pane is the same,
        // as a panel of an id open is none to open again, which would fail
        // the call and drop its writes. The hints of before stay the
        // plugin's until nothing more can fail, so that a failed call,
        // whose writes go, leaves them as they show.
        let pane = cx.focused_pane();
        let found = match pane {
            Some(pane) => screen_hints(cx, pane, &self.patterns)?,
            None => Vec::new(),
        };
        let open = self
            .hints
            .as_ref()
            .map(|shown| (shown.pane, shown.revision));
        if let Some(shown) = &self.hints {
            for id in shown.hints.iter().filter_map(|hint| hint.decoration) {
                // A pane that closed took its decorations.
                let _ = cx.undecorate(shown.pane, id);
            }
        }
        let (Some(pane), false) = (pane, found.is_empty()) else {
            if open.is_some() {
                cx.close_panel(HINTS_PANEL)?;
                self.closing += 1;
            }
            self.hints = None;
            return Ok(());
        };
        let alphabet = self.alphabet.as_deref().unwrap_or(hints::ALPHABET);
        let labels = hints::labels(found.len(), alphabet);
        let mut shown = Shown {
            pane,
            hints: Vec::new(),
            action,
            revision: 0,
        };
        for ((span, text, opens), label) in found.into_iter().zip(labels) {
            let decoration = cx.decorate(pane, span.0, span.1, hint_look(&label))?;
            shown.hints.push(Hint {
                label,
                span,
                text,
                opens,
                decoration: Some(decoration),
            });
        }
        let panel = ViewId::Panel(PanelId::from(HINTS_PANEL));
        let mut closed = 0;
        match open {
            Some((shown_in, revision)) if shown_in == pane => {
                shown.revision = revision;
                cx.set_text(panel.clone(), HINTS_FIELD, "", revision)?;
                cx.request_render(panel.clone())?;
                cx.focus_node(panel, HINTS_FIELD)?;
                self.hints = Some(shown);
                return Ok(());
            }
            // Its close comes as an event after the call, of the hints of
            // before, which the plugin skips.
            Some(_) => {
                cx.close_panel(HINTS_PANEL)?;
                closed = 1;
            }
            None => {}
        }
        cx.open_panel(
            HINTS_PANEL,
            PanelOptions {
                anchor: Anchor::PaneCorner {
                    pane,
                    corner: Corner::BottomRight,
                },
                role: Role::Dialog,
                close_outside: true,
                close_escape: true,
                takes_keys: false,
                close_typing: false,
            },
        )?;
        self.closing += closed;
        self.hints = Some(shown);
        Ok(())
    }

    /// The letters `text` typed in the hints' field, of its `revision`: the
    /// hint of their label picked, to do the hints' action, or, of a
    /// capital letter, as ⇧ types it, copied; the labels that start with
    /// them shown, the others hidden; of none that does, the field emptied
    /// and every label shown again.
    fn typed(&mut self, cx: &mut Cx<'_>, text: &str, revision: u64) -> Result<(), Error> {
        let Some(shown) = &self.hints else {
            return Ok(());
        };
        let text = text.trim();
        let typed = text.to_lowercase();
        if let Some(hint) = shown.hints.iter().find(|hint| hint.label == typed) {
            let action = if text.chars().any(char::is_uppercase) {
                Action::Copy
            } else {
                shown.action
            };
            let pane = shown.pane;
            let picked = Hint {
                label: hint.label.clone(),
                span: hint.span,
                text: hint.text.clone(),
                opens: hint.opens.clone(),
                decoration: None,
            };
            self.end_hints(cx);
            if cx.close_panel(HINTS_PANEL).is_ok() {
                self.closing += 1;
            }
            // A pick that fails, as a URL of a scheme that does not open,
            // is told, and the call ends well, so that the labels and the
            // panel go all the same.
            if let Err(error) = pick(cx, pane, &picked, action) {
                let text = message(
                    cx,
                    "hints-pick-failed",
                    &[("hint", &picked.text), ("error", &error.message)],
                );
                let _ = cx.notify(&notice_text(&text), NoticeLevel::Warning, None);
            }
            return Ok(());
        }
        let any = shown
            .hints
            .iter()
            .any(|hint| hint.label.starts_with(&typed));
        if !any {
            let panel = ViewId::Panel(PanelId::from(HINTS_PANEL));
            cx.set_text(panel, HINTS_FIELD, "", revision)?;
        }
        // The labels' changes, kept once every one is made.
        let pane = shown.pane;
        let mut changed = Vec::new();
        for (at, hint) in shown.hints.iter().enumerate() {
            let wanted = !any || hint.label.starts_with(&typed);
            match (wanted, hint.decoration) {
                (true, None) => {
                    let id = cx.decorate(pane, hint.span.0, hint.span.1, hint_look(&hint.label))?;
                    changed.push((at, Some(id)));
                }
                (false, Some(id)) => {
                    let _ = cx.undecorate(pane, id);
                    changed.push((at, None));
                }
                _ => {}
            }
        }
        let Some(shown) = &mut self.hints else {
            return Ok(());
        };
        shown.revision = revision;
        for (at, decoration) in changed {
            shown.hints[at].decoration = decoration;
        }
        Ok(())
    }

    /// The cells of what the cell of `args` is part of in the focused pane,
    /// whole: the longest of the text of the link that the program gave it,
    /// of the config's patterns' matches, the smart selection's and the
    /// hints', and of what [`smart::things`] finds by its shape, or of a
    /// name of a file that is there; else the text between the quotes around
    /// it; `None` of none, and of an empty cell.
    fn around(&self, cx: &mut Cx<'_>, args: &Args) -> Result<Option<(PaneId, Span)>, Error> {
        let (Some(at), Some(pane)) = (cell_of(args), cx.focused_pane()) else {
            return Ok(None);
        };
        let Some(line) = cx.line_text(pane, at.1, REACH)? else {
            return Ok(None);
        };
        let Some(index) = index_at(&line.cells, at) else {
            return Ok(None);
        };
        let chars: Vec<char> = line.text.chars().collect();
        let mut found: Vec<smart::Range> = smart::matches(&line.text, index, self.every_pattern())
            .into_iter()
            .map(|(range, _)| range)
            .collect();
        if let Some(link) = cx.link_at(pane, at.0, at.1)? {
            found.push(link_chars(cx, pane, &line.cells, index, &link)?);
        }
        found.extend(smart::things(&chars, index));
        // A name that no slash tells, as `Makefile`, or of spaces between
        // quotes: a path where a file has it, on this machine alone, as
        // nothing tells of another's.
        if remote_of(cx, pane).is_none() {
            for (range, path) in smart::files(&chars, index) {
                if let Some(target) = whole_path(cx, pane, &path)?
                    && cx.opens(&target)?
                {
                    found.push(range);
                }
            }
        }
        Ok(smart::longest(found)
            .or_else(|| smart::quoted(&chars, index))
            .map(|(first, end)| (pane, cells_of(&line.cells, first, end))))
    }

    /// Takes the hints that show away, their labels with them.
    fn end_hints(&mut self, cx: &mut Cx<'_>) {
        let Some(shown) = self.hints.take() else {
            return;
        };
        for id in shown.hints.iter().filter_map(|hint| hint.decoration) {
            // A pane that closed took its decorations.
            let _ = cx.undecorate(shown.pane, id);
        }
    }
}

impl Links {
    /// Takes the patterns of its config's `hints` and `smart-selection`,
    /// each a table of its name of a `pattern` and a `url`, and its
    /// `alphabet`; a pattern that does not read, a URL of a scheme that does
    /// not open, and an alphabet of another character or of a letter twice,
    /// are left out and told in a notice, once while the config keeps them.
    fn configure(&mut self, cx: &mut Cx<'_>) {
        let Ok(config) = cx.config() else {
            return;
        };
        let mut problems = Vec::new();
        let mut take = |key: &str, compiled: Compile, messages: (&str, &str)| {
            let (patterns, refused) = patterns_of(&config, key, compiled);
            let schemes = OPEN_SCHEMES.join(", ");
            problems.extend(refused.into_iter().map(|refusal| match refusal {
                Refusal::Pattern(name, error) => {
                    message(cx, messages.0, &[("name", &name), ("error", &error)])
                }
                Refusal::Url(name, url) => message(
                    cx,
                    messages.1,
                    &[("name", &name), ("url", &url), ("schemes", &schemes)],
                ),
            }));
            patterns
        };
        self.patterns = take(
            "hints",
            |pattern| Regex::new(pattern).map_err(|error| smart::why(&error)),
            ("hints-pattern-refused", "hints-url-refused"),
        );
        self.smart = take(
            "smart-selection",
            smart::compiled,
            ("smart-pattern-refused", "smart-url-refused"),
        );
        self.alphabet = None;
        if let Data::Map(config) = &config
            && let Some(Data::Text(alphabet)) = config.get("alphabet")
        {
            if hints::is_alphabet(alphabet) {
                self.alphabet = Some(alphabet.clone());
            } else {
                problems.push(message(
                    cx,
                    "hints-alphabet-refused",
                    &[("alphabet", alphabet)],
                ));
            }
        }
        // One notice of them all, as a plugin's notices come a second
        // apart at least; one that the host did not take, as it came too
        // soon after another, is told at the next change.
        let told = (!problems.is_empty()).then(|| notice_text(&problems.join(" · ")));
        if told == self.told {
            return;
        }
        match &told {
            Some(text) => {
                if cx.notify(text, NoticeLevel::Warning, None).is_ok() {
                    self.told = told;
                }
            }
            None => self.told = None,
        }
    }
}

/// The text of the message `id` of `args`, in the language shown, or
/// English's where the host gives none, its arguments in their places.
fn message(cx: &mut Cx<'_>, id: &str, args: &[(&str, &str)]) -> String {
    let data: Vec<(&str, Data)> = args
        .iter()
        .map(|&(name, value)| (name, Data::Text(value.to_owned())))
        .collect();
    if let Ok(text) = cx.message(id, &data)
        && text != id
    {
        return text;
    }
    let english = ENGLISH
        .iter()
        .find(|(english, _)| *english == id)
        .map_or(id, |(_, text)| *text);
    args.iter().fold(english.to_owned(), |text, (name, value)| {
        text.replace(&format!("{{ ${name} }}"), value)
    })
}

/// `text` as a notice shows it: each control character, as an error's
/// lines end, and each that hides the text around it a space, the spaces
/// of a run one, and cut to the longest notice.
fn notice_text(text: &str) -> String {
    let mut shown = String::new();
    for word in text
        .split(|c: char| {
            c.is_whitespace() || c.is_control() || lokyr_plugin_sdk::text::is_hidden(c)
        })
        .filter(|word| !word.is_empty())
    {
        if !shown.is_empty() {
            shown.push(' ');
        }
        shown.push_str(word);
    }
    if shown.chars().count() > LONGEST_NOTICE {
        shown = shown.chars().take(LONGEST_NOTICE - 1).collect();
        shown.push('…');
    }
    shown
}

/// Does `action` of `hint`, of `pane`: opens what it opens, as a ⌘-click,
/// a path at its line, or copies a hint that opens nothing; copies its
/// text; types it into the pane; or selects it.
fn pick(cx: &mut Cx<'_>, pane: PaneId, hint: &Hint, action: Action) -> Result<(), Error> {
    match (action, &hint.opens) {
        (Action::Open, Opens::Url(url)) => cx.open(url),
        (Action::Open, Opens::Path(target, Some(place))) => {
            cx.open_at(target, place.line, place.column)
        }
        (Action::Open, Opens::Path(target, None)) => cx.open(target),
        (Action::Open, Opens::Remote(path, place)) => {
            cx.open_remote_at(pane, path, place.line, place.column)
        }
        (Action::Open, Opens::Nothing) | (Action::Copy, _) => cx.set_clipboard_text(&hint.text),
        (Action::Type, _) => cx.send_text(pane, &hint.text),
        (Action::Select, _) => cx.select_cells(pane, hint.span.0, hint.span.1),
    }
}

/// Why a pattern of the config is left out: of its name, a pattern that
/// does not read, of its error, or a URL of a scheme that does not open,
/// of the URL.
#[derive(Debug, PartialEq, Eq)]
enum Refusal {
    Pattern(String, String),
    Url(String, String),
}

/// What makes the regular expression of a pattern of the config, or tells
/// what is wrong with it.
type Compile = fn(&str) -> Result<Regex, String>;

/// The patterns of the tables of `config`'s `key`, in the order of their
/// names, each made by `compiled`, and those left out, each of why: a
/// pattern that does not read, or a URL whose template starts with a scheme
/// that does not open, as its opening would fail. A template that starts
/// with a match's text is left to its opening.
fn patterns_of(config: &Data, key: &str, compiled: Compile) -> (Vec<hints::Pattern>, Vec<Refusal>) {
    let mut patterns = Vec::new();
    let mut refused = Vec::new();
    let Data::Map(config) = config else {
        return (patterns, refused);
    };
    let Some(Data::Map(tables)) = config.get(key) else {
        return (patterns, refused);
    };
    for (name, table) in tables {
        let Data::Map(table) = table else {
            continue;
        };
        let Some(Data::Text(pattern)) = table.get("pattern") else {
            continue;
        };
        let url = match table.get("url") {
            Some(Data::Text(url)) if !url.is_empty() => Some(url.clone()),
            _ => None,
        };
        if url
            .as_deref()
            .and_then(url_scheme)
            .is_some_and(|scheme| !scheme_opens(scheme))
        {
            refused.push(Refusal::Url(name.clone(), url.unwrap_or_default()));
            continue;
        }
        match compiled(pattern) {
            Ok(regex) => patterns.push(hints::Pattern { regex, url }),
            Err(error) => refused.push(Refusal::Pattern(name.clone(), error)),
        }
    }
    (patterns, refused)
}

/// How a hint looks: underlined, of its label over its first cells.
fn hint_look(label: &str) -> DecorationLook {
    DecorationLook {
        underline: Some(Underline::Single),
        label: Some(label.to_owned()),
        ..DecorationLook::default()
    }
}

/// The hints of what the view of `pane` shows, of `patterns` too, each of
/// its cells, its text and what it opens, the nearest the cursor first,
/// [`MOST_HINTS`] at most: of each logical line that the view shows, read
/// once, its URLs, its paths that are there, its hashes of git's and its
/// IP addresses, which start in the view.
fn screen_hints(
    cx: &mut Cx<'_>,
    pane: PaneId,
    patterns: &[hints::Pattern],
) -> Result<Vec<(Span, String, Opens)>, Error> {
    let view = cx.viewport(pane)?;
    // A read as far as the view's rows takes every row of the line that
    // the view shows from the read's row on, but of a view taller than a
    // read reaches.
    let reach = usize::from(view.rows).clamp(1, MOST_REACH);
    let mut found: Vec<(Span, String, Opens)> = Vec::new();
    let mut directory: Option<Option<String>> = None;
    // Of a shell on another machine, as over `ssh`, a path names a file
    // there: its hint opens its line there, where the editor reaches it,
    // else copies it, as one of a hash, whether or not it is there.
    let remote = remote_of(cx, pane);
    // Each run of the rows that the view shows apart, the folds between
    // them, whose rows show no hint.
    for (top, bottom) in view.shown_runs() {
        let mut row = top;
        // Where the last read's word that its reach cut starts, as a row
        // and a column, which the next read starts from and takes no hint
        // before.
        let mut resume: Option<(i64, u16)> = None;
        while row < bottom {
            let Some(line) = cx.line_text(pane, row, reach)? else {
                row += 1;
                continue;
            };
            let (Some(&(_, first_row)), Some(&(_, last_row))) =
                (line.cells.first(), line.cells.last())
            else {
                row += 1;
                continue;
            };
            // A read that its reach stopped may have cut the line, and a hint
            // of its first or its last word, which the scan may end before the
            // cut, of a full stop it leaves out; the rows before the read's own
            // were read already, or are above the view.
            let cut_before = row - first_row >= reach as i64;
            let cut_after = last_row - row >= reach as i64;
            let chars: Vec<char> = line.text.chars().collect();
            // Of no space, as a minified document wrapped over the read, the
            // word is the whole read: only the hints that reach its edges,
            // which the cut may have cut.
            let first_word_end = chars.iter().position(|c| c.is_whitespace()).unwrap_or(1);
            let last_word_start = chars
                .iter()
                .rposition(|c| c.is_whitespace())
                .map_or(chars.len().saturating_sub(1), |space| space + 1);
            let from = row;
            let since = resume.take();
            // The next read from the cut word's row, so that a hint across the
            // two reads is whole in the next; a word longer than a read is lost.
            row = last_row.max(row) + 1;
            if cut_after
                && let Some(&(column, word_row)) = line.cells.get(last_word_start)
                && word_row > from
            {
                row = word_row;
                resume = Some((word_row, column));
            }
            for hint in hints::in_line(&line.text, patterns) {
                if (cut_before && hint.first < first_word_end)
                    || (cut_after && hint.end > last_word_start)
                {
                    continue;
                }
                let span = cells_of(&line.cells, hint.first, hint.end);
                if !(from..bottom).contains(&span.0.1)
                    || since.is_some_and(|at| (span.0.1, span.0.0) < at)
                {
                    continue;
                }
                // A path that is there, from the working directory of a
                // relative one.
                let opens = match &hint.kind {
                    hints::Kind::Link(Found::Url(url)) | hints::Kind::Pattern(Some(url))
                        if remote.is_some() && file_host(url).is_some() =>
                    {
                        Opens::Nothing
                    }
                    hints::Kind::Link(Found::Url(url)) | hints::Kind::Pattern(Some(url)) => {
                        Opens::Url(url.clone())
                    }
                    hints::Kind::Link(Found::Path(path, place)) if let Some(remote) = &remote => {
                        match remote_file(cx, pane, remote, path, place.clone())? {
                            Some((path, place)) => Opens::Remote(path, place),
                            None => Opens::Nothing,
                        }
                    }
                    hints::Kind::Link(Found::Path(path, place)) => {
                        let target =
                            if path.starts_with('/') || path == "~" || path.starts_with("~/") {
                                normal(path)
                            } else {
                                let directory = match &directory {
                                    Some(known) => known.clone(),
                                    None => {
                                        let known = cx.working_directory(pane)?;
                                        directory = Some(known.clone());
                                        known
                                    }
                                };
                                let Some(directory) = directory else {
                                    continue;
                                };
                                normal(&format!("{directory}/{path}"))
                            };
                        if !cx.opens(&target)? {
                            continue;
                        }
                        Opens::Path(target, place.clone())
                    }
                    hints::Kind::Hash | hints::Kind::Ip | hints::Kind::Pattern(None) => {
                        Opens::Nothing
                    }
                };
                found.push((span, hint.text, opens));
            }
        }
    }
    // The nearest the cursor first: of the fewest rows from it, then of the
    // fewest columns.
    if let Some((column, row)) = cx.cursor_cell(pane)? {
        found.sort_by_key(|((first, _), ..)| {
            (first.1.abs_diff(row), u32::from(first.0.abs_diff(column)))
        });
    }
    found.truncate(MOST_HINTS);
    Ok(found)
}

/// What a click on a cell aims at, as [`Links::aimed`] finds it.
enum Aimed {
    /// What it opens, a URL or a path, and the line and the column after
    /// a path.
    Opens(String, Option<Place>),
    /// A file's line on the other machine that the pane's shell is on, as
    /// over `ssh`, of the pane, its absolute path there and its place,
    /// which the editor opens there.
    Remote(PaneId, String, Place),
    /// A path, as the pane shows it, of a file on another machine, of its
    /// name, whose shell the pane shows, as over `ssh`: none opens here,
    /// nor there.
    Elsewhere(String, String),
    /// Nothing.
    Nothing,
}

/// What the system's preview shows of a cell, as [`Links::previewed`] finds
/// it.
enum Previewed {
    /// A path that is there, or a page's URL.
    Shows(String),
    /// A path, as the pane shows it, of a file on another machine, of its
    /// name, whose files the preview does not show.
    Elsewhere(String, String),
    /// Nothing.
    Nothing,
}

impl Links {
    /// What a click on the cell of `args`' `column` and `row` aims at, in the
    /// focused pane, of what [`candidates`](Self::candidates) finds there:
    /// the first that opens, as [`hovered`](Self::hovered) underlines it,
    /// else the last, which a click tries even when it is not there. In a
    /// pane whose shell is on another machine, as over `ssh`, a path, or a
    /// `file:` URL, names a file there, which opens nothing here, but its
    /// line opens there, as [`remote_file`] finds it.
    fn aimed(&self, cx: &mut Cx<'_>, args: &Args) -> Result<Aimed, Error> {
        let (Some(at), Some(pane)) = (cell_of(args), cx.focused_pane()) else {
            return Ok(Aimed::Nothing);
        };
        let remote = remote_of(cx, pane);
        // The first that names a file there which does not open, and the last
        // of the others, an OSC 8 link, alone, or the word's.
        let (mut elsewhere, mut last) = (None, None);
        for (target, _, place) in self.candidates(cx, pane, at, remote.is_some())? {
            if let Some(remote) = &remote
                && names_file(&target)
            {
                if let Some((file, place)) = remote_file(cx, pane, remote, &target, place)? {
                    return Ok(Aimed::Remote(pane, file, place));
                }
                elsewhere.get_or_insert(target);
            } else if cx.opens(&target).unwrap_or(false) {
                return Ok(Aimed::Opens(target, place));
            } else {
                last = Some((target, place));
            }
        }
        Ok(match (last, elsewhere, remote) {
            (Some((target, place)), ..) => Aimed::Opens(target, place),
            (None, Some(path), Some(remote)) => Aimed::Elsewhere(path, remote.host),
            _ => Aimed::Nothing,
        })
    }

    /// What the cell of `args` holds that opens, as [`aimed`](Self::aimed)
    /// finds it, if it opens here.
    fn opening(&self, cx: &mut Cx<'_>, args: &Args) -> Result<Option<String>, Error> {
        Ok(match self.aimed(cx, args)? {
            Aimed::Opens(target, _) => Some(target),
            Aimed::Remote(..) | Aimed::Elsewhere(..) | Aimed::Nothing => None,
        }
        .filter(|target| cx.opens(target).unwrap_or(false)))
    }

    /// The path at the cell of `args` that is there, of a file or of a
    /// folder, which the file manager shows, and a window or a tab opens in:
    /// a path, or an OSC 8 link of a local file's URL, whatever a match of
    /// the config's patterns opens there; `None` for a URL of another place,
    /// for nothing there, and in a pane whose shell is on another machine.
    fn local(&self, cx: &mut Cx<'_>, args: &Args) -> Result<Option<String>, Error> {
        let (Some(at), Some(pane)) = (cell_of(args), cx.focused_pane()) else {
            return Ok(None);
        };
        if remote_of(cx, pane).is_some() {
            return Ok(None);
        }
        for (target, ..) in self.candidates(cx, pane, at, false)? {
            if let Some(path) = local_path(&target)
                && cx.opens(&target).unwrap_or(false)
            {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    /// What the system's preview shows of the cell of `args` in the focused
    /// pane, or, of no cell, of the one under the pointer while Command is
    /// held: the first of what [`candidates`](Self::candidates) finds there
    /// that is a file or a folder that is there, or a page's URL. In a pane
    /// whose shell is on another machine, a path, or a `file:` URL, names a
    /// file there, which this machine's preview does not show.
    fn previewed(&self, cx: &mut Cx<'_>, args: &Args) -> Result<Previewed, Error> {
        let cell = match cell_of(args) {
            Some(at) => cx.focused_pane().map(|pane| (pane, at)),
            None => self.pointed,
        };
        let Some((pane, at)) = cell else {
            return Ok(Previewed::Nothing);
        };
        let remote = machine_of(cx, pane);
        let mut elsewhere = None;
        for (target, ..) in self.candidates(cx, pane, at, remote.is_some())? {
            if remote.is_some() && names_file(&target) {
                elsewhere.get_or_insert(target);
            } else if is_previewed(&target) && cx.opens(&target).unwrap_or(false) {
                return Ok(Previewed::Shows(target));
            }
        }
        Ok(match (elsewhere, remote) {
            (Some(path), Some(remote)) => Previewed::Elsewhere(path, remote.host),
            _ => Previewed::Nothing,
        })
    }

    /// The link that the cell `at` of `pane` holds and that opens, which
    /// Command underlines: the cells of its text; `None` for none.
    fn hovered(
        &self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        at: (u16, i64),
    ) -> Result<Option<Span>, Error> {
        // A pane whose shell is on another machine underlines a path, which
        // names a file there, where its line opens there.
        let remote = remote_of(cx, pane);
        for (target, span, place) in self.candidates(cx, pane, at, remote.is_some())? {
            if let Some(remote) = &remote
                && names_file(&target)
            {
                if remote_file(cx, pane, remote, &target, place)?.is_some() {
                    return Ok(span);
                }
                continue;
            }
            if cx.opens(&target)? {
                return Ok(span);
            }
        }
        Ok(None)
    }

    /// What the cell `at` of `pane` holds that a click could open, each with
    /// the cells of its text, where the line holds its text, its place's too,
    /// and the line and the column after a path: the cell's OSC 8 link alone;
    /// else the URLs and the paths around it, of the text between quotes and
    /// of the word, the word's last, with the working directory before a
    /// relative one, but of a pane whose shell is on another machine, of
    /// `remote`, whose relative path is as the line holds it. The matches of
    /// the config's patterns there, the hints' too, which open a URL, come
    /// before those that are not longer.
    fn candidates(
        &self,
        cx: &mut Cx<'_>,
        pane: PaneId,
        at: (u16, i64),
        remote: bool,
    ) -> Result<Vec<Candidate>, Error> {
        let (column, row) = at;
        let Some(line) = cx.line_text(pane, row, REACH)? else {
            return Ok(Vec::new());
        };
        let Some(index) = index_at(&line.cells, at) else {
            return Ok(Vec::new());
        };
        if let Some(link) = cx.link_at(pane, column, row)? {
            let (first, end) = link_chars(cx, pane, &line.cells, index, &link)?;
            return Ok(vec![(link, Some(cells_of(&line.cells, first, end)), None)]);
        }
        let found = find(&line.text, index);
        let directory = if !remote
            && found
                .iter()
                .any(|found| matches!(found, Found::Path(path, _) if is_relative(path)))
        {
            cx.working_directory(pane)?
        } else {
            None
        };
        let found = found.into_iter().filter_map(|found| {
            let (text, target, place) = match found {
                Found::Url(url) => (url.clone(), url, None),
                Found::Path(path, place) if remote && is_relative(&path) => {
                    (path.clone(), path, place)
                }
                Found::Path(path, place) if is_relative(&path) => {
                    let directory = directory.as_ref()?;
                    let target = normal(&format!("{directory}/{path}"));
                    (path, target, place)
                }
                Found::Path(path, place) => {
                    let target = normal(&path);
                    (path, target, place)
                }
            };
            // A path's place underlined with it; a path of escaped spaces,
            // as a shell's completion writes it, is found without its
            // backslashes, which the line holds.
            let placed = place.as_ref().map(|place| format!("{text}{}", place.text));
            let range = placed
                .and_then(|placed| span_of(&line.text, &placed, index))
                .or_else(|| span_of(&line.text, &text, index))
                .or_else(|| span_of(&line.text, &text.replace(' ', "\\ "), index));
            Some((target, range, place))
        });
        // The matches, the longest first.
        let mut matched: Vec<(smart::Range, String)> =
            smart::matches(&line.text, index, self.every_pattern())
                .into_iter()
                .filter_map(|(range, url)| Some((range, url?)))
                .collect();
        matched.sort_by_key(|&((first, end), _)| std::cmp::Reverse(end - first));
        let mut matched = matched.into_iter().peekable();
        let mut candidates: Vec<(String, Option<smart::Range>, Option<Place>)> = Vec::new();
        for (target, range, place) in found {
            let length = range.map_or(0, |(first, end)| end - first);
            while let Some((range, url)) =
                matched.next_if(|&((first, end), _)| end - first >= length)
            {
                candidates.push((url, Some(range), None));
            }
            candidates.push((target, range, place));
        }
        candidates.extend(matched.map(|(range, url)| (url, Some(range), None)));
        Ok(candidates
            .into_iter()
            .map(|(target, range, place)| {
                let span = range.map(|(first, end)| cells_of(&line.cells, first, end));
                (target, span, place)
            })
            .collect())
    }

    /// The patterns of the config, the smart selection's, then the hints'.
    fn every_pattern(&self) -> impl Iterator<Item = &hints::Pattern> {
        self.smart.iter().chain(&self.patterns)
    }
}

/// The cell of `args`, of its `column` and its row's number, `row`. The
/// registry checked that both are there, whole numbers; a row that the pane
/// no longer holds finds nothing.
fn cell_of(args: &Args) -> Option<(u16, i64)> {
    let number = |name| match args.get(name) {
        Some(&Value::Integer(value)) => Some(value),
        _ => None,
    };
    let column = number("column").and_then(|column| u16::try_from(column).ok())?;
    Some((column, number("row")?))
}

/// The character of a line, whose characters' cells are `cells`, that the
/// cell `at` holds: the last one that starts at its column or before it, as
/// a wide one covers two.
fn index_at(cells: &[(u16, i64)], at: (u16, i64)) -> Option<usize> {
    let (column, row) = at;
    cells.iter().rposition(|&(x, y)| y == row && x <= column)
}

/// The path that `path`, as `pane` shows it, names: from `/` or `~`, or of
/// the working directory of the program in front, for a relative one; none
/// of no such directory.
fn whole_path(cx: &mut Cx<'_>, pane: PaneId, path: &str) -> Result<Option<String>, Error> {
    if !is_relative(path) {
        return Ok(Some(normal(path)));
    }
    let directory = cx.working_directory(pane)?;
    Ok(directory.map(|directory| normal(&format!("{directory}/{path}"))))
}

/// Whether `path` is of the working directory, neither from `/` nor `~`.
fn is_relative(path: &str) -> bool {
    !(path.starts_with('/') || path == "~" || path.starts_with("~/"))
}

/// The other machine that a pane's shell is on, as over `ssh`.
struct Remote {
    /// Its name, as the shell told it.
    host: String,
    /// The shell's folder there, as it told it, a whole path.
    folder: Option<String>,
}

/// The other machine that the shell in `pane` is on, as over `ssh`, as
/// [`Remote`] tells it; none of this machine's, nor of a pane whose label
/// the host does not give.
fn remote_of(cx: &mut Cx<'_>, pane: PaneId) -> Option<Remote> {
    let label = cx.pane_label(pane).ok()?;
    Some(Remote {
        host: label.host?,
        folder: label.folder,
    })
}

/// The other machine whose files the paths in `pane` name: the one that its
/// shell tells, as [`remote_of`] gives it, or the one that the `ssh` in it
/// connects to, of no folder, where no shell there tells one.
fn machine_of(cx: &mut Cx<'_>, pane: PaneId) -> Option<Remote> {
    remote_of(cx, pane).or_else(|| {
        Some(Remote {
            host: cx.pane_label(pane).ok()?.ssh_host?,
            folder: None,
        })
    })
}

/// The absolute path on `remote` of `target`, a path that a pane on it
/// shows: itself, absolute, or of the shell's folder there, relative.
/// None of a path from `~`, whose home there is not known, nor of a
/// relative one of no folder there.
fn remote_path(remote: &Remote, target: &str) -> Option<String> {
    if target.starts_with('/') {
        return Some(normal(target));
    }
    if target == "~" || target.starts_with("~/") {
        return None;
    }
    let folder = remote
        .folder
        .as_deref()
        .filter(|folder| folder.starts_with('/'))?;
    Some(normal(&format!("{folder}/{target}")))
}

/// The file of `remote`, `target` of a click's candidates at its `place`,
/// that opens there in the editor, over the ssh of `pane`'s foreground:
/// its absolute path there, as [`remote_path`] finds it, and its place;
/// none of no place, as the editor opens a file at its line, which a
/// `file:` URL never has, nor where the host tells that the editor opens
/// none of the pane's.
fn remote_file(
    cx: &mut Cx<'_>,
    pane: PaneId,
    remote: &Remote,
    target: &str,
    place: Option<Place>,
) -> Result<Option<(String, Place)>, Error> {
    let (Some(path), Some(place)) = (remote_path(remote, target), place) else {
        return Ok(None);
    };
    Ok(cx.opens_remote(pane)?.then_some((path, place)))
}

/// Whether `target`, of a click's candidates, names a file: a path, or a
/// `file:` URL.
fn names_file(target: &str) -> bool {
    file_host(target).is_some() || url_scheme(target).is_none()
}

/// The path that `target`, which opens, names: itself, absolute or from
/// `~`, or a `file:` URL's, its escapes decoded, of whatever host, as one
/// that opens is this machine's, as `ls --hyperlink`, ripgrep and `fd`
/// name it; `None` for another URL.
fn local_path(target: &str) -> Option<String> {
    if target.starts_with('/') || target == "~" || target.starts_with("~/") {
        return Some(target.to_owned());
    }
    let host = file_host(target)?;
    let rest = target[5..].strip_prefix("//").unwrap_or(&target[5..]);
    let path = &rest[host.len()..];
    path.starts_with('/').then(|| decoded(path))?
}

/// `text` with its `%` escapes decoded, as a URL's path writes its
/// bytes; `None` where they make no UTF-8.
fn decoded(text: &str) -> Option<String> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut at = 0;
    while at < bytes.len() {
        let escaped = (bytes[at] == b'%')
            .then(|| text.get(at + 1..at + 3))
            .flatten()
            .and_then(|hex| u8::from_str_radix(hex, 16).ok());
        match escaped {
            Some(byte) => {
                out.push(byte);
                at += 3;
            }
            None => {
                out.push(bytes[at]);
                at += 1;
            }
        }
    }
    String::from_utf8(out).ok()
}

/// The characters of the OSC 8 link `link`, from the first to the one
/// before the end, around the character `index` of a line whose characters'
/// cells are `cells`: those of the same link next to it,
/// [`MOST_LINK_CELLS`] at most.
fn link_chars(
    cx: &mut Cx<'_>,
    pane: PaneId,
    cells: &[(u16, i64)],
    index: usize,
    link: &str,
) -> Result<(usize, usize), Error> {
    let same = |cx: &mut Cx<'_>, at: usize| -> Result<bool, Error> {
        let (column, row) = cells[at];
        Ok(cx.link_at(pane, column, row)?.as_deref() == Some(link))
    };
    let lowest = index.saturating_sub(MOST_LINK_CELLS / 2);
    let mut first = index;
    while first > lowest && same(cx, first - 1)? {
        first -= 1;
    }
    let highest = (index + MOST_LINK_CELLS / 2).min(cells.len() - 1);
    let mut last = index;
    while last < highest && same(cx, last + 1)? {
        last += 1;
    }
    Ok((first, last + 1))
}

/// The characters, from the first to the one before the end, that `found`
/// takes of `text` around its character `at`: the occurrence that holds
/// it, or else the last that starts before it, as a path's line and column
/// after it are not part of it.
fn span_of(text: &str, found: &str, at: usize) -> Option<(usize, usize)> {
    let chars: Vec<char> = text.chars().collect();
    let needle: Vec<char> = found.chars().collect();
    if needle.is_empty() || needle.len() > chars.len() {
        return None;
    }
    let mut span = None;
    for first in 0..=chars.len() - needle.len() {
        if first > at {
            break;
        }
        if chars[first..first + needle.len()] == needle[..] {
            span = Some((first, first + needle.len()));
            if first + needle.len() > at {
                break;
            }
        }
    }
    span
}

/// The cells of the characters from `first` to the one before `end`, of a
/// line whose characters' cells are `cells`: the first's, and the last's,
/// with the second half of a wide one.
fn cells_of(cells: &[(u16, i64)], first: usize, end: usize) -> Span {
    let (column, row) = cells[end - 1];
    let last = match cells.get(end) {
        // The next character on the same row, past a wide one's second
        // half.
        Some(&(next, next_row)) if next_row == row && next > column + 1 => (next - 1, row),
        _ => (column, row),
    };
    (cells[first], last)
}

/// `path` without its `.` and `..` parts, nor its empty ones: a `..` takes
/// the part before it away, but none of the root; above `~`, it stays.
fn normal(path: &str) -> String {
    let (root, rest) = if let Some(rest) = path.strip_prefix('/') {
        ("/", rest)
    } else if path == "~" {
        ("~", "")
    } else if let Some(rest) = path.strip_prefix("~/") {
        ("~/", rest)
    } else {
        ("", path)
    };
    let mut parts: Vec<&str> = Vec::new();
    for part in rest.split('/') {
        match part {
            "" | "." => {}
            // Above the home directory, which only the host knows, `..`
            // stays.
            ".." if root == "~/" && parts.last().is_none_or(|last| *last == "..") => {
                parts.push("..");
            }
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    format!("{root}{}", parts.join("/"))
}

#[cfg(test)]
mod tests;
