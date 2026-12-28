//! The conformance suite of the plugin API: scenarios that a test plugin
//! runs, each of calls, which make requests, and of deliveries of events,
//! whose trace, each request with its answer and each batch of events that
//! the plugin heard, every host and every front end of the API gives
//! alike: the kernel's host, and the SDK's fake host, which plugins' unit
//! tests take for it, both of the Rust front end. A front end of another
//! language takes the scenarios as JSON, `scenarios::json`, and gives its
//! trace to compare.

mod scenarios;

use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

use lokyr_kernel::commands::{Args, Error, Registry};
use lokyr_kernel::l10n::{KERNEL, Texts};
use lokyr_kernel::plugins::{
    Clipboard, Closing, Context, Cx, Event, Image, ImageSpec, Images, Panes, Plugin, Plugins,
    Request as AppRequest,
};
use lokyr_kernel::workspace::{Environment, Grid, Pane, PaneId, Settings, Workspace};
use lokyr_plugin_host_luau::conformer::{Conformer as LuauConformer, Ids, Taken};
use lokyr_plugin_sdk::command::Capability;
use lokyr_plugin_sdk::event::WorkspaceEvent;
use lokyr_plugin_sdk::fake::FakeHost;
use lokyr_plugin_sdk::host::{self, Layout, TabInfo, WindowInfo};
use lokyr_plugin_sdk::message::{Data, Request, Response};
use lokyr_plugin_sdk::ui::ViewId;
use lokyr_plugin_sdk::view::{ListItem, Node};
use lokyr_pty::Program;
use lokyr_vt_core::terminal::Colors;

use scenarios::{SYMBOL, Scenario, World};

/// What the test plugin did and heard, in its order.
#[derive(Clone, Debug, PartialEq)]
pub enum Entry {
    /// A request, and the host's answer, of which the ids of a read and of
    /// a decoration, each host's own, are 0.
    Asked(Request, Response),
    /// A batch of events.
    Heard(Vec<Event>),
}

/// The name of the test plugin's one command, whose calls make a step's
/// requests.
const ASK: &str = "conformer.ask";

/// The test plugin: each call of its command makes the next step's
/// requests, in their order, through the front end's own requests, of the
/// host's ids of their symbols; its trace takes them with their answers,
/// and the events that it hears, of the symbols of the ids that the
/// scenario opened. Its panel's tree is of a field and a list.
struct Conformer {
    asks: VecDeque<Vec<Request>>,
    subscriptions: Vec<String>,
    symbols: Symbols,
    trace: Rc<RefCell<Vec<Entry>>>,
}

impl Plugin for Conformer {
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        cx.register_command(scenarios::ask_command())?;
        let names: Vec<&str> = self.subscriptions.iter().map(String::as_str).collect();
        cx.subscribe(&names)
    }

    fn on_command(&mut self, cx: &mut Cx<'_>, _: &str, _: Args) -> Result<(), Error> {
        for request in self.asks.pop_front().unwrap_or_default() {
            let asked = self.symbols.resolved(&request);
            let response = self.symbols.response(cx.request(asked));
            self.trace
                .borrow_mut()
                .push(Entry::Asked(request, response));
        }
        Ok(())
    }

    fn on_event(&mut self, _: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        let heard = events
            .iter()
            .map(|event| self.symbols.event(event.clone()))
            .collect();
        self.trace.borrow_mut().push(Entry::Heard(heard));
        Ok(())
    }

    fn render(&mut self, _: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        let ViewId::Panel(_) = view else {
            return None;
        };
        Some(Node::container(vec![
            Node::field("Find").key("query"),
            Node::list(
                Node::text("row"),
                2,
                (0, vec![ListItem::default(), ListItem::default()]),
            )
            .key("results"),
            // A part of a theme of a name, of a terminal's specimen.
            Node::themed(
                "Lokyr Dark",
                vec![Node::text("part"), Node::terminal_specimen()],
            ),
        ]))
    }
}

/// The ids of the windows, the tabs, the panes and the timers that a
/// scenario opened, each host's own, in the order in which the trace met
/// them, the `k`th of each kind of the symbol `k`; the world's ids stand
/// for themselves.
struct Symbols {
    world: World,
    windows: Vec<u64>,
    tabs: Vec<u64>,
    panes: Vec<u64>,
    timers: Vec<u64>,
    groups: Vec<u64>,
    sessions: Vec<u64>,
}

impl Symbols {
    fn new(world: &World) -> Self {
        Self {
            world: world.clone(),
            windows: Vec::new(),
            tabs: Vec::new(),
            panes: Vec::new(),
            timers: Vec::new(),
            groups: Vec::new(),
            sessions: Vec::new(),
        }
    }

    /// `request` of the host's ids of its symbols, which the trace met
    /// before.
    fn resolved(&self, request: &Request) -> Request {
        fn resolve(value: &mut serde_json::Value, symbols: &Symbols) {
            match value {
                serde_json::Value::Number(number) => {
                    if let Some(symbol) = number.as_u64().filter(|&id| id >= SYMBOL) {
                        let (kind, k) = (symbol / SYMBOL, (symbol % SYMBOL) as usize);
                        let ids = match kind {
                            1 => &symbols.windows,
                            2 => &symbols.tabs,
                            3 => &symbols.panes,
                            4 => &symbols.timers,
                            5 => &symbols.groups,
                            _ => &symbols.sessions,
                        };
                        let id = ids.get(k).unwrap_or_else(|| {
                            panic!(
                                "the symbol {k} of the kind {kind}, which the trace did not meet"
                            )
                        });
                        *value = serde_json::Value::from(*id);
                    }
                }
                serde_json::Value::Array(items) => {
                    items.iter_mut().for_each(|item| resolve(item, symbols));
                }
                serde_json::Value::Object(map) => {
                    map.values_mut().for_each(|item| resolve(item, symbols));
                }
                _ => {}
            }
        }
        let mut value = serde_json::to_value(request).expect("a request writes as JSON");
        resolve(&mut value, self);
        serde_json::from_value(value).expect("a request reads from JSON")
    }

    /// The symbol of the id `id`, of the kind `kind`, of those of `ids`.
    fn symbol(ids: &mut Vec<u64>, id: u64, kind: u64) -> u64 {
        let k = match ids.iter().position(|&met| met == id) {
            Some(k) => k,
            None => {
                ids.push(id);
                ids.len() - 1
            }
        };
        kind * SYMBOL + k as u64
    }

