-- lokyr.d.luau: the types of Lokyr's plugin API, for Luau's type checker.
-- Made by `cargo xtask luau-types` of plugin-sdk's types: change those, not
-- this file.
--
-- A call of `cx` answers with its value, `true` of a write, or `nil`, the
-- error's message and its code, whose hundreds tell its category: 1xx
-- usage, 2xx failure, 3xx security, 4xx fault.

-- A plain value, as an event's, a state's or a config's.
export type Data = nil | boolean | number | string | { Data } | { [string]: Data }

-- A command's argument, and its arguments by their names.
export type Value = string | number | boolean
export type Args = { [string]: Value }

-- A capability, as a manifest writes it: "pty-write", or "net:example.com".
export type Capability = string

-- A failed call's error: its message, then its code.
export type Error = string

export type Cx = {
    register_command: (command: Command) -> (true?, string?, number?),
    bind: (binding: Binding) -> (true?, string?, number?),
    unbind: (text: string) -> (true?, string?, number?),
    subscribe: (names: { string }) -> (true?, string?, number?),
    emit: (name: string, schema: string, value: Data) -> (true?, string?, number?),
    commands: () -> ({ CommandInfo }?, string?, number?),
    menu_bar_items: () -> ({ MenuBarItem }?, string?, number?),
    themes: () -> (Themes?, string?, number?),
    theme_tokens: (value: string?) -> (ThemeTokens?, string?, number?),
    preview_theme: (name: string?) -> (true?, string?, number?),
    set_theme: (variant: ThemeVariant, name: string) -> (true?, string?, number?),
    copy_theme: (text: string) -> (number?, string?, number?),
    new_theme: (value: ThemeVariant) -> (number?, string?, number?),
    convert_theme: (text: string) -> (number?, string?, number?),
    rename_theme: (text: string) -> (number?, string?, number?),
    preview_theme_value: (theme: string, name: string, value: string?) -> (true?, string?, number?),
    show_color_panel: (color: string, alpha: boolean) -> (true?, string?, number?),
    close_color_panel: () -> (true?, string?, number?),
    set_theme_value: (theme: string, name: string, value: string?) -> (true?, string?, number?),
    fonts: () -> (Fonts?, string?, number?),
    day: () -> (number?, string?, number?),
    now: () -> (LocalTime?, string?, number?),
    notice_shows: () -> (boolean?, string?, number?),
    keeps_state: () -> (boolean?, string?, number?),
    temp_file: (name: string, bytes: string | buffer) -> (string?, string?, number?),
    git_branch: (folder: string) -> (string?, string?, number?),
    agents: () -> ({ AgentInfo }?, string?, number?),
    session_folders: () -> (SessionFolders?, string?, number?),
    tailnet_hosts: () -> (Tailnet?, string?, number?),
    ssh_hosts: () -> ({ string }?, string?, number?),
    plugins: () -> ({ PluginInfo }?, string?, number?),
    settings: () -> (Settings?, string?, number?),
    font_styles: (text: string) -> ({ string }?, string?, number?),
    set_plugin_enabled: (plugin: string, enabled: boolean) -> (true?, string?, number?),
    set_setting: (section: string, plugin: string?, key: string, value: Data?) -> (true?, string?, number?),
    preview_font: (family: string?) -> (true?, string?, number?),
    preview_font_style: (face: FontFace, style: string) -> (true?, string?, number?),
    set_font: (family: string) -> (true?, string?, number?),
    add_menu_item: (item: MenuItem) -> (true?, string?, number?),
    run_command: (name: string, args: { [string]: Value }?) -> (true?, string?, number?),
    clipboard_text: () -> (string?, string?, number?),
    set_clipboard_text: (text: string) -> (true?, string?, number?),
    set_clipboard_image: (png: string | buffer) -> (true?, string?, number?),
    keep_awake: (awake: Awake) -> (true?, string?, number?),
    save_file: (window: WindowId?, name: string, bytes: string | buffer) -> (number?, string?, number?),
    choose_folder: (window: WindowId?, start: string?) -> (number?, string?, number?),
    choose_file: (window: WindowId?, start: string?, extensions: { string }) -> (number?, string?, number?),
    notify: (text: string, level: NoticeLevel?, title: string?) -> (true?, string?, number?),
    packages: (call: Packages) -> (number?, string?, number?),
    show_page: (page: string) -> (true?, string?, number?),
    cancel_packages: (job: number) -> (true?, string?, number?),
    answer_automation: (id: number, answer: AutomationAnswer) -> (true?, string?, number?),
    focused_window: () -> (WindowId?, string?, number?),
    focused_pane: () -> (PaneId?, string?, number?),
    selection_text: (pane: PaneId) -> (string?, string?, number?),
    line_text: (pane: PaneId, row: number, reach: number) -> (LineText?, string?, number?),
    link_at: (pane: PaneId, column: number, row: number) -> (string?, string?, number?),
    working_directory: (pane: PaneId) -> (string?, string?, number?),
    read_lines: (pane: PaneId, first: number, count: number) -> (number?, string?, number?),
    search: (pane: PaneId, query: SearchQuery) -> (number?, string?, number?),
    end_search: (search: number) -> (true?, string?, number?),
    select_cells: (pane: PaneId, first: { number }, last: { number }, kind: SelectionKind?) -> (true?, string?, number?),
    deselect: (pane: PaneId) -> (true?, string?, number?),
    show_cursor: (pane: PaneId, at: { number }?) -> (true?, string?, number?),
    cursor_cell: (pane: PaneId) -> ({ number }?, string?, number?),
    show_matches: (search: number, all: boolean, current: SearchMatch?) -> (true?, string?, number?),
    filter_matches: (search: number, filter: boolean) -> (true?, string?, number?),
    search_matches: (search: number, first: number, count: number) -> (Found?, string?, number?),
    current_match: (search: number) -> (Current?, string?, number?),
    shell_commands: (pane: PaneId, top: number, bottom: number) -> ({ ShellCommand }?, string?, number?),
    command_line: (pane: PaneId, command: number) -> (string?, string?, number?),
    shell_command: (pane: PaneId, command: number) -> (ShellCommand?, string?, number?),
    command_at: (pane: PaneId, row: number) -> (ShellCommand?, string?, number?),
    viewport: (pane: PaneId) -> (Viewport?, string?, number?),
    styles: (pane: PaneId, row: number) -> ({ StyleRun }?, string?, number?),
    selection_cells: (pane: PaneId) -> ({ CellRow }?, string?, number?),
    screen_cells: (pane: PaneId) -> ({ CellRow }?, string?, number?),
    row_cells: (pane: PaneId, first: number, count: number) -> ({ CellRow }?, string?, number?),
    render_image: (image: ImageSpec) -> (Image?, string?, number?),
    drop_image: (image: number) -> (true?, string?, number?),
    decorate: (pane: PaneId, from: { number }, to: { number }, look: DecorationLook) -> (number?, string?, number?),
    undecorate: (pane: PaneId, id: number) -> (true?, string?, number?),
    mark_gutter: (pane: PaneId, row: number, color: { number }) -> (number?, string?, number?),
    unmark_gutter: (pane: PaneId, id: number) -> (true?, string?, number?),
    open: (target: string) -> (true?, string?, number?),
    open_at: (target: string, line: number, column: number?) -> (true?, string?, number?),
    reveal_file: (target: string) -> (true?, string?, number?),
    quick_look: (target: string) -> (true?, string?, number?),
    opens: (target: string) -> (boolean?, string?, number?),
    opens_remote: (pane: PaneId) -> (boolean?, string?, number?),
    open_remote_at: (pane: PaneId, path: string, line: number, column: number?) -> (true?, string?, number?),
    select_all: (pane: PaneId) -> (true?, string?, number?),
    clear_scrollback: (pane: PaneId) -> (true?, string?, number?),
    clear: (pane: PaneId) -> (true?, string?, number?),
    paste: (pane: PaneId, text: string, ask: boolean?) -> (true?, string?, number?),
    send_text: (pane: PaneId, text: string) -> (true?, string?, number?),
    send_key: (pane: PaneId, keys: string) -> (true?, string?, number?),
    send_mouse: (pane: PaneId, input: MouseInput) -> (true?, string?, number?),
    press_key: (pane: PaneId, keys: string) -> (true?, string?, number?),
    edited_line: (pane: PaneId) -> (string?, string?, number?),
    typed_line: (pane: PaneId) -> (TypedLine?, string?, number?),
    past_commands: (pane: PaneId, start: string, limit: number) -> (number?, string?, number?),
    completions: (pane: PaneId, limit: number, shell: AskShell?) -> (number?, string?, number?),
    complete_line: (pane: PaneId, line: string, erase: number, insert: string) -> (true?, string?, number?),
    suggest_line: (pane: PaneId, suggestion: Suggestion?) -> (true?, string?, number?),
    replace_shell_suggestions: (on: boolean) -> (true?, string?, number?),
    run_line: (pane: PaneId, line: string) -> (true?, string?, number?),
    scroll: (pane: PaneId, scroll: Scroll) -> (true?, string?, number?),
    font_size: () -> (number?, string?, number?),
    set_font_size: (size: number?) -> (true?, string?, number?),
    open_window: (directory: string?, environment: { [string]: string }?) -> (true?, string?, number?),
    open_quick_window: (place: QuickPlace, directory: string?) -> (WindowId?, string?, number?),
    show_quick_window: (window: WindowId, place: QuickPlace?) -> (true?, string?, number?),
    close_window: (window: WindowId) -> (true?, string?, number?),
    quit: () -> (true?, string?, number?),
    windows: () -> ({ WindowInfo }?, string?, number?),
    tabs: (window: WindowId) -> ({ TabInfo }?, string?, number?),
    recent_tabs: (window: WindowId) -> ({ TabInfo }?, string?, number?),
    groups: (window: WindowId) -> ({ GroupInfo }?, string?, number?),
    layout: (tab: TabId) -> (Layout?, string?, number?),
    new_tab: (window: WindowId, index: number?, directory: string?, environment: { [string]: string }?) -> ({ tab: TabId, pane: PaneId }?, string?, number?),
    split: (pane: PaneId, direction: Direction, side: Side, directory: string?, environment: { [string]: string }?) -> (PaneId?, string?, number?),
    close_tab: (tab: TabId, ask: boolean?, keep: number?) -> (true?, string?, number?),
    reopen_tab: (window: WindowId) -> (true?, string?, number?),
    close_pane: (pane: PaneId, ask: boolean?) -> (true?, string?, number?),
    set_tab_title: (tab: TabId, title: string?) -> (true?, string?, number?),
    set_tab_color: (tab: TabId, color: Color?) -> (true?, string?, number?),
    set_tab_pinned: (tab: TabId, pinned: boolean) -> (true?, string?, number?),
    new_group: (tabs: { TabId }, name: string?, color: Color?) -> (GroupId?, string?, number?),
    add_to_group: (tab: TabId, group: GroupId) -> (true?, string?, number?),
    remove_from_group: (tab: TabId) -> (true?, string?, number?),
    rename_group: (group: GroupId, name: string) -> (true?, string?, number?),
    set_group_color: (group: GroupId, color: Color?) -> (true?, string?, number?),
    fold_group: (group: GroupId, folded: boolean) -> (true?, string?, number?),
    ungroup: (group: GroupId) -> (true?, string?, number?),
    sessions: () -> ({ SessionInfo }?, string?, number?),
    new_session: (name: string?, directory: string?) -> (SessionId?, string?, number?),
    switch_session: (session: SessionId) -> (true?, string?, number?),
    broadcast: (window: WindowId) -> (Broadcast?, string?, number?),
    floating_panes: (tab: TabId) -> (FloatingPanes?, string?, number?),
    open_popup: (window: WindowId?, command: string, folder: string?, width: number?, height: number?) -> (PaneId?, string?, number?),
    set_broadcast: (window: WindowId, to: BroadcastTo) -> (true?, string?, number?),
    set_pane_broadcast: (pane: PaneId, left_out: boolean) -> (true?, string?, number?),
    paste_broadcast: (pane: PaneId, text: string) -> (true?, string?, number?),
    send_text_broadcast: (pane: PaneId, text: string) -> (true?, string?, number?),
    set_status_bar_side: (side: StatusBarSide) -> (true?, string?, number?),
    set_tab_bar_place: (place: BarPlace) -> (true?, string?, number?),
    set_inactive_dim: (dim: number) -> (true?, string?, number?),
    set_pane_look: (look: PaneLook) -> (true?, string?, number?),
    set_program_icons: (icons: { [string]: string }) -> (true?, string?, number?),
    set_focus_follows_mouse: (on: boolean) -> (true?, string?, number?),
    set_block_looks: (value: BlockLooks) -> (true?, string?, number?),
    select_block: (pane: PaneId, command: number?) -> (true?, string?, number?),
    selected_block: (pane: PaneId) -> (ShellCommand?, string?, number?),
    set_window_tab_bar_place: (window: WindowId, place: BarPlace?) -> (true?, string?, number?),
    tab_bar_place: () -> (BarPlace?, string?, number?),
    keys_of: (command: string, args: { [string]: Value }?) -> (string?, string?, number?),
    message: (id: string, args: { [string]: Data }?) -> (string?, string?, number?),
    ask_text: (window: WindowId?, message: string, detail: string, text: string) -> (number?, string?, number?),
    ask_choice: (window: WindowId?, message: string, detail: string, buttons: { string }) -> (number?, string?, number?),
    activate_tab: (tab: TabId) -> (true?, string?, number?),
    focus_pane: (pane: PaneId) -> (true?, string?, number?),
    move_tab: (tab: TabId, window: WindowId, index: number) -> (true?, string?, number?),
    tab_into_pane: (tab: TabId, pane: PaneId, edge: Edge) -> (true?, string?, number?),
    tab_to_new_window: (tab: TabId, at: ScreenPoint?) -> (true?, string?, number?),
    pane_to_new_tab: (pane: PaneId, window: WindowId, index: number) -> (true?, string?, number?),
    pane_to_new_window: (pane: PaneId) -> (true?, string?, number?),
    resize_pane: (pane: PaneId, edge: Edge, by: number) -> (true?, string?, number?),
    set_ratio: (tab: TabId, path: { Side }, ratio: number?) -> (true?, string?, number?),
    equalize: (tab: TabId) -> (true?, string?, number?),
    pane_grid: (pane: PaneId) -> ({ columns: number, rows: number }?, string?, number?),
    pane_title: (pane: PaneId) -> (string?, string?, number?),
    pane_label: (pane: PaneId) -> (PaneLabel?, string?, number?),
    swap_panes: (pane: PaneId, with: PaneId) -> (true?, string?, number?),
    zoom: (tab: TabId, pane: PaneId?) -> (true?, string?, number?),
    request_render: (view: ViewId) -> (true?, string?, number?),
    set_text: (view: ViewId, key: Key, text: string, revision: number) -> (true?, string?, number?),
    focus_node: (view: ViewId, key: Key) -> (true?, string?, number?),
    select: (view: ViewId, key: Key, item: number) -> (true?, string?, number?),
    reveal: (view: ViewId, key: Key) -> (true?, string?, number?),
    open_panel: (id: PanelId, options: PanelOptions) -> (true?, string?, number?),
    close_panel: (panel: PanelId) -> (true?, string?, number?),
    config: () -> (Data?, string?, number?),
    state: () -> (Data?, string?, number?),
    set_state: (state: Data) -> (true?, string?, number?),
    start_timer: (delay: number, repeats: boolean) -> (number?, string?, number?),
    cancel_timer: (timer: number) -> (true?, string?, number?),
    watch_double_tap: (modifier: Modifier?) -> (true?, string?, number?),
}

