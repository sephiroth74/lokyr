//! The scenarios of the conformance suite, of every request of the plugin
//! API, its failures among them: those that the first-party plugins make,
//! `links`', the reads of a line, its link, its directory, what opens, the
//! decorations and the pointer's events, and `core-actions`', the text's
//! size, the clipboard and the writes to a pane; and the events, the
//! panels, the capabilities, the declarations, the app's requests, the
//! state, the reads of rows, the views, the shell's commands and the
//! pane's view, and the workspace's writes that every plugin meets. Each
//! runs in the world of the suite: a window of a pane whose program, in
//! `/`, wrote [`LINE`] and [`COMMAND`], the focused one, and a
//! clipboard of [`CLIPBOARD`]; the kernel's host runs them in their order,
//! in one world, the workspace's leaving it as it found it, and
//! `core-actions`' last, as its writes change the pane.
//!
//! A window, a tab or a pane that a scenario's requests open, whose id
//! each host gives its own, is a symbol, [`window`], [`tab`] and [`pane`]
//! of the order in which the trace first meets it: the test plugin asks
//! with the host's id of a symbol, and its trace tells each id that it
//! meets by its symbol.

use std::collections::BTreeMap;

use lokyr_plugin_sdk::automation;
use lokyr_plugin_sdk::command::{
    Args, Capability, Category, Code, Command, Error, Kind, Param, Value,
};
use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::host::{
    AskShell, Awake, BarPlace, Binding, Broadcast, BroadcastTo, Bytes, CapabilityDecision, Color,
    CommandInfo, DECLARED_BYTES_BOUND, Decision, DecorationLook, Direction, Edge, FloatingPanes,
    GroupId, GroupInfo, LEAST_DELAY, Layout, Line, LineText, MOST_DECLARED_BYTES, MOST_DELAY,
    MOST_PANES_A_CALL, MOST_SEARCHES, MOST_STATE, MOST_TEMPORARY_BYTES, MOST_TIMERS, MOST_WRITES,
    MenuBarItem, MenuItem, MenuPlace, Modifier, MouseButton, MouseDoes, MouseInput, Packages,
    PaneId, PluginInfo, PluginState, QuickLength, QuickPlace, ScreenPoint, Scroll, SearchMatch,
    SearchQuery, SelectionKind, SessionFolders, SessionId, SessionInfo, ShellCommand, Side,
    StyleRun, TabId, TabInfo, TextStyle, TypedLine, Underline, Viewport, WindowId, WindowInfo,
    check_extensions, check_file_name, check_start_folder,
};
use lokyr_plugin_sdk::image::{
    CellRow, IMAGES_BOUND, Image, ImageBackground, ImageSpec, MOST_IMAGES,
};
use lokyr_plugin_sdk::message::{
    DELAY_RANGE, DIM_RANGE, Data, Event, Mods, OWN_PANE, Request, Response, SAVING, TIMERS_BOUND,
};
use lokyr_plugin_sdk::ui::{Anchor, PanelId, PanelOptions, Role, ViewId};
use serde::{Deserialize, Serialize};

/// The line that the world's pane's program wrote.
pub const LINE: &str = "see https://lokyr.dev/x now";

/// What the world's pane's program wrote after [`LINE`], as `printf`'s
/// format: a command that the shell would mark, `true`, of no output and
/// an exit status of 0, then a prompt.
pub const COMMAND: &str = concat!(
    "\\033]133;A\\007$ \\033]133;B\\007true\\n",
    "\\033]133;C\\007\\033]133;D;0\\007\\033]133;A\\007$ ",
);

/// The clipboard's text as the world starts.
pub const CLIPBOARD: &str = "old";

/// The world's window's title, as the app gives the system's titlebar, of
/// its shown tab's folder and program.
pub const WINDOW_TITLE: &str = "/ — sh";

/// The items that the plugins added to the menu bar in the world, as the
/// app gives them: a split of its direction, of its keys, and a tick.
pub fn menu_bar() -> Vec<MenuBarItem> {
    let item = |direction: &str, keys: Option<&str>, ticked: bool| MenuBarItem {
        command: "splits.split".to_owned(),
        args: Args::from([("direction".to_owned(), Value::String(direction.to_owned()))]),
        title: format!("Split {direction}"),
        submenu: Some("Split".to_owned()),
        menu: Category::Panes,
        keys: keys.map(str::to_owned),
        enabled: true,
        ticked,
        plugin: "lokyr/splits".to_owned(),
    };
    vec![item("right", Some("⌘D"), false), item("left", None, true)]
}

/// The plugins of the world, as a read of them tells: an installed one,
/// active, of a capability granted and one refused.
pub fn plugins() -> Vec<PluginInfo> {
    vec![PluginInfo {
        name: "acme/notes".to_owned(),
        namespace: "notes".to_owned(),
        version: Some("1.0.0".to_owned()),
        description: Some("Notes beside the terminal".to_owned()),
        built_in: false,
        state: PluginState::Active,
        fault: None,
        replaced_by: None,
        capabilities: vec![
            CapabilityDecision {
                capability: "clipboard-read".to_owned(),
                decision: Decision::Granted,
            },
            CapabilityDecision {
                capability: "fs-read:~/Notes".to_owned(),
                decision: Decision::Refused,
            },
        ],
    }]
}

/// A pane that no host holds.
const NO_PANE: PaneId = PaneId(999_999);

/// A search that no plugin made.
const NO_SEARCH: u64 = 999_999;

/// A window that no host holds.
const NO_WINDOW: WindowId = WindowId(999_999);

/// A tab that no host holds.
const NO_TAB: TabId = TabId(999_999);

/// A timer that no plugin started.
const NO_TIMER: u64 = 999_999;

/// The id of a job of the packages' service that is none.
const NO_JOB: u64 = 999_999;

/// The first of the symbols, past every id that a host gives: a window's
/// are from it, a tab's from twice it, a pane's from three times it.
pub const SYMBOL: u64 = 1 << 40;

/// The window that the trace meets as the `k`th of those that the
/// scenario opens.
pub const fn window(k: u64) -> WindowId {
    WindowId(SYMBOL + k)
}

/// The tab that the trace meets as the `k`th of those that the scenario
/// opens.
pub const fn tab(k: u64) -> TabId {
    TabId(2 * SYMBOL + k)
}

/// The pane that the trace meets as the `k`th of those that the scenario
/// opens.
pub const fn pane(k: u64) -> PaneId {
    PaneId(3 * SYMBOL + k)
}

/// The timer that the trace meets as the `k`th of those that the scenario
/// starts.
pub const fn timer(k: u64) -> u64 {
    4 * SYMBOL + k
}

/// The group that the trace meets as the `k`th of those that the scenario
/// makes.
pub const fn group(k: u64) -> GroupId {
    GroupId(5 * SYMBOL + k)
}

/// The session that the trace meets as the `k`th of those that the
/// scenario reads or makes, the session that the host starts in among
/// them.
pub const fn session(k: u64) -> SessionId {
    SessionId(6 * SYMBOL + k)
}

/// The world of the scenarios, as the kernel's host made it: its window,
/// its tab and its pane, and the pane's row of [`LINE`], with the line's
/// text and cells as the pane reads them, the commands of [`COMMAND`], the
/// pane's view, its terminal's cursor's cell and its view's cells.
#[derive(Clone, Debug, PartialEq)]
pub struct World {
    pub window: WindowId,
    pub tab: TabId,
    pub pane: PaneId,
    pub row: i64,
    pub line: LineText,
    pub commands: Vec<ShellCommand>,
    /// The lines of the commands, in their order.
    pub command_lines: Vec<Option<String>>,
    pub viewport: Viewport,
    pub cursor: (u16, i64),
    /// The cells of the rows that the pane's view shows.
    pub screen: Vec<CellRow>,
    /// A folder of the scenarios' own: of the host's temporary files, in
    /// `temporary`, and of a git repository of the branch `main`, in
    /// `repository`, beside a folder of no repository, `plain`.
    pub files: std::path::PathBuf,
}

/// A scenario: what the test plugin holds, and its steps.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Scenario {
    /// What it is of.
    pub name: String,
    /// The capabilities that the plugin holds, as its manifest declares
    /// them; `None` for every one, as a first-party plugin's.
    pub capabilities: Option<Vec<Capability>>,
    /// The events that the plugin subscribes to as it activates.
    pub subscriptions: Vec<String>,
    pub steps: Vec<Step>,
}

/// A step of a scenario: a call of the plugin's, the workspace's events,
/// the time that passes, and what the plugin hears after them.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub struct Step {
    /// The requests that the call makes, each with the answer that it
    /// takes; none for a step of events alone, which makes no call.
    pub asks: Vec<(Request, Response)>,
    /// The workspace's events, which the host posts after the call.
    pub posts: Vec<Event>,
    /// How long the host's time moves on after them, in milliseconds, as
    /// the plugin's timers fire.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub wait: u64,
    /// The events that the plugin hears after them, as one batch.
    pub heard: Vec<Event>,
}

/// Whether `wait` is none, which a step's JSON leaves out.
#[allow(clippy::trivially_copy_pass_by_ref)]
fn is_zero(wait: &u64) -> bool {
    *wait == 0
}

/// A step of a call alone.
fn ask(asks: Vec<(Request, Response)>) -> Step {
    Step {
        wait: 0,
        asks,
        posts: Vec::new(),
        heard: Vec::new(),
    }
}

/// A failure of `code` and `message`.
fn failed(code: Code, message: &str) -> Response {
    Response::Failed(Error::new(code, message))
}

/// The scenarios, of `world`, in the order that the kernel's host runs
/// them.
pub fn all(world: &World) -> Vec<Scenario> {
    vec![
        links(world),
        events(world),
        capabilities(world),
        declarations(),
        timers(),
        app_requests(world),
        color_panel(),
        questions(),
        state_and_rows(world),
        views(world),
        commands_and_viewport(world),
        copy_mode(world),
        workspace(world),
        tabs(world),
        groups(world),
        sessions(world),
        broadcast(world),
        popups(world),
        tab_changes(world, true),
        tab_changes(world, false),
        window_titles(world, true),
        window_titles(world, false),
        pane_changes(world, true),
        pane_changes(world, false),
        bounds(world),
        declared_bytes(),
        panes_a_call(world),
        images(),
        cells_and_saves(world),
        awake(true),
        awake(false),
        double_taps(true),
        double_taps(false),
        notices(),
        packages(true),
        packages(false),
        automation(true),
        automation(false),
        pages(),
        settings_read(true),
        settings_read(false),
        core_actions(world),
    ]
}

/// The settings of the world, as a read of them tells: the app's sections
/// of the default config, and no plugin's, as the kernel's world has no
/// plugin of a config schema.
pub fn settings() -> lokyr_plugin_sdk::host::Settings {
    lokyr_plugin_sdk::host::Settings {
        sections: lokyr_kernel::config::schema::sections(&lokyr_kernel::config::Config::default()),
        keys: Vec::new(),
        error: None,
    }
}

/// The settings read, and a key written, of `config` when `allowed`, a key
/// that the settings lack refused; refused of a plugin that lacks it.
fn settings_read(allowed: bool) -> Scenario {
    let lacks = || {
        failed(
            Code::MissingCapability,
            "the plugin `acme/conformer` lacks the capability `config`",
        )
    };
    let answer = if allowed {
        Response::Settings(settings())
    } else {
        lacks()
    };
    let write = |key: &str, value: Option<Data>| Request::SetSetting {
        section: "font".to_owned(),
        plugin: None,
        key: key.to_owned(),
        value,
    };
    let (written, unknown, system) = if allowed {
        (
            Response::Done,
            failed(
                Code::NotFound,
                "the settings have no key `sise` in `[font]`",
            ),
            failed(
                Code::InvalidConfig,
                &lokyr_plugin_sdk::keys::system_error("cmd+q"),
            ),
        )
    } else {
        (lacks(), lacks(), lacks())
    };
    // macOS's own keys, refused of anything but their default given back.
    let key = |value: Option<Data>| Request::SetSetting {
        section: "keys".to_owned(),
        plugin: None,
        key: "cmd+q".to_owned(),
        value,
    };
    Scenario {
        name: format!(
            "the settings read, {} `config`",
            if allowed { "of" } else { "without" }
        ),
        capabilities: Some(if allowed {
            vec![Capability::Config]
        } else {
            Vec::new()
        }),
        subscriptions: Vec::new(),
        steps: vec![ask(vec![
            (Request::Settings, answer),
            (write("size", Some(Data::Integer(15))), written.clone()),
            (write("size", None), written.clone()),
            (write("sise", Some(Data::Integer(15))), unknown),
            (key(Some(Data::Boolean(false))), system),
            (key(None), written.clone()),
            // A family's styles, of no capability.
            (
                Request::FontStyles("Menlo".to_owned()),
                Response::FontStyles(lokyr_plugin_sdk::fake::font_styles("Menlo")),
            ),
            (
                Request::FontStyles("None Such".to_owned()),
                Response::FontStyles(Vec::new()),
            ),
        ])],
    }
}

/// The settings tab's pages: the plugin's own shown, which it hears, and
/// one that its manifest lacks refused.
fn pages() -> Scenario {
    let mut step = ask(vec![
        (Request::ShowPage(PAGE.to_owned()), Response::Done),
        (
            Request::ShowPage("other".to_owned()),
            failed(Code::NotFound, "the plugin has no page `other`"),
        ),
    ]);
    step.heard = vec![Event::PageShown(PAGE.to_owned())];
    Scenario {
        name: "the settings tab's pages".to_owned(),
        capabilities: Some(Vec::new()),
        subscriptions: Vec::new(),
        steps: vec![step],
    }
}

/// The page of the settings tab that the plugin's manifest has.
pub const PAGE: &str = "conformer";

/// The Mac kept awake, of `keep-awake`, when `allowed`: the system and the
/// display, the system alone, and let sleep; refused of a plugin that
/// lacks the capability.
fn awake(allowed: bool) -> Scenario {
    let answer = || {
        if allowed {
            Response::Done
        } else {
            failed(
                Code::MissingCapability,
                "the plugin `acme/conformer` lacks the capability `keep-awake`",
            )
        }
    };
    Scenario {
        name: format!(
            "the Mac kept awake, {} `keep-awake`",
            if allowed { "of" } else { "without" }
        ),
        capabilities: Some(if allowed {
            vec![Capability::KeepAwake]
        } else {
            Vec::new()
        }),
        subscriptions: Vec::new(),
        steps: vec![ask(vec![
            (Request::KeepAwake(Awake::Display), answer()),
            (Request::KeepAwake(Awake::System), answer()),
            (Request::KeepAwake(Awake::Off), answer()),
        ])],
    }
}

/// A modifier's double tap, of `global-hotkey`, when `allowed`: Control's
/// watched, its tap heard and another's not, then Command's in its place,
/// and none, of no tap heard; refused of a plugin that lacks the
/// capability, which hears nothing.
fn double_taps(allowed: bool) -> Scenario {
    let answer = || {
        if allowed {
            Response::Done
        } else {
            failed(
                Code::MissingCapability,
                "the plugin `acme/conformer` lacks the capability `global-hotkey`",
            )
        }
    };
    let tapped = |modifier| Event::DoubleTapped { modifier };
    let heard = |modifier| {
        if allowed {
            vec![tapped(modifier)]
        } else {
            Vec::new()
        }
    };
    let watch = |modifier| Step {
        wait: 0,
        asks: vec![(Request::WatchDoubleTap(modifier), answer())],
        posts: Vec::new(),
        heard: Vec::new(),
    };
    let tap = |modifiers: Vec<Modifier>, heard: Vec<Event>| Step {
        wait: 0,
        asks: Vec::new(),
        posts: modifiers.into_iter().map(tapped).collect(),
        heard,
    };
    Scenario {
        name: format!(
            "a modifier's double tap, {} `global-hotkey`",
            if allowed { "of" } else { "without" }
        ),
        capabilities: Some(if allowed {
            vec![Capability::GlobalHotkey]
        } else {
            Vec::new()
        }),
        subscriptions: Vec::new(),
        steps: vec![
            watch(Some(Modifier::Ctrl)),
            tap(vec![Modifier::Cmd, Modifier::Ctrl], heard(Modifier::Ctrl)),
            watch(Some(Modifier::Cmd)),
            tap(vec![Modifier::Ctrl, Modifier::Cmd], heard(Modifier::Cmd)),
            watch(None),
            tap(vec![Modifier::Cmd], Vec::new()),
        ],
    }
}

/// A plugin's notices, of no capability: one of its level, a text or a
/// title past its bounds or of a control character refused, and a second
/// one within a second of the last, whether in the same call or later.
fn notices() -> Scenario {
    use lokyr_plugin_sdk::host::{
        LONGEST_NOTICE, LONGEST_NOTICE_TITLE, NOTICE_PAUSE, NoticeLevel, check_notice,
    };
    use lokyr_plugin_sdk::message::NOTICE_PAUSED;
    let notify = |text: &str, level: NoticeLevel, title: Option<&str>| Request::Notify {
        text: text.to_owned(),
        level,
        title: title.map(str::to_owned),
    };
    let bounds = check_notice("", None).unwrap_err().message;
    let wrong = || failed(Code::Failed, &bounds);
    let paused = || failed(Code::Unavailable, NOTICE_PAUSED);
    let wait = |wait: u64| Step {
        wait,
        asks: Vec::new(),
        posts: Vec::new(),
        heard: Vec::new(),
    };
    let long = "x".repeat(LONGEST_NOTICE + 1);
    let long_title = "x".repeat(LONGEST_NOTICE_TITLE + 1);
    Scenario {
        name: "notices".to_owned(),
        capabilities: Some(Vec::new()),
        subscriptions: Vec::new(),
        steps: vec![
            ask(vec![
                (notify("", NoticeLevel::Info, None), wrong()),
                (notify(&long, NoticeLevel::Info, None), wrong()),
                (notify("a\nb", NoticeLevel::Info, None), wrong()),
                (notify("x", NoticeLevel::Info, Some("")), wrong()),
                (notify("x", NoticeLevel::Info, Some(&long_title)), wrong()),
                (notify("Copied", NoticeLevel::Success, None), Response::Done),
                (notify("Again", NoticeLevel::Info, None), paused()),
            ]),
            wait(NOTICE_PAUSE - 1),
            ask(vec![(
                notify("Again", NoticeLevel::Warning, None),
                paused(),
            )]),
            wait(1),
            ask(vec![(
                notify("Not saved", NoticeLevel::Error, Some("Snap")),
                Response::Done,
            )]),
        ],
    }
}

