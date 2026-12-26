# Mouse and selection

<sub>macOS · on by default · [`[clipboard] copy-on-select`](CONFIGURATION.md#copy-on-select), [`[cursor] click-to-move`](CONFIGURATION.md#click-to-move), [`[window] smooth-scroll`](CONFIGURATION.md#smooth-scroll), [`[plugins.links] smart-selection`](CONFIGURATION.md#smart-selection)</sub>

Select text with the mouse as in any Mac app, by words, by lines or as a rectangle, and copy it. ⌘-click a link or a path to open it, click in the command line to move the cursor, scroll back through what programs printed, and drop files from the Finder to paste their paths.

## Try it

Run this command:

```sh
ls -l /
```

Double-click the word `usr` in the listing, press ⌘C, then ⌘V: the word pastes at the prompt. Hold ⌥ and drag down across the first column: a rectangle of the permissions is selected.

## What it gives you

- **Selection** by dragging, a word by a double click, a line by a triple click, and a rectangle with ⌥.
- **Four clicks** select a whole URL, path, address or hash, or text that a pattern of yours matches · not released yet.
- **Copy** with ⌘C, or as you let go of the button, as [`copy-on-select`](CONFIGURATION.md#copy-on-select) says.
- **⌘-click** on a link, a URL or a path opens it, a path with a line at that line in your editor.
- **A click in the command line** moves the shell's cursor there, with [shell integration](shell-integration.md). · Since 1.3
- **A context menu**, from a right click or a ⌃-click, to open a link or a man page, look up or search a word, and copy, paste or select.
- **Annotations**: a note on the text that you select, which shows when the pointer rests over it. · Since 1.8
- **Scrolling** through the scrollback with the wheel or the trackpad, by pixels with [`smooth-scroll`](CONFIGURATION.md#smooth-scroll) · Since 1.4.
- **Programs that take the mouse**, such as vim or htop, get your clicks, and ⇧ keeps them for the selection.
- **Files dropped** from the Finder paste their paths, ready for a command, or go to a program that asks for them, such as `yazi` · not released yet.
- **Files dragged out** of a program that offers them, such as `yazi`, to the Finder, another app or another pane · not released yet.

## Select text

Drag across the text to select the cells between where you press and where the pointer is.

- **A double click** selects a word. Spaces, tabs and these characters end a word: `'` `"` `│` `` ` `` `|` `:` `;` `,` `(` `)` `[` `]` `{` `}` `<` `>`. A path such as `src/main.rs` is one word.
- **A triple click** selects a line, joined across the rows that it wraps over.
- **Four clicks** select the whole thing under the pointer, such as a URL, as [Select a whole URL, path or address](#select-a-whole-url-path-or-address) describes · not released yet.
- **Dragging after a double or a triple click** goes on by words or by lines.
- **⌥ and a drag** selects a rectangle, such as a column of a table.
- **⇧ and a click** extends the last selection to the click.
- **Dragging past the window's top or bottom** scrolls, the faster the farther.
- **A click** takes the selection away.

Output that scrolls the text while you drag keeps the selection's start on its text. For a selection made with the keyboard, see [copy mode](plugins/copy-mode.md).

**Try it**: run `seq 1 100`, then drag from `90` past the window's top: the view scrolls up while the selection grows.

## Select a whole URL, path or address

<sub>Platforms: macOS · not released yet</sub>

Click four times in a row to select the whole thing under the pointer, ready to copy, without the brackets, the quotes or the full stop around it:

- **A URL**, such as `https://lokyr.dev/docs/` or `ssh://git@example.com/acme/app.git`, and the whole text of a link that a program shows.
- **A path** with its line and column, such as `src/main.rs:42:7`. A name with no slash, such as `Makefile`, or a quoted path with spaces is selected when the file is there.
- **A mail address**, such as `me@example.com`, and a file on another machine as `git` and `scp` write it, such as `git@example.com:acme/app.git`.
- **An IP address**, with its port or its network, such as `10.0.0.1:8080` or `2001:db8::/32`.
- **A hash**, such as a git commit's or a SHA-256 checksum, and a UUID.
- **Text between quotes**, when the pointer is over none of these.
- **Text of your own patterns**, as [below](#add-patterns-to-the-four-clicks).

Make Smart Selection in the [context menu](#use-the-context-menu) selects the same thing, and [`copy-on-select`](CONFIGURATION.md#copy-on-select) copies it too.

When more than one fits, the longest wins. When nothing does, the line that the third click selected stays selected.

What four clicks select is a selection like any other: ⌘C copies it, or letting go of the button does with [`copy-on-select`](CONFIGURATION.md#copy-on-select), and ⇧ and a click extend it. In a program that takes the mouse, such as vim, hold ⇧ as you click.

**Try it**: run this command, then click four times on `main`: `src/main.rs:42:7` is selected, without the parentheses. Then click four times on `lokyr`: the whole URL is selected.

```sh
echo "See https://lokyr.dev/docs/ (src/main.rs:42:7), or write to me@example.com."
```

### Add patterns to the four clicks

Add a table for each pattern under `[plugins.links.smart-selection]`, named as you like, with a [regular expression](https://docs.rs/regex/latest/regex/#syntax):

```toml
# A Rust or C++ name, such as std::fs::read_to_string.
[plugins.links.smart-selection.names]
pattern = '\w+(::\w+)+'

# An Amazon Resource Name, such as arn:aws:s3:::my-bucket/logs.
[plugins.links.smart-selection.arns]
pattern = 'arn:[\w:/.*-]+'
```

Add a `url`, and ⌘-click on a match opens it, `$0` standing for the whole match, as a [hint's `url`](links.md#add-your-own-patterns) does:

```toml
# A ticket number, such as PROJ-1234: four clicks select it, ⌘-click opens its page.
[plugins.links.smart-selection.tickets]
pattern = 'PROJ-\d+'
url = "https://jira.example.com/browse/$0"
```

It applies when you save the file. The patterns of the [hints](links.md#add-your-own-patterns) count too, so you don't need to write them twice. A pattern that doesn't read is left out, and a notice reports why. The [`smart-selection`](CONFIGURATION.md#smart-selection) key of the configuration guide lists the rules, and the settings window adds and changes the patterns too, under Hints and Smart Selection in its Links section.

**Try it**: add the first table to your config and save it. Run `echo "use std::fs::read_to_string;"`, then click four times on `fs`: `std::fs::read_to_string` is selected.

### Change the gesture

Four clicks are a binding of [`[keys]`](CONFIGURATION.md#bindings), `quadruple-click`, so you can turn them off, or ask for a modifier:

```toml
[keys]
"quadruple-click" = false                      # four clicks select the line, as three do
"alt+quadruple-click" = "links.smart-select"   # four clicks with ⌥ held select the whole thing
```

## Copy what you select

Press ⌘C to copy the selection, as in other Mac apps. With [`copy-on-select`](CONFIGURATION.md#copy-on-select) on, letting go of the button copies it, and a double click on a word copies the word. What an item of the [context menu](#use-the-context-menu) selects, such as Make Smart Selection or Select Command Output, is copied too · not released yet; the word that the right click itself selects is not, so that Paste still has what you copied before.

```toml
[clipboard]
copy-on-select = true   # a selection by the mouse copies its text as it ends
```

The text that Lokyr copies joins the rows of a line that wrapped, drops the spaces at the end of each line, and keeps each row of a rectangle a line of its own.

**Try it**: select two lines of `ls -l /`, press ⌘C, then run `pbpaste`: the two lines print, without trailing spaces.

## Open links and paths with ⌘-click

Hold ⌘ and move the pointer over a link, a URL or a path: Lokyr underlines it and shows the pointing hand. Click to open it: a URL in your browser, a file in its app, a folder in the Finder, and a path with a line, such as `src/main.rs:42`, at that line in your editor. [Links](links.md) tells what Lokyr finds and how to open it from the keyboard.

To see a file or a web page without opening it, force click it, or point at it and press ⌘Y: [Quick Look](links.md#look-at-a-file-or-a-page-without-opening-it) shows it over the window · not released yet.

**Try it**: run `echo https://lokyr.dev/docs/`, then ⌘-click the address: it opens in your browser.

## Click in the command line

<sub>Platforms: macOS · Since 1.3</sub>

With [shell integration](shell-integration.md), a click in the command line moves the shell's cursor there, like in a text field. Select part of the command line and press Delete to remove it, or type to replace it. [`[cursor] click-to-move`](CONFIGURATION.md#click-to-move) turns both off.

**Try it**: type `echo hello world` without pressing Return, click on the `w`, then type `X`: the line reads `echo hello Xworld`.

## Use the context menu

A right click, or a ⌃-click, opens a menu at the pointer:

- **Open Link**, **Copy Link Address**, **New Window at Folder** and **New Tab at Folder**, for the link, the URL or the path under the pointer, as [Links](links.md#use-the-context-menu) describes.
- **Make Smart Selection** selects the whole thing under the pointer, as [four clicks](#select-a-whole-url-path-or-address) do, and **Show in Finder** shows a path's file or folder there · not released yet.
- **Open man Page for “ls”** opens a window of the man page that the selection names, such as `ls` or `ls(1)`, and **Search man Page Index** looks its words up among the man pages.
- **Look Up** shows the selection's definition in macOS's dictionary, and **Search the Web** searches for it, as [`search-engine`](CONFIGURATION.md#search-engine) says.
- **Copy**, **Copy Command Output**, **Paste**, **Select All**, **Select Command Output** and **Clear**.
- **Annotate…** adds a note to the selection, and over an annotation, **Edit Annotation…** and **Remove Annotation** change its note or remove it, as [Annotate text](#annotate-text) describes. · Since 1.8
- **Read-Only**, ticked while the pane takes none of your input, as [Make a pane read-only](windows-and-tabs.md#make-a-pane-read-only) describes. · Since 1.8
- **Install Lokyr Integration on Host…** and **Remove Lokyr Integration from Host…**, last, while the pane runs an `ssh` session, as [Install the integration on a host](shell-integration.md#install-the-integration-on-a-host) describes. · Since 1.8

The menu also lists the bundled plugins' items, and dims an item that would do nothing: **Pane**, a submenu that splits the pane right, left, down or up, moves it to a tab or a window of its own, or closes it, and, while [Blocks](blocks.md) is on, **Block**, a submenu of the actions on the block under the pointer, which takes Copy Command Output and Select Command Output in. A click on a selection keeps it for the menu; a click elsewhere selects the word under the pointer.

A plugin that you install adds its own items, such as **Save Selection as Snippet…** of `sephiroth74/snippets`, which keeps the selected text by a name and pastes it again from Edit › Paste Snippet…; `sleip add sephiroth74/snippets` installs it. · Since 1.8

**Try it**: run `echo grep`, right-click the word `grep`, and choose Open man Page for “grep”: a window of `grep`'s manual opens.

## Annotate text

Select some text, then right-click it and choose Annotate…, or choose Edit › Annotate…. Type a note, such as why a line of a build's log matters, and press Annotate. A dotted line marks the text, and the note shows when the pointer rests over it for a second. · Since 1.8

- **To change the note**, right-click the marked text and choose Edit Annotation…. A note that you empty removes the annotation.
- **To remove it**, right-click the marked text and choose Remove Annotation.
- **It follows its text** while output scrolls it up into the scrollback, and when the window's width changes and the lines wrap again.
- **It goes with its text**: when the scrollback drops the text's rows, when you clear the pane, or when a program writes over the text.
- **It comes back** with the scrollback that [`[app] restore-scrollback`](CONFIGURATION.md#restore-scrollback) keeps when Lokyr quits.
- **Its color** is the theme's [`annotation`](themes/authoring.md) token, a yellow that keeps its contrast with the background.

A pane keeps 1024 annotations at most, of 500 rows at most each, and a note keeps 1024 characters. Annotations cost nothing while a pane has none.

**Try it**: run `echo build failed: error E0308`, double-click `error`, right-click it and choose Annotate…. Type `mismatched types` and press Annotate, then rest the pointer over `error`: the note shows.

## Scroll

The wheel and the trackpad scroll through the scrollback, the rows that went up past the screen's top. In a program that takes the whole screen, such as `less` or `man`, they scroll the program's text instead, as its arrow keys do.

A swipe on a trackpad or a Magic Mouse scrolls the pane or the panel where it began, and so does its glide after you lift your fingers, even when the pointer moves over another pane, or a list comes under it as a page scrolls · Since 1.9.1.

**Try it**: run `seq 1 500` and scroll up with the trackpad: the earlier numbers come back. Then run `man ls` and scroll: the manual's page moves. Press `q` to quit it.

### Scroll by pixels

<sub>Platforms: macOS · off by default · Since 1.4</sub>

With [`[window] smooth-scroll`](CONFIGURATION.md#smooth-scroll) on, the text follows your fingers on a trackpad or a Magic Mouse pixel by pixel, rather than a row at a time, and keeps gliding when you lift them. A mouse wheel's step glides over its rows instead of jumping. A click, a selection and a ⌘-click take the text where you see it, even halfway through a row.

- **The keys** still scroll by whole rows, such as Page Up and Page Down and the jumps between prompts.
- **A program that takes the wheel**, such as `less` or vim, still gets whole steps. Hold ⇧ to scroll the scrollback by pixels anyway.
- **An even pace**: the text moves at every refresh of the display while it scrolls, easing toward where your fingers take it, so that it moves smoothly even when the trackpad's events come unevenly. It stops where your fingers took it, a moment after them.
- **The ends**: the text stops at the top of the scrollback and at the screen, with no bounce.
- **Dragging a selection** past the window's top or bottom scrolls by whole rows, keeping the part of a row where you left the text.
- **The scroll bar**: dragging its knob moves the text by pixels, and a click on its track glides a page, or to the spot clicked, as macOS's Click in the scroll bar to setting says. Hold the click on the track, and the pages go on until the knob reaches the pointer · Since 1.6.1

```toml
[window]
smooth-scroll = true   # the trackpad and the wheel scroll by pixels
```

**Try it**: turn `smooth-scroll` on, run `seq 1 500`, and scroll up slowly with two fingers: the numbers move by pixels. Flick and lift your fingers: the text glides to a stop.

## Programs that take the mouse

A program can ask for the mouse, such as vim with `set mouse=a`, htop or tmux. It then gets your clicks, the right button's too, and the wheel, and the pointer becomes an arrow over its window. Hold ⇧ to select, open the menu or scroll the scrollback anyway.

A swipe on the trackpad keeps to the direction that it starts in, up and down or left and right, and so does the glide after you lift your fingers. A swipe up that drifts sideways sends such a program no steps left or right · Since 1.7.1.

**Try it**: run `less --mouse /etc/services` and drag across the text: nothing is selected, as `less` takes the mouse. Hold ⇧ and drag: the text is selected. Press `q` to quit.

## Drop files and text

Drag files from the Finder onto a pane: their paths paste at the cursor, each quoted for the shell where it needs it, such as `'/Users/me/My Notes.txt'`, and followed by a space. Dropped text pastes as a paste would, asking first as [`confirm-paste`](CONFIGURATION.md#confirm-paste) says.

The drop goes to the pane under the pointer, which takes the keyboard · not released yet. Before, it went to the pane that had the keyboard, wherever you dropped.

**Try it**: type `ls -l ` at the prompt, drag a file from the Finder onto the pane, and press Return: `ls` lists the file.

On a pane whose `ssh` session runs on a host of your tailnet, a drop of files opens a menu instead: Paste Paths, or [Send with Taildrop](shell-integration.md#send-files-with-taildrop), which sends the files to the host. · Since 1.8

### Drop onto a program

Some programs ask for what you drop on them, such as the file manager `yazi`, and `kitten dnd`. Lokyr then gives them the files, and types no path · not released yet:

- **The program decides**: the pointer shows a plus sign over a place where it copies what you drop. Where it takes nothing, the files slide back as you let go of them, and nothing is pasted.
- **The pane under the pointer** gets the drop, whichever pane has the keyboard.
- **Images, web links and other data** go to a program that asks for their type. Lokyr takes such a drag over no other pane, unless it holds text too, which pastes.
- **Hold ⇧** as you drop to paste the paths, as if the program had not asked.
- **Over ssh**, a program such as `kitten dnd` receives the files themselves through the terminal: their names and their contents, folders and links too, but not where they are on your Mac. The transfer goes on while you type.

**Try it**: run `yazi`, and drag a file from the Finder over its middle column. Two boxes appear, Drop to copy here and Drop to move here. Drop the file on the first: `yazi` copies it into the folder that it shows.

- **`yazi` over ssh finds no file**: it asks for the files' paths alone, and those of your Mac mean nothing on the server. Drop onto `kitten dnd` there instead. In a tab of [`tmux -CC`](tmux.md) it finds none either, even when tmux runs on your Mac, as Lokyr can't tell where the program runs.
- **Inside tmux, the paths paste**: tmux doesn't pass the programs' request on. In the tabs of [`tmux -CC`](tmux.md), it reaches Lokyr.

### Drag out of a program

Some programs let you drag what they show out of the pane, such as a file of `yazi` · not released yet. Press on it and move the pointer: Lokyr drags it as the Finder would, with the picture that the program gives. Drop it in the Finder, in another app, or on another pane.

- **Only you start a drag**, with the left button held down over the program. A program can't start one by itself.
- **Hold ⇧** as you press to select the text instead.
- **Press Esc** as you drag to cancel.
- **A copy or a move**: the program says which it allows, and the app that you drop on chooses. Where the program allows both, as `yazi` does, the Finder moves a file within the same disk and copies it to another. Hold ⌥ to copy.
- **The program's own pane** takes nothing of what you drag from it.

**Try it**: run `yazi`, press on a file in its middle column, and drag it onto the desktop with ⌥ held: the Finder copies it there.

- **Over ssh, files stay where they are**: Lokyr refuses to drag the files of a program that runs on another machine, or that may, as inside `ssh`, `docker` or the tabs of [`tmux -CC`](tmux.md). Their paths mean nothing on your Mac, or name another file there. An `ssh` that runs in the background of the same pane counts too: Lokyr can't tell which of the two writes. Text and links go out from everywhere.
- **At a password prompt**, and in a read-only pane, nothing is dragged.
- **Inside tmux, the text is selected**: tmux doesn't pass the programs' offer on.

## Settings

```toml
[clipboard]
copy-on-select = false       # true copies a selection as you let go of the button

[cursor]
click-to-move = true         # a click in the command line moves the shell's cursor

[plugins.splits]
focus-follows-mouse = false  # true gives the keyboard to the pane under the pointer

[window]
smooth-scroll = false        # true scrolls by pixels with the trackpad and the wheel
```

[`[clipboard]`](CONFIGURATION.md#clipboard), [`click-to-move`](CONFIGURATION.md#click-to-move), [`focus-follows-mouse`](CONFIGURATION.md#focus-follows-mouse) and [`smooth-scroll`](CONFIGURATION.md#smooth-scroll) tell more. [`[keys]`](CONFIGURATION.md#bindings) can bind the wheel, ⌘-click and four clicks to other commands too.

## Limits

- **No middle click paste**: macOS has no primary selection, so a middle click doesn't paste a selection.
- **The word's separators** are fixed, with no setting to change them. Four clicks with [a pattern of yours](#add-patterns-to-the-four-clicks) select what a double click splits · not released yet.
- **A program that takes the mouse** gets the right button too: hold ⇧ for Lokyr's menu.
- **No annotations on a program's own screen**, such as vim's or less's, which keeps no rows to mark. · Since 1.8
- **Annotations don't overlap**: Annotate… is dimmed while the selection holds annotated text. · Since 1.8

## Troubleshooting

### Dragging selects nothing

**Why**: the program in front takes the mouse, such as vim, htop or tmux.

**Fix**: hold ⇧ while you drag, or turn the program's mouse off, such as `:set mouse=` in vim.

**Check**: drag with ⇧ held: the text is selected.

### ⌘C copied nothing

**Why**: nothing was selected, or a program that takes the mouse got the drag.

**Fix**: select with ⇧ held, then press ⌘C.

**Check**: run `pbpaste`: it prints what you selected.

### A click in the command line doesn't move the cursor

<sub>Platforms: macOS · Since 1.3</sub>

**Why**: the shell has no integration, the program in front isn't a shell, or `click-to-move` is off.

**Fix**: see [Shell integration](shell-integration.md#a-click-in-the-command-line-doesnt-move-the-cursor).

## See also

- [Links](links.md)
- [Copy mode](plugins/copy-mode.md), to select with the keyboard
- [Shell integration](shell-integration.md)
- [Copy, paste and scrolling](plugins/core-actions.md)
