# tmux control mode

<sub>macOS · tmux 3.2 or later · Since 1.9</sub>

Run tmux with `-CC` and Lokyr shows its session the way it shows its own windows: each of tmux's windows becomes a tab, and each of its panes a split, in a window of their own. You keep tmux's sessions, which go on running when you detach, and use Lokyr's tabs, scrolling, selection and search to work in them.

## Try it

```sh
tmux -CC new -A -s demo
```

The pane where you ran it shows a band, `tmux: demo attached`, and a new window opens with a tab named after tmux's window. In that tab, run:

```sh
tmux split-window -h
```

The tab splits in two, side by side. Press Escape in the first pane, the one with the band, to detach: tmux's tabs close, tmux's session keeps running, and the pane becomes your shell again, under the line `[tmux: demo detached; its programs run on in tmux]`.

## What it gives you

- **tmux's windows as tabs**, in tmux's order, each named as tmux names it.
- **tmux's panes as splits**, in tmux's places and sizes, the pane that tmux has active with the keyboard, and a zoomed window's pane alone.
- **tmux learns each tab's room**: as you resize Lokyr's window, tmux lays its window out at the tab's size, and the programs in its panes, such as vim, draw at that size. Until you resize it, the window keeps tmux's size, so a session that you attach again opens as large as you left it.
- **Each pane as tmux kept it**: as you attach, a pane shows its screen and its history from before, with their colors and links, up to the rows that your scrollback holds. A program such as vim shows on its alternate screen, the cursor where it was, and the modes that it set, such as the mouse and bracketed paste, keep working.
- **Your keys go to tmux's pane**, and what its programs print shows there.
- **The window tells tmux's session**: its title is the session's name, then the tab's, such as `work — logs`.
- **Changes in tmux show at once**: a window added, closed or renamed, a pane split or closed, another window or pane chosen, such as with tmux's own commands or keys in another client.
- **What you do in tmux's tabs, tmux does**: a new tab, a split, a close, a rename or a zoom, from the keys, the menus, the command palette or a pane's header, asks tmux, and shows as tmux makes it.

## Work in tmux's tabs

In a tab of tmux's, Lokyr's actions become tmux's commands, whichever way you give them:

| In Lokyr | tmux does |
|---|---|
| A new tab | `new-window`, in the folder of the pane you're in |
| A split, such as Split Right or a header's split button | `split-window`, in that pane's folder |
| Close a pane | `kill-pane` |
| Close a tab | `kill-window` |
| Rename a tab | `rename-window`; clearing the name lets tmux name it after its program again |
| Zoom a pane | `resize-pane -Z` |
| Drag a divider, or resize a pane from the keyboard | `resize-pane` |
| Swap two panes | `swap-pane`, the keyboard staying on its pane |
| Drag a tab to another place in the bar | `move-window` |
| Move Pane to New Tab | `break-pane`, the pane keeping its screen; its new tab shows, as tmux makes the new window current |
| Click a pane or a tab | `select-pane` or `select-window` |

Closing a pane or a tab where a program other than a shell runs, such as vim, asks first, as for your own panes: Lokyr asks tmux which program each pane runs.

A tab or a pane of tmux's stays in tmux's window, and your own tabs and panes don't move into it, as tmux's session holds only its own: dragging one there puts it back, a notice tells why, and Move Tab to New Window and Move Pane to New Window are dimmed in tmux's tabs.

## Attach and detach

