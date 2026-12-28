//! The menus: the menu bar of the commands, with their keys and the
//! state of their items as the focused pane has it; the context menu at
//! the pointer, and what its commands of a cell do, Look Up and the man
//! page of the selection among them; and the plugins' items of both, each
//! a command of its arguments.

use lokyr_kernel::commands::{Args, Category, Command, Kind, Registry, Value};
use lokyr_kernel::keymap;
use lokyr_kernel::keymap::{Context, Invocation, Keymap, When};
use lokyr_kernel::l10n::{Arg, Texts};
use lokyr_kernel::plugins::MenuEntry;
use lokyr_kernel::plugins::host::{MenuBarItem, MenuPlace};
use lokyr_kernel::workspace::Pane;
use lokyr_pkg_model::is_hidden;
use lokyr_platform_core::{
    ContextMenu, KeyCode, MainMenu, Menu, MenuItem, MenuRole, Platform, Point, Shortcut,
    ShortcutKey, StandardAction, WindowId,
};
use lokyr_pty::Program;
use lokyr_vt_core::terminal as vt;
use lokyr_vt_core::terminal::{SelectionShape, SelectionUnit};

use super::{
    ABOUT, ANNOTATE, APPEARANCES, App, BROADCAST_OFF, BROADCAST_TAB, BROADCAST_WINDOW, BROADCASTS,
    CHECK_UPDATES, CLEAR_HISTORY, CLOSE_TAB, CONTEXT_ONLY, DEFAULT_TERMINAL, DETACH_TMUX,
    DOCK_PANE, EDIT_NOTE, FLOAT_ON_TOP, FLOAT_PANE, IMPORT_THEMES, INSTALL_CLAUDE_CODE,
    INSTALL_HOST, INSTALL_TOOLS, JOIN_BROADCAST, LEAVE_BROADCAST, LOOK_UP, LOOK_UP_TITLE,
    MAN_KEYWORDS, MAN_PAGE, MAN_PAGE_NAME, MAN_SEARCH, MAN_SECTION, NEW_THEME, NEXT_AGENT,
    NEXT_WINDOW, OF_COMPLETIONS, OPEN_THEMES, PERFORMANCE, PLUGINS, PREVIOUS_WINDOW, READ_ONLY,
    REMOVE_HOST, REMOVE_NOTE, REPORT_ISSUE, SEARCH_WEB, SECURE_INPUT, SESSIONS, SETTINGS,
    SETTINGS_TAB, SHOW_COMPLETIONS, SHOW_TIP, SHOW_TMUX_GATEWAY, context, show_selection,
    shown_number,
};
use crate::drawing::Backend;
use crate::mouse;
use crate::window::{NativeMenu, Selecting};

/// The command palette's theme picker, after which the view's menu holds the
/// themes' folder.
const PICK_THEME: &str = "command-palette.theme";