    fn window(&mut self, id: host::WindowId) -> host::WindowId {
        if id == self.world.window {
            return id;
        }
        host::WindowId(Self::symbol(&mut self.windows, id.0, 1))
    }

    fn tab(&mut self, id: host::TabId) -> host::TabId {
        if id == self.world.tab {
            return id;
        }
        host::TabId(Self::symbol(&mut self.tabs, id.0, 2))
    }

    fn pane(&mut self, id: host::PaneId) -> host::PaneId {
        if id == self.world.pane {
            return id;
        }
        host::PaneId(Self::symbol(&mut self.panes, id.0, 3))
    }

    fn timer(&mut self, id: u64) -> u64 {
        Self::symbol(&mut self.timers, id, 4)
    }

    fn group(&mut self, id: host::GroupId) -> host::GroupId {
        host::GroupId(Self::symbol(&mut self.groups, id.0, 5))
    }

    fn session(&mut self, id: host::SessionId) -> host::SessionId {
        host::SessionId(Self::symbol(&mut self.sessions, id.0, 6))
    }

    fn layout(&mut self, layout: Layout) -> Layout {
        match layout {
            Layout::Pane(pane) => Layout::Pane(self.pane(pane)),
            Layout::Split {
                direction,
                ratio,
                first,
                second,
            } => Layout::Split {
                direction,
                ratio,
                first: Box::new(self.layout(*first)),
                second: Box::new(self.layout(*second)),
            },
        }
    }

    /// `response` of the symbols of its ids, of which the ids of a read
    /// and of a decoration are 0.
    fn response(&mut self, response: Response) -> Response {
        match response {
            Response::Decoration(_) => Response::Decoration(0),
            Response::Reading(_) => Response::Reading(0),
            Response::Searching(_) => Response::Searching(0),
            Response::Asking(_) => Response::Asking(0),
            Response::Image(image) => Response::Image(lokyr_plugin_sdk::image::Image {
                id: image.id.map(|_| 0),
                ..image
            }),
            Response::Timer(id) => Response::Timer(self.timer(id)),
            Response::Window(window) => Response::Window(window.map(|id| self.window(id))),
            Response::Pane(pane) => Response::Pane(pane.map(|id| self.pane(id))),
            Response::Tab { tab, pane } => Response::Tab {
                tab: self.tab(tab),
                pane: self.pane(pane),
            },
            Response::Windows(windows) => Response::Windows(
                windows
                    .into_iter()
                    .map(|window| WindowInfo {
                        id: self.window(window.id),
                        tabs: window.tabs.into_iter().map(|id| self.tab(id)).collect(),
                        active: self.tab(window.active),
                        ..window
                    })
                    .collect(),
            ),
            Response::Tabs(tabs) => Response::Tabs(
                tabs.into_iter()
                    .map(|info| TabInfo {
                        id: self.tab(info.id),
                        window: self.window(info.window),
                        kind: lokyr_plugin_sdk::host::TabKind::Terminal,
                        title: info.title,
                        color: info.color,
                        active: info.active,
                        focused: self.pane(info.focused),
                        panes: info.panes.into_iter().map(|id| self.pane(id)).collect(),
                        zoomed: info.zoomed.map(|id| self.pane(id)),
                        group: info.group.map(|id| self.group(id)),
                        ..info
                    })
                    .collect(),
            ),
            Response::Group(group) => Response::Group(self.group(group)),
            Response::Groups(groups) => Response::Groups(
                groups
                    .into_iter()
                    .map(|info| lokyr_plugin_sdk::host::GroupInfo {
                        id: self.group(info.id),
                        window: self.window(info.window),
                        tabs: info.tabs.into_iter().map(|id| self.tab(id)).collect(),
                        ..info
                    })
                    .collect(),
            ),
            Response::Session(session) => Response::Session(self.session(session)),
            Response::Sessions(sessions) => Response::Sessions(
                sessions
                    .into_iter()
                    .map(|info| host::SessionInfo {
                        id: self.session(info.id),
                        windows: info.windows.into_iter().map(|id| self.window(id)).collect(),
                        ..info
                    })
                    .collect(),
            ),
            Response::Layout(layout) => Response::Layout(self.layout(layout)),
            other => other,
        }
    }

