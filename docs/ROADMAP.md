# Roadmap

**Version 1.0 targets macOS only**. Linux comes after 1.0, in F7. To keep that door open, CI builds and tests the platform-independent crates on Linux from F0 onward.

Each phase is broken into tasks of one day or less. A phase's breakdown is written near the end of the previous phase.

## Overview

| Phase | Contents | Exit criteria |
|---|---|---|
| F0 Foundations | Workspace, CI, dependency rules, ADRs, budget harness, notarized plugin-runtime spikes | CI green; ADRs approved; plugin runtime decided |
| F1 Headless VT core | `vt-core`, `pty`, `session`, `search` engine, `lokyr-replay`, fuzzing and differential tests | Compatibility and throughput measured (see below) |
| F2 macOS, single pane | macOS platform, CoreText fonts, Metal rendering, minimal kernel, `core-actions` | Used as the main terminal for a week |
| F3 **macOS MVP** | Full kernel, native SDK, `ui-core` with the plugins' widgets and floating panels, `tabs`, `splits`, `search` plugins, iTerm2 themes, palette, the agents' state on the tabs; copy mode, the scrollbar, shell integration with prompt jumping and notifications, the command's sticky header, the programs' progress, windows restored with their directories, the Finder's service; a DMG, updates through Sparkle; after F4, the first public release, 1.0.0 | Every must-have requirement in place |
| F4 Plugin ecosystem | Before 1.0.0: Luau host, Luau API, Sleip, registry v0, `snap` and `awake` published | Publishing and installing work end to end; `snap` and `awake` in the registry; then 1.0.0 |
| F3b Settings and themes | After 1.0.0: a settings window, of the `plugin-manager`'s page and the config's; themes made, duplicated and imported in the app | The settings window edits the config and the keys' bindings; a theme made and imported in the app |
| F5a The programs' status, the prompt, the tabs and blocks | As 1.3 and 1.4: the programs' and the agents' status of OSC 7501, a click at the prompt, the tabs' management and groups, hints; Warp-style blocks, smooth scrolling | Every agent that tells its state shown exactly; blocks verified in zsh, bash and fish; smooth scrolling of no frame at rest |
| F5b Sessions and iTerm2 power features | As 1.5 to 1.10: the scrollback restored, named sessions and layouts, broadcast, floating panes; Shortcuts, AppleScript and the search's filter; triggers and the panes as cards; remote hosts over ssh and Tailscale and the context menu's items; tmux -CC; the command line's suggestions and completions; profiles, put off to 1.11 | A session restored and switched; a remote shell's blocks, folder and links over ssh; tmux -CC workflows on par with iTerm2 |
| F5c Graphics and feel | As 1.10: all of kitty's graphics and sixel, the cursor's trail, kitty's drag and drop, a background image, smart selection and Quick Look | `kitten icat`, `imgcat` and `chafa` work, inside tmux too |
| F6 Plugin API 1.0 and hardening | Hardening, docs, stable plugin API 1.0 | The plugin API 1.0's criteria (see [Versions](#versions)) |
| F7 After 1.0 | Linux, registry v1, Windows, mux daemon, lz4, custom shaders, an AI assistant | — |

## Phases in detail

### F0 — Foundations

- **Workspace**: a Cargo workspace with empty crates, with the dependency rules already enforced (`cargo-deny`, `xtask check-deps`).
- **CI**:
  - on macOS arm64: fmt, clippy, tests, deny, check-deps;
  - on Linux x86_64, for the platform-independent crates only: build and tests.
- **Tooling**: `justfile`, `rust-toolchain.toml`, workspace lints.
- **ADRs** reviewed and approved.
- **Budget harness** (`tools/bench`) for startup, idle and memory.
- **Notarized plugin-runtime spikes**:
  - A minimal signed and notarized app runs plugin-like work in wasmtime (Cranelift and Pulley), LuaJIT and Luau. The Lua runtimes also face hostile plugins.
  - Measure time and memory, then decide. The decision: Luau with its native code generator.

**Exit**: CI green; ADRs approved; plugin runtime decided.

### F1 — Headless VT core

- **`vt-core`**: parser, state, paged grid, scrollback, reflow, Unicode, input encoding.
- **Other crates**: `pty`, `session` and the `search` engine.
- **`lokyr-replay`** plus the test battery:
  - golden tests from recorded sessions;
  - esctest and vttest;
  - differential tests against `alacritty_terminal`;
  - fuzzing, reflow property tests, benchmarks.

**Exit**:
- ≥ 90% of the applicable esctest tests pass;
- vttest goldens;
- recorded sessions of vim, htop, tmux, less and fzf replay identically;
- no unexplained divergence from `alacritty_terminal`;
- 24 h of fuzzing without crashes: each target 24 hours by the clock on the code that F1 ends with, as `just fuzz-all` runs them;
- throughput ≥ `alacritty_terminal`, but in vtebench's bottom region, with its lines of one character, which keeps 0.6 of it at least;
- the same tests also pass on Linux CI.

### F2 — macOS, single pane