export type Event =
    | { kind: "window-opened", window: WindowId }
    | { kind: "window-closed", window: WindowId }
    | { kind: "tab-created", tab: TabId, window: WindowId, index: number }
    | { kind: "tab-closed", tab: TabId, window: WindowId }
    | { kind: "tab-activated", tab: TabId, window: WindowId }
    | { kind: "tab-moved", tab: TabId, from: WindowId, window: WindowId, index: number }
    | { kind: "pane-created", pane: PaneId, tab: TabId }
    | { kind: "pane-closed", pane: PaneId, tab: TabId }
    | { kind: "pane-focused", pane: PaneId, tab: TabId }
    | { kind: "pane-moved", pane: PaneId, from: TabId, tab: TabId }
    | { kind: "layout-changed", tab: TabId }
    | { kind: "tab-changed", tab: TabId }
    | { kind: "pane-changed", pane: PaneId, tab: TabId }
    | { kind: "group-changed", group: GroupId, window: WindowId }
    | { kind: "session-changed", session: SessionId }
    | { kind: "broadcast-changed", window: WindowId }
    | { kind: "pointer", pane: PaneId, at: { number }?, mods: Mods }
    | { kind: "click", pane: PaneId, at: { number } }
    | { kind: "prompt-rows-menu", pane: PaneId, window: WindowId, command: number }
    | { kind: "lines", id: number, pane: PaneId, lines: { Line }, complete: boolean }
    | { kind: "searched", id: number, pane: PaneId, matches: { SearchMatch }, count: number, done: boolean }
    | { kind: "panel-closed", id: PanelId }
    | { kind: "page-shown", page: string }
    | { kind: "page-hidden", page: string }
    | { kind: "keys-changed" }
    | { kind: "window-focus", window: WindowId, focused: boolean }
    | { kind: "viewport-changed", pane: PaneId, viewport: Viewport }
    | { kind: "line-changed", pane: PaneId, line: TypedLine? }
    | { kind: "past-commands", id: number, pane: PaneId, commands: { PastCommand } }
    | { kind: "completions", id: number, pane: PaneId, line: string, command: boolean, start: number, cell: { number }?, completions: { Completion }, complete: boolean, pending: boolean? }
    | { kind: "command-started", pane: PaneId, command: number }
    | { kind: "command-ended", pane: PaneId, command: number, status: number? }
    | { kind: "tab-bar-resized", width: number }
    | { kind: "answered", id: number, text: string? }
    | { kind: "chosen", id: number, button: number? }
    | { kind: "color-picked", color: string }
    | { kind: "color-panel-closed" }
    | { kind: "saved", id: number, path: string?, error: string? }
    | { kind: "folder-chosen", id: number, path: string?, error: string? }
    | { kind: "file-chosen", id: number, path: string?, error: string? }
    | { kind: "popup-closed", pane: PaneId, status: number? }
    | { kind: "package", id: number, line: Data }
    | { kind: "automation", id: number, client: AutomationClient, request: AutomationRequest, front: WindowId? }
    | { kind: "packages-ended", id: number, ok: boolean }
    | { kind: "plugins-changed" }
    | { kind: "settings-changed" }
    | { kind: "themes-changed" }
    | { kind: "theme-changed" }
    | { kind: "config-changed" }
    | { kind: "timer", id: number }
    | { kind: "double-tapped", modifier: Modifier }
    | { kind: "custom", name: string, schema: string, value: Data }