    /// `event` of the symbols of its ids, of which a read's id is 0.
    fn event(&mut self, event: Event) -> Event {
        use WorkspaceEvent as W;
        match event {
            Event::Lines {
                pane,
                lines,
                complete,
                ..
            } => Event::Lines {
                id: 0,
                pane: self.pane(pane),
                lines,
                complete,
            },
            Event::PastCommands { pane, commands, .. } => Event::PastCommands {
                id: 0,
                pane: self.pane(pane),
                commands,
            },
            Event::Completions {
                pane,
                line,
                command,
                start,
                cell,
                completions,
                complete,
                pending,
                ..
            } => Event::Completions {
                id: 0,
                pane: self.pane(pane),
                line,
                command,
                start,
                cell,
                completions,
                complete,
                pending,
            },
            Event::Searched {
                pane,
                matches,
                count,
                done,
                ..
            } => Event::Searched {
                id: 0,
                pane: self.pane(pane),
                matches,
                count,
                done,
            },
            Event::Answered { text, .. } => Event::Answered { id: 0, text },
            Event::Chosen { button, .. } => Event::Chosen { id: 0, button },
            Event::Saved { path, error, .. } => Event::Saved { id: 0, path, error },
            Event::PopupClosed { pane, status } => Event::PopupClosed {
                pane: self.pane(pane),
                status,
            },
            Event::Package { line, .. } => Event::Package { id: 0, line },
            Event::PackagesEnded { ok, .. } => Event::PackagesEnded { id: 0, ok },
            Event::Timer { id } => Event::Timer { id: self.timer(id) },
            Event::ViewportChanged { pane, viewport } => Event::ViewportChanged {
                pane: self.pane(pane),
                viewport,
            },
            Event::LineChanged { pane, line } => Event::LineChanged {
                pane: self.pane(pane),
                line,
            },
            Event::CommandStarted { pane, command } => Event::CommandStarted {
                pane: self.pane(pane),
                command,
            },
            Event::CommandEnded {
                pane,
                command,
                status,
            } => Event::CommandEnded {
                pane: self.pane(pane),
                command,
                status,
            },
            Event::Workspace(change) => Event::Workspace(match change {
                W::WindowOpened { window } => W::WindowOpened {
                    window: self.window(window),
                },
                W::WindowClosed { window } => W::WindowClosed {
                    window: self.window(window),
                },
                W::TabCreated { tab, window, index } => W::TabCreated {
                    tab: self.tab(tab),
                    window: self.window(window),
                    index,
                },
                W::TabClosed { tab, window } => W::TabClosed {
                    tab: self.tab(tab),
                    window: self.window(window),
                },
                W::TabActivated { tab, window } => W::TabActivated {
                    tab: self.tab(tab),
                    window: self.window(window),
                },
                W::TabMoved {
                    tab,
                    from,
                    window,
                    index,
                } => W::TabMoved {
                    tab: self.tab(tab),
                    from: self.window(from),
                    window: self.window(window),
                    index,
                },
                W::PaneCreated { pane, tab } => W::PaneCreated {
                    pane: self.pane(pane),
                    tab: self.tab(tab),
                },
                W::PaneClosed { pane, tab } => W::PaneClosed {
                    pane: self.pane(pane),
                    tab: self.tab(tab),
                },
                W::PaneFocused { pane, tab } => W::PaneFocused {
                    pane: self.pane(pane),
                    tab: self.tab(tab),
                },
                W::PaneMoved { pane, from, tab } => W::PaneMoved {
                    pane: self.pane(pane),
                    from: self.tab(from),
                    tab: self.tab(tab),
                },
                W::LayoutChanged { tab } => W::LayoutChanged { tab: self.tab(tab) },
                W::TabChanged { tab } => W::TabChanged { tab: self.tab(tab) },
                W::PaneChanged { pane, tab } => W::PaneChanged {
                    pane: self.pane(pane),
                    tab: self.tab(tab),
                },
                W::GroupChanged { group, window } => W::GroupChanged {
                    group: self.group(group),
                    window: self.window(window),
                },
                W::SessionChanged { session } => W::SessionChanged {
                    session: self.session(session),
                },
                W::BroadcastChanged { window } => W::BroadcastChanged {
                    window: self.window(window),
                },
            }),
            other => other,
        }
    }
}

impl Ids for Symbols {
    fn resolved(&self, request: &Request) -> Request {
        Symbols::resolved(self, request)
    }

    fn response(&mut self, response: Response) -> Response {
        Symbols::response(self, response)
    }

    fn event(&mut self, event: Event) -> Event {
        Symbols::event(self, event)
    }
}

/// The front end of a test plugin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Front {
    /// The SDK's, of Rust.
    Rust,
    /// Luau's, whose plugin takes the scenario as JSON.
    Luau,
}

/// What a test plugin did and heard so far.
type Trace = Box<dyn Fn() -> Vec<Entry>>;

/// The test plugin of `scenario`, in `world`, of the front end `front`, and
/// its trace.
fn conformer(scenario: &Scenario, world: &World, front: Front) -> (Box<dyn Plugin>, Trace) {
    let asks = |scenario: &Scenario| -> VecDeque<Vec<Request>> {
        scenario
            .steps
            .iter()
            .filter(|step| !step.asks.is_empty())
            .map(|step| {
                step.asks
                    .iter()
                    .map(|(request, _)| request.clone())
                    .collect()
            })
            .collect()
    };
    match front {
        Front::Rust => {
            let trace = Rc::new(RefCell::new(Vec::new()));
            let plugin = Conformer {
                asks: asks(scenario),
                subscriptions: scenario.subscriptions.clone(),
                symbols: Symbols::new(world),
                trace: Rc::clone(&trace),
            };
            (Box::new(plugin), Box::new(move || trace.borrow().clone()))
        }
        Front::Luau => {
            let given = scenarios::from_json(&scenarios::json(scenario));
            let (plugin, trace) = LuauConformer::new(
                name(scenario),
                scenarios::ask_command(),
                given.subscriptions.clone(),
                asks(&given),
                Box::new(Symbols::new(world)),
            );
            let entries = move || {
                trace
                    .borrow()
                    .iter()
                    .map(|taken| match taken {
                        Taken::Asked(request, response) => {
                            Entry::Asked(request.clone(), response.clone())
                        }
                        Taken::Heard(events) => Entry::Heard(events.clone()),
                    })
                    .collect()
            };
            (Box::new(plugin), Box::new(entries))
        }
    }
}

/// The trace that `scenario` asks for: each step's requests with their
/// answers, and the events that each step has the plugin hear.
fn expected(scenario: &Scenario) -> Vec<Entry> {
    let mut trace = Vec::new();
    for step in &scenario.steps {
        trace.extend(
            step.asks
                .iter()
                .map(|(request, response)| Entry::Asked(request.clone(), response.clone())),
        );
        if !step.heard.is_empty() {
            trace.push(Entry::Heard(step.heard.clone()));
        }
    }
    trace
}

/// The clipboard of the kernel's host.
#[derive(Default)]
struct Board(Option<String>);

impl Clipboard for Board {
    fn text(&self) -> Option<String> {
        self.0.clone()
    }

    fn set_text(&mut self, text: &str) {
        self.0 = Some(text.to_owned());
    }

    fn set_image(&mut self, _: &[u8]) {
        self.0 = None;
    }
}

/// The images of the kernel's host: a clear pixel each, at the scale
/// asked for or the fake's display's, lowered past the most, as the fake
/// host draws nothing.
struct Blank;

impl Images for Blank {
    fn render(&mut self, _: &str, image: &ImageSpec) -> Result<Image, String> {
        let mut rendered = lokyr_plugin_sdk::image::nominal(image, lokyr_plugin_sdk::fake::SCALE)
            .map_err(|error| error.message)?;
        // An id of its own, which the trace tells as 0, as the fake's.
        rendered.id = image.keep.then_some(1);
        Ok(rendered)
    }

    fn drop_image(&mut self, _: &str, _: u64) {}
}

/// The grid of the kernel's host's panes.
const GRID: Grid = Grid {
    columns: 80,
    rows: 24,
    cell_width: 8,
    cell_height: 16,
};

/// What starts the panes of the kernel's host: a shell that waits.
struct Spawner;