/// The packages' service, of `packages`, Lokyr's own plugins' capability,
/// when `allowed`: a job of each call, of its id, a name that is none and a
/// search that Sleip would take for an option refused, a job's cancel of
/// any id done, and a job's lines and end to the plugin alone; each
/// refused of a plugin that lacks the capability.
fn packages(allowed: bool) -> Scenario {
    let lacks = || {
        failed(
            Code::MissingCapability,
            "the plugin `acme/conformer` lacks the capability `packages`",
        )
    };
    let answer = |response: Response| if allowed { response } else { lacks() };
    let refused = |code: Code, message: &str| {
        if allowed {
            failed(code, message)
        } else {
            lacks()
        }
    };
    let line = Data::Map(BTreeMap::from([
        ("event".to_owned(), Data::Text("installed".to_owned())),
        ("name".to_owned(), Data::Text("sephiroth74/snap".to_owned())),
        ("version".to_owned(), Data::Text("0.1.0".to_owned())),
    ]));
    let ended = vec![
        Event::Package { id: 0, line },
        Event::PackagesEnded { id: 0, ok: true },
    ];
    let mut steps = vec![ask(vec![
        (
            Request::Packages(Packages::List),
            answer(Response::Asking(0)),
        ),
        (
            Request::Packages(Packages::Search {
                query: "snap".to_owned(),
            }),
            answer(Response::Asking(0)),
        ),
        (
            Request::Packages(Packages::Add {
                plugin: "sephiroth74/snap".to_owned(),
                constraint: Some("^0.1".to_owned()),
            }),
            answer(Response::Asking(0)),
        ),
        (
            Request::Packages(Packages::Add {
                plugin: "Snap".to_owned(),
                constraint: None,
            }),
            refused(
                Code::InvalidName,
                "`Snap` is not a plugin's name, `owner/name`",
            ),
        ),
        (
            Request::Packages(Packages::Search {
                query: "--path".to_owned(),
            }),
            refused(
                Code::WrongKind,
                "a search is a text of 256 bytes at most, of no control character, not starting with `-`",
            ),
        ),
        (Request::CancelPackages(NO_JOB), answer(Response::Done)),
        // The plugins, and one of them turned off, of no other's name.
        (Request::Plugins, answer(Response::Plugins(plugins()))),
        (
            Request::SetPluginEnabled {
                plugin: "acme/notes".to_owned(),
                enabled: false,
            },
            answer(Response::Done),
        ),
        (
            Request::SetPluginEnabled {
                plugin: "acme/none".to_owned(),
                enabled: true,
            },
            refused(Code::NotFound, "there is no plugin `acme/none`"),
        ),
    ])];
    if allowed {
        steps.push(Step {
            wait: 0,
            asks: Vec::new(),
            posts: ended.clone(),
            heard: ended,
        });
    }
    Scenario {
        name: format!(
            "the packages' service, {} `packages`",
            if allowed { "of" } else { "without" }
        ),
        capabilities: Some(if allowed {
            vec![Capability::Packages]
        } else {
            Vec::new()
        }),
        subscriptions: Vec::new(),
        steps,
    }
}

/// The automation's requests: one that a script makes, to the plugin of
/// `automation` alone, answered once, a second answer of it and one of a
/// request that never came refused; without the capability, the plugin
/// hears none and answers none.
fn automation(allowed: bool) -> Scenario {
    const ASKED: u64 = 7;
    let request = Event::Automation {
        front: Default::default(),
        id: ASKED,
        client: automation::AutomationClient {
            id: "app:apple:com.apple.ScriptEditor2".to_owned(),
            name: "Script Editor".to_owned(),
            terminal: false,
            waits: false,
            fleeting: false,
        },
        request: automation::AutomationRequest::Workspace,
    };
    let lacks = || {
        failed(
            Code::MissingCapability,
            "the plugin `acme/conformer` lacks the capability `automation`",
        )
    };
    let waits = |id: u64| {
        failed(
            Code::NotFound,
            &format!("there is no automation's request {id} that waits for an answer"),
        )
    };
    let answer = |id: u64| Request::AnswerAutomation {
        id,
        answer: automation::AutomationAnswer::Text("ok".to_owned()),
    };
    let steps = vec![
        Step {
            wait: 0,
            asks: Vec::new(),
            posts: vec![request.clone()],
            heard: if allowed { vec![request] } else { Vec::new() },
        },
        ask(if allowed {
            vec![
                (answer(ASKED), Response::Done),
                (answer(ASKED), waits(ASKED)),
                (answer(ASKED + 1), waits(ASKED + 1)),
            ]
        } else {
            vec![(answer(ASKED), lacks())]
        }),
    ];
    Scenario {
        name: format!(
            "the automation's requests, {} `automation`",
            if allowed { "of" } else { "without" }
        ),
        capabilities: Some(if allowed {
            vec![Capability::Automation]
        } else {
            Vec::new()
        }),
        subscriptions: Vec::new(),
        steps,
    }
}

/// The cells of a pane, an image on the clipboard and a file's save: the
/// selection's cells, of none, and the view's, of `terminal-read`; a PNG on
/// the clipboard in place of its text, of `clipboard-write`, and what is no
/// PNG refused; a save of no capability, on the focused window, a second on
/// it while the first's panel shows refused, a folder's and a file's choice
/// too, a name that is none, a first folder of no path, an extension of a
/// dot and a window not there refused, and the save's end, to the plugin
/// alone.
fn cells_and_saves(world: &World) -> Scenario {
    let png = || Bytes(Image::blank(1.0).png.0);
    let save = |window: Option<WindowId>, name: &str| Request::SaveFile {
        window,
        name: name.to_owned(),
        bytes: png(),
    };
    Scenario {
        name: "the cells, an image on the clipboard and a save".to_owned(),
        capabilities: Some(vec![
            Capability::TerminalRead,
            Capability::ClipboardRead,
            Capability::ClipboardWrite,
        ]),
        subscriptions: Vec::new(),
        steps: vec![
            ask(vec![
                (Request::SelectionCells(world.pane), Response::Cells(None)),
                (
                    Request::ScreenCells(world.pane),
                    Response::Cells(Some(world.screen.clone())),
                ),
                // The view's first two rows, by their numbers; none of a row
                // that the pane does not hold.
                (
                    Request::RowCells {
                        pane: world.pane,
                        first: world.viewport.top,
                        count: 2,
                    },
                    Response::Cells(Some(world.screen.iter().take(2).cloned().collect())),
                ),
                (
                    Request::RowCells {
                        pane: world.pane,
                        first: world.viewport.oldest - 1,
                        count: 2,
                    },
                    Response::Cells(None),
                ),
                (Request::SetClipboardImage(png()), Response::Done),
                (
                    Request::SetClipboardImage(Bytes(b"GIF89a".to_vec())),
                    failed(Code::Failed, "an image is a PNG, of its signature"),
                ),
            ]),
            ask(vec![
                (Request::ClipboardText, Response::Text(None)),
                (save(None, "Lokyr.png"), Response::Asking(0)),
                (
                    save(Some(world.window), "again.png"),
                    failed(Code::Failed, SAVING),
                ),
                // A folder's choice on the window that shows the save's
                // panel, refused alike; a first folder of no path refused.
                (
                    Request::ChooseFolder {
                        window: Some(world.window),
                        start: Some("~/src".to_owned()),
                    },
                    failed(Code::Failed, SAVING),
                ),
                (
                    Request::ChooseFolder {
                        window: None,
                        start: Some("src".to_owned()),
                    },
                    failed(
                        Code::Failed,
                        &check_start_folder("src").unwrap_err().message,
                    ),
                ),
                // A file's choice alike; an extension of a dot refused.
                (
                    Request::ChooseFile {
                        window: Some(world.window),
                        start: None,
                        extensions: vec!["png".to_owned()],
                    },
                    failed(Code::Failed, SAVING),
                ),
                (
                    Request::ChooseFile {
                        window: None,
                        start: None,
                        extensions: vec![".png".to_owned()],
                    },
                    failed(
                        Code::Failed,
                        &check_extensions(&[".png".to_owned()]).unwrap_err().message,
                    ),
                ),
                (
                    save(None, "a/b.png"),
                    failed(
                        Code::Failed,
                        &check_file_name("a/b.png").unwrap_err().message,
                    ),
                ),
                (
                    save(Some(NO_WINDOW), "x.png"),
                    failed(Code::NotFound, "there is no window 999999"),
                ),
                // The world's clipboard back, as the scenarios after it find
                // it.
                (
                    Request::SetClipboardText(CLIPBOARD.to_owned()),
                    Response::Done,
                ),
            ]),
            Step {
                wait: 0,
                asks: Vec::new(),
                posts: vec![Event::Saved {
                    id: 0,
                    path: Some("/tmp/Lokyr.png".to_owned()),
                    error: None,
                }],
                heard: vec![Event::Saved {
                    id: 0,
                    path: Some("/tmp/Lokyr.png".to_owned()),
                    error: None,
                }],
            },
        ],
    }
}

/// The images of cells that a plugin asks for, of no capability: each at
/// the scale asked for or the display's, [`MOST_IMAGES`] a call at most,
/// and those out of their bounds refused, as every host checks them alike.
fn images() -> Scenario {
    let spec = |scale: Option<f32>| ImageSpec {
        rows: vec![
            CellRow {
                text: "ls -la".to_owned(),
                runs: vec![StyleRun {
                    first: 0,
                    last: 1,
                    style: TextStyle {
                        foreground: Some(Color::Palette(2)),
                        bold: true,
                        ..TextStyle::default()
                    },
                }],
            },
            CellRow {
                text: "日本 é".to_owned(),
                runs: Vec::new(),
            },
        ],
        title: Some("~ — zsh".to_owned()),
        buttons: true,
        rounded: true,
        shadow: true,
        padding: 32.0,
        background: ImageBackground::Rgb(40, 44, 52),
        scale,
        keep: false,
        min_columns: Some(80),
        min_rows: Some(4),
    };
    let rendered = |scale: Option<f32>| {
        (
            Request::RenderImage(spec(scale)),
            Response::Image(Image::blank(scale.unwrap_or(2.0))),
        )
    };
    let mut asks: Vec<(Request, Response)> = (0..MOST_IMAGES)
        .map(|at| rendered((at == 1).then_some(3.0)))
        .collect();
    asks.push((
        Request::RenderImage(spec(None)),
        failed(Code::Failed, IMAGES_BOUND),
    ));
    let refused = |image: ImageSpec| {
        let message = image.check().unwrap_err().message;
        (Request::RenderImage(image), failed(Code::Failed, &message))
    };
    let wrong = vec![
        refused(ImageSpec::default()),
        refused(ImageSpec {
            rows: vec![CellRow {
                text: "a\u{1b}[31mb".to_owned(),
                runs: Vec::new(),
            }],
            ..spec(None)
        }),
        refused(ImageSpec {
            padding: 300.0,
            ..spec(None)
        }),
        refused(ImageSpec {
            scale: Some(8.0),
            ..spec(None)
        }),
        refused(ImageSpec {
            min_columns: Some(2000),
            ..spec(None)
        }),
        rendered(Some(1.0)),
        // Kept, by an id that the trace tells as 0, and let go.
        (
            Request::RenderImage(ImageSpec {
                keep: true,
                ..spec(Some(2.0))
            }),
            Response::Image(Image {
                id: Some(0),
                ..Image::blank(2.0)
            }),
        ),
        (Request::DropImage(1), Response::Done),
        (Request::DropImage(999), Response::Done),
    ];
    Scenario {
        name: "the images of cells, of no capability, bounded".to_owned(),
        capabilities: Some(Vec::new()),
        subscriptions: Vec::new(),
        steps: vec![ask(asks), ask(wrong)],
    }
}

/// The changes of a tab that the plugin hears, of a plugin that reads the
/// processes, `reads`, or not: each change of its title or its color one,
/// as its look changes, none of a title given again; and to a plugin that
/// does not read the processes, the changes of what it can read alone, two
/// of one call one, as it learnt the tab as it activated.
fn tab_changes(world: &World, reads: bool) -> Scenario {
    let t = world.tab;
    let title = |title: Option<&str>| Request::SetTabTitle {
        tab: t,
        title: title.map(str::to_owned),
    };
    let color = |color: Option<Color>| Request::SetTabColor { tab: t, color };
    let changed = || Event::Workspace(WorkspaceEvent::TabChanged { tab: t });
    let changes = |two: usize| -> Vec<Event> {
        (0..if reads { two } else { 1 })
            .map(|_| changed())
            .collect()
    };
    let step = |asks: Vec<(Request, Response)>, heard: Vec<Event>| Step {
        wait: 0,
        asks,
        posts: Vec::new(),
        heard,
    };
    Scenario {
        name: format!(
            "a tab's changes, to a plugin that {} the processes",
            if reads { "reads" } else { "does not read" }
        ),
        capabilities: (!reads).then(|| vec![Capability::PaneView]),
        subscriptions: vec!["tab-changed".to_owned()],
        steps: vec![
            step(
                vec![(title(Some("named")), Response::Done)],
                vec![changed()],
            ),
            step(vec![(title(Some("named")), Response::Done)], Vec::new()),
            step(
                vec![
                    (title(Some("other")), Response::Done),
                    (color(Some(Color::Rgb(200, 30, 40))), Response::Done),
                ],
                changes(2),
            ),
            step(
                vec![(title(None), Response::Done), (color(None), Response::Done)],
                changes(2),
            ),
        ],
    }
}

/// The changes of a pane that the plugin hears, of a plugin that reads the
/// processes, `reads`, or not: each one; and to a plugin that does not
/// read them, none of a pane whose program's title, all that it reads of
/// it, did not change, as of its folder or its program.
fn pane_changes(world: &World, reads: bool) -> Scenario {
    let changed = || {
        Event::Workspace(WorkspaceEvent::PaneChanged {
            pane: world.pane,
            tab: world.tab,
        })
    };
    let step = || Step {
        wait: 0,
        asks: Vec::new(),
        posts: vec![changed()],
        heard: if reads { vec![changed()] } else { Vec::new() },
    };
    Scenario {
        name: format!(
            "a pane's changes, to a plugin that {} the processes",
            if reads { "reads" } else { "does not read" }
        ),
        capabilities: (!reads).then(|| vec![Capability::PaneView]),
        subscriptions: vec!["pane-changed".to_owned()],
        steps: vec![step(), step()],
    }
}

/// The bounds of a call: its searches, [`MOST_SEARCHES`] at most, each of
/// the pane's ending the one before, whose event the plugin never hears;
/// and its writes and its requests of the app's together,
/// [`MOST_WRITES`] at most.
fn bounds(world: &World) -> Scenario {
    let search = || Request::Search {
        pane: world.pane,
        query: SearchQuery {
            text: "now".to_owned(),
            ..SearchQuery::default()
        },
    };
    let mut searches: Vec<(Request, Response)> = (0..MOST_SEARCHES)
        .map(|_| (search(), Response::Searching(0)))
        .collect();
    searches.push((
        search(),
        failed(
            Code::Failed,
            &format!("a call starts {MOST_SEARCHES} searches at most"),
        ),
    ));
    let half = MOST_WRITES / 2;
    let mut writes: Vec<(Request, Response)> = (0..half)
        .map(|_| {
            (
                Request::SetTabTitle {
                    tab: world.tab,
                    title: None,
                },
                Response::Done,
            )
        })
        .collect();
    let open = || Request::Open("https://lokyr.dev/x".to_owned());
    writes.extend((half..MOST_WRITES).map(|_| (open(), Response::Done)));
    let past = format!(
        "a call writes and asks the app {MOST_WRITES} times at most, which apply as it returns"
    );
    writes.push((open(), failed(Code::Failed, &past)));
    writes.push((
        Request::SetTabTitle {
            tab: world.tab,
            title: None,
        },
        failed(Code::Failed, &past),
    ));
    Scenario {
        name: "a call's searches and its writes with its requests of the app's, bounded".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![
            Step {
                wait: 0,
                asks: searches,
                posts: Vec::new(),
                heard: vec![Event::Searched {
                    id: 0,
                    pane: world.pane,
                    matches: vec![SearchMatch {
                        first: (24, world.row),
                        last: (26, world.row),
                    }],
                    count: 1,
                    done: true,
                }],
            },
            ask(writes),
            ask(vec![(Request::EndSearch(NO_SEARCH), Response::Done)]),
        ],
    }
}

/// The bytes that a plugin's declarations hold together, over its calls: a
/// key, a menu item and a subscription past them refused, a subscription's
/// whole list too, until the keys taken away leave room.
fn declared_bytes() -> Scenario {
    let long = |bytes: usize| "x".repeat(bytes);
    let half = MOST_DECLARED_BYTES / 2;
    let bind = |keys: &str, bytes: usize| {
        Request::Bind(Binding {
            keys: keys.to_owned(),
            command: "conformer.say".to_owned(),
            args: Args::from([("text".to_owned(), Value::String(long(bytes)))]),
            when: None,
        })
    };
    let hears = |bytes: usize| {
        let long = format!("conformer.{}", long(bytes));
        Request::Subscribe(vec!["conformer.short".to_owned(), long])
    };
    let say = Command {
        name: "conformer.say".to_owned(),
        title: "Say".to_owned(),
        params: vec![Param {
            name: "text".to_owned(),
            kind: Kind::String,
            default: None,
        }],
        ..ask_command()
    };
    let past = || failed(Code::Failed, DECLARED_BYTES_BOUND);
    Scenario {
        name: "the bytes of a plugin's declarations, bounded over its calls".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![
            ask(vec![
                (Request::RegisterCommand(say), Response::Done),
                (bind("cmd+k", half), Response::Done),
            ]),
            ask(vec![
                (bind("cmd+shift+k", half), past()),
                (hears(half), past()),
                (
                    Request::AddMenuItem(MenuItem {
                        place: MenuPlace::PaneContext,
                        command: "conformer.say".to_owned(),
                        args: Args::from([("text".to_owned(), Value::String(long(half)))]),
                        title: None,
                        submenu: None,
                        ticked: false,
                    }),
                    past(),
                ),
                // The key made already changes nothing, nor counts again.
                (bind("cmd+k", half), Response::Done),
                (bind("cmd+shift+k", half - 4096), Response::Done),
            ]),
            ask(vec![
                (hears(4096), past()),
                (Request::Unbind("cmd+k".to_owned()), Response::Done),
                (hears(4096), Response::Done),
                (hears(4096), Response::Done),
                (bind("cmd+k", half), past()),
            ]),
        ],
    }
}