impl<B: Backend> App<B> {
    /// Opens `window`'s context menu at `position`, over the cell there,
    /// once the click has selected, as macOS's Terminal does: the
    /// selection stays when it holds the cell; else the cell's word is
    /// selected, as by a double click, or nothing on a blank cell. Its
    /// items are the commands of a cell, which take its `column` and `row`,
    /// then the clipboard's and the editing's that run without arguments,
    /// then the plugins' items; an item is dimmed where its command's
    /// context does not hold, or where its plugin tells that it would do
    /// nothing.
    pub(super) fn context_menu(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        position: Point,
    ) {
        let Some(pointer) = self.pointer(platform, window, position) else {
            return;
        };
        let Some(state) = self.windows.get_mut(&window) else {
            return;
        };
        let Some(pane) = self.workspace.focused(state.window) else {
            return;
        };
        // Pinned, so that output that scrolls while the menu is open leaves
        // its commands on the clicked text.
        let row = shown_number(pane, pointer.row);
        pane.mark_cell((pointer.col, row));
        // Over an annotated cell, its note's edit and removal; else the
        // selection's annotation, which the alternate screen keeps none of.
        let annotated = pane.annotation_at((pointer.col, row)).is_some();
        let within = pane
            .selection()
            .is_some_and(|selected| selected.contains(pointer.col, pointer.row));
        if !within {
            let grid = pane.grid();
            let spot = mouse::spot(pointer, row, grid.cell_width, grid.columns);
            pane.anchor_selection((spot.col, spot.row));
            let mut selecting = Selecting {
                anchor: spot,
                last: spot,
                shape: SelectionShape::Cells,
                unit: SelectionUnit::Word,
                held: false,
                beyond: 0,
                plain: false,
            };
            show_selection(pane, &mut selecting);
            let blank = pane
                .selection_text()
                .is_none_or(|text| text.trim().is_empty());
            if blank {
                pane.clear_selection();
            }
            state.selecting = (!blank).then_some(selecting);
            platform.request_frame(window);
        }
        let context = context(Some(pane));
        // The cell by its row's number, as the marked cell's run takes it.
        let column = pointer.col;
        // Each item: its id, its command, and the arguments that it runs
        // with.
        let of = |command: &Command| {
            let args = if of_cell(command) {
                cell_args(column, row)
            } else {
                Args::new()
            };
            (command.name.clone(), command.clone(), args)
        };
        let taken = taken(&self.menu_items, |place| place == MenuPlace::PaneContext);
        let edits = |category: Category| -> Vec<(String, Command, Args)> {
            self.commands
                .in_order()
                .filter(|command| {
                    command.category == category
                        && command.params.iter().all(|param| param.default.is_some())
                        && !CONTEXT_ONLY.contains(&command.name.as_str())
                        && command.name != ANNOTATE
                        && command.name != CLEAR_HISTORY
                        && !super::suggestions::takes(&command.name)
                        && command.name != SHOW_COMPLETIONS
                        && !OF_COMPLETIONS.contains(&command.name.as_str())
                        && !taken.contains(&command.name.as_str())
                })
                .map(of)
                .collect()
        };
        // As in Terminal: what opens, the man pages among it, then Look Up
        // and the web's search, then the clipboard's, then the editing's;
        // the plugins' last, a group of each namespace of their commands. A
        // command of a cell that runs without one too, as a command's
        // output, goes with its category's, of the cell.
        let mut groups: Vec<Vec<(String, Command, Args)>> = vec![
            self.commands
                .in_order()
                .filter(|command| {
                    of_cell(command)
                        && !command.params.iter().all(|param| param.default.is_some())
                        && ![EDIT_NOTE, REMOVE_NOTE].contains(&command.name.as_str())
                })
                .chain(self.commands.get(MAN_PAGE))
                .chain(self.commands.get(MAN_SEARCH))
                .map(of)
                .collect(),
            [LOOK_UP, SEARCH_WEB]
                .into_iter()
                .filter_map(|name| self.commands.get(name))
                .map(of)
                .collect(),
            edits(Category::Clipboard),
            edits(Category::Edit),
        ];
        let notes: &[&str] = if annotated {
            &[EDIT_NOTE, REMOVE_NOTE]
        } else {
            &[ANNOTATE]
        };
        groups.push(
            notes
                .iter()
                .filter(|name| !taken.contains(name))
                .filter_map(|name| self.commands.get(name).map(of))
                .collect(),
        );
        // What the pane's program takes: of a window that broadcasts, the
        // pane leaves it, or joins it again; and the pane is read-only, or
        // takes input again.
        let shown = self.windows.get(&window).map(|state| state.window);
        let mut input = Vec::new();
        if let Some(shown) = shown
            && self.workspace.broadcast(shown) != lokyr_kernel::plugins::host::BroadcastTo::Off
        {
            let left = self
                .workspace
                .focused(shown)
                .is_some_and(lokyr_kernel::workspace::Pane::broadcast_left);
            let name = if left {
                JOIN_BROADCAST
            } else {
                LEAVE_BROADCAST
            };
            input.extend(self.commands.get(name).map(of));
        }
        input.extend(self.commands.get(READ_ONLY).map(of));
        groups.push(input);
        // A pane of the splits floats, of a tab of more than one, and a
        // floating one goes into the splits, but a popup, which stays over
        // its tab.
        let placed = shown.and_then(|shown| {
            let pane = self.workspace.focused(shown)?.id();
            let tab_id = self.workspace.tab_of(pane)?;
            let tab = self.workspace.tab(tab_id)?;
            if tab.is_popup(pane) {
                None
            } else if tab.is_floating(pane) {
                Some(DOCK_PANE)
            } else {
                // tmux's panes stay where tmux lays them out.
                (tab.layout().panes().len() > 1 && !self.workspace.is_tmux_tab(tab_id))
                    .then_some(FLOAT_PANE)
            }
        });
        if let Some(name) = placed {
            groups.push(self.commands.get(name).map(of).into_iter().collect());
        }
        // Of a pane that keeps an ssh session, the install on its host,
        // last, after the plugins' items.
        let installs = self.ssh_in(window).is_some();
        let mut last = None;
        for (at, entry) in self.menu_items.iter().enumerate() {
            let Some(command) = self
                .commands
                .get(&entry.invocation.command)
                .filter(|_| entry.place == MenuPlace::PaneContext)
            else {
                continue;
            };
            // Each plugin's items in a group of their own.
            let space = entry.plugin.clone();
            if last.as_ref() != Some(&space) {
                groups.push(Vec::new());
            }
            last = Some(space);
            // An item of a command of a cell, of no arguments of its own,
            // takes the cell too, as the command's own item would.
            let args = if of_cell(command) && entry.invocation.args.is_empty() {
                cell_args(column, row)
            } else {
                entry.invocation.args.clone()
            };
            if let Some(group) = groups.last_mut() {
                group.push((item_id(at), command.clone(), args));
            }
        }
        if installs {
            groups.push(
                [INSTALL_HOST, REMOVE_HOST]
                    .into_iter()
                    .filter_map(|name| self.commands.get(name).map(of))
                    .collect(),
            );
        }
        self.acting = Some(window);
        let dimmed = groups
            .iter()
            .flatten()
            .filter(|(_, command, args)| !self.applies(platform, command, args, &context))
            .map(|(id, ..)| id.clone())
            .collect();
        self.acting = None;
        self.context_window = Some(window);
        // Look Up and the man page name what they take.
        let selection = self.looked_up(window).map(|(text, _)| text);
        let named = |name: &str| {
            let text = selection.as_deref()?;
            let (message, variable) = match name {
                LOOK_UP => ("menu-look-up", "word"),
                MAN_PAGE if man_page(text).is_some() => ("menu-man-page", "page"),
                MAN_SEARCH if man_keywords(text).is_some() => ("menu-man-search", "words"),
                SEARCH_WEB => ("menu-search-web", "text"),
                _ => return None,
            };
            let text = shortened(text, LOOK_UP_TITLE);
            Some(
                self.texts
                    .text_with(message, &[(variable, Arg::Text(&text))]),
            )
        };
        let title = |id: &str, command: &Command| {
            match self.menu_item_entry(id) {
                Some(entry) => entry.title.clone(),
                None => named(&command.name),
            }
            .unwrap_or_else(|| command.title.clone())
        };
        let mut items = Vec::new();
        for group in groups.iter().filter(|group| !group.is_empty()) {
            if !items.is_empty() {
                items.push(MenuItem::Separator);
            }
            items.extend(nested(
                group
                    .iter()
                    .map(|(id, command, _)| {
                        let item = MenuItem::Command {
                            title: title(id, command),
                            command: id.clone(),
                            shortcut: None,
                        };
                        let submenu = self
                            .menu_item_entry(id)
                            .and_then(|entry| entry.submenu.clone());
                        (item, submenu)
                    })
                    .collect(),
            ));
        }
        let items = unique_titles(items);
        // The read-only items ticked of a read-only pane.
        let ticked = if shown
            .and_then(|shown| self.workspace.focused(shown))
            .is_some_and(Pane::read_only)
        {
            let mut ticked = self.read_only_items(|place| *place == MenuPlace::PaneContext);
            ticked.push(READ_ONLY.to_owned());
            ticked
        } else {
            Vec::new()
        };
        let menu = ContextMenu {
            items,
            dimmed,
            ticked,
            pop_up: None,
        };
        platform.show_context_menu(window, position, &menu);
        if let Some(state) = self.windows.get_mut(&window) {
            state.native.push_back(NativeMenu::Window);
        }
    }

    /// Whether `command` would do something with `args` in `context`: its
    /// context holds, and its plugin, if one runs it, tells that it would.
    pub(super) fn applies(
        &mut self,
        platform: &mut dyn Platform,
        command: &Command,
        args: &Args,
        context: &Context,
    ) -> bool {
        let when = command.when.as_deref().map(When::parse);
        if when.is_some_and(|when| when.is_ok_and(|when| !context.holds_when(&when))) {
            return false;
        }
        let looked_up = || self.acting.and_then(|window| self.looked_up(window));
        match command.name.as_str() {
            LOOK_UP | SEARCH_WEB => return looked_up().is_some(),
            MAN_PAGE => return looked_up().is_some_and(|(text, _)| man_page(&text).is_some()),
            MAN_SEARCH => {
                return looked_up().is_some_and(|(text, _)| man_keywords(&text).is_some());
            }
            // The tabs' close closes the settings' window in front.
            CLOSE_TAB if self.settings_in_front(platform) => return true,
            INSTALL_HOST | REMOVE_HOST => return self.host_install_applies(platform),
            DETACH_TMUX => return self.detaches_tmux(platform),
            SHOW_TMUX_GATEWAY => return self.acting_tmux_gateway(platform).is_some(),
            // A selection over another annotation, or too long, takes none.
            ANNOTATE => {
                return self
                    .acting
                    .and_then(|window| self.focused(window))
                    .and_then(|pane| self.workspace.pane(pane))
                    .is_some_and(Pane::selection_annotatable);
            }
            _ => {}
        }
        if !self.plugins.owns(&command.name) {
            return true;
        }
        let applies = self
            .commands
            .check(&command.name, args.clone())
            .and_then(|args| {
                self.with_plugins(platform, |plugins, context| {
                    plugins.applies(&command.name, &args, context)
                })
            });
        applies.unwrap_or_else(|error| {
            eprintln!("lokyr: {error}");
            false
        })
    }

    /// Whether the settings' window of their own is the one in front, or the
    /// one that the commands run in.
    pub(super) fn settings_in_front(&self, platform: &dyn Platform) -> bool {
        self.acting
            .or_else(|| platform.focused_window())
            .is_some_and(|window| self.shows_settings(window))
    }

    /// Whether the platform's `window` is the settings' window of their own.
    pub(super) fn shows_settings(&self, window: WindowId) -> bool {
        self.windows
            .get(&window)
            .is_some_and(|state| self.workspace.settings_window() == Some(state.window))
    }