impl Panes for Spawner {
    fn spawn(&mut self, id: PaneId, _: Option<&Pane>, _: Option<&str>) -> Pane {
        Pane::spawn_as(
            id,
            &Program::command("/bin/sh", ["-c", "sleep 30"]),
            &Environment::default(),
            &Settings::default(),
            GRID,
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        )
    }
}

/// The kernel's host's state: its registry, its workspace and its
/// clipboard, of the world of the scenarios, a window of a pane in `/`
/// whose program wrote [`scenarios::LINE`], then a command that the shell
/// would mark, `true`, and a prompt.
struct Kernel {
    registry: Registry,
    workspace: Workspace,
    spawner: Spawner,
    clipboard: Board,
    images: Blank,
    world: World,
    /// The host's time, which the scenarios' steps move on.
    clock: Instant,
    /// The plugins of the world, as a read of them tells.
    plugin_infos: Vec<host::PluginInfo>,
    folders: lokyr_kernel::session_folders::Cache,
    tailnet: lokyr_kernel::tailnet::Cache,
    ssh_hosts: lokyr_kernel::ssh::config::Cache,
    history: lokyr_kernel::history::History,
    completions: lokyr_kernel::completions::Completions,
    /// The config in force, the default.
    config: lokyr_kernel::config::Config,
}

impl Kernel {
    fn new() -> Self {
        let pane = Pane::spawn(
            &Program::command(
                "/bin/sh",
                [
                    "-c",
                    &format!(
                        "cd /; printf '%s\\n' '{}'; printf '{}'; sleep 30",
                        scenarios::LINE,
                        scenarios::COMMAND
                    ),
                ],
            ),
            &Environment::default(),
            &Settings::default(),
            GRID,
            &Colors::default(),
            &Texts::new("en", &KERNEL),
            || {},
        );
        let id = pane.id();
        let mut workspace = Workspace::new();
        let window = workspace.open_window(pane);
        workspace.set_window_title(window, scenarios::WINDOW_TITLE);
        let tab = workspace.tab_of(id).expect("the window's tab");
        // The program's line, and its directory, as the pane reads them.
        let start = Instant::now();
        let (row, line) = loop {
            let pane = workspace.pane_mut(id).expect("the pane");
            pane.update();
            let found = (0..GRID.rows.into()).find_map(|row| {
                pane.line_text(row, 0)
                    .filter(|(text, _)| text.trim_end() == scenarios::LINE)
                    .map(|line| (row, line))
            });
            let directory = pane.working_directory();
            if let Some(found) = found
                && directory.as_deref() == Some(std::path::Path::new("/"))
                && pane.commands_meeting(i64::MIN, i64::MAX).len() == 2
            {
                break found;
            }
            assert!(
                start.elapsed() < Duration::from_secs(10),
                "the program wrote nothing, in {directory:?}"
            );
            std::thread::sleep(Duration::from_millis(10));
        };
        let pane = workspace.pane(id).expect("the pane");
        let commands = pane.commands_meeting(i64::MIN, i64::MAX);
        let command_lines = commands
            .iter()
            .map(|command| pane.command_line(command.id))
            .collect();
        let viewport = pane.viewport().expect("the pane's view");
        let cursor = pane.cursor_cell().expect("the pane's cursor");
        let screen = lokyr_kernel::plugins::cell_rows(pane.view_cells());
        // The scenarios' folder, of each kernel its own: a repository of
        // `main`, and a `.git` of no repository over them all, which stops
        // the search of the others' repositories there.
        static KERNELS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let files = std::env::temp_dir().join(format!(
            "lokyr-conformance-files-{}-{}",
            std::process::id(),
            KERNELS.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&files);
        std::fs::create_dir_all(files.join("repository/.git")).unwrap();
        std::fs::create_dir_all(files.join("plain")).unwrap();
        std::fs::write(files.join(".git"), "not a repository\n").unwrap();
        std::fs::write(files.join("repository/.git/HEAD"), "ref: refs/heads/main\n").unwrap();
        Self {
            registry: Registry::default(),
            workspace,
            spawner: Spawner,
            clipboard: Board(Some(scenarios::CLIPBOARD.to_owned())),
            images: Blank,
            clock: Instant::now(),
            plugin_infos: scenarios::plugins(),
            folders: lokyr_kernel::session_folders::Cache::default(),
            // Of no look of the machine's, a state `unknown` whatever the
            // look's time.
            tailnet: lokyr_kernel::tailnet::Cache::with_reader(Default::default),
            ssh_hosts: lokyr_kernel::ssh::config::Cache::with_reader(|_| Vec::new()),
            history: lokyr_kernel::history::History::default(),
            completions: lokyr_kernel::completions::Completions::default(),
            config: lokyr_kernel::config::Config::default(),
            world: World {
                window: host::WindowId(window.get()),
                tab: host::TabId(tab.get()),
                pane: host::PaneId(id.get()),
                row,
                line: host::LineText {
                    text: line.0,
                    cells: line.1,
                },
                commands,
                command_lines,
                viewport,
                cursor,
                screen,
                files,
            },
        }
    }

    fn context(&mut self) -> Context<'_> {
        Context {
            registry: &mut self.registry,
            workspace: &mut self.workspace,
            panes: &mut self.spawner,
            clipboard: &mut self.clipboard,
            images: &mut self.images,
            focused: Some(lokyr_kernel::workspace::WindowId::of(self.world.window.0)),
            font_size: 13.0,
            confirm_paste: lokyr_kernel::config::ConfirmPaste::Auto,
            keys: &keys,
            enabled: &|_| true,
            read_only_key_runs: &|_, combo| combo.mods.cmd,
            themes: &themes,
            theme_tokens: &lokyr_plugin_sdk::fake::theme_tokens_of,
            theme_value: &|_, _, _| Ok(()),
            fonts: &lokyr_plugin_sdk::fake::fonts,
            font_styles: &lokyr_plugin_sdk::fake::font_styles,
            layouts: &Vec::new,
            session_folders: &self.folders,
            tailnet: &self.tailnet,
            history: &self.history,
            completions: &self.completions,
            ssh_folder: None,
            ssh_hosts: &self.ssh_hosts,
            menu_bar: &scenarios::menu_bar,
            plugins: &self.plugin_infos,
            config: &self.config,
            default_bindings: &[],
            plugin_settings: &[],
            config_error: None,
            day: lokyr_plugin_sdk::fake::DAY,
            local_time: &|| lokyr_plugin_sdk::fake::LOCAL_TIME,
            notice: false,
            saving: &|_| false,
            language: "en",
            now: self.clock,
        }
    }
}