export type UiEvent =
    | { view: ViewId, key: string, kind: "click" }
    | { view: ViewId, key: string, kind: "double-click" }
    | { view: ViewId, key: string, kind: "middle-click" }
    | { view: ViewId, key: string, kind: "context-menu" }
    | { view: ViewId, key: string, kind: "hover-enter" }
    | { view: ViewId, key: string, kind: "hover-leave" }
    | { view: ViewId, key: string, kind: "drag-start" }
    | { view: ViewId, key: string, kind: "drag-move", x: number, y: number }
    | { view: ViewId, key: string, kind: "drag-end", x: number, y: number }
    | { view: ViewId, key: string, kind: "drag-cancel" }
    | { view: ViewId, key: string, kind: "reorder", index: number }
    | { view: ViewId, key: string, kind: "drop-on-bar", window: WindowId, index: number }
    | { view: ViewId, key: string, kind: "drop-on-pane", pane: PaneId, edge: Edge }
    | { view: ViewId, key: string, kind: "drop-outside", x: number, y: number }
    | { view: ViewId, key: string, kind: "scroll", x: number, y: number }
    | { view: ViewId, key: string, kind: "focus" }
    | { view: ViewId, key: string, kind: "blur" }
    | { view: ViewId, key: string, kind: "set-value", value: string }
    | { view: ViewId, key: string, kind: "input-changed", text: string, revision: number? }
    | { view: ViewId, key: string, kind: "submit", text: string, shift: boolean?, alt: boolean? }
    | { view: ViewId, key: string, kind: "toggle", on: boolean }
    | { view: ViewId, key: string, kind: "select", item: number }
    | { view: ViewId, key: string, kind: "activate", item: number }
    | { view: ViewId, key: string, kind: "list-range", first: number, count: number }
    | { view: ViewId, key: string, kind: "cut", cut: boolean }
    | { view: ViewId, key: string, kind: "step", up: boolean }
    | { view: ViewId, key: string, kind: "recorded", keys: any? }
    | { view: ViewId, key: string, kind: "highlight", item: any? }
    | { view: ViewId, key: string, kind: "slide", value: number, ended: boolean }