/// A call's panes, sixteen at most: of seventeen new tabs, the last
/// refused.
fn panes_a_call(world: &World) -> Scenario {
    let new_tab = || Request::NewTab {
        environment: Default::default(),
        window: world.window,
        index: None,
        directory: None,
    };
    let mut asks: Vec<(Request, Response)> = (0..u64::try_from(MOST_PANES_A_CALL).unwrap())
        .map(|k| {
            (
                new_tab(),
                Response::Tab {
                    tab: tab(k),
                    pane: pane(k),
                },
            )
        })
        .collect();
    asks.push((
        new_tab(),
        failed(
            Code::Failed,
            &format!("a call opens {MOST_PANES_A_CALL} panes at most, each a shell of its own"),
        ),
    ));
    Scenario {
        name: "a call's panes, sixteen at most".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![ask(asks)],
    }
}

/// What a tab bar's plugin asks of a tab: a title and a color of its own,
/// which a read of the tabs gives, and back; a text that the user is asked
/// for, whose answer comes to the plugin alone; its bar's place, which a
/// later call reads; and what of them is refused.
fn tabs(world: &World) -> Scenario {
    let (w, t, p) = (world.window, world.tab, world.pane);
    let info = |title: &str, color| TabInfo {
        id: t,
        window: w,
        kind: lokyr_plugin_sdk::host::TabKind::Terminal,
        title: title.to_owned(),
        color,
        active: true,
        focused: p,
        panes: vec![p],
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
    let other = |id, active, pane| TabInfo {
        id,
        active,
        focused: pane,
        panes: vec![pane],
        ..info("", None)
    };
    let red = Color::Rgb(200, 30, 40);
    let answer = Event::Answered {
        id: 0,
        text: Some("work".to_owned()),
    };
    let chosen = Event::Chosen {
        id: 0,
        button: Some(1),
    };
    Scenario {
        name: "a tab's own title and color, and a question".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::SetTabTitle {
                            tab: t,
                            title: Some("named".to_owned()),
                        },
                        Response::Done,
                    ),
                    (
                        Request::SetTabColor {
                            tab: t,
                            color: Some(red),
                        },
                        Response::Done,
                    ),
                    (
                        Request::SetTabColor {
                            tab: t,
                            color: Some(Color::Palette(1)),
                        },
                        failed(
                            Code::Failed,
                            "a tab's color is an RGB one, not one of the palette's",
                        ),
                    ),
                    (
                        Request::SetTabTitle {
                            tab: NO_TAB,
                            title: None,
                        },
                        failed(Code::NotFound, "there is no tab 999999"),
                    ),
                    (
                        Request::AskText {
                            window: None,
                            message: "The tab's title".to_owned(),
                            detail: String::new(),
                            text: "named".to_owned(),
                        },
                        Response::Asking(0),
                    ),
                    (
                        Request::AskText {
                            window: Some(NO_WINDOW),
                            message: "The tab's title".to_owned(),
                            detail: String::new(),
                            text: String::new(),
                        },
                        failed(Code::NotFound, "there is no window 999999"),
                    ),
                    // A question of buttons, while the text's waits for its
                    // answer, as a plugin asks one at a time, and one of
                    // none.
                    (
                        Request::AskChoice {
                            window: None,
                            message: "Close it?".to_owned(),
                            detail: String::new(),
                            buttons: vec!["Close".to_owned(), "Cancel".to_owned()],
                        },
                        failed(Code::Unavailable, lokyr_plugin_sdk::host::QUESTION_OPEN),
                    ),
                    (
                        Request::AskChoice {
                            window: None,
                            message: "Close it?".to_owned(),
                            detail: String::new(),
                            buttons: Vec::new(),
                        },
                        failed(Code::Failed, "a question has from 1 to 4 buttons, not 0"),
                    ),
                ],
                posts: vec![answer.clone(), chosen.clone()],
                heard: vec![answer, chosen],
            },
            ask(vec![
                (
                    Request::Tabs(w),
                    Response::Tabs(vec![info("named", Some(red))]),
                ),
                (
                    Request::SetTabTitle {
                        tab: t,
                        title: None,
                    },
                    Response::Done,
                ),
                (
                    Request::SetTabColor {
                        tab: t,
                        color: None,
                    },
                    Response::Done,
                ),
            ]),
            ask(vec![(
                Request::Tabs(w),
                Response::Tabs(vec![info("", None)]),
            )]),
            // Pinned, which a read of the tabs gives, and back; a tab not
            // there refused.
            ask(vec![
                (
                    Request::SetTabPinned {
                        tab: t,
                        pinned: true,
                    },
                    Response::Done,
                ),
                (
                    Request::SetTabPinned {
                        tab: NO_TAB,
                        pinned: true,
                    },
                    failed(Code::NotFound, "there is no tab 999999"),
                ),
            ]),
            ask(vec![
                (
                    Request::Tabs(w),
                    Response::Tabs(vec![TabInfo {
                        pinned: true,
                        ..info("", None)
                    }]),
                ),
                (
                    Request::SetTabPinned {
                        tab: t,
                        pinned: false,
                    },
                    Response::Done,
                ),
            ]),
            ask(vec![(
                Request::Tabs(w),
                Response::Tabs(vec![info("", None)]),
            )]),
            // Its tab bar's place, which a later call reads, a column's
            // width within its limits.
            ask(vec![
                (
                    Request::SetTabBarPlace(BarPlace::Left { width: 200.0 }),
                    Response::Done,
                ),
                (
                    Request::SetTabBarPlace(BarPlace::Right { width: 10.0 }),
                    failed(
                        Code::Failed,
                        "a tab bar's column is from 60 to 600 points wide, not 10",
                    ),
                ),
                (
                    Request::TabBarPlace,
                    Response::TabBarPlace(BarPlace::Titlebar),
                ),
            ]),
            ask(vec![
                (
                    Request::TabBarPlace,
                    Response::TabBarPlace(BarPlace::Left { width: 200.0 }),
                ),
                (Request::SetTabBarPlace(BarPlace::Titlebar), Response::Done),
                // A window's own place, its title in its titlebar, and
                // none of a window not there.
                (
                    Request::SetWindowTabBarPlace {
                        window: w,
                        place: Some(BarPlace::Title),
                    },
                    Response::Done,
                ),
                (
                    Request::SetWindowTabBarPlace {
                        window: NO_WINDOW,
                        place: None,
                    },
                    failed(Code::NotFound, "there is no window 999999"),
                ),
                (
                    Request::SetWindowTabBarPlace {
                        window: w,
                        place: None,
                    },
                    Response::Done,
                ),
                // The panes' fade, of a share, and the keyboard that follows
                // the pointer, and back.
                (Request::SetInactiveDim(0.15), Response::Done),
                (
                    Request::SetInactiveDim(2.0),
                    failed(Code::Failed, DIM_RANGE),
                ),
                (Request::SetFocusFollowsMouse(true), Response::Done),
                (Request::SetInactiveDim(0.0), Response::Done),
                (Request::SetFocusFollowsMouse(false), Response::Done),
                // The plugin's suggestions in place of the shells' own, and
                // the shells' back.
                (Request::ReplaceShellSuggestions(true), Response::Done),
                (Request::ReplaceShellSuggestions(false), Response::Done),
                // The panes' look, plain, and back to cards.
                (
                    Request::SetPaneLook(lokyr_plugin_sdk::host::PaneLook::Plain),
                    Response::Done,
                ),
                (
                    Request::SetPaneLook(lokyr_plugin_sdk::host::PaneLook::Cards),
                    Response::Done,
                ),
                // The plugin's own icons of programs, of the host's icons
                // alone.
                (
                    Request::SetProgramIcons(BTreeMap::from([(
                        "lazydocker".to_owned(),
                        "docker".to_owned(),
                    )])),
                    Response::Done,
                ),
                (
                    Request::SetProgramIcons(BTreeMap::from([(
                        "lazydocker".to_owned(),
                        "crab".to_owned(),
                    )])),
                    failed(Code::Failed, "`crab` is not one of the host's icons"),
                ),
                (Request::SetProgramIcons(BTreeMap::new()), Response::Done),
                (
                    Request::SetBlockLooks(lokyr_plugin_sdk::host::BlockLooks {
                        bars: true,
                        dividers: true,
                        failed_tint: false,
                        prompt_rows: false,
                        spacing: false,
                        header_while_running: lokyr_plugin_sdk::host::HeaderWhileRunning::Auto,
                    }),
                    Response::Done,
                ),
                (
                    Request::SetBlockLooks(lokyr_plugin_sdk::host::BlockLooks::default()),
                    Response::Done,
                ),
                (
                    suggest(world.pane, Some("git status".to_owned())),
                    Response::Done,
                ),
                (suggest(world.pane, None), Response::Done),
                (
                    suggest(NO_PANE, None),
                    failed(Code::NotFound, "there is no pane 999999"),
                ),
                (
                    suggest(world.pane, Some(String::new())),
                    failed(
                        Code::Failed,
                        "a suggested line is of 1 to 4096 bytes, not 0",
                    ),
                ),
                (
                    suggest(world.pane, Some("git status\n".to_owned())),
                    failed(
                        Code::Failed,
                        "a suggested line holds no control character, nor one that hides",
                    ),
                ),
            ]),
            // A drag of its column's edge, told to it alone.
            Step {
                wait: 0,
                asks: Vec::new(),
                posts: vec![Event::TabBarResized { width: 240.0 }],
                heard: vec![Event::TabBarResized { width: 240.0 }],
            },
            // The keys of a command of its arguments, as the platform writes
            // them, and none of others.
            ask(vec![
                (
                    Request::KeysOf {
                        command: "tabs.goto".to_owned(),
                        args: Args::from([("index".to_owned(), Value::Integer(1))]),
                    },
                    Response::Text(Some("⌘1".to_owned())),
                ),
                (
                    Request::KeysOf {
                        command: "tabs.goto".to_owned(),
                        args: Args::from([("index".to_owned(), Value::Integer(2))]),
                    },
                    Response::Text(None),
                ),
                // A message that its catalogs lack, none on either host.
                (
                    Request::Message {
                        id: "tab-untitled".to_owned(),
                        args: BTreeMap::from([("index".to_owned(), Data::Integer(2))]),
                    },
                    Response::Text(None),
                ),
            ]),
            // The tabs in the order of their use: one before the window's
            // first, never shown; one after it, shown; and one that went to
            // a window of its own, which showed it, and came back behind
            // the shown one; the window's first, used as its window opened,
            // before the one never shown.
            ask(vec![
                (
                    Request::NewTab {
                        environment: Default::default(),
                        window: w,
                        index: Some(0),
                        directory: None,
                    },
                    Response::Tab {
                        tab: tab(0),
                        pane: pane(0),
                    },
                ),
                (
                    Request::NewTab {
                        environment: Default::default(),
                        window: w,
                        index: None,
                        directory: None,
                    },
                    Response::Tab {
                        tab: tab(1),
                        pane: pane(1),
                    },
                ),
                (
                    Request::NewTab {
                        environment: Default::default(),
                        window: w,
                        index: None,
                        directory: None,
                    },
                    Response::Tab {
                        tab: tab(2),
                        pane: pane(2),
                    },
                ),
                (Request::ActivateTab(tab(1)), Response::Done),
            ]),
            ask(vec![(
                Request::TabToNewWindow {
                    tab: tab(2),
                    at: None,
                },
                Response::Done,
            )]),
            ask(vec![(
                Request::MoveTab {
                    tab: tab(2),
                    window: w,
                    index: 3,
                },
                Response::Done,
            )]),
            ask(vec![
                (
                    Request::RecentTabs(w),
                    Response::Tabs(vec![
                        other(tab(2), false, pane(2)),
                        other(tab(1), true, pane(1)),
                        TabInfo {
                            active: false,
                            ..info("", None)
                        },
                        other(tab(0), false, pane(0)),
                    ]),
                ),
                (
                    Request::CloseTab {
                        tab: tab(0),
                        ask: false,
                        keep: 0,
                    },
                    Response::Done,
                ),
                (
                    Request::CloseTab {
                        tab: tab(1),
                        ask: false,
                        keep: 0,
                    },
                    Response::Done,
                ),
                (
                    Request::CloseTab {
                        tab: tab(2),
                        ask: false,
                        keep: 0,
                    },
                    Response::Done,
                ),
            ]),
            ask(vec![(
                Request::Tabs(w),
                Response::Tabs(vec![info("", None)]),
            )]),
        ],
    }
}

/// A group that no host holds.
const NO_GROUP: GroupId = GroupId(999_999);

/// A session that no host holds.
const NO_SESSION: SessionId = SessionId(999_999);

/// The sessions: the one that the host starts in, of the world's window; a
/// session made, active as it is made, of its first window to come, which
/// a later write of the same call switches to; what is refused; and a
/// switch back, each session's change told, the one left first.
fn sessions(world: &World) -> Scenario {
    let w = world.window;
    let changed = |k| {
        Event::Workspace(WorkspaceEvent::SessionChanged {
            session: session(k),
        })
    };
    let info = |k, name: &str, active, windows| SessionInfo {
        id: session(k),
        name: name.to_owned(),
        active,
        windows,
        folder: None,
    };
    // The folder of the session made, `~` expanded.
    let src = format!(
        "{}/src",
        std::env::home_dir().unwrap_or_default().to_string_lossy()
    );
    let new = |name: &str, directory: Option<&str>| Request::NewSession {
        name: name.to_owned(),
        directory: directory.map(str::to_owned),
    };
    Scenario {
        name: "the sessions".to_owned(),
        capabilities: None,
        subscriptions: vec!["session-changed".to_owned()],
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Sessions,
                        Response::Sessions(vec![info(0, "", true, vec![w])]),
                    ),
                    (new("work", Some("~/src")), Response::Session(session(1))),
                    (Request::SwitchSession(session(1)), Response::Done),
                    (
                        new(&"x".repeat(257), None),
                        failed(
                            Code::Failed,
                            "a session's name is 256 characters at most, not 257",
                        ),
                    ),
                    (
                        new("a\nb", None),
                        failed(Code::Failed, "a session's name holds no control character"),
                    ),
                    (
                        new("", Some("src")),
                        failed(
                            Code::Failed,
                            "`src` is not a path that is absolute or from `~`",
                        ),
                    ),
                    (
                        Request::SwitchSession(NO_SESSION),
                        failed(Code::NotFound, "there is no session 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed(0), changed(1)],
            },
            // The session made first, of no window yet, and a quick window,
            // of no session, opened in it.
            ask(vec![
                (
                    Request::Sessions,
                    Response::Sessions(vec![
                        SessionInfo {
                            folder: Some(src.clone()),
                            ..info(1, "work", true, Vec::new())
                        },
                        info(0, "", false, vec![w]),
                    ]),
                ),
                (
                    Request::OpenQuickWindow {
                        place: QuickPlace::default(),
                        directory: None,
                    },
                    Response::Window(Some(window(0))),
                ),
            ]),
            // A tab of it split, then a pane and a tab out of it, each in a
            // window of the session that shows.
            ask(vec![
                (
                    Request::NewTab {
                        environment: Default::default(),
                        window: window(0),
                        index: None,
                        directory: None,
                    },
                    Response::Tab {
                        tab: tab(0),
                        pane: pane(0),
                    },
                ),
                (
                    Request::Split {
                        environment: Default::default(),
                        pane: pane(0),
                        direction: Direction::Vertical,
                        side: Side::Second,
                        directory: None,
                    },
                    Response::Pane(Some(pane(1))),
                ),
                (Request::PaneToNewWindow(pane(1)), Response::Done),
                (
                    Request::TabToNewWindow {
                        tab: tab(0),
                        at: None,
                    },
                    Response::Done,
                ),
            ]),
            // Back to the first, the second hidden of its two windows.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Sessions,
                        Response::Sessions(vec![
                            SessionInfo {
                                folder: Some(src.clone()),
                                ..info(1, "work", true, vec![window(1), window(2)])
                            },
                            info(0, "", false, vec![w]),
                        ]),
                    ),
                    (Request::SwitchSession(session(0)), Response::Done),
                ],
                posts: Vec::new(),
                heard: vec![changed(1), changed(0)],
            },
            ask(vec![
                (
                    Request::Sessions,
                    Response::Sessions(vec![
                        info(0, "", true, vec![w]),
                        SessionInfo {
                            folder: Some(src.clone()),
                            ..info(1, "work", false, vec![window(1), window(2)])
                        },
                    ]),
                ),
                // Of the config's folders, none, and no shell told one.
                (
                    Request::SessionFolders,
                    Response::SessionFolders(SessionFolders {
                        home: std::env::home_dir().map(|home| home.to_string_lossy().into_owned()),
                        ..SessionFolders::default()
                    }),
                ),
                // Of no look at the tailnet yet, as either host's.
                (
                    Request::TailnetHosts,
                    Response::TailnetHosts(Box::default()),
                ),
                // Of no ssh folder of the kernel's host, nor hosts of the
                // fake's.
                (Request::SshHosts, Response::SshHosts(Vec::new())),
            ]),
            // The hidden session's last window closed: it goes, the one that
            // shows staying.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::ClosePane {
                            pane: pane(1),
                            ask: false,
                        },
                        Response::Done,
                    ),
                    (
                        Request::CloseTab {
                            tab: tab(0),
                            ask: false,
                            keep: 0,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed(1)],
            },
            // A session of a window out of the quick one, whose last window
            // closes as it shows: it goes, the first one shown again.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Sessions,
                        Response::Sessions(vec![info(0, "", true, vec![w])]),
                    ),
                    (new("again", None), Response::Session(session(2))),
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: window(0),
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(1),
                            pane: pane(2),
                        },
                    ),
                    (
                        Request::TabToNewWindow {
                            tab: tab(1),
                            at: None,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed(0), changed(2)],
            },
            Step {
                wait: 0,
                asks: vec![(
                    Request::CloseTab {
                        tab: tab(1),
                        ask: false,
                        keep: 0,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: vec![changed(2), changed(0), changed(2)],
            },
            // Two sessions made in one call: the first, of no window, goes
            // as the second takes its place, which goes in turn as the
            // switch back leaves it of none.
            Step {
                wait: 0,
                asks: vec![
                    (new("one", None), Response::Session(session(3))),
                    (new("two", None), Response::Session(session(4))),
                ],
                posts: Vec::new(),
                heard: vec![changed(0), changed(3), changed(3), changed(4), changed(3)],
            },
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Sessions,
                        Response::Sessions(vec![
                            info(4, "two", true, Vec::new()),
                            info(0, "", false, vec![w]),
                        ]),
                    ),
                    (Request::SwitchSession(session(0)), Response::Done),
                ],
                posts: Vec::new(),
                heard: vec![changed(4), changed(0), changed(4)],
            },
            ask(vec![(
                Request::Sessions,
                Response::Sessions(vec![info(0, "", true, vec![w])]),
            )]),
        ],
    }
}

