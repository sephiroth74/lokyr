# Over ssh, with nothing on the host you didn't ask for

Type `ssh build` in a terminal, and the terminal stops knowing what you do. To it, your whole session is one long command. There are no marks for the commands that failed, no jumps between prompts. The tab still shows your Mac's folder while you work in `/srv/app` on another machine.

Lokyr 1.8 brings what it does for your own shell to the shells on your hosts, and adds Tailscale. This post is about how it does that, and mostly about what it doesn't do.

## What a remote pane does now

Once a host holds Lokyr's shell integration, a pane whose `ssh` session runs there works much like a local one:

- the remote shell's commands get their marks in the gutter, red for the ones that failed, ⌘↑ and ⌘↓ between prompts, and, with the Blocks plugin on, their blocks;
- the tab and the window's title name the host and the remote folder, such as `build: src`;
- with `[links] editor` set to VS Code, Cursor or Zed, ⌘-click on `src/main.rs:42` opens the file on the host, at its line, in that editor connected over ssh; it never opens a file with the same path on your Mac;
- a new tab or a split of that pane starts on your Mac, in the folder where you started `ssh`.

Shell › Connect to Host…, ⇧⌘K, lists your tailnet's hosts while Tailscale runs, those online first, then the hosts that your `~/.ssh/config` names. Type part of a name and press Return for a new tab, ⌥Return for a split, ⇧Return for a window. Drop files from the Finder on the pane of a tailnet host that holds the integration, and the menu offers Send with Taildrop beside Paste Paths.

## The name that travels

Programs learn what a terminal can do from `TERM`, a name they look up in their host's terminfo database. Lokyr's default `TERM` is `xterm-256color`, which every host knows. Lokyr also has an entry of its own, `xterm-lokyr`, which you choose with `term = "xterm-lokyr"` under `[terminal]` in your config. It tells programs what the plain names leave out: styled and colored underlines, strikethrough, 24-bit color, synchronized updates.

ssh carries the name to the host, not the description. A host that lacks the entry doesn't know what `xterm-lokyr` means, and its programs may refuse to start or draw garbled text.

So in 1.8, while your `TERM` is `xterm-lokyr`, `ssh` in zsh, bash and fish picks the `TERM` of each session. In zsh it's a short function, shortened a little here, which Lokyr defines only when you have no `ssh` function of your own:

```zsh
function ssh {
    local lokyr="${LOKYR_RESOURCES_DIR%/*}/MacOS/lokyr" term="$TERM"
    if [[ ( $TERM == xterm-lokyr || $TERM == lokyr ) && -t 0 &&
        -x $lokyr ]]; then
        term="$("$lokyr" +ssh-term -- "$@")" && [[ -n $term ]] || term="$TERM"
    fi
    TERM="$term" command ssh "$@"
}
```

`lokyr +ssh-term` runs `ssh -G` with your arguments, which prints the config as ssh resolves it and connects nowhere. It names the host `user@host:port`, plus the jump host or the host key alias when your config has one, so two machines that share an address behind two jump hosts stay two hosts. Then it looks the host up in a file of the hosts where you installed the entry: `xterm-lokyr` toward those, `xterm-256color` toward any other. It costs some 15 ms before a session on my Mac. With the default `TERM`, the function calls nothing.

## It asked for the password twice

Lokyr's ssh integration was first planned for 1.4. It was coded and put off the same day, because I wanted to understand what it was for before shipping it. It came back when I decided that 1.8 would support Tailscale. In a terminal, **Tailscale** is mostly about reaching your hosts and working on them, and that needs the shell integration on the host.

The first version installed the entry by itself, over a connection of its own, before your first session to a host. I tried it on a Raspberry Pi. It worked, but a host that takes a password asked for it twice in a row, which reads exactly like a mistyped password. The next step of the plan was worse: carry the shell integration in a script that every session runs on the host. With the ssh integration on by default, as it is, every session of every user would run a script nobody asked for. A host whose login shell isn't a POSIX shell, such as a network device, would fail where it used to work.

So the rule became: nothing of Lokyr's goes on a host, and no session's command changes, unless you ask. With `xterm-lokyr`, your first session to a new host gets `xterm-256color`, and a notice names the host, once, with two buttons, Install on Host and Ignore This Host. Nothing is printed in your terminal. The install is a menu item, Shell › Install Lokyr Integration on Host…, also in the pane's context menu, and it works whatever your `TERM`.

## The app never runs ssh on its own