export type Node = {
    kind: "container" | "text" | "icon" | "keys" | "spacer" | "field" | "button" | "toggle" | "switch" | "checkbox" | "radios" | "pop-up" | "slider" | "separator" | "group" | "list" | "scroll" | "progress" | "tabs" | "image" | "theme-preview" | "terminal-specimen" | "themed",
    key: Key?,
    layout: NodeLayout?,
    style: Style?,
    focusable: boolean?,
    reorderable: boolean?,
    carries: TabId?,
    tooltip: string?,
    label: string?,
    role: NodeRole?,
    children: { Node }?,
    text: string?,
    icon: string?,
    keys: string?,
    placeholder: string?,
    stepped: boolean?,
    records: boolean?,
    search: boolean?,
    size: ControlSize?,
    disabled: boolean?,
    link: boolean?,
    variant: ButtonVariant?,
    keycaps: boolean?,
    on: boolean?,
    mixed: boolean?,
    options: { RadioOption }?,
    chosen: number?,
    across: boolean?,
    choices: { string }?,
    value: number?,
    min: number?,
    max: number?,
    step: number?,
    row: Node?,
    count: number?,
    first: number?,
    items: { ListItem }?,
    row_height: number?,
    menu: boolean?,
    unselected: boolean?,
    progress: Progress?,
    tabs: { Tab }?,
    distribution: Distribution?,
    image: number?,
    theme: string?,
}
export type View = Node

-- A plugin's table of callbacks, which its entry returns.
export type Plugin = {
    activate: ((cx: Cx) -> ())?,
    on_command: ((cx: Cx, name: string, args: Args) -> ())?,
    applies: ((cx: Cx, name: string, args: Args) -> boolean)?,
    on_event: ((cx: Cx, events: { Event }) -> ())?,
    render: ((cx: Cx, view: ViewId) -> Node?)?,
    on_ui_event: ((cx: Cx, event: UiEvent) -> ())?,
}