/// A window's broadcast of the typed input: to its tab's panes, the world's
/// pane left out, read back, then off again, each change told; a paste as
/// the user's into a pane not there, and a window not there, refused. And
/// the world's tab's floating panes, none, which show.
fn broadcast(world: &World) -> Scenario {
    let (w, p) = (world.window, world.pane);
    let changed = Event::Workspace(WorkspaceEvent::BroadcastChanged { window: w });
    Scenario {
        name: "the broadcast".to_owned(),
        capabilities: None,
        subscriptions: vec!["broadcast-changed".to_owned()],
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Broadcast(w),
                        Response::Broadcast(Broadcast::default()),
                    ),
                    (
                        Request::SetBroadcast {
                            window: w,
                            to: BroadcastTo::Tab,
                        },
                        Response::Done,
                    ),
                    (
                        Request::SetPaneBroadcast {
                            pane: p,
                            left_out: true,
                        },
                        Response::Done,
                    ),
                    (
                        Request::PasteBroadcast {
                            pane: NO_PANE,
                            text: "ls".to_owned(),
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::SendTextBroadcast {
                            pane: p,
                            text: "\u{15}".to_owned(),
                        },
                        Response::Done,
                    ),
                    (
                        Request::SendTextBroadcast {
                            pane: NO_PANE,
                            text: "\u{15}".to_owned(),
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed.clone(), changed.clone()],
            },
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Broadcast(w),
                        Response::Broadcast(Broadcast {
                            to: BroadcastTo::Tab,
                            left_out: vec![p],
                        }),
                    ),
                    (
                        Request::SetBroadcast {
                            window: w,
                            to: BroadcastTo::Off,
                        },
                        Response::Done,
                    ),
                    (
                        Request::SetPaneBroadcast {
                            pane: p,
                            left_out: false,
                        },
                        Response::Done,
                    ),
                    (
                        Request::SetBroadcast {
                            window: NO_WINDOW,
                            to: BroadcastTo::Window,
                        },
                        failed(Code::NotFound, "there is no window 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed.clone(), changed],
            },
            ask(vec![
                (
                    Request::Broadcast(w),
                    Response::Broadcast(Broadcast::default()),
                ),
                (
                    Request::FloatingPanes(world.tab),
                    Response::FloatingPanes(FloatingPanes {
                        shown: true,
                        panes: Vec::new(),
                    }),
                ),
                (
                    Request::FloatingPanes(NO_TAB),
                    failed(Code::NotFound, "there is no tab 999999"),
                ),
            ]),
        ],
    }
}

/// A plugin's popups: one over the focused window's active tab, which a
/// later write of the call closes, its close heard of no status, as its
/// command ran still; one of a window, a folder and shares, which moves
/// to no window, closed too; and what is refused: a blank command, a share
/// past the room, a window that is not there.
fn popups(world: &World) -> Scenario {
    let open = |window, command: &str, folder: Option<&str>, width, height| Request::OpenPopup {
        window,
        command: command.to_owned(),
        folder: folder.map(str::to_owned),
        width,
        height,
    };
    Scenario {
        name: "the popups".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![Step {
            wait: 0,
            asks: vec![
                (
                    open(None, "lazygit", None, None, None),
                    Response::Pane(Some(pane(0))),
                ),
                (
                    Request::ClosePane {
                        pane: pane(0),
                        ask: false,
                    },
                    Response::Done,
                ),
                (
                    open(Some(world.window), "fzf", Some("~"), Some(0.5), Some(0.4)),
                    Response::Pane(Some(pane(1))),
                ),
                (
                    Request::PaneToNewWindow(pane(1)),
                    failed(Code::Failed, "a popup stays over its tab"),
                ),
                (
                    open(None, "  ", None, None, None),
                    failed(Code::Failed, "a popup's command is something past blanks"),
                ),
                (
                    open(None, "ls", None, Some(1.5), None),
                    failed(
                        Code::Failed,
                        "a popup's width and height are shares of its tab's room, past 0 and 1 at most, not 1.5",
                    ),
                ),
                (
                    open(Some(NO_WINDOW), "ls", None, None, None),
                    failed(Code::NotFound, "there is no window 999999"),
                ),
                (
                    Request::ClosePane {
                        pane: pane(1),
                        ask: false,
                    },
                    Response::Done,
                ),
            ],
            posts: Vec::new(),
            heard: vec![
                Event::PopupClosed {
                    pane: pane(0),
                    status: None,
                },
                Event::PopupClosed {
                    pane: pane(1),
                    status: None,
                },
            ],
        }],
    }
}

