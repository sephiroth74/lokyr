//! The plugins' side: the trait that a plugin implements, and the context
//! through which its callbacks reach the host, whose methods send the
//! host [requests](crate::message::Request) and read its responses.
//!
//! ```
//! use lokyr_plugin_sdk::command::{Args, Category, Code, Command, Error};
//! use lokyr_plugin_sdk::host::Binding;
//! use lokyr_plugin_sdk::plugin::{Cx, Plugin};
//!
//! #[derive(Default)]
//! struct Copying;
//!
//! impl Plugin for Copying {
//!     fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
//!         cx.register_command(Command {
//!             name: "selection.copy".to_owned(),
//!             title: "Copy".to_owned(),
//!             category: Category::Clipboard,
//!             capabilities: Vec::new(),
//!             params: Vec::new(),
//!             when: Some("selection".to_owned()),
//!         })?;
//!         cx.bind(Binding {
//!             keys: "cmd+c".to_owned(),
//!             command: "selection.copy".to_owned(),
//!             args: Args::new(),
//!             when: Some("selection".to_owned()),
//!         })
//!     }
//!
//!     fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, _args: Args) -> Result<(), Error> {
//!         match name {
//!             "selection.copy" => {
//!                 let Some(pane) = cx.focused_pane() else {
//!                     return Ok(());
//!                 };
//!                 if let Some(text) = cx.selection_text(pane)? {
//!                     cx.set_clipboard_text(&text)?;
//!                 }
//!                 Ok(())
//!             }
//!             _ => Err(Error::new(Code::NotFound, format!("no command `{name}`"))),
//!         }
//!     }
//! }
//! ```

use std::borrow::Cow;

use crate::command::{Args, Code, Command, Error};
use crate::host::{
    AskShell, BarPlace, Binding, Color, CommandInfo, Current, DecorationLook, Direction, Edge,
    Found, GroupId, GroupInfo, Host, Layout, LineText, PaneId, ScreenPoint, Scroll, SearchMatch,
    SearchQuery, SelectionKind, SessionId, SessionInfo, ShellCommand, Side, StyleRun, TabId,
    TabInfo, TypedLine, Viewport, WindowId, WindowInfo,
};
use crate::message::{Call, Data, Event, Request, Response};
use crate::ui::{PanelId, PanelOptions, UiEvent, ViewId};
use crate::view::{Key, Node};

/// A plugin: its activation, which registers its commands and binds its
/// keys, and the calls of its commands, which the host checked against
/// their parameters, with their defaults.
///
/// The host calls it on the main thread, or on a thread of its own, which
/// its manifest asks for with `thread = "worker"` and which makes all its
/// calls, and never while it runs: what its calls ask of the app comes
/// once they return. On its own thread, each request waits for the main
/// thread's answer, and the host renders its views as their trees come,
/// the last ones staying meanwhile. A call that panics disables the
/// plugin, and takes its commands and its bindings away.
pub trait Plugin {
    /// Starts the plugin.
    fn activate(&mut self, cx: &mut Cx<'_>) -> Result<(), Error> {
        let _ = cx;
        Ok(())
    }

    /// Runs `name`, one of the commands that it registered, with `args`.
    fn on_command(&mut self, cx: &mut Cx<'_>, name: &str, args: Args) -> Result<(), Error> {
        let _ = (cx, args);
        Err(Error::new(
            Code::NotFound,
            format!("the plugin has no command `{name}`"),
        ))
    }

    /// Takes `events`, those that it subscribed to, in their order, as a
    /// batch: a turn's of the main thread, which come after the calls that
    /// made them. What it emits comes in the next batch.
    fn on_event(&mut self, cx: &mut Cx<'_>, events: &[Event]) -> Result<(), Error> {
        let _ = (cx, events);
        Ok(())
    }

    /// Its catalogs of [Project Fluent](https://projectfluent.org), each by
    /// its language, as `("it", source)`, English's the source of the
    /// others: the host titles its commands in the language shown with
    /// their messages, `command-` and the command's name, with `-` for its
    /// `.`, as `command-pane-copy`; a title that they lack is the one that
    /// the command registered. A built-in plugin gives its own as it
    /// builds them, [`built_in`]; an installed one, its package's. By
    /// default, none.
    fn catalogs(&self) -> Catalogs {
        Catalogs::new()
    }

    /// Whether `name`, one of the commands that it registered, would do
    /// something now with `args`, which the host checked, as a menu asks
    /// before it shows the command's item enabled or dimmed: by default, it
    /// would. What the call asks of the app is dropped, as it only looks.
    fn applies(&mut self, cx: &mut Cx<'_>, name: &str, args: &Args) -> bool {
        let _ = (cx, name, args);
        true
    }

    /// The tree of `view`, a slot of a window's or a pane's that its
    /// manifest declares, or one of its panels: the host asks for it as a
    /// window or a pane shows the slot, as the plugin asks, as a panel
    /// opens and as the theme changes, and keeps it until the next. `None`
    /// shows nothing, and takes no room. By default, nothing.
    fn render(&mut self, cx: &mut Cx<'_>, view: &ViewId) -> Option<Node> {
        let _ = (cx, view);
        None
    }

    /// Takes `event`, of a node of a key of one of its views.
    fn on_ui_event(&mut self, cx: &mut Cx<'_>, event: &UiEvent) -> Result<(), Error> {
        let _ = (cx, event);
        Ok(())
    }

    /// The error of its last call of no error of its own, a render or a
    /// look of [`applies`](Plugin::applies), if that call failed: what a
    /// plugin whose code can fail where the call tells no error, as a Luau
    /// plugin's, tells, which the host takes after such a call as the error
    /// of a call that tells one, its writes dropped, its last tree staying,
    /// and a fault faulting it. By default, none.
    fn take_failure(&mut self) -> Option<Error> {
        None
    }

    /// The text of the JSON Schema of its section of the config file,
    /// `[plugins.<namespace>]`, the file that its manifest names as
    /// `config-schema`, which a built-in plugin includes as it builds, and
    /// an installed one's package holds: an object of its keys, each with
    /// its `default`, of the keywords that the host checks. By default,
    /// none: the plugin has no keys.
    fn config_schema(&self) -> Option<Cow<'static, str>> {
        None
    }
}

/// A plugin's catalogs of Project Fluent, each its language and its source.
pub type Catalogs = Vec<(Cow<'static, str>, Cow<'static, str>)>;

/// The catalogs of `pairs`, texts that a built-in plugin includes as it
/// builds, which they borrow.
pub fn built_in(pairs: &'static [(&'static str, &'static str)]) -> Catalogs {
    pairs
        .iter()
        .map(|&(language, source)| (Cow::Borrowed(language), Cow::Borrowed(source)))
        .collect()
}

/// A built-in plugin as the app takes it: the text of its manifest, its
/// `plugin.toml`, and what makes it, a new one each time, as the config
/// turns it on again. [`export_plugin!`](crate::export_plugin) gives a
/// plugin's crate its registration.
#[derive(Clone, Copy)]
pub struct Registration {
    /// The text of its manifest.
    pub manifest: &'static str,
    /// Makes the plugin, anew.
    pub make: fn() -> Box<dyn Plugin + Send>,
}

impl std::fmt::Debug for Registration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registration")
            .field("manifest", &self.manifest)
            .finish_non_exhaustive()
    }
}

/// Gives a built-in plugin's crate its manifest, `MANIFEST`, the text of the
/// `plugin.toml` beside its `Cargo.toml`, and its registration,
/// `registration()`, which the app's distribution takes: of the plugin's
/// type, made by its `Default`, or by the expression after it.
///
/// ```ignore
/// #[derive(Default)]
/// struct Search;
///
/// impl Plugin for Search {}
///
/// lokyr_plugin_sdk::export_plugin!(Search);
/// ```
#[macro_export]
macro_rules! export_plugin {
    ($plugin:ty) => {
        $crate::export_plugin!($plugin, <$plugin as ::core::default::Default>::default());
    };
    ($plugin:ty, $make:expr) => {
        /// The plugin's manifest, its `plugin.toml`, which the app reads as
        /// it adds the plugin.
        pub const MANIFEST: &str =
            include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/plugin.toml"));

        /// The plugin's registration, which the app's distribution takes.
        pub fn registration() -> $crate::plugin::Registration {
            fn make() -> ::std::boxed::Box<dyn $crate::plugin::Plugin + ::core::marker::Send> {
                let plugin: $plugin = $make;
                ::std::boxed::Box::new(plugin)
            }
            $crate::plugin::Registration {
                manifest: MANIFEST,
                make,
            }
        }
    };
}

/// What a plugin's callbacks reach the host through: each method sends a
/// request, as the plugin, and reads the host's response. A read answers
/// with the host's state as it handles the request; a write is queued, and
/// applied as the plugin's call returns, so that a read in the same call
/// reads the state before it.
pub struct Cx<'a> {
    host: &'a mut dyn Host,
    caller: String,
}

impl<'a> Cx<'a> {
    /// The context of a callback of the plugin `caller`, on `host`.
    pub fn new(host: &'a mut dyn Host, caller: &str) -> Self {
        Self {
            host,
            caller: caller.to_owned(),
        }
    }

    /// Sends `request`, and returns the host's response.
    pub fn request(&mut self, request: Request) -> Response {
        self.host.handle(Call {
            caller: self.caller.clone(),
            request,
        })
    }

    /// Sends `request`, which the host does, or queues.
    fn done(&mut self, request: Request) -> Result<(), Error> {
        match self.request(request) {
            Response::Done => Ok(()),
            other => Err(failed(other)),
        }
    }

    /// Sends `request`, which a text answers.
    fn text(&mut self, request: Request) -> Result<Option<String>, Error> {
        match self.request(request) {
            Response::Text(text) => Ok(text),
            other => Err(failed(other)),
        }
    }

    /// Registers `command`, whose calls come to the plugin's
    /// [`on_command`](Plugin::on_command).
    pub fn register_command(&mut self, command: Command) -> Result<(), Error> {
        self.done(Request::RegisterCommand(command))
    }

    /// Runs the command `name` with `args`, once this call of the plugin
    /// returns: the call is checked now, and the command's own failure goes
    /// to the log.
    pub fn run_command(&mut self, name: &str, args: Args) -> Result<(), Error> {
        self.done(Request::RunCommand {
            name: name.to_owned(),
            args,
        })
    }

    /// Binds keys to a command, which needs not be registered yet: its keys
    /// tell the log of it, as they are pressed, until it is.
    pub fn bind(&mut self, binding: Binding) -> Result<(), Error> {
        self.done(Request::Bind(binding))
    }

    /// Takes away the bindings that the plugin made of `keys`, in every
    /// context, as where its config binds them no more.
    pub fn unbind(&mut self, keys: &str) -> Result<(), Error> {
        self.done(Request::Unbind(keys.to_owned()))
    }