/// The keys of the world's bindings, as the platform writes them: `⌘1` of
/// the first tab's.
fn keys(command: &str, args: &Args) -> Option<String> {
    (command == "tabs.goto" && *args == goto_first()).then(|| "⌘1".to_owned())
}

/// The themes of the world, as the fake host's are at first: the built-in
/// ones, dark in force.
fn themes() -> lokyr_plugin_sdk::host::Themes {
    use lokyr_plugin_sdk::host::{ThemeFormat, ThemeInfo, ThemeOrigin, Themes};
    use lokyr_plugin_sdk::theme::ThemeVariant;
    Themes {
        appearance: ThemeVariant::Dark,
        current: "Lokyr Dark".to_owned(),
        themes: vec![
            ThemeInfo {
                name: "Lokyr Light".to_owned(),
                variant: ThemeVariant::Light,
                origin: ThemeOrigin::BuiltIn,
                format: ThemeFormat::Lokyr,
                lacks: None,
            },
            ThemeInfo {
                name: "Lokyr Dark".to_owned(),
                variant: ThemeVariant::Dark,
                origin: ThemeOrigin::BuiltIn,
                format: ThemeFormat::Lokyr,
                lacks: None,
            },
        ],
        loading: false,
    }
}

/// The arguments of the first tab's selection.
fn goto_first() -> Args {
    Args::from([(
        "index".to_owned(),
        lokyr_kernel::commands::Value::Integer(1),
    )])
}

/// The plugin's name, of its manifest, which the scenarios' messages name.
fn name(scenario: &Scenario) -> &'static str {
    if scenario.capabilities.is_some() {
        "acme/conformer"
    } else {
        "conformer"
    }
}

/// The trace of `scenario` on the kernel's host, whose world `kernel` is,
/// of a state directory of its own, `state`: the host's part of the app's,
/// the workspace's changes posted to the plugins and the renders that
/// their calls ask for made, after each step's call.
fn on_kernel(
    scenario: &Scenario,
    kernel: &mut Kernel,
    state: &std::path::Path,
    front: Front,
) -> Vec<Entry> {
    // Each scenario's plugin registers its command anew.
    kernel.registry = Registry::default();
    let _ = kernel.workspace.take_events();
    let world = kernel.world.clone();
    let (plugin, trace) = conformer(scenario, &world, front);
    let mut plugins = Plugins::new();
    match &scenario.capabilities {
        None => plugins.add(name(scenario), plugin).unwrap(),
        Some(capabilities) => {
            let manifest =
                lokyr_pkg_model::manifest::Manifest::parse(&manifest(capabilities)).unwrap();
            plugins.add_declared(manifest, plugin).unwrap();
        }
    }
    plugins.set_state_directory(Some(state.to_path_buf()));
    plugins.set_temporary_directory(Some(world.files.join("temporary")), |_| Ok(()));
    assert!(plugins.activate(&mut kernel.context()).is_empty());
    // The quick windows that the scenario opens, as the app opens them,
    // which close as it ends, as the fake host's go with it.
    let mut quick: Vec<lokyr_kernel::workspace::WindowId> = Vec::new();
    let mut deliver = |plugins: &mut Plugins, kernel: &mut Kernel| {
        let start = Instant::now();
        while plugins.waiting() {
            plugins.serve(&mut kernel.context());
            assert!(start.elapsed() < Duration::from_secs(10));
        }
        for (name, view) in plugins.take_renders() {
            plugins.render(&name, &view, &mut kernel.context()).unwrap();
        }
        // A close that asks closes, as the user confirms it.
        for request in plugins.take_requests() {
            match request {
                AppRequest::CloseAsked(Closing::Tab(tab), 0) => {
                    kernel.workspace.close_tab(tab);
                }
                AppRequest::CloseAsked(Closing::Tab(tab), keep) => {
                    let until = Instant::now() + Duration::from_secs(u64::from(keep));
                    kernel.workspace.close_tab_kept(tab, until);
                }
                AppRequest::CloseAsked(Closing::Pane(pane), _) => {
                    kernel.workspace.close_pane(pane);
                }
                // The settings tab shows at the page, which its plugin
                // hears, as the app shows it.
                AppRequest::ShowPage { plugin, page } => {
                    plugins.page_shown(&plugin, &page, true);
                }
                AppRequest::OpenQuickWindow {
                    window, directory, ..
                } => {
                    let pane = kernel
                        .spawner
                        .spawn(PaneId::new(), None, directory.as_deref());
                    kernel.workspace.open_quick_window(pane, window);
                    quick.push(window);
                }
                _ => {}
            }
        }
        for event in kernel.workspace.take_events() {
            if let lokyr_kernel::workspace::Event::Changed(change) = event {
                plugins.post(Event::Workspace(change));
            }
        }
        assert!(plugins.deliver(&mut kernel.context()).is_empty());
    };
    for step in &scenario.steps {
        if !step.asks.is_empty() {
            // Its requests' failures are their answers in the trace: the
            // call itself fails of none. A command run by hand, as the
            // fake runs one.
            let was = kernel.workspace.set_asked(Some(std::time::Instant::now()));
            let ran = plugins.run(ASK, Args::new(), &mut kernel.context());
            kernel.workspace.set_asked(was);
            assert!(ran.is_ok(), "`{}`, of {front:?}: {ran:?}", scenario.name);
        }
        for event in &step.posts {
            // An answer goes to its plugin alone.
            match event {
                Event::Answered { id, text } => plugins.answer(name(scenario), *id, text.clone()),
                Event::Chosen { id, button } => plugins.chosen(name(scenario), *id, *button),
                Event::Saved { id, path, error } => {
                    plugins.saved(name(scenario), *id, path.clone(), error.clone());
                }
                Event::Package { id, line } => {
                    plugins.package_line(name(scenario), *id, &plain(line));
                }
                Event::PackagesEnded { id, ok } => plugins.packages_ended(name(scenario), *id, *ok),
                // An automation's request, to the plugin of its capability.
                Event::Automation {
                    id,
                    client,
                    request,
                    front,
                } => {
                    let front = front.map(|window| lokyr_kernel::workspace::WindowId::of(window.0));
                    plugins.automation(*id, client.clone(), request.clone(), front);
                }
                Event::TabBarResized { width } => plugins.tab_bar_resized(name(scenario), *width),
                Event::ColorPicked { color } => plugins.color_picked(name(scenario), *color),
                Event::ColorPanelClosed => plugins.color_panel_closed(name(scenario)),
                // A double tap, as the platform tells it, to its watchers.
                Event::DoubleTapped { modifier } => plugins.double_tapped(*modifier),
                event => plugins.post(event.clone()),
            }
        }
        // The time that the step waits, whose timers fire.
        kernel.clock += Duration::from_millis(step.wait);
        plugins.timers_due(kernel.clock);
        deliver(&mut plugins, kernel);
    }
    for window in quick {
        kernel.workspace.close_window(window);
    }
    trace()
}