- **Attach**: run `tmux -CC`, such as `tmux -CC new -A -s work` to attach to the session `work`, or to start it. tmux's windows open in a new window, in the session of Lokyr's that you're in.
- **Detach**: press Escape in the pane where you ran tmux, or close the window of tmux's tabs. tmux's tabs close and its session keeps its programs running; the pane where you ran tmux shows `[tmux: work detached; its programs run on in tmux]` above your shell's prompt, and `tmux -CC attach -t work` brings the session back.
- **Close the pane where you ran tmux**: closing that pane, its tab or its window closes tmux's tabs too. tmux's client ends with the pane, and tmux's session keeps its programs running, for `tmux -CC attach -t work` to bring back. Reopen Closed Tab doesn't give back such a tab.
- **When tmux ends**: as tmux's session or its server ends, or another client detaches yours, such as with `tmux detach-client -a`, tmux's tabs close and the pane shows `[tmux: work detached or ended]`, as tmux tells these alike. When tmux gives a reason, it follows in parentheses, such as `(server exited)`.
- **End the control mode**: press X in that pane when tmux no longer answers, such as after a network drop over ssh. tmux's tabs close, Lokyr stops reading tmux's protocol, and the pane shows `[tmux: control mode ended by Lokyr; tmux's client still runs]` and the text that follows.
- **From the menu**: in a window of tmux's tabs, Shell › tmux › Detach detaches tmux, and Shell › tmux › Show Gateway brings forward the pane where you ran tmux.
- **An older tmux**: Lokyr needs tmux 3.2 or later. With an older one, Lokyr detaches at once, no tab opens, and the pane tells tmux's version, such as `[tmux 3.1 is older than 3.2, which Lokyr needs; its session runs on in tmux]`.

## Show images

Programs that can show images inside tmux show them in tmux's tabs, and in plain `tmux` in a pane of your own too · Since 1.10. Run any of these inside tmux:

```sh
kitten icat picture.png
timg -pk picture.png
chafa -f kitty --passthrough tmux picture.png
```

The program sends the image to Lokyr and fills its place in tmux's pane with [placeholder characters](https://sw.kovidgoyal.net/kitty/graphics-protocol/#unicode-placeholders), which Lokyr draws as the image's cells. Without those options, `timg` and `chafa` choose sixel instead when tmux supports it, which shows too. To tmux the placeholders are text, so the image scrolls and moves with the pane's text, and a split or tmux's copy mode shows the part that fits.

What tmux needs depends on where it runs:

- **In tmux's tabs**, nothing.
- **In plain tmux**, tmux passes the image on only when `allow-passthrough` is on, in tmux 3.3 and later. `kitten icat` turns it on for its own pane. For `timg` and `chafa`, add this line to `~/.tmux.conf`:

  ```sh
  set -g allow-passthrough on
  ```

- **In plain tmux on a server**, tmux also has to keep 24-bit colors, because an image's color tells Lokyr which image it is, and `ssh` doesn't tell tmux that Lokyr shows them. Add this line to `~/.tmux.conf` on the server too:

  ```sh
  set -as terminal-features ',xterm*:RGB'
  ```

Lokyr's pane keeps the image, not tmux. When you attach a session in another pane, or after Lokyr or its tab closed, the image's place stays blank until the program shows it again.

## Quit and start again

When you quit Lokyr while tmux's tabs show, Lokyr detaches tmux and asks nothing about the programs in tmux's panes, which run on in tmux's session.