    /// Subscribes to the events of `names`: the workspace's, as
    /// `tab-created`, or plugins' own, as `search.progress`, which
    /// [`on_event`](Plugin::on_event) takes from the next batch on.
    pub fn subscribe(&mut self, names: &[&str]) -> Result<(), Error> {
        self.done(Request::Subscribe(
            names.iter().map(|&name| name.to_owned()).collect(),
        ))
    }

    /// Emits the event `name`, of the plugin's namespace, as
    /// `search.progress`, of the schema `schema`, with `value`, to the
    /// plugins that subscribed to it, once this call returns.
    pub fn emit(&mut self, name: &str, schema: &str, value: Data) -> Result<(), Error> {
        self.done(Request::Emit {
            name: name.to_owned(),
            schema: schema.to_owned(),
            value,
        })
    }

    /// The clipboard's text, if it holds any.
    pub fn clipboard_text(&mut self) -> Result<Option<String>, Error> {
        self.text(Request::ClipboardText)
    }

    /// Puts `text` on the clipboard, as this call returns.
    pub fn set_clipboard_text(&mut self, text: &str) -> Result<(), Error> {
        self.done(Request::SetClipboardText(text.to_owned()))
    }

    /// Hears the double tap of `modifier` from any app, in place of the
    /// one before, or of none, at once: [`Event::DoubleTapped`] comes to
    /// the plugin alone, until it stops. Of the capability
    /// `global-hotkey`.
    ///
    /// [`Event::DoubleTapped`]: crate::message::Event::DoubleTapped
    pub fn watch_double_tap(
        &mut self,
        modifier: Option<crate::host::Modifier>,
    ) -> Result<(), Error> {
        self.done(Request::WatchDoubleTap(modifier))
    }

    /// Keeps the system, or the system and the display, from idle sleep,
    /// or lets it sleep, as this call returns.
    pub fn keep_awake(&mut self, awake: crate::host::Awake) -> Result<(), Error> {
        self.done(Request::KeepAwake(awake))
    }

    /// Shows `text` in the host's notice card as this call returns, of the
    /// icon and the color of `level` and of `title` beside the plugin's
    /// namespace, or of the namespace alone: it goes by itself after a
    /// while, takes the place of the plugin's last notice and shows under
    /// the host's own; one a second at most.
    pub fn notify(
        &mut self,
        text: &str,
        level: crate::host::NoticeLevel,
        title: Option<&str>,
    ) -> Result<(), Error> {
        self.done(Request::Notify {
            text: text.to_owned(),
            level,
            title: title.map(str::to_owned),
        })
    }

    /// Puts the image of `png`, a PNG, on the clipboard, in place of what
    /// it held, as this call returns.
    pub fn set_clipboard_image(&mut self, png: Vec<u8>) -> Result<(), Error> {
        self.done(Request::SetClipboardImage(crate::host::Bytes(png)))
    }