-- The host of a plugin's tests, which `sleip test` gives each test of
-- `tests/*.luau`: the plugin made anew, on a host of the tests, of a pane
-- that has the focus. A call that the plugin fails raises its error, which
-- fails the test.
export type TestHost = {
    -- Activates the plugin.
    activate: () -> (),
    -- Runs its command `name`, of `args`.
    command: (name: string, args: Args?) -> (),
    -- Whether its command `name`, of `args`, applies, as a menu asks.
    applies: (name: string, args: Args?) -> boolean,
    -- Gives it `events`, as the app posts them.
    events: (events: { Event }) -> (),
    -- Gives it the event of a node of one of its views.
    ui_event: (event: UiEvent) -> (),
    -- Its tree of `view`, as it renders it, if it renders one; a render that fails, or a tree that the host
    -- refuses, as a titlebar button that is none, raises its error.
    render: (view: ViewId) -> Node?,
    -- The ids of its panels that show, in their order.
    panels: () -> { PanelId },
    -- Moves the host's time on by `milliseconds`, its timers' events given.
    advance: (milliseconds: number) -> (),
    -- The writes that its calls made since the last look, each a table of
    -- its request's name in snake case, as `{ notify = { ... } }` or
    -- `{ open_at = { ... } }`.
    done: () -> { { [string]: any } },
    -- The reads that its calls made since the last look, of those that its
    -- capabilities allow, each a table of its request's name in snake case,
    -- as `{ git_branch = { ... } }` or `{ tabs = 1 }`, or the name alone of
    -- a request of nothing more, in kebab case, as `focused-pane`.
    reads: () -> { { [string]: any } | string },
    -- Cuts short the reads of rows that it asked for and has yet to hear
    -- of, as a resize or the pane's closing does: their `lines` events, at
    -- the next delivery, tell them incomplete.
    cut_reads: () -> (),
    -- The names of the commands that it registered.
    commands: () -> { string },
    -- The clipboard's text.
    clipboard: () -> string?,
    -- Sets the clipboard's text.
    set_clipboard: (text: string?) -> (),
    -- Gives its message `id` the text `text`, or takes it away.
    set_message: (id: string, text: string?) -> (),
    -- Its state, as it last wrote it.
    state: () -> Data,
    -- Sets its section of the config.
    set_config: (config: Data) -> (),
    -- Gives the pane's view the rows `rows`, from its top, as a read of the
    -- screen's cells gives them.
    set_screen: (rows: { CellRow }) -> (),
    -- Gives the pane a selection of the cells `rows`, or none.
    set_selection: (rows: { CellRow }?) -> (),
    -- Gives the pane the commands `commands` that its shell marked, oldest
    -- first, as the reads of the commands tell them, their rows the
    -- screen's from 0, as `set_screen` gives them.
    set_commands: (commands: { ShellCommand }) -> (),
    -- Gives the pane the line `line` typed at its prompt, as a read of it
    -- gives it, or none, and tells it as `line-changed`.
    set_typed_line: (line: TypedLine?) -> (),
    -- Gives the history of the pane's shell the commands `commands`, in the
    -- order that `past_commands` gives those that match, each of its line
    -- as a whole.
    set_past_commands: (commands: { PastCommand }) -> (),
    -- Gives the word before the cursor of the line that `set_typed_line`
    -- gives the completions `completions`, as `completions` gives them.
    set_completions: (completions: { Completion }) -> (),
    -- Gives that word the completions `completions` of the pane's own
    -- shell, which an ask that asks the shell too gives in place of those
    -- of `set_completions`; none of a shell that tells none.
    set_shell_completions: (completions: { Completion }) -> (),
    -- The line that the plugin suggests at the pane's prompt, if it
    -- suggested one: none once the line that `set_typed_line` gives ended
    -- or was emptied.
    suggestion: () -> Suggestion?,
    -- The PNG on the clipboard, if the plugin put one there.
    clipboard_image: () -> string?,
    -- The saves whose panels show, in the order of their ids.
    saves: () -> { { id: number, name: string } },
    -- Closes the panel of the save `id` as the user chose `path`, whose
    -- file then holds its bytes, or cancelled, of none; the plugin hears of
    -- it.
    answer_save: (id: number, path: string?) -> (),
    -- The folders' choices whose panels show, in the order of their ids,
    -- each of the folder that it shows first.
    folder_choices: () -> { { id: number, start: string? } },
    -- Closes the panel of the folder's choice `id` as the user chose the
    -- folder `path`, or cancelled, of none; the plugin hears of it.
    answer_folder: (id: number, path: string?) -> (),
    -- The files' choices whose panels show, in the order of their ids, each
    -- of the folder that it shows first and of the extensions of the files
    -- that can be chosen.
    file_choices: () -> { { id: number, start: string?, extensions: { string } } },
    -- Closes the panel of the file's choice `id` as the user chose the file
    -- `path`, or cancelled, of none; the plugin hears of it.
    answer_file: (id: number, path: string?) -> (),
    -- The bytes of the file that a save wrote at `path`, if one did.
    saved_file: (path: string) -> string?,
    -- The bytes of the plugin's temporary file `name`, as it wrote them
    -- last, if it did.
    temporary_file: (name: string) -> string?,
    -- Gives the pane the folder of its program, as a read of its working
    -- directory gives it, or none.
    set_directory: (folder: string?) -> (),
    -- The side of the status bar where its view goes: its manifest's, or
    -- the one that it asked for last.
    status_bar_side: () -> StatusBarSide,
    -- Makes the folder of the absolute path `folder` a git repository's of
    -- the branch `branch`, or no repository's of none, which a read of the
    -- branch of a folder within it gives.
    set_git_branch: (folder: string, branch: string?) -> (),
    -- The ids of the images that the host keeps of the plugin's, the oldest
    -- first.
    kept_images: () -> { number },
    -- What the plugin keeps from idle sleep.
    awake: () -> Awake,
    -- The notices that the plugin showed, in their order, the last the one
    -- that shows, each of its title or the plugin's namespace.
    notices: () -> { { level: NoticeLevel, title: string, text: string } },
    -- The popups that the plugin opened and that are open, in the order of
    -- their panes' ids.
    popups: () -> { { pane: PaneId, tab: TabId, command: string, folder: string?, width: number,
        height: number } },
    -- Ends the command of the popup `pane` of `status`, of 128 and a
    -- signal's number for a signal, or none, and closes the popup, as the
    -- app does; the plugin hears `popup-closed`.
    close_popup: (pane: PaneId, status: number?) -> (),
    -- The focused window, and the tab that it shows.
    window: () -> WindowId,
    tab: () -> TabId,
    -- Opens a tab after the focused window's others, as the user opens one; the plugin hears of it.
    open_tab: () -> TabId,
    -- Gives the tab `tab`, or the focused window's, the marks `marks` that a read of the tabs tells, as of a
    -- program that runs in it, `running`; the plugin hears `tab-changed` as they change.
    set_tab_marks: (marks: { activity: boolean?, bell: boolean?, printing: boolean?, running: boolean?,
        alternate: boolean?, secure: boolean? }, tab: TabId?) -> (),
    -- Its items of the menus, in their order.
    menu_items: () -> { MenuItem },
}

export type AgentInfo = {
    pane: PaneId,
    tab: TabId,
    window: WindowId,
    name: string,
    state: AgentState?,
    message: string?,
    kind: AgentKind?,
    since: number?,
}

export type AgentKind =
    | "permission"
    | "question"
    | "auth"

export type AgentState =
    | "working"
    | "waiting"
    | "done"
    | "error"

export type Align =
    | "start"
    | "center"
    | "end"
    | "stretch"

export type Anchor =
    | { cell: { pane: PaneId, column: number, row: number } }
    | { cursor: PaneId }
    | { pointer: WindowId }
    | { node: { view: ViewId, key: Key } }
    | { pane_corner: { pane: PaneId, corner: Corner } }
    | { pane_top: PaneId }
    | { window_corner: { window: WindowId, corner: Corner } }
    | { view_window: { view: ViewId, corner: Corner } }
    | { view_pointer: { view: ViewId } }

