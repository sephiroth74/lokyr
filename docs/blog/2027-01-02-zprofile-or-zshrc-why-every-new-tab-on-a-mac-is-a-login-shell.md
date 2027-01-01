# .zprofile or .zshrc? Why every new tab on a Mac is a login shell

You install Homebrew, open a new tab, and zsh says `command not found: brew`. You put an alias in `~/.bashrc`, and bash ignores it. You add a folder to your `PATH` in `~/.zshenv`, and it ends up somewhere other than where you put it.

These problems have one root. On a Mac, the shell in every new tab is a login shell. A login shell reads different files than the shell you start by typing `zsh`, and Lokyr starts its shells that way too. This post covers:
- how Lokyr starts your shell, and which files zsh reads because of it;
- where macOS's `path_helper` changes your `PATH`;
- where a folder goes on your `PATH`, and what happens if you put it somewhere else;
- a bug we had, where a command skipped those files.

## Ask your shell

zsh can tell you what kind of shell it is. Open a new pane and run:

```zsh
[[ -o login ]] && echo login || echo "not login"
[[ -o interactive ]] && echo interactive || echo "not interactive"
```

In a new Lokyr pane, you get `login` and `interactive`. Now type `zsh` and run them again: `not login`, `interactive`. In a script, or in `zsh -c '…'`, it's neither.

Each kind of shell reads different files.

## Which files, in which order

zsh has four startup files. For each one, it reads the system's copy in `/etc` first, then yours in your home folder (or in `$ZDOTDIR`, if you set it):

| The shell | What it reads, in order |
|---|---|
| A new tab or pane: login and interactive | `.zshenv`, `.zprofile`, `.zshrc`, `.zlogin` |
| `zsh` typed in a pane, or `exec zsh`: interactive | `.zshenv`, `.zshrc` |
| A popup's command in Lokyr, or `zsh -l -c`: login | `.zshenv`, `.zprofile`, `.zlogin` |
| A script, or `zsh -c`: neither | `.zshenv` |

On macOS, `/etc/zprofile` and `/etc/zshrc` exist, and there is no `/etc/zshenv`. Note the third row: a login shell that runs one command isn't interactive, so it never reads `.zshrc`.

![zsh's startup files in the order it reads them, from /etc/zshenv to ~/.zlogin, and which of them each kind of shell reads: a new pane reads them all; a zsh typed in a pane reads the two zshenv and the two zshrc; a popup's command reads the zshenv, zprofile and zlogin files; a script reads the zshenv files alone. /etc/zprofile runs path_helper, which rebuilds the PATH before ~/.zprofile](images/2027-01-07-startup-order.svg)


*`/etc/zshenv` and `/etc/zlogin`, which macOS doesn't have, are dimmed.*

You can watch it happen. The `sourcetrace` option makes zsh print each file as it loads it:

```zsh
zsh -o sourcetrace -lic exit   # a login shell, as in a new tab
zsh -o sourcetrace -ic exit    # a shell you typed
zsh -o sourcetrace -lc exit    # a login shell that runs one command
zsh -o sourcetrace -c exit     # a script
```

![A Lokyr pane running the four sourcetrace commands, one after the other: each lists the startup files that its kind of shell reads, in order, from ~/.zshenv to ~/.zlogin for the login shell and ~/.zshenv alone for the script](images/2027-01-07-sourcetrace.png)

## Why a login shell, every time

On a Mac, an app that you start from the Dock or the Finder gets its environment from `launchd`. Its `PATH` is `/usr/bin:/bin:/usr/sbin:/sbin`, and nothing you set in a file is in it. No shell of yours ran before the terminal opened. So the terminal's shell has to be the one that reads your profile, and it does so in every tab.

Lokyr starts your shell the way macOS's own terminal does: through `login`. Every pane runs this line, with your shell's name and path in place of `zsh`:

```sh
/usr/bin/login -flp "$USER" /bin/bash --noprofile --norc -c \
  '( exec -l -a zsh /bin/zsh ); status=$?; printf "\033]133;D;%d\007" "$status"; exit "$status"'
```

Each part has a reason:

- `login` records the session as a terminal's, as the system expects.
- `-f` skips the password, since you're logged in already.
- `-p` keeps the environment that Lokyr prepared.
- `-l` keeps the working directory, so a new pane opens where you were. It also stops the shell from being a login shell. So a short `bash` in between starts it with `exec -l`, which puts a `-` back before its name: `-zsh`. That dash is what makes zsh a login shell.

The `bash` in between has a second job. `login` exits with 0 whatever your shell's exit status was, and it closes the file descriptors that could carry that status. So `bash` waits for your shell and reports the status through the terminal itself, as the end of a command in the OSC 133 protocol: `133;D;status`. For a shell that a signal ended, the status is 128 plus the signal's number. This costs one more process per session.

Lokyr has started shells this way since its first commit that ran a program in a pseudo-terminal, on 16 October 2026. The exit status was added eleven days later. On Linux, Lokyr puts the `-` before the shell's name directly.

## path_helper, between the two files

macOS's `/etc/zprofile` runs one command:

```zsh
eval `/usr/libexec/path_helper -s`
```

`path_helper` builds a new `PATH` in three steps:
1. the folders in `/etc/paths`: `/usr/local/bin`, `/System/Cryptexes/App/usr/bin`, `/usr/bin`, `/bin`, `/usr/sbin`, `/sbin`;
2. the folders in the files of `/etc/paths.d`;
3. the folders of the `PATH` it was given that aren't there yet, in their order.

That explains the third problem at the top. `~/.zshenv` runs before `/etc/zprofile`, so a folder you put first in `~/.zshenv` ends up after the system's folders once `path_helper` has run. `~/.zprofile` runs after `/etc/zprofile`, so what you put first there stays first.

It also explains `brew`. On Apple Silicon, Homebrew lives in `/opt/homebrew`, which isn't in `/etc/paths`. Its installer ends by telling you to add a line like this to `~/.zprofile`:

```zsh
eval "$(/opt/homebrew/bin/brew shellenv)"
```

In `~/.zprofile`, the line runs in every new tab, after `path_helper`, and puts `/opt/homebrew/bin` and `/opt/homebrew/sbin` first. The tab you installed from keeps the old `PATH`, so `brew` only works once you open a new one (unless you also run the eval line there, as the installer says).

Lokyr adds one folder of its own. Before the shell starts, it puts the folder of its `lokyr` and `sleip` commands at the end of `PATH`, unless it's there already. `path_helper` keeps that folder after the system's folders, and the folders that `~/.zprofile` adds go before it. So a `lokyr` of your own, such as Homebrew's, comes first. For other terminals and scripts, Lokyr › Install Command Line Tools… links `lokyr` and `sleip` into `/usr/local/bin`, which is in `/etc/paths`.

## Putting a folder on your PATH

Here is an example. You keep your own scripts in `~/.local/bin`, and you installed Git with Homebrew, so you want `/opt/homebrew/bin/git` to win over Apple's `/usr/bin/git`. Put these two lines in `~/.zprofile`:

```zsh
eval "$(/opt/homebrew/bin/brew shellenv)"
export PATH="$HOME/.local/bin:$PATH"
```

Open a new pane and ask zsh where `git` comes from, then list the `PATH` one folder per line:

```zsh
% whence -a git
/opt/homebrew/bin/git
/usr/bin/git
% print -l $path
/Users/admin/.local/bin
/opt/homebrew/bin
/opt/homebrew/sbin
/usr/local/bin
/System/Cryptexes/App/usr/bin
/usr/bin
/bin
/usr/sbin
/sbin
/var/run/com.apple.security.cryptexd/codex.system/bootstrap/usr/local/bin
/var/run/com.apple.security.cryptexd/codex.system/bootstrap/usr/bin
/var/run/com.apple.security.cryptexd/codex.system/bootstrap/usr/appleinternal/bin
/pkg/env/global/bin
/Applications/Lokyr.app/Contents/MacOS
```

Your folder comes first, then Homebrew's, then the system's, then Lokyr's.

Now move the same two lines to `~/.zshenv`. In a new pane, `path_helper` runs after them, and `whence -a git` puts `/usr/bin/git` first. `~/.local/bin` and `/opt/homebrew/bin` now come after the system's folders, so a script of yours with the same name as a system command loses to it. In a `zsh` that you type in that pane, `~/.zshenv` runs again with no `path_helper` after it, and your folders come first again. So `git` can be one program in the tab and another in the shell you typed there.

Move them to `~/.zshrc` instead, and a new pane looks right, since `~/.zshrc` runs after `path_helper`. Two things break, though:
- A popup's command doesn't read `~/.zshrc`. A popup that runs `lazygit` finds no `lazygit`.
- Every `zsh` you type reads `~/.zshrc` again, on top of the `PATH` it inherited, so `~/.local/bin` shows up twice.

| Where the lines are | A new pane | A `zsh` typed in it | A popup's command | Your folders after `path_helper` |
|---|---|---|---|---|
| `~/.zprofile` | yes | inherited | yes | first |
| `~/.zshenv` | yes | yes, a second copy | yes | after the system's |
| `~/.zshrc` | yes | yes, a second copy | no | first |

So `PATH` goes in `~/.zprofile`. zsh keeps the same folders in an array, `path`, tied to `PATH`. `typeset -U path` keeps only the first copy of each folder that you add to `path`, so running the file again adds nothing twice:

```zsh
# ~/.zprofile
typeset -U path
eval "$(/opt/homebrew/bin/brew shellenv)"
path=(~/.local/bin $path)
```

After you change `~/.zprofile`, a new tab reads it. `exec zsh -l` replaces the shell you're in with a new login shell, which reads all the files. `source ~/.zprofile` runs that one file again in the open shell. Without `typeset -U path`, it adds `~/.local/bin` a second time.

For one pane alone, type the line instead of writing it to a file:

```zsh
export PATH="$PWD/bin:$PATH"
```