When Lokyr opens your windows again as it starts, as [`restore-windows`](CONFIGURATION.md#restore-windows) sets it, the pane where you ran tmux types the attach into its shell, such as `tmux -CC attach -t '=work'`, and tmux's tabs open in a window where theirs was. Lokyr keeps no tabs of tmux's itself: tmux tells them again as it attaches, each pane with its screen and its history.

This holds for a tmux that runs on your Mac, in the foreground of the pane where you ran it. When tmux runs under another program, such as `ssh server tmux -CC`, the pane comes back as your shell alone: run the attach again there. With [`tmux-integration`](CONFIGURATION.md#tmux-integration) set to `false`, the start types nothing. Nor does it for a session whose name, or whose server's socket, holds a backslash or a single quote, which shells read each their own way: run its attach yourself.

When the session ended while Lokyr was closed, the pane tells why in tmux's words, such as `[tmux: can't find session: work]`, above your shell's prompt: run `tmux ls` to see the sessions there are · Since 1.9.1.

## Turn it off

To have `tmux -CC` open no tabs, such as while a tmux misbehaves in control mode, set [`tmux-integration`](CONFIGURATION.md#tmux-integration) to `false`:

```toml
[terminal]
tmux-integration = false
```

The next `tmux -CC` is detached as it starts: no tab opens, tmux's session keeps running, and the pane shows `[tmux: integration off, so its session runs on in tmux; set [terminal] tmux-integration = true to turn it on]` above your shell's prompt. A session already attached stays until you detach it. Plain `tmux`, without `-CC`, works the same either way.

## How it works

`tmux -CC` speaks tmux's [control mode](https://github.com/tmux/tmux/wiki/Control-Mode): it starts with the escape sequence DCS `1000p`, then writes lines of its own protocol, which Lokyr reads rather than showing. Lokyr writes nothing to tmux until tmux answers the command that started it, with the block `%begin` … `%end` that tmux writes first, so a program that only prints the escape sequence, such as `cat` of a file that holds it, is sent no command. Lokyr then asks tmux for its version, with `display -p '#{version}'`, and shows nothing of a tmux older than 3.2. It asks tmux for its windows and panes, with `list-windows` and `list-panes`, and follows the notifications that tmux sends as they change, such as `%layout-change` for a window's splits. Each pane's output comes in `%output` lines, which go straight to that pane's terminal. What you type in a pane goes to tmux as `send-keys` commands, the keys typed together in one command. A program that asks its terminal something, such as the cursor's place or the background's color, gets tmux's answer: tmux is that program's terminal, and Lokyr adds none of its own.

A program that wraps an escape sequence for the terminal around tmux, in DCS `tmux;`, as the programs that show images do, reaches Lokyr's pane as it wrote it, whatever tmux's `allow-passthrough` says: Lokyr reads the sequence inside · Since 1.10.

The window of tmux's tabs opens at the size of tmux's window. Until you resize it, it grows or shrinks to hold that window past the panes' padding, dividers and headers and the bars around them, and tells tmux its own size, so the size stays the same from one attach to the next. A window that can't grow that far, such as one larger than the screen or in full screen, tells tmux the room that it has. Once you resize the window, as a tab's room changes, Lokyr tells tmux how many columns and rows it holds, after the panes' padding, dividers and headers, with `refresh-client -C @<window>:<columns>x<rows>`, at most 40 times a second through a live resize. tmux lays the window out at that size and resizes its panes, whose programs then draw again. tmux never makes the window larger than that room, but another client attached to the same session can keep it smaller: the panes then show at tmux's size, and the rest of the tab stays empty. Each pane's terminal takes the size that tmux gives that pane, which Lokyr asks with `list-panes` after each layout change: smaller than the pane's place in the tab where tmux keeps room of its own, such as a row of `pane-border-status` or a column of `pane-scrollbars`, so that a program draws exactly the rows and columns that tmux shows.

As you attach, Lokyr captures each pane that tmux kept: its state with `display -p`, such as the cursor, the scroll region, the cursor's shape and the modes of the keys and the mouse, then its history and its screens with `capture-pane -e`, which keeps the colors, the attributes and the links. Lokyr draws them in the pane's terminal, the screen that a program saved under its alternate screen too, then what the pane prints after. The history asks for as many rows as your scrollback holds at the pane's width, as [`[scrollback] limit`](CONFIGURATION.md#limit) sets it, and gets those that tmux kept, 2000 by its default `history-limit`. A pane that tmux makes after the attach prints from its start, and needs no capture.

tmux sends every pane's output on one line, so a pane whose program prints faster than Lokyr reads it, such as `yes` over a slow connection, would hold up the others. Lokyr asks tmux to pause a pane whose output it reads more than 5 seconds after tmux had it, with `refresh-client -f pause-after=5`: tmux stops sending that pane's output and tells `%pause`. Lokyr has it go on at once, with `refresh-client -A '%<pane>:continue'`, and captures the pane's screens again, as at the attach, so that the pane shows what its program shows now; the screen from before the pause goes into the pane's scrollback.

Lokyr also asks tmux for the path of its server's socket, with `display -p '#{socket_path}'`, so that a start can attach the session again on the same server: the attach names the socket with `-S` unless it is tmux's default one, and the session by its exact name, with `=`.

As the control mode ends, tmux writes `%exit` and leaves its protocol. Lokyr closes tmux's tabs and writes a line in the pane where you ran tmux, of how it ended. A detach is `detach-client`, which leaves tmux's session and its programs running.

The panes have no program of their own on your Mac: their programs run in tmux, wherever tmux runs, such as on a server over ssh.

Your actions in tmux's tabs change nothing on Lokyr's side by themselves: Lokyr sends tmux the command, such as `split-window` or `resize-pane`, and shows the result as tmux tells it, with `%layout-change` and its other notifications. tmux's session stays the one truth, alike in every client attached to it. A new pane keeps the place that Lokyr gave it, such as the tab's position, as tmux's reply names the window or pane that it made. Which program runs in each pane comes of a subscription to tmux's `pane_current_command`, which tmux tells as it changes, of its printable ASCII characters alone, without the control characters that a program can put in its own name, such as a newline.

## Limits

- **The history from before the attach holds text, colors and links alone**: tmux keeps no marks of the shell integration, so the commands from before have no blocks, gutter marks or jumps between prompts, and no images.
- **What a paused pane printed beyond its screen stays in tmux's history alone**: as a pane goes on after a pause, Lokyr shows its screens as tmux has them, not the lines that scrolled away meanwhile.
- **A large paste into a tmux on a server takes longer the farther the server is**: Lokyr sends some 40 KB of it, then waits for tmux's answers before it sends more, so that what you type in another pane isn't held up behind it. One megabyte takes about 2 seconds on a connection of 30 ms, and 3 to 4 seconds at 100 ms · not released yet.
- **A connection that drops leaves the band**: as ssh's connection to a server goes away, tmux can't write its last line, and the band stays until you press X.
- **A tab or a pane of tmux's stays in tmux's window**, and your own tabs and panes don't go into it.
- **A session shows its first 256 windows and 512 panes**: the windows past them, in tmux's order, don't show as tabs, and a window that grows past them closes its tab. They run on in tmux.
- **A password's prompt of a tmux on a server goes unseen**: a pane of a tmux on your Mac tells Lokyr when its program hides what you type, such as at a `sudo` prompt, for Secure Keyboard Entry, the cursor's lock and [the broadcast](windows-and-tabs.md#type-into-several-panes-at-once), as your own panes do. A pane of a tmux that you reached with `ssh` can't, as its terminal is the server's: turn the broadcast off before you type a password there.
- **A tab of tmux's windows takes no [floating panes](floating-panes.md) or popups**, as tmux has none: a new floating pane or a popup doesn't open there, and tmux's panes don't float. Open them in a tab of your own.

## Troubleshooting

### tmux's protocol scrolls by as text

**Why**: tmux runs in control mode without the escape sequence that starts it, as `tmux -C` with one `C` does.

**Fix**: detach with `detach-client` and a Return, then run tmux again with two: `tmux -CC attach`.

**Check**: the pane shows the band `tmux: … attached`.

### tmux detaches as soon as it starts

**Why**: tmux is older than 3.2, whose control mode Lokyr needs, and the pane names its version, such as `[tmux 3.1 is older than 3.2, which Lokyr needs; its session runs on in tmux]`. Or the integration is off, and the pane says `[tmux: integration off, …]`.

**Fix**: install a newer tmux where it runs, such as on the server you reach over ssh. For the integration, set [`tmux-integration`](CONFIGURATION.md#tmux-integration) to `true`.

**Check**: `tmux -V` shows 3.2 or later, and `tmux -CC` shows the band `tmux: … attached`.

### An image's place stays blank in plain tmux

**Why**: tmux didn't pass the image on, or changed the color that names it to one of 256.

**Fix**: add the lines of [Show images](#show-images) to `~/.tmux.conf` where tmux runs, then run `tmux kill-server`, which ends its sessions, and start tmux again. To keep the sessions, run `tmux source ~/.tmux.conf`, then detach and attach again.

**Check**: in tmux, `tmux show -Apv allow-passthrough` shows `on`, and `tmux display -p '#{client_termfeatures}'` lists `RGB`.

## See also

- [Images](images.md), and the programs that show them
- [Windows and tabs](windows-and-tabs.md)
- [Splits](plugins/splits.md)