    /// What Look Up looks up in `window`: the selection's text, of one line,
    /// without the spaces around it, and the cell where that text starts,
    /// in the view; `None` without one.
    fn looked_up(&self, window: WindowId) -> Option<(String, (u16, i64))> {
        let pane = self.workspace.pane(self.focused(window)?)?;
        let (column, row) = pane.selection()?.start;
        let selected = pane.selection_text()?;
        let text = selected.trim();
        if text.is_empty() || text.contains('\n') {
            return None;
        }
        // Each space before the text takes a cell.
        let spaces = selected[..selected.len() - selected.trim_start().len()]
            .chars()
            .count();
        let column = column.saturating_add(u16::try_from(spaces).unwrap_or(u16::MAX));
        Some((text.to_owned(), (column, row)))
    }

    /// Shows the system's definition of the selection of the window that
    /// the commands run in, over the selection's first cell, in the text's
    /// font.
    pub(super) fn look_up(&mut self, platform: &mut dyn Platform) {
        let Some(window) = self.acting.or_else(|| platform.focused_window()) else {
            return;
        };
        let Some((text, (column, row))) = self.looked_up(window) else {
            return;
        };
        let (Some(size), Some(state)) = (platform.window_size(window), self.windows.get(&window))
        else {
            return;
        };
        let Some(pane) = self.workspace.focused(state.window) else {
            return;
        };
        let grid = pane.grid();
        // A selection that starts above the view, or below it, shows at its
        // edge.
        let row = row.clamp(0, i64::from(grid.rows.saturating_sub(1))) as f64;
        let Some(id) = self.workspace.active_pane(state.window) else {
            return;
        };
        let (left, top) = self.pane_origin(window, id, size);
        let baseline = self
            .drawing
            .as_ref()
            .map_or(f64::from(grid.cell_height) * 0.75, |drawing| {
                f64::from(drawing.font.cell().baseline)
            });
        let at = Point {
            x: (f64::from(left) + f64::from(column) * f64::from(grid.cell_width)) / size.scale,
            y: (f64::from(top) + row * f64::from(grid.cell_height) + baseline) / size.scale,
        };
        let points = f64::from(self.font_size.unwrap_or(self.config.font.size.points()));
        let family = self
            .drawing
            .as_ref()
            .map(|drawing| drawing.font.family().to_owned());
        platform.show_definition(
            window,
            &text,
            at,
            family.as_deref().map(|family| (family, points)),
        );
    }

    /// Opens a window whose pane shows the man page that the selection of
    /// the window that the commands run in names, rather than the shell:
    /// `man`, which the user's login shell runs, as their `PATH` finds the
    /// pages of their own programs.
    pub(super) fn open_man_page(&mut self, platform: &mut dyn Platform) {
        let Some(window) = self.acting.or_else(|| platform.focused_window()) else {
            return;
        };
        let Some((text, args)) = self
            .looked_up(window)
            .and_then(|(text, _)| Some((text.clone(), man_page(&text)?)))
        else {
            return;
        };
        let program = man_program(self.man.as_deref(), &args);
        self.open_window_running(platform, &program, Some(format!("man {text}")), None);
    }

    /// Opens a window whose pane lists the man pages that the words of the
    /// selection of the window that the commands run in describe, as
    /// `man -k` finds them, which the user's login shell runs.
    pub(super) fn search_man_pages(&mut self, platform: &mut dyn Platform) {
        let Some(window) = self.acting.or_else(|| platform.focused_window()) else {
            return;
        };
        let Some((words, args)) = self
            .looked_up(window)
            .and_then(|(text, _)| Some((text.clone(), man_keywords(&text)?)))
        else {
            return;
        };
        let mut all = vec!["-k".to_owned(), "--".to_owned()];
        all.extend(args);
        let program = man_program(self.man.as_deref(), &all);
        self.open_window_running(platform, &program, Some(format!("man -k {words}")), None);
    }

    /// Searches the web for the selection of the window that the commands
    /// run in, with the engine of `[links]`, in the browser, without asking,
    /// as the user chose the search.
    pub(super) fn search_web(&mut self, platform: &mut dyn Platform) {
        let Some(window) = self.acting.or_else(|| platform.focused_window()) else {
            return;
        };
        let Some((text, _)) = self.looked_up(window) else {
            return;
        };
        let url = self.config.links.search_engine.url(&text);
        let opened = platform
            .resolve_target(&url)
            .and_then(|target| platform.open(&target));
        if let Err(error) = opened {
            eprintln!("lokyr: the web's search does not open, {error}");
        }
    }

    /// Runs `name`, which `window`'s context menu chose, in its pane, as
    /// though the window had the focus: a command of a cell takes the cell
    /// that the menu opened on, wherever output moved its text, does not run
    /// once its text left the scrollback, and what it selects is the mouse's
    /// selection, as the word that the menu's click selects is. What any
    /// command selects is copied, as `copy-on-select` says, as a drag's is.
    pub(super) fn context_command(
        &mut self,
        platform: &mut dyn Platform,
        window: WindowId,
        name: &str,
    ) {
        let Some(state) = self.windows.get(&window) else {
            return;
        };
        let Some(id) = self.workspace.active_pane(state.window) else {
            return;
        };
        let pane = self.workspace.pane(id);
        // The cell's line and link are read with it, which the command
        // reads, until the mark goes after it.
        let marked = pane
            .filter(|_| self.context_window == Some(window))
            .and_then(Pane::marked_cell);
        let invocation = match self.menu_item(name) {
            // A plugin's item of a command of a cell, of no arguments of its
            // own, takes the cell, as the command's own item does.
            Some(invocation) => match self.commands.get(&invocation.command) {
                Some(command) if of_cell(command) && invocation.args.is_empty() => {
                    marked.map(|(column, row)| Invocation {
                        command: invocation.command.clone(),
                        args: cell_args(column, row),
                    })
                }
                _ => Some(invocation),
            },
            None => match self.commands.get(name) {
                Some(command) if of_cell(command) => marked.map(|(column, row)| Invocation {
                    command: name.to_owned(),
                    args: cell_args(column, row),
                }),
                _ => Some(Invocation {
                    command: name.to_owned(),
                    args: Args::new(),
                }),
            },
        };
        if let Some(invocation) = invocation {
            let command = self.commands.get(&invocation.command);
            let of_cell = command.is_some_and(of_cell);
            // One of a cell that edits may read the pane's text first, and
            // select once it has it.
            let later = of_cell && command.is_some_and(|of| of.category == Category::Edit);
            let selections = |app: &Self| app.workspace.pane(id).map_or(0, Pane::selections);
            let before = selections(self);
            self.acting = Some(window);
            self.workspace.commanded();
            self.run(platform, &invocation.command, invocation.args);
            self.acting = None;
            if selections(self) != before {
                if of_cell {
                    self.take_selection(window);
                }
                self.copy_selected(platform, window);
            } else if later {
                self.menu_selects = Some((window, id, before));
            }
        }
        if let Some(pane) = self.workspace.pane(id) {
            pane.unmark_cell();
        }
    }

    /// Takes what a context menu's choice selected after it was made, if it
    /// did by now, as [`Self::context_command`] takes what a command selects
    /// at once.
    pub(super) fn settle_menu_selection(&mut self, platform: &mut dyn Platform) {
        let Some((window, id, before)) = self.menu_selects else {
            return;
        };
        let shown = self
            .windows
            .get(&window)
            .and_then(|state| self.workspace.focused(state.window))
            .filter(|pane| pane.id() == id);
        let Some(pane) = shown else {
            self.menu_selects = None;
            return;
        };
        if pane.selections() != before {
            self.menu_selects = None;
            self.take_selection(window);
            self.copy_selected(platform, window);
        }
    }

