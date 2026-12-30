# Windows and tabs

<sub>macOS · on by default · the [`tabs`](plugins/tabs.md) plugin · [`[window]`](CONFIGURATION.md#window), [`[plugins.tabs]`](CONFIGURATION.md#pluginstabs), [`[app] restore-windows`](CONFIGURATION.md#restore-windows), [`[sessions]`](CONFIGURATION.md#sessions)</sub>

Open as many windows as you need, each with its own tabs, and move between them from the keyboard. Drag tabs to reorder them, to move them to another window or to split a pane, give them titles and colors of your own, and have your windows open again where you left them.

## Try it

Press ⌘T: the tab bar shows two tabs, the new one in front. Press ⌘1 to show the first tab again. Then drag the second tab out of the window and let go over the desktop: it opens in a window of its own, whose titlebar shows ⌥⌘2 at its right. Press ⌥⌘1: the first window comes forward.

## What it gives you

- **Windows** that you open with ⌘N and bring forward with ⌥⌘1 to ⌥⌘9, each showing its number in its titlebar.
- **Tabs** in a bar at the top or the bottom, or in a column on the left or the right, in three looks.
- **Drags** that reorder tabs, move them to another window, split a pane with them, or take them out to a window of their own.
- **Titles and colors** of your own for each tab, and marks that show what happens in the tabs you don't look at, as [the `tabs` plugin](plugins/tabs.md#the-bar) describes.
- **The tab you used before**, a press of ⌃Tab away. · Since 1.3
- **Pinned tabs**, kept at the start of the bar, and **groups** of tabs under a name and a color. · Since 1.3
- **A tab you closed**, back with ⇧⌘T. · Since 1.3
- **Your windows**, opened again as Lokyr starts, with their tabs and splits, when you turn it on.
- **Sessions**, groups of windows that you switch between, the others hidden with their programs running. · Since 1.5
- **Input broadcast** to every pane of a tab or a window, such as the same command on several servers. · Since 1.5
- **Read-only panes**, which take none of your input, such as a log that you follow. · Since 1.8
- **[Panes as cards](plugins/splits.md#the-panes)**: each pane of a split tab a card of rounded corners, with its program's icon, its title and its folder at the top, and the buttons of the pane with the keyboard. · Since 1.7
- **[Floating panes](floating-panes.md)** over a tab's splits, such as a scratch shell you show and hide with a key. · Since 1.5
- **[Popups](floating-panes.md#run-a-command-in-a-popup)**: a key of your own runs a command, such as `lazygit` or `fzf`, in a floating pane that closes as the command ends. · Since 1.5
- **A window that floats** above other apps, or one that you see through.
- **An image behind the text**, such as a photo or a pattern of your own. · Since 1.10
- **The [quick terminal](plugins/quick-terminal.md)**, a window that slides in from an edge of the screen over any app, at a key's press.

## Open and close windows

Press ⌘N, or choose Shell › New Window, to open a window. Its shell starts in the folder of the window you were in, as [`new-directory`](CONFIGURATION.md#new-directory) says. The first window opens where you last moved or resized one, as [`remember-frame`](CONFIGURATION.md#remember-frame) says, and later windows open a little down and to the right of the one you're in.

Press ⇧⌘W, or choose Shell › Close Window, to close the window with all its tabs. Lokyr asks first while a program other than a shell runs in it, such as vim or a build, because closing the window ends that program. A script, such as `./build.sh`, counts too · not released yet.

A pane closes when its shell exits, such as after `exit`, as [`close-on-exit`](CONFIGURATION.md#close-on-exit) says. A tab closes with its last pane, and a window with its last tab. Lokyr stays open without windows, like other Mac apps: click its icon in the Dock, or press ⌘N, to open one. Set [`quit-after-last-window-closed`](CONFIGURATION.md#quit-after-last-window-closed) to `true` to quit Lokyr instead.

**Try it**: press ⌘N, then run `exit` in the new window: the window closes, and the first one comes forward.

## Move between windows

Each window takes a number when it opens, the lowest that no other open window of its [session](sessions.md) has, and shows its keys at the right of its titlebar, such as ⌥⌘2.

- **⌥⌘1 to ⌥⌘9** bring that window forward.
- **⌘\`** brings forward the next window, in the order they opened, and **⇧⌘\`** the one before. The key is the one left of 1, whatever your keyboard's layout prints on it.
- **The Window menu** lists Lokyr's windows, as in every Mac app.
- **Window › Go to Next Agent**, ⌥⌘A, brings forward the next [AI agent](agents.md) that waits for you, in any window.

[`title-shortcut`](CONFIGURATION.md#title-shortcut) hides the keys in the titlebar.

**Try it**: press ⌘N: the new window's titlebar shows ⌥⌘2. Press ⌥⌘1: the first window comes forward.

## Use sessions

A session is a group of windows, such as one for each project. One session shows at a time: when you switch, its windows come back where you left them, and the others hide, their programs running. Window › Sessions › New Session opens one, ⌃⌘S switches to a session or opens one in a project's folder, and ⌃⌘L switches to the session you used before. [Sessions](sessions.md) covers them. · Since 1.5

## Float a window or use full screen

Choose Window › Float on Top to keep the window above other apps' windows, such as while you follow a build beside your browser. Choose it again to let the window go back among the others. Each window floats on its own.

Click the window's green button, or choose View › Enter Full Screen, to use full screen. The tab bar stays at the screen's top, and the menu bar slides down over it when the pointer reaches the top. A floating window stops floating in full screen, and floats again when it leaves it.

**Try it**: choose Window › Float on Top, then click a window of another app: the Lokyr window stays above it.

## See through a window

Give the window's background an opacity below 1 to see what's behind it, and blur what shows through:

```toml
[window]
background-opacity = 0.85   # 0 is clear, 1 is opaque
background-blur = 20        # the blur's radius, in points
```

Only the background lets things show through: the text, the cursor, the selection and the colors that programs give stay opaque. A blur costs the window server some work: over a video that plays behind the window, a blur of 20 points took about 4 % more of one core. [`background-opacity`](CONFIGURATION.md#background-opacity) and [`background-blur`](CONFIGURATION.md#background-blur) tell more.

Press ⌘U, or choose View › Use Transparency, to show a translucent window opaque while you read, and again to see through it once more. Each window keeps its own choice, and your config stays as it is. · Since 1.3

**Try it**: add the lines above to your config file, which Lokyr › Settings… (⌘,) opens, and save it: the window shows what's behind it, blurred.

## Show an image behind the text

Name an image's file, and it shows in the background of every window, behind the text · Since 1.10:

```toml
[window]
background-image = "~/Pictures/hills.jpg"   # any image that macOS opens
background-image-fit = "cover"              # cover, contain, tile or center
background-image-opacity = 0.3              # 0 is the background alone, 1 the image alone
```

One image fills the window behind all its panes, and stays still while the text scrolls. The colors that programs give their text's background, the selection and the cursor go over it, and floating panes keep a background of their own, so that they stand out.

[`background-image-fit`](CONFIGURATION.md#background-image-fit) says how the image fits the window: `"cover"` fills it, `"contain"` shows the image whole, `"tile"` repeats a pattern at its own size, and `"center"` shows the image once at its own size. [`background-image-opacity`](CONFIGURATION.md#background-image-opacity) says how much of it shows over your theme's background: at `0.3`, the default, text stays easy to read over most photos. [`minimum-contrast`](CONFIGURATION.md#minimum-contrast) looks at your theme's background, not at the image, so lower the opacity when some text is hard to read.

An image and a translucent window work together: the image is as translucent as the background.

When you save the file again, such as from an image editor, every window shows the new image. If the file isn't there or isn't an image, a notice tells you why, and the windows show your theme's background. The image costs no work while nothing changes, and about 40 MB of memory for a window that fills a MacBook's screen. The [measurement](bench/background-image-F5c-13.md) tells more.

The settings window sets all three without the file: choose Lokyr › Open Settings Window, then **Window** in its sidebar. The folder button of `background-image` opens a panel to choose the image, and the slider of `background-image-opacity` changes how much of it shows: your windows follow each time its knob rests.

**Try it**: on that page, choose a photo of yours with the folder button: it shows behind the text of your terminals. Then drag the slider to the right, and more of it shows.

## Open your windows again when Lokyr starts

Lokyr can open the windows that were open when you quit it: each where it was, with its tabs in their order, their titles and colors, their splits, and each pane in its folder. [`[app] restore-windows`](CONFIGURATION.md#restore-windows) decides whether it does:

- `"system"`, the default, follows macOS's Close windows when quitting an application, in System Settings › Desktop & Dock. That setting is on by default, so your windows don't open again until you turn it off.
- `"always"` opens them again, whatever macOS's setting says.
- `"never"` never does.

```toml
[app]
restore-windows = "always"   # open the last windows again at every start
```

Each pane starts a new shell, in the folder where its shell was. The programs that ran in the panes don't come back. With [`[app] restore-scrollback`](CONFIGURATION.md#restore-scrollback) set to `true`, what they showed does: each pane shows its scrollback again, its colors, links and commands too, up to the prompt where you typed, then a line that tells when it was kept, then the new shell's prompt. The gutter's marks, the blocks and the jumps between prompts work on the restored commands. Lokyr keeps all that a pane held within its [`[scrollback] limit`](CONFIGURATION.md#limit), in a file of each pane that only your account can read, and removes it once the pane shows it again. It's off by default, as what the panes showed may hold what you wouldn't keep, such as a token that a command printed. · Since 1.5

```toml
[app]
restore-scrollback = true    # the panes show again what they showed
```

The text's [annotations](mouse-and-selection.md#annotate-text) come back with it, with their notes. · Since 1.8

What a program showed on its own screen, such as vim or less, isn't kept: the pane shows what the shell had printed before it. Images aren't kept either.

Pinned tabs come back pinned, and groups come back with their names, colors and folds. · Since 1.3

[Sessions](sessions.md) come back too, with their names, the one you used last showing. The windows of the other sessions open the first time you switch to each, their shells starting then, so Lokyr starts as fast as it does with the windows that show. A session you don't switch to keeps its windows, and their scrollback, for the next start. · Since 1.5

**Try it**: set `restore-windows = "always"` and `restore-scrollback = true`, open a second tab with ⌘T, and run `cd /usr/share` and `ls` in it. Quit Lokyr with ⌘Q, then open it again: the window opens with both tabs, the second one in `/usr/share`, its `ls` and the files it listed above the new prompt.

## Open and close tabs

Press ⌘T, choose Shell › New Tab, or click the + at the bar's end to open a tab after the others. Its shell starts in the folder of the pane you were in, which your shell reports with [shell integration](shell-integration.md).

Press ⌘W, or choose Shell › Close Tab, to close the tab, or only the pane you're in while the tab has splits or floating panes, hidden ones too. You can also middle-click a tab, or click the close button that shows when you point at it. Lokyr asks first while a program other than a shell runs there. Close Other Tabs, in a tab's context menu, closes the window's other tabs.

While a window has a single tab, the bar hides, and the titlebar shows the tab's title and marks. Set [`hide-when-single`](CONFIGURATION.md#hide-when-single) to `false` to keep the bar.

**Try it**: press ⌘T twice: the bar shows three tabs. Press ⌘W twice: the bar hides again, and the titlebar shows the first tab's title.

## Move between tabs

- **⌘1 to ⌘9** show the first nine tabs, and each tab shows its keys, as [`show-index`](CONFIGURATION.md#show-index) says.
- **⇧⌘]** and **⇧⌘[** show the next and the previous tab in the bar, going round at the ends.
- **⌃Tab** shows the tab you used before. Hold Control and press Tab again to go further back: the tab that shows when you let go of Control becomes the most recent. ⌃⇧Tab goes the other way, and [`control-tab = "order"`](CONFIGURATION.md#control-tab) makes them follow the bar's order instead. · Since 1.3
- **⇧⌘←** and **⇧⌘→** move the tab one place left or right.

**Try it**: with three tabs, press ⌘1, then ⇧⌘]: the second tab shows. Press ⇧⌘→: it moves to the third place.

## Drag tabs

Drag a tab along the bar to put it elsewhere in the bar: the other tabs slide out of its way. Drag it out of the bar, and a picture of the tab and its panes follows the pointer.

A tab leaves its bar when the pointer is 24 points past the bar, or 24 points past the window's edge. Its picture comes out of the tab: it fades in and grows to its size, with a small bounce. Bring the pointer back, and the picture shrinks and fades into the tab, which is in its bar again. With [`[window] animations`](CONFIGURATION.md#animations) set to `false`, or with Reduce motion in macOS's Accessibility settings, the picture shows and goes at once. · Since 1.8

Where you let go decides what happens:

- **On a window's bar**, its own or another window's, the tab goes there, at the place under the pointer. Over another window's bar, the picture shrinks into the tab alone, over the place that the bar opens for it. · Since 1.8
- **On a pane**, the tab splits that pane: the half nearest the pointer lights up, and the tab's panes take it. A tab with splits goes in whole.
- **Outside every window**, the tab opens in a window of its own. Shell › Move Tab to New Window does the same from the menu.

Press Escape during a drag to put the tab back where it was: its picture slides back to the tab's place, shrinking and fading.

**Try it**: with two tabs, drag the second tab down onto the right half of the pane, and let go when that half lights up: the pane splits, with the second tab's shell on the right.

## Name and color tabs

A tab shows the title that its program sets, such as vim or your prompt, or else its folder and the program that runs in it, such as `src — vim`. A title set by a program other than the shell goes when the shell is back in front, such as when `ssh` ends. A pane whose `ssh` session runs on a host that holds Lokyr's [shell integration](shell-integration.md#what-a-remote-pane-shows) shows the host's name and its folder there, such as `build: src`. · Since 1.8

- **Rename a tab**: double-click it, or choose Shell › Rename Tab…, and type its title. An empty title gives the tab its own back.
- **Color a tab**: right-click it and choose a color under Color, or No Color. A program can color its tab too, with [OSC 6;1](https://iterm2.com/documentation-escape-codes.html); the color you choose goes before the program's.
- **Title the window**: Shell › Set Title…, ⇧⌘I, gives the window a title of your own, and an empty title gives it its own back.
- **The window's size** ends its title, such as `120×30`, as [`title-size`](CONFIGURATION.md#title-size) says.

**Try it**: open a second tab with ⌘T, and run this command in it, which colors the tab red, as a program would:

```sh
printf '\033]6;1;bg;red;brightness;220\033\\'
```

The tab turns red. Run this command to take the program's color away:

```sh
printf '\033]6;1;bg;*;default\033\\'
```

## Pin tabs

<sub>Platforms: macOS · Since 1.3</sub>

Right-click a tab and choose Pin Tab, or choose Shell › Pin Tab, to keep it at the start of the bar. In a bar across the window, a pinned tab is narrow: it shows a pin, the first letters of its title and its most urgent mark, such as an agent that waits for you, and its whole title when you point at it. Down a column, it shows a pin instead of its close button.

⌘W doesn't close a pinned tab, nor does Close Other Tabs, but ⌘W still closes one of its panes when it has several. Right-click it and choose Unpin Tab to let it go.

**Try it**: with two tabs, right-click the second and choose Pin Tab: it moves to the start of the bar and narrows. Press ⌘W while it shows: it stays.

## Reopen a closed tab

<sub>Platforms: macOS · Since 1.3</sub>

Press ⇧⌘T, or choose Shell › Reopen Closed Tab, to bring back the tab you closed last, at its place and as you left it. Press it again for the one before. When its window closed, or belongs to a session that's hidden, the tab comes back in the window in front.

For 10 seconds after you close a tab, its programs keep running and what they print is kept; then the tab closes for good. A closed tab keeps its memory while it waits. [`reopen-seconds`](CONFIGURATION.md#reopen-seconds) sets how long it waits, and `0` closes tabs at once.

Some tabs close for good at once:

- A tab that you close while a program other than a shell runs there, as Lokyr asks first and closing it ends the program.
- A tab whose program ends, the last tab of a window, and a window that you close.
- The oldest of 16 closed tabs, when you close another.
- The tab of the pane where you ran [`tmux -CC`](tmux.md), as closing it detaches tmux's session and closes tmux's tabs · Since 1.9.

**Try it**: open a tab with ⌘T, run `ls`, and close the tab with ⌘W. Press ⇧⌘T within 10 seconds: the tab comes back, with the listing.

## Group tabs

<sub>Platforms: macOS · Since 1.3</sub>

Right-click a tab, choose New Group with Tab, and type the group's name. The group shows as a pill of its name and color before its tabs, which take a tint of its color.

- **Fold a group**: click its pill to hide its tabs behind it, and click it again to show them. Showing one of its tabs unfolds it too.
- **Put a tab in a group**: drag it right after the pill, between two of the group's tabs, or after its last one. A tab's context menu also has Add to Group.
- **Take a tab out**: drag it elsewhere in the bar, or right-click it and choose Remove Tab from Group.
- **Rename, recolor or ungroup**: right-click the pill.

Down a column, a group is a row of its color's dot and its name.

**Try it**: with three tabs, right-click the first, choose New Group with Tab and type `build`. Drag the third tab right after the first: both are in the group. Click the pill: the group folds.

## Choose where the bar goes

[`position`](CONFIGURATION.md#position) puts the bar at the top or the bottom of the window, or in a column on the left or the right. [`style`](CONFIGURATION.md#style-1) chooses its look:

- `"unified"`, the default: the tabs in the titlebar.
- `"standard"`: a strip below the titlebar.
- `"seamless"`: cells of the titlebar's height, the tab in front opening onto its terminal.

On the left, in the unified and seamless looks, the column runs up through the titlebar, like a sidebar of macOS. Drag a column's edge to change its width.

```toml
[plugins.tabs]
position = "left"
style = "seamless"
```

**Try it**: with two tabs open, add these lines to your config file and save it: the tabs move to a column on the left.

## Split a tab into cards

Press ⌘D, or choose Shell › Split › Split Right, to split the pane in two: each pane of the tab shows as a card of rounded corners, and the gap between two cards is the divider that you drag. A card's header shows its program's icon, such as Rust's while `cargo` runs or Claude's while Claude Code does, its title and its folder, such as `~/…/lokyr`. The card with the keyboard stands out, with buttons that split it right or down, zoom it, list its other actions and close it. A click on another card's header gives it the keyboard. · Since 1.7

[`[plugins.splits] look = "plain"`](CONFIGURATION.md#look) shows the panes edge to edge, as before, and [`icons`](CONFIGURATION.md#icons) gives programs icons of your own. [The `splits` plugin](plugins/splits.md) covers both. · Since 1.7

The panes slide into place, in a fifth of a second. When you split a pane, its edge slides to make room and the new pane fades in beside it. When you close a pane, the panes beside it slide over its room as it fades out. When you zoom a pane, with ⇧⌘Return, its edges slide out to the tab's whole room, and back when you zoom out. You can type into a new pane at once. [`animations = false`](CONFIGURATION.md#animations) under `[window]`, or Reduce motion in macOS's Accessibility settings, shows the panes in their places at once. · Since 1.8

**Try it**: press ⌘D and run `top` in the new pane: its card's header shows a monitor's pulse and the program's title. Click the other card's header to give it the keyboard.

## Float panes over a tab

Choose Shell › New Floating Pane, or press ⇧⌥⌘F, to open a pane that floats over the tab's splits, in a box with its title at the top; drag its title to move it and its edges to resize it. Shell › Show or Hide Floating Panes, ⌥⌘F, hides the tab's floating panes together and shows them again. A popup is a floating pane in the middle of the tab that runs a command of your keys, such as `lazygit`, and closes when it ends. [Floating panes and popups](floating-panes.md) covers them. · Since 1.5

A floating pane shows as a card too, with the same header as a split pane's card and a × that closes it. · Since 1.7

**Try it**: press ⇧⌥⌘F and run `top`. Press ⌥⌘F to hide it and ⌥⌘F again to see it still running.

## Type into several panes at once

Choose Shell › Broadcast Input › To the Tab's Panes, or press ⌥⌘I, and what you type into the pane with the keyboard goes to every pane of the tab too: your keys, the text of an input method, and what you paste with ⌘V or drop. Each pane takes it as its own program asks, such as with bracketed paste in one and without it in another. A red ring marks each pane that takes it, and a megaphone marks the tab. · Since 1.5

- **To the Window's Panes**, ⇧⌥⌘I, sends it to every pane of the window, in all its tabs.
- **Press the same keys again**, or choose Off, to type into one pane again.
- **Leave a pane out**: right-click it and choose Leave Broadcast. It then takes only what you type into it. Join Broadcast takes it back.
- **A paste of several lines** that a program would run line by line asks once for all the panes.
- **A password**: while the pane with the keyboard hides what you type, such as at a `sudo` prompt on your Mac or the password prompt of `ssh`, what you type or paste goes only to the panes that hide it too, and no other pane shows it or keeps it. Only those panes keep their ring meanwhile. A prompt on a server that you reached with `ssh` hides nothing that Lokyr can see, as `ssh` sends every key as you type it: turn the broadcast off before you type a password there. · Since 1.6.1
  - A pane of [tmux's tabs](tmux.md) hides it as your own panes do when tmux runs on your Mac. On a server that you reached with `ssh`, tmux's panes hide nothing that Lokyr can see either. · Since 1.9.1
- **Your keys bound to `pane.send-text`**, such as the line-editing keys that the [configuration guide](CONFIGURATION.md#bindings) shows, reach every pane too, so that the lines stay alike. A key typed over a selection of the command line goes as typed, to every pane, rather than replacing the selection.
- **Clicks and scrolls** go to one pane, and a pane whose program ended takes nothing.
- **A popup** takes none of it, and what you type into a popup goes to it alone. The panes that a zoom hides take none either.

The ring's color is the theme's [`broadcast.ring`](themes/authoring.md), red by default.

**Try it**: split a tab with ⌘D, press ⌥⌘I, and type `uname -n`: both panes run it. Press ⌥⌘I again to type into one pane.

## Make a pane read-only

Right-click a pane and choose Read-Only, or choose Shell › Pane › Read-Only, and its program takes none of your input, such as a log that you follow, or a server's console that a stray key would stop. A card's More menu has it too. · Since 1.8

- **What it refuses**: your keys, the text of an input method, what you paste or drop, a broadcast, the clicks and scrolls that its program would take, and the text, keys and clicks that plugins, Shortcuts and AppleScript send it, which tell them that the pane is read-only, though a key that runs a command there, such as ⌘C, still runs it. A [trigger](triggers.md)'s command that writes to it doesn't run, and Blocks' Run Command Again and Taildrop's Receive Here tell you why they don't type there. It keeps its output too: Clear, ⌘K, is dimmed, and a plugin can't clear it. A key, a paste or ⌘K rings the bell instead, once a second at most; a modifier pressed alone, such as ⌘ on its way to ⌘T, doesn't.
- **What still works**: its program's output, and selecting, copying and finding its text. A click selects, even where its program takes the mouse, and a program that asks when the pane has the keyboard isn't told.
- **Where it shows**: a lock at the pane's top right corner, and on its tab, or beside the title of a window of one tab. VoiceOver calls it a read-only terminal.
- **It stays** as your windows open again when Lokyr starts, and in a [layout](layouts.md) that you save, as its `read-only` key.
- **To type into it again**, choose Read-Only again, so that its tick goes. Only you can do that, by a key, a menu or a click: a plugin, a shortcut or a script can make a pane read-only, but never takes that back.

**Try it**: run `top`, right-click the pane and choose Read-Only, then press `q`: the bell rings and `top` goes on. Choose Read-Only again and press `q` to quit it.

## Settings

```toml
[window]
columns = 100                     # a new window's width, in cells
rows = 30                         # and its height
remember-frame = true             # the first window opens where you left one
title-shortcut = true             # the window's keys, such as ⌥⌘1, in its titlebar

[app]
restore-windows = "system"        # "always" opens your last windows again
restore-scrollback = false        # true: their panes show what they showed
quit-after-last-window-closed = false

[plugins.tabs]
position = "top"                  # "bottom", "left" or "right"
style = "unified"                 # "standard" or "seamless"
hide-when-single = true           # a single tab hides the bar
close-button = "hover"            # "always" or "never"
```

[`[window]`](CONFIGURATION.md#window), [`[app]`](CONFIGURATION.md#app) and [`[plugins.tabs]`](CONFIGURATION.md#pluginstabs) tell every key, [`control-tab`](CONFIGURATION.md#control-tab) and [`reopen-seconds`](CONFIGURATION.md#reopen-seconds) among them.

## Commands and keys

| Keys | In the config | What they do |
|---|---|---|
| ⌘N | `cmd+n` | Open a window |
| ⇧⌘W | `cmd+shift+w` | Close the window |
| ⌥⌘1 to ⌥⌘9 | `cmd+alt+1` to `cmd+alt+9` | Bring that window forward |
| ⌘\`, ⇧⌘\` | `` cmd+` ``, `` cmd+shift+` `` | Bring the next or the previous window forward |
| ⇧⌘I | `cmd+shift+i` | Give the window a title |
| ⌃⌘S | `cmd+ctrl+s` | Switch to a session, or open one in a folder · Since 1.5 |
| ⌃⌘L | `cmd+ctrl+l` | Switch to the session you used before · Since 1.5 |
| ⌥⌘I | `cmd+alt+i` | Send what you type to every pane of the tab, or to one pane again · Since 1.5 |
| ⇧⌥⌘I | `cmd+alt+shift+i` | Send what you type to every pane of the window, or to one pane again · Since 1.5 |
| ⇧⌥⌘F | `cmd+alt+shift+f` | Float a new pane over the tab · Since 1.5 |
| ⌥⌘F | `cmd+alt+f` | Show or hide the tab's floating panes · Since 1.5 |
| ⌘T | `cmd+t` | Open a tab |
| ⌘W | `cmd+w` | Close the tab, or the pane while the tab has splits or floating panes |
| ⌘1 to ⌘9 | `cmd+1` to `cmd+9` | Show that tab |
| ⇧⌘], ⇧⌘[ | `cmd+shift+]`, `cmd+shift+[` | Show the next or the previous tab |
| ⌃Tab, ⌃⇧Tab | `ctrl+tab`, `ctrl+shift+tab` | Show the tab you used before, or go the other way · Since 1.3 |
| ⇧⌘←, ⇧⌘→ | `cmd+shift+left`, `cmd+shift+right` | Move the tab a place |
| ⇧⌘T | `cmd+shift+t` | Reopen the tab you closed last · Since 1.3 |
| ⌘U | `cmd+u` | Show the window opaque, or translucent again · Since 1.3 |

[The commands' reference](commands.md#windows) lists every command of the windows and the tabs, those of no keys too, such as `tabs.toggle-pin` and `window.toggle-float-on-top`, which you can bind in [`[keys]`](CONFIGURATION.md#bindings).

## Limits

- **A program can't move, resize or minimize its window**, nor read its title.
- **Restored windows start new shells**: the panes' text and their programs don't come back, and a window that was in full screen opens out of it.
- **The quick terminal and man pages' windows** don't open again when Lokyr starts.
- **Lokyr keeps 100 windows and 256 panes at most** as it quits: those of the session that shows first, then the other sessions' from the one you used last. A notice at the next start tells how many it left out. · Since 1.5
- **macOS's own window tabs**, and its Prefer tabs setting, don't apply: Lokyr's tabs are its own.
- **Keys reach the first nine** windows and tabs: bind more in [`[keys]`](CONFIGURATION.md#bindings).
- **A window with its tabs in the titlebar doesn't show its session's name.** · Since 1.5

## Troubleshooting

### The tab bar doesn't show

**Why**: the window has a single tab, which hides the bar by default, or the `tabs` plugin is turned off.

**Fix**: press ⌘T to open a second tab, or keep the bar for a single tab too:

```toml
[plugins.tabs]
hide-when-single = false
```

**Check**: the bar shows the window's tab. If ⌘T opens no tab, remove `enabled = false` from your config's `[plugins.tabs]`.

### Your windows don't open again when Lokyr starts

**Why**: `restore-windows` follows macOS's Close windows when quitting an application, which is on by default.

**Fix**: set `restore-windows = "always"` in your config's `[app]`, or turn that setting off in System Settings › Desktop & Dock.

**Check**: quit Lokyr with two windows open, then open it again: both windows open.

### New tabs open in your home folder

**Why**: your shell doesn't report its folder, which Lokyr learns from [shell integration](shell-integration.md).

**Fix**: see [Shell integration](shell-integration.md#new-tabs-open-in-your-home-folder).

## See also

- [The `tabs` plugin](plugins/tabs.md), its marks, commands and settings
- [The quick terminal](plugins/quick-terminal.md)
- [Splits](plugins/splits.md)
- [AI agents](agents.md)
- [Mouse and selection](mouse-and-selection.md)
