# Completions

<sub>macOS · zsh, bash · on by default · the `lokyr/completions` plugin · [`[plugins.completions]`](CONFIGURATION.md#pluginscompletions) · not released yet</sub>

Press ⌥Escape at the prompt, and a popup under the word shows what completes it: files, folders and commands, then the commands that you ran before. Pick one with the arrow keys, and it is at the prompt as if you had typed it.

## Try it

Type the start of a path at the prompt, and press ⌥Escape:

```sh
ls /usr/
```

The popup lists the folders of `/usr`. Press ↓ to reach `lib/`, then Tab: the line reads `ls /usr/lib/`, and the popup goes on with what that folder holds. Press Escape to close it, and Return to run the line.

## What it gives you

- **Files and folders** of the path that you type, from the folder that your shell is in. After `cd`, the folders alone.
- **Commands**, once you type a letter of the first word: the programs of your shell's `PATH` and the shell's own commands, such as `export`.
- **The commands that you ran before**, under **History**, where the cursor is at the end of the line: those that start with the whole line, this folder's first, as the [command suggestions](suggestions.md) have them. On an empty line, your latest commands.
- **Names that your shell reads right**: Lokyr quotes a space or another special character as you started the word, so `My Files` becomes `My\ Files`, or stays plain between quotes.
- **A list that follows your keys**: type on, and the popup narrows down. It closes by itself when you end the word.

## Open the popup

Press **⌥Escape** or **⌃Space** at the prompt. Press it again, or press **Escape**, to close the popup.

The keys belong to Lokyr at the prompt of zsh and bash alone. In a program such as vim, and in fish, they go to the program.

### ⌃Space does something else

macOS uses ⌃Space to switch the input source when you have more than one keyboard layout, and then the key never reaches Lokyr. Press ⌥Escape instead, or turn the macOS shortcut off in System Settings › Keyboard › Keyboard Shortcuts › Input Sources.

In a shell, ⌃Space sets the mark that ⌃X ⌃X goes back to. If you use it, give the key back to your shell in your config, and open the popup with ⌥Escape:

```toml
[keys]
"ctrl+space" = false
```

## Insert an item

| Key | What it does |
|---|---|
| ↓, ↑ | Move to the next item, or to the one before, round the ends |
| Return | Inserts the selected item and closes the popup |
| Tab | Inserts the selected item, then a space, so that you type the next word; on a folder, goes on into it |
| Escape | Closes the popup |

A click on an item inserts it too. Lokyr types the text for you, so your shell takes it as it takes your keys, and [Broadcast Input](windows-and-tabs.md#type-into-several-panes-at-once) sends it to the other panes too. Inserting an item never runs the line.

After Tab on a folder, no item is selected: Return runs the line as it is, ↓ moves into the list, and Tab takes its first item.

## Show the popup as you type

By default the popup opens only when you press the key. To have it open by itself, set in your config:

```toml
[plugins.completions]
as-you-type = "parameters"
```

- `"parameters"` opens it for what follows a command, such as a file.
- `"always"` opens it for the command's name too.
- `"never"`, the default, leaves it to the key.

A popup that opens by itself selects nothing, so Return still runs your command. Press ↓ to move into it, or Tab to insert its first item. Press Escape to close it for the word that you are typing: it opens again at the next one.

## Settings

- [`enabled`](CONFIGURATION.md#pluginscompletions): whether the completions are on.
- [`as-you-type`](CONFIGURATION.md#as-you-type): whether the popup opens by itself.

## Commands and keys

| Command | Default keys | What it does |
|---|---|---|
| `completions.show` | ⌥Escape, ⌃Space, at the prompt | Opens the popup, or closes it |
| `completions.move` | ↓, ↑, while the popup shows | Moves the selection by `delta` items |
| `completions.insert` | Return, Tab, while the popup shows | Inserts the selected item; with `goes-on = true`, as Tab does |
| `completions.close` | Escape, while the popup shows | Closes the popup |

**Edit › Show Completions** and the [command palette](plugins/command-palette.md) open the popup too. To open the popup with another key, bind the command at the prompt alone, so that programs still get the key:

```toml
[keys]
"ctrl+." = { command = "completions.show", when = "pane.prompt && !pane.fish" }
```

## How it works

Your shell marks where its prompt ends, with the [shell integration](shell-integration.md), so Lokyr reads the line that you type from the pane itself. It looks through the folders on a thread of its own, for a fifth of a second at most, so your keys never wait for it. It reads no folder until you ask for the popup, or have it open as you type.

Lokyr doesn't run your shell's own completion scripts: it lists what is on your disk, not the options of each command.

## Turn completions off

Turn the plugin off on the settings window's Plugins page, or set in your config:

```toml
[plugins.completions]
enabled = false
```

Lokyr keeps the commands that you run for the completions and the [command suggestions](suggestions.md) alike: turn both off for it to keep none.

## Limits

- **fish** has completions of its own, so Lokyr shows none in it.
- **A host over ssh** shows the commands that you ran on that host as [suggestions](suggestions.md), and no popup, as its files are not on your Mac.
- **A shell without marks** shows none: Lokyr needs the [shell integration](shell-integration.md), which macOS's own `/bin/bash` gets only when you add it by hand.
- **A folder of a network volume** is not listed, because it can take long to answer.
- **A word that the shell works out** gets no names, such as `$HOME/src`, `*.rs` or an option that starts with `-`.
- **A folder of more than 10,000 entries** shows a part of them, and the popup lists 256 names at most. Type a letter more to see the others.
- **Files whose name starts with a dot** show once you type the dot.

## Troubleshooting

### The popup never opens

**Why**: another app or macOS has the key, or the shell doesn't mark its prompt, or it is fish. macOS takes ⌃Space when you have several keyboard layouts, and ⌥Escape once you turn on its Speak Selection.

**Fix**: try the other of the two keys, and Edit › Show Completions. If that is dimmed at the prompt, turn the shell integration on, or set it up by hand, as [shell integration](shell-integration.md#set-it-up-by-hand) explains. On the settings window's Plugins page, check that `lokyr/completions` is enabled.

**Check**: type `ls /` and press ⌥Escape. The popup lists your disk's folders.

### It says No Completions

**Why**: nothing on your disk and no command that you ran goes on from what you typed.

**Fix**: check the start of the word, such as a folder's name with a typing mistake.

## See also

- [Command suggestions](suggestions.md)
- [Shell integration](shell-integration.md)
- [`[plugins.completions]` in the configuration guide](CONFIGURATION.md#pluginscompletions)