export type AppliesWhen = {
    key: string,
    values: { Data },
}

export type AskShell =
    | "never"
    | "now"
    | "again"
    | "alone"

export type AutomationAnswer =
    | "done"
    | { opened: { window: WindowId, tab: TabId, pane: PaneId } }
    | { workspace: { AutomationWindow } }
    | { text: string }
    | { commands: { AutomationCommand } }
    | { error: { code: number, message: string } }

export type AutomationClient = {
    id: string,
    name: string,
    terminal: boolean?,
    waits: boolean?,
    fleeting: boolean?,
}

export type AutomationCommand = {
    name: string,
    title: string,
    args: { [string]: Value }?,
}

export type AutomationEdge =
    | "right"
    | "left"
    | "down"
    | "up"

export type AutomationPane = {
    id: PaneId,
    title: string,
    folder: string?,
    focused: boolean,
}

export type AutomationRequest =
    | "workspace"
    | { new_window: { folder: string?, command: string?, environment: { [string]: string }? } }
    | { new_tab: { window: WindowId?, folder: string?, command: string?, environment: { [string]: string }? } }
    | { split: { pane: PaneId?, edge: AutomationEdge, folder: string?, command: string?, environment: { [string]: string }? } }
    | { send_text: { pane: PaneId?, text: string } }
    | { send_mouse: { pane: PaneId?, input: MouseInput } }
    | { run_line: { pane: PaneId?, line: string } }
    | { send_key: { pane: PaneId?, keys: string } }
    | { focus: AutomationTarget }
    | { close: AutomationTarget }
    | { run: { command: string, args: { [string]: Value }? } }
    | { pane_text: { pane: PaneId?, selection: boolean? } }
    | { switch_session: { name: string } }
    | "commands"

export type AutomationTab = {
    id: TabId,
    title: string,
    active: boolean,
    panes: { AutomationPane },
}

export type AutomationTarget =
    | { window: WindowId }
    | { tab: TabId }
    | { pane: PaneId }

export type AutomationWindow = {
    id: WindowId,
    title: string,
    focused: boolean,
    tabs: { AutomationTab },
}

export type Awake =
    | "off"
    | "system"
    | "display"

export type BarPlace =
    | "titlebar"
    | "below-titlebar"
    | "bottom"
    | { left: { width: number } }
    | { right: { width: number } }
    | { sidebar: { width: number } }
    | "title"

export type Binding = {
    keys: string,
    command: string,
    args: { [string]: Value }?,
    when: string?,
}

export type BlockLooks = {
    bars: boolean?,
    dividers: boolean?,
    failed_tint: boolean?,
    prompt_rows: boolean?,
    spacing: boolean?,
    header_while_running: HeaderWhileRunning?,
}

export type Border = {
    color: Token,
    width: number,
}

export type Broadcast = {
    to: BroadcastTo,
    left_out: { PaneId }?,
}

export type BroadcastTo =
    | "off"
    | "tab"
    | "window"

export type ButtonVariant =
    | "plain"
    | "default"
    | "destructive"

export type CapabilityDecision = {
    capability: string,
    decision: Decision,
}

export type Category =
    | "app"
    | "windows"
    | "tabs"
    | "panes"
    | "input"
    | "clipboard"
    | "edit"
    | "find"
    | "view"

export type CellRow = {
    text: string,
    runs: { StyleRun }?,
}

export type Color =
    | { palette: number }
    | { rgb: { number } }

export type Command = {
    name: string,
    title: string,
    category: Category,
    capabilities: { Capability }?,
    params: { Param }?,
    when: string?,
}

export type CommandInfo = {
    name: string,
    title: string,
    category: Category,
    params: { Param },
    plugin: string?,
    keys: string?,
    when: string?,
    enabled: boolean?,
}

export type Completion = {
    kind: CompletionKind,
    name: string,
    erase: number?,
    insert: string,
    goes_on: boolean?,
    description: string?,
}

export type CompletionKind =
    | "command"
    | "folder"
    | "file"
    | "option"
    | "argument"

export type ConfigProblem = {
    message: string,
    line: number?,
    column: number?,
}

export type ControlSize =
    | "large"
    | "regular"
    | "small"
    | "mini"

export type Corner =
    | "top-left"
    | "top-right"
    | "bottom-left"
    | "bottom-right"
    | "top"
    | "center"

export type Current = {
    current: { any }?,
    kept: number,
}

export type Decision =
    | "granted"
    | "refused"
    | "undecided"

export type DecorationLook = {
    underline: Underline?,
    underline_color: { number }?,
    background: { number }?,
    pointing: boolean?,
    label: string?,
}

export type Direction =
    | "horizontal"
    | "vertical"

export type Distribution =
    | "fit"
    | "fill"
    | "fill-equally"
    | "fill-proportionally"

export type Easing =
    | "linear"
    | "ease-in"
    | "ease-out"
    | "ease-in-out"

export type Edge =
    | "left"
    | "right"
    | "top"
    | "bottom"

export type Edges = {
    top: number?,
    right: number?,
    bottom: number?,
    left: number?,
}

export type FloatingPane = {
    pane: PaneId,
    x: number,
    y: number,
    width: number,
    height: number,
}

export type FloatingPanes = {
    shown: boolean,
    panes: { FloatingPane }?,
}

export type FontFace =
    | "regular"
    | "bold"
    | "italic"
    | "bold-italic"

export type FontFamily =
    | "interface"
    | "terminal"

export type FontWeight =
    | "light"
    | "regular"
    | "medium"
    | "semibold"
    | "bold"
    | "heavy"

export type Fonts = {
    current: string,
    families: { string },
    all: { string }?,
}

export type Found = {
    matches: { SearchMatch },
    count: number,
    done: boolean,
}

export type GroupId = number

export type GroupInfo = {
    id: GroupId,
    window: WindowId,
    name: string,
    color: Color?,
    folded: boolean?,
    tabs: { TabId },
}

export type HeaderWhileRunning =
    | "auto"
    | "always"
    | "never"

export type Hover = {
    background: Token?,
    color: Token?,
    border: Border?,
    opacity: number?,
}

