# Recorded sessions of tmux's control mode

Each `control-mode-<n>.bin` is the bytes that `tmux -CC` (tmux 3.8a) wrote
to its terminal, of a server of its own, through a PTY, whose line
discipline ends each line in a carriage return and a line feed; the
control mode's start, `ESC P 1000 p`, comes before its first line, and its
end, `ESC \`, after `%exit`. `control-mode-<n>.commands` holds the command
lines written to it, in order, a fraction of a second apart; the server's
config set the panes' shell to `/bin/sh` of a prompt of `$ `.

1. Replies and errors, nested splits, a resize, copy mode, a capture, a
   session of another name and its unlinked windows, output held by the
   client's `pause-after` flag, its `%pause` and `%continue`, and a detach.
2. An unlinked window closed, the client switched between sessions, a
   list of sessions, and the server killed.
3. A pane's output of UTF-8 text.
4. The command lines that `Command`'s builders write, and their replies.
5. The captures that a client takes as it attaches: a shell's pane of a
   history and colors, and a program's pane of its alternate screen, a
   scroll region, a bar cursor and the modes of the cursor keys, the
   keypad, the mouse and bracketed pastes.
