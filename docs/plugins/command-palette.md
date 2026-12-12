# `command-palette`: the command palette

<sub>`lokyr/command-palette` · bundled · [source](../../plugins/command-palette)</sub>

A panel near the top of the window that lists Lokyr's commands, the plugins' too, ranks them as you type, and runs the one you choose: a large search field, «Execute Command…», above a thin line and the list.

## The palette

- **⇧⌘P** opens it, its field taking the keys; ⇧⌘P on an open palette gives its field the keys again.
- **It lists** the commands that run without an argument and that the menus enable now: Copy shows only where there is a selection, as its menu item does. Each shows its title, and its keys at its end, as key caps · Since 1.4.
- **It lists the menu bar's items too** that run a command with an argument, as the Shell menu's Split Right, Split Down and Select Pane Above, each with its title and keys as the menu shows them: `split right` finds Split Right, ⌘D. An item that the menu dims is left out, as are the context menu's items, which act on the cell that you click. · Since 1.6
- **As you type**, it ranks them by a fuzzy match of your letters in their order, by each command's title first, then its name, as `tabs.new`, its keys, as `⌘T`, and its plugin: `nt` finds New Tab, `⌘F` finds Find…. A word's first letters and letters in a row count more.
- **The commands that you ran last** come first while the field is empty, and before the others of the same match as you type; Lokyr keeps the last twenty.
- **The first command is selected** as it opens; **↑ and ↓** move through the list while you type; **Return**, or a click on a command, runs it and closes the palette. The command under the pointer is highlighted.
- **Escape**, or a click outside it, closes it, running nothing.

## The theme picker

- **Choose Theme…**, in the View menu and in the palette, opens the palette of the themes of the appearance in force, light or dark: the files of your themes' folder, the themes that Lokyr holds and its own two, the one in force first, marked Current.
- **As you move** through the list, or type, the selected theme shows at once, in place of the one in force.
- **Return**, or a click, names it in your config's `[theme]`, `light` or `dark` as the appearance is; **Escape** shows the theme in force again. To choose the other appearance's theme, switch the appearance first, in View › Appearance.

## The agents' list

- **Window › Show Agents…**, ⌥⇧⌘A, opens the palette of the AI agents of every window, as [`[agents]`](../CONFIGURATION.md#agents) finds them: those that wait for you first, the longest waiting at the top, then those done, those at work, and those that have shown nothing yet.
- **Each** shows its program and what it asked, as "claude: Claude needs your permission to use Bash", or its tab's title, and at its end its state and how long it has been in it.
- **As you type**, it finds them by their programs, their messages and their tabs' titles; **Return**, or a click, brings the chosen agent's pane forward, with its tab and its window.

## The sessions' switcher

- **Window › Sessions › Switch Session…**, ⌃⌘S, opens the palette of your [sessions](../sessions.md): those open first, the one you used last at the top, the one that shows marked Current; then your layouts; then folders, those that [`[sessions] folders`](../CONFIGURATION.md#sessions) lists, then those where your shells worked last, marked Recent, each with the folder that holds it, your home folder as `~`. Sessions with no name show as Untitled Session, then Untitled Session 2 and on, in the order you opened them. · Since 1.5
- **As you type**, it finds the sessions by their names, the layouts by theirs, and the folders by their names and paths, the best match first: `ui` finds the folder `ui` before Untitled Session. When two match as well, the sessions come first, then the layouts, then the folders.
- **Return**, or a click, switches to the session you chose. A folder opens a session there, named after it, its first window's shell in the folder; a folder that a session was opened in already switches to that session instead, and doesn't show among the folders.

## The hosts' picker

- **Shell › Connect to Host…**, ⇧⌘K, opens the palette of the hosts that you can reach with `ssh`: your tailnet's hosts first, while Tailscale runs, those online at the top, then the hosts that your `~/.ssh/config` names. · Since 1.8
- **Each** shows its system's icon and its name, and at its end where it comes from: Tailscale SSH for a tailnet's host that takes it, Tailnet for another, SSH Config for your config's. A tailnet's host that is offline tells when it was seen last, as "Seen 3 h ago".
- **Your config's hosts** are the names of its `Host` lines, and of the files that its `Include` lines name in `~/.ssh`, but the patterns, as `*.example.com`, and the negations, as `!bastion`. Lokyr reads the names alone: it runs none of the config's lines. A config slow to read, such as one in a cloud's folder that is not on the Mac yet, keeps nothing waiting: the picker opens at once, and its hosts show as the read ends. · not released yet
- **As you type**, it finds a host by its name, and a tailnet's host by its MagicDNS name, its addresses and its system too: `linux` finds your Linux hosts.
- **Return**, or a click, opens a new tab that connects to the host you chose; **Option-Return** opens a split beside the pane, and **Shift-Return** a new window. Lokyr types `ssh` and the host at the new shell's first prompt, a tailnet's host by its MagicDNS name, so that your shell's `ssh` runs, with your config, keys and agent.
- **With no host**, the line under the field tells why when Tailscale has none to give: stopped, logged out, or not answering.

## Commands

<!-- commands: lokyr/command-palette -->

| Command | Menu | Default keys | What it does |
|---|---|---|---|
| `command-palette.open` | View › Command Palette… | ⇧⌘P | Opens the palette in the window that has the focus |
| `command-palette.theme` | View › Choose Theme… | | Opens the theme picker, of the themes of the appearance in force |
| `command-palette.agents` | Window › Show Agents… | ⌥⇧⌘A | Opens the agents' list, of every window's AI agents, the most urgent first |
| `command-palette.sessions` | Window › Sessions › Switch Session… | ⌃⌘S | Opens the sessions' switcher, of the sessions open, then the folders of your config and your shells · Since 1.5 |
| `command-palette.hosts` | Shell › Connect to Host… | ⇧⌘K | Opens the hosts' picker, of your tailnet's hosts and your ssh config's, and connects to the one chosen in a new tab, a split or a new window · Since 1.8 |
| `command-palette.move` | — | ↑, ↓ while `command-palette.focused` | Moves the list's selection, by its argument `delta`, a whole number of items |

<!-- commands end -->

## Turning it off

```toml
[plugins.command-palette]
enabled = false
```

The palette and its commands go, with their keys: ⇧⌘P then does nothing in Lokyr.

## Permissions

It runs any command as yours, as the menus and the keys do, and reads the whole list of the commands, with each one's plugin, keys and context, and the menu bar's items: the capability `user-commands`, of a very high risk, as running any command can type into the shell. A palette of a third party would ask for it when you install it. Its theme picker previews and names a theme, of `appearance-write`. Its agents' list reads the agents of the panes, which tell the programs that run, of `process-read`, and brings a pane, its tab and its window forward, of `workspace-write`. Its sessions' switcher reads the folders where your shells worked, of `process-read`, and switches sessions or opens one, of `workspace-write`. Its hosts' picker reads your tailnet's hosts, of `tailnet-read`, and the names of your ssh config's hosts, of `fs-read` of `~/.ssh/config`; it opens the tab, the split or the window, of `workspace-write`, looks at the new shell's command line, of `terminal-read`, and types `ssh` there, of `pty-write`.