export type Image = {
    png: string | buffer,
    width: number,
    height: number,
    scale: number,
    id: number?,
}

export type ImageBackground =
    | "theme"
    | "clear"
    | { rgb: { number } }

export type ImageSpec = {
    rows: { CellRow },
    title: string?,
    buttons: boolean?,
    rounded: boolean?,
    shadow: boolean?,
    padding: number?,
    background: ImageBackground?,
    scale: number?,
    keep: boolean?,
    min_columns: number?,
    min_rows: number?,
}

export type Justify =
    | "start"
    | "center"
    | "end"
    | "space-between"

export type Key = string

export type Layout =
    | { pane: PaneId }
    | { split: { direction: Direction, ratio: number?, first: Layout, second: Layout } }

export type Length =
    | "auto"
    | { points: number }
    | { fraction: number }
    | "titlebar"
    | "buttons"

export type Line = {
    row: number,
    text: string,
    wrapped: boolean,
}

export type LineText = {
    text: string,
    cells: { { number } },
}

export type ListItem = {
    texts: { string }?,
    divider: boolean?,
    heading: boolean?,
}

export type LocalTime = {
    time: number,
    offset: number,
}

export type MenuBarItem = {
    command: string,
    args: { [string]: Value }?,
    title: string,
    submenu: string?,
    menu: Category,
    keys: string?,
    enabled: boolean,
    ticked: boolean?,
    plugin: string,
}

export type MenuItem = {
    place: MenuPlace,
    command: string,
    args: { [string]: Value }?,
    title: string?,
    submenu: string?,
    ticked: boolean?,
}

export type MenuPlace =
    | { bar: Category }
    | "pane-context"

export type Modifier =
    | "ctrl"
    | "alt"
    | "cmd"
    | "shift"

export type Mods = {
    shift: boolean,
    control: boolean,
    option: boolean,
    command: boolean,
}

export type MouseButton =
    | "left"
    | "middle"
    | "right"

export type MouseDoes =
    | "press"
    | "release"
    | "move"
    | "scroll-up"
    | "scroll-down"
    | "scroll-left"
    | "scroll-right"

export type MouseInput = {
    action: MouseDoes,
    button: MouseButton?,
    column: number,
    row: number,
    shift: boolean?,
    control: boolean?,
    alt: boolean?,
    steps: number?,
}

export type NodeDirection =
    | "row"
    | "column"

export type NodeLayout = {
    direction: NodeDirection?,
    gap: number?,
    padding: Edges?,
    align: Align?,
    justify: Justify?,
    width: Length?,
    height: Length?,
    min_width: Length?,
    grow: number?,
    lines: number?,
    wrap: number?,
}

export type NodeRole =
    | "group"
    | "toolbar"
    | "status"
    | "alert"
    | "heading"
    | "image"

export type NoticeLevel =
    | "info"
    | "success"
    | "warning"
    | "error"

export type Packages =
    | "list"
    | { search: { query: string } }
    | { info: { plugin: string } }
    | { add: { plugin: string, constraint: string? } }
    | { update: { plugin: string? } }
    | { remove: { plugin: string } }

export type PaneId = number

export type PaneLabel = {
    program: string?,
    title: string?,
    folder: string?,
    host: string?,
    ssh_host: string?,
}

export type PaneLook =
    | "cards"
    | "plain"

export type PanelId = string

export type PanelOptions = {
    anchor: Anchor,
    role: PanelRole?,
    close_outside: boolean?,
    close_escape: boolean?,
    takes_keys: boolean?,
    close_typing: boolean?,
}

export type PanelRole =
    | "tooltip"
    | "menu"
    | "dialog"
    | "overlay"

export type Param = {
    name: string,
    kind: ParamKind,
    default: Value?,
}

export type ParamKind =
    | "string"
    | "integer"
    | "number"
    | "boolean"

export type PastCommand = {
    line: string,
    here: boolean?,
    time: number?,
}

export type PluginInfo = {
    name: string,
    namespace: string,
    version: string?,
    description: string?,
    built_in: boolean,
    state: PluginState,
    fault: string?,
    replaced_by: string?,
    capabilities: { CapabilityDecision }?,
}

export type PluginState =
    | "waiting"
    | "active"
    | "off"
    | "faulted"
    | "replaced"

export type PointerShape =
    | "arrow"
    | "text"
    | "pointing-hand"

export type Progress = {
    state: ProgressState?,
    value: number?,
    shape: ProgressShape?,
    radius: number?,
    thickness: number?,
    segment: number?,
    period: number?,
}

export type ProgressShape =
    | "bar"
    | "ring"
    | "outline"
    | "dots"

export type ProgressState =
    | "normal"
    | "error"
    | "paused"
    | "indeterminate"

export type QuickEdge =
    | "top"
    | "bottom"
    | "left"
    | "right"
    | "center"

export type QuickLength =
    | { percent: number }
    | { points: number }

export type QuickPlace = {
    edge: QuickEdge,
    primary: QuickLength,
    secondary: QuickLength?,
    screen: QuickScreen?,
    animation: number,
    every_space: boolean,
}

export type QuickScreen =
    | "main"
    | "pointer"
    | "menu-bar"

export type RadioOption = {
    label: string?,
    disabled: boolean?,
}

export type ScreenPoint = {
    x: number,
    y: number,
}

export type Scroll =
    | { up: number }
    | { down: number }
    | "page-up"
    | "page-down"
    | "top"
    | "bottom"
    | "previous-prompt"
    | "next-prompt"
    | { row: number }

export type SearchCase =
    | "smart"
    | "sensitive"
    | "insensitive"

export type SearchMatch = {
    first: { number },
    last: { number },
}

export type SearchQuery = {
    text: string,
    regex: boolean?,
    case: SearchCase?,
    whole_word: boolean?,
}

export type SelectionKind =
    | "cells"
    | "words"
    | "lines"
    | "block"

export type SessionFolders = {
    configured: { string },
    recent: { string },
    home: string?,
    layouts: { string }?,
}

export type SessionId = number

export type SessionInfo = {
    id: SessionId,
    name: string,
    active: boolean?,
    windows: { WindowId },
    folder: string?,
}

export type SettingBinding = {
    keys: string,
    command: string?,
    title: string?,
    category: Category?,
    args: { [string]: Value }?,
    when: string?,
    detailed: boolean?,
    default: boolean?,
    system: boolean?,
}

