# `keymap-macos`: the default shortcuts

<sub>`lokyr/keymap-macos` · bundled · macOS · [source](../../plugins/keymap-macos)</sub>

The keys that macOS's apps have taught you, bound to Lokyr's commands and to the other bundled plugins': ⌘N opens a window, ⌘C copies, ⌘T opens a tab, ⌘F finds, a ⌘-click opens a link. It has no command of its own: it only binds keys, which the menus then show beside their items.

## What it binds

| Keys | Command |
|---|---|
| ⌘, | `app.settings`: opens your config file |
| ⌘Q | `app.quit` |
| ⌘N, ⇧⌘W, ⇧⌘I, ⌥⌘1 to ⌥⌘9 | `window.new`, `window.close`, `window.set-title`, `window.goto` |
| ⌘C, ⌘V, ⌘A, ⌘K | `pane.copy`, `pane.paste`, `pane.select-all`, `pane.clear` |
| ⌘=, ⌘+, ⌘-, ⌘0 | `font.bigger`, `font.smaller`, `font.reset` |
| ⌥⌘; | `window.toggle-cursor-guide`: the band across the cursor's row |
| ⌘U | `window.toggle-opacity`: a translucent window shown opaque, and back · Since 1.3 |
| ⇧⌘E, and Tab and ⇧Tab in the hints | `links.hints`, `links.hints-action`: the hints of what the pane shows, and what a pick does · Since 1.3 |
| ⇧⌘↑, ⇧⌘↓, ⌘Page Up, ⌘Page Down, ⌘Home, ⌘End | scrolling, by a line, a page, or to the top and the bottom |
| ⌘↑, ⌘↓ | the previous prompt and the next, of the commands that the shell marks; while [Blocks](../blocks.md) runs, the block of the prompt before or after, selected, `blocks.select-previous`, `blocks.select-next` · Since 1.4 |
| ↑, ↓, Escape, while a block is selected | the block before or after, and none, `blocks.select-previous`, `blocks.select-next`, `blocks.deselect` · Since 1.4 |
| →, ⌥→, while a suggestion shows | the [suggested command](../suggestions.md), whole or its next word, `pane.take-suggestion`, `pane.take-suggestion-word` · not released yet |
| Escape, while a suggestion shows | hides it until the line changes, `pane.hide-suggestion`; in the shells' vi mode and over ssh it goes to the shell · not released yet |
| ⌥Escape, ⌃Space, at the prompt | the popup of the [completions](../completions.md), `completions.show`; while it shows, ↑ ↓ Return Tab and Escape are its own · not released yet |
| ⌘-click | `links.open` |
| A force click, ⌘Y | `links.quick-look`: the file, the folder or the web page under the pointer, in Quick Look · not released yet |
| Four clicks | `links.smart-select`: the whole URL, path or address under the pointer · not released yet |
| ⌘F, ⌘G, ⇧⌘G | `search.open`, `search.next`, `search.previous` |
| ⇧⌘P, and ↑ and ↓ in the palette | `command-palette.open`, `command-palette.move` |
| ⌘T, ⌘W, ⇧⌘], ⇧⌘[, ⌃Tab, ⌃⇧Tab, ⌘1 to ⌘9, ⇧⌘← and ⇧⌘→ | the tabs: new, close, next, previous, by number, move |
| ⇧⌘T | `tabs.reopen`: the tab you closed last · Since 1.3 |
| ⌘D, ⇧⌘D, ⌥⌘ and an arrow, ⌘], ⌘[, ⌃⌘ and an arrow, ⇧⌘Return | the splits: split right or down, the pane in a direction, the next and the previous pane, resize, zoom |

The [commands' reference](../commands.md) lists every command with its default keys, and the [keys' table in the configuration guide](../CONFIGURATION.md#bindings) has every binding, with what each command does.

## Your own keys

Your `[keys]` come after these bindings, and win: bind a key to another command, or take a default away with `false`.

```toml
[keys]
"cmd+d" = false                       # no split on ⌘D
"cmd+shift+t" = "tabs.new"            # a second key for a new tab
```

A default of a command that is not there takes no key: with a plugin turned off, as `[plugins.links] enabled = false`, its keys go back to what they would do without it, a ⌘-click selects, as a click does, four clicks select the line, and a force click does nothing.

## Turning it off

```toml
[plugins.keymap-macos]
enabled = false
```

Every default key goes, so that your `[keys]` bind every key from nothing. The menus keep the system's own keys alone: ⌘H hides Lokyr, ⌥⌘H the other apps, ⌘M minimizes the window, and ⌃⌘Space shows the emoji and symbols.

## Permissions

None: it binds keys, and reads nothing of your terminals.