    /// Gives the platform the main menu of the commands and their keys,
    /// in place of the one before, and the windows theirs; the items that
    /// it dimmed are enabled again, until the next frame of the focused
    /// pane settles them.
    pub(super) fn set_menu(&mut self, platform: &mut dyn Platform) {
        self.menu_items = self.plugins.menu_items_in(self.texts.language());
        let menu = main_menu(&self.commands, &self.keymap, &self.texts, &self.menu_items);
        // A read of the plugins' items gives those that the menu bar shows
        // alone, as it leaves out those of the app's titles.
        let shown = menu_commands(&menu.menus);
        self.menu_bar = menu_bar(
            &self.commands,
            &self.keymap,
            &self.menu_items,
            platform.shortcut_writer(),
        )
        .into_iter()
        .filter(|(id, _)| shown.contains(id.as_str()))
        .collect();
        platform.set_main_menu(&menu);
        // The windows' keys follow the keymap's too, and the plugins learn
        // that the keys may be others, as they are.
        self.window_keys(platform);
        self.tell_keys_changed();
        for (command, enabled) in std::mem::take(&mut self.menu_enabled) {
            if !enabled {
                platform.set_command_enabled(&command, true);
            }
        }
        // The cursor guide's item ticked as it shows, the transparency's as
        // the window in front is translucent.
        platform.set_command_checked(super::CURSOR_GUIDE, self.cursor_guide);
        let front = platform.focused_window();
        self.show_opacity(platform, front);
        self.show_broadcast(platform, front);
        self.settle_host_item(platform);
        self.settle_tmux_items(platform);
        self.menu_contexts = menu_contexts(&self.commands, &self.menu_items);
        // The plugins' items of the menu bar ticked as their plugins say,
        // each, as the items' places change with the menu.
        for (at, entry) in self.menu_items.iter().enumerate() {
            if matches!(entry.place, MenuPlace::Bar(_)) {
                platform.set_command_checked(&item_id(at), entry.ticked);
            }
        }
        // The read-only items, of the menu made anew, as they were.
        if let Some(read_only) = self.read_only_ticked.take() {
            self.settle_read_only(platform, read_only);
        }
    }

    /// Tells the plugins that the keys may be others, of a keymap that they
    /// have not heard of.
    pub(super) fn tell_keys_changed(&mut self) {
        if self.keys_told.as_ref() != Some(&self.keymap) {
            self.keys_told = Some(self.keymap.clone());
            self.plugins.post(lokyr_kernel::plugins::Event::KeysChanged);
        }
    }

    /// What the plugins' item of the menus of `id` runs, if `id` names one.
    pub(super) fn menu_item(&self, id: &str) -> Option<Invocation> {
        self.menu_item_entry(id)
            .map(|entry| entry.invocation.clone())
    }

    /// The plugins' item of the menus of `id`, if `id` names one.
    fn menu_item_entry(&self, id: &str) -> Option<&MenuEntry> {
        let at: usize = id.strip_prefix(ITEM)?.parse().ok()?;
        self.menu_items.get(at)
    }

    /// Enables the menus' items of the commands that can run in `context`,
    /// and dims the others, as each command's own context says, Annotate…
    /// of a selection of `pane` that takes an annotation alone, as the
    /// context menu has it: only those whose state changes reach the
    /// platform.
    pub(super) fn settle_menu(
        &mut self,
        platform: &mut dyn Platform,
        context: &Context,
        pane: Option<lokyr_kernel::workspace::PaneId>,
    ) {
        for (command, when) in &self.menu_contexts {
            let enabled = context.holds_when(when)
                && (command != ANNOTATE
                    || pane
                        .and_then(|pane| self.workspace.pane(pane))
                        .is_some_and(Pane::selection_annotatable));
            if self.menu_enabled.get(command) != Some(&enabled) {
                platform.set_command_enabled(command, enabled);
                self.menu_enabled.insert(command.clone(), enabled);
            }
        }
    }
}

/// The palette's list of the agents, which the windows' menu holds beside
/// the next agent.
const SHOW_AGENTS: &str = "command-palette.agents";

/// The palette's sessions' switcher, which the Window menu's Sessions
/// shows first.
const SWITCH_SESSION: &str = "command-palette.sessions";

/// The palette's hosts' picker, which the Shell menu shows first of its
/// hosts' items.
const CONNECT_HOST: &str = "command-palette.hosts";

/// The quick terminal's show and hide, for keys and shortcuts, which the
/// Shell menu leaves out beside its toggle.
const SHOW_QUICK_TERMINAL: &str = "window.show-quick-terminal";
const HIDE_QUICK_TERMINAL: &str = "window.hide-quick-terminal";
/// The arguments of `man` for the page that `text` names: its name, and
/// its section before it when `text` ends with one in brackets, as
/// `ls(1)`, after `--`; `None` for a text that is no page's name, which
/// only letters, digits and `.`, `_`, `+`, `:` and `-` make, not from `-`
/// or `.`, as `man` would take an option, or a path.
pub(super) fn man_page(text: &str) -> Option<Vec<String>> {
    let (name, section) = match text.strip_suffix(')').and_then(|text| text.split_once('(')) {
        Some((name, section)) => (name, Some(section)),
        None => (text, None),
    };
    let named = !name.is_empty()
        && name.len() <= MAN_PAGE_NAME
        && !name.starts_with(['-', '.'])
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || "._+:-".contains(c));
    // A section starts with its number, or `n`, as `3pm` and `n`.
    let sectioned = section.is_none_or(|section| {
        section.len() <= MAN_SECTION
            && section.starts_with(|c: char| c.is_ascii_digit() || c == 'n')
            && section.chars().all(|c| c.is_ascii_alphanumeric())
    });
    (named && sectioned).then(|| {
        let mut args = vec!["--".to_owned()];
        args.extend(section.map(str::to_owned));
        args.push(name.to_owned());
        args
    })
}

/// The words of `text` that the man pages' search takes, each as a page's
/// name is made, of letters, digits and `.`, `_`, `+`, `:` and `-`, not
/// from `-` or `.`, so that a shell takes them without quotes; `None` for a
/// text of another character, or of more than [`MAN_KEYWORDS`] words.
pub(super) fn man_keywords(text: &str) -> Option<Vec<String>> {
    let words: Vec<String> = text.split_whitespace().map(str::to_owned).collect();
    let taken = !words.is_empty()
        && words.len() <= MAN_KEYWORDS
        && words.iter().all(|word| {
            word.len() <= MAN_PAGE_NAME
                && !word.starts_with(['-', '.'])
                && word
                    .chars()
                    .all(|c| c.is_ascii_alphanumeric() || "._+:-".contains(c))
        });
    taken.then_some(words)
}

/// The program that shows the man page of `args`: `man`, the path, or the
/// login shell's `man`, with them in its command, which they need no
/// quotes in, whatever the shell. Its pager is `ul`, which prints the whole
/// page, its bold and its underlined text as the terminal shows them, for
/// the window to keep.
pub(super) fn man_program(man: Option<&std::path::Path>, args: &[String]) -> Program {
    let mut all = vec!["-P".to_owned(), "ul".to_owned()];
    all.extend(args.iter().cloned());
    match man {
        Some(man) => Program::command(man, all),
        None => Program::LoginCommand {
            command: format!("exec man {}", all.join(" ")).into(),
        },
    }
}

/// `text`, shortened to its first `most` characters and `…` when it has
/// more.
pub(super) fn shortened(text: &str, most: usize) -> String {
    match text.char_indices().nth(most) {
        Some((end, _)) => format!("{}…", &text[..end]),
        None => text.to_owned(),
    }
}