/// The trace of `scenario` on the SDK's fake host, of the same world as
/// the kernel's host's.
fn on_fake(scenario: &Scenario, world: &World, front: Front) -> Vec<Entry> {
    let (mut plugin, trace) = conformer(scenario, world, front);
    // The plugin fills no slot, as a manifest of none, and has the page of
    // its manifest, of one.
    let mut host = FakeHost::new(name(scenario))
        .with_slots(Vec::new())
        .with_pages(Vec::new());
    if let Some(capabilities) = &scenario.capabilities {
        host = host
            .with_capabilities(capabilities.clone())
            .with_pages(vec![scenarios::PAGE.to_owned()]);
    }
    host.set_clipboard(Some(scenarios::CLIPBOARD));
    host.set_temporary_folder(Some(world.files.join("temporary")));
    host.set_git_branch(
        &world.files.join("repository").to_string_lossy(),
        Some("main"),
    );
    host.set_plugins(scenarios::plugins());
    host.set_menu_bar(scenarios::menu_bar());
    host.set_settings(scenarios::settings());
    host.focus(Some(world.pane));
    let pane = host.pane(world.pane);
    pane.window = world.window;
    pane.tab = world.tab;
    pane.directory = Some("/".to_owned());
    pane.lines.insert(world.row, world.line.clone());
    pane.rows
        .insert(world.row, (scenarios::LINE.to_owned(), false));
    pane.commands.clone_from(&world.commands);
    pane.command_lines = world
        .commands
        .iter()
        .zip(&world.command_lines)
        .filter_map(|(command, line)| Some((command.id, line.clone()?)))
        .collect();
    pane.viewport = Some(world.viewport.clone());
    pane.cursor = world.cursor;
    // The rows that the view shows, their texts and their styles.
    for (row, cells) in (world.viewport.top..).zip(&world.screen) {
        let text = match pane.rows.get(&row) {
            Some((text, _)) => text.clone(),
            None => cells.text.clone(),
        };
        pane.rows.insert(row, (text, false));
        pane.styles.insert(row, cells.runs.clone());
    }
    host.set_keys("tabs.goto", goto_first(), Some("⌘1"));
    host.title_window(world.window, scenarios::WINDOW_TITLE);
    host.activate(plugin.as_mut()).unwrap();
    for step in &scenario.steps {
        if !step.asks.is_empty() {
            let ran = host.command(plugin.as_mut(), ASK, Args::new());
            assert!(ran.is_ok(), "`{}`, of {front:?}: {ran:?}", scenario.name);
        }
        for view in host.take_renders() {
            host.render(plugin.as_mut(), &view);
        }
        for event in &step.posts {
            match event {
                Event::DoubleTapped { modifier } => host.double_tap(*modifier),
                event => host.post(event.clone()),
            };
        }
        host.advance(Duration::from_millis(step.wait));
        host.deliver(plugin.as_mut()).unwrap();
    }
    trace()
}

/// `data` as plain JSON, as Sleip tells a line.
fn plain(data: &Data) -> serde_json::Value {
    use serde_json::Value as Json;
    match data {
        Data::Nil => Json::Null,
        Data::Boolean(boolean) => Json::Bool(*boolean),
        Data::Integer(number) => Json::from(*number),
        Data::Number(number) => Json::from(*number),
        Data::Text(text) => Json::String(text.clone()),
        Data::List(items) => Json::Array(items.iter().map(plain).collect()),
        Data::Map(map) => Json::Object(
            map.iter()
                .map(|(key, value)| (key.clone(), plain(value)))
                .collect(),
        ),
    }
}

/// The manifest of a plugin of `capabilities` alone, and of the settings
/// tab's page of the scenarios.
fn manifest(capabilities: &[Capability]) -> String {
    let mut text = "[plugin]\nname = \"acme/conformer\"\nkind = \"builtin\"\nlicense = \"MIT\"\n[capabilities]\n".to_owned();
    for capability in capabilities {
        text.push_str(&format!("{capability} = true\n"));
    }
    text.push_str(&format!(
        "[contributes]\npages = [{{ id = \"{}\", icon = \"gear\" }}]\n",
        scenarios::PAGE
    ));
    text
}

/// Runs every scenario of a test plugin of `front` on the kernel's host and
/// on the fake, each trace the scenario's.
fn conforms(front: Front) {
    let mut kernel = Kernel::new();
    let world = kernel.world.clone();
    let scenarios = scenarios::all(&world);
    assert!(scenarios.len() >= 9);
    let states = std::env::temp_dir().join(format!(
        "lokyr-conformance-{front:?}-{}",
        std::process::id()
    ));
    for (at, scenario) in scenarios.iter().enumerate() {
        let wanted = expected(scenario);
        let state = states.join(at.to_string());
        let what = |host: &str| format!("the {host}, `{}`, of {front:?}", scenario.name);
        same(
            &on_kernel(scenario, &mut kernel, &state, front),
            &wanted,
            &what("kernel's host"),
        );
        same(
            &on_fake(scenario, &world, front),
            &wanted,
            &what("fake host"),
        );
    }
    let _ = std::fs::remove_dir_all(&states);
    let _ = std::fs::remove_dir_all(&world.files);
}