It reaches that shell and whatever it starts, scripts included, but not the other panes. Before each prompt, Lokyr's shell integration sends the pane's `PATH` to Lokyr when it has changed. So from the next prompt on, the completion popup lists the commands in that folder too. This has been the case since 1.10.

## Where the rest goes

- **`~/.zshrc`**: aliases, functions, the prompt, options, completion, key bindings. Every interactive shell reads it, including a `zsh` that you type, but a popup's command doesn't.
- **`~/.zshenv`**: as little as you can. Every zsh reads it, scripts included, before `path_helper`. A script that you run from a pane already inherits the pane's `PATH`.
- **`~/.zlogin`**: rarely needed. It runs after `~/.zshrc`, in login shells.

## bash asks the same question

bash makes the same split, with other file names. A login bash reads `/etc/profile`, which on macOS runs `path_helper` too. Then it reads the first of `~/.bash_profile`, `~/.bash_login` and `~/.profile` that it finds. It never reads `~/.bashrc`, which is for a bash that you start from another shell. Since every tab on a Mac is a login shell, a `~/.bashrc` on its own does nothing there. `PATH` goes in `~/.bash_profile`, and the usual fix for everything else is one line in that file:

```sh
[ -r ~/.bashrc ] && . ~/.bashrc
```

macOS's own bash, `/bin/bash`, is version 3.2. Homebrew's is a later one.

## Getting in without touching your files

Lokyr's shell integration marks each prompt, command and exit status. That gives you the marks in the gutter and the jumps between prompts. It has to load into your shell without a line in your files. It also has to load after your files, since a prompt theme may set hooks of its own.

For zsh, it gets in through `ZDOTDIR`. Lokyr sets `ZDOTDIR` to a folder of its own and keeps yours aside. zsh then reads `$ZDOTDIR/.zshenv`, which is Lokyr's. It has 23 lines, and the first thing it does is put your `ZDOTDIR` back. Shortened here:

```zsh
if [[ -n "${LOKYR_ZSH_ZDOTDIR+X}" ]]; then
    builtin export ZDOTDIR="$LOKYR_ZSH_ZDOTDIR"
    builtin unset LOKYR_ZSH_ZDOTDIR
else
    builtin unset ZDOTDIR
fi
# …then your own .zshenv, and in an interactive shell:
if [[ -o interactive ]]; then
    builtin source -- "${${(%):-%x}:A:h}/lokyr-integration"
fi
```

From there zsh goes on as usual. It reads your `.zprofile`, `.zshrc` and `.zlogin` from your own folder, since `ZDOTDIR` is yours again. The integration's prompt hooks wait for the first prompt, and then put themselves after yours.

A test checks this. It starts zsh in a home of its own, whose `.zshenv` exports a variable and whose `.zshrc` defines an alias and a hook that sets the prompt. Then it checks that the variable, the alias and your `ZDOTDIR` are there, and that the marks come in order.

bash has no `ZDOTDIR`. Lokyr starts it in POSIX mode, which reads only the file that `ENV` names. The integration then leaves POSIX mode and reads your files itself, as a login bash would: `/etc/profile`, then the first of `~/.bash_profile`, `~/.bash_login` and `~/.profile`. macOS's bash 3.2 doesn't read `ENV` in POSIX mode. So it gets no integration unless you add [one line](../shell-integration.md#set-it-up-by-hand) to `~/.bash_profile`.

## When a command missed the login files

Lokyr also runs single commands in your login shell:
- a popup's command, whether from your keys or from a plugin;
- a script that you open in Lokyr;
- the window of a man page, when Lokyr can't find man itself.

These used to run as a login shell with a command: `-bash -c '…'`.

That worked for zsh and fish. bash, though, treats the `-` before its name as a login only while it reads commands from you. With `-c`, it read neither `/etc/profile` nor `~/.bash_profile`, and `sh` did the same. So if bash was your shell, a popup that ran `lazygit` found no `lazygit`, because the folders that `~/.bash_profile` adds to `PATH`, such as Homebrew's, weren't there.

Lokyr 1.8.1, out on 12 December 2026, puts the command after `-l -c` for every shell that takes `-l`: sh, bash, zsh, dash, ksh, fish and others. csh and tcsh keep `-c` alone. A test runs each shell that the machine has, in a home of its own whose login files set a variable, and checks that the command sees the variable, with bash too. These login files are the ones that hold your `PATH`. zsh's `.zshrc` isn't one of them, which is one more reason to keep `PATH` out of it.

## Try it

1. Open a new pane and run `[[ -o login ]] && echo login`: it prints `login`.
2. Run `zsh -o sourcetrace -lic exit` and read the order of your files.
3. Run `whence -a git` and `print -l $path`, and check that the folders you want first are first.
4. Run `echo "${_lokyr_integration-none}"`: `1` means the integration loaded, after your files.

[Shell integration](../shell-integration.md#which-shells-get-it) covers what Lokyr does for each shell, and [Floating panes](../floating-panes.md#run-a-command-in-a-popup) covers how a popup's command runs after your login files.

Lokyr is free and open source, under the MIT License, for macOS 26 or later on Apple Silicon: [install it](https://lokyr.dev/#install).