/// A window's groups of tabs: one made of two tabs apart, which come next
/// to one another, renamed by a later write of the same call; a tab added
/// and taken out, its color taken away; folded, as the window shows a tab
/// out of it, and unfolded as it shows one of its own; taken apart; and
/// what is refused, each group's change told.
fn groups(world: &World) -> Scenario {
    let (w, t, p) = (world.window, world.tab, world.pane);
    let blue = Color::Rgb(52, 120, 246);
    let changed = Event::Workspace(WorkspaceEvent::GroupChanged {
        group: group(0),
        window: w,
    });
    let fresh = Event::Workspace(WorkspaceEvent::GroupChanged {
        group: group(1),
        window: w,
    });
    let info = |id, active, focused, group| TabInfo {
        id,
        window: w,
        kind: lokyr_plugin_sdk::host::TabKind::Terminal,
        title: String::new(),
        color: None,
        active,
        focused,
        panes: vec![focused],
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
        group,
        broadcast: false,
        read_only: Vec::new(),
        tmux: false,
    };
    let shown = |name: &str, color, folded, tabs| GroupInfo {
        id: group(0),
        window: w,
        name: name.to_owned(),
        color,
        folded,
        tabs,
    };
    Scenario {
        name: "a window's groups of tabs".to_owned(),
        capabilities: None,
        subscriptions: vec!["group-changed".to_owned()],
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(0),
                            pane: pane(0),
                        },
                    ),
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(1),
                            pane: pane(1),
                        },
                    ),
                    (
                        Request::NewGroup {
                            tabs: vec![t, tab(1)],
                            name: "work".to_owned(),
                            color: Some(blue),
                        },
                        Response::Group(group(0)),
                    ),
                    (
                        Request::RenameGroup {
                            group: group(0),
                            name: "build".to_owned(),
                        },
                        Response::Done,
                    ),
                    (
                        Request::NewGroup {
                            tabs: Vec::new(),
                            name: String::new(),
                            color: None,
                        },
                        failed(Code::Failed, "a group has one tab at least"),
                    ),
                    (
                        Request::NewGroup {
                            tabs: vec![NO_TAB],
                            name: String::new(),
                            color: None,
                        },
                        failed(Code::NotFound, "there is no tab 999999"),
                    ),
                    (
                        Request::NewGroup {
                            tabs: vec![t],
                            name: "x".repeat(257),
                            color: None,
                        },
                        failed(
                            Code::Failed,
                            "a group's name is 256 characters at most, not 257",
                        ),
                    ),
                    (
                        Request::NewGroup {
                            tabs: vec![t],
                            name: String::new(),
                            color: Some(Color::Palette(1)),
                        },
                        failed(
                            Code::Failed,
                            "a group's color is an RGB one, not one of the palette's",
                        ),
                    ),
                    (
                        Request::AddToGroup {
                            tab: tab(0),
                            group: NO_GROUP,
                        },
                        failed(Code::NotFound, "there is no group 999999"),
                    ),
                    (
                        Request::RenameGroup {
                            group: group(0),
                            name: "a\nb".to_owned(),
                        },
                        failed(Code::Failed, "a group's name holds no control character"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed.clone(), changed.clone()],
            },
            // Next to one another, the tab between them after them.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Groups(w),
                        Response::Groups(vec![shown("build", Some(blue), false, vec![t, tab(1)])]),
                    ),
                    (
                        Request::Tabs(w),
                        Response::Tabs(vec![
                            info(t, true, p, Some(group(0))),
                            info(tab(1), false, pane(1), Some(group(0))),
                            info(tab(0), false, pane(0), None),
                        ]),
                    ),
                    (
                        Request::AddToGroup {
                            tab: tab(0),
                            group: group(0),
                        },
                        Response::Done,
                    ),
                    (
                        Request::SetGroupColor {
                            group: group(0),
                            color: None,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed.clone(), changed.clone()],
            },
            // A tab taken out; folded, the window shows the tab after it.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Groups(w),
                        Response::Groups(vec![shown(
                            "build",
                            None,
                            false,
                            vec![t, tab(1), tab(0)],
                        )]),
                    ),
                    (Request::RemoveFromGroup(tab(0)), Response::Done),
                    (
                        Request::FoldGroup {
                            group: group(0),
                            folded: true,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed.clone(), changed.clone()],
            },
            // Shown, one of its tabs unfolds it; taken apart, its tabs
            // stay; the scenario's tabs closed.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Groups(w),
                        Response::Groups(vec![shown("build", None, true, vec![t, tab(1)])]),
                    ),
                    (Request::ActivateTab(t), Response::Done),
                    (Request::Ungroup(group(0)), Response::Done),
                    (
                        Request::CloseTab {
                            tab: tab(0),
                            ask: false,
                            keep: 0,
                        },
                        Response::Done,
                    ),
                    (
                        Request::CloseTab {
                            tab: tab(1),
                            ask: false,
                            keep: 0,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![changed.clone(), changed],
            },
            // A pinned tab refused; a group of a tab that the same call
            // opens, which goes with its last tab.
            ask(vec![(
                Request::SetTabPinned {
                    tab: t,
                    pinned: true,
                },
                Response::Done,
            )]),
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::NewGroup {
                            tabs: vec![t],
                            name: String::new(),
                            color: None,
                        },
                        failed(
                            Code::Failed,
                            &format!("the tab {} is pinned, which no group takes", t.0),
                        ),
                    ),
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(2),
                            pane: pane(2),
                        },
                    ),
                    (
                        Request::NewGroup {
                            tabs: vec![tab(2)],
                            name: "fresh".to_owned(),
                            color: None,
                        },
                        Response::Group(group(1)),
                    ),
                    (
                        Request::SetTabPinned {
                            tab: t,
                            pinned: false,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            // A tab of the group that closes, kept or not, and one given
            // back: the group is told each time.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(3),
                            pane: pane(3),
                        },
                    ),
                    (
                        Request::AddToGroup {
                            tab: tab(3),
                            group: group(1),
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            Step {
                wait: 0,
                asks: vec![(
                    Request::CloseTab {
                        tab: tab(3),
                        ask: false,
                        keep: 60,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            Step {
                wait: 0,
                asks: vec![(Request::ReopenTab(w), Response::Done)],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            Step {
                wait: 0,
                asks: vec![(
                    Request::CloseTab {
                        tab: tab(3),
                        ask: false,
                        keep: 0,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            // A tab of the group that closes of its last pane, and one that
            // goes into another tab's pane: the group is told each time.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(4),
                            pane: pane(4),
                        },
                    ),
                    (
                        Request::AddToGroup {
                            tab: tab(4),
                            group: group(1),
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            Step {
                wait: 0,
                asks: vec![(
                    Request::ClosePane {
                        pane: pane(4),
                        ask: false,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(5),
                            pane: pane(5),
                        },
                    ),
                    (
                        Request::AddToGroup {
                            tab: tab(5),
                            group: group(1),
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            Step {
                wait: 0,
                asks: vec![(
                    Request::TabIntoPane {
                        tab: tab(5),
                        pane: p,
                        edge: Edge::Right,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: vec![fresh.clone()],
            },
            // The world's tab as it was, of its own pane alone.
            Step {
                wait: 0,
                asks: vec![(
                    Request::ClosePane {
                        pane: pane(5),
                        ask: false,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: Vec::new(),
            },
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Groups(w),
                        Response::Groups(vec![GroupInfo {
                            id: group(1),
                            name: "fresh".to_owned(),
                            color: None,
                            folded: false,
                            tabs: vec![tab(2)],
                            window: w,
                        }]),
                    ),
                    (
                        Request::CloseTab {
                            tab: tab(2),
                            ask: false,
                            keep: 0,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![fresh],
            },
            ask(vec![
                (Request::Groups(w), Response::Groups(Vec::new())),
                (
                    Request::Groups(NO_WINDOW),
                    failed(Code::NotFound, "there is no window 999999"),
                ),
                (
                    Request::FoldGroup {
                        group: NO_GROUP,
                        folded: false,
                    },
                    failed(Code::NotFound, "there is no group 999999"),
                ),
            ]),
        ],
    }
}

/// What `links` asks: the focused pane, its line, its link and its
/// directory, what opens, the underline of a link, and the pointer.
fn links(world: &World) -> Scenario {
    let (pane, row) = (world.pane, world.row);
    let look = DecorationLook {
        underline: Some(Underline::Single),
        underline_color: None,
        background: None,
        pointing: true,
        label: None,
    };
    let pointer = Event::Pointer {
        pane,
        at: Some((6, row)),
        mods: Mods {
            command: true,
            ..Mods::default()
        },
    };
    Scenario {
        name: "links".to_owned(),
        capabilities: None,
        subscriptions: vec!["pointer".to_owned()],
        steps: vec![
            ask(vec![
                (Request::FocusedWindow, Response::Window(Some(world.window))),
                (Request::FocusedPane, Response::Pane(Some(pane))),
                (
                    Request::LineText {
                        pane,
                        row,
                        reach: 32,
                    },
                    Response::Line(Some(world.line.clone())),
                ),
                (
                    Request::LineText {
                        pane,
                        row: row + 1000,
                        reach: 32,
                    },
                    Response::Line(None),
                ),
                (
                    Request::LinkAt {
                        pane,
                        column: 6,
                        row,
                    },
                    Response::Text(None),
                ),
                (
                    Request::WorkingDirectory(pane),
                    Response::Text(Some("/".to_owned())),
                ),
                // A file's line, which the app opens in the editor; none of
                // a URL, nor of a line 0.
                (
                    Request::OpenAt {
                        target: "/".to_owned(),
                        line: 3,
                        column: Some(2),
                    },
                    Response::Done,
                ),
                (
                    Request::OpenAt {
                        target: "https://lokyr.dev".to_owned(),
                        line: 1,
                        column: None,
                    },
                    failed(
                        Code::Failed,
                        "`https://lokyr.dev` at line 1 is no file's line, which counts from 1",
                    ),
                ),
                (
                    Request::OpenAt {
                        target: "/".to_owned(),
                        line: 0,
                        column: None,
                    },
                    failed(
                        Code::Failed,
                        "`/` at line 0 is no file's line, which counts from 1",
                    ),
                ),
                // A file shown in the file manager; none of a URL, of a
                // relative path, nor of another machine's.
                (Request::RevealFile("/".to_owned()), Response::Done),
                (
                    Request::RevealFile("https://lokyr.dev".to_owned()),
                    failed(Code::Failed, "`https://lokyr.dev` is no file"),
                ),
                (
                    Request::RevealFile("src/a.rs".to_owned()),
                    failed(Code::Failed, "`src/a.rs` is no file"),
                ),
                (
                    Request::RevealFile("file://elsewhere.invalid/tmp".to_owned()),
                    failed(
                        Code::Failed,
                        "a `file:` URL of another machine, `elsewhere.invalid`, does not open",
                    ),
                ),
                // The system's preview, of a file or of a page alone.
                (Request::QuickLook("/".to_owned()), Response::Done),
                (
                    Request::QuickLook("https://lokyr.dev/x".to_owned()),
                    Response::Done,
                ),
                (
                    Request::QuickLook("mailto:me@example.com".to_owned()),
                    failed(
                        Code::Failed,
                        "`mailto:me@example.com` has no preview: it is neither a file nor an \
                         `http` or `https` URL",
                    ),
                ),
                (
                    Request::QuickLook("src/a.rs".to_owned()),
                    failed(
                        Code::Failed,
                        "`src/a.rs` has no preview: it is neither a file nor an `http` or \
                         `https` URL",
                    ),
                ),
                (
                    Request::QuickLook("file://elsewhere.invalid/tmp".to_owned()),
                    failed(
                        Code::Failed,
                        "a `file:` URL of another machine, `elsewhere.invalid`, does not open",
                    ),
                ),
                (
                    Request::Opens("https://lokyr.dev/x".to_owned()),
                    Response::Boolean(true),
                ),
                (
                    Request::Opens("javascript:x".to_owned()),
                    Response::Boolean(false),
                ),
                // A file of another machine, which OSC 7's rule tells.
                (
                    Request::Opens("file://elsewhere.invalid/tmp".to_owned()),
                    Response::Boolean(false),
                ),
                (
                    Request::Open("file://elsewhere.invalid/tmp".to_owned()),
                    failed(
                        Code::Failed,
                        "a `file:` URL of another machine, `elsewhere.invalid`, does not open",
                    ),
                ),
                (
                    Request::Open("javascript:x".to_owned()),
                    failed(
                        Code::Failed,
                        "`javascript:` does not open: only http, https, mailto, file",
                    ),
                ),
                (
                    Request::Open("https://lokyr.dev/x".to_owned()),
                    Response::Done,
                ),
                // A remote file of the pane's, which opens of no ssh in it,
                // and a path that is not absolute, which never opens.
                (Request::OpensRemote(pane), Response::Boolean(false)),
                (
                    Request::OpenRemoteAt {
                        pane,
                        path: "/srv/a.rs".to_owned(),
                        line: 3,
                        column: Some(2),
                    },
                    failed(
                        Code::Failed,
                        "the pane's file opens in no editor: no ssh of a plain destination runs \
                         in it, or the config's editor opens no remote file",
                    ),
                ),
                (
                    Request::OpenRemoteAt {
                        pane,
                        path: "src/a.rs".to_owned(),
                        line: 3,
                        column: None,
                    },
                    failed(
                        Code::Failed,
                        "a remote file's path is absolute, of 4096 bytes at most and of no \
                         control character",
                    ),
                ),
                (
                    Request::Decorate {
                        pane,
                        from: (4, row),
                        to: (22, row),
                        look: look.clone(),
                    },
                    Response::Decoration(0),
                ),
                // A label of letters, as a hint's, and one of too many.
                (
                    Request::Decorate {
                        pane,
                        from: (4, row),
                        to: (22, row),
                        look: DecorationLook {
                            label: Some("ab".to_owned()),
                            ..look.clone()
                        },
                    },
                    Response::Decoration(0),
                ),
                (
                    Request::Decorate {
                        pane,
                        from: (4, row),
                        to: (22, row),
                        look: DecorationLook {
                            label: Some("abcd".to_owned()),
                            ..look.clone()
                        },
                    },
                    failed(
                        Code::Failed,
                        "a decoration's label is of 1 to 3 ASCII letters and digits, not `abcd`",
                    ),
                ),
                (
                    Request::Decorate {
                        pane,
                        from: (22, row),
                        to: (4, row),
                        look,
                    },
                    failed(
                        Code::Failed,
                        "a decoration's cells are not the pane's, or not in reading order",
                    ),
                ),
                (
                    Request::Undecorate { pane, id: 999_999 },
                    failed(
                        Code::NotFound,
                        &format!("the plugin has no decoration 999999 of the pane {}", pane.0),
                    ),
                ),
                (
                    Request::MarkGutter {
                        pane,
                        row,
                        color: (255, 0, 0),
                    },
                    Response::Decoration(0),
                ),
                (
                    Request::MarkGutter {
                        pane,
                        row: 900_000,
                        color: (255, 0, 0),
                    },
                    failed(
                        Code::Failed,
                        &format!("the pane {} holds no row 900000", pane.0),
                    ),
                ),
                (
                    Request::UnmarkGutter { pane, id: 999_999 },
                    failed(
                        Code::NotFound,
                        &format!(
                            "the plugin has no mark 999999 of the pane {}'s gutter",
                            pane.0
                        ),
                    ),
                ),
                (
                    Request::LineText {
                        pane: NO_PANE,
                        row,
                        reach: 0,
                    },
                    failed(Code::NotFound, "there is no pane 999999"),
                ),
            ]),
            Step {
                wait: 0,
                asks: Vec::new(),
                posts: vec![pointer.clone()],
                heard: vec![pointer],
            },
        ],
    }
}

/// What every plugin meets of its events and its panels: an event of its
/// own namespace, which it hears as the call returns, and another's,
/// refused; a panel opened once, and closed once, whose closing it hears;
/// and the workspace's events that it subscribed to.
fn events(world: &World) -> Scenario {
    let ping = Event::Custom {
        name: "conformer.ping".to_owned(),
        schema: "conformer.ping/1".to_owned(),
        value: Data::Integer(1),
    };
    let menu = || Request::OpenPanel {
        id: PanelId::from("menu"),
        options: PanelOptions {
            anchor: Anchor::Pointer(world.window),
            role: Role::Menu,
            close_outside: true,
            close_escape: true,
            takes_keys: false,
            close_typing: false,
        },
    };
    let created = Event::Workspace(WorkspaceEvent::TabCreated {
        tab: tab(0),
        window: world.window,
        index: 1,
    });
    Scenario {
        name: "events and panels".to_owned(),
        capabilities: None,
        subscriptions: vec!["conformer.ping".to_owned(), "tab-created".to_owned()],
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Emit {
                            name: "conformer.ping".to_owned(),
                            schema: "conformer.ping/1".to_owned(),
                            value: Data::Integer(1),
                        },
                        Response::Done,
                    ),
                    (
                        Request::Emit {
                            name: "other.ping".to_owned(),
                            schema: "other.ping/1".to_owned(),
                            value: Data::Nil,
                        },
                        failed(
                            Code::InvalidName,
                            "`other.ping` is not an event of the plugin's, `conformer.event`",
                        ),
                    ),
                    (
                        Request::Emit {
                            name: "conformer.ping".to_owned(),
                            schema: String::new(),
                            value: Data::Nil,
                        },
                        failed(
                            Code::InvalidName,
                            "the event `conformer.ping` names no schema",
                        ),
                    ),
                    (
                        Request::Emit {
                            name: "conformer.a b".to_owned(),
                            schema: "conformer.a/1".to_owned(),
                            value: Data::Nil,
                        },
                        failed(
                            Code::InvalidName,
                            "`conformer.a b` is not an event of the plugin's, `conformer.event`",
                        ),
                    ),
                    (menu(), Response::Done),
                    (
                        menu(),
                        failed(
                            Code::AlreadyRegistered,
                            "the plugin has a panel `menu` open",
                        ),
                    ),
                    (Request::ClosePanel(PanelId::from("menu")), Response::Done),
                    (
                        Request::ClosePanel(PanelId::from("menu")),
                        failed(Code::NotFound, "the plugin has no panel `menu` open"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![Event::PanelClosed(PanelId::from("menu")), ping],
            },
            // The workspace's events that it did not subscribe to go.
            Step {
                wait: 0,
                asks: Vec::new(),
                posts: vec![
                    created.clone(),
                    Event::Workspace(WorkspaceEvent::TabClosed {
                        tab: tab(0),
                        window: world.window,
                    }),
                ],
                heard: vec![created],
            },
        ],
    }
}

/// What a plugin of the clipboard's reading alone meets: its read, and the
/// others refused, of the capabilities that it lacks.
fn capabilities(world: &World) -> Scenario {
    let lacks = |capability: &str| {
        failed(
            Code::MissingCapability,
            &format!("the plugin `acme/conformer` lacks the capability `{capability}`"),
        )
    };
    Scenario {
        name: "capabilities".to_owned(),
        capabilities: Some(vec![Capability::ClipboardRead]),
        subscriptions: Vec::new(),
        steps: vec![ask(vec![
            (
                Request::ClipboardText,
                Response::Text(Some(CLIPBOARD.to_owned())),
            ),
            (Request::SelectionText(world.pane), lacks("terminal-read")),
            (
                Request::SendText {
                    pane: world.pane,
                    text: "x".to_owned(),
                },
                lacks("pty-write"),
            ),
            (
                Request::SendKey {
                    pane: world.pane,
                    keys: "up".to_owned(),
                },
                lacks("pty-write"),
            ),
            (
                Request::PressKey {
                    pane: world.pane,
                    keys: "cmd+a".to_owned(),
                },
                lacks("user-commands"),
            ),
            (
                Request::SendMouse {
                    pane: world.pane,
                    input: MouseInput {
                        action: MouseDoes::Move,
                        button: None,
                        column: 0,
                        row: 0,
                        shift: false,
                        control: false,
                        alt: false,
                        steps: None,
                    },
                },
                lacks("pty-write"),
            ),
            (Request::Open("https://lokyr.dev".to_owned()), lacks("open")),
            (
                Request::OpenPopup {
                    window: None,
                    command: "lazygit".to_owned(),
                    folder: None,
                    width: None,
                    height: None,
                },
                lacks("workspace-write"),
            ),
            (
                Request::SetClipboardText("x".to_owned()),
                lacks("clipboard-write"),
            ),
            (
                Request::OpenQuickWindow {
                    place: QuickPlace::default(),
                    directory: None,
                },
                lacks("global-hotkey"),
            ),
            (
                Request::Bind(Binding {
                    keys: "global:ctrl+`".to_owned(),
                    command: "conformer.ask".to_owned(),
                    args: Args::new(),
                    when: None,
                }),
                lacks("global-hotkey"),
            ),
            // The theme and the font that the user sees, and the config's.
            (
                Request::PreviewTheme(Some("Lokyr Light".to_owned())),
                lacks("appearance-write"),
            ),
            (
                Request::SetTheme {
                    variant: lokyr_plugin_sdk::theme::ThemeVariant::Light,
                    name: "Lokyr Light".to_owned(),
                },
                lacks("appearance-write"),
            ),
            (
                Request::PreviewFont(Some("Menlo".to_owned())),
                lacks("appearance-write"),
            ),
            (
                Request::SetFont("Menlo".to_owned()),
                lacks("appearance-write"),
            ),
            // The commands that the shell ran, and their events; the view,
            // which tells nothing of the text, to every plugin.
            (
                Request::ShellCommands {
                    pane: world.pane,
                    top: 0,
                    bottom: 100,
                },
                lacks("history-read"),
            ),
            (
                Request::CommandLine {
                    pane: world.pane,
                    command: 1,
                },
                lacks("history-read"),
            ),
            (
                Request::ShellCommand {
                    pane: world.pane,
                    command: 1,
                },
                lacks("history-read"),
            ),
            (
                Request::CommandAt {
                    pane: world.pane,
                    row: 0,
                },
                lacks("history-read"),
            ),
            (
                Request::Subscribe(vec![
                    "viewport-changed".to_owned(),
                    "command-ended".to_owned(),
                ]),
                lacks("history-read"),
            ),
            (
                Request::Subscribe(vec!["viewport-changed".to_owned()]),
                Response::Done,
            ),
            // The line typed at the prompt, and its event.
            (Request::TypedLine(world.pane), lacks("terminal-read")),
            (
                Request::Subscribe(vec!["line-changed".to_owned()]),
                lacks("terminal-read"),
            ),
            // A line suggested for it.
            (
                suggest(world.pane, Some("git status".to_owned())),
                lacks("decorate"),
            ),
            // The commands run before, and what has Lokyr keep them.
            (past_commands(world.pane, "git "), lacks("history-read")),
            (
                completions(world.pane, AskShell::Never),
                lacks("terminal-read"),
            ),
            (complete_line(world.pane, "ls", 0, "l"), lacks("pty-write")),
            (
                Request::Subscribe(vec!["past-commands".to_owned()]),
                lacks("history-read"),
            ),
            (
                Request::Viewport(world.pane),
                Response::Viewport(world.viewport.clone()),
            ),
            // The windows, the tabs and the panes; what the panes show; what
            // a plugin draws over them; and the pointer.
            (
                Request::NewTab {
                    environment: Default::default(),
                    window: world.window,
                    index: None,
                    directory: None,
                },
                lacks("workspace-write"),
            ),
            (Request::Quit, lacks("workspace-write")),
            (Request::FocusPane(world.pane), lacks("workspace-write")),
            (Request::SelectAll(world.pane), lacks("pane-view")),
            (Request::ClearScrollback(world.pane), lacks("pane-view")),
            (
                Request::Undecorate {
                    pane: world.pane,
                    id: 1,
                },
                lacks("decorate"),
            ),
            (
                Request::Subscribe(vec!["pointer".to_owned()]),
                lacks("pointer-read"),
            ),
        ])],
    }
}

/// What a mode of the keyboard's over the scrollback asks: the terminal's
/// cursor's cell, a cursor of the plugin's over a cell and back, and the
/// selection taken away; its selections are `core-actions`', which leaves
/// the pane as it does.
fn copy_mode(world: &World) -> Scenario {
    let row = world.row;
    let no_pane = || failed(Code::NotFound, "there is no pane 999999");
    Scenario {
        name: "copy mode".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![ask(vec![
            (
                Request::CursorCell(world.pane),
                Response::Cell(Some(world.cursor)),
            ),
            (Request::CursorCell(NO_PANE), no_pane()),
            (
                Request::ShowCursor {
                    pane: world.pane,
                    at: Some((4, row)),
                },
                Response::Done,
            ),
            (
                Request::ShowCursor {
                    pane: world.pane,
                    at: None,
                },
                Response::Done,
            ),
            (
                Request::ShowCursor {
                    pane: NO_PANE,
                    at: None,
                },
                no_pane(),
            ),
            (Request::Deselect(world.pane), Response::Done),
            (Request::Deselect(NO_PANE), no_pane()),
        ])],
    }
}

/// The commands that the world's pane's shell marked, read whole and by
/// the rows that they meet, the pane's view, and their events.
fn commands_and_viewport(world: &World) -> Scenario {
    let ids = |ids: &[u64]| -> Response {
        Response::ShellCommands(
            world
                .commands
                .iter()
                .filter(|command| ids.contains(&command.id))
                .cloned()
                .collect(),
        )
    };
    let commands = |top: i64, bottom: i64| Request::ShellCommands {
        pane: world.pane,
        top,
        bottom,
    };
    // `true`'s prompt is on the row after the line's, its end and the
    // prompt after it on the row after that.
    let (first, second) = (world.commands[0].id, world.commands[1].id);
    let row = world.row;
    let events = vec![
        Event::ViewportChanged {
            pane: world.pane,
            viewport: world.viewport.clone(),
        },
        Event::LineChanged {
            pane: world.pane,
            line: Some(TypedLine {
                before: "git ch".to_owned(),
                after: "eckout".to_owned(),
                suggested: false,
                below: false,
                host: None,
            }),
        },
        Event::LineChanged {
            pane: world.pane,
            line: None,
        },
        Event::CommandStarted {
            pane: world.pane,
            command: second,
        },
        Event::CommandEnded {
            pane: world.pane,
            command: second,
            status: Some(1),
        },
    ];
    Scenario {
        name: "commands and viewport".to_owned(),
        capabilities: None,
        subscriptions: vec![
            "viewport-changed".to_owned(),
            "line-changed".to_owned(),
            "command-started".to_owned(),
            "command-ended".to_owned(),
        ],
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        commands(-1_000_000, 1_000_000),
                        Response::ShellCommands(world.commands.clone()),
                    ),
                    (commands(row, row + 1), ids(&[])),
                    (commands(row + 1, row + 2), ids(&[first])),
                    (commands(row, row + 3), ids(&[first, second])),
                    (commands(row + 2, row + 3), ids(&[second])),
                    (commands(row + 5, row + 5), ids(&[])),
                    // Their lines, as the long command's notification reads them.
                    (
                        Request::CommandLine {
                            pane: world.pane,
                            command: first,
                        },
                        Response::Text(world.command_lines[0].clone()),
                    ),
                    (
                        Request::CommandLine {
                            pane: world.pane,
                            command: second,
                        },
                        Response::Text(world.command_lines[1].clone()),
                    ),
                    (
                        Request::CommandLine {
                            pane: world.pane,
                            command: 999_999,
                        },
                        Response::Text(None),
                    ),
                    // Each by its id, and the block that holds a row: the
                    // line's row is above both, each prompt's row its own.
                    (
                        Request::ShellCommand {
                            pane: world.pane,
                            command: second,
                        },
                        Response::ShellCommand(Some(Box::new(world.commands[1].clone()))),
                    ),
                    (
                        Request::ShellCommand {
                            pane: world.pane,
                            command: 999_999,
                        },
                        Response::ShellCommand(None),
                    ),
                    (
                        Request::CommandAt {
                            pane: world.pane,
                            row,
                        },
                        Response::ShellCommand(None),
                    ),
                    (
                        Request::CommandAt {
                            pane: world.pane,
                            row: row + 1,
                        },
                        Response::ShellCommand(Some(Box::new(world.commands[0].clone()))),
                    ),
                    (
                        Request::CommandAt {
                            pane: world.pane,
                            row: row + 2,
                        },
                        Response::ShellCommand(Some(Box::new(world.commands[1].clone()))),
                    ),
                    (
                        Request::CommandAt { pane: NO_PANE, row },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::CommandLine {
                            pane: NO_PANE,
                            command: first,
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::ShellCommands {
                            pane: NO_PANE,
                            top: 0,
                            bottom: 1,
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::Viewport(world.pane),
                        Response::Viewport(world.viewport.clone()),
                    ),
                    (
                        Request::Viewport(NO_PANE),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    // The shell's last prompt has no input's mark: it edits no
                    // command line, and runs none.
                    (Request::EditedLine(world.pane), Response::Text(None)),
                    (
                        Request::EditedLine(NO_PANE),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (Request::TypedLine(world.pane), Response::TypedLine(None)),
                    (
                        Request::TypedLine(NO_PANE),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::RunLine {
                            pane: world.pane,
                            line: "true".to_owned(),
                        },
                        failed(
                            Code::Unavailable,
                            &format!(
                                "the shell of the pane {} is not at its prompt",
                                world.pane.0
                            ),
                        ),
                    ),
                    (
                        Request::RunLine {
                            pane: world.pane,
                            line: " ".to_owned(),
                        },
                        failed(Code::Unavailable, "an empty command line runs nothing"),
                    ),
                    (
                        Request::RunLine {
                            pane: NO_PANE,
                            line: "true".to_owned(),
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    // A block selected, of a command that the pane keeps, which a
                    // read of the same call does not see yet.
                    (
                        Request::SelectedBlock(world.pane),
                        Response::ShellCommand(None),
                    ),
                    (
                        Request::SelectBlock {
                            pane: world.pane,
                            command: Some(first),
                        },
                        Response::Done,
                    ),
                    (
                        Request::SelectBlock {
                            pane: world.pane,
                            command: Some(999),
                        },
                        failed(
                            Code::NotFound,
                            &lokyr_plugin_sdk::host::no_command(world.pane, 999),
                        ),
                    ),
                    (
                        Request::SelectBlock {
                            pane: NO_PANE,
                            command: None,
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::SelectedBlock(NO_PANE),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: events.clone(),
                heard: events,
            },
            // The next call reads it, and selects none.
            ask(vec![
                (
                    Request::SelectedBlock(world.pane),
                    Response::ShellCommand(Some(Box::new(world.commands[0].clone()))),
                ),
                (
                    Request::SelectBlock {
                        pane: world.pane,
                        command: None,
                    },
                    Response::Done,
                ),
            ]),
        ],
    }
}

/// What `core-actions` asks: the text's size, the clipboard, whose write a
/// read of the same call does not see, and the writes to the focused pane,
/// the selections of each kind among them.
fn core_actions(world: &World) -> Scenario {
    let pane = world.pane;
    let select = |kind| Request::SelectCells {
        pane,
        first: (0, world.row),
        last: (3, world.row),
        kind,
    };
    Scenario {
        name: "core-actions".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![
            ask(vec![
                (Request::FontSize, Response::FontSize(13.0)),
                (Request::SetFontSize(Some(14.0)), Response::Done),
                (Request::FocusedPane, Response::Pane(Some(pane))),
                (Request::SelectionText(pane), Response::Text(None)),
                // A selection of each kind, as a mode of the keyboard's
                // makes them, which the select-all after takes the place of.
                (select(SelectionKind::Words), Response::Done),
                (select(SelectionKind::Lines), Response::Done),
                (select(SelectionKind::Block), Response::Done),
                (
                    Request::ClipboardText,
                    Response::Text(Some(CLIPBOARD.to_owned())),
                ),
                (Request::SetClipboardText("new".to_owned()), Response::Done),
                (
                    Request::ClipboardText,
                    Response::Text(Some(CLIPBOARD.to_owned())),
                ),
                (
                    Request::Paste {
                        pane,
                        text: "true".to_owned(),
                        ask: false,
                    },
                    Response::Done,
                ),
                (
                    Request::SendText {
                        pane,
                        text: "y".to_owned(),
                    },
                    Response::Done,
                ),
                (
                    Request::SendKey {
                        pane,
                        keys: "ctrl+c".to_owned(),
                    },
                    Response::Done,
                ),
                (
                    Request::PressKey {
                        pane,
                        keys: "cmd+a".to_owned(),
                    },
                    Response::Done,
                ),
                (
                    Request::SendMouse {
                        pane,
                        input: MouseInput {
                            action: MouseDoes::ScrollUp,
                            button: None,
                            column: 0,
                            row: 0,
                            shift: false,
                            control: false,
                            alt: false,
                            steps: Some(3),
                        },
                    },
                    Response::Done,
                ),
                (
                    Request::SendMouse {
                        pane,
                        input: MouseInput {
                            action: MouseDoes::Press,
                            button: Some(MouseButton::Left),
                            column: 9999,
                            row: 0,
                            shift: false,
                            control: false,
                            alt: false,
                            steps: None,
                        },
                    },
                    failed(
                        Code::Failed,
                        "the cell at column 9999 and row 0 is not on the pane's screen",
                    ),
                ),
                (
                    Request::SendKey {
                        pane,
                        keys: "wheel-up".to_owned(),
                    },
                    failed(
                        Code::WrongKind,
                        "`wheel-up` is a click or a wheel's step, not a key that a pane takes",
                    ),
                ),
                (
                    Request::Scroll {
                        pane,
                        scroll: Scroll::Up(1),
                    },
                    Response::Done,
                ),
                (
                    Request::Scroll {
                        pane,
                        scroll: Scroll::Row(0),
                    },
                    Response::Done,
                ),
                (Request::SelectAll(pane), Response::Done),
                (Request::ClearScrollback(pane), Response::Done),
                (Request::Clear(pane), Response::Done),
                (
                    Request::Scroll {
                        pane: NO_PANE,
                        scroll: Scroll::Top,
                    },
                    failed(Code::NotFound, "there is no pane 999999"),
                ),
                (
                    Request::Config,
                    Response::Data(Data::Map(Default::default())),
                ),
                (Request::State, Response::Data(Data::Nil)),
            ]),
            ask(vec![(
                Request::ClipboardText,
                Response::Text(Some("new".to_owned())),
            )]),
        ],
    }
}

/// The test plugin's one command, as its activation registers it.
pub fn ask_command() -> Command {
    Command {
        name: "conformer.ask".to_owned(),
        title: "Ask".to_owned(),
        category: Category::View,
        capabilities: Vec::new(),
        params: Vec::new(),
        when: None,
    }
}

/// What every plugin meets of its timers, of the host's time that the
/// steps move on: one that fires once, one that repeats, once however many
/// times it fired since the plugin last heard of it, one of no delay, which
/// waits the least, a delay past a day refused; a timer cancelled, which
/// tells nothing more, and one that no plugin started; the most timers of
/// a plugin, past which one is refused until one is cancelled. Their events
/// come to the plugin alone, which subscribed to none.
fn timers() -> Scenario {
    let start = |delay: u64, repeats: bool| Request::StartTimer { delay, repeats };
    let fired = |ids: &[u64]| -> Vec<Event> {
        ids.iter().map(|&k| Event::Timer { id: timer(k) }).collect()
    };
    let step = |wait: u64, heard: Vec<Event>| Step {
        wait,
        asks: Vec::new(),
        posts: Vec::new(),
        heard,
    };
    // As many as a plugin has, then one more, refused.
    let mut most: Vec<(Request, Response)> = (0..MOST_TIMERS as u64)
        .map(|k| (start(MOST_DELAY, false), Response::Timer(timer(3 + k))))
        .collect();
    most.push((start(10, false), failed(Code::Unavailable, TIMERS_BOUND)));
    let next = 3 + MOST_TIMERS as u64;
    Scenario {
        name: "timers".to_owned(),
        capabilities: Some(Vec::new()),
        subscriptions: Vec::new(),
        steps: vec![
            ask(vec![
                (start(100, false), Response::Timer(timer(0))),
                (start(40, true), Response::Timer(timer(1))),
                (start(0, false), Response::Timer(timer(2))),
                (
                    start(MOST_DELAY + 1, false),
                    failed(Code::Failed, DELAY_RANGE),
                ),
                (Request::CancelTimer(NO_TIMER), Response::Done),
            ]),
            // The timer of no delay, at the least.
            step(LEAST_DELAY, fired(&[2])),
            // The one that repeats, at 40 ms.
            step(40 - LEAST_DELAY, fired(&[1])),
            // At 140 ms, the one of 100 ms, and the one that repeats once,
            // which fired at 80 and at 120.
            step(100, fired(&[0, 1])),
            // The one that repeats cancelled, and the others fired once:
            // nothing more.
            Step {
                wait: 1000,
                asks: vec![(Request::CancelTimer(timer(1)), Response::Done)],
                posts: Vec::new(),
                heard: Vec::new(),
            },
            ask(most),
            // One cancelled, another can start.
            Step {
                wait: LEAST_DELAY,
                asks: vec![
                    (Request::CancelTimer(timer(3)), Response::Done),
                    (start(LEAST_DELAY, false), Response::Timer(timer(next))),
                ],
                posts: Vec::new(),
                heard: fired(&[next]),
            },
        ],
    }
}

/// What every plugin meets of its declarations: a command, a binding,
/// subscriptions and menus' items, each refused of a wrong name, keys,
/// context or arguments, and a command registered twice.
fn declarations() -> Scenario {
    let bind = |keys: &str, command: &str, when: Option<&str>| {
        Request::Bind(Binding {
            keys: keys.to_owned(),
            command: command.to_owned(),
            args: Args::new(),
            when: when.map(str::to_owned),
        })
    };
    let invalid = |message: &str| failed(Code::InvalidBinding, message);
    let ticked = |command: &str, args: Args, ticked: bool| {
        Request::AddMenuItem(MenuItem {
            place: MenuPlace::Bar(Category::View),
            command: command.to_owned(),
            args,
            title: Some("menu-ask".to_owned()),
            submenu: None,
            ticked,
        })
    };
    let item = |command: &str, args: Args| ticked(command, args, false);
    let other = Command {
        name: "conformer.other".to_owned(),
        ..ask_command()
    };
    Scenario {
        name: "declarations".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![ask(vec![
            (Request::RegisterCommand(other), Response::Done),
            (
                Request::Commands,
                Response::Commands(
                    ["conformer.ask", "conformer.other"]
                        .map(|name| CommandInfo {
                            name: name.to_owned(),
                            title: "Ask".to_owned(),
                            category: Category::View,
                            params: Vec::new(),
                            plugin: Some("conformer".to_owned()),
                            keys: None,
                            when: None,
                            enabled: Some(true),
                        })
                        .to_vec(),
                ),
            ),
            (Request::MenuBarItems, Response::MenuBarItems(menu_bar())),
            (
                Request::RegisterCommand(ask_command()),
                failed(
                    Code::AlreadyRegistered,
                    "`conformer.ask` is registered already",
                ),
            ),
            (
                Request::RegisterCommand(Command {
                    name: "Conformer.x".to_owned(),
                    ..ask_command()
                }),
                failed(
                    Code::InvalidName,
                    "`Conformer.x` is not a command's name, `namespace.action`",
                ),
            ),
            (
                bind("cmd+shift+k", "conformer.ask", Some("pane.focused")),
                Response::Done,
            ),
            (
                bind("cmd+shfit+k", "conformer.ask", None),
                invalid("`shfit` is not a modifier, in `cmd+shfit+k`"),
            ),
            (
                bind("cmd+k", "conformer ask", None),
                invalid("`conformer ask` is not a command's name, `namespace.action`"),
            ),
            (
                bind("cmd+k", "conformer.ask", Some("pane.focused &&")),
                invalid("the expression ends early"),
            ),
            // Its keys taken away, however they are written, and those of
            // no binding.
            (Request::Unbind("cmd+K".to_owned()), Response::Done),
            (Request::Unbind("cmd+shift+k".to_owned()), Response::Done),
            (
                Request::Unbind("cmd+shfit+k".to_owned()),
                invalid("`shfit` is not a modifier, in `cmd+shfit+k`"),
            ),
            (item("conformer.ask", Args::new()), Response::Done),
            // The same item ticked: its tick changed.
            (ticked("conformer.ask", Args::new(), true), Response::Done),
            // In a submenu, another item.
            (
                Request::AddMenuItem(MenuItem {
                    place: MenuPlace::Bar(Category::View),
                    command: "conformer.ask".to_owned(),
                    args: Args::new(),
                    title: Some("menu-ask".to_owned()),
                    submenu: Some("menu-more".to_owned()),
                    ticked: false,
                }),
                Response::Done,
            ),
            (
                item("conformer.none", Args::new()),
                failed(Code::NotFound, "no command `conformer.none`"),
            ),
            (
                item("conformer ask", Args::new()),
                failed(
                    Code::InvalidName,
                    "`conformer ask` is not a command's name, `namespace.action`",
                ),
            ),
            (
                item(
                    "conformer.ask",
                    Args::from([("depth".to_owned(), Value::Integer(1))]),
                ),
                failed(
                    Code::UnknownArgument,
                    "`conformer.ask` takes no argument `depth`",
                ),
            ),
            (bind("global:ctrl+`", "conformer.ask", None), Response::Done),
            (
                bind("global:ctrl+~", "conformer.ask", None),
                invalid(
                    "`~` takes Shift on the US layout, by whose keys a global key goes: write `ctrl+shift+``, in `ctrl+~`",
                ),
            ),
            (
                bind("global:ctrl+`", "conformer.ask", Some("pane.focused")),
                invalid("a global key holds everywhere, without `when`, in `global:ctrl+``"),
            ),
            (Request::Unbind("global:ctrl+`".to_owned()), Response::Done),
            (
                Request::Unbind("global:k".to_owned()),
                invalid(
                    "a global key takes `cmd`, `ctrl` or `alt`, but a function key, as it takes the key from every app, in `k`",
                ),
            ),
            (
                Request::Subscribe(vec!["window-opened".to_owned(), "window-focus".to_owned()]),
                Response::Done,
            ),
            (
                Request::Subscribe(vec!["tab-opened".to_owned()]),
                failed(
                    Code::InvalidName,
                    "`tab-opened` is no event: one of the workspace's, as `tab-created`, or a plugin's, `namespace.event`",
                ),
            ),
        ])],
    }
}

/// A plugin of another's than Lokyr's: a theme's tokens of each file's
/// name alone, of no folder; its questions' texts bounded and of no
/// character that hides the text around them; one question at a time, the
/// next refused while the first waits for its answer.
fn questions() -> Scenario {
    let chosen = Event::Chosen {
        id: 0,
        button: Some(0),
    };
    let bounds = "a question's message has 1 to 256 characters and its detail 1024 at most, of \
                  no control character but the detail's line breaks nor one that hides the text \
                  around it";
    let choice = |message: &str, detail: &str| Request::AskChoice {
        window: None,
        message: message.to_owned(),
        detail: detail.to_owned(),
        buttons: vec!["Use".to_owned(), "Cancel".to_owned()],
    };
    Scenario {
        name: "a plugin's questions and a theme's files".to_owned(),
        capabilities: Some(Vec::new()),
        subscriptions: Vec::new(),
        steps: vec![Step {
            wait: 0,
            asks: vec![
                (
                    Request::ThemeTokens(None),
                    Response::ThemeTokens(
                        lokyr_plugin_sdk::fake::theme_tokens_of(None)
                            .map(lokyr_plugin_sdk::host::ThemeTokens::without_folders),
                    ),
                ),
                (choice(&"x".repeat(257), ""), failed(Code::Failed, bounds)),
                (
                    choice("Use it?", "txt.\u{202E}exe"),
                    failed(Code::Failed, bounds),
                ),
                (
                    Request::AskText {
                        window: None,
                        message: "Its\u{7}name".to_owned(),
                        detail: String::new(),
                        text: String::new(),
                    },
                    failed(Code::Failed, bounds),
                ),
                (
                    Request::AskChoice {
                        window: None,
                        message: "Use it?".to_owned(),
                        detail: String::new(),
                        buttons: vec!["Use\u{202E}".to_owned()],
                    },
                    failed(
                        Code::Failed,
                        "a button's title is a text of 1 to 64 characters, of no control \
                         character nor one that hides the text around it, not `Use\\u{202e}`",
                    ),
                ),
                (
                    choice("Use it?", "Its first line.\nIts second."),
                    Response::Asking(0),
                ),
                (
                    Request::AskText {
                        window: None,
                        message: "Its name".to_owned(),
                        detail: String::new(),
                        text: String::new(),
                    },
                    failed(Code::Unavailable, lokyr_plugin_sdk::host::QUESTION_OPEN),
                ),
            ],
            posts: vec![chosen.clone()],
            heard: vec![chosen],
        }],
    }
}

/// The color panel shown and closed, its colors and its closing heard by
/// the plugin that showed it alone, and a theme's color previewed, of a
/// theme of the user's folder alone, which the built-in ones are not.
fn color_panel() -> Scenario {
    use lokyr_plugin_sdk::theme::ThemeColor;
    let picked = Event::ColorPicked {
        color: ThemeColor::hex(0x4c9bff).with_alpha(128),
    };
    Scenario {
        name: "the color panel".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::ShowColorPanel {
                            color: ThemeColor::hex(0x4c9bff),
                            alpha: true,
                        },
                        Response::Done,
                    ),
                    (
                        Request::PreviewThemeValue {
                            theme: "Lokyr Dark".to_owned(),
                            name: "accent".to_owned(),
                            value: Some("#ff0000".to_owned()),
                        },
                        failed(
                            Code::Failed,
                            "`Lokyr Dark` is read-only: a copy of it is edited",
                        ),
                    ),
                    // A preview of none ends one, whatever the color.
                    (
                        Request::PreviewThemeValue {
                            theme: "Lokyr Dark".to_owned(),
                            name: "red".to_owned(),
                            value: None,
                        },
                        Response::Done,
                    ),
                ],
                posts: vec![picked.clone(), Event::ColorPanelClosed],
                heard: vec![picked, Event::ColorPanelClosed],
            },
            ask(vec![(Request::CloseColorPanel, Response::Done)]),
        ],
    }
}

/// The path of the temporary file `name` of the scenarios' plugin, in the
/// host's folder of them of `world`'s.
fn temporary(world: &World, name: &str) -> String {
    lokyr_plugin_sdk::host::temporary_path(&world.files.join("temporary"), "conformer", name)
        .to_string_lossy()
        .into_owned()
}

/// The absolute path of `world`'s folder `name`.
fn folder(world: &World, name: &str) -> String {
    world.files.join(name).to_string_lossy().into_owned()
}

/// What every plugin asks of the app: a command run, a window opened or
/// closed, the app quit and the text's size, and what of them is refused.
fn app_requests(world: &World) -> Scenario {
    Scenario {
        name: "the app's requests".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![ask(vec![
            (Request::Themes, Response::Themes(super::themes())),
            // A theme's tokens, the one in force's, of a name, and of a
            // name of no theme.
            (
                Request::ThemeTokens(None),
                Response::ThemeTokens(lokyr_plugin_sdk::fake::theme_tokens_of(None)),
            ),
            (
                Request::ThemeTokens(Some("Lokyr Dark".to_owned())),
                Response::ThemeTokens(lokyr_plugin_sdk::fake::theme_tokens_of(None)),
            ),
            (
                Request::ThemeTokens(Some("Nothing".to_owned())),
                Response::ThemeTokens(None),
            ),
            // A copy of a theme that is there, its name the answer, and of
            // one that is not; a conversion of an `.itermcolors` theme
            // alone, which the built-in ones are not.
            (
                Request::CopyTheme("Lokyr Dark".to_owned()),
                Response::Asking(0),
            ),
            (
                Request::CopyTheme("Nothing".to_owned()),
                failed(Code::NotFound, "there is no theme `Nothing`"),
            ),
            // A new theme of Lokyr's own values, its name the answer.
            (
                Request::NewTheme(lokyr_plugin_sdk::theme::ThemeVariant::Dark),
                Response::Asking(0),
            ),
            (
                Request::ConvertTheme("Lokyr Dark".to_owned()),
                failed(
                    Code::Failed,
                    "`Lokyr Dark` is no `.itermcolors` theme of the themes folder",
                ),
            ),
            (
                Request::ConvertTheme("Nothing".to_owned()),
                failed(Code::NotFound, "there is no theme `Nothing`"),
            ),
            // A theme of the user's folder renamed alone, which the built-in
            // ones are not.
            (
                Request::RenameTheme("Lokyr Dark".to_owned()),
                failed(
                    Code::Failed,
                    "`Lokyr Dark` is no theme of the themes folder, whose themes alone are renamed",
                ),
            ),
            (
                Request::RenameTheme("Nothing".to_owned()),
                failed(Code::NotFound, "there is no theme `Nothing`"),
            ),
            // A color of a theme of the user's folder alone, which the
            // built-in ones are not.
            (
                Request::SetThemeValue {
                    theme: "Lokyr Dark".to_owned(),
                    name: "accent".to_owned(),
                    value: Some("#ff0000".to_owned()),
                },
                failed(
                    Code::Failed,
                    "`Lokyr Dark` is read-only: a copy of it is edited",
                ),
            ),
            (
                Request::SetThemeValue {
                    theme: "Nothing".to_owned(),
                    name: "accent".to_owned(),
                    value: None,
                },
                failed(Code::NotFound, "there is no theme `Nothing`"),
            ),
            // The system's monospaced families, a preview and its end, the
            // choice, and a family that is not there or not monospaced.
            (
                Request::Fonts,
                Response::Fonts(lokyr_plugin_sdk::fake::fonts()),
            ),
            (
                Request::PreviewFont(Some("Menlo".to_owned())),
                Response::Done,
            ),
            (
                Request::PreviewFont(Some("menlo".to_owned())),
                Response::Done,
            ),
            (Request::PreviewFont(None), Response::Done),
            // A face's style of the family in force, and one that it lacks.
            (
                Request::PreviewFontStyle {
                    face: lokyr_plugin_sdk::host::FontFace::Bold,
                    style: "Bold".to_owned(),
                },
                Response::Done,
            ),
            (
                Request::PreviewFontStyle {
                    face: lokyr_plugin_sdk::host::FontFace::Regular,
                    style: "Hairline".to_owned(),
                },
                failed(
                    Code::NotFound,
                    "the font family `SF Mono` has no style `Hairline`",
                ),
            ),
            (Request::PreviewFont(None), Response::Done),
            (
                Request::PreviewFont(Some("Helvetica".to_owned())),
                failed(
                    Code::NotFound,
                    "there is no monospaced font family `Helvetica`",
                ),
            ),
            (Request::SetFont("Monaco".to_owned()), Response::Done),
            // The system's day and time, whether a notice shows, and
            // whether the state lasts, as the harness gives the kernel's
            // host a folder.
            (Request::Day, Response::Day(lokyr_plugin_sdk::fake::DAY)),
            (
                Request::Now,
                Response::Now(lokyr_plugin_sdk::fake::LOCAL_TIME),
            ),
            (Request::NoticeShows, Response::Boolean(false)),
            (Request::KeepsState, Response::Boolean(true)),
            // The side of the status bar of the plugin's view.
            (
                Request::SetStatusBarSide(lokyr_plugin_sdk::host::StatusBarSide::End),
                Response::Done,
            ),
            // A temporary file, in the plugin's folder, its path the
            // answer; one of the same name in its place; a name of a
            // folder's, a name of no text's extension, and bytes past the
            // bound, refused.
            (
                Request::TempFile {
                    name: "output.txt".to_owned(),
                    bytes: Bytes(b"ls\n".to_vec()),
                },
                Response::Text(Some(temporary(world, "output.txt"))),
            ),
            (
                Request::TempFile {
                    name: "output.txt".to_owned(),
                    bytes: Bytes(b"ls -l\n".to_vec()),
                },
                Response::Text(Some(temporary(world, "output.txt"))),
            ),
            (
                Request::TempFile {
                    name: "a/b.txt".to_owned(),
                    bytes: Bytes(Vec::new()),
                },
                failed(
                    Code::Failed,
                    &check_file_name("a/b.txt").unwrap_err().message,
                ),
            ),
            (
                Request::TempFile {
                    name: "page.html".to_owned(),
                    bytes: Bytes(Vec::new()),
                },
                failed(
                    Code::Failed,
                    &lokyr_plugin_sdk::host::TemporaryFiles::default()
                        .check("page.html", 0)
                        .unwrap_err()
                        .message,
                ),
            ),
            (
                Request::TempFile {
                    name: "big.txt".to_owned(),
                    bytes: Bytes(vec![b'x'; MOST_TEMPORARY_BYTES + 1]),
                },
                failed(
                    Code::Failed,
                    &format!("a temporary file has {MOST_TEMPORARY_BYTES} bytes at most"),
                ),
            ),
            // The branch of a folder within a repository; none out of one;
            // a path that is not absolute refused.
            (
                Request::GitBranch {
                    folder: folder(world, "repository/src"),
                },
                Response::Text(Some("main".to_owned())),
            ),
            (
                Request::GitBranch {
                    folder: folder(world, "plain"),
                },
                Response::Text(None),
            ),
            (
                Request::GitBranch {
                    folder: "src".to_owned(),
                },
                failed(Code::Failed, "`src` is not a folder's absolute path"),
            ),
            // No agent runs in the scenarios' panes.
            (Request::Agents, Response::Agents(Vec::new())),
            (
                Request::SetFont("Comic Sans".to_owned()),
                failed(
                    Code::NotFound,
                    "there is no monospaced font family `Comic Sans`",
                ),
            ),
            (
                Request::PreviewTheme(Some("Dracula".to_owned())),
                Response::Done,
            ),
            (Request::PreviewTheme(None), Response::Done),
            (
                Request::PreviewTheme(Some("../x".to_owned())),
                failed(Code::Failed, "`../x` is no theme's name"),
            ),
            (
                Request::SetTheme {
                    variant: lokyr_plugin_sdk::theme::ThemeVariant::Dark,
                    name: "Lokyr Dark".to_owned(),
                },
                Response::Done,
            ),
            // A theme that is not there refused, which the config would
            // keep; one of the other appearance named for this one too.
            (
                Request::SetTheme {
                    variant: lokyr_plugin_sdk::theme::ThemeVariant::Dark,
                    name: "Dracula".to_owned(),
                },
                failed(Code::NotFound, "there is no theme `Dracula`"),
            ),
            (
                Request::SetTheme {
                    variant: lokyr_plugin_sdk::theme::ThemeVariant::Dark,
                    name: "Lokyr Light".to_owned(),
                },
                Response::Done,
            ),
            (
                Request::RunCommand {
                    name: "conformer.ask".to_owned(),
                    args: Args::new(),
                },
                Response::Done,
            ),
            (
                Request::RunCommand {
                    name: "app.none".to_owned(),
                    args: Args::new(),
                },
                failed(Code::NotFound, "no command `app.none`"),
            ),
            (
                Request::RunCommand {
                    name: "conformer.ask".to_owned(),
                    args: Args::from([("n".to_owned(), Value::Integer(1))]),
                },
                failed(
                    Code::UnknownArgument,
                    "`conformer.ask` takes no argument `n`",
                ),
            ),
            (
                Request::OpenWindow {
                    environment: Default::default(),
                    directory: None,
                },
                Response::Done,
            ),
            (
                Request::OpenQuickWindow {
                    place: QuickPlace::default(),
                    directory: Some("~".to_owned()),
                },
                Response::Window(Some(window(0))),
            ),
            (
                Request::OpenQuickWindow {
                    place: QuickPlace {
                        primary: QuickLength::Percent(0.0),
                        ..QuickPlace::default()
                    },
                    directory: None,
                },
                failed(
                    Code::Failed,
                    "a quick window's length is a percentage above 0 and at most 100, or from 1 to 100000 points",
                ),
            ),
            (
                Request::OpenQuickWindow {
                    place: QuickPlace {
                        animation: 2001,
                        ..QuickPlace::default()
                    },
                    directory: None,
                },
                failed(
                    Code::Failed,
                    "a quick window slides from 0 to 2000 milliseconds, not 2001",
                ),
            ),
            (
                Request::ShowQuickWindow {
                    window: NO_WINDOW,
                    place: None,
                },
                failed(Code::NotFound, "there is no quick window 999999"),
            ),
            (
                Request::OpenWindow {
                    environment: Default::default(),
                    directory: Some("/tmp".to_owned()),
                },
                Response::Done,
            ),
            (
                Request::OpenWindow {
                    environment: Default::default(),
                    directory: Some("tmp".to_owned()),
                },
                failed(
                    Code::Failed,
                    "`tmp` is not a path that is absolute or from `~`",
                ),
            ),
            (Request::CloseWindow(world.window), Response::Done),
            (
                Request::CloseWindow(NO_WINDOW),
                failed(Code::NotFound, "there is no window 999999"),
            ),
            (Request::Quit, Response::Done),
            (
                Request::SetFontSize(Some(1000.0)),
                failed(
                    Code::Failed,
                    "the size, in points, is from 4 to 200, not 1000",
                ),
            ),
            (Request::SetFontSize(None), Response::Done),
        ])],
    }
}

/// A suggestion of `line` at `pane`'s prompt, or of none.
fn suggest(pane: PaneId, line: Option<String>) -> Request {
    Request::SuggestLine {
        pane,
        suggestion: line.map(lokyr_plugin_sdk::host::Suggestion::new),
    }
}

/// An ask of the commands run before that start with `start`, of `pane`.
fn past_commands(pane: PaneId, start: &str) -> Request {
    Request::PastCommands {
        pane,
        start: start.to_owned(),
        limit: 10,
    }
}

/// An ask of what completes the word at `pane`'s prompt, of its shell too as
/// `shell` says.
fn completions(pane: PaneId, shell: AskShell) -> Request {
    Request::Completions {
        pane,
        limit: 10,
        shell,
    }
}

/// What completes `line` at `pane`'s prompt, of `erase` and `insert`.
fn complete_line(pane: PaneId, line: &str, erase: usize, insert: &str) -> Request {
    Request::CompleteLine {
        pane,
        line: line.to_owned(),
        erase,
        insert: insert.to_owned(),
    }
}

/// What every plugin meets of its state and of the reads of rows: a state
/// kept, which a read of the same call does not see, and one refused; a
/// read of rows, whose rows come as an event; the styles of a row that the
/// pane does not hold, and of a pane not there.
fn state_and_rows(world: &World) -> Scenario {
    let kept = Data::Map(BTreeMap::from([("a".to_owned(), Data::Integer(1))]));
    Scenario {
        name: "state and rows".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (Request::SetState(kept.clone()), Response::Done),
                    (Request::State, Response::Data(Data::Nil)),
                    (
                        Request::SetState(Data::Text("x".repeat(MOST_STATE))),
                        failed(
                            Code::Failed,
                            &format!(
                                "a plugin's state is {MOST_STATE} bytes at most as JSON, not {}",
                                MOST_STATE + 2
                            ),
                        ),
                    ),
                    (
                        Request::ReadLines {
                            pane: world.pane,
                            first: world.row,
                            count: 1,
                        },
                        Response::Reading(0),
                    ),
                    (
                        Request::Styles {
                            pane: world.pane,
                            row: 1000,
                        },
                        Response::Styles(None),
                    ),
                    (
                        Request::Styles {
                            pane: NO_PANE,
                            row: 0,
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![Event::Lines {
                    id: 0,
                    pane: world.pane,
                    lines: vec![Line {
                        row: world.row,
                        text: LINE.to_owned(),
                        wrapped: false,
                    }],
                    complete: true,
                }],
            },
            // The commands run before, of a pane whose shell shows no prompt
            // that it types at: none, and no answer to the ask of the pane
            // before the last.
            Step {
                wait: 0,
                asks: vec![
                    (past_commands(world.pane, "git "), Response::Reading(0)),
                    (past_commands(world.pane, ""), Response::Reading(0)),
                    (
                        past_commands(NO_PANE, ""),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![Event::PastCommands {
                    id: 0,
                    pane: world.pane,
                    commands: Vec::new(),
                }],
            },
            // What completes a word, of a pane whose shell shows no prompt:
            // nothing, and no answer to the ask of the pane before the last.
            Step {
                wait: 0,
                asks: vec![
                    (
                        completions(world.pane, AskShell::Never),
                        Response::Reading(0),
                    ),
                    (completions(world.pane, AskShell::Now), Response::Reading(0)),
                    (
                        completions(world.pane, AskShell::Alone),
                        Response::Reading(0),
                    ),
                    (
                        completions(NO_PANE, AskShell::Again),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![Event::Completions {
                    id: 0,
                    pane: world.pane,
                    line: String::new(),
                    command: false,
                    start: 0,
                    cell: None,
                    completions: Vec::new(),
                    complete: true,
                    pending: false,
                }],
            },
            // A line completed, of a pane whose shell shows no prompt, and of
            // what no line takes.
            Step {
                wait: 0,
                asks: vec![
                    (
                        complete_line(world.pane, "ls", 0, " -l"),
                        failed(
                            Code::Unavailable,
                            &format!(
                                "the shell of the pane {} is not at its prompt",
                                world.pane.0
                            ),
                        ),
                    ),
                    (
                        complete_line(world.pane, "ls", 3, ""),
                        failed(Code::Failed, "a line of 2 characters loses no 3"),
                    ),
                    (
                        complete_line(world.pane, "ls", 0, "\r"),
                        failed(
                            Code::Failed,
                            "what completes a line holds no control character, nor one that hides",
                        ),
                    ),
                    (
                        complete_line(NO_PANE, "ls", 0, " -l"),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: Vec::new(),
            },
            // A search of the pane's terminal, whose one match, of the
            // program's line, comes as an event; and what is refused.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Search {
                            pane: world.pane,
                            query: SearchQuery {
                                text: "now".to_owned(),
                                ..SearchQuery::default()
                            },
                        },
                        Response::Searching(0),
                    ),
                    (
                        Request::Search {
                            pane: world.pane,
                            query: SearchQuery::default(),
                        },
                        failed(Code::Failed, "a search of no text finds nothing"),
                    ),
                    (
                        Request::Search {
                            pane: NO_PANE,
                            query: SearchQuery {
                                text: "now".to_owned(),
                                ..SearchQuery::default()
                            },
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::SearchMatches {
                            search: NO_SEARCH,
                            first: 0,
                            count: 10,
                        },
                        failed(Code::NotFound, "there is no search 999999"),
                    ),
                    (
                        Request::ShowMatches {
                            search: NO_SEARCH,
                            all: true,
                            current: None,
                        },
                        failed(Code::NotFound, "there is no search 999999"),
                    ),
                    (
                        Request::FilterMatches {
                            search: NO_SEARCH,
                            filter: true,
                        },
                        failed(Code::NotFound, "there is no search 999999"),
                    ),
                    (
                        Request::CurrentMatch(NO_SEARCH),
                        failed(Code::NotFound, "there is no search 999999"),
                    ),
                    (Request::EndSearch(NO_SEARCH), Response::Done),
                    (
                        Request::SelectCells {
                            pane: NO_PANE,
                            first: (0, 0),
                            last: (1, 0),
                            kind: SelectionKind::Cells,
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![Event::Searched {
                    id: 0,
                    pane: world.pane,
                    matches: vec![SearchMatch {
                        first: (24, world.row),
                        last: (26, world.row),
                    }],
                    count: 1,
                    done: true,
                }],
            },
            ask(vec![(Request::State, Response::Data(kept))]),
        ],
    }
}

/// The test plugin's panel, of the id `menu`.
pub const MENU: &str = "menu";

/// What every plugin meets of its views: a panel opened, whose render it
/// gives, a field's text set and a list's selection moved in its tree,
/// renders asked for, and what of them is refused, of a node of another
/// kind, a node not there, a view not its own, a panel of no id or of an
/// anchor not there.
fn views(world: &World) -> Scenario {
    let menu = ViewId::Panel(PanelId::from(MENU));
    let options = |anchor| PanelOptions {
        anchor,
        role: Role::Menu,
        close_outside: true,
        close_escape: true,
        takes_keys: false,
        close_typing: false,
    };
    let set_text = |key: &str| Request::SetText {
        view: menu.clone(),
        key: key.into(),
        text: "x".to_owned(),
        revision: 0,
    };
    let select = |key: &str| Request::Select {
        view: menu.clone(),
        key: key.into(),
        item: 1,
    };
    let status_bar = ViewId::StatusBar(world.window);
    Scenario {
        name: "views".to_owned(),
        capabilities: None,
        subscriptions: Vec::new(),
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::OpenPanel {
                            id: PanelId::from(MENU),
                            options: options(Anchor::Pointer(world.window)),
                        },
                        Response::Done,
                    ),
                    (
                        Request::OpenPanel {
                            id: PanelId::from(""),
                            options: options(Anchor::Pointer(world.window)),
                        },
                        failed(Code::InvalidName, "a panel's id is not empty"),
                    ),
                    (
                        Request::OpenPanel {
                            id: PanelId::from("other"),
                            options: options(Anchor::Pointer(NO_WINDOW)),
                        },
                        failed(Code::NotFound, "there is no window 999999"),
                    ),
                    (
                        Request::OpenPanel {
                            id: PanelId::from("other"),
                            options: options(Anchor::Cursor(NO_PANE)),
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    // An overlay across a pane's top, as a command's header.
                    (
                        Request::OpenPanel {
                            id: PanelId::from("header"),
                            options: PanelOptions {
                                anchor: Anchor::PaneTop(world.pane),
                                role: Role::Overlay,
                                close_outside: false,
                                close_escape: false,
                                takes_keys: false,
                                close_typing: false,
                            },
                        },
                        Response::Done,
                    ),
                    (Request::ClosePanel(PanelId::from("header")), Response::Done),
                    (
                        Request::OpenPanel {
                            id: PanelId::from("other"),
                            options: options(Anchor::PaneTop(NO_PANE)),
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![Event::PanelClosed(PanelId::from("header"))],
            },
            // Its render came as it opened.
            ask(vec![
                (set_text("query"), Response::Done),
                (select("results"), Response::Done),
                (
                    set_text("results"),
                    failed(Code::NotFound, "`results` is not a field"),
                ),
                (
                    select("query"),
                    failed(Code::NotFound, "`query` is not a list"),
                ),
                (
                    set_text("none"),
                    failed(
                        Code::NotFound,
                        &format!("the view {menu:?} has no node `none`"),
                    ),
                ),
                // The keyboard's focus given to a node, of none not there.
                (
                    Request::FocusNode {
                        view: menu.clone(),
                        key: "query".into(),
                    },
                    Response::Done,
                ),
                (
                    Request::FocusNode {
                        view: menu.clone(),
                        key: "none".into(),
                    },
                    failed(
                        Code::NotFound,
                        &format!("the view {menu:?} has no node `none`"),
                    ),
                ),
                // Of a view that the call renders, a node and a list of the
                // tree to come, which the app takes the focus and the
                // selection to as it shows it.
                (Request::RequestRender(menu.clone()), Response::Done),
                (
                    Request::FocusNode {
                        view: menu.clone(),
                        key: "to-come".into(),
                    },
                    Response::Done,
                ),
                (select("to-come"), Response::Done),
                // A node shown, of a render that the view may have yet to
                // show, and none of a view that it has not rendered.
                (
                    Request::Reveal {
                        view: menu.clone(),
                        key: "results".into(),
                    },
                    Response::Done,
                ),
                (
                    Request::Reveal {
                        view: status_bar.clone(),
                        key: "x".into(),
                    },
                    failed(
                        Code::NotFound,
                        &format!("the plugin has rendered no view {status_bar:?}"),
                    ),
                ),
                (
                    Request::RequestRender(status_bar.clone()),
                    failed(
                        Code::NotFound,
                        &format!("the plugin has no view {status_bar:?}"),
                    ),
                ),
            ]),
            Step {
                wait: 0,
                asks: vec![(Request::ClosePanel(PanelId::from(MENU)), Response::Done)],
                posts: Vec::new(),
                heard: vec![Event::PanelClosed(PanelId::from(MENU))],
            },
        ],
    }
}

/// What every plugin meets of the workspace's writes, of the tabs, the
/// splits and the windows that its calls open, which a later write of the
/// same call finds, and of their events; what of them is refused; and the
/// workspace left as the scenario found it.
fn workspace(world: &World) -> Scenario {
    let (w, t, p) = (world.window, world.tab, world.pane);
    let ws = |event| Event::Workspace(event);
    let info = |id, active, focused, panes: Vec<PaneId>, zoomed| TabInfo {
        id,
        window: w,
        kind: lokyr_plugin_sdk::host::TabKind::Terminal,
        title: String::new(),
        color: None,
        active,
        focused,
        panes,
        zoomed,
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
    let split = |ratio| Layout::Split {
        direction: Direction::Vertical,
        ratio,
        first: Box::new(Layout::Pane(pane(0))),
        second: Box::new(Layout::Pane(pane(1))),
    };
    let names = WorkspaceEvent::NAMES.iter().map(|&name| name.to_owned());
    Scenario {
        name: "the workspace".to_owned(),
        capabilities: None,
        subscriptions: names.collect(),
        steps: vec![
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: Some("~/x".to_owned()),
                        },
                        Response::Tab {
                            tab: tab(0),
                            pane: pane(0),
                        },
                    ),
                    (
                        Request::Split {
                            environment: Default::default(),
                            pane: pane(0),
                            direction: Direction::Vertical,
                            side: Side::Second,
                            directory: None,
                        },
                        Response::Pane(Some(pane(1))),
                    ),
                    (
                        Request::SendText {
                            pane: pane(1),
                            text: "x".to_owned(),
                        },
                        Response::Done,
                    ),
                    (Request::ActivateTab(tab(0)), Response::Done),
                    (Request::FocusPane(pane(1)), Response::Done),
                    (
                        Request::Zoom {
                            tab: tab(0),
                            pane: Some(pane(0)),
                        },
                        Response::Done,
                    ),
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: NO_WINDOW,
                            index: None,
                            directory: None,
                        },
                        failed(Code::NotFound, "there is no window 999999"),
                    ),
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: Some("x".to_owned()),
                        },
                        failed(
                            Code::Failed,
                            "`x` is not a path that is absolute or from `~`",
                        ),
                    ),
                    (
                        Request::CloseTab {
                            tab: NO_TAB,
                            ask: false,
                            keep: 0,
                        },
                        failed(Code::NotFound, "there is no tab 999999"),
                    ),
                    (
                        Request::ClosePane {
                            pane: NO_PANE,
                            ask: true,
                        },
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    (
                        Request::MoveTab {
                            tab: tab(0),
                            window: NO_WINDOW,
                            index: 0,
                        },
                        failed(Code::NotFound, "there is no window 999999"),
                    ),
                    (
                        Request::ResizePane {
                            pane: p,
                            edge: Edge::Right,
                            by: 2.0,
                        },
                        failed(Code::Failed, "a resize of 2 is not a share from -1 to 1"),
                    ),
                    (
                        Request::SetRatio {
                            tab: t,
                            path: Vec::new(),
                            ratio: Some(3.0),
                        },
                        failed(Code::Failed, "a split's ratio is a share from 0 to 1"),
                    ),
                    // Of no change: a pane of no edge, a tab of one pane.
                    (
                        Request::ResizePane {
                            pane: p,
                            edge: Edge::Right,
                            by: 0.1,
                        },
                        Response::Done,
                    ),
                    (Request::Equalize(t), Response::Done),
                ],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::TabCreated {
                        tab: tab(0),
                        window: w,
                        index: 1,
                    }),
                    ws(WorkspaceEvent::PaneCreated {
                        pane: pane(0),
                        tab: tab(0),
                    }),
                    ws(WorkspaceEvent::PaneCreated {
                        pane: pane(1),
                        tab: tab(0),
                    }),
                    ws(WorkspaceEvent::LayoutChanged { tab: tab(0) }),
                    ws(WorkspaceEvent::TabActivated {
                        tab: tab(0),
                        window: w,
                    }),
                    ws(WorkspaceEvent::PaneFocused {
                        pane: pane(1),
                        tab: tab(0),
                    }),
                    ws(WorkspaceEvent::LayoutChanged { tab: tab(0) }),
                    // The zoomed pane takes the keyboard.
                    ws(WorkspaceEvent::PaneFocused {
                        pane: pane(0),
                        tab: tab(0),
                    }),
                ],
            },
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Windows,
                        Response::Windows(vec![WindowInfo {
                            id: w,
                            tabs: vec![t, tab(0)],
                            active: tab(0),
                            number: None,
                            keys: None,
                            bell: false,
                            title: WINDOW_TITLE.to_owned(),
                            quick: false,
                            hidden: false,
                        }]),
                    ),
                    (
                        Request::Tabs(w),
                        Response::Tabs(vec![
                            info(t, false, p, vec![p], None),
                            info(tab(0), true, pane(0), vec![pane(0), pane(1)], Some(pane(0))),
                        ]),
                    ),
                    // In the order of their use: the tab shown last first.
                    (
                        Request::RecentTabs(w),
                        Response::Tabs(vec![
                            info(tab(0), true, pane(0), vec![pane(0), pane(1)], Some(pane(0))),
                            info(t, false, p, vec![p], None),
                        ]),
                    ),
                    (Request::Layout(tab(0)), Response::Layout(split(None))),
                    (Request::FocusedPane, Response::Pane(Some(pane(0)))),
                    (
                        Request::SetRatio {
                            tab: tab(0),
                            path: Vec::new(),
                            ratio: Some(0.3),
                        },
                        Response::Done,
                    ),
                    (
                        Request::PaneGrid(pane(1)),
                        Response::Grid {
                            columns: 80,
                            rows: 24,
                        },
                    ),
                    // The title of a pane not there, as a pane's title of
                    // its program's folder is the kernel's alone to know.
                    (
                        Request::PaneTitle(NO_PANE),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    // And its label's, alike.
                    (
                        Request::PaneLabel(NO_PANE),
                        failed(Code::NotFound, "there is no pane 999999"),
                    ),
                    // Swapped, and back.
                    (
                        Request::SwapPanes {
                            pane: pane(0),
                            with: pane(1),
                        },
                        Response::Done,
                    ),
                    (
                        Request::SwapPanes {
                            pane: pane(1),
                            with: pane(0),
                        },
                        Response::Done,
                    ),
                    (
                        Request::MoveTab {
                            tab: tab(0),
                            window: w,
                            index: 0,
                        },
                        Response::Done,
                    ),
                    (
                        Request::TabToNewWindow {
                            tab: tab(0),
                            at: Some(ScreenPoint { x: 40.0, y: 60.0 }),
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::LayoutChanged { tab: tab(0) }),
                    ws(WorkspaceEvent::LayoutChanged { tab: tab(0) }),
                    ws(WorkspaceEvent::LayoutChanged { tab: tab(0) }),
                    ws(WorkspaceEvent::TabMoved {
                        tab: tab(0),
                        from: w,
                        window: w,
                        index: 0,
                    }),
                    ws(WorkspaceEvent::WindowOpened { window: window(0) }),
                    ws(WorkspaceEvent::TabMoved {
                        tab: tab(0),
                        from: w,
                        window: window(0),
                        index: 0,
                    }),
                    ws(WorkspaceEvent::TabActivated { tab: t, window: w }),
                ],
            },
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::Windows,
                        Response::Windows(vec![
                            WindowInfo {
                                id: w,
                                tabs: vec![t],
                                active: t,
                                number: None,
                                keys: None,
                                bell: false,
                                title: WINDOW_TITLE.to_owned(),
                                quick: false,
                                hidden: false,
                            },
                            WindowInfo {
                                id: window(0),
                                tabs: vec![tab(0)],
                                active: tab(0),
                                number: None,
                                keys: None,
                                bell: false,
                                title: String::new(),
                                quick: false,
                                hidden: false,
                            },
                        ]),
                    ),
                    (Request::FocusedPane, Response::Pane(Some(p))),
                    (Request::Layout(tab(0)), Response::Layout(split(Some(0.3)))),
                    (Request::PaneToNewWindow(pane(1)), Response::Done),
                    (
                        Request::PaneToNewTab {
                            pane: pane(0),
                            window: w,
                            index: 5,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::LayoutChanged { tab: tab(0) }),
                    ws(WorkspaceEvent::WindowOpened { window: window(1) }),
                    ws(WorkspaceEvent::TabCreated {
                        tab: tab(1),
                        window: window(1),
                        index: 0,
                    }),
                    ws(WorkspaceEvent::PaneMoved {
                        pane: pane(1),
                        from: tab(0),
                        tab: tab(1),
                    }),
                    ws(WorkspaceEvent::TabMoved {
                        tab: tab(0),
                        from: window(0),
                        window: w,
                        index: 1,
                    }),
                    ws(WorkspaceEvent::WindowClosed { window: window(0) }),
                ],
            },
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::CloseTab {
                            tab: tab(1),
                            ask: false,
                            keep: 0,
                        },
                        Response::Done,
                    ),
                    // Of a shell at its prompt, as the user confirms it,
                    // kept to give back.
                    (
                        Request::CloseTab {
                            tab: tab(0),
                            ask: true,
                            keep: 10,
                        },
                        Response::Done,
                    ),
                ],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::PaneClosed {
                        pane: pane(1),
                        tab: tab(1),
                    }),
                    ws(WorkspaceEvent::TabClosed {
                        tab: tab(1),
                        window: window(1),
                    }),
                    ws(WorkspaceEvent::WindowClosed { window: window(1) }),
                    ws(WorkspaceEvent::PaneClosed {
                        pane: pane(0),
                        tab: tab(0),
                    }),
                    ws(WorkspaceEvent::TabClosed {
                        tab: tab(0),
                        window: w,
                    }),
                ],
            },
            // Given back at its place, which it shows, as a tab opened anew;
            // then closed for good. One past a day's keep refused.
            Step {
                wait: 0,
                asks: vec![
                    (Request::ReopenTab(w), Response::Done),
                    (
                        Request::ReopenTab(NO_WINDOW),
                        failed(Code::NotFound, "there is no window 999999"),
                    ),
                    (
                        Request::CloseTab {
                            tab: t,
                            ask: false,
                            keep: 86_401,
                        },
                        failed(
                            Code::Failed,
                            "a closed tab is kept a day at most, not 86401 seconds",
                        ),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::TabCreated {
                        tab: tab(0),
                        window: w,
                        index: 1,
                    }),
                    ws(WorkspaceEvent::PaneCreated {
                        pane: pane(0),
                        tab: tab(0),
                    }),
                    ws(WorkspaceEvent::TabActivated {
                        tab: tab(0),
                        window: w,
                    }),
                ],
            },
            Step {
                wait: 0,
                asks: vec![(
                    Request::CloseTab {
                        tab: tab(0),
                        ask: false,
                        keep: 0,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::PaneClosed {
                        pane: pane(0),
                        tab: tab(0),
                    }),
                    ws(WorkspaceEvent::TabClosed {
                        tab: tab(0),
                        window: w,
                    }),
                    ws(WorkspaceEvent::TabActivated { tab: t, window: w }),
                ],
            },
            // A new tab into the first's pane, below it, whole, half and
            // half: the tab goes, the first showing still; and none into a
            // pane of its own.
            Step {
                wait: 0,
                asks: vec![
                    (
                        Request::NewTab {
                            environment: Default::default(),
                            window: w,
                            index: None,
                            directory: None,
                        },
                        Response::Tab {
                            tab: tab(2),
                            pane: pane(2),
                        },
                    ),
                    (
                        Request::TabIntoPane {
                            tab: tab(2),
                            pane: p,
                            edge: Edge::Bottom,
                        },
                        Response::Done,
                    ),
                    (
                        Request::TabIntoPane {
                            tab: t,
                            pane: p,
                            edge: Edge::Left,
                        },
                        failed(Code::Failed, OWN_PANE),
                    ),
                ],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::TabCreated {
                        tab: tab(2),
                        window: w,
                        index: 1,
                    }),
                    ws(WorkspaceEvent::PaneCreated {
                        pane: pane(2),
                        tab: tab(2),
                    }),
                    ws(WorkspaceEvent::PaneMoved {
                        pane: pane(2),
                        from: tab(2),
                        tab: t,
                    }),
                    ws(WorkspaceEvent::TabClosed {
                        tab: tab(2),
                        window: w,
                    }),
                    ws(WorkspaceEvent::LayoutChanged { tab: t }),
                    ws(WorkspaceEvent::PaneFocused {
                        pane: pane(2),
                        tab: t,
                    }),
                ],
            },
            ask(vec![(
                Request::Layout(t),
                Response::Layout(Layout::Split {
                    direction: Direction::Vertical,
                    ratio: Some(0.5),
                    first: Box::new(Layout::Pane(p)),
                    second: Box::new(Layout::Pane(pane(2))),
                }),
            )]),
            // Its pane closed, the first as it was, for the next scenarios.
            Step {
                wait: 0,
                asks: vec![(
                    Request::ClosePane {
                        pane: pane(2),
                        ask: false,
                    },
                    Response::Done,
                )],
                posts: Vec::new(),
                heard: vec![
                    ws(WorkspaceEvent::PaneClosed {
                        pane: pane(2),
                        tab: t,
                    }),
                    ws(WorkspaceEvent::LayoutChanged { tab: t }),
                    ws(WorkspaceEvent::PaneFocused { pane: p, tab: t }),
                ],
            },
            ask(vec![(
                Request::Windows,
                Response::Windows(vec![WindowInfo {
                    id: w,
                    tabs: vec![t],
                    active: t,
                    number: None,
                    keys: None,
                    bell: false,
                    title: WINDOW_TITLE.to_owned(),
                    quick: false,
                    hidden: false,
                }]),
            )]),
        ],
    }
}

/// The windows' titles: the system's, of the shown tab's folder and
/// program, to a plugin that reads the processes; to another, the shown
/// tab's title, as a read of the tabs tells it, of neither.
fn window_titles(world: &World, reads: bool) -> Scenario {
    let (w, t) = (world.window, world.tab);
    let windows = |title: &str| {
        (
            Request::Windows,
            Response::Windows(vec![WindowInfo {
                id: w,
                tabs: vec![t],
                active: t,
                number: None,
                keys: None,
                bell: false,
                title: title.to_owned(),
                quick: false,
                hidden: false,
            }]),
        )
    };
    let title = |title: Option<&str>| {
        (
            Request::SetTabTitle {
                tab: t,
                title: title.map(str::to_owned),
            },
            Response::Done,
        )
    };
    Scenario {
        name: format!(
            "the windows' titles, to a plugin that {} the processes",
            if reads { "reads" } else { "does not read" }
        ),
        capabilities: (!reads).then(|| vec![Capability::PaneView]),
        subscriptions: Vec::new(),
        steps: vec![
            ask(vec![
                windows(if reads { WINDOW_TITLE } else { "" }),
                title(Some("named")),
            ]),
            // Its write done after the call, as every write is.
            ask(vec![
                windows(if reads { WINDOW_TITLE } else { "named" }),
                title(None),
            ]),
        ],
    }
}

/// `scenario` as JSON, as a front end of another language takes it.
pub fn json(scenario: &Scenario) -> String {
    serde_json::to_string_pretty(scenario).expect("a scenario writes as JSON")
}

/// The scenario of `text`, its JSON.
pub fn from_json(text: &str) -> Scenario {
    serde_json::from_str(text).expect("a scenario reads from JSON")
}