/// Checks that the trace `got` is `wanted`, as `what` tells: of its first
/// entry that differs, each cut to a few thousand characters, as a value
/// of a mebibyte would fill the screen.
fn same(got: &[Entry], wanted: &[Entry], what: &str) {
    let cut = |entry: Option<&Entry>| {
        let text = format!("{entry:?}");
        text.chars().take(3000).collect::<String>()
    };
    if let Some(at) = (0..got.len().max(wanted.len())).find(|&at| got.get(at) != wanted.get(at)) {
        panic!(
            "{what}: the entry {at} differs\n   got: {}\nwanted: {}",
            cut(got.get(at)),
            cut(wanted.get(at))
        );
    }
}

#[test]
fn every_scenario_s_trace_is_the_same_on_the_kernel_s_host_and_on_the_fake() {
    conforms(Front::Rust);
}

#[test]
fn every_scenario_s_trace_is_the_same_of_a_luau_plugin_on_both_hosts() {
    // The scenarios as JSON, which a plugin of Luau makes through `cx`: the
    // requests as they reached each host from Luau, and the answers and the
    // events as Luau took them, back as the SDK's types.
    conforms(Front::Luau);
}

#[test]
fn the_scenarios_cross_as_json_and_come_back_the_same() {
    let world = Kernel::new().world;
    for scenario in scenarios::all(&world) {
        let text = scenarios::json(&scenario);
        assert_eq!(scenarios::from_json(&text), scenario, "{text}");
    }
}

/// The place of `request`'s kind among the plugin API's requests, of a
/// match that a new kind does not compile without.
fn kind(request: &Request) -> usize {
    match request {
        Request::RegisterCommand(_) => 0,
        Request::Bind(_) => 1,
        Request::Subscribe(_) => 2,
        Request::Emit { .. } => 3,
        Request::RunCommand { .. } => 4,
        Request::ClipboardText => 5,
        Request::SetClipboardText(_) => 6,
        Request::FocusedWindow => 7,
        Request::FocusedPane => 8,
        Request::SelectionText(_) => 9,
        Request::LineText { .. } => 10,
        Request::LinkAt { .. } => 11,
        Request::WorkingDirectory(_) => 12,
        Request::ReadLines { .. } => 13,
        Request::Styles { .. } => 14,
        Request::Decorate { .. } => 15,
        Request::Undecorate { .. } => 16,
        Request::Open(_) => 17,
        Request::Opens(_) => 18,
        Request::SelectAll(_) => 19,
        Request::ClearScrollback(_) => 20,
        Request::Clear(_) => 21,
        Request::Paste { .. } => 22,
        Request::SendText { .. } => 23,
        Request::Scroll { .. } => 24,
        Request::FontSize => 25,
        Request::SetFontSize(_) => 26,
        Request::OpenWindow { .. } => 27,
        Request::CloseWindow(_) => 28,
        Request::Quit => 29,
        Request::Windows => 30,
        Request::Tabs(_) => 31,
        Request::Layout(_) => 32,
        Request::NewTab { .. } => 33,
        Request::Split { .. } => 34,
        Request::CloseTab { .. } => 35,
        Request::ClosePane { .. } => 36,
        Request::ActivateTab(_) => 37,
        Request::FocusPane(_) => 38,
        Request::MoveTab { .. } => 39,
        Request::TabToNewWindow { .. } => 40,
        Request::PaneToNewTab { .. } => 41,
        Request::PaneToNewWindow(_) => 42,
        Request::ResizePane { .. } => 43,
        Request::SetRatio { .. } => 44,
        Request::Equalize(_) => 45,
        Request::Zoom { .. } => 46,
        Request::RequestRender(_) => 47,
        Request::SetText { .. } => 48,
        Request::Select { .. } => 49,
        Request::OpenPanel { .. } => 50,
        Request::ClosePanel(_) => 51,
        Request::Config => 52,
        Request::State => 53,
        Request::SetState(_) => 54,
        Request::SetTabTitle { .. } => 55,
        Request::SetTabColor { .. } => 56,
        Request::AskText { .. } => 57,
        Request::SetTabBarPlace(_) => 58,
        Request::TabBarPlace => 59,
        Request::KeysOf { .. } => 60,
        Request::Message { .. } => 61,
        Request::Reveal { .. } => 62,
        Request::PaneGrid(_) => 63,
        Request::SwapPanes { .. } => 64,
        Request::SetWindowTabBarPlace { .. } => 65,
        Request::TabIntoPane { .. } => 66,
        Request::SetInactiveDim(_) => 67,
        Request::SetFocusFollowsMouse(_) => 68,
        Request::PaneTitle(_) => 69,
        Request::Search { .. } => 70,
        Request::EndSearch(_) => 71,
        Request::SearchMatches { .. } => 72,
        Request::SelectCells { .. } => 73,
        Request::FocusNode { .. } => 74,
        Request::ShowMatches { .. } => 75,
        Request::CurrentMatch(_) => 76,
        Request::Commands => 77,
        Request::Themes => 78,
        Request::PreviewTheme(_) => 79,
        Request::SetTheme { .. } => 80,
        Request::AddMenuItem(_) => 81,
        Request::OpenQuickWindow { .. } => 82,
        Request::ShowQuickWindow { .. } => 83,
        Request::MarkGutter { .. } => 84,
        Request::UnmarkGutter { .. } => 85,
        Request::ShellCommands { .. } => 86,
        Request::Viewport(_) => 87,
        Request::ShowCursor { .. } => 88,
        Request::CursorCell(_) => 89,
        Request::Deselect(_) => 90,
        Request::CommandLine { .. } => 91,
        Request::StartTimer { .. } => 92,
        Request::CancelTimer(_) => 93,
        Request::RenderImage(_) => 94,
        Request::SelectionCells(_) => 95,
        Request::ScreenCells(_) => 96,
        Request::SetClipboardImage(_) => 97,
        Request::SaveFile { .. } => 98,
        Request::DropImage(_) => 99,
        Request::KeepAwake(_) => 100,
        Request::Packages(_) => 101,
        Request::CancelPackages(_) => 102,
        Request::Fonts => 103,
        Request::PreviewFont(_) => 104,
        Request::SetFont(_) => 105,
        Request::Day => 106,
        Request::NoticeShows => 107,
        Request::KeepsState => 108,
        Request::Agents => 109,
        Request::OpenAt { .. } => 110,
        Request::Plugins => 111,
        Request::SetPluginEnabled { .. } => 112,
        Request::ShowPage(_) => 113,
        Request::Settings => 114,
        Request::SetSetting { .. } => 115,
        Request::FontStyles(_) => 116,
        Request::Notify { .. } => 117,
        Request::PreviewFontStyle { .. } => 118,
        Request::ThemeTokens(_) => 119,
        Request::CopyTheme(_) => 120,
        Request::ConvertTheme(_) => 121,
        Request::SetThemeValue { .. } => 122,
        Request::NewTheme(_) => 123,
        Request::PreviewThemeValue { .. } => 124,
        Request::ShowColorPanel { .. } => 125,
        Request::CloseColorPanel => 126,
        Request::AskChoice { .. } => 127,
        Request::RecentTabs(_) => 128,
        Request::SetTabPinned { .. } => 129,
        Request::ReopenTab(_) => 130,
        Request::NewGroup { .. } => 131,
        Request::AddToGroup { .. } => 132,
        Request::RemoveFromGroup(_) => 133,
        Request::RenameGroup { .. } => 134,
        Request::SetGroupColor { .. } => 135,
        Request::FoldGroup { .. } => 136,
        Request::Ungroup(_) => 137,
        Request::Groups(_) => 138,
        Request::WatchDoubleTap(_) => 139,
        Request::ShellCommand { .. } => 140,
        Request::CommandAt { .. } => 141,
        Request::Now => 142,
        Request::EditedLine(_) => 143,
        Request::RunLine { .. } => 144,
        Request::SetBlockLooks(_) => 145,
        Request::SelectBlock { .. } => 146,
        Request::SelectedBlock(_) => 147,
        Request::RowCells { .. } => 148,
        Request::TempFile { .. } => 149,
        Request::GitBranch { .. } => 150,
        Request::SetStatusBarSide(_) => 151,
        Request::Sessions => 152,
        Request::NewSession { .. } => 153,
        Request::SwitchSession(_) => 154,
        Request::SessionFolders => 155,
        Request::Broadcast(_) => 156,
        Request::SetBroadcast { .. } => 157,
        Request::SetPaneBroadcast { .. } => 158,
        Request::PasteBroadcast { .. } => 159,
        Request::FloatingPanes(_) => 160,
        Request::OpenPopup { .. } => 161,
        Request::SendTextBroadcast { .. } => 162,
        Request::MenuBarItems => 163,
        Request::AnswerAutomation { .. } => 164,
        Request::SendKey { .. } => 165,
        Request::PressKey { .. } => 166,
        Request::SendMouse { .. } => 167,
        Request::FilterMatches { .. } => 168,
        Request::PaneLabel(_) => 169,
        Request::SetPaneLook(_) => 170,
        Request::SetProgramIcons(_) => 171,
        Request::TailnetHosts => 172,
        Request::SshHosts => 173,
        Request::OpensRemote(_) => 174,
        Request::OpenRemoteAt { .. } => 175,
        Request::ChooseFolder { .. } => 176,
        Request::ChooseFile { .. } => 177,
        Request::RevealFile(_) => 178,
        Request::QuickLook(_) => 179,
        Request::RenameTheme(_) => 180,
        Request::TypedLine(_) => 181,
        Request::PastCommands { .. } => 182,
        Request::SuggestLine { .. } => 183,
        Request::ReplaceShellSuggestions(_) => 184,
        Request::Completions { .. } => 185,
        Request::CompleteLine { .. } => 186,
        Request::Unbind(_) => 187,
    }
}

