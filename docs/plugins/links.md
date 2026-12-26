# `links`: ⌘-click and hints open links and paths, and four clicks select them

<sub>`lokyr/links` · bundled · [source](../../plugins/links)</sub>

A ⌘-click on text opens what the text points to: the link that the program gave it, with [OSC 8](https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda), or the URL or the path that the text holds there. From the keyboard, its hints label what the pane shows, for a letter or two to open it. [Links](../links.md) shows how to use them.

## What it does

- **⌘-click** opens the link, the URL or the path under the pointer, and a path with its line, such as `src/main.rs:42`, at that line in your editor, as [Open a link with ⌘-click](../links.md#open-a-link-with--click) and [Open a path at its line](../links.md#open-a-path-at-its-line-in-your-editor) show. While you hold ⌘, the link under the pointer is underlined and the pointer is a pointing hand.
- **A force click** and ⌘Y show the file, the folder or the web page under the pointer in Quick Look, without opening it, as [Look at a file or a page without opening it](../links.md#look-at-a-file-or-a-page-without-opening-it) shows · not released yet.
- **The pane's context menu** opens the link, copies its address, selects the whole thing there, shows it in Quick Look, shows its file in the Finder, or opens a window or a tab in its folder, as [Use the context menu](../links.md#use-the-context-menu) shows.
- **Hints**, ⇧⌘E, label every URL, path, git hash and IP address on the screen, for a letter or two to open, copy, type or select it, as [Label links with hints](../links.md#label-links-with-hints) shows. Patterns of your own join them, as [Add your own patterns](../links.md#add-your-own-patterns) shows. · Since 1.3
- **Four clicks** select the whole URL, path, address or hash under the pointer, or a match of your own patterns, as [Select a whole URL, path or address](../mouse-and-selection.md#select-a-whole-url-path-or-address) shows · not released yet.

## Commands

<!-- commands: lokyr/links -->

| Command | Default keys | What it does |
|---|---|---|
| `links.open` | ⌘-click | Opens the link, the URL or the path at the cell clicked, as above |
| `links.copy` | | Copies what `links.open` would open at the cell: the link, the URL, or the path from `/` |
| `links.smart-select` | Four clicks | Selects what the cell is part of, whole: the link's text, the URL, the path with its line, the address, the hash, a match of your patterns, or the text between quotes · not released yet |
| `links.quick-look` | A force click, ⌘Y | Shows the file, the folder or the web page at the cell in Quick Look; a key takes the cell under the pointer · not released yet |
| `links.reveal` | | Shows the file or the folder of the path at the cell in the Finder, selected · not released yet |
| `links.new-window` | | Opens a window whose shell starts in the folder of the path at the cell, or in the folder that holds its file |
| `links.new-tab` | | Opens a tab, after the others, as `links.new-window` does a window |
| `links.hints` | ⇧⌘E | Shows the hints of the pane, a pick doing its `action`: `"open"` by default, `"copy"`, `"type"` or `"select"` · Since 1.3 |
| `links.hints-action` | Tab, ⇧Tab while `links.focused` | Moves what a pick does by its `delta`, through open, copy, type and select · Since 1.3 |

<!-- commands end -->

The first seven take the cell's `column` and `row`, and the pane's context menu lists them, as Open Link, Copy Link Address, Make Smart Selection, Quick Look, Show in Finder, New Window at Folder and New Tab at Folder, each dimmed where the cell holds nothing that it takes: a URL of the web has no folder. A match of your patterns with a `url` opens as a link does, unless a longer URL or path holds it · not released yet. A link's `file:` URL of this Mac, of no host, of `localhost` or of the Mac's name, as `ls --hyperlink`, ripgrep and `fd` write it, opens and has its folder; one of another machine opens not.

A key that you bind to one of the seven, as `"ctrl+o" = "links.open"`, runs it on the cell under the pointer, in the pane that has the keyboard, and with ⌘ held `links.quick-look` looks in the pane under the pointer · not released yet.

## Configuration

The questions that a link asks are the app's own keys, in [`[links]`](../CONFIGURATION.md#links): `urls` and `files`, each `"ask"` by default. The hints' are the plugin's, in [`[plugins.links]`](../CONFIGURATION.md#pluginslinks): `hints`, your patterns, and `alphabet`, the letters of the labels. The patterns of the four clicks are there too, in `smart-selection` · not released yet.

## Turning it off

```toml
[plugins.links]
enabled = false
```

A ⌘-click then selects, as a click does, holding ⌘ underlines nothing, four clicks select the line, as three do, and a force click and ⌘Y do nothing.

## Permissions

It reads the terminal's text around the click, and the pane's view for its hints, and the folder of the program in the foreground, for a relative path; draws the hints' labels over the pane, opens what it finds with its application, or shows it in Quick Look, writes the clipboard, as Copy Link Address copies, selects, and types a hint into the pane, as the hints' Type does.