- **`platform-macos`**:
  - app and window, with the titlebar prototype;
  - input and IME (`NSTextInputClient`);
  - live resize, clipboard, menus;
  - the pane's context menu, after macOS's Terminal: Open Link, Look Up, the man page, the clipboard and the editing ([UI-AND-FEATURES](UI-AND-FEATURES.md#the-panes-context-menu));
  - the programs' notifications (OSC 9, 777), which the agents that run in the terminal send;
  - the quick terminal, as Ghostty's: a window that a global hotkey slides in from an edge of the screen and out again, moved from F5b so that the week of use tries it; its policy goes into the `quick-terminal` plugin in F3.
- **`font-coretext` and `text-core`**:
  - font discovery and fallback, and an optional separate font for non-ASCII text, like iTerm2's;
  - CoreText shaping with ligatures;
  - glyph atlas, box-drawing and powerline sprites.
- **`render-metal`**: instanced cells, cursor (block, bar and underline, blinking as DECSCUSR asks), selection, decorations.
- **Minimal kernel**: commands, keymap, config with hot reload, plus the `core-actions` plugin.
- **Terminal settings**: the reported `TERM`, the width tables and the width of ambiguous characters ([VT-CORE](VT-CORE.md#settings)).
- **Environment and bundle**: locale, login shell, TCC strings, signed bundle; the bundle's `lokyr` on the panes' `PATH`, and Settings…, which opens the config file in the text editor; a performance overlay, frames a second, a frame's times, wakeups, memory and output.

**Exit**: used as the main terminal for a week; Japanese IME works; budgets measured; zero wakeups when idle.

### F3 — macOS MVP

- **Full kernel**: workspace, layout tree, events, search and decoration services.
- **The window's controller, portable**: `app-core`, a crate between the kernel and the app, takes from the app the windows' and the panes' state, input's routing, the gestures, the confirmations, the layout's geometry and the frame's composition, generic over the renderer and the fonts' backend, as F2's architecture review asked; the app keeps `main` and the backends.
- **Plugin plumbing**: the `HostApi` draft, as a protocol of messages whose changes the host queues for every plugin, and the plugins' UI as data, `plugin-sdk` with the Rust front end, `export_plugin!`, `xtask gen-dist`. Native plugins run on the main thread, or on a thread of their own as their manifest asks, `thread = "worker"`; the Luau plugins of F4 on the plugin executor ([PLUGIN-SYSTEM](PLUGIN-SYSTEM.md#execution-model)).
- **`ui-core`**: view tree, layout, AccessKit, with the panes' text and cursor for VoiceOver, which came from F2; the widgets that F3's plugins need: the IME text field, buttons, toggles, virtualized lists, scroll areas, tooltips, separators and a `progress` element, whose indeterminate state the window server animates; floating panels anchored to a cell, the cursor or the pointer, with the keyboard's focus. A gallery of the widgets, `tools/ui-gallery`, a binary apart from the bundle, shows each of them working. A plugin describes its UI and the host draws it: no plugin draws pixels or opens a native window. The menus stay native; a canvas of drawing primitives comes later, after F4, as no plugin of F4 needs one.
- **Plugins**: `tabs`, `splits`, `search`, `keymap-macos`, `command-palette`, `quick-terminal`, `progress`; the themes the host's, `[theme]` and the importer of `.itermcolors`; `links`, which comes in F2, underlines the link under the pointer while ⌘ is held, with the API's events and decorations. `settings`, the panel of the config, moved from F5b on 2 November 2026, moved on to F3b on 7 November 2026.
- **Basic OSC 7 and 133**: cwd inheritance for splits, and marks.
- **The context menu's items of the plugins**: the splits', the tabs', the man page index, a web search, a link's address ([UI-AND-FEATURES](UI-AND-FEATURES.md#the-panes-context-menu)).
- **Agents**: the presence and the state of the AI agents that run in a pane, working, waiting or done, on its tab; after F4, right before 1.0.0.
- **The programs' progress** (OSC 9;4): the `progress` plugin, in a strip under the titlebar, and on the tab with the `tabs` plugin, in four states, normal, error, paused and indeterminate.
- **The command's sticky header**, moved from F5a on 1 November 2026, iTerm2's: the command whose output the view shows stays at the pane's top, and gives way to the one before it as the scroll reaches it; a click scrolls to the command. A plugin, over OSC 133's marks; the actions on a command's output stay F5a's.
- **Distribution**, moved from F6 on 1 November 2026: a DMG, signed, notarized and stapled, of `xtask dmg`; updates through Sparkle 2, from a signed feed at `lokyr.dev`; `just release`; a panic's backtrace in the log, the releases' dSYMs, Help › Report an Issue, and the third-party licenses' notices; the [versions](#versions). It is F3's second block, after the architecture, so that each later block ends with a notarized DMG that updates itself through Sparkle. F3's last tasks, the repository made public and the first public release, 1.0.0, come after F4.
- **Before 1.0.0**, moved there on 12 November 2026: ⌘-click on `path:line` opening the editor at the line, of its URL scheme, from F5c; the last command's output copied or selected, from F5a; inline images, OSC 1337 `File=` and a subset of kitty's graphics protocol, under a memory quota, from F5c; a Homebrew cask in the project's own tap, from F6; the documentation as a site at `lokyr.dev`, on GitHub Pages, in the style of its page, the updates' feed there too.
- **Cursor options**: smooth movement, `snappy` ([UI-AND-FEATURES](UI-AND-FEATURES.md#cursor)); the shape, the blink interval and smooth blinking come in F2.

- **What people expect of every terminal**, as a search of the major terminals' trackers found on 30 October 2026:
  - copy mode: a cursor of the keyboard's, to move and select in the scrollback and the screen, a first-party plugin, with the HostApi's selection by range, a scroll to a row and a cursor of the plugin's own;
  - the scrollbar, an overlay that the theme styles, with the search's marks;
  - shell integration, moved from F5a: the scripts injected for zsh, bash and fish, without touching the shells' startup files; jumping between prompts, OSC 133's marks; a notice when a long command ends, of its exit code and its duration, timed by its marks, without a timer;
  - the windows, tabs and splits restored as Lokyr starts again, with their directories, moved from F5b; their scrollback stays F5b's;
  - the Finder's service, New Lokyr Window Here, and a folder dropped on the Dock's icon;
  - CSI 2031, which tells programs that the color scheme changed;
  - the quick terminal's policy, out of the app into the `quick-terminal` plugin, once the HostApi has windows and hotkeys.

**Exit**:
- tabs: reorder, rename, drag;
- splits: resize, zoom;
- search over 100k lines in ≤ 150 ms;
- the whole iTerm2-Color-Schemes collection imports, Light/Dark keys and color spaces included;
- IME works in the find bar;
- every cursor option applies on hot reload, and with smooth blinking and movement on, the latency and idle budgets still hold;
- a plugin's floating panel, the find bar with its options, works with the keyboard, the input method and VoiceOver;
- Gradle's progress shows under the titlebar and on its tab;
- the sticky header follows the commands through a scroll;
- a plugin on a thread of its own slows no frame;
- the notarized DMG installs, and Sparkle updates one release to the next;
- budgets green.

### F4 — Plugin ecosystem

Before 1.0.0, after F3's daily features, as 0.8 and 0.9, so that the first public release has third-party plugins that anyone installs from the registry. Its breakdown is a task of F3's plan, after 0.7; its exit joins F3's at the exit review before 1.0.0.

- **Luau host**:
  - API 0.1;
  - `plugin-host-luau`, with one VM per plugin, capabilities, the memory limit and the watchdog;
  - the Luau front end and its type definitions, generated from the Rust types;
  - the conversion of Luau's tables to the view's `Node`, which bounds its depth itself, as `Node`'s drop, clone and comparison recurse before the tree's check, and takes a node's `role` and `label`, as the reviews of F3's `ui-core` asked; and of Luau's tables to the SDK's `Data`, of the events and the states, within `Data::DEEPEST` levels as it converts them, as a later review of F3 asked;
  - the conformance suite, and the hostile plugins in CI.
- **Sleip**:
  - `new`, `check`, `test`, `dev`;
  - `add` from a path, from git, and then from the registry;
  - `remove`, `update`, `list`, `search`, `info`, `publish`, which opens the registry's pull request, `gc` and `doctor`, each of `--json`; the accounts' commands wait for registry v1;
  - the shared `pkg-model` formats.
- **Plugins reloaded at once**, without IPC: the app watches the plugins installed and a `sleip dev` folder, and turns a plugin that changed off and on again, as `enabled` does.
- **The packages' service**, for Lokyr's own plugins, of Sleip's commands of `--json`; its page, the `plugin-manager`'s, comes in F3b: until then Sleip's command line installs, updates, removes and lists the plugins.
- **`snap`**, a reference third-party plugin, in [its own repository](https://github.com/sephiroth74/sleip-snap), as VS Code's CodeSnap: an image of the selection, of the screen or of a command's output, in a window's frame; written in Luau as a third party would, published to the registry, with its own config, its capabilities, and the host's `image` service.
- **`awake`**, a reference third-party plugin, in Luau, in [its own repository](https://github.com/sephiroth74/sleip-awake): the Mac kept awake, always or while programs run, from a button beside the window's buttons; the host's request of a power assertion, its capability `keep-awake`, and a slot of the titlebar's buttons.
- **Registry v0** (static), ed25519 signatures, templates, a guide for plugin authors, of a minimal practical example, a plugin that works, step by step: a repository of the index, publishing by pull request, the archives in its releases, the index and the site on GitHub Pages at `pkg.lokyr.dev`, and the keys that Sleip trusts.

**Not in F4**: the plugins' network and processes, refused until F6; a canvas of drawing primitives; packages of themes, as the app holds the collection and reads the web's themes as they are; the guide for theme authors is F4's.

**Exit**:
- the `sleip new → check → dev` loop works;
- a published plugin installs on another Mac and activates without a restart;
- the hostile test plugins are stopped.

### F3b — Settings and themes

After 1.0.0, as 1.1 and 1.2: the settings window and its pages, then themes made, duplicated and imported in the app, their interface's colors of rules that name each other, faint text, the cursor guide, and the settings' Keys page. IPC, the remote CLI, the MCP server and the agents' hooks, planned here before, are [put off](#put-off-ipc-mcp-and-the-agents-hooks).

- **The settings window**: a window of its own, "Settings", a little larger than System Settings, one at most, of no terminal, the pages of Lokyr's own plugins as tabs across the top and the chosen page below them, each page's own parts in a sidebar of its own where it needs one, opened by each page's command; ⌘, stays the config file in the text editor.
- **The config's page**, `settings`, a first-party plugin, generated from the config's keys and the guide's text, with the fonts, the colors, the keys' bindings and a file with an error, moved from F3 on 7 November 2026.
- **The `plugin-manager`'s page**, a first-party plugin of the packages' service: the installed plugins, their capabilities and updates, and the registry's search, to install, update, turn off or remove, moved from F4 on 11 November 2026.
- **Themes made in the app**: the Themes page's New… of Lokyr Light's or Lokyr Dark's values, every key written, Duplicate… and View › New Theme from Current… of an existing theme, each used and opened in the editor; Import… of `.itermcolors` and `.toml` files, several at once, and Show in Finder. Themes stay out of Sleip and the registry, as the web gives many, which Lokyr reads as they are.
- **The keys' bindings**, a page of their own, Keys, beside Settings and Themes.
- **The themes' rules**: each interface color of a rule that names the terminal's colors and other tokens, as data, which the authors' guide shows; a theme's token, a color or an expression, reaching every token whose rule names it; a theme of the terminal's colors alone colored as before; New… and Duplicate… writing every other token as a comment of its rule; a name that Lokyr does not know told.
- **iTerm2's faint text and cursor guide**: dim text drawn at its opacity, and a band across the cursor's row, of the theme's color; an HDR cursor, brighter than white on a display of extended dynamic range, studied first.

**Exit**:
- the settings window edits every key of the config, the keys' bindings, the themes and the plugins;
- a theme made of Lokyr's defaults, one duplicated and themes imported, chosen on the Themes page;
- budgets green.

#### Put off: IPC, MCP and the agents' hooks

Of no phase nor version: whether Lokyr becomes an MCP server at all is decided later, of the use that agents make of terminals then. Agents run commands of their own shell; a terminal's MCP server helps where a process lives on, where the work stays in sight and where a command's end and exit code count, and it opens the widest door into the panes. The designs stay, as [SECURITY.md](SECURITY.md#ipc) has them:

- **IPC and the remote CLI** (`lokyr cli …`), moved from F5b: the socket and its checks of [SECURITY.md](SECURITY.md#ipc).
- **The MCP server**: `lokyr +mcp`, over stdio, which the agent starts and which talks to the app through the socket; the app opens no port.
- **Its tools**: the windows, tabs and panes; a pane's screen and scrollback; a tab or a split that runs a command; the command's end and its exit code (OSC 133); text and keys sent to a pane; the working directory.
- **An agent's scope**: its own pane and the panes that it opened; another pane after a confirmation; the `[mcp]` section of the config ([SECURITY.md](SECURITY.md#mcp)).
- **The agents' hooks**: `lokyr +notify`, which they call for an exact state, and `lokyr +agent-hooks <agent>`, which prints the lines that their config takes.

### F5a — The programs' status, the prompt, the tabs and blocks

Ordered by what people ask of terminals, as the trackers of fifteen terminals and multiplexers told in November 2026.

**1.3, the programs' status, the prompt and the tabs**:
- **The Program Status Protocol**, OSC 7501, with iTerm2's OSC 21337 and OSC 99's notifications: a program tells its state, working, blocked and why, done or failed, its progress and a message, which the tab, the agents' list and the notifications show; Claude Code, Codex and a dozen agents emit it since October 2026, the guesses of a program's output and Claude Code's installed hook staying for those that do not.
- **A click at the prompt** moves the shell's cursor there, and a drag selects in the command line, of OSC 133's click events, the shell's own line editor kept.
- **The tabs**: the last one used, ⌃Tab; pinned tabs; a closed tab given back for a while, its program still running; tab groups, named and colored, which the windows restored keep.
- **Hints**, in the `links` plugin: the links, paths, hashes and patterns of the screen picked by the keyboard, to open or copy, moved up from F5c.
- **Small asks**: the window's opacity toggled by a key, and the quick terminal of a double-tapped modifier.

**1.4, blocks and smooth scrolling**:
- **Warp-style blocks**, on OSC 133's marks, of the shell's own line editor:
  - command and output grouped together, past F3's sticky header;
  - actions: copy, select, the command's details, rerun, from the sticky header's menu and the context menu, with the lines' marks ([UI-AND-FEATURES](UI-AND-FEATURES.md#the-panes-context-menu));
  - the look: the selected block and the one under the pointer tinted, a sticky header of the block's own prompt rows, and a blank row between blocks as an option;
  - a block shared as an image, `snap`'s.
- **Smooth scrolling**, off by default: the trackpad and the Magic Mouse move the view by pixels, with macOS's momentum; a mouse wheel's step glides over its rows; the scroll bar's knob moves by pixels. The keys' scrolls stay whole rows, and the view stops at the scrollback's top and at the screen. While the view moves, a frame at every refresh, eased toward where the scroll takes it; none at rest.
- **Two plugins of the registry**, published by the project as examples for authors: the scrollback, or a command's output, opened in the editor; the focused pane's folder and its git branch in the status bar, whose plugins' views take its start, its center or its end.
- **The controls polished**: a switch for the settings' on and off, the controls' sizes, focus ring and states made alike, of macOS's look, and the controls that the settings' pages lack.
- **A plugin that replaces another** in the same place, as the blocks replace the plain sticky header: the other plugin off while it is on, and back as it goes, of nothing written to the config.

#### Moved to 1.8: ssh integration

Planned for 1.4, then put off to 1.8, with the remote hosts below: `ssh` in your shell giving each session a `TERM` that its host knows, Lokyr's terminfo installed on a host when you ask for it, from the Shell menu, and the shell's integration installed there with it, so that the blocks, the gutter's marks and the jumps between prompts work in a remote shell. Before 1.8, a session over ssh is one long command to Lokyr.

### F5b — Sessions and iTerm2 power features

**1.5, sessions**:
- **The scrollback restored** with the windows, which F3 restores: each pane's rows, their styles, wrapping, links and the commands' marks, saved at the quit beside `windows.json` in files readable by their owner alone, within `[scrollback] limit`, the rows of the protected input left out, `[app] restore-scrollback`, off by default, as what the panes showed may hold a secret, shown above the new shell's prompt under a line of the session's date; the processes themselves new, as their survival is F7's mux daemon.
- **Named sessions**: a session of windows, tabs and splits, the others' windows hidden, their programs running; a switcher in the palette of the open sessions, the layouts, the folders of `[sessions] folders` and the recent ones, a folder opening a session there; the last two toggled; every session back after a quit; and saved layouts of windows, tabs, splits, folders and commands.
- **Input broadcast** to the panes of a tab or a window, the host's, the input method's text and pastes too, of a ring on the panes that take it, a pane left out from its context menu.
- **Floating panes** over a tab's splits, moved and resized by the mouse, shown and hidden together, a pane of the splits floated and a floating one put back from the context menu, kept with their tab; and popups that run a command and close, as fzf's or lazygit's, of a binding's `pane.popup`.
- **The plugin API 0.1.7**: the sessions, the broadcast's state, a tab's floating panes, and popups that plugins open of `workspace-write` and `pty-write` together.

**1.6, automation and the search**:
- **Shortcuts and AppleScript**, of a first-party plugin that the host bridges, of no socket:
  - Lokyr's actions in the Shortcuts app and Spotlight: a new window, tab or split of a folder, a command and environment variables; a command line run at the prompt, text sent, a key pressed as the user presses it, mouse clicks, moves and scrolls over a cell; a terminal focused, closed, found by its title or folder and its details read; the quick terminal shown or hidden; a command of the registry, or an entry of the palette, run; a session switched to, a layout opened, a pane's text or selection read.
  - A scripting dictionary of windows, tabs and terminals, of their ids, names, folders and contents, and of commands that create, split, send text and keys, execute a command line, focus, close, count, test and perform any command.
  - A consent to control: each app, by its code signature, asks once before its first request, Shortcuts once, and a program in one of Lokyr's own terminals once a pane, Don't Allow by default.
- **Search**: the find bar's filter, the matching lines alone, of new output's too as it comes, a blank line between their runs; and Find in All Tabs, ⇧⌘F, a search of every pane of the session's windows, of the find bar's options, Return going to the match with the find bar there.
- **The plugin API 0.1.8**: the menu bar's items, a new pane's folder and environment variables, keys and mouse events sent to a pane, a search's matches' rows alone in a pane's view, and the automation's requests for Lokyr's own plugins.
- **Memory and startup**: a hidden session's windows give their surfaces back until they show again; the first window shows some 7 to 11 ms sooner.
- **Releases**: each made by the CI as its branch merges into `main`, which tags it there, of a release's pull request that drafts it, of the maintainer's approvals ([Releasing](releasing.md)).

**1.7, triggers and the panes as cards**:
- **Triggers**: patterns of the programs' output, each a regular expression and an action, that highlight the text, tell the line in a notification, mark it in the gutter or run a command; matched as each line ends, on a thread of the session's own, of no cost until one is configured; written in the config's `[triggers]` or in the settings window's Triggers section; a full-screen program's screen not matched ([Triggers](triggers.md)).
- **The panes as cards**: each pane of a tab of more than one a card of rounded corners and a thin border, a gap of the window's background between them, which a drag moves to resize them; its header of the program's icon, of programs, languages and AI agents, the pane's title and its folder, and the pane's actions as buttons on the card that has the keyboard, which stands out; floating panes and popups alike; the look of before kept as `[plugins.splits] look = "plain"` ([Windows and tabs](windows-and-tabs.md#split-a-tab-into-cards)).
- **Blocks and the settings**: whether a running command's prompt rows stay pinned over what it draws, Blocks' `header-while-running`; a setting dimmed while another's value leaves it of no effect, with a note of the value that it applies with; the settings window's text a step larger.
- **The plugin API 0.1.9**: the panes' look, a pane's title of its parts, the programs' icons of the headers, and whether a running command's prompt rows stay pinned.

**1.7.1**: fixes, of a triage of the known issues; a plugin's popup, and a tab, pane, window or session that a third-party plugin opens, waiting for a pause in the typing; and the releases' measures in tiers, of what each release's changes can move.

**1.8, remote hosts**:
- **The ssh integration**, as above: Lokyr's terminfo and the shell integration of zsh, bash and fish on the hosts where you install them, from Shell › Install Lokyr Integration on Host…, and taken away from them by its Remove item, so that a remote shell has its blocks, marks, jumps and folder, and a remote pane's title tells its host ([Shell integration](shell-integration.md#ssh-sessions)).
- **Tailscale**: the tailnet's hosts in a Connect to Host… list of the command palette, a new tab of `ssh` to one; a file dropped on a tailnet host's pane sent by Taildrop. Lokyr runs Tailscale's command line on ask alone, never at rest.
- **A remote `file:line`**: a `path:line` link that a remote pane prints opens in the editor on the host, where the editor can.
- **The context menu**: a read-only pane and annotations of the selection, of their items ([UI-AND-FEATURES](UI-AND-FEATURES.md#the-panes-context-menu)), the broadcast's items having come in 1.5; snippets, texts kept by a name and pasted again, of a plugin of the registry, `sephiroth74/snippets`, published with 1.8.0 rather than built in; a trigger is written in the settings window since 1.7, rather than made of the selection.
- **A password typed**: a lock shown at the cursor while the input is protected, as a password is typed at a prompt.
- **Animations**: a floating pane, a popup and a split pane animate as they open and close, and a pane as it zooms; a tab dragged out of its bar grows into its card and shrinks back. On by default, turned off by a setting or by the system's Reduce Motion, and nothing runs at rest.
- **Held keys**: a setting that makes a held letter repeat, in place of the system's accents.
- **The settings window**: its sidebar's sections in three groups, Lokyr's, the bundled plugins' and the installed plugins', each under its heading and in its titles' order.
- **The plugin API 0.1.10**: a remote pane's host and folder, and the host that its `ssh` connects to; the tailnet's hosts and the ssh config's; a remote file opened at its line in an editor that reaches the host; and a list's headings.

#### Put off: a remote pane's `localhost` links

Planned for 1.8, then put off, of no version yet: a `localhost` link that a server on a remote host prints, opened on the Mac through a forward of the pane's ssh connection whatever the server listens on, or rewritten to the host's name, `[links] remote`. Until it comes, such a link opens as printed, on the Mac.

**1.8.1**: fixes, of a triage of the known issues; the output of a program that keeps a status line on the last row kept in the scrollback; a plugin's save panel and the keys that it presses waiting for what you do; the Settings window's least size and a search on its Themes page; and Lokyr's terminal core on crates.io.

**1.9, tmux**:
- **tmux -CC**: tmux windows and panes become native tabs and splits, of tmux 3.2 or later, local or over ssh. Lokyr's actions on tabs and splits act on tmux, and tmux's own show in Lokyr; detached as the window closes or Lokyr quits, and a local session attached again at the next start.
- **The settings' lists as tables**: a list of the Settings page, such as the folders of the sessions' switcher, a table of a row each, edited in place, with add and remove buttons, and a folder's row chosen in the open panel.
- **The Themes page's cards** fill the Settings window's width, as many to a row as fit, more as the window grows.
- **Notices**: a notice longer than its card's two lines ends them with a Show More link, which shows the whole text.
- **The commands' headers**: the pill of the command header and of Blocks without the thin line across the pane, `pill-line = false`.
- **The plugin API 0.1.11**: whether a tab shows a window of tmux's; a folder chosen in the open panel, of no capability; a row of a view that wraps its children onto as many lines as its width takes, each as wide as the others; and the icon `remove`.

**1.9.1**: fixes, of a triage of the known issues; tmux's tabs telling a session that ended, keeping a small pane's size and hiding a password's prompt; a swipe kept on its pane; the find bar across a full-screen program's screens and what was printed since; composed text and Indic scripts in the cells that the shells count; and a third-party plugin's typed keys held within its own panel.

**1.10, the command line's suggestions**, beside F5c's graphics and feel, by two plugins in the app, `suggestions` and `completions`, over requests of the public plugin API:
- **A suggestion of the history**, on by default: the rest of a command that you ran before, dimmed after the cursor, first the last one that you ran in the pane's folder, then the last one anywhere, of a key cap at the line's end that names the key that takes it, → by default. It comes from the commands that Lokyr keeps, with their folder, and from the shell's history file. Off in a shell that shows its own suggestions, and never while the input is hidden, such as a password's.
- **A completion popup**: below the cursor as you ask for it, with ⌥Escape or ⌃Space, or as you type where you turn that on, a list of the folders and files of the pane's folder, the commands of your `PATH`, the history, and, in zsh, the options, subcommands and values that its own completion knows, each with what it does. Tab at zsh's prompt opens it too where you turn that on.

**1.11, profiles and encodings**, planned for 1.8, then for 1.9 and 1.10, and put off to 1.11, their purpose and their features to be studied first:
- **Profiles**: profiles with automatic switching, by directory or by host, the host that the shell reports or that `ssh` reaches, of a pane's colors, its tab's color and its encoding.
- **Encodings**: the encodings other than UTF-8, per profile, as a conversion in the session ([VT-CORE](VT-CORE.md#session-session)).
- **A remote host's widths**: the cells that a Linux host's shell counts for composed text, as the profile of that host tells them.

### F5c — Graphics and feel

**1.10**:
- **Images**, past F3's OSC 1337 `File=` and kitty graphics' subset of direct transmission: sixel, kitty graphics' Unicode placeholders for tmux, its animation and relative placements, and the files of its transmission.
- **Feel**: the cursor's trail, in the window server's animation as the cursor's slide; kitty's drag and drop protocol (OSC 72); a background image.
- **Choosing a font**: `lokyr +list-fonts`, beside `+show-config` and `+validate-config`, which since F2 lists the system's families and their styles as `[font]` names them, as text, with `--monospace` for the fixed-pitch families and `--family` for a family's styles alone, draws each family in its own face with a line of samples, as images that the terminal shows.
- **Links and selection**, in the `links` plugin: smart selection, with its actions in the context menu, and Quick Look for a link ([UI-AND-FEATURES](UI-AND-FEATURES.md#the-panes-context-menu)); semantic history in a terminal editor, as `$EDITOR`, once plugins start processes (F6).
- **Themes**, beside F5c: a theme of your own renamed in the Themes page; and a Theme Editor online, a page of `lokyr.dev` that makes a theme's file in the browser, of the app's own colors' rules, to import in the app.
- **The settings window**: a slider for the values that go up to 1, such as the window's opacity, and the background image's file chosen in the open panel.
- **The plugin API 0.1.12**, of both: the line typed at the prompt and its changes; the commands run before that go on after it; what completes its word, from the files, the `PATH` and the pane's own zsh, and a completion typed; a line suggested at the prompt, and the shell's own suggestions put to rest; a plugin's own binding taken away; the contexts of a prompt, of its shell, of a suggestion and of a panel's selected item, for a binding's `when`; the keys of four clicks and of a force click; a file chosen in the open panel, and a file shown in the Finder, of no capability and of `open`; a theme renamed; a slider, a list with no item selected, and the icons `file` and `symbol-constant`.

**1.10.1**: fixes, of a triage of the known issues; a tab that shows that a shell script runs in it; images that fill several large displays all shown; a large paste in tmux's tabs behind the keys; a trigger's highlights kept while a full-screen program shows; VoiceOver's words of a wrapped line; the icon and the language chosen from a menu, with five icons in clay; and a plugin's calls and declarations held within a bound.

### F6 — Plugin API 1.0 and hardening

- Stabilize the plugin API as 1.0, in both front ends.
- **The plugins' network and processes**: `net:<host>` through the app to the bundle's `sleip net-helper`, and `process-spawn`, of a decision of their own.
- Complete the docs: user guide, plugin author guide, reference.
- Fix bugs and harden; reconfirm the final names.
- **Distribution**: Homebrew's own cask repository, once Lokyr meets its rules of notability. The DMG, the updates and the cask of the project's own tap came in F3, and the menu's Install Command Line Tools…, which links `lokyr` and `sleip` into `/usr/local/bin`, in F4.

### F7 — After 1.0

**Linux**:
- **A spike first**: a single-pane Wayland + GL window, used to extend the thin traits for Linux.
- **`platform-wayland`** with full CSD:
  - resize edges, cursors, window menu;
  - tiled states, fractional scaling;
  - text-input-v3, clipboard and primary selection.
- **Other backends**:
  - `platform-x11` with XIM;
  - `render-gl`;
  - `font-freetype` (fontconfig + FreeType + HarfRust);
  - `keymap-linux`.
- **Packages**: deb, rpm, AppImage, AUR, Nix.
- **Exit**: the macOS E2E suite is also green on GNOME, KDE, sway and X11.

**Everything else**:
- **Registry v1**, with a web UI and Sigstore.
- **Windows**: ConPTY, Win32, DirectWrite, D3D11.
- **Multiplexing**: a mux daemon and SSH domains; the shells surviving the app's quit, a crash or an update, which F5b's restored scrollback does not give.
- **Memory**: lz4 compression of the scrollback.
- **Extensibility**: custom shaders; AI plugins, an assistant with an LLM among them, and a Warp-style input editor.

## Versions

Releases are `X.Y.Z`, nightly and beta builds `X.Y.Z-YYYYMMDD`, release candidates `X.Y.Z-rc.N`.

| Version | Contents |
|---|---|
| 0.2–0.7 | F3's blocks, on its branch: 0.2 the architecture, 0.3 the distribution, 0.4 `ui-core`, 0.5 the plugins' plumbing, 0.6 the plugins, 0.7 the daily features; a fix takes the patch |
| 0.8–0.9 | F4's blocks, before 1.0.0: 0.8 the Luau host and Sleip's own loop, 0.9 the registry, and `snap` and `awake` published |
| 1.0.0 | macOS MVP (F3) and the plugin ecosystem (F4), the first public release, the repository made public, under the MIT license, with the agents on their tabs, which come after F4, and a path's line in the editor, the last command's output, inline images, a Homebrew cask, and the documentation's site at `lokyr.dev`, on GitHub Pages, with the updates' feed; semantic versioning from here: patch, minor and major |
| 1.1 | The settings window, of the `plugin-manager`'s page and the config's (F3b's first block) |
| 1.2 | Themes made, duplicated and imported in the app, their colors of rules that name each other, faint text, the cursor guide, and the settings' Keys page (F3b's second block) |
| 1.3 | The programs' status of OSC 7501, a click at the prompt, the tabs' management and groups, hints (F5a's first block) |
| 1.4 | Warp-style blocks, smooth scrolling, and two plugins of the registry (F5a's second block) |
| 1.5 | The scrollback restored, named sessions and layouts, broadcast input, floating panes and popups (F5b's first block) |
| 1.6 | Shortcuts and AppleScript, the search's filter and a search of every tab, releases made by the CI (F5b's second block) |
| 1.7 | Triggers, and the panes as cards (F5b's third block) |
| 1.8 | Remote hosts over ssh and Tailscale, a remote pane's `file:line` in the host's editor, the context menu's items, the panes' animations (F5b's fourth block) |
| 1.9 | tmux -CC, the settings' lists as tables, and the Themes page's cards flowing to the window's width (F5b's fifth block) |
| 1.10 | All of kitty's graphics and sixel, the cursor's trail, drag and drop, a background image, smart selection and Quick Look (F5c); the command line's suggestions of the history and its completions (F5b); a theme renamed and a Theme Editor online |
| 1.11 | Profiles and encodings, and a remote host's widths (F5b) |
| 1.x | The plugin API 1.0 (F6): stable plugin API in both front ends, complete docs, no open critical bug for three months; a major only for a change that breaks what people rely on |
| later | Linux (F7), registry v1 |

The plugin API has its own version, `plugin-sdk`'s, experimental until its 1.0 ([PLUGIN-SYSTEM](PLUGIN-SYSTEM.md#versioning)).

## First code files

**F0**

| File | Contents |
|---|---|
| `Cargo.toml` | Workspace, `[workspace.dependencies]`, `[workspace.lints]`, profiles (`panic = "unwind"`, LTO in release) |
| `rust-toolchain.toml` | Pinned stable toolchain and targets (`aarch64-apple-darwin`, `x86_64-unknown-linux-gnu` for CI) |
| `deny.toml` | Licenses, advisories, bans (HTTP/TLS only where allowed, via `wrappers`; no async runtime) |
| `justfile` | `build`, `test`, `lint`, `bench`, `fuzz`, `bundle` |
| `.github/workflows/ci.yml` | macOS arm64 (everything) and Linux x86_64 (platform-independent crates) |
| `tools/xtask/src/main.rs` | `check-deps`, later `gen-dist`, `ucd`, `terminfo`, `bundle` |
| `tools/bench/` | Harness for startup, idle and memory |
| `spikes/wasmtime-notarized/` | The F0 plugin-runtime spikes (wasmtime, LuaJIT, Luau), outside the workspace |

**F1**

| File | Contents |
|---|---|
| `crates/vt-core/src/parser/{mod,table,scan}.rs` | State machine, tables, fast path |
| `crates/vt-core/src/page/{cell,row,page,list,style,pin}.rs` | Paged grid |
| `crates/vt-core/src/terminal/{mod,modes,csi,sgr,osc,reports}.rs` | State and sequences |
| `crates/vt-core/src/unicode/{width,grapheme}.rs` | Tables generated from the UCD |
| `crates/vt-core/src/input/{keyboard,kitty,mouse}.rs` | Input encoding |
| `crates/pty/src/{lib,unix}.rs` | PTY and fork+exec |
| `crates/session/src/{lib,io,snapshot}.rs` | I/O thread and snapshots |
| `crates/search/src/{lib,literal,regex}.rs` | Search engine |
| `tools/replay/src/main.rs` | `lokyr-replay` |
| `fuzz/fuzz_targets/parser.rs` | First fuzz target |
| `crates/vt-core/tests/recordings/` | Recorded sessions and their `insta` snapshots |

## Open questions

Closed before 1.0.0: the license, MIT; the domains, `lokyr.dev` alone, of the updates' feed and of the registry's `pkg.lokyr.dev`; the names, which neither Homebrew's formulae and casks nor crates.io, npm or PyPI held on 12 November 2026; the marks of Lokyr and Sleip, checked by hand in the US, Europe and the world's registers the same day.

| Question | When to decide |
|---|---|
| An atomic store for the watchdog's interrupt in the vendored Luau, or Luau's guarantee that the race is harmless | F4 |
| The buffers for bulk data between the host and Luau plugins, and how the Luau type definitions are generated from the Rust types | F4 |
| The threads of the Luau plugins' executor: one, a fixed pool, or, for third-party plugins, a pool that grows: a thread at the start, one more as all of them hold calls under way, up to a bound, and an idle one ending after a while; each plugin one call at a time, its VM on one thread at a time. First-party plugins on a thread of their own have one each ([PLUGIN-SYSTEM](PLUGIN-SYSTEM.md#execution-model)) | F4, with the executor |
| Branch protection on `main`: CI enabled again, of the free minutes of a public repository, and a ruleset that requires its `macos` and `linux` checks | When the repository goes public |
| Flatpak for Linux, where the sandbox makes launching host shells awkward | F7 |