/// Whether `command` is one of a cell: it takes the cell's `column` and
/// `row`, whole numbers, and needs no other argument.
pub(super) fn of_cell(command: &Command) -> bool {
    let cell = |name: &str| {
        command
            .params
            .iter()
            .any(|param| param.name == name && param.kind == Kind::Integer)
    };
    cell("column")
        && cell("row")
        && command
            .params
            .iter()
            .all(|param| param.name == "column" || param.name == "row" || param.default.is_some())
}

/// The arguments of a command of a cell for the cell at `column` of the row
/// numbered `row`.
fn cell_args(column: u16, row: i64) -> Args {
    Args::from([
        ("column".to_owned(), Value::Integer(i64::from(column))),
        ("row".to_owned(), Value::Integer(row)),
    ])
}

/// The main menu, of the commands of `commands` that run without arguments,
/// by their categories, in the order of their registrations, each with the
/// keys that `keymap` binds it to: the application's menu, with the system's
/// items to hide it; the shell's, of the windows', the tabs', the panes' and
/// the input's; the edit's, of the clipboard's and the editing's, with the
/// system's palette of emoji and symbols; the view's; the windows', with the
/// system's items; and the help's, which the system gives a search of the
/// menus. A line parts the commands of a category or a namespace from the
/// next. The plugins' items of a category, `plugins_items`, come after its
/// commands, a group of their own. Its titles are `texts`'.
pub(super) fn main_menu(
    commands: &Registry,
    keymap: &Keymap,
    texts: &Texts,
    plugins_items: &[MenuEntry],
) -> MainMenu {
    let taken = taken(plugins_items, |place| matches!(place, MenuPlace::Bar(_)));
    let items = |categories: &[Category]| {
        let mut shown: Vec<Shown> = commands
            .in_order()
            .filter(|command| {
                categories.contains(&command.category)
                    && command.params.iter().all(|param| param.default.is_some())
                    && APPEARANCES.iter().all(|(name, ..)| *name != command.name)
                    && command.name != PERFORMANCE
                    && command.name != OPEN_THEMES
                    && command.name != NEW_THEME
                    && command.name != IMPORT_THEMES
                    && command.name != FLOAT_ON_TOP
                    && command.name != super::CURSOR_GUIDE
                    && command.name != super::OPACITY
                    && command.name != NEXT_AGENT
                    && command.name != SHOW_AGENTS
                    && command.name != SWITCH_SESSION
                    && command.name != SHOW_QUICK_TERMINAL
                    && command.name != HIDE_QUICK_TERMINAL
                    && command.name != NEXT_WINDOW
                    && command.name != PREVIOUS_WINDOW
                    && !SESSIONS.contains(&command.name.as_str())
                    && !BROADCASTS.contains(&command.name.as_str())
                    && command.name != DETACH_TMUX
                    && command.name != SHOW_TMUX_GATEWAY
                    && command.name != LEAVE_BROADCAST
                    && command.name != JOIN_BROADCAST
                    && command.name != READ_ONLY
                    && command.name != FLOAT_PANE
                    && command.name != DOCK_PANE
                    && command.name != CONNECT_HOST
                    && command.name != INSTALL_HOST
                    && command.name != REMOVE_HOST
                    && command.name != CLEAR_HISTORY
                    && !super::suggestions::takes(&command.name)
                    && !OF_COMPLETIONS.contains(&command.name.as_str())
                    && !CONTEXT_ONLY.contains(&command.name.as_str())
                    && !taken.contains(&command.name.as_str())
            })
            .map(|command| Shown {
                group: (command.category, family(&command.name), false),
                title: command.title.clone(),
                id: command.name.clone(),
                shortcut: keymap.shortcut(&command.name).and_then(shortcut),
                submenu: None,
            })
            .collect();
        // By the menu's categories, each of its commands in the order of
        // their registrations, as a plugin's that registers after the
        // others.
        shown.sort_by_key(|item| {
            categories
                .iter()
                .position(|category| *category == item.group.0)
        });
        // Annotate… last of the editing's that act on the pane, after the
        // selection's, whose plugin registers after the app.
        if let Some(at) = shown.iter().position(|item| item.id == ANNOTATE) {
            let annotate = shown.remove(at);
            let after = shown
                .iter()
                .rposition(|item| item.group == annotate.group)
                .map_or(at, |last| last + 1);
            shown.insert(after, annotate);
        }
        for (at, entry) in plugins_items.iter().enumerate() {
            let MenuPlace::Bar(category) = entry.place else {
                continue;
            };
            let Some(command) = commands
                .get(&entry.invocation.command)
                .filter(|_| categories.contains(&category))
            else {
                continue;
            };
            let after = shown
                .iter()
                .rposition(|shown| shown.group.0 == category)
                .map_or(shown.len(), |last| last + 1);
            let Invocation {
                command: name,
                args,
            } = &entry.invocation;
            shown.insert(
                after,
                Shown {
                    group: (category, entry.plugin.clone(), true),
                    title: entry.title.clone().unwrap_or_else(|| command.title.clone()),
                    id: item_id(at),
                    shortcut: keymap.shortcut_with(name, args).and_then(shortcut),
                    submenu: entry.submenu.clone(),
                },
            );
        }
        command_items(shown)
    };
    // The appearances, in a menu of their own, by their short titles.
    let appearances = APPEARANCES
        .into_iter()
        .filter(|(name, ..)| commands.get(name).is_some())
        .map(|(name, _, title)| MenuItem::Command {
            title: texts.text(&format!("menu-{title}")),
            command: name.to_owned(),
            shortcut: keymap.shortcut(name).and_then(shortcut),
        })
        .collect();
    let mut view = items(&[Category::View]);
    // The cursor guide and the window's transparency, a group of their own
    // after the view's scrolls and jumps, before the palette where it is
    // there.
    let shows: Vec<MenuItem> = [super::CURSOR_GUIDE, super::OPACITY]
        .into_iter()
        .filter_map(|name| {
            commands.get(name).map(|command| MenuItem::Command {
                title: command.title.clone(),
                command: name.to_owned(),
                shortcut: keymap.shortcut(name).and_then(shortcut),
            })
        })
        .collect();
    if !shows.is_empty() {
        let palette = view.iter().position(
            |item| matches!(item, MenuItem::Command { command, .. } if command == "command-palette.open"),
        );
        match palette {
            Some(at) => view
                .splice(at..at, shows.into_iter().chain([MenuItem::Separator]))
                .for_each(drop),
            None => {
                if !view.is_empty() {
                    view.push(MenuItem::Separator);
                }
                view.extend(shows);
            }
        }
    }
    // A new theme of the one in force, themes imported and the themes'
    // folder right after the palette's theme picker, where the palette is
    // there; else after the view's other commands.
    let themes: Vec<MenuItem> = [NEW_THEME, IMPORT_THEMES, OPEN_THEMES]
        .into_iter()
        .filter_map(|name| {
            commands.get(name).map(|command| MenuItem::Command {
                title: command.title.clone(),
                command: name.to_owned(),
                shortcut: keymap.shortcut(name).and_then(shortcut),
            })
        })
        .collect();
    if !themes.is_empty() {
        let picker = view.iter().position(
            |item| matches!(item, MenuItem::Command { command, .. } if command == PICK_THEME),
        );
        match picker {
            Some(at) => {
                let after = at + 1;
                view.splice(after..after, themes);
            }
            None => {
                if !view.is_empty() {
                    view.push(MenuItem::Separator);
                }
                view.extend(themes);
            }
        }
    }
    if !view.is_empty() {
        view.push(MenuItem::Separator);
    }
    view.push(MenuItem::Submenu(Menu {
        title: texts.text("menu-appearance"),
        items: appearances,
        role: None,
    }));
    // The performance's panel, a tool to see how Lokyr does, last.
    if let Some(command) = commands.get(PERFORMANCE) {
        view.push(MenuItem::Separator);
        view.push(MenuItem::Command {
            title: command.title.clone(),
            command: PERFORMANCE.to_owned(),
            shortcut: keymap.shortcut(PERFORMANCE).and_then(shortcut),
        });
    }
    let standard = |key: &str, action, shortcut: Option<Shortcut>| MenuItem::Standard {
        title: texts.text(key),
        action,
        shortcut,
    };
    let cmd = |key: char, alt: bool| Shortcut {
        key: ShortcutKey::Char(key),
        command: true,
        shift: false,
        alt,
        control: false,
    };
    let menu = |key: &str, items, role| Menu {
        title: texts.text(key),
        items,
        role,
    };
    // The system's palette of emoji and symbols last, of its key on the
    // Mac, as AppKit adds it to the Edit menus of its own items.
    let mut edit = items(&[Category::Clipboard, Category::Edit, Category::Find]);
    if !edit.is_empty() {
        edit.push(MenuItem::Separator);
    }
    edit.push(standard(
        "menu-emoji-symbols",
        StandardAction::CharacterPalette,
        Some(Shortcut {
            key: ShortcutKey::Char(' '),
            command: true,
            shift: false,
            alt: false,
            control: true,
        }),
    ));
    // About and Check for Updates… first, where macOS's apps have them,
    // then Settings, the settings' window, the plugins, Secure Keyboard
    // Entry, the default terminal and the command line tools, in that
    // order, then the system's items.
    let of = |item: &MenuItem, names: &[&str]| matches!(item, MenuItem::Command { command, .. } if names.contains(&command.as_str()));
    let first = |item: &MenuItem| {
        of(
            item,
            &[
                ABOUT,
                CHECK_UPDATES,
                SETTINGS,
                SETTINGS_TAB,
                PLUGINS,
                SECURE_INPUT,
                DEFAULT_TERMINAL,
                INSTALL_TOOLS,
                INSTALL_CLAUDE_CODE,
            ],
        )
    };
    let mut application = Vec::new();
    for group in [
        &[ABOUT, CHECK_UPDATES][..],
        &[
            SETTINGS,
            SETTINGS_TAB,
            PLUGINS,
            SECURE_INPUT,
            DEFAULT_TERMINAL,
            INSTALL_TOOLS,
            INSTALL_CLAUDE_CODE,
        ],
    ] {
        let mut group_items: Vec<MenuItem> = items(&[Category::App])
            .into_iter()
            .filter(|item| of(item, group))
            .collect();
        group_items.sort_by_key(|item| match item {
            MenuItem::Command { command, .. } => group.iter().position(|name| name == command),
            _ => None,
        });
        let group = group_items;
        if !group.is_empty() {
            application.extend(group);
            application.push(MenuItem::Separator);
        }
    }
    application.extend([
        standard("menu-hide", StandardAction::Hide, Some(cmd('h', false))),
        standard(
            "menu-hide-others",
            StandardAction::HideOthers,
            Some(cmd('h', true)),
        ),
        standard("menu-show-all", StandardAction::ShowAll, None),
    ]);
    let app_commands: Vec<MenuItem> = items(&[Category::App])
        .into_iter()
        .filter(|item| !first(item) && !of(item, &[SHOW_TIP, REPORT_ISSUE]))
        .collect();
    // Show a Tip and Report an Issue… in the help's menu, whose search the
    // system gives.
    let help: Vec<MenuItem> = [SHOW_TIP, REPORT_ISSUE]
        .into_iter()
        .flat_map(|name| {
            items(&[Category::App])
                .into_iter()
                .filter(move |item| of(item, &[name]))
        })
        .collect();
    if !app_commands.is_empty() {
        application.push(MenuItem::Separator);
        application.extend(app_commands);
    }
    // The Window menu's Sessions, of the sessions' commands, then a line.
    let session_items: Vec<MenuItem> = std::iter::once(SWITCH_SESSION)
        .chain(SESSIONS)
        .filter_map(|name| {
            commands.get(name).map(|command| MenuItem::Command {
                title: command.title.clone(),
                command: name.to_owned(),
                shortcut: keymap.shortcut(name).and_then(shortcut),
            })
        })
        .collect();
    let sessions: Vec<MenuItem> = if session_items.is_empty() {
        Vec::new()
    } else {
        vec![
            MenuItem::Submenu(Menu {
                title: texts.text("menu-sessions"),
                items: session_items,
                role: None,
            }),
            MenuItem::Separator,
        ]
    };
    // The Shell menu's Broadcast Input, of where the typed input goes, by
    // short titles, after a line.
    let broadcast_items: Vec<MenuItem> = [
        (BROADCAST_OFF, "menu-broadcast-off"),
        (BROADCAST_TAB, "menu-broadcast-tab"),
        (BROADCAST_WINDOW, "menu-broadcast-window"),
    ]
    .into_iter()
    .filter(|(name, _)| commands.get(name).is_some())
    .map(|(name, title)| MenuItem::Command {
        title: texts.text(title),
        command: name.to_owned(),
        shortcut: keymap.shortcut(name).and_then(shortcut),
    })
    .collect();
    let mut shell = items(&[
        Category::Windows,
        Category::Tabs,
        Category::Panes,
        Category::Input,
    ]);
    let broadcasts = !broadcast_items.is_empty();
    if broadcasts {
        shell.push(MenuItem::Separator);
        shell.push(MenuItem::Submenu(Menu {
            title: texts.text("menu-broadcast"),
            items: broadcast_items,
            role: None,
        }));
    }
    // The Shell menu's tmux, of a window of tmux's windows, by short
    // titles, after the broadcast.
    let tmux_items: Vec<MenuItem> = [
        (DETACH_TMUX, "menu-tmux-detach"),
        (SHOW_TMUX_GATEWAY, "menu-tmux-gateway"),
    ]
    .into_iter()
    .filter(|(name, _)| commands.get(name).is_some())
    .map(|(name, title)| MenuItem::Command {
        title: texts.text(title),
        command: name.to_owned(),
        shortcut: keymap.shortcut(name).and_then(shortcut),
    })
    .collect();
    if !tmux_items.is_empty() {
        if !broadcasts {
            shell.push(MenuItem::Separator);
        }
        shell.push(MenuItem::Submenu(Menu {
            title: texts.text("menu-tmux"),
            items: tmux_items,
            role: None,
        }));
    }
    // The hosts' picker, the install on an ssh session's host and its
    // removal last, after a line.
    let hosts: Vec<MenuItem> = [CONNECT_HOST, INSTALL_HOST, REMOVE_HOST]
        .into_iter()
        .filter_map(|name| {
            let command = commands.get(name)?;
            Some(MenuItem::Command {
                title: command.title.clone(),
                command: name.to_owned(),
                shortcut: keymap.shortcut(name).and_then(shortcut),
            })
        })
        .collect();
    if !hosts.is_empty() {
        shell.push(MenuItem::Separator);
        shell.extend(hosts);
    }
    let mut main = MainMenu {
        menus: vec![
            Menu {
                title: "Lokyr".to_owned(),
                items: application,
                role: None,
            },
            menu("menu-shell", shell, None),
            menu("menu-edit", edit, None),
            menu("menu-view", view, None),
            menu(
                "menu-window",
                vec![
                    standard(
                        "menu-minimize",
                        StandardAction::Minimize,
                        Some(cmd('m', false)),
                    ),
                    standard("menu-zoom", StandardAction::Zoom, None),
                ]
                .into_iter()
                // Cycle Through Windows, as macOS's apps have it.
                .chain(commands.get(NEXT_WINDOW).map(|command| MenuItem::Command {
                    title: command.title.clone(),
                    command: NEXT_WINDOW.to_owned(),
                    shortcut: keymap.shortcut(NEXT_WINDOW).and_then(shortcut),
                }))
                .chain([MenuItem::Separator])
                // The sessions, in a menu of their own.
                .chain(sessions)
                // Float on Top, and the agents, in the windows' menu.
                .chain(
                    [FLOAT_ON_TOP, NEXT_AGENT, SHOW_AGENTS]
                        .into_iter()
                        .filter_map(|name| {
                            commands.get(name).map(|command| MenuItem::Command {
                                title: command.title.clone(),
                                command: name.to_owned(),
                                shortcut: keymap.shortcut(name).and_then(shortcut),
                            })
                        }),
                )
                .chain(commands.get(FLOAT_ON_TOP).map(|_| MenuItem::Separator))
                .chain([standard(
                    "menu-bring-all-to-front",
                    StandardAction::BringAllToFront,
                    None,
                )])
                .collect(),
                Some(MenuRole::Window),
            ),
            menu("menu-help", help, Some(MenuRole::Help)),
        ],
    };
    for menu in &mut main.menus {
        menu.items = unique_titles(std::mem::take(&mut menu.items));
    }
    main
}

