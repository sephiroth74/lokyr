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
- **Your keys go to tmux's pane**, and what its programs print shows there.
- **Changes in tmux show at once**: a window added, closed or renamed, a pane split or closed, another window or pane chosen, such as with tmux's own commands or keys in another client.

## Attach and detach

- **Attach**: run `tmux -CC`, such as `tmux -CC new -A -s work` to attach to the session `work`, or to start it. tmux's windows open in a new window, in the session of Lokyr's that you're in.
- **Detach**: press Escape in the pane where you ran tmux. tmux's session keeps its programs running, and `tmux -CC attach -t work` brings it back.
- **End the control mode**: press X in that pane when tmux no longer answers, such as after a network drop over ssh. Lokyr stops reading tmux's protocol, and the pane shows the text that follows.

## How it works

`tmux -CC` speaks tmux's [control mode](https://github.com/tmux/tmux/wiki/Control-Mode): it starts with the escape sequence DCS `1000p`, then writes lines of its own protocol, which Lokyr reads rather than showing. Lokyr asks tmux for its windows and panes, with `list-windows` and `list-panes`, and follows the notifications that tmux sends as they change, such as `%layout-change` for a window's splits. Each pane's output comes in `%output` lines, which go straight to that pane's terminal. What you type in a pane goes to tmux as `send-keys` commands, the keys typed together in one command.

The panes have no program of their own on your Mac: their programs run in tmux, wherever tmux runs, such as on a server over ssh.

## Limits

- **A pane shows what its programs print from the attach on.** The screen and the history from before the attach don't show yet.
- **Lokyr's own splits, tab moves and closes act on Lokyr's side alone**: they don't change tmux's session yet. A tab or a pane that you close in Lokyr stays closed until you attach again.
- **A pane's size is Lokyr's**: tmux doesn't learn it yet, so a full-screen program, such as vim, draws at the size that tmux gives it.

## Troubleshooting

### tmux's protocol scrolls by as text

**Why**: tmux runs in control mode without the escape sequence that starts it, as `tmux -C` with one `C` does.

**Fix**: detach with `detach-client` and a Return, then run tmux again with two: `tmux -CC attach`.

**Check**: the pane shows the band `tmux: … attached`.

## See also

- [Windows and tabs](windows-and-tabs.md)
- [Splits](plugins/splits.md)