To offer the install, the app has to know the host of the pane's session. The plan was for the app to run `ssh -G` on the arguments of the `ssh` in the pane's foreground. While it was being written, a test showed that `ssh -G` reads the config as a session does: with `-F`, it runs that file's `Match exec` commands; with `CanonicalizeHostname`, it looks names up; `-E` appends to a file.

And the `ssh` in a pane's foreground isn't necessarily yours. Any program in a pane can start a process named `ssh` with the arguments it likes: a script, or an AI agent running in a sandbox. Lokyr runs outside that sandbox. Running `ssh -G` on those arguments would run a command of that program's choosing, with no click of yours. That's a confused deputy: a program with more rights doing what one with fewer chose.

So Lokyr never runs `ssh` on its own. It reads the foreground process's executable, its arguments and its folder, and keeps them. ssh reads your config, and runs what it says, only where you asked for it: in the `ssh` you typed, and in the install you chose. Connect to Host reads only the names on its `Host` lines. The install opens a floating pane that shows the exact command it will run, the path of the session's own `ssh`, its arguments and its folder, and runs nothing until you press Return. Esc closes it.

## What goes on a host, and how it comes off

The install is one more `ssh` connection, with the session's arguments, minus its terminal and forwarding options. It asks for what a session asks, such as a password. On the host, `sh` reads a script from its standard input, which carries everything in here-documents: no file is copied over. It puts there:

- the terminfo entry, compiled by `tic` into your `~/.terminfo`;
- two files for zsh and bash in `~/.local/share/lokyr/shell-integration`, readable by you alone;
- one line at the end of `~/.zshrc`, `~/.bashrc` and bash's login file, which loads them and ends with the comment `# lokyr-shell-integration`;
- for fish, a file in `~/.config/fish/conf.d`, which fish reads by itself, so no line in your files.

The pane reports each part. A startup file the host can't write is reported, and the rest goes in. Shell › Remove Lokyr Integration from Host… takes it all away again: the entry, the files, and the marked lines with the blank line before each, your own lines as they were. A startup file the install created goes too, when nothing of yours is in it.

Both have a command-line form, for scripts and for hosts you set up in bulk:

```sh
lokyr +ssh-install -- me@build.example.com
lokyr +ssh-install --remove -- me@build.example.com
```

## Tailscale, without networking code

Lokyr's own code has no networking: Sparkle checks for updates, Sleip, the package manager, fetches plugins, and ssh connects to hosts. Tailscale is no exception: Lokyr runs Tailscale's command line, which talks to the Tailscale daemon already on your Mac. `tailscale status --json` runs when Connect to Host lists the tailnet's hosts or when you drop files on a remote pane, and `tailscale file cp` when you send them. Neither runs at rest.

Connect to Host is a plugin, the command palette's hosts picker. It reads the tailnet through a new capability, `tailnet-read`, which any plugin can ask for: like every capability, Sleip shows it when you install the plugin, and Lokyr asks you before granting it.

## What isn't there yet

The example that started 1.8 still doesn't work. A development server on a host prints `http://localhost:5173`, and ⌘-click opens it on your Mac, where it reaches nothing, or whatever your Mac runs on that port. Doing it right means forwarding the port through the pane's ssh connection. For that, `ssh` would have to read your config before every session, whatever your `TERM`: some 15 ms each time, and your config's commands run once more. I chose to use the connection to my hosts for a while first, and to add the forward after.

Other limits:

- with `xterm-lokyr`, sessions to a host get `xterm-256color` until you install the integration there, and the session that is open keeps its `TERM` after the install;
- programs you run with `sudo` on a host, and a second `ssh` from it, don't find the entry, which is in your home folder on the first host;
- a remote shell's blocks don't run again: Run Command Again runs commands on your Mac only, and for one that ran on a host it tells you where, and offers to copy its line;
- an `ssh` inside a `tmux` on your Mac isn't seen: the pane's foreground is `tmux`.

## Try it

1. Open a session to a host: `ssh me@build.example.com`.
2. Choose Shell › Install Lokyr Integration on Host…, read the command, press Return.
3. Open a new session to the host and run `ls /nonexistent`: a red bar appears at the left of its prompt, and the tab says where you are.

[Shell integration](../shell-integration.md#ssh-sessions) has the rest, and [Links](../links.md#open-a-file-on-an-ssh-host) how remote files open.

Lokyr is free and open source, under the MIT License, for macOS 26 or later on Apple Silicon: [install it](https://lokyr.dev/#install).

*This post was drafted with Claude from Lokyr's sources and notes, and reviewed by me.*