/// A menu item's title as the user reads it: of no case, nor the dots of
/// an item that asks more, nor the characters that show nothing, its
/// full-width letters and the letters of Cyrillic and Greek that look as
/// Latin ones read as those, so that a plugin's title that only looks as
/// one of the app's is taken for it.
fn read_as_shown(title: &str) -> String {
    title
        .trim()
        .trim_end_matches('…')
        .trim_end_matches("...")
        .trim()
        .chars()
        .filter(|&c| !c.is_control() && !is_hidden(c))
        .map(as_latin)
        .flat_map(char::to_lowercase)
        .collect()
}

/// The Latin letter that `c` looks as, of the full-width forms and of
/// Cyrillic's and Greek's letters that look as Latin ones; `c` itself
/// otherwise.
fn as_latin(c: char) -> char {
    match c {
        '\u{FF01}'..='\u{FF5E}' => char::from_u32(u32::from(c) - 0xFEE0).unwrap_or(c),
        'а' | 'α' => 'a',
        'А' | 'Α' => 'A',
        'В' | 'Β' => 'B',
        'с' | 'ϲ' => 'c',
        'С' | 'Ϲ' => 'C',
        'ԁ' => 'd',
        'е' => 'e',
        'Е' | 'Ε' => 'E',
        'Н' | 'Η' => 'H',
        'і' | 'ι' => 'i',
        'І' | 'Ι' => 'I',
        'ј' => 'j',
        'Ј' => 'J',
        'К' | 'Κ' => 'K',
        'М' | 'Μ' => 'M',
        'Ν' => 'N',
        'о' | 'ο' => 'o',
        'О' | 'Ο' => 'O',
        'р' | 'ρ' => 'p',
        'Р' | 'Ρ' => 'P',
        'ԛ' => 'q',
        'ѕ' => 's',
        'Ѕ' => 'S',
        'Т' | 'Τ' => 'T',
        'ν' => 'v',
        'ԝ' => 'w',
        'х' | 'χ' => 'x',
        'Х' | 'Χ' => 'X',
        'у' | 'γ' => 'y',
        'У' | 'Υ' => 'Y',
        'Ζ' => 'Z',
        _ => c,
    }
}