/// How many kinds of requests the plugin API has.
const KINDS: usize = 188;

#[test]
fn the_scenarios_hold_every_request_of_the_plugin_api() {
    let world = World {
        window: host::WindowId(1),
        tab: host::TabId(1),
        pane: host::PaneId(1),
        row: 0,
        line: host::LineText {
            text: String::new(),
            cells: Vec::new(),
        },
        commands: vec![host::ShellCommand::default(); 2],
        command_lines: vec![None; 2],
        viewport: host::Viewport::default(),
        cursor: (0, 0),
        screen: Vec::new(),
        files: std::path::PathBuf::new(),
    };
    let mut held = [false; KINDS];
    for scenario in scenarios::all(&world) {
        for (request, _) in scenario.steps.iter().flat_map(|step| &step.asks) {
            held[kind(request)] = true;
        }
    }
    let missing: Vec<usize> = (0..KINDS).filter(|&at| !held[at]).collect();
    assert!(missing.is_empty(), "the kinds of no scenario: {missing:?}");
}

#[test]
fn every_request_of_the_scenarios_reaches_the_host_through_its_luau_function() {
    // Each request as a Luau plugin makes it, `cx`'s function of its
    // kind, with the answer that it takes in its scenario, back as the
    // same response: of every kind of the plugin API's, as the scenarios
    // hold them all.
    let world = Kernel::new().world;
    let mut wrong = Vec::new();
    for scenario in scenarios::all(&world) {
        for (request, response) in scenario.steps.iter().flat_map(|step| &step.asks) {
            if let Err(error) = lokyr_plugin_host_luau::through_luau(request, response) {
                wrong.push(format!("{}: {error}", scenario.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_event_of_the_scenarios_reaches_a_luau_plugin_as_its_table_and_back() {
    // Each batch that a plugin hears, and each event that the host posts,
    // as a Luau plugin's `on_event` takes them, back as the same events.
    let world = Kernel::new().world;
    let mut wrong = Vec::new();
    let mut events = 0;
    for scenario in scenarios::all(&world) {
        for step in &scenario.steps {
            for batch in [&step.posts, &step.heard] {
                events += batch.len();
                if let Err(error) = lokyr_plugin_host_luau::events_through_luau(batch) {
                    wrong.push(format!("{}: {error}", scenario.name));
                }
            }
        }
    }
    assert!(events > 0);
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn every_request_of_the_scenarios_is_answered_by_the_response_that_it_tells() {
    // `Request::answer`, which the Luau API's types read, as each host
    // answers: every answer of the scenarios that is no failure.
    let world = Kernel::new().world;
    let mut wrong = Vec::new();
    for scenario in scenarios::all(&world) {
        for (request, response) in scenario.steps.iter().flat_map(|step| &step.asks) {
            let variant = match serde_json::to_value(response).unwrap() {
                serde_json::Value::String(name) => name,
                serde_json::Value::Object(map) => map.keys().next().unwrap().clone(),
                other => panic!("{other:?}"),
            };
            if variant != "failed" && variant != request.answer() {
                wrong.push(format!("{}: {request:?} answered {variant}", scenario.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}