    /// Asks the user where to save `bytes` as a file, in the save panel, a
    /// sheet on `window` or on the focused one, of `name` suggested, which
    /// shows once this call returns: returns the question's id, whose end
    /// comes as [`Event::Saved`](crate::message::Event::Saved), the host
    /// having written the file where the user chose. Of a call that the
    /// user's act began alone, a command run by hand, a click in one of its
    /// views or an answer to its question, within
    /// [`SAVE_WITHIN`](crate::host::SAVE_WITHIN) of the act, once of each.
    pub fn save_file(
        &mut self,
        window: Option<WindowId>,
        name: &str,
        bytes: Vec<u8>,
    ) -> Result<u64, Error> {
        match self.request(Request::SaveFile {
            window,
            name: name.to_owned(),
            bytes: crate::host::Bytes(bytes),
        }) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Asks the user to choose a folder, in the open panel, a sheet on
    /// `window` or on the focused one, of the folder `start` shown first,
    /// which shows once this call returns: returns the question's id, whose
    /// end comes as
    /// [`Event::FolderChosen`](crate::message::Event::FolderChosen). Of a
    /// call that the user's act began alone, as [`Cx::save_file`] has it.
    pub fn choose_folder(
        &mut self,
        window: Option<WindowId>,
        start: Option<&str>,
    ) -> Result<u64, Error> {
        match self.request(Request::ChooseFolder {
            window,
            start: start.map(str::to_owned),
        }) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Asks the user to choose a file, in the open panel, a sheet on
    /// `window` or on the focused one, of the folder `start` shown first
    /// and of the extensions `extensions`, or of any where it names none,
    /// which shows once this call returns: returns the question's id, whose
    /// end comes as
    /// [`Event::FileChosen`](crate::message::Event::FileChosen). Of a call
    /// that the user's act began alone, as [`Cx::save_file`] has it.
    pub fn choose_file(
        &mut self,
        window: Option<WindowId>,
        start: Option<&str>,
        extensions: &[&str],
    ) -> Result<u64, Error> {
        match self.request(Request::ChooseFile {
            window,
            start: start.map(str::to_owned),
            extensions: extensions
                .iter()
                .map(|&extension| extension.to_owned())
                .collect(),
        }) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Runs `call` of the packages' service, Sleip's command, which starts
    /// once this call returns: returns the job's id, whose lines come as
    /// [`Event::Package`](crate::message::Event::Package) and whose end as
    /// [`Event::PackagesEnded`](crate::message::Event::PackagesEnded). Of
    /// the capability `packages`, Lokyr's own plugins' alone.
    pub fn packages(&mut self, call: crate::host::Packages) -> Result<u64, Error> {
        match self.request(Request::Packages(call)) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Ends the job `id` of the packages' service, if it runs, whose end
    /// comes of no success.
    pub fn cancel_packages(&mut self, id: u64) -> Result<(), Error> {
        self.done(Request::CancelPackages(id))
    }

    /// Answers the automation's request `id`, which came as an
    /// [`Event::Automation`](crate::message::Event::Automation), as
    /// [`Request::AnswerAutomation`] says. Of the capability `automation`,
    /// Lokyr's own plugins' alone.
    pub fn answer_automation(
        &mut self,
        id: u64,
        answer: crate::automation::AutomationAnswer,
    ) -> Result<(), Error> {
        self.done(Request::AnswerAutomation { id, answer })
    }

    /// The settings: the app's sections of its config's schema, in its
    /// order, then each plugin's of a config schema, each key of its kind
    /// and its value in force. Of the capability `config`, Lokyr's own
    /// plugins' alone.
    pub fn settings(&mut self) -> Result<crate::host::Settings, Error> {
        match self.request(Request::Settings) {
            Response::Settings(settings) => Ok(settings),
            other => Err(failed(other)),
        }
    }

    /// Writes the key `key` of the section `section` of the settings, of
    /// the plugin `plugin`, as `owner/name`, or an app's of none, into the
    /// config file, as `value`, or takes it away of none, back to its
    /// default, once this call returns: a value that the key does not take
    /// is refused at once. Of the capability `config`, Lokyr's own plugins'
    /// alone.
    pub fn set_setting(
        &mut self,
        section: &str,
        plugin: Option<&str>,
        key: &str,
        value: Option<Data>,
    ) -> Result<(), Error> {
        self.done(Request::SetSetting {
            section: section.to_owned(),
            plugin: plugin.map(str::to_owned),
            key: key.to_owned(),
            value,
        })
    }

    /// The plugins, built in and installed, in the order of their
    /// activation, each of its state and its capabilities' decisions. Of
    /// the capability `packages`, Lokyr's own plugins' alone.
    pub fn plugins(&mut self) -> Result<Vec<crate::host::PluginInfo>, Error> {
        match self.request(Request::Plugins) {
            Response::Plugins(plugins) => Ok(plugins),
            other => Err(failed(other)),
        }
    }

    /// Turns the plugin `plugin`, as `owner/name`, on or off, as its
    /// section of the config, which the host writes once this call
    /// returns: it stops at once, or starts anew. Of the capability
    /// `packages`, Lokyr's own plugins' alone.
    pub fn set_plugin_enabled(&mut self, plugin: &str, enabled: bool) -> Result<(), Error> {
        self.done(Request::SetPluginEnabled {
            plugin: plugin.to_owned(),
            enabled,
        })
    }

    /// Shows the settings' window at the plugin's own page of the id
    /// `page`, of its manifest's, opening the window or bringing it
    /// forward: its view, [`ViewId::Page`](crate::ui::ViewId::Page), renders, and the
    /// plugin hears it shown. Of Lokyr's own plugins alone, as their
    /// manifests have pages.
    pub fn show_page(&mut self, page: &str) -> Result<(), Error> {
        self.done(Request::ShowPage(page.to_owned()))
    }

    /// The window that has the focus.
    pub fn focused_window(&mut self) -> Option<WindowId> {
        match self.request(Request::FocusedWindow) {
            Response::Window(window) => window,
            _ => None,
        }
    }

    /// The pane that has the focus: the active one of the focused window.
    pub fn focused_pane(&mut self) -> Option<PaneId> {
        match self.request(Request::FocusedPane) {
            Response::Pane(pane) => pane,
            _ => None,
        }
    }

    /// The text of `pane`'s selection, if it has one.
    pub fn selection_text(&mut self, pane: PaneId) -> Result<Option<String>, Error> {
        self.text(Request::SelectionText(pane))
    }

    /// The text of the logical line that `pane`'s row numbered `row` is in,
    /// of the screen or of its scrollback, as far as `reach` rows before it
    /// and after it, [`MOST_REACH`](crate::host::MOST_REACH) at most, with
    /// each character's cell; `None` for a row that the pane does not hold.
    ///
    /// A row's number stays its own as output scrolls it into the
    /// scrollback and the view scrolls, until the scrollback's limit takes
    /// it away; a resize, which lays the rows out again, numbers them
    /// anew. A command of a cell, as a click's, takes the number of the
    /// row that the click was on, as the drawn frame showed it.
    pub fn line_text(
        &mut self,
        pane: PaneId,
        row: i64,
        reach: usize,
    ) -> Result<Option<LineText>, Error> {
        match self.request(Request::LineText { pane, row, reach }) {
            Response::Line(line) => Ok(line),
            other => Err(failed(other)),
        }
    }

    /// The target of the OSC 8 link that the cell of `pane` at `column` of
    /// the row numbered `row` is part of, if it is one's, as
    /// [`Cx::line_text`] numbers the rows.
    pub fn link_at(
        &mut self,
        pane: PaneId,
        column: u16,
        row: i64,
    ) -> Result<Option<String>, Error> {
        self.text(Request::LinkAt { pane, column, row })
    }

    /// Reads the texts of `pane`'s rows from the row numbered `first`,
    /// `count` at most, [`MOST_LINES`](crate::host::MOST_LINES) at most, on
    /// a thread of the host's: returns the read's id, and the rows come to
    /// [`on_event`](Plugin::on_event) as an [`Event::Lines`] of that id,
    /// which no subscription needs.
    pub fn read_lines(&mut self, pane: PaneId, first: i64, count: usize) -> Result<u64, Error> {
        match self.request(Request::ReadLines { pane, first, count }) {
            Response::Reading(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Searches `pane`'s terminal, its scrollback too, for `query`, on a
    /// thread of the host's, from the rows that its view shows outward:
    /// returns the search's id, and the matches come to
    /// [`on_event`](Plugin::on_event) as [`Event::Searched`] events of that
    /// id, a part's each, which no subscription needs. The plugin's search
    /// of the pane before ends; the matches stay until its next one,
    /// [`Cx::end_search`], or the pane's close.
    pub fn search(&mut self, pane: PaneId, query: SearchQuery) -> Result<u64, Error> {
        match self.request(Request::Search { pane, query }) {
            Response::Searching(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Selects `pane`'s cells from `first` to `last`, each by its column
    /// and its row's number, in reading order, as a drag would, which a
    /// copy then takes, and scrolls the pane's view to show the last, as
    /// the call returns.
    pub fn select_cells(
        &mut self,
        pane: PaneId,
        first: (u16, i64),
        last: (u16, i64),
    ) -> Result<(), Error> {
        self.select_range(pane, first, last, SelectionKind::Cells)
    }

    /// Selects `pane`'s cells from `first` to `last`, each by its column
    /// and its row's number, as `kind` takes them: the cells in reading
    /// order, the words or the lines that they are in, or the block of
    /// their columns and rows, which a copy then takes, and scrolls the
    /// pane's view to show the last, as the call returns.
    pub fn select_range(
        &mut self,
        pane: PaneId,
        first: (u16, i64),
        last: (u16, i64),
        kind: SelectionKind,
    ) -> Result<(), Error> {
        self.done(Request::SelectCells {
            pane,
            first,
            last,
            kind,
        })
    }

    /// Shows a cursor of the plugin's over `pane`'s cell `at`, by its
    /// column and its row's number, in place of the terminal's, as this
    /// call returns; `None` gives the terminal's cursor back.
    pub fn show_cursor(&mut self, pane: PaneId, at: Option<(u16, i64)>) -> Result<(), Error> {
        self.done(Request::ShowCursor { pane, at })
    }

    /// Takes `pane`'s selection away, as a click would, as the call
    /// returns.
    pub fn deselect(&mut self, pane: PaneId) -> Result<(), Error> {
        self.done(Request::Deselect(pane))
    }

    /// The cell of `pane`'s terminal's own cursor, by its column and its
    /// row's number.
    pub fn cursor_cell(&mut self, pane: PaneId) -> Result<Option<(u16, i64)>, Error> {
        match self.request(Request::CursorCell(pane)) {
            Response::Cell(cell) => Ok(cell),
            other => Err(failed(other)),
        }
    }

    /// Shows the matches of the plugin's search `search` over its pane's
    /// cells, or hides them, as `all` says, and `current` apart, if one,
    /// whose row the pane's view scrolls to, as the call returns: the host
    /// draws them in the theme's colors until the search ends.
    pub fn show_matches(
        &mut self,
        search: u64,
        all: bool,
        current: Option<SearchMatch>,
    ) -> Result<(), Error> {
        self.done(Request::ShowMatches {
            search,
            all,
            current,
        })
    }

    /// Shows the rows of the plugin's search `search`'s matches alone in its
    /// pane's view, each run of the rows between them a blank row, the rows
    /// that new output brings searched as they come, or, of `filter`
    /// false, the view as it was, at the search's current match: until the
    /// search ends, which gives the view back too.
    pub fn filter_matches(&mut self, search: u64, filter: bool) -> Result<(), Error> {
        self.done(Request::FilterMatches { search, filter })
    }

    /// Ends the plugin's search `search`, at once: it stops, and its
    /// matches go.
    pub fn end_search(&mut self, search: u64) -> Result<(), Error> {
        self.done(Request::EndSearch(search))
    }

    /// The matches of the plugin's search `search`, in the rows' order,
    /// from the one at `first`, `count` at most, as their cells are now.
    pub fn search_matches(
        &mut self,
        search: u64,
        first: usize,
        count: usize,
    ) -> Result<Found, Error> {
        match self.request(Request::SearchMatches {
            search,
            first,
            count,
        }) {
            Response::Matches(found) => Ok(found),
            other => Err(failed(other)),
        }
    }

    /// The registered commands, in the order of their registrations, as
    /// the menus list them: each one's plugin, keys, context and state of
    /// the menus too, of a plugin of `user-commands`.
    pub fn commands(&mut self) -> Result<Vec<CommandInfo>, Error> {
        match self.request(Request::Commands) {
            Response::Commands(commands) => Ok(commands),
            other => Err(failed(other)),
        }
    }

    /// The items that the plugins added to the menu bar, in their menus'
    /// order, each of its command's arguments, its title, its keys and its
    /// state, of `user-commands`, as [`Request::MenuBarItems`] says.
    pub fn menu_bar_items(&mut self) -> Result<Vec<crate::host::MenuBarItem>, Error> {
        match self.request(Request::MenuBarItems) {
            Response::MenuBarItems(items) => Ok(items),
            other => Err(failed(other)),
        }
    }

    /// Adds the menu item `item`, of a command registered, to the menu bar
    /// or to the pane's context menu, for as long as the plugin runs.
    pub fn add_menu_item(&mut self, item: crate::host::MenuItem) -> Result<(), Error> {
        self.done(Request::AddMenuItem(item))
    }

    /// Every token of the theme `theme`, or of the appearance in force's
    /// of none, as it resolves, each of its color and its origin; `None`
    /// of a name of no theme. A file's origin tells its path to a plugin of
    /// `config` alone, its file's name to the others.
    pub fn theme_tokens(
        &mut self,
        theme: Option<&str>,
    ) -> Result<Option<crate::host::ThemeTokens>, Error> {
        match self.request(Request::ThemeTokens(theme.map(str::to_owned))) {
            Response::ThemeTokens(tokens) => Ok(tokens),
            other => Err(failed(other)),
        }
    }

    /// The themes that the app can show, the appearance in force and its
    /// theme.
    pub fn themes(&mut self) -> Result<crate::host::Themes, Error> {
        match self.request(Request::Themes) {
            Response::Themes(themes) => Ok(themes),
            other => Err(failed(other)),
        }
    }

    /// Shows the theme `name` in place of the appearance in force's, for a
    /// while, as a picker previews it; `None` shows the config's again.
    pub fn preview_theme(&mut self, name: Option<&str>) -> Result<(), Error> {
        self.done(Request::PreviewTheme(name.map(str::to_owned)))
    }

    /// Names the theme `name` in the config's `[theme]` for the appearance
    /// of `variant`, which the app shows at once, a preview ending.
    pub fn set_theme(
        &mut self,
        variant: crate::theme::ThemeVariant,
        name: &str,
    ) -> Result<(), Error> {
        self.done(Request::SetTheme {
            variant,
            name: name.to_owned(),
        })
    }

    /// Asks the name of a copy of the theme `name`, as Duplicate… does, and
    /// writes it into the user's themes folder: the question's id, whose
    /// answer, the copy's name once written, comes as [`Event::Answered`].
    pub fn copy_theme(&mut self, name: &str) -> Result<u64, Error> {
        match self.request(Request::CopyTheme(name.to_owned())) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Asks the name of a new theme of Lokyr's own values of the appearance
    /// `variant`, as the Themes page's New… does, and writes it into the
    /// user's themes folder: the question's id, whose answer, the theme's
    /// name once written, comes as [`Event::Answered`].
    pub fn new_theme(&mut self, variant: crate::theme::ThemeVariant) -> Result<u64, Error> {
        match self.request(Request::NewTheme(variant)) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Asks whether to convert the `.itermcolors` theme `name` to Lokyr's
    /// format, and converts it, of its name: the question's id, whose
    /// answer, the theme's name once converted, comes as
    /// [`Event::Answered`].
    pub fn convert_theme(&mut self, name: &str) -> Result<u64, Error> {
        match self.request(Request::ConvertTheme(name.to_owned())) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Asks the new name of the theme `name` of the user's themes folder,
    /// and renames it, its file and what names it: the question's id, whose
    /// answer, the theme's new name once renamed, comes as
    /// [`Event::Answered`].
    pub fn rename_theme(&mut self, name: &str) -> Result<u64, Error> {
        match self.request(Request::RenameTheme(name.to_owned())) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Sets the color `name` of the theme `theme` to `value`, or takes it
    /// away of none, in the theme's file, which the host writes and reads
    /// again, as this call returns; refused as [`Request::SetThemeValue`]
    /// tells.
    pub fn set_theme_value(
        &mut self,
        theme: &str,
        name: &str,
        value: Option<&str>,
    ) -> Result<(), Error> {
        self.done(Request::SetThemeValue {
            theme: theme.to_owned(),
            name: name.to_owned(),
            value: value.map(str::to_owned),
        })
    }

    /// Shows the color `name` of the theme `theme` of `value` in place of its
    /// file's, as a color panel moves, until it is written, its write
    /// fails, the plugin stops or a preview of none ends it, whatever the
    /// color.
    pub fn preview_theme_value(
        &mut self,
        theme: &str,
        name: &str,
        value: Option<&str>,
    ) -> Result<(), Error> {
        self.done(Request::PreviewThemeValue {
            theme: theme.to_owned(),
            name: name.to_owned(),
            value: value.map(str::to_owned),
        })
    }

    /// Shows the system's color panel of `color`, of its opacity's slider
    /// where `alpha`: its colors chosen come as [`Event::ColorPicked`], its
    /// closing as [`Event::ColorPanelClosed`], which another plugin's panel
    /// shown after brings too. While one of Lokyr's own plugins shows it, a
    /// plugin that does not hold `config` hears it closed at once.
    pub fn show_color_panel(
        &mut self,
        color: crate::theme::ThemeColor,
        alpha: bool,
    ) -> Result<(), Error> {
        self.done(Request::ShowColorPanel { color, alpha })
    }

    /// Closes the color panel that the plugin showed.
    pub fn close_color_panel(&mut self) -> Result<(), Error> {
        self.done(Request::CloseColorPanel)
    }

    /// The system's monospaced font families, and the family in force.
    pub fn fonts(&mut self) -> Result<crate::host::Fonts, Error> {
        match self.request(Request::Fonts) {
            Response::Fonts(fonts) => Ok(fonts),
            other => Err(failed(other)),
        }
    }

    /// The styles of the font family `family`, by the names that the font
    /// gives its faces, from the lightest, each upright before its italic;
    /// none of a family that the system lacks.
    pub fn font_styles(&mut self, family: &str) -> Result<Vec<String>, Error> {
        match self.request(Request::FontStyles(family.to_owned())) {
            Response::FontStyles(styles) => Ok(styles),
            other => Err(failed(other)),
        }
    }

    /// The AI agents that run in the panes, of every window, in the
    /// windows', tabs' and panes' order, of `process-read`.
    pub fn agents(&mut self) -> Result<Vec<crate::host::AgentInfo>, Error> {
        match self.request(Request::Agents) {
            Response::Agents(agents) => Ok(agents),
            other => Err(failed(other)),
        }
    }

    /// The folders that the sessions' switcher lists: the config's, and
    /// those that the panes' shells told last, of `process-read`.
    pub fn session_folders(&mut self) -> Result<crate::host::SessionFolders, Error> {
        match self.request(Request::SessionFolders) {
            Response::SessionFolders(folders) => Ok(folders),
            other => Err(failed(other)),
        }
    }

    /// The tailnet's hosts, of `tailnet-read`, as Tailscale's command line
    /// tells them: Tailscale's state on this machine, this machine's node
    /// and the others; of a state `unknown` while the host's first look
    /// runs, which a later ask has.
    pub fn tailnet_hosts(&mut self) -> Result<crate::host::Tailnet, Error> {
        match self.request(Request::TailnetHosts) {
            Response::TailnetHosts(tailnet) => Ok(*tailnet),
            other => Err(failed(other)),
        }
    }

    /// The hosts that the user's ssh config names, of
    /// `fs-read:~/.ssh/config`: each `Host` line's names but its patterns,
    /// in the file's order, of the files that its `Include`s name under
    /// `~/.ssh` too, each name once. The host reads them off its main
    /// thread: an ask has the last read's names at once, and a read starts
    /// anew where that is older than two seconds, so that of a config slow
    /// to come an ask has none until the read ends.
    pub fn ssh_hosts(&mut self) -> Result<Vec<String>, Error> {
        match self.request(Request::SshHosts) {
            Response::SshHosts(hosts) => Ok(hosts),
            other => Err(failed(other)),
        }
    }

    /// The day of the system's clock, in days since 1970-01-01, in UTC.
    pub fn day(&mut self) -> Result<u64, Error> {
        match self.request(Request::Day) {
            Response::Day(day) => Ok(day),
            other => Err(failed(other)),
        }
    }

    /// The time of the system's clock and the local time zone's offset
    /// from UTC, which a time of day is of.
    pub fn now(&mut self) -> Result<crate::host::LocalTime, Error> {
        match self.request(Request::Now) {
            Response::Now(now) => Ok(now),
            other => Err(failed(other)),
        }
    }

    /// Puts the plugin's view of the status bar on `side`, in place of its
    /// manifest's side, until it stops.
    pub fn set_status_bar_side(&mut self, side: crate::host::StatusBarSide) -> Result<(), Error> {
        match self.request(Request::SetStatusBarSide(side)) {
            Response::Done => Ok(()),
            other => Err(failed(other)),
        }
    }

    /// Writes `bytes` as the plugin's temporary file `name`, in a folder of
    /// its own that the host empties at the quit and at the start, marked
    /// as come from elsewhere: its path, as an editor opens it.
    pub fn temp_file(&mut self, name: &str, bytes: Vec<u8>) -> Result<String, Error> {
        match self.request(Request::TempFile {
            name: name.to_owned(),
            bytes: crate::host::Bytes(bytes),
        }) {
            Response::Text(Some(path)) => Ok(path),
            other => Err(failed(other)),
        }
    }

    /// The branch of the git repository that holds the folder of the
    /// absolute path `folder`, as its `HEAD` tells: a detached head's short
    /// hash; none out of a repository.
    pub fn git_branch(&mut self, folder: &str) -> Result<Option<String>, Error> {
        match self.request(Request::GitBranch {
            folder: folder.to_owned(),
        }) {
            Response::Text(branch) => Ok(branch),
            other => Err(failed(other)),
        }
    }

    /// Whether a notice of the app's shows, which a plugin's card of its
    /// own yields to.
    pub fn notice_shows(&mut self) -> Result<bool, Error> {
        match self.request(Request::NoticeShows) {
            Response::Boolean(shows) => Ok(shows),
            other => Err(failed(other)),
        }
    }

    /// Whether the host keeps the plugin's state between the app's runs,
    /// which it does not without a state's folder.
    pub fn keeps_state(&mut self) -> Result<bool, Error> {
        match self.request(Request::KeepsState) {
            Response::Boolean(keeps) => Ok(keeps),
            other => Err(failed(other)),
        }
    }

    /// Shows the monospaced family `family` in every pane in place of the
    /// config's, for a while, as a picker previews it; `None` shows the
    /// config's again.
    pub fn preview_font(&mut self, family: Option<&str>) -> Result<(), Error> {
        self.done(Request::PreviewFont(family.map(str::to_owned)))
    }

    /// Shows the face `face` of the terminal's text in every pane of the
    /// style `style` of the family in force, in place of the config's, for
    /// a while, as a picker previews it, until [`Cx::preview_font`] of
    /// `None`.
    pub fn preview_font_style(
        &mut self,
        face: crate::host::FontFace,
        style: &str,
    ) -> Result<(), Error> {
        self.done(Request::PreviewFontStyle {
            face,
            style: style.to_owned(),
        })
    }

    /// Names the monospaced family `family` in the config's `[font]
    /// family`, which the app shows at once, a preview ending.
    pub fn set_font(&mut self, family: &str) -> Result<(), Error> {
        self.done(Request::SetFont(family.to_owned()))
    }

    /// The current match of the plugin's search `search`, as its cells are
    /// now, and its place among the search's matches now; and how many of
    /// them the host keeps.
    pub fn current_match(&mut self, search: u64) -> Result<Current, Error> {
        match self.request(Request::CurrentMatch(search)) {
            Response::Current(current) => Ok(current),
            other => Err(failed(other)),
        }
    }

    /// The commands that the shell marked in `pane`, as its integration
    /// tells them, whose rows meet the rows numbered from `top` to before
    /// `bottom`, oldest first: the last whose first row is at `top` or
    /// above it, whose output the row `top` may show, and those after it
    /// whose first rows are above `bottom`; every command that the pane
    /// keeps of `i64::MIN` to `i64::MAX`. Requires `history-read`.
    pub fn shell_commands(
        &mut self,
        pane: PaneId,
        top: i64,
        bottom: i64,
    ) -> Result<Vec<ShellCommand>, Error> {
        match self.request(Request::ShellCommands { pane, top, bottom }) {
            Response::ShellCommands(commands) => Ok(commands),
            other => Err(failed(other)),
        }
    }

    /// The line of `pane`'s command of the id `command`, as the user typed
    /// it: as the shell told it, if it did, which a right prompt on its row
    /// leaves out, or else the text from its input's mark to its output's,
    /// as the long command's notification takes it; `None` for a command
    /// not kept, or of no text. Requires `history-read`.
    pub fn command_line(&mut self, pane: PaneId, command: u64) -> Result<Option<String>, Error> {
        self.text(Request::CommandLine { pane, command })
    }

    /// `pane`'s command of the id `command`, as
    /// [`shell_commands`](Self::shell_commands) gives it; `None` for a
    /// command not kept. Requires `history-read`.
    pub fn shell_command(
        &mut self,
        pane: PaneId,
        command: u64,
    ) -> Result<Option<ShellCommand>, Error> {
        match self.request(Request::ShellCommand { pane, command }) {
            Response::ShellCommand(command) => Ok(command.map(|command| *command)),
            other => Err(failed(other)),
        }
    }

    /// `pane`'s command whose block holds the row numbered `row`: from its
    /// prompt, or the pane's oldest row of a prompt that left the
    /// scrollback, to its end, or to the next command of one that has not
    /// ended; `None` of a row above every command's, or past an end before
    /// the next command. Requires `history-read`.
    pub fn command_at(&mut self, pane: PaneId, row: i64) -> Result<Option<ShellCommand>, Error> {
        match self.request(Request::CommandAt { pane, row }) {
            Response::ShellCommand(command) => Ok(command.map(|command| *command)),
            other => Err(failed(other)),
        }
    }

    /// The view of `pane`, the rows that it shows by their numbers, as its
    /// last frame showed it, which `viewport-changed` tells the changes
    /// of.
    pub fn viewport(&mut self, pane: PaneId) -> Result<Viewport, Error> {
        match self.request(Request::Viewport(pane)) {
            Response::Viewport(viewport) => Ok(viewport),
            other => Err(failed(other)),
        }
    }

    /// The styles of `pane`'s row numbered `row`, as runs of cells; `None`
    /// for a row that the pane does not hold.
    pub fn styles(&mut self, pane: PaneId, row: i64) -> Result<Option<Vec<StyleRun>>, Error> {
        match self.request(Request::Styles { pane, row }) {
            Response::Styles(runs) => Ok(runs),
            other => Err(failed(other)),
        }
    }

    /// Lets go the image `id` that the host keeps, as this call returns,
    /// whose views' nodes then show nothing.
    pub fn drop_image(&mut self, id: u64) -> Result<(), Error> {
        self.done(Request::DropImage(id))
    }

    /// The cells of `pane`'s selection, if it has one, as an image draws
    /// them: of each row the columns that it takes.
    pub fn selection_cells(
        &mut self,
        pane: PaneId,
    ) -> Result<Option<Vec<crate::image::CellRow>>, Error> {
        match self.request(Request::SelectionCells(pane)) {
            Response::Cells(rows) => Ok(rows),
            other => Err(failed(other)),
        }
    }

    /// The cells of the rows that `pane`'s view shows, from its top, as an
    /// image draws them.
    pub fn screen_cells(&mut self, pane: PaneId) -> Result<Vec<crate::image::CellRow>, Error> {
        match self.request(Request::ScreenCells(pane)) {
            Response::Cells(rows) => Ok(rows.unwrap_or_default()),
            other => Err(failed(other)),
        }
    }

    /// The cells of `count` rows of `pane` from the row numbered `first`,
    /// whole, as an image draws them, as many as the pane holds from it,
    /// [`MOST_ROWS`](crate::image::MOST_ROWS) at most; none of a first row
    /// that it does not hold.
    pub fn row_cells(
        &mut self,
        pane: PaneId,
        first: i64,
        count: usize,
    ) -> Result<Option<Vec<crate::image::CellRow>>, Error> {
        match self.request(Request::RowCells { pane, first, count }) {
            Response::Cells(rows) => Ok(rows),
            other => Err(failed(other)),
        }
    }

    /// An image of `image`'s cells, in the theme's colors and the
    /// terminal's font, in a frame as a window's, which the host renders
    /// offscreen: its PNG, of its size and its scale.
    pub fn render_image(
        &mut self,
        image: crate::image::ImageSpec,
    ) -> Result<crate::image::Image, Error> {
        match self.request(Request::RenderImage(image)) {
            Response::Image(image) => Ok(image),
            other => Err(failed(other)),
        }
    }

    /// Decorates `pane`'s cells from `from` to `to`, in reading order, each
    /// by its column and its row's number, with `look`, as this call
    /// returns: returns the decoration's id. It keeps its text as output
    /// scrolls it and a resize reflows it, and goes with it.
    pub fn decorate(
        &mut self,
        pane: PaneId,
        from: (u16, i64),
        to: (u16, i64),
        look: DecorationLook,
    ) -> Result<u64, Error> {
        match self.request(Request::Decorate {
            pane,
            from,
            to,
            look,
        }) {
            Response::Decoration(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Takes away the plugin's decoration `id` of `pane`, as this call
    /// returns.
    pub fn undecorate(&mut self, pane: PaneId, id: u64) -> Result<(), Error> {
        self.done(Request::Undecorate { pane, id })
    }

    /// Lays a mark of `color`, red, green and blue, in `pane`'s gutter, at
    /// the left of its cells, on the row numbered `row`, as this call
    /// returns: returns the mark's id. It keeps its row as output scrolls
    /// it and a resize reflows it, and goes with it.
    pub fn mark_gutter(
        &mut self,
        pane: PaneId,
        row: i64,
        color: (u8, u8, u8),
    ) -> Result<u64, Error> {
        match self.request(Request::MarkGutter { pane, row, color }) {
            Response::Decoration(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Takes away the plugin's mark `id` of `pane`'s gutter, as this call
    /// returns.
    pub fn unmark_gutter(&mut self, pane: PaneId, id: u64) -> Result<(), Error> {
        self.done(Request::UnmarkGutter { pane, id })
    }

    /// The working directory of the program in `pane`'s foreground, as a
    /// shell's at its prompt.
    pub fn working_directory(&mut self, pane: PaneId) -> Result<Option<String>, Error> {
        self.text(Request::WorkingDirectory(pane))
    }

    /// Opens `target`, once this call returns, with the system's handler:
    /// a URL of `http`, `https`, `mailto` or `file`, or a path, absolute or
    /// from `~`, a file in its application and a directory in the file
    /// manager. Another scheme, or a relative path, fails. As the user's
    /// config says, a URL or a file asks the user first, showing it, and a
    /// file can show in the file manager instead; a file that would run
    /// never does.
    pub fn open(&mut self, target: &str) -> Result<(), Error> {
        self.done(Request::Open(target.to_owned()))
    }

    /// Opens the file `target`, a path absolute or from `~` or a `file`
    /// URL, at its `line` and `column`, from 1, in the editor that the
    /// user's config names, or as [`open`](Self::open) does.
    pub fn open_at(&mut self, target: &str, line: u32, column: Option<u32>) -> Result<(), Error> {
        self.done(Request::OpenAt {
            target: target.to_owned(),
            line,
            column,
        })
    }

    /// Shows `target`, a file or a folder, a path absolute or from `~` or a
    /// `file` URL of this machine, selected in the system's file manager,
    /// once this call returns. Nothing opens, so that the user is asked
    /// nothing. A URL of another scheme, or a relative path, fails.
    pub fn reveal_file(&mut self, target: &str) -> Result<(), Error> {
        self.done(Request::RevealFile(target.to_owned()))
    }

    /// Shows `target`, a file or a folder, a path absolute or from `~` or a
    /// `file` URL of this machine, or the page of a URL of `http` or
    /// `https`, in the system's preview, once this call returns. Nothing
    /// opens nor runs, so that the user is asked nothing. A URL of another
    /// scheme, or a relative path, fails. Of Lokyr's own plugins alone.
    pub fn quick_look(&mut self, target: &str) -> Result<(), Error> {
        self.done(Request::QuickLook(target.to_owned()))
    }

    /// Whether [`open`](Self::open) would open `target`: a URL of its
    /// schemes, or a path, absolute or from `~`, that is there.
    pub fn opens(&mut self, target: &str) -> Result<bool, Error> {
        match self.request(Request::Opens(target.to_owned())) {
            Response::Boolean(opens) => Ok(opens),
            other => Err(failed(other)),
        }
    }

    /// Whether [`open_remote_at`](Self::open_remote_at) would open a file
    /// of `pane`'s: ssh runs in its foreground, of a destination of plain
    /// names, and the editor that the user's config names opens a file of
    /// another machine.
    pub fn opens_remote(&mut self, pane: PaneId) -> Result<bool, Error> {
        match self.request(Request::OpensRemote(pane)) {
            Response::Boolean(opens) => Ok(opens),
            other => Err(failed(other)),
        }
    }

    /// Opens the file at the absolute `path` of the machine that `pane`'s
    /// ssh logged into, at its `line` and `column`, from 1, in the editor
    /// that the user's config names, of its address of the host as ssh's
    /// command line names it, once this call returns; as the user's config
    /// says, the address asks the user first, as a URL does. Fails where
    /// [`opens_remote`](Self::opens_remote) says no.
    pub fn open_remote_at(
        &mut self,
        pane: PaneId,
        path: &str,
        line: u32,
        column: Option<u32>,
    ) -> Result<(), Error> {
        self.done(Request::OpenRemoteAt {
            pane,
            path: path.to_owned(),
            line,
            column,
        })
    }

    /// Selects everything of `pane`, its scrollback and its screen, as
    /// this call returns.
    pub fn select_all(&mut self, pane: PaneId) -> Result<(), Error> {
        self.done(Request::SelectAll(pane))
    }

    /// Clears `pane`'s scrollback, as this call returns.
    pub fn clear_scrollback(&mut self, pane: PaneId) -> Result<(), Error> {
        self.done(Request::ClearScrollback(pane))
    }

    /// Clears `pane`'s scrollback, and its screen but the prompt that the
    /// cursor is in, which goes to the top, as this call returns; the
    /// program is told nothing.
    pub fn clear(&mut self, pane: PaneId) -> Result<(), Error> {
        self.done(Request::Clear(pane))
    }

    /// Pastes `text` into `pane`, as the user pastes, as this call returns:
    /// bracketed when its program asks, without its control characters but
    /// tab and the line breaks. Into a program that does not ask, a text of
    /// several lines, whose line breaks reach it as Return, waits for the
    /// user to confirm it, and a single line pastes without the line break
    /// after it; the user's config can ask always, or never.
    pub fn paste(&mut self, pane: PaneId, text: &str) -> Result<(), Error> {
        self.done(Request::Paste {
            pane,
            text: text.to_owned(),
            ask: false,
        })
    }

    /// Pastes `text` into `pane` as [`Cx::paste`] does, but a text of
    /// several lines asks the user first where the program sets no pastes
    /// apart, whatever `[clipboard] confirm-paste` says: of a text that the
    /// user has not read, as [`Request::Paste`]'s `ask` says.
    pub fn paste_asking(&mut self, pane: PaneId, text: &str) -> Result<(), Error> {
        self.done(Request::Paste {
            pane,
            text: text.to_owned(),
            ask: true,
        })
    }

    /// Pastes `text` as the user pastes into `pane`: into it, and into the
    /// other panes that its window broadcasts the input to, as
    /// [`Request::PasteBroadcast`] says.
    pub fn paste_broadcast(&mut self, pane: PaneId, text: &str) -> Result<(), Error> {
        self.done(Request::PasteBroadcast {
            pane,
            text: text.to_owned(),
        })
    }

    /// Sends `text` as the user's keys reach `pane`: to it, and to the other
    /// panes that its window broadcasts the input to, as
    /// [`Request::SendTextBroadcast`] says.
    pub fn send_text_broadcast(&mut self, pane: PaneId, text: &str) -> Result<(), Error> {
        self.done(Request::SendTextBroadcast {
            pane,
            text: text.to_owned(),
        })
    }

    /// Sends `text` to `pane`'s program as it is, as this call returns, its
    /// control characters too, as typed keys would, which can run
    /// commands; the view comes back to the screen.
    pub fn send_text(&mut self, pane: PaneId, text: &str) -> Result<(), Error> {
        self.done(Request::SendText {
            pane,
            text: text.to_owned(),
        })
    }

    /// Sends `pane`'s program the key of `keys`, as `ctrl+c` or `up`,
    /// pressed and released, as this call returns, as
    /// [`Request::SendKey`] says, which can run commands.
    pub fn send_key(&mut self, pane: PaneId, keys: &str) -> Result<(), Error> {
        self.done(Request::SendKey {
            pane,
            keys: keys.to_owned(),
        })
    }

    /// Sends `pane`'s program the mouse event `input`, as this call returns,
    /// as [`Request::SendMouse`] says.
    pub fn send_mouse(
        &mut self,
        pane: PaneId,
        input: crate::host::MouseInput,
    ) -> Result<(), Error> {
        self.done(Request::SendMouse { pane, input })
    }

    /// Presses the key of `keys` in `pane` as the user presses it, as this
    /// call returns, as [`Request::PressKey`] says: its binding's command,
    /// or the program.
    pub fn press_key(&mut self, pane: PaneId, keys: &str) -> Result<(), Error> {
        self.done(Request::PressKey {
            pane,
            keys: keys.to_owned(),
        })
    }

    /// The command line that `pane`'s shell edits at its prompt, as its
    /// cells show it, of no right prompt; empty of nothing typed; `None`
    /// while a command runs, a program's own screen shows, the shell marks
    /// no prompt, or a program other than a shell is in the pane's
    /// foreground. Requires `terminal-read`.
    pub fn edited_line(&mut self, pane: PaneId) -> Result<Option<String>, Error> {
        self.text(Request::EditedLine(pane))
    }

    /// The line that `pane`'s shell edits at its prompt around the cursor,
    /// as a `line-changed` event tells its changes; `None` as for
    /// [`Cx::edited_line`], and of a cursor in no first line of it, as of
    /// a command of several lines. Of a shell on another machine that
    /// marks its prompts too, over `ssh`, whose name it tells. Requires
    /// `terminal-read`.
    pub fn typed_line(&mut self, pane: PaneId) -> Result<Option<TypedLine>, Error> {
        match self.request(Request::TypedLine(pane)) {
            Response::TypedLine(line) => Ok(line.map(|line| *line)),
            other => Err(failed(other)),
        }
    }

    /// Looks for the commands that were run before on the machine whose
    /// shell shows `pane`'s prompt, on a thread of the host's: returns the
    /// ask's id, and they come to [`on_event`](Plugin::on_event) as an
    /// [`Event::PastCommands`] of that id, `limit` of them at most, whose
    /// lines start with `start`: those of the shell's folder first, then
    /// those of others, then those of the shell's own history, the latest
    /// first in each. A new ask of the same pane takes the place of the one
    /// before, which has no answer then. While a plugin subscribes to
    /// `past-commands`, Lokyr keeps the commands that the shells run.
    /// Requires `history-read`.
    pub fn past_commands(&mut self, pane: PaneId, start: &str, limit: usize) -> Result<u64, Error> {
        let start = start.to_owned();
        match self.request(Request::PastCommands { pane, start, limit }) {
            Response::Reading(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Looks for what completes the word before the cursor of `pane`'s
    /// prompt, on a thread of the host's: returns the ask's id, and they
    /// come to [`on_event`](Plugin::on_event) as an [`Event::Completions`]
    /// of that id, `limit` of them at most: the files and folders of the
    /// path being typed, folders alone after `cd`, or the commands of the
    /// name. As `shell` says, the pane's zsh is asked too, whose own come in
    /// their place, a command's options and arguments with what they do:
    /// at the user's key, as its completion functions may run programs. A
    /// new ask of the same pane takes the place of the one before, which has
    /// no answer then. Requires `terminal-read` and `process-read`, and
    /// `pty-write` where the shell is asked.
    pub fn completions(
        &mut self,
        pane: PaneId,
        limit: usize,
        shell: AskShell,
    ) -> Result<u64, Error> {
        match self.request(Request::Completions { pane, limit, shell }) {
            Response::Reading(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Types at `pane`'s prompt, as this call returns, what completes the
    /// line `line` before the cursor, as the user types it: `erase`
    /// characters erased and `insert` typed, as a completion of that line
    /// has them, or what the line lacks of it still, as the user typed on;
    /// `unavailable` of another line. It runs nothing. Requires
    /// `pty-write`.
    pub fn complete_line(
        &mut self,
        pane: PaneId,
        line: &str,
        erase: usize,
        insert: &str,
    ) -> Result<(), Error> {
        self.done(Request::CompleteLine {
            pane,
            line: line.to_owned(),
            erase,
            insert: insert.to_owned(),
        })
    }

    /// Suggests a whole command line for the one being typed at `pane`'s
    /// prompt, or none, as this call returns, in place of the plugin's last
    /// one of the pane: the host draws what the typed text lacks after the
    /// cursor, faint, in the frames whose line still starts it, until the
    /// line ends, is emptied, or the user takes it with
    /// `pane.take-suggestion`. A plugin that has nothing better for a
    /// longer line keeps the one that it gave. Requires `decorate`.
    pub fn suggest_line(
        &mut self,
        pane: PaneId,
        suggestion: Option<crate::host::Suggestion>,
    ) -> Result<(), Error> {
        self.done(Request::SuggestLine { pane, suggestion })
    }

    /// Has the panes' shells rest the suggestions of their own, in place of
    /// which the plugin's show, or not, as this call returns, while the
    /// plugin runs: zsh-autosuggestions' in zsh, from each shell's next
    /// prompt on, and back at the next one once no plugin asks it. Requires
    /// `decorate`.
    pub fn replace_shell_suggestions(&mut self, on: bool) -> Result<(), Error> {
        self.done(Request::ReplaceShellSuggestions(on))
    }

    /// Runs `line` in `pane`'s shell, as this call returns: pasted at its
    /// prompt, bracketed as the program asks, and Return, while the shell
    /// edits an empty command line; `unavailable` otherwise, now. Requires
    /// `pty-write`.
    pub fn run_line(&mut self, pane: PaneId, line: &str) -> Result<(), Error> {
        self.done(Request::RunLine {
            pane,
            line: line.to_owned(),
        })
    }

    /// Scrolls `pane`'s view, as this call returns.
    pub fn scroll(&mut self, pane: PaneId, scroll: Scroll) -> Result<(), Error> {
        self.done(Request::Scroll { pane, scroll })
    }

    /// The size of the text, in points, of every window.
    pub fn font_size(&mut self) -> Result<f32, Error> {
        match self.request(Request::FontSize) {
            Response::FontSize(size) => Ok(size),
            other => Err(failed(other)),
        }
    }

    /// Gives the text `size`, in points, from 4 to 200, once this call
    /// returns; with `None`, the config's.
    pub fn set_font_size(&mut self, size: Option<f32>) -> Result<(), Error> {
        self.done(Request::SetFontSize(size))
    }

    /// Opens a window, once this call returns.
    pub fn open_window(&mut self) -> Result<(), Error> {
        self.open_window_with(None, &crate::host::Variables::new())
    }

    /// Opens a window whose pane starts in `directory`, a path absolute or
    /// from `~`, or in the folder of a file there, once this call returns.
    pub fn open_window_in(&mut self, directory: &str) -> Result<(), Error> {
        self.open_window_with(Some(directory), &crate::host::Variables::new())
    }

    /// Opens a window as [`open_window_in`](Self::open_window_in) does, in
    /// `directory` if given, its pane's program taking `environment` over
    /// the terminal's variables, which takes `pty-write` too.
    pub fn open_window_with(
        &mut self,
        directory: Option<&str>,
        environment: &crate::host::Variables,
    ) -> Result<(), Error> {
        self.done(Request::OpenWindow {
            directory: directory.map(str::to_owned),
            environment: environment.clone(),
        })
    }

    /// Opens a quick window of a new pane, which shows at `place` over every
    /// app's windows and takes the focus, once this call returns: its id,
    /// given at once. Its pane starts in `directory`, a path absolute or
    /// from `~`, or in the folder of a file there, if given.
    pub fn open_quick_window(
        &mut self,
        place: crate::host::QuickPlace,
        directory: Option<&str>,
    ) -> Result<WindowId, Error> {
        match self.request(Request::OpenQuickWindow {
            place,
            directory: directory.map(str::to_owned),
        }) {
            Response::Window(Some(window)) => Ok(window),
            other => Err(failed(other)),
        }
    }

    /// Shows the quick window `window` at `place`, giving it the focus, or
    /// hides it, of `None`, once this call returns.
    pub fn show_quick_window(
        &mut self,
        window: WindowId,
        place: Option<crate::host::QuickPlace>,
    ) -> Result<(), Error> {
        self.done(Request::ShowQuickWindow { window, place })
    }

    /// Closes `window`, once this call returns.
    pub fn close_window(&mut self, window: WindowId) -> Result<(), Error> {
        self.done(Request::CloseWindow(window))
    }

    /// Quits the app, once this call returns.
    pub fn quit(&mut self) -> Result<(), Error> {
        self.done(Request::Quit)
    }

    /// The windows, each with its tabs and the one that it shows.
    pub fn windows(&mut self) -> Result<Vec<WindowInfo>, Error> {
        match self.request(Request::Windows) {
            Response::Windows(windows) => Ok(windows),
            other => Err(failed(other)),
        }
    }

    /// The tabs of `window`, in their order.
    pub fn tabs(&mut self, window: WindowId) -> Result<Vec<TabInfo>, Error> {
        match self.request(Request::Tabs(window)) {
            Response::Tabs(tabs) => Ok(tabs),
            other => Err(failed(other)),
        }
    }

    /// The tabs of `window`, in the order of their use, the one that showed
    /// last first, an order that holds while Control is held.
    pub fn recent_tabs(&mut self, window: WindowId) -> Result<Vec<TabInfo>, Error> {
        match self.request(Request::RecentTabs(window)) {
            Response::Tabs(tabs) => Ok(tabs),
            other => Err(failed(other)),
        }
    }

    /// Pins `tab`, at its window's start, or unpins it.
    pub fn set_tab_pinned(&mut self, tab: TabId, pinned: bool) -> Result<(), Error> {
        self.done(Request::SetTabPinned { tab, pinned })
    }

    /// Makes a group of `tabs`, of one window and none pinned, of `name`
    /// and `color`, as [`Request::NewGroup`] says: its id, which the call's
    /// later writes take, as the group is made once the call returns.
    pub fn new_group(
        &mut self,
        tabs: &[TabId],
        name: &str,
        color: Option<Color>,
    ) -> Result<GroupId, Error> {
        match self.request(Request::NewGroup {
            tabs: tabs.to_vec(),
            name: name.to_owned(),
            color,
        }) {
            Response::Group(group) => Ok(group),
            other => Err(failed(other)),
        }
    }

    /// Puts `tab` at the end of `group`'s tabs.
    pub fn add_to_group(&mut self, tab: TabId, group: GroupId) -> Result<(), Error> {
        self.done(Request::AddToGroup { tab, group })
    }

    /// Takes `tab` out of its group, right after the group's tabs.
    pub fn remove_from_group(&mut self, tab: TabId) -> Result<(), Error> {
        self.done(Request::RemoveFromGroup(tab))
    }

    /// Gives `group` the name `name`, empty for none.
    pub fn rename_group(&mut self, group: GroupId, name: &str) -> Result<(), Error> {
        self.done(Request::RenameGroup {
            group,
            name: name.to_owned(),
        })
    }

    /// Gives `group` the color `color`, or none.
    pub fn set_group_color(&mut self, group: GroupId, color: Option<Color>) -> Result<(), Error> {
        self.done(Request::SetGroupColor { group, color })
    }

    /// Folds `group`, or unfolds it, as [`Request::FoldGroup`] says.
    pub fn fold_group(&mut self, group: GroupId, folded: bool) -> Result<(), Error> {
        self.done(Request::FoldGroup { group, folded })
    }

    /// Takes `group` apart, its tabs staying where they are.
    pub fn ungroup(&mut self, group: GroupId) -> Result<(), Error> {
        self.done(Request::Ungroup(group))
    }

    /// The groups of `window`'s tabs, in the order of their tabs.
    pub fn groups(&mut self, window: WindowId) -> Result<Vec<GroupInfo>, Error> {
        match self.request(Request::Groups(window)) {
            Response::Groups(groups) => Ok(groups),
            other => Err(failed(other)),
        }
    }

    /// The sessions, in the order of their use, the active one first and
    /// the one before it second.
    pub fn sessions(&mut self) -> Result<Vec<SessionInfo>, Error> {
        match self.request(Request::Sessions) {
            Response::Sessions(sessions) => Ok(sessions),
            other => Err(failed(other)),
        }
    }

    /// Makes a session of `name`, switches to it and opens its first
    /// window, its pane in `directory`, as [`Request::NewSession`] says: its
    /// id, which the call's later writes take, as the session is made once
    /// the call returns.
    pub fn new_session(&mut self, name: &str, directory: Option<&str>) -> Result<SessionId, Error> {
        match self.request(Request::NewSession {
            name: name.to_owned(),
            directory: directory.map(str::to_owned),
        }) {
            Response::Session(session) => Ok(session),
            other => Err(failed(other)),
        }
    }

    /// Switches to `session`, as [`Request::SwitchSession`] says.
    pub fn switch_session(&mut self, session: SessionId) -> Result<(), Error> {
        self.done(Request::SwitchSession(session))
    }

    /// `window`'s broadcast of the typed input, as
    /// [`Request::Broadcast`] says.
    pub fn broadcast(&mut self, window: WindowId) -> Result<crate::host::Broadcast, Error> {
        match self.request(Request::Broadcast(window)) {
            Response::Broadcast(broadcast) => Ok(broadcast),
            other => Err(failed(other)),
        }
    }

    /// Opens a popup that runs `command` in `folder`, over the active tab
    /// of `window`, of `width` and `height`, shares of the tab's room, as
    /// [`Request::OpenPopup`] says: its pane, whose close comes as
    /// [`Event::PopupClosed`](crate::message::Event::PopupClosed).
    pub fn open_popup(
        &mut self,
        window: Option<WindowId>,
        command: &str,
        folder: Option<&str>,
        width: Option<f64>,
        height: Option<f64>,
    ) -> Result<PaneId, Error> {
        match self.request(Request::OpenPopup {
            window,
            command: command.to_owned(),
            folder: folder.map(str::to_owned),
            width,
            height,
        }) {
            Response::Pane(Some(pane)) => Ok(pane),
            other => Err(failed(other)),
        }
    }

    /// `tab`'s floating panes, as [`Request::FloatingPanes`] says.
    pub fn floating_panes(&mut self, tab: TabId) -> Result<crate::host::FloatingPanes, Error> {
        match self.request(Request::FloatingPanes(tab)) {
            Response::FloatingPanes(floating) => Ok(floating),
            other => Err(failed(other)),
        }
    }

    /// Sends `window`'s typed input to `to`, as [`Request::SetBroadcast`]
    /// says.
    pub fn set_broadcast(
        &mut self,
        window: WindowId,
        to: crate::host::BroadcastTo,
    ) -> Result<(), Error> {
        self.done(Request::SetBroadcast { window, to })
    }

    /// Leaves `pane` out of its window's broadcast, or takes it back in, as
    /// [`Request::SetPaneBroadcast`] says.
    pub fn set_pane_broadcast(&mut self, pane: PaneId, left_out: bool) -> Result<(), Error> {
        self.done(Request::SetPaneBroadcast { pane, left_out })
    }

    /// The layout of `tab`.
    pub fn layout(&mut self, tab: TabId) -> Result<Layout, Error> {
        match self.request(Request::Layout(tab)) {
            Response::Layout(layout) => Ok(layout),
            other => Err(failed(other)),
        }
    }

    /// Opens a tab in `window`, at `index` of its tabs, or at their end,
    /// of a new pane, as this call returns: the tab's id and the pane's.
    pub fn new_tab(
        &mut self,
        window: WindowId,
        index: Option<usize>,
    ) -> Result<(TabId, PaneId), Error> {
        self.new_tab_with(window, index, None, &crate::host::Variables::new())
    }

    /// Opens a tab as [`new_tab`](Self::new_tab) does, its pane in
    /// `directory`, a path absolute or from `~`, or in the folder of a file
    /// there.
    pub fn new_tab_in(
        &mut self,
        window: WindowId,
        index: Option<usize>,
        directory: &str,
    ) -> Result<(TabId, PaneId), Error> {
        self.new_tab_with(
            window,
            index,
            Some(directory),
            &crate::host::Variables::new(),
        )
    }

    /// Opens a tab as [`new_tab_in`](Self::new_tab_in) does, in `directory`
    /// if given, its pane's program taking `environment` over the
    /// terminal's variables, which takes `pty-write` too.
    pub fn new_tab_with(
        &mut self,
        window: WindowId,
        index: Option<usize>,
        directory: Option<&str>,
        environment: &crate::host::Variables,
    ) -> Result<(TabId, PaneId), Error> {
        match self.request(Request::NewTab {
            window,
            index,
            directory: directory.map(str::to_owned),
            environment: environment.clone(),
        }) {
            Response::Tab { tab, pane } => Ok((tab, pane)),
            other => Err(failed(other)),
        }
    }

    /// Splits `pane`'s part along `direction`, with a new pane on `side`,
    /// as this call returns: the new pane's id.
    pub fn split(
        &mut self,
        pane: PaneId,
        direction: Direction,
        side: Side,
    ) -> Result<PaneId, Error> {
        self.split_with(pane, direction, side, None, &crate::host::Variables::new())
    }

    /// Splits `pane` as [`split`](Self::split) does, the new pane in
    /// `directory`, a path absolute or from `~`, or in the folder of a file
    /// there.
    pub fn split_in(
        &mut self,
        pane: PaneId,
        direction: Direction,
        side: Side,
        directory: &str,
    ) -> Result<PaneId, Error> {
        self.split_with(
            pane,
            direction,
            side,
            Some(directory),
            &crate::host::Variables::new(),
        )
    }

    /// Splits `pane` as [`split_in`](Self::split_in) does, in `directory` if
    /// given, the new pane's program taking `environment` over the
    /// terminal's variables, which takes `pty-write` too.
    pub fn split_with(
        &mut self,
        pane: PaneId,
        direction: Direction,
        side: Side,
        directory: Option<&str>,
        environment: &crate::host::Variables,
    ) -> Result<PaneId, Error> {
        match self.request(Request::Split {
            pane,
            direction,
            side,
            directory: directory.map(str::to_owned),
            environment: environment.clone(),
        }) {
            Response::Pane(Some(pane)) => Ok(pane),
            other => Err(failed(other)),
        }
    }

    /// Closes `tab`, with its panes, as this call returns; with `ask`, once
    /// the user confirms it while a program other than a shell runs there,
    /// as the host asks for a window.
    pub fn close_tab(&mut self, tab: TabId, ask: bool) -> Result<(), Error> {
        self.done(Request::CloseTab { tab, ask, keep: 0 })
    }

    /// Closes `tab` as [`Cx::close_tab`] does, but keeps it for `keep`
    /// seconds, its panes' programs running, to give back, as
    /// [`Request::CloseTab`] says: not a tab whose close the user confirmed,
    /// which ends its program.
    pub fn close_tab_kept(&mut self, tab: TabId, ask: bool, keep: u32) -> Result<(), Error> {
        self.done(Request::CloseTab { tab, ask, keep })
    }

    /// Gives back the tab closed last that the host keeps, at its place, or
    /// in `window` once its own closed or hides with its session.
    pub fn reopen_tab(&mut self, window: WindowId) -> Result<(), Error> {
        self.done(Request::ReopenTab(window))
    }

    /// Closes `pane`, as this call returns; with `ask`, as
    /// [`Cx::close_tab`] says.
    pub fn close_pane(&mut self, pane: PaneId, ask: bool) -> Result<(), Error> {
        self.done(Request::ClosePane { pane, ask })
    }

    /// Gives `tab` a title of its own, in place of its program's, or with
    /// `None` gives its program's back, as this call returns.
    pub fn set_tab_title(&mut self, tab: TabId, title: Option<&str>) -> Result<(), Error> {
        self.done(Request::SetTabTitle {
            tab,
            title: title.map(str::to_owned),
        })
    }

    /// Gives `tab` a color of its own, an RGB one, in place of its
    /// program's, or with `None` gives its program's back, as this call
    /// returns.
    pub fn set_tab_color(&mut self, tab: TabId, color: Option<Color>) -> Result<(), Error> {
        self.done(Request::SetTabColor { tab, color })
    }

    /// The keys that run `command` with `args`, as the platform writes
    /// them, as `⌘1`; none without a binding.
    pub fn keys_of(&mut self, command: &str, args: Args) -> Result<Option<String>, Error> {
        self.text(Request::KeysOf {
            command: command.to_owned(),
            args,
        })
    }

    /// The text of `id`, a message of the plugin's catalogs, of `args`, in
    /// the language that the app shows, as a view's texts, labels and
    /// tooltips take it: `id` itself where the catalogs lack it.
    pub fn message(&mut self, id: &str, args: &[(&str, Data)]) -> Result<String, Error> {
        let text = self.text(Request::Message {
            id: id.to_owned(),
            args: args
                .iter()
                .map(|(name, value)| ((*name).to_owned(), value.clone()))
                .collect(),
        })?;
        Ok(text.unwrap_or_else(|| id.to_owned()))
    }

    /// Puts the plugin's tab bar at `place` in the windows that show it, as
    /// this call returns.
    pub fn set_tab_bar_place(&mut self, place: BarPlace) -> Result<(), Error> {
        self.done(Request::SetTabBarPlace(place))
    }

    /// Fades the panes that have not their tab's keyboard toward their
    /// background by `dim`, from 0, none, to 1, while the plugin runs, as
    /// this call returns.
    pub fn set_inactive_dim(&mut self, dim: f32) -> Result<(), Error> {
        self.done(Request::SetInactiveDim(dim))
    }

    /// Shows the panes of a tab of more than one as `look` says, while the
    /// plugin runs, as this call returns: as cards unless a plugin asks for
    /// them plain.
    pub fn set_pane_look(&mut self, look: crate::host::PaneLook) -> Result<(), Error> {
        self.done(Request::SetPaneLook(look))
    }

    /// Gives the host the plugin's own icons of programs, by the programs'
    /// names in lowercase, over the built-in ones, for the headers of the
    /// panes that the host draws, a floating pane's, while the plugin runs,
    /// as this call returns: each one of the host's icons, 256 at most.
    pub fn set_program_icons(
        &mut self,
        icons: std::collections::BTreeMap<String, String>,
    ) -> Result<(), Error> {
        self.done(Request::SetProgramIcons(icons))
    }

    /// Gives the keyboard to the pane that the pointer comes over, or no
    /// more, while the plugin runs, as this call returns.
    pub fn set_focus_follows_mouse(&mut self, on: bool) -> Result<(), Error> {
        self.done(Request::SetFocusFollowsMouse(on))
    }

    /// Selects the block of `pane`'s command of the id `command`, or none,
    /// as this call returns: the host tints its rows, and the keys' context
    /// holds `<namespace>.selected` while the pane has the keyboard, until
    /// another selection, a key that the program takes, a text typed or a
    /// click in the pane. Requires `pane-view`.
    pub fn select_block(&mut self, pane: PaneId, command: Option<u64>) -> Result<(), Error> {
        self.done(Request::SelectBlock { pane, command })
    }

    /// The command whose block the plugin selected in `pane`, while the
    /// selection lasts, as [`shell_commands`](Self::shell_commands) gives
    /// it. Requires `history-read`.
    pub fn selected_block(&mut self, pane: PaneId) -> Result<Option<ShellCommand>, Error> {
        match self.request(Request::SelectedBlock(pane)) {
            Response::ShellCommand(command) => Ok(command.map(|command| *command)),
            other => Err(failed(other)),
        }
    }

    /// Draws the commands' blocks of every pane of `looks`, while the
    /// plugin runs, as this call returns: their gutter's bars along them,
    /// their dividers, a failed one's tint. Requires `pane-view`.
    pub fn set_block_looks(&mut self, looks: crate::host::BlockLooks) -> Result<(), Error> {
        self.done(Request::SetBlockLooks(looks))
    }

    /// Puts the plugin's tab bar of `window` at `place`, over its place in
    /// every window, or at that place again with `None`, as this call
    /// returns.
    pub fn set_window_tab_bar_place(
        &mut self,
        window: WindowId,
        place: Option<BarPlace>,
    ) -> Result<(), Error> {
        self.done(Request::SetWindowTabBarPlace { window, place })
    }

    /// The plugin's tab bar's place, a column's width as the user's drag
    /// left it.
    pub fn tab_bar_place(&mut self) -> Result<BarPlace, Error> {
        match self.request(Request::TabBarPlace) {
            Response::TabBarPlace(place) => Ok(place),
            other => Err(failed(other)),
        }
    }

    /// Asks the user for a text, in an alert of `message` and `detail` on
    /// `window`, or on the focused window, of a field that holds `text`:
    /// the question's id, whose answer comes as [`Event::Answered`]. The
    /// texts are bounded as [`check_question`](crate::host::check_question)
    /// tells, the alert names a plugin that does not hold `config`, and a
    /// plugin asks one question at a time, its next once the last's answer
    /// came.
    pub fn ask_text(
        &mut self,
        window: Option<WindowId>,
        message: &str,
        detail: &str,
        text: &str,
    ) -> Result<u64, Error> {
        match self.request(Request::AskText {
            window,
            message: message.to_owned(),
            detail: detail.to_owned(),
            text: text.to_owned(),
        }) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Asks the user a question of `buttons`, the first the default, in an
    /// alert of `message` and `detail` on `window`, or on the focused
    /// window: the question's id, whose answer comes as [`Event::Chosen`].
    /// Its texts and its alert are as [`Cx::ask_text`] tells.
    pub fn ask_choice(
        &mut self,
        window: Option<WindowId>,
        (message, detail): (&str, &str),
        buttons: &[&str],
    ) -> Result<u64, Error> {
        match self.request(Request::AskChoice {
            window,
            message: message.to_owned(),
            detail: detail.to_owned(),
            buttons: buttons.iter().map(|&button| button.to_owned()).collect(),
        }) {
            Response::Asking(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Has `tab`'s window show it, as this call returns.
    pub fn activate_tab(&mut self, tab: TabId) -> Result<(), Error> {
        self.done(Request::ActivateTab(tab))
    }

    /// Gives `pane` its tab's keyboard, as this call returns.
    pub fn focus_pane(&mut self, pane: PaneId) -> Result<(), Error> {
        self.done(Request::FocusPane(pane))
    }

    /// Moves `tab` to `index` of `window`'s tabs, as this call returns.
    pub fn move_tab(&mut self, tab: TabId, window: WindowId, index: usize) -> Result<(), Error> {
        self.done(Request::MoveTab { tab, window, index })
    }

    /// Moves the panes of `tab` beside `pane`, of another tab, at its
    /// `edge`, the tab's layout whole in that half, as this call returns.
    pub fn tab_into_pane(&mut self, tab: TabId, pane: PaneId, edge: Edge) -> Result<(), Error> {
        self.done(Request::TabIntoPane { tab, pane, edge })
    }

    /// Moves `tab` into a window of its own, as this call returns.
    pub fn tab_to_new_window(&mut self, tab: TabId) -> Result<(), Error> {
        self.done(Request::TabToNewWindow { tab, at: None })
    }

    /// Moves `tab` into a window of its own whose content's top left
    /// corner goes at `at` on the screens, or, alone in its window, moves
    /// its window there, as this call returns.
    pub fn tab_to_new_window_at(&mut self, tab: TabId, at: ScreenPoint) -> Result<(), Error> {
        self.done(Request::TabToNewWindow { tab, at: Some(at) })
    }

    /// Moves `pane` into a tab of its own, at `index` of `window`'s tabs,
    /// as this call returns.
    pub fn pane_to_new_tab(
        &mut self,
        pane: PaneId,
        window: WindowId,
        index: usize,
    ) -> Result<(), Error> {
        self.done(Request::PaneToNewTab {
            pane,
            window,
            index,
        })
    }

    /// Moves `pane` into a window of its own, as this call returns.
    pub fn pane_to_new_window(&mut self, pane: PaneId) -> Result<(), Error> {
        self.done(Request::PaneToNewWindow(pane))
    }

    /// The title of `pane`, as its header shows it: its program's, or its
    /// folder and its program, to a plugin that reads the processes.
    pub fn pane_title(&mut self, pane: PaneId) -> Result<Option<String>, Error> {
        match self.request(Request::PaneTitle(pane)) {
            Response::Text(title) => Ok(title),
            other => Err(failed(other)),
        }
    }

    /// The title of `pane` of its parts: its program's name, its program's
    /// own title and its folder, each none where the host knows it not, to
    /// a plugin that reads the processes (`process-read`).
    pub fn pane_label(&mut self, pane: PaneId) -> Result<crate::host::PaneLabel, Error> {
        match self.request(Request::PaneLabel(pane)) {
            Response::PaneLabel(label) => Ok(*label),
            other => Err(failed(other)),
        }
    }

    /// The grid of `pane`, its columns and its rows, as its window last
    /// laid it out.
    pub fn pane_grid(&mut self, pane: PaneId) -> Result<(u16, u16), Error> {
        match self.request(Request::PaneGrid(pane)) {
            Response::Grid { columns, rows } => Ok((columns, rows)),
            other => Err(failed(other)),
        }
    }

    /// Swaps `pane` and `with`, of one tab, each taking the other's room,
    /// as this call returns.
    pub fn swap_panes(&mut self, pane: PaneId, with: PaneId) -> Result<(), Error> {
        self.done(Request::SwapPanes { pane, with })
    }

    /// Moves `edge` of `pane` by `by`, a share of the room of the split
    /// whose divider it is, as this call returns.
    pub fn resize_pane(&mut self, pane: PaneId, edge: Edge, by: f64) -> Result<(), Error> {
        self.done(Request::ResizePane { pane, edge, by })
    }

    /// Gives the split at `path` of `tab`'s layout the first part's share
    /// `ratio`, or its panes' with `None`, as this call returns.
    pub fn set_ratio(
        &mut self,
        tab: TabId,
        path: Vec<Side>,
        ratio: Option<f64>,
    ) -> Result<(), Error> {
        self.done(Request::SetRatio { tab, path, ratio })
    }

    /// Shares each split of `tab`'s layout by its panes again, as this call
    /// returns.
    pub fn equalize(&mut self, tab: TabId) -> Result<(), Error> {
        self.done(Request::Equalize(tab))
    }

    /// Has `pane` take `tab`'s whole room, or ends its zoom with `None`, as
    /// this call returns.
    pub fn zoom(&mut self, tab: TabId, pane: Option<PaneId>) -> Result<(), Error> {
        self.done(Request::Zoom { tab, pane })
    }

    /// Asks for a render of `view`, one of the plugin's, as this call
    /// returns.
    pub fn request_render(&mut self, view: ViewId) -> Result<(), Error> {
        self.done(Request::RequestRender(view))
    }

    /// Sets the text of the field `key` of `view`, as this call returns,
    /// over no keys typed since its `revision`.
    pub fn set_text(
        &mut self,
        view: ViewId,
        key: impl Into<Key>,
        text: &str,
        revision: u64,
    ) -> Result<(), Error> {
        self.done(Request::SetText {
            view,
            key: key.into(),
            text: text.to_owned(),
            revision,
        })
    }

    /// Moves the selection of the list `key` of `view` to `item`, as this
    /// call returns: of a view that the call renders, of the list of its
    /// new tree, as the host shows it.
    pub fn select(&mut self, view: ViewId, key: impl Into<Key>, item: usize) -> Result<(), Error> {
        self.done(Request::Select {
            view,
            key: key.into(),
            item,
        })
    }

    /// Gives the keyboard's focus to the node `key` of `view`, as this call
    /// returns: a field selects all of its text, so that typing replaces
    /// it; of a view that the call renders, a node of its new tree, as the
    /// host shows it.
    pub fn focus_node(&mut self, view: ViewId, key: impl Into<Key>) -> Result<(), Error> {
        self.done(Request::FocusNode {
            view,
            key: key.into(),
        })
    }

    /// Scrolls the nearest scroll area around the node `key` of `view` as
    /// little as shows it, once the view shows it, as this call returns.
    pub fn reveal(&mut self, view: ViewId, key: impl Into<Key>) -> Result<(), Error> {
        self.done(Request::Reveal {
            view,
            key: key.into(),
        })
    }

    /// Opens the panel `id`, as this call returns, which the host then
    /// renders.
    pub fn open_panel(
        &mut self,
        id: impl Into<PanelId>,
        options: PanelOptions,
    ) -> Result<(), Error> {
        self.done(Request::OpenPanel {
            id: id.into(),
            options,
        })
    }

    /// Closes the panel `id`, as this call returns.
    pub fn close_panel(&mut self, id: impl Into<PanelId>) -> Result<(), Error> {
        self.done(Request::ClosePanel(id.into()))
    }

    /// The plugin's config, as a map of its keys: the values of its section
    /// of the config file, `[plugins.<namespace>]`, as its schema checked
    /// them, with the defaults of the keys that it leaves out. As the file
    /// reloads, an [`Event::ConfigChanged`] tells that it changed.
    pub fn config(&mut self) -> Result<Data, Error> {
        self.data(Request::Config)
    }

    /// The plugin's state, as it last kept it with
    /// [`set_state`](Self::set_state), of this run or an earlier one;
    /// [`Data::Nil`] if it kept none.
    pub fn state(&mut self) -> Result<Data, Error> {
        self.data(Request::State)
    }

    /// Keeps `value` as the plugin's state for the app's next runs, as this
    /// call returns: 1 MiB at most as JSON, whose numbers are finite.
    pub fn set_state(&mut self, value: Data) -> Result<(), Error> {
        self.done(Request::SetState(value))
    }

    /// Starts a timer, of the host's time, which fires once `delay` passed,
    /// and again at each `delay` after, if it `repeats`: returns its id,
    /// and its firings come to [`on_event`](Plugin::on_event) as
    /// [`Event::Timer`](crate::message::Event::Timer) events of that id,
    /// which no subscription needs, once however many times it fired since
    /// the plugin last heard of it. The delay goes to the millisecond,
    /// [`LEAST_DELAY`](crate::host::LEAST_DELAY) at least, a day at most;
    /// a plugin has [`MOST_TIMERS`](crate::host::MOST_TIMERS) at most, and
    /// they end as it stops.
    pub fn start_timer(&mut self, delay: std::time::Duration, repeats: bool) -> Result<u64, Error> {
        let delay = u64::try_from(delay.as_millis()).unwrap_or(u64::MAX);
        match self.request(Request::StartTimer { delay, repeats }) {
            Response::Timer(id) => Ok(id),
            other => Err(failed(other)),
        }
    }

    /// Cancels the plugin's timer `timer`, at once: its events come no
    /// more, the one that it owes neither.
    pub fn cancel_timer(&mut self, timer: u64) -> Result<(), Error> {
        self.done(Request::CancelTimer(timer))
    }

    /// Sends `request`, which a plain value answers.
    fn data(&mut self, request: Request) -> Result<Data, Error> {
        match self.request(request) {
            Response::Data(data) => Ok(data),
            other => Err(failed(other)),
        }
    }
}

/// The error of `response`, which failed, or answered another request.
fn failed(response: Response) -> Error {
    match response {
        Response::Failed(error) => error,
        other => Error::new(
            Code::Fault,
            format!("the host answered another request: {other:?}"),
        ),
    }
}