export type SettingField = {
    name: string,
    description: string?,
    kind: SettingKind,
    required: boolean?,
    default: Data?,
}

export type SettingKey = {
    name: string,
    description: string?,
    platforms: { string }?,
    kind: SettingKind,
    control: string?,
    default: Data?,
    value: Data?,
    guide: string?,
    docs: string?,
    applies_when: AppliesWhen?,
}

export type SettingKind =
    | "boolean"
    | { number: { minimum: number?, maximum: number?, step: number?, integer: boolean? } }
    | { text: { min_length: number?, max_length: number?, examples: { string }? } }
    | { choice: { choices: { Data } } }
    | { list: { max_length: number? } }
    | { map: { fields: { SettingField } } }
    | "other"

export type Settings = {
    sections: { SettingsSection },
    keys: { SettingBinding }?,
    error: ConfigProblem?,
}

export type SettingsSection = {
    name: string,
    plugin: string?,
    replaced_by: string?,
    enabled: boolean?,
    description: string?,
    keys: { SettingKey },
}

export type Shadow = {
    color: Token?,
    x: number?,
    y: number?,
    blur: number?,
}

export type ShellCommand = {
    id: number,
    prompt: { number }?,
    input: { number }?,
    output: { number }?,
    ["end"]: { number }?,
    status: number?,
    started: number?,
    ended: number?,
    folder: string?,
    host: string?,
    remote: boolean?,
}

export type Side =
    | "first"
    | "second"

export type StatusBarSide =
    | "start"
    | "center"
    | "end"

export type Style = {
    background: Token?,
    border: Border?,
    radius: number?,
    shadow: Shadow?,
    color: Token?,
    clip: boolean?,
    hides_indicator: boolean?,
    holds_ring: boolean?,
    hides_ring: boolean?,
    text_size: TextSize?,
    font_size: number?,
    font_weight: FontWeight?,
    font_family: FontFamily?,
    pointer: PointerShape?,
    opacity: number?,
    transition: Transition?,
    hover: Hover?,
    parent_hover: Hover?,
    pressed: Hover?,
}

export type StyleRun = {
    first: number,
    last: number,
    style: TextStyle,
}

export type Suggestion = {
    line: string,
    key_cap: boolean?,
}

export type Tab = {
    label: string?,
    icon: string?,
    disabled: boolean?,
}

export type TabId = number

export type TabInfo = {
    id: TabId,
    window: WindowId,
    kind: TabKind?,
    title: string,
    color: Color?,
    active: boolean,
    panes: { PaneId },
    focused: PaneId,
    zoomed: PaneId?,
    activity: boolean?,
    bell: boolean?,
    progress: TabProgress?,
    printing: boolean?,
    running: boolean?,
    alternate: boolean?,
    secure: boolean?,
    agent: AgentState?,
    agent_message: string?,
    status: TabStatus?,
    pinned: boolean?,
    group: GroupId?,
    broadcast: boolean?,
    read_only: { PaneId }?,
    tmux: boolean?,
}

export type TabKind =
    | "terminal"
    | "settings"

export type TabProgress = {
    state: ProgressState,
    value: number?,
}

export type TabStatus = {
    text: string?,
    indicator: Color?,
    color: Color?,
    detail: string?,
}

export type Tailnet = {
    state: TailnetState?,
    this: TailnetHost?,
    hosts: { TailnetHost }?,
}

export type TailnetHost = {
    name: string,
    dns_name: string?,
    addresses: { string }?,
    os: string?,
    online: boolean?,
    last_seen: number?,
    ssh: boolean?,
    tags: { string }?,
}

export type TailnetState =
    | "unknown"
    | "running"
    | "missing"
    | "stopped"
    | "logged-out"
    | "failed"

export type TextSize =
    | "regular"
    | "small"
    | "large"
    | "mini"
    | "callout"
    | "title"

export type TextStyle = {
    foreground: Color?,
    background: Color?,
    underline: Underline?,
    underline_color: Color?,
    bold: boolean,
    faint: boolean,
    italic: boolean,
    blink: boolean,
    inverse: boolean,
    invisible: boolean,
    strikethrough: boolean,
    overline: boolean,
}

export type ThemeFormat =
    | "lokyr"
    | "itermcolors"

export type ThemeInfo = {
    name: string,
    variant: ThemeVariant,
    origin: ThemeOrigin,
    format: ThemeFormat?,
    lacks: string?,
}

export type ThemeOrigin =
    | "folder"
    | "held"
    | "built-in"

export type ThemeToken = {
    name: string,
    color: string,
    origin: TokenOrigin,
    value: string?,
}

export type ThemeTokens = {
    theme: string,
    variant: ThemeVariant,
    terminal: { ThemeToken }?,
    tokens: { ThemeToken },
}

export type ThemeVariant =
    | "light"
    | "dark"

export type Themes = {
    appearance: ThemeVariant,
    current: string,
    themes: { ThemeInfo },
    loading: boolean?,
}

export type Token = string

export type TokenOrigin =
    | { file: { path: string, line: number, theme: string } }
    | { theme: { theme: string } }
    | { rule: { text: string } }

export type Transition = {
    duration: number?,
    easing: Easing?,
}

export type TypedLine = {
    before: string,
    after: string,
    suggested: boolean?,
    below: boolean,
    host: string?,
}

export type Underline =
    | "single"
    | "double"
    | "curly"
    | "dotted"
    | "dashed"

export type ViewFold = {
    command: number,
    whole: boolean,
    first: number,
    last: number,
}

export type ViewId =
    | { tab_bar: WindowId }
    | { window_strip: WindowId }
    | { status_bar: WindowId }
    | { pane_header: PaneId }
    | { title_buttons: WindowId }
    | { panel: PanelId }
    | { page: string }

export type Viewport = {
    top: number,
    rows: number,
    screen: number,
    oldest: number,
    epoch: number,
    alternate: boolean,
    folds: { ViewFold }?,
}

export type WindowId = number

export type WindowInfo = {
    id: WindowId,
    tabs: { TabId },
    active: TabId,
    number: number?,
    keys: string?,
    bell: boolean?,
    title: string?,
    quick: boolean?,
    hidden: boolean?,
}
