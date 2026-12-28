# Completions

<sub>macOS · zsh, bash · on by default · the `lokyr/completions` plugin · [`[plugins.completions]`](CONFIGURATION.md#pluginscompletions) · not released yet</sub>

Press ⌥Escape at the prompt, and a popup under the word shows what completes it: files, folders and commands, then the commands that you ran before. In zsh it also lists what each command takes, such as git's subcommands and options, and says what they do. Pick one with the arrow keys, and it is at the prompt as if you had typed it.

## Try it

Type the start of a path at the prompt, and press ⌥Escape:

```sh
ls /usr/
```

The popup lists the folders of `/usr`. Press ↓ to reach `lib/`, then Tab: the line reads `ls /usr/lib/`, and the popup goes on with what that folder holds. Press Escape to close it, and Return to run the line.

In zsh, type `git ` with a space after it, and press ⌥Escape: the popup lists git's subcommands. Type `ls -` instead, and it lists the options of `ls`, each with what it does.

## What it gives you

- **Files and folders** of the path that you type, from the folder that your shell is in. After `cd`, the folders alone.
- **Commands**, once you type a letter of the first word: the programs of your shell's `PATH` and the shell's own commands, such as `export`.
- **What a command takes**, in zsh: its subcommands, its options with what they do, and their values, such as the branches after `git switch`. They come from your own zsh, so the popup knows the completions that you installed and your aliases.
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
| Return | Inserts the selected item, then a space, so that you type the next word; closes the popup |
| Tab | Does the same, but on a folder, or an option that takes a value, such as `--color=`, goes on into it |
| Escape | Closes the popup |

A folder, an option that takes a value and a command that you ran before get no space. A click on an item inserts it as Return does. Lokyr types the text for you, so your shell takes it as it takes your keys, and [Broadcast Input](windows-and-tabs.md#type-into-several-panes-at-once) sends it to the other panes too. Inserting an item never runs the line.

After Tab on a folder, no item is selected: Return runs the line as it is, ↓ moves into the list, and Tab takes its first item.

## Use Tab in zsh

By default Tab stays your shell's: zsh shows its own list, or the menu of a plugin such as fzf-tab. To have Lokyr answer Tab at zsh's prompt, set in your config:

```toml
[plugins.completions]
replace-zsh-tab = true
```

Type `cd ` or `git `, and press Tab. Lokyr asks your zsh what completes the word:

- **One completion**: Lokyr inserts it at once, and the line is ready for the next word.
- **Several**: the popup opens, its first item selected. Press Tab or Return to insert it, or ↓ to reach another.
- **None**: the Tab goes to zsh, which does what it does without this setting.

Tab goes straight to zsh on an empty line, in the middle of a word, and while [Broadcast Input](windows-and-tabs.md#type-into-several-panes-at-once) is on. In bash, in fish, over ssh and in programs such as vim, nothing changes.

The popup narrows down by the start of a name. It has no fuzzy search, no preview and no selection of several items: if you use those in your zsh plugin's menu, leave the setting off and keep ⌥Escape for the popup.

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

A popup that opens by itself lists files, folders and commands alone. To see the options and the arguments that zsh knows, press ⌥Escape: finding them can run a program, such as `git`, so Lokyr does it when you ask.

## Settings

- [`enabled`](CONFIGURATION.md#pluginscompletions): whether the completions are on.
- [`as-you-type`](CONFIGURATION.md#as-you-type): whether the popup opens by itself.
- [`replace-zsh-tab`](CONFIGURATION.md#replace-zsh-tab): whether Tab at zsh's prompt is Lokyr's.

## Commands and keys

| Command | Default keys | What it does |
|---|---|---|
| `completions.show` | ⌥Escape, ⌃Space, at the prompt | Opens the popup, or closes it |
| `completions.complete` | Tab, at zsh's prompt, with `replace-zsh-tab` | Inserts the only completion, or opens the popup |
| `completions.move` | ↓, ↑, while the popup shows | Moves the selection by `delta` items |
| `completions.insert` | Return, Tab, while the popup shows | Inserts the selected item; with `goes-on = true`, as Tab does, goes on into a folder |
| `completions.close` | Escape, while the popup shows | Closes the popup |

**Edit › Show Completions** and the [command palette](plugins/command-palette.md) open the popup too. To open the popup with another key, bind the command at the prompt alone, so that programs still get the key:

```toml
[keys]
"ctrl+." = { command = "completions.show", when = "pane.prompt && !pane.fish" }
```

## How it works

Your shell marks where its prompt ends, with the [shell integration](shell-integration.md), so Lokyr reads the line that you type from the pane itself. It looks through the folders on a thread of its own, for a fifth of a second at most, so your keys never wait for it. It reads no folder until you ask for the popup, or have it open as you type.

In zsh, your key also asks the shell in the pane. The shell makes a copy of itself, which runs the same completion functions that Tab runs, and sends Lokyr what they find. The copy ends once it has answered, when you run a line, or after five seconds. Your prompt stays free meanwhile, and nothing that goes wrong in the copy reaches it. While you type on, Lokyr narrows the list that it has, and asks your shell again only at the next word.

When zsh takes longer than a third of a second, the popup shows the files and folders that Lokyr found, then what zsh tells takes their place. With `replace-zsh-tab`, Tab waits for zsh's answer alone.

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
- **zsh's vi mode**: in the command mode, the keys are zsh's, and no popup opens. Press `i` or `a` to type again, and Lokyr's keys are back.
- **A shell without marks** shows none: Lokyr needs the [shell integration](shell-integration.md), which macOS's own `/bin/bash` gets only when you add it by hand.
- **A folder of a network volume** is not listed, because it can take long to answer.
- **In bash**, the popup lists files, folders, commands and your history: no options. A word that bash works out gets no names, such as `$HOME/src` or `*.rs`.
- **A completion of zsh's that takes more than five seconds** is stopped, and the popup keeps what Lokyr found on your disk.
- **Keys that you type right after Tab**, with `replace-zsh-tab`, reach the line before zsh's answer does. Lokyr then completes the word as it is by then, or nothing once you began another word.
- **zsh corrects no typing mistake here**: the popup lists what goes on from what you typed, even when your zsh completes approximate words.
- **A folder of more than 10,000 entries** shows a part of them, and the popup lists 256 names at most. Type a letter more to see the others.
- **Files whose name starts with a dot** show once you type the dot.

## Troubleshooting

### The popup never opens

**Why**: another app or macOS has the key, or the shell doesn't mark its prompt, or it is fish. macOS takes ⌃Space when you have several keyboard layouts, and ⌥Escape once you turn on its Speak Selection.

**Fix**: try the other of the two keys, and Edit › Show Completions. If that is dimmed at the prompt, turn the shell integration on, or set it up by hand, as [shell integration](shell-integration.md#set-it-up-by-hand) explains. On the settings window's Plugins page, check that `lokyr/completions` is enabled.

**Check**: type `ls /` and press ⌥Escape. The popup lists your disk's folders.

### A command's options don't show

**Why**: the shell isn't zsh, or zsh has no completion for that command, or the popup opened by itself as you typed.

**Fix**: press ⌥Escape to ask zsh. When a tool comes with a zsh completion, install it as the tool's own documentation says, then open a new tab.

**Check**: type `ls -` and press ⌥Escape. The popup lists the options of `ls`.

### It says No Completions

**Why**: nothing on your disk and no command that you ran goes on from what you typed.

**Fix**: check the start of the word, such as a folder's name with a typing mistake.

## See also

- [Command suggestions](suggestions.md)
- [Shell integration](shell-integration.md)
- [`[plugins.completions]` in the configuration guide](CONFIGURATION.md#pluginscompletions)