/// `items`, a menu's, but the plugins' items and submenus whose titles are
/// those of the app's items of the menu, as a plugin's "Copy" in the Edit
/// menu, which the user would take for the app's; the lines that parted
/// them go too.
pub(super) fn unique_titles(items: Vec<MenuItem>) -> Vec<MenuItem> {
    let read = |title: &str| read_as_shown(title);
    let of_items = |item: &MenuItem| matches!(item, MenuItem::Command { command, .. } if command.starts_with(ITEM));
    // A plugin's item, or its submenu, of its items alone.
    let of_plugin = |item: &MenuItem| match item {
        MenuItem::Submenu(menu) => !menu.items.is_empty() && menu.items.iter().all(of_items),
        item => of_items(item),
    };
    let title_of = |item: &MenuItem| match item {
        MenuItem::Command { title, .. } | MenuItem::Standard { title, .. } => Some(read(title)),
        MenuItem::Submenu(menu) => Some(read(&menu.title)),
        MenuItem::Separator => None,
    };
    let apps: Vec<String> = items
        .iter()
        .filter(|item| !of_plugin(item))
        .filter_map(title_of)
        .collect();
    let mut kept: Vec<MenuItem> = Vec::with_capacity(items.len());
    for item in items {
        if of_plugin(&item)
            && let Some(title) = title_of(&item)
            && apps.contains(&title)
        {
            eprintln!(
                "lokyr: a plugin's menu item “{title}” is left out, as an item of the app's has its title"
            );
            continue;
        }
        // A plugin's title of its catalogs that hides what it says.
        let hides = |title: &str| title.chars().any(|c| c.is_control() || is_hidden(c));
        let shown = match &item {
            MenuItem::Command { title, .. } => Some(title.as_str()),
            MenuItem::Submenu(menu) => Some(menu.title.as_str()),
            _ => None,
        };
        if of_plugin(&item) && shown.is_some_and(hides) {
            eprintln!("lokyr: a plugin's menu item is left out, as its title hides characters");
            continue;
        }
        // No line first, after another, nor last.
        let line = matches!(item, MenuItem::Separator);
        if line
            && kept
                .last()
                .is_none_or(|last| matches!(last, MenuItem::Separator))
        {
            continue;
        }
        kept.push(item);
    }
    if kept
        .last()
        .is_some_and(|last| matches!(last, MenuItem::Separator))
    {
        kept.pop();
    }
    kept
}

/// An item of the menu bar, of a command or of a plugin's item: its group,
/// of its category, its command's namespace or the plugin that adds the
/// item, and whether a plugin's item makes it, its title, its id, its keys
/// and the title of the submenu that it goes into.
struct Shown {
    group: (Category, String, bool),
    title: String,
    id: String,
    shortcut: Option<Shortcut>,
    submenu: Option<String>,
}

/// The items of `shown`, in their order, each group's of a submenu
/// gathered into it: a line parts a group from the next.
fn command_items(shown: Vec<Shown>) -> Vec<MenuItem> {
    let mut items = Vec::new();
    let mut run = Vec::new();
    let mut group = None;
    for shown in shown {
        if group.as_ref().is_some_and(|group| *group != shown.group) {
            items.extend(nested(std::mem::take(&mut run)));
            items.push(MenuItem::Separator);
        }
        group = Some(shown.group);
        let item = MenuItem::Command {
            title: shown.title,
            command: shown.id,
            shortcut: shown.shortcut,
        };
        run.push((item, shown.submenu));
    }
    items.extend(nested(run));
    items
}

