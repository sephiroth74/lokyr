# Command suggestions

<sub>macOS · zsh, bash · on by default · the `lokyr/suggestions` plugin · [`[plugins.suggestions]`](CONFIGURATION.md#pluginssuggestions) · not released yet</sub>

As you type a command, Lokyr shows the rest of one that you ran before, in faint text after the cursor. Press → to accept it, Escape to hide it, or keep typing to leave it out. The commands of the folder that you are in come first, so the suggestion follows the project that you work on.

## Try it

Run a command that takes a while to type:

```sh
echo "Lokyr suggests this line"
```

Then type `ec` at the next prompt. The rest of the line shows after the cursor, in faint text, with → in a small key cap at its end. Press →: the whole line is at the prompt, as if you had typed it. Press Return to run it.

## What it gives you

- **This folder's commands first**: the last command that you ran in this folder and that starts with what you typed, however long ago. Then the last one that you ran in any other folder, then the last one in your shell's own history file.
- **Commands that worked**: a command that ended with an error isn't suggested, so a typo doesn't come back. One that you stopped is, such as a server that you end with ⌃C, or a `git log` that you quit before its last page.
- **A host's own commands over ssh**: at the prompt of a host that has [Lokyr's integration](shell-integration.md#install-the-integration-on-a-host), the suggestions are the commands that you ran on that host, and never your Mac's.
- **No wait as you type**: Lokyr looks for the command while your keys go on to the shell, and shortens the suggestion in the same frame that shows the key.
- **Text that isn't there until you accept it**: a suggestion is never in the pane's text, so a copy, a search and a program's screen don't hold it.

## Accept a suggestion

- Press **→** to accept the whole suggestion.
- Press **⌥→** to accept its next word alone.

Both type the text for you, so the shell takes it as it takes your keys, and [Broadcast Input](windows-and-tabs.md#type-into-several-panes-at-once) sends it to the other panes too. Nothing runs until you press Return.

The two keys belong to the suggestion only while it shows, with the cursor at the end of the line. Anywhere else they go to the shell, which moves its cursor as always. When you hold → to reach the end of a line, it stops there: press it again to accept the suggestion.

To accept a suggestion with another key too, such as ⌃F, bind it in your config:

```toml
[keys]
"ctrl+f" = "pane.take-suggestion"
```

With no suggestion to accept, that key goes to the shell too. The key cap shows your own key.

## Hide a suggestion

Press **Escape** to hide the suggestion that shows. The line stays as you typed it, and Tab, → and Return do what they do without a suggestion. The suggestions are back as soon as the line changes.

Lokyr keeps that Escape for itself, so your shell doesn't see it. If you press Escape as a prefix, such as Escape then B to go back a word, press it twice while a suggestion shows, or use [Option as Meta](CONFIGURATION.md#option-as-meta).

In the vi mode of zsh and bash, Escape always goes to your shell, which needs it to change mode. To hide a suggestion there, choose **Hide Suggestion** in the key cap's menu, or bind another key:

```toml
[keys]
"ctrl+g" = { command = "pane.hide-suggestion", when = "suggestion" }
```

## Leave a command out

A command of your history that you don't want to see again can go for good. Click the key cap at the end of the suggestion, or right-click it, and choose **Forget This Command**. Lokyr leaves it out from then on, even when your shell's history file holds it, until you run it again.

To keep a command out from the start, type a space before it: Lokyr never keeps a command that starts with a space.

**Clear Command History…**, in the same menu and in the [command palette](plugins/command-palette.md), forgets every command that Lokyr kept, once you confirm it. [Your command history](shell-integration.md#your-command-history) tells what Lokyr keeps and where.

## Turn suggestions off

Click the key cap and choose **Turn Off Suggestions**, turn the plugin off on the settings window's Plugins page, or set in your config:

```toml
[plugins.suggestions]
enabled = false
```

The [completions](completions.md) list the commands that you ran too, so Lokyr goes on keeping them until you turn both off. The ones that it kept stay: choose Clear Command History… in the command palette to remove them.

## Use Lokyr's suggestions in place of zsh-autosuggestions

zsh-autosuggestions draws its own suggestion after the cursor, and Lokyr's waits behind it. To see Lokyr's instead, set in your config:

```toml
[plugins.suggestions]
replace-zsh-autosuggestions = true
```

From each shell's next prompt, zsh-autosuggestions rests in Lokyr's panes, and you see Lokyr's suggestion with its key cap. Your `~/.zshrc` stays as it is, and so do your other terminals. When you turn Lokyr's suggestions off, zsh-autosuggestions is back at the next prompt.

It needs the [shell integration](shell-integration.md). A shell inside tmux, or on a host over ssh, keeps its own suggestions.

## Settings

- [`enabled`](CONFIGURATION.md#pluginssuggestions): whether Lokyr suggests commands.
- [`replace-zsh-autosuggestions`](CONFIGURATION.md#replace-zsh-autosuggestions): whether zsh-autosuggestions rests while Lokyr suggests.

The faint text takes the opacity of the terminal's faint text, [`[text] faint-opacity`](CONFIGURATION.md#faint-opacity).

## Commands and keys

| Command | Default keys | What it does |
|---|---|---|
| `pane.take-suggestion` | →, while a suggestion shows | Accepts the suggestion |
| `pane.take-suggestion-word` | ⌥→, while a suggestion shows | Accepts its next word |
| `pane.hide-suggestion` | Escape, while a suggestion shows | Hides the suggestion until the line changes |
| `history.forget` | | Forgets a command, by its line |
| `history.clear` | | Forgets every command that Lokyr kept, once you confirm it |

A binding of yours can hold only while a suggestion shows, with `when = "suggestion"`, as [Bindings](CONFIGURATION.md#bindings) tells.

## How it works

Your shell marks where its prompt ends, with the [shell integration](shell-integration.md), so Lokyr reads the line that you type from the pane itself. At each change it tells the plugin, which asks for the commands that start with your text, and Lokyr draws the first one's rest after the cursor. The search runs on a thread of its own, so your keys never wait for it.

The suggestion takes as many rows as it needs below the cursor's, where they are empty. It stops before a right prompt and at the pane's last row, with `…` in place of what has no room; you accept the whole line all the same.

## Limits

- **fish** suggests commands by itself, so Lokyr shows no suggestion in it.
- **A shell that shows a suggestion of its own**, such as zsh with zsh-autosuggestions, hides Lokyr's while its own shows after the cursor. [Use Lokyr's in its place](#use-lokyrs-suggestions-in-place-of-zsh-autosuggestions).
- **zsh's vi mode** shows no suggestion in the command mode, where → is zsh's.
- **A shell without marks** shows none: Lokyr needs the [shell integration](shell-integration.md), which macOS's own `/bin/bash` gets only when you add it by hand.
- **No suggestion shows** while the shell hides what you type, such as a password, while an input method composes a character, right after an Escape that goes to your shell, which waits for the key that goes with it, while you are scrolled back, in copy mode, or in a read-only pane.
- **Escape** hides no suggestion in the vi mode of zsh and bash, nor over ssh, where it goes to the shell. Hide Suggestion in the key cap's menu does everywhere.
- **A command that failed** can still come from your shell's own history file, which doesn't say how a command ended, when you ran it outside Lokyr.
- **A command of several lines** is neither suggested nor kept, and a line that you started on a second row of a loop gets no suggestion.
- **Programs with a prompt of their own**, such as `python3` or an agent, get none: only your shell's prompt does.

## Troubleshooting

### No suggestion ever shows

**Why**: the shell doesn't mark its prompt, or it is fish, or the plugin is off.

**Fix**: turn the shell integration on, or set it up by hand, as [shell integration](shell-integration.md#set-it-up-by-hand) explains. On the settings window's Plugins page, check that `lokyr/suggestions` is enabled.

**Check**: run `echo hello`, then type `ec`. The rest of the line shows after the cursor.

### → moves the cursor rather than accepting the suggestion

**Why**: another binding of yours, or your shell's own suggestion, has the key: the text after the cursor is the shell's.

**Fix**: look for `"right"` in the `[keys]` of your config. With a zsh plugin that suggests commands, use its own key, or [use Lokyr's suggestions in its place](#use-lokyrs-suggestions-in-place-of-zsh-autosuggestions).

**Check**: the suggestion has a key cap at its end, which only Lokyr's shows.

## See also

- [Completions](completions.md)
- [Shell integration](shell-integration.md)
- [Your command history](shell-integration.md#your-command-history)
- [`[plugins.suggestions]` in the configuration guide](CONFIGURATION.md#pluginssuggestions)
