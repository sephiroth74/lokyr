# tmux control mode

<sub>macOS · tmux 3.2 or later · not released yet</sub>

Run tmux with `-CC` and Lokyr shows its session the way it shows its own windows: each of tmux's windows becomes a tab, and each of its panes a split, in a window of their own. You keep tmux's sessions, which go on running when you detach, and use Lokyr's tabs, scrolling, selection and search to work in them.

## Try it

```sh
tmux -CC new -A -s demo
```

The pane where you ran it shows a band, `tmux: demo attached`, and a new window opens with a tab named after tmux's window. In that tab, run:

```sh
tmux split-window -h
```

The tab splits in two, side by side. Press Escape in the first pane, the one with the band, to detach: tmux's session keeps running, and the pane becomes your shell again.

## What it gives you

- **tmux's windows as tabs**, in tmux's order, each named as tmux names it.
- **tmux's panes as splits**, in tmux's places and sizes, the pane that tmux has active with the keyboard, and a zoomed window's pane alone.
- **tmux learns each tab's room**: as you resize Lokyr's window, tmux lays its window out at the tab's size, and the programs in its panes, such as vim, draw at that size.
- **Each pane as tmux kept it**: as you attach, a pane shows its screen and its history from before, with their colors and links, up to the rows that your scrollback holds. A program such as vim shows on its alternate screen, the cursor where it was, and the modes that it set, such as the mouse and bracketed paste, keep working.
- **Your keys go to tmux's pane**, and what its programs print shows there.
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
- **Detach**: press Escape in the pane where you ran tmux. tmux's session keeps its programs running, and `tmux -CC attach -t work` brings it back.
- **End the control mode**: press X in that pane when tmux no longer answers, such as after a network drop over ssh. Lokyr stops reading tmux's protocol, and the pane shows the text that follows.

## How it works

`tmux -CC` speaks tmux's [control mode](https://github.com/tmux/tmux/wiki/Control-Mode): it starts with the escape sequence DCS `1000p`, then writes lines of its own protocol, which Lokyr reads rather than showing. Lokyr asks tmux for its windows and panes, with `list-windows` and `list-panes`, and follows the notifications that tmux sends as they change, such as `%layout-change` for a window's splits. Each pane's output comes in `%output` lines, which go straight to that pane's terminal. What you type in a pane goes to tmux as `send-keys` commands, the keys typed together in one command.

As a tab's room changes, Lokyr tells tmux how many columns and rows it holds, after the panes' padding, dividers and headers, with `refresh-client -C @<window>:<columns>x<rows>`, at most 40 times a second through a live resize. tmux lays the window out at that size and resizes its panes, whose programs then draw again. tmux never makes the window larger than that room, but another client attached to the same session can keep it smaller: the panes then show at tmux's size, and the rest of the tab stays empty.

As you attach, Lokyr captures each pane that tmux kept: its state with `display -p`, such as the cursor, the scroll region, the cursor's shape and the modes of the keys and the mouse, then its history and its screens with `capture-pane -e`, which keeps the colors, the attributes and the links. Lokyr draws them in the pane's terminal, the screen that a program saved under its alternate screen too, then what the pane prints after. The history asks for as many rows as your scrollback holds at the pane's width, as [`[scrollback] limit`](CONFIGURATION.md#limit) sets it, and gets those that tmux kept, 2000 by its default `history-limit`. A pane that tmux makes after the attach prints from its start, and needs no capture.

The panes have no program of their own on your Mac: their programs run in tmux, wherever tmux runs, such as on a server over ssh.

Your actions in tmux's tabs change nothing on Lokyr's side by themselves: Lokyr sends tmux the command, such as `split-window` or `resize-pane`, and shows the result as tmux tells it, with `%layout-change` and its other notifications. tmux's session stays the one truth, alike in every client attached to it. A new pane keeps the place that Lokyr gave it, such as the tab's position, as tmux's reply names the window or pane that it made. Which program runs in each pane comes of a subscription to tmux's `pane_current_command`, which tmux tells as it changes.

## Limits

- **The history from before the attach holds text, colors and links alone**: tmux keeps no marks of the shell integration, so the commands from before have no blocks, gutter marks or jumps between prompts, and no images.
- **Closing the last tab of tmux's window closes Lokyr's window alone**: tmux's window and its programs keep running, and show again as you attach again.
- **A tab or a pane of tmux's stays in tmux's window**, and your own tabs and panes don't go into it.
- **A tab of tmux's windows takes no [floating panes](floating-panes.md) or popups**, as tmux has none: a new floating pane or a popup doesn't open there, and tmux's panes don't float. Open them in a tab of your own.

## Troubleshooting

### tmux's protocol scrolls by as text

**Why**: tmux runs in control mode without the escape sequence that starts it, as `tmux -C` with one `C` does.

**Fix**: detach with `detach-client` and a Return, then run tmux again with two: `tmux -CC attach`.

**Check**: the pane shows the band `tmux: … attached`.

## See also

- [Windows and tabs](windows-and-tabs.md)
- [Splits](plugins/splits.md)
