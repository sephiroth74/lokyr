# Shell integration

<sub>macOS · zsh, bash, fish · on by default · [`[terminal] shell-integration`](CONFIGURATION.md#shell-integration)</sub>

Shell integration lets your shell report to Lokyr where each prompt starts, where your command starts and ends, whether it succeeded, and the folder it works in. With it, you can jump between your commands, see at a glance which ones failed, and copy a command's output. Lokyr turns it on for zsh, bash and fish without changing your files.

## Try it

Run this command:

```sh
ls /nonexistent
```

Then this one:

```sh
seq 1 200
```

A red bar appears at the left of the prompt of `ls`, which failed, and a gray one at the left of the prompt of `seq`, each on its prompt's first line of text. While you read the numbers, with the line `seq 1 200` scrolled away, the command shows in a pill at the pane's top. Press ⌘↑: the view jumps up to the prompt of `seq`. Press ⌘↑ again to reach the prompt of `ls`, and ⌘↓ to come back down. With [Blocks](blocks.md#select-a-block), ⌘↑ selects the block of `seq` too, and ↑ and ↓ move from block to block · Since 1.4.

## What it gives you

- **Jump between prompts**: ⌘↑ and ⌘↓ (`pane.prompt-previous`, `pane.prompt-next`), as [copy, paste and scrolling](plugins/core-actions.md) lists them. While Blocks runs, they select the [block](blocks.md#select-a-block) of the prompt that they jump to · Since 1.4.
- **A mark for each command**: a bar in the gutter at the left of its prompt's first line of text, gray when it succeeded, red when it failed, and in the accent color while it runs. With [Blocks](blocks.md#dividers-and-the-gutters-bar), the bar runs along the whole block, and a thin line divides the blocks · Since 1.4. [`[window] gutter`](CONFIGURATION.md#gutter) turns the gutter off.
- **The command you're reading**: when a command's line scrolls away, the header of its [block](blocks.md) shows it at the pane's top, with an arrow to the end of its output · Since 1.4.
- **Copy a command's output**: ⌥⇧⌘C (`pane.copy-output`) copies the output of the last command that ended, without its prompt; ⇧⌘A (`pane.select-output`) selects it. Right-click a [block](blocks.md#copy-a-command-or-its-output) to copy its command line too, or to select it whole · Since 1.4.
- **A command's details**: right-click a [block](blocks.md#see-a-blocks-details) to see its exit status, when it started, how long it ran and the folder where it ran · Since 1.4.
- **Run a command again**: right-click a [block](blocks.md#run-a-command-again) to run its command line again at the prompt · Since 1.4.
- **Hear when a long command ends**: a notification lets you know when a command that ran for 10 seconds or more ends while its window is in the background. [`[notifications] long-command`](CONFIGURATION.md#long-command) sets how long.
- **New tabs in the same folder**: a new tab or a split starts in the folder that its pane's shell reported last, as [`[window] new-directory`](CONFIGURATION.md#new-directory) says.
- **Click in the command line** to move the shell's cursor there, like in a text field. Select part of the command line and press Delete or Forward Delete to remove it, or type to replace it. Both work while the shell is the program in front of the pane, in zsh, in bash, in fish 3 and in fish 4.1 or later. [`[cursor] click-to-move`](CONFIGURATION.md#click-to-move) turns both off. · Since 1.3
- **Tabs that know what runs**: when a command starts, its tab's title and marks follow the program that it runs. Lokyr looks for the program from the command's start until 4 seconds later, and again when the program prints something.

## Turn it off

```toml
[terminal]
shell-integration = false
```

The change applies to the shells that start after you save the file. The shells that are already open keep what they started with.

## Which shells get it

Lokyr loads the integration into your login shell, the shell that every new pane starts.

| Shell | What Lokyr does |
|---|---|
| zsh | Loads it through `ZDOTDIR`, which it sets back to yours at once, so that your `.zshenv`, `.zprofile`, `.zshrc` and `.zlogin` load as usual |
| bash | Starts bash in POSIX mode, which reads only `ENV`. The integration leaves POSIX mode, then reads your startup files itself, as a login bash does: `/etc/profile`, then the first of `.bash_profile`, `.bash_login` and `.profile` |
| fish | Adds its folder to `XDG_DATA_DIRS`, whose `vendor_conf.d` fish reads, and takes it away again as fish starts. fish 4 and later report their prompts themselves |

A shell that reports its prompts on its own, such as Nushell, works too, with nothing to set up.

## Set it up by hand

macOS's own bash, `/bin/bash`, is version 3.2: it reads your files but not `ENV` in POSIX mode, so it gets no integration. A later bash, such as Homebrew's, gets it. To add it to `/bin/bash`, which starts as a login shell in a new pane and reads `~/.bash_profile`, add this line to `~/.bash_profile`:

```sh
[ -n "$LOKYR_RESOURCES_DIR" ] && source "$LOKYR_RESOURCES_DIR/shell-integration/bash/lokyr.bash"
```

A shell that you start from another one, such as `bash` typed in a zsh pane, gets no integration either, nor does one that takes your shell's place, such as `exec zsh` starts. To have it there too, source your shell's script from its startup file. For zsh, in `~/.zshrc`:

```sh
[ -n "$LOKYR_RESOURCES_DIR" ] && source "$LOKYR_RESOURCES_DIR/shell-integration/zsh/lokyr-integration"
```

For bash, the line above, in `~/.bashrc`, which a bash that you start from another shell reads. For fish, in `~/.config/fish/config.fish`:

```fish
set -q LOKYR_RESOURCES_DIR; and source "$LOKYR_RESOURCES_DIR/shell-integration/fish/vendor_conf.d/lokyr-shell-integration.fish"
```

fish 4 and later mark their commands themselves, so their blocks show without the line. Without it, though, their marks lack the code that tells Lokyr they're your shell's, so [Run Command Again](blocks.md#run-a-command-again) puts their commands at the prompt without running them · Since 1.8.

Loading a script twice does no harm, so a shell that Lokyr already set up can keep the line.

## ssh sessions

<sub>macOS · zsh, bash, fish · on by default · [`[terminal] ssh-integration`](CONFIGURATION.md#ssh-integration) · Since 1.8</sub>

Lokyr's terminfo entry, `xterm-lokyr`, tells programs what Lokyr does that the plain names leave out: styled and colored underlines, strikethrough, 24-bit color and synchronized updates. It counts when [`term`](CONFIGURATION.md#term) is `"xterm-lokyr"`, for the programs that read terminfo, such as `vim`, `less` and `tmux`. With the default `term`, `"xterm-256color"`, `ssh` works as it always does, and there's nothing to install.

A host that you reach over `ssh` lacks the entry until you install it there. Without it, a program on the host can't tell what a terminal named `xterm-lokyr` does: it may refuse to start, or draw garbled text.

So `ssh` in your shell picks the `TERM` of each session: `xterm-lokyr` toward a host where you installed the entry, and `xterm-256color`, which every host knows, toward any other. It opens no connection of its own, and puts nothing on a host.

A remote shell's commands get no marks either, until you install Lokyr's integration on its host: the install that puts the entry there also puts the shell integration of zsh, bash and fish, so that a remote shell's commands get their [blocks](blocks.md), their gutter's marks and the jumps between prompts, as your own shell's do.

### Connect to a host

Choose Shell › Connect to Host…, or press ⇧⌘K. The [palette](plugins/command-palette.md#the-hosts-picker) lists your tailnet's hosts while Tailscale runs, those online first, then the hosts that your `~/.ssh/config` names. Type part of a name, and press Return: a new tab opens, and Lokyr types `ssh` and the host at its shell's first prompt, so that the session takes the `TERM` above, with your config, keys and agent. Option-Return opens a split instead, and Shift-Return a new window. · Since 1.8

### Send files with Taildrop

<sub>macOS · a host of your tailnet that holds Lokyr's integration · Since 1.8</sub>

Drag files from the Finder onto a pane whose `ssh` session runs on a host of your tailnet, once the host holds [Lokyr's integration](#install-the-integration-on-a-host). A menu opens where you drop them:

- **Paste Paths** pastes their paths at the cursor, as any [drop](mouse-and-selection.md#drop-files-and-text) does.
- **Send with Taildrop** sends the files to the host with [Taildrop](https://tailscale.com/kb/1106/taildrop), through Tailscale's command line on your Mac. The menu names the device by its MagicDNS name.

A notice tells how far the send has gone, with a Stop button, then that it's done, or why it failed, in Tailscale's own words. A Mac puts the files in its Downloads folder by itself. A Linux host keeps them in its Taildrop inbox: the notice offers **Receive Here**, which types `tailscale file get --conflict=rename .` at the pane's prompt and runs it, so that the files move into the remote shell's folder.

**Try it**: run `ssh` to a Linux host of your tailnet that holds the integration, drag a file from the Finder onto the pane, and choose Send with Taildrop. When the notice says that it's sent, click Receive Here, then run `ls`: the file is there.

- **Send with Taildrop is dimmed** while the host is offline, and when you drop a folder or anything else that isn't a plain file.
- **The drop pastes the paths, with no menu,** when the pane's host isn't one device of your tailnet: when two devices answer to the name that the host goes by, such as two with the same system name, or when `ssh`'s destination and the name that the remote shell tells are two devices, as through a jump host, or the remote shell tells a name that no device of your tailnet has, as in an `ssh` session to another host from within the first. A shell that tells its system's whole name, such as a Mac's `name.local` or a server's `web01.example.com`, names the device whose name is that name's first part. · Since 1.8.1
- **Receive Here runs only at the host's own prompt**, while the pane's `ssh` session still reaches the device that the files went to, nothing is typed there, and the pane isn't [read-only](windows-and-tabs.md#make-a-pane-read-only). A read-only pane takes no drop either: no menu opens there. When the pane runs a program, or has text at its prompt, or the session has ended, the notice tells you to run `tailscale file get --conflict=rename .` on the host yourself.
- **Receive Here takes every file in the inbox**, those of earlier sends and of other devices too. A file whose name the folder already holds comes in under a numbered name, such as `hello (1).txt`, rather than over it.
- **On a Linux host, `tailscale file get`** may need root. If it says that access is denied, the files stay in the inbox: run `sudo tailscale set --operator=$USER` on the host once, then `tailscale file get --conflict=rename .` in the folder where you want them. From then on, Receive Here works as is.
- **Tailscale's command line** is the one that your `PATH` names, else Homebrew's, else the Tailscale app's. Without it, the notice says that it isn't installed.
- **Quitting Lokyr stops the sends** that are under way: the file that was going doesn't arrive, nor the files after it. If Lokyr stops on its own during a send, such as in a crash, the host may get that file cut short.
- **The files go one at a time**, each with its own name. A file that Lokyr can't read stops the send before that file goes out.

### Your first session to a host

Your first session to a host has `TERM=xterm-256color`, and works as it does in any terminal. As it starts, a notice at the window's top right names the host, as you typed it, and says that the host lacks Lokyr's terminfo entry. Nothing is printed in the terminal. The notice has two buttons:

- **Install on Host** brings the session's pane forward and opens the [install](#install-the-integration-on-a-host) for its host, as Shell › Install Lokyr Integration on Host… does.
- **Ignore This Host** adds the host to [`ssh-hosts-ignored`](CONFIGURATION.md#ssh-hosts-ignored) in your config, so that its sessions keep `TERM=xterm-256color`, and no notice comes for it again.

The notice goes by itself after a few seconds, unless the pointer rests on it. It comes once for each host: the sessions after it start without a word, with `TERM=xterm-256color`, until you install the entry. A session that ends before Lokyr sees it, such as one that the host refuses at once, doesn't count: the notice comes with the next one.

A host that your ssh config reaches through a jump host, or knows by a host key alias, is told apart with it. So two hosts that share an address behind two jump hosts are two hosts to Lokyr, each with its own notice and its own install. Lokyr remembers each as `user@host:port` and what reaches it, such as `me@10.0.0.5:22 ProxyJump=bastion` or `me@localhost:2222 HostKeyAlias=web-1`. A proxy command shows as a mark, `ProxyCommand=#` and sixteen digits, never as you wrote it.

### Install the integration on a host

1. Open a session to the host, such as `ssh me@build.example.com`.
2. Choose Shell › Install Lokyr Integration on Host…, or right-click the pane and choose it there.
3. A floating pane shows the `ssh` command that the install runs: the path of the session's own `ssh`, its arguments, and the folder that they belong to. Nothing runs until you press Return. Esc closes the pane.
4. `ssh` connects once more, and asks what it asks for a session, such as a password. The host's `sh` installs what [What goes on a host](#what-goes-on-a-host) lists, and the pane reports how it ended, one line for each part. Press a key to close it.

Lokyr remembers the host: your next sessions there have `TERM=xterm-lokyr`, and their commands get their marks in zsh, bash and fish. The session that is open keeps the `TERM` that it started with, and its shell started before the install. To change both, run these in the session:

```sh
export TERM=xterm-lokyr
exec "$SHELL" -l
```

To install from a command line instead, run `lokyr +ssh-install` in a Lokyr pane, with the arguments that you give `ssh` for that host. It asks nothing first:

```sh
lokyr +ssh-install -- me@build.example.com
```

To keep the entry out of some hosts, name them in [`ssh-hosts-ignored`](CONFIGURATION.md#ssh-hosts-ignored):

```toml
[terminal]
term = "xterm-lokyr"
ssh-hosts-ignored = ["*.example.com", "shared-box"]
```

### Remove the integration from a host

1. Open a session to the host.
2. Choose Shell › Remove Lokyr Integration from Host…, or right-click the pane and choose it there.
3. A floating pane shows the `ssh` command that the removal runs, as the install's does. Nothing runs until you press Return. Esc closes the pane.
4. `ssh` connects once more. The host's `sh` takes away what [What goes on a host](#what-goes-on-a-host) lists: the entry in your `~/.terminfo`, the files of the shell integration, fish's file, and the lines that end with `# lokyr-shell-integration` in your startup files, each with the blank line that the install put before it. Your own lines stay as they were, and a startup file that held nothing else goes. The pane reports each part, or that the host holds nothing of Lokyr's. Press a key to close it.

The removal asks the host whatever Lokyr remembers of it, so it reaches a host where another Mac installed the integration too. Lokyr then remembers the host as one without the entry: its next sessions have `TERM=xterm-256color`, with no line before them. The session that is open keeps its `TERM` and its shell's integration. To change both, run these in the session:

```sh
export TERM=xterm-256color
exec "$SHELL" -l
```

To remove from a command line instead, add `--remove`:

```sh
lokyr +ssh-install --remove -- me@build.example.com
```

### What a remote pane shows

Once a host holds the integration, a pane whose `ssh` session runs there names the host and the remote shell's folder, rather than the folder on your Mac: its tab and the window's title show the host's name and the folder's last part, such as `build: src`, and a pane's card, in a split or floating, shows the folder after the host, such as `build: /…/src`. A title that the remote shell or its program sets comes first, as in any pane. When the session ends and your own shell is back in front, they show your Mac's folder again. Your Mac's own panes stay your Mac's when its name on the network changes, such as when you join another network: a shell reports the name that your Mac had as the shell started, and Lokyr takes every name that your Mac had since the pane opened for your Mac's.

The paths that a remote pane shows are files on the host: ⌘-click on one opens nothing on your Mac, even where your Mac has a file of the same path, and a notice names the host. A path with its line opens on the host in an editor that connects over ssh, such as VS Code, when [`[links] editor`](CONFIGURATION.md#editor) names it · Since 1.8. [Links](links.md#open-a-file-on-an-ssh-host) tells the rest. A new tab or a split of a remote pane starts on your Mac, in the folder where you started `ssh`, or as [`new-directory`](CONFIGURATION.md#new-directory) says.

### What goes on a host

- **The terminfo entry**, which `tic` compiles into `~/.terminfo`, or into the folder that `TERMINFO` names on the host, even when the install runs as root. The install checks that the host finds it there.
- **The shell integration of zsh and bash**, two files, `lokyr.zsh` and `lokyr.bash`, in `~/.local/share/lokyr/shell-integration`, or in `lokyr/shell-integration` in the folder that `XDG_DATA_HOME` names on the host. You alone can read them. An install writes them whole each time.
- **A line that loads them in each shell's startup file**, for the shells that the host has: zsh's `~/.zshrc`, in the folder that `ZDOTDIR` names when it has one, such as one that your `~/.zshenv` sets, and bash's `~/.bashrc` and its login file, the first of `~/.bash_profile`, `~/.bash_login` and `~/.profile` that you have, or a new `~/.bash_profile`. Each line ends with the comment `# lokyr-shell-integration`, and goes at the file's end once: an install that finds it there adds nothing, and one that finds a line of an earlier version of Lokyr updates it where it is. A startup file that the install makes starts with the line `# lokyr-shell-integration made this file`, and a removal takes that file away when nothing of yours is in it. A file of yours stays, even an empty one. A script that reads the file with `set -e` goes on past the line, and a file with Windows line ends keeps them.
- **fish's integration**, a file, `lokyr.fish`, in `~/.config/fish/conf.d`, or in `fish/conf.d` in the folder that `XDG_CONFIG_HOME` names on the host, for a host that has fish. fish reads it by itself, so no line goes into your files. You alone can read it, and an install writes it whole each time. Its first line starts with `# lokyr-shell-integration`: a `lokyr.fish` of your own there stays as it is, and the install reports it, as fish doesn't load Lokyr's integration until you rename yours. fish 4 and later mark their commands themselves, and the file leaves them to it.

The integration on a host marks the commands of an interactive shell in a terminal, whatever terminal it is, unless its `TERM` is `dumb` or `linux`. It reports the shell's folder with the host's name, so that Lokyr knows that the folder isn't on your Mac. bash's marks hold when a file that bash reads after the line, or a prompt tool's setup such as starship's, adds to `PROMPT_COMMAND`: at each prompt, Lokyr's commands go back around yours. In bash 5.1 and later, they hold too when a file sets `PROMPT_COMMAND` anew, such as `PROMPT_COMMAND="history -a"` in `~/.bash_profile` after it reads `~/.bashrc`. It leaves your own `ssh` alone: on the host, `ssh` to another host runs as it always does. On a host that runs Lokyr too, such as another Mac, the shells of its own Lokyr panes load Lokyr's own integration, and each command is marked once.

- **The menu's items are dimmed** while the program in front of the pane isn't an `ssh` session: at your own prompt, in `ssh` with a remote command, or when another program runs the `ssh`, such as a `tmux` on your Mac. The pane's menu leaves them out then. Both items are there for any `ssh` session, as Lokyr learns which host it is only when the pane's `ssh` reads your ssh config, once you press Return.
- **A host that Lokyr remembers as holding its integration** gets no connection: the install says that there's nothing to do. To install it there again, such as once you install zsh, bash or fish there, make Lokyr forget the host first.
- **A host where an earlier version of Lokyr installed the entry alone** gets the shell integration at its next install.
- **A host that can't take the entry**, such as a host without `tic`: the install reports it, puts the shell integration there all the same, and the host's sessions keep `TERM=xterm-256color`. Run the install again once the host can.
- **A startup file that the host can't write**, or a folder of the integration's files or fish's `conf.d` that it can't write: the install reports it, and installs the rest. Lokyr remembers that the host holds the entry alone, so the next install tries again: make the file writable, then install again.
- **A host of none of zsh, bash and fish** gets the entry and the files of zsh's and bash's integration, and the install reports that no shell there loads them.
- **Install on Host after the session has ended** opens nothing: a notice tells you to install from a session to the host.
- **A failed install** keeps its pane open until you press a key, so that you can read what `ssh` said. Lokyr remembers nothing of a host that it didn't reach.
- **The install from the menu runs from your login shell**, so `ssh` gets what your shell's login files set, such as your `PATH` and your agent's socket in `~/.zprofile`. It doesn't read the files of an interactive shell, such as `~/.zshrc`, nor take anything from the `ssh` in the pane but its arguments. When the session connects and the install doesn't, run `lokyr +ssh-install` in the session's own shell, with the same arguments: it connects with that shell's environment. With csh, tcsh or a shell of another language, the install runs without your login files.
- **The install has no terminal and forwards nothing**: it leaves out the session's `-t`, `-A`, `-X` and `-Y`, and the command that it shows is the one that runs.
- **The exit status of `lokyr +ssh-install`** is `0` when the host holds the entry and took the shell integration whole, `1` when the host can't take the entry or a part of the shell integration isn't installed, and `255` when `ssh` didn't connect, as `ssh`'s own.
- **The install from the menu runs the session's own `ssh`**, by its path, with the session's arguments, in the session's folder. `lokyr +ssh-install` runs the `ssh` of your `PATH`. To run another, give its path: `lokyr +ssh-install --ssh /opt/homebrew/bin/ssh -- host`.
- **The hosts that [`ssh-hosts-ignored`](CONFIGURATION.md#ssh-hosts-ignored) names** get `TERM=xterm-256color`, whatever they hold, and no notice at their first session. An install on one puts the entry there all the same, and says that its sessions keep `xterm-256color`.
- **With another `term`**, such as the default, the menu's item installs the entry and the shell integration all the same, and says that the sessions keep their `TERM` until `term` is `"xterm-lokyr"`.
- **`ssh` with a remote command**, such as `ssh host ls`, with `-T`, `-N` or `-W`, or with its input redirected, such as `ssh host < script.sh`, works as it always does: it opens no terminal on the host.
- **A remote command with a terminal**, such as `ssh -t host vim notes` or `ssh -tt host tmux attach`, picks its `TERM` as a session does, since its program reads the `TERM` on the host. It counts when you ask for the terminal on the command line: with `-t`, or with `-o RequestTTY=yes` or `-o RequestTTY=force`. A `RequestTTY` in your ssh config file doesn't count for a command that you type after the host: that command keeps `TERM=xterm-lokyr`. When its host lacks the entry, add `-t`. Such a session to a new host shows no notice: the host's first session of its own shell does.
- **Your own `ssh` function** stays yours: its sessions have the `TERM` of your shell. An `ssh` alias runs as you wrote it: when it calls `ssh`, such as `alias ssh='ssh -A'`, that `ssh` picks the `TERM` as any other. In fish, an alias is a function.
- **Two hosts that share a user, an address and a port** are one host to Lokyr, unless your ssh config tells them apart with a jump host, a proxy command or a `HostKeyAlias`: one private address on two networks, such as `192.168.1.10` at home and at work, or a tunnel that takes turns on one local port. What you install on one counts for the other. To tell them apart, give each a `HostKeyAlias` in your ssh config, which also keeps their host keys apart.
- **A startup file that the host can't write** keeps its line at a removal, and the pane reports it: make the file writable, then remove again. A link stays a link, and its file keeps its mode.
- **A write that fails part way** at a removal, such as on a full disk, may cut the startup file. Its lines, without Lokyr's, stay whole in a file beside it, of its name followed by a number and `.part`, and the pane reports that file: give it back the startup file's name.
- **An entry that the removal can't take away**, such as one that the host's system holds of its own, stays, and the pane reports it. Lokyr remembers that the host holds the entry, so its sessions keep `TERM=xterm-lokyr`.
- **The exit status of `lokyr +ssh-install --remove`** is `0` when nothing of Lokyr's is left on the host, `1` when a part stays or the removal didn't run to its end, and `255` when `ssh` didn't connect.
- **To remove the integration by hand**, such as from the host itself, remove the entry's files there: `~/.terminfo/x/xterm-lokyr` and `~/.terminfo/l/lokyr` on a Linux host, `~/.terminfo/78/xterm-lokyr` and `~/.terminfo/6c/lokyr` on a Mac. Then remove the lines that end with `# lokyr-shell-integration` from your startup files, and the line `# lokyr-shell-integration made this file`, the folder `~/.local/share/lokyr/shell-integration` and fish's file, `~/.config/fish/conf.d/lokyr.fish`, and make Lokyr forget the host. [`shell-integration`](CONFIGURATION.md#shell-integration) and [`ssh-integration`](CONFIGURATION.md#ssh-integration) don't reach a host: its shells load what its files say.
- **To make Lokyr forget a host**, remove its line from `~/Library/Application Support/lokyr/state/ssh-hosts`. The host's next session has `TERM=xterm-256color`, and its notice comes again, unless [`ssh-hosts-ignored`](CONFIGURATION.md#ssh-hosts-ignored) names the host: Ignore This Host adds it there, and an ignored host never gets the notice. To be asked again, take it out of that list too.
- **To turn it off**, set [`ssh-integration`](CONFIGURATION.md#ssh-integration) to `false`: `ssh` then leaves `TERM` as it is, and no notice comes. The change applies to the next `ssh`, in any shell.
- **A shell on your Mac without the integration**, such as macOS's `/bin/bash`, reports no folder of its own after an `ssh` session ends: while a program runs in it afterwards, its tab and its title may keep the host's name, and its paths don't open, until a shell reports a folder again or you open a new tab.

## Your command history

Lokyr keeps the commands that you run in its panes while a plugin that offers them again is on, such as the [command suggestions](suggestions.md) and the [completions](completions.md), which are on by default. With none on, it keeps nothing. · not released yet

It keeps the last 10,000, each with its folder, its host if it ran over `ssh`, its exit status and the time it started, in `~/Library/Application Support/lokyr/state/command-history.jsonl`, a file that only your account can read. Lokyr sends it nowhere.

It never keeps a command that:

- starts with a space, whatever your shell's own settings say, so type one first when a command holds a secret
- you typed while the shell hid your typing, such as a password
- has several lines, or more than 2,048 bytes
- a program or a script ran, rather than you at the prompt

A plugin also finds the commands in your shell's own history file, such as `~/.zsh_history`, which Lokyr reads and never changes: the last 4 MB of it, for zsh and bash on your Mac.

To clear what Lokyr kept, open the [command palette](plugins/command-palette.md) and choose Clear Command History…. Lokyr asks you first, as the commands don't come back. Your shell's own file stays as it is, so its commands still show; delete the file, or edit it, to remove them too.

To forget a single command, click the key cap at the end of its suggestion and choose Forget This Command. A key can forget one too, with [`history.forget`](commands.md#edit) and the command's line:

```toml
[keys]
"ctrl+cmd+f" = { command = "history.forget", args = { line = "make deploy" } }
```

Lokyr then leaves the command out, even if your shell's file still holds it, until you run it again. To tell it there, it keeps a SHA-256 digest of the line, not the line.

## How it works

At each prompt and around each command, your shell prints escape codes that Lokyr reads and never shows:

- **OSC 133**, [semantic prompts](https://gitlab.freedesktop.org/Per_Bothner/specifications/blob/master/proposals/semantic-prompts.md): `A` where the prompt starts, `B` where your input starts, `C` where the command's output starts, and `D` with the exit status where it ends. zsh and fish 4 add the command line as you typed it to `C`, so that the header and the notification show it without a right prompt's text.
- **OSC 7**: the shell's folder, as a `file` URL of this Mac, or of the host's name for a shell on a host.
- **A note of the shell itself**, `OSC 133 ; E`, on your Mac alone: which shell it is, the file of its history (`HISTFILE`), and the folders where it looks for commands (`PATH`), sent again only when one of them changes. Lokyr takes it from the pane's own shell alone, by a token that no other program's output holds. · not released yet

In zsh, the integration also binds a key that no keyboard has, `CSI 133 ~`, by which Lokyr asks for [what completes the word that you type](completions.md#how-it-works). A copy of the shell answers through a socket that only your account can reach, so nothing shows in the pane. · not released yet

In bash 4.4 and later, the output's mark comes from `PS0`, so the integration sets no trap: your own DEBUG trap, `$_` and the commands that your keys run through `bind -x`, such as fzf's, stay as they are. An older bash marks the output from a DEBUG trap, unless you have one of your own.

At each prompt, after your own prompt commands run and before the shell draws the prompt, the integration puts its marks around your prompt, so a prompt theme that sets `PS1` keeps working.

When you resize the window, bash draws only the last line of its prompt again. The integration's mark tells Lokyr so, and a prompt of several lines keeps the ones above. · not released yet

In bash, the integration's prompt commands run first and last, around yours, so that the first one reads your command's exit status and the last one comes after a theme that sets `PS1`. When a tool or a command of yours puts its own before or after them, they go back around yours at the next prompt. bash-preexec, which atuin uses, keeps its own first and last commands around them, and its hooks see the first command that you run in a new shell too. · Since 1.8

## Limits

- **macOS's `/bin/bash`** gets no integration unless you add it by hand.
- **Remote shells** over `ssh` get no integration until you [install it on their host](#install-the-integration-on-a-host), and then in zsh, bash and fish alone. Shells that report their prompts on their own, such as fish 4 and later, get their marks with nothing to install. A remote shell's blocks don't run again: Lokyr runs a command again only on your Mac. · Since 1.8
- **`ssh` that another program runs**, such as a script or an editor's remote session, isn't your shell's `ssh`: its session has the `TERM` of the program that started it, whatever the host holds. · Since 1.8
- **Programs that you run with `sudo` on a host**, and a second `ssh` from that host to another, don't find the terminfo entry: it is in your home folder on the first host alone. [Programs over ssh draw garbled text](#programs-over-ssh-draw-garbled-text) tells what to do. · Since 1.8
- **A bash older than 4.4 with a DEBUG trap of its own** gets no output marks.
- **bash 4.4 to 5.0 on a host** loses its marks when a file that bash reads after Lokyr's line sets `PROMPT_COMMAND` anew, such as `PROMPT_COMMAND="history -a"` in `~/.bash_profile` after it reads `~/.bashrc`: set it before that line, or add to it, as `PROMPT_COMMAND="history -a; $PROMPT_COMMAND"`. · Since 1.8
- **A click in the command line** moves nothing in a remote shell over `ssh`, as `ssh` is the program in front, nor in a bash older than 4.4 with a DEBUG trap of its own. A program that a shell runs, such as `cat` of a file or a REPL, gets no keys from a click or a selection, whatever prompts' marks its output holds: Lokyr sends them to a shell in front alone. · Since 1.3
- **fish 4.0** reports its prompts without saying that it takes clicks, so a click in its command line moves nothing. fish 3, with the integration, and fish 4.1 and later take them. · Since 1.3
- **The command history** has no commands of fish 4 and later, which reports its prompts itself, nor of a shell that gets no integration. It leaves out only what [Your command history](#your-command-history) lists: Lokyr doesn't read the patterns that keep a command out of your shell's own file, such as zsh's `HISTORY_IGNORE` and bash's `HISTIGNORE`. · not released yet
- **A program that takes the whole screen**, such as an editor, shows no prompts and gets no marks while it runs.
- **A shell whose prompt marks its start alone**, with no `B` nor `C`, such as a shell over `ssh` that prints `A` and nothing more, keeps its prompt's text through a resize, its lines reflowing as the shell draws the prompt again: Lokyr can't tell its prompt from its commands' output, which stays. · Since 1.6.1

## Troubleshooting

### Commands get no marks

**Why**: the shell isn't one that Lokyr loaded the integration into, such as `/bin/bash` or a shell started from another, or the integration is off. Over `ssh`, the host lacks the integration, or the shell started before you installed it.

**Fix**: check that [`shell-integration`](CONFIGURATION.md#shell-integration) is `true`, open a new tab, or add the integration by hand as [above](#set-it-up-by-hand). Over `ssh`, [install the integration on the host](#install-the-integration-on-a-host), or start the session's shell again with `exec "$SHELL" -l`.

**Check**: in zsh or bash, run:

```sh
echo "${_lokyr_integration-none}"
```

You should see `1`. In fish, `echo $version` should print 4 or later, or `functions -q __lokyr_prompt_start; and echo 1` should print `1`.

### ⌘↑ jumps past your last commands to an older prompt

**Why**: the commands ran in a shell that you started from another one, such as `bash` typed in a zsh pane, which has no integration: to Lokyr, its whole session is the output of the command that started it, so ⌘↑ goes to that command's prompt.

**Fix**: source your shell's script in that shell, as [above](#set-it-up-by-hand), or make it your login shell.

**Check**: in zsh or bash, `echo "${_lokyr_integration-none}"` prints `none` without the integration, and `1` once you source it. In fish 3, `functions -q __lokyr_prompt_start; and echo 1` prints `1` once you source it.

### A click in the command line doesn't move the cursor

<sub>Platforms: macOS · Since 1.3</sub>

**Why**: [`[cursor] click-to-move`](CONFIGURATION.md#click-to-move) is `false`, the shell has no integration, the program in front is not a shell, such as `ssh`, the shell is fish 4.0, or a bash older than 4.4 has a DEBUG trap of its own.

**Fix**: set `click-to-move` to `true`, or use bash 4.4 or later, such as Homebrew's, or fish 4.1 or later.

**Check**: type `echo hello world`, click on the `w`, then type `X`: the line reads `echo hello Xworld`.

### Programs over ssh draw garbled text

<sub>Platforms: macOS · Since 1.8</sub>

**Why**: [`term`](CONFIGURATION.md#term) is `"xterm-lokyr"`, and the program doesn't find Lokyr's terminfo entry on the host. Either the session has `TERM=xterm-lokyr` toward a host that lacks the entry: [`ssh-integration`](CONFIGURATION.md#ssh-integration) is `false`, the session didn't start from your shell's `ssh`, the entry was removed from the host while the session was open, or it is a remote command whose terminal your ssh config file asks for, with `RequestTTY`. Or the entry is in your home folder there, and the program runs as another user, such as with `sudo`.

**Fix**: install the entry on the host, as [Install the integration on a host](#install-the-integration-on-a-host) tells, or by hand:

```sh
infocmp -x xterm-lokyr | ssh host -- tic -x -
```

For the programs that you run with `sudo`, install the entry for every user of the host. On the host, when your session there has the entry:

```sh
infocmp -x xterm-lokyr | sudo tic -x -
```

To go without the entry for one session, start it with a `TERM` that every host knows:

```sh
TERM=xterm-256color ssh host
```

**Check**: on the host, `infocmp xterm-lokyr` prints the entry, and `echo $TERM` prints `xterm-lokyr`.

### New tabs open in your home folder

**Why**: the shell doesn't report its folder, because it has no integration.

**Fix**: as for [commands that get no marks](#commands-get-no-marks).

## For shell authors

To have Lokyr understand your shell or your prompt, print these codes. Each ends with the string terminator, `\033\\`; the bell character, `\a`, works too.

At the prompt's start:

```sh
printf '\033]133;A\033\\'
```

Where the input starts, after the prompt:

```sh
printf '\033]133;B\033\\'
```

As the command starts, with the command line percent-encoded in `cmdline_url` if you have it:

```sh
printf '\033]133;C;cmdline_url=ls%%20-l\033\\'
```

As the command ends, with its exit status:

```sh
printf '\033]133;D;%s\033\\' "$?"
```

The shell's folder, as a `file` URL, its path percent-encoded but for its letters, digits and `/._~-`. In bash:

```bash
lokyr_report_folder() {
    local LC_ALL=C url= byte i
    for ((i = 0; i < ${#PWD}; i++)); do
        byte=${PWD:i:1}
        case $byte in
            [A-Za-z0-9/._~-]) url+=$byte ;;
            *) printf -v byte '%d' "'$byte"; printf -v byte '%%%02X' "$((byte & 255))"; url+=$byte ;;
        esac
    done
    printf '\033]7;file://%s%s\033\\' "$HOSTNAME" "$url"
}
```

Other options of `A`, and the right prompt:

- **`cl=line`** for a line editor that moves its cursor with the left and right arrows within the line, so that a click in the command line moves the cursor. · Since 1.3
- **`cl=m`** for a line editor that moves across the lines of a command of several lines with the arrows; Lokyr then counts each line's end as one arrow. · Since 1.3
- **`click_events=1`** hands Lokyr's clicks in the command line to the shell itself, in the mouse's SGR encoding, at their row on the screen; `click_events=2` counts the row from the row of the prompt's `A`, as the [click events' specification](https://sw.kovidgoyal.net/kitty/shell-integration/#notes-for-shell-developers) describes. · Since 1.3
- **A right prompt**, such as zsh's `RPROMPT`, starts with `OSC 133 ; P ; k=r` and ends with `B`, so that its text is no part of the command line that a click counts. · Since 1.3
- **`redraw=last`** for a shell that draws only the prompt's last line again when the window's size changes, as bash does, so that Lokyr keeps the lines above it; `redraw=0` for one that draws nothing. Without either, Lokyr expects the whole prompt. · Since 0.7
- **A secondary prompt**, such as bash's `PS2`, starts with `OSC 133 ; P ; k=s`, so that with `redraw=last` the lines you already entered stay when the window's size changes. · not released yet

## See also

- [Blocks](blocks.md)
- [The command header](plugins/command-header.md)
- [AI agents](agents.md), where a program's reported state ends when the shell's next prompt starts
- [The configuration guide](CONFIGURATION.md): [`shell-integration`](CONFIGURATION.md#shell-integration), [`ssh-integration`](CONFIGURATION.md#ssh-integration), [`ssh-hosts-ignored`](CONFIGURATION.md#ssh-hosts-ignored), [`click-to-move`](CONFIGURATION.md#click-to-move), [`gutter`](CONFIGURATION.md#gutter), [`long-command`](CONFIGURATION.md#long-command), [`new-directory`](CONFIGURATION.md#new-directory)