/// `items`, each of the title of the submenu that it goes into, if one:
/// those of a submenu gathered into it, in their order, the submenu where
/// the first of them is.
fn nested(items: Vec<(MenuItem, Option<String>)>) -> Vec<MenuItem> {
    let mut nested: Vec<MenuItem> = Vec::with_capacity(items.len());
    // Each submenu's title, and its place in `nested`.
    let mut submenus: Vec<(String, usize)> = Vec::new();
    for (item, submenu) in items {
        let Some(title) = submenu else {
            nested.push(item);
            continue;
        };
        match submenus.iter().find(|(kept, _)| *kept == title) {
            Some(&(_, at)) => {
                if let Some(MenuItem::Submenu(menu)) = nested.get_mut(at) {
                    menu.items.push(item);
                }
            }
            None => {
                submenus.push((title.clone(), nested.len()));
                nested.push(MenuItem::Submenu(Menu {
                    title,
                    items: vec![item],
                    role: None,
                }));
            }
        }
    }
    nested
}

/// The commands that the plugins' items of `items` of a place that `of`
/// takes run of no arguments, each of its own plugin's: their items take
/// the commands' own places in those menus, as a plugin's own item of a
/// submenu, ticked.
fn taken(items: &[MenuEntry], of: impl Fn(MenuPlace) -> bool) -> Vec<&str> {
    items
        .iter()
        .filter(|entry| entry.own && entry.invocation.args.is_empty() && of(entry.place))
        .map(|entry| entry.invocation.command.as_str())
        .collect()
}

/// The namespace of the command `name`, before its `.`.
fn namespace(name: &str) -> String {
    name.split('.').next().unwrap_or_default().to_owned()
}

/// The `tabs` plugin's commands of the tabs' groups, which the menus part
/// from its commands of the tabs.
const TAB_GROUPS: [&str; 7] = [
    "tabs.new-group",
    "tabs.add-to-group",
    "tabs.remove-from-group",
    "tabs.rename-group",
    "tabs.set-group-color",
    "tabs.fold-group",
    "tabs.ungroup",
];

/// The `search` plugin's Find in All Tabs, which the menus part from its
/// find bar's commands.
const FIND_ALL: &str = "search.find-all";

/// The family of the command `name` in the menus, a line between one and
/// the next: its namespace, or the tabs' groups and Find in All Tabs of
/// their own, a name of a `.` that no namespace has.
fn family(name: &str) -> String {
    if TAB_GROUPS.contains(&name) {
        "tabs.groups".to_owned()
    } else if name == FIND_ALL {
        "search.all".to_owned()
    } else {
        namespace(name)
    }
}

/// The prefix of the ids of the plugins' items of the menus, which no
/// command's name has, as a name has no `:`.
const ITEM: &str = "menu-item:";

/// The id of the plugins' item of the menus at `at` of their list, which
/// the platform gives back as it is chosen.
pub(super) fn item_id(at: usize) -> String {
    format!("{ITEM}{at}")
}

/// The commands of the items of `menus` and of their submenus.
fn menu_commands(menus: &[Menu]) -> std::collections::BTreeSet<&str> {
    let mut found = std::collections::BTreeSet::new();
    let mut left: Vec<&Menu> = menus.iter().collect();
    while let Some(menu) = left.pop() {
        for item in &menu.items {
            match item {
                MenuItem::Command { command, .. } => {
                    found.insert(command.as_str());
                }
                MenuItem::Submenu(submenu) => left.push(submenu),
                MenuItem::Standard { .. } | MenuItem::Separator => {}
            }
        }
    }
    found
}

/// The plugins' items of the menu bar, as a read of them tells, each of its
/// menu item's id: its title, its own or its command's, and its keys as
/// `writer` writes them, as the menu bar shows them; enabled, until the
/// read takes each one's state of the menus.
fn menu_bar(
    commands: &Registry,
    keymap: &Keymap,
    items: &[MenuEntry],
    writer: fn(Shortcut) -> String,
) -> Vec<(String, MenuBarItem)> {
    items
        .iter()
        .enumerate()
        .filter_map(|(at, entry)| {
            let MenuPlace::Bar(menu) = entry.place else {
                return None;
            };
            let Invocation { command, args } = &entry.invocation;
            let registered = commands.get(command)?;
            Some((
                item_id(at),
                MenuBarItem {
                    command: command.clone(),
                    args: args.clone(),
                    title: entry
                        .title
                        .clone()
                        .unwrap_or_else(|| registered.title.clone()),
                    submenu: entry.submenu.clone(),
                    menu,
                    keys: keymap
                        .shortcut_with(command, args)
                        .and_then(shortcut)
                        .map(writer),
                    enabled: true,
                    ticked: entry.ticked,
                    plugin: entry.plugin.clone(),
                },
            ))
        })
        .collect()
}

/// The contexts in which the commands of `commands` that tell one can run,
/// and the plugins' items of `items` of their commands, as the menus
/// enable their items.
pub(super) fn menu_contexts(commands: &Registry, items: &[MenuEntry]) -> Vec<(String, When)> {
    let when = |name: &str| When::parse(commands.get(name)?.when.as_deref()?).ok();
    commands
        .in_order()
        .filter_map(|command| Some((command.name.clone(), when(&command.name)?)))
        .chain(
            items
                .iter()
                .enumerate()
                .filter_map(|(at, item)| Some((item_id(at), when(&item.invocation.command)?))),
        )
        .collect()
}

/// The keys of `combo` as a menu's item shows them: a key that types a
/// character, or a named one, with its modifiers.
pub(super) fn shortcut(combo: keymap::Combo) -> Option<Shortcut> {
    use keymap::{Named, Press};
    let key = match combo.press {
        Press::Char(character) => ShortcutKey::Char(character),
        Press::Named(named) => ShortcutKey::Code(match named {
            Named::Enter => KeyCode::Enter,
            Named::Tab => KeyCode::Tab,
            Named::Backspace => KeyCode::Backspace,
            Named::Escape => KeyCode::Escape,
            Named::Space => KeyCode::Space,
            Named::Delete => KeyCode::Delete,
            Named::Insert => KeyCode::Insert,
            Named::Home => KeyCode::Home,
            Named::End => KeyCode::End,
            Named::PageUp => KeyCode::PageUp,
            Named::PageDown => KeyCode::PageDown,
            Named::Up => KeyCode::ArrowUp,
            Named::Down => KeyCode::ArrowDown,
            Named::Left => KeyCode::ArrowLeft,
            Named::Right => KeyCode::ArrowRight,
            Named::F(n) => KeyCode::F(n),
        }),
        Press::Wheel(_) | Press::Click | Press::QuadrupleClick | Press::ForceClick => return None,
    };
    Some(Shortcut {
        key,
        command: combo.mods.cmd,
        shift: combo.mods.shift,
        alt: combo.mods.alt,
        control: combo.mods.ctrl,
    })
}

/// The context of a read-only pane with the keyboard, which the commands
/// that write to its program leave out.
pub(super) const READ_ONLY_CONTEXT: &str = "pane.read-only";

/// The context in which the menus' commands run, of a pane whose frame
/// shows `snapshot`: the pane has the focus, and may show the alternate
/// screen and a selection, and be read-only, `read_only`.
pub(super) fn menu_context(snapshot: &vt::Snapshot, read_only: bool) -> Context {
    let mut names = vec!["pane.focused"];
    if read_only {
        names.push(READ_ONLY_CONTEXT);
    }
    if snapshot.alternate_screen() {
        names.push("alternate-screen");
    }
    if snapshot.selection().is_some() {
        names.push("selection");
    }
    Context::new(names)
}
