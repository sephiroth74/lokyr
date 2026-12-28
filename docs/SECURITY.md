# Security and robustness

A terminal sees everything that is typed and printed, passwords included. That makes security a property of the whole project, not a separate module.

## Threat model

| What we defend against | Example |
|---|---|
| Untrusted output | A file or a remote host that prints malicious escape sequences (`cat`, `ssh`, `curl`) |
| Malicious paste | Text copied from a web page that hides commands or escape sequences |
| Third-party plugins | A plugin trying to read the screen, the clipboard or the network without permission |
| Tampered packages | An archive altered on the CDN, or a compromised publisher account |
| Local processes | A process of another account trying to drive the terminal through the IPC socket |
| AI agents | An agent that reads output it cannot trust, and is told by it to type into another pane through the MCP server (prompt injection) |
| The update channel | A feed or a DMG altered on its host, or a signing key stolen, to install another app over Lokyr's |

Out of scope: a process running as the same account with full privileges. It could read the terminal's memory anyway.

## Terminal defaults

| Feature | Default | Why |
|---|---|---|
| Clipboard read (OSC 52 with `?`) | Off; `[clipboard] read = "ask"` asks with an alert at each read, whose default button refuses | A remote program could read the clipboard |
| Clipboard write (OSC 52) | On, up to 1 MiB | tmux, Neovim and similar tools need it over ssh |
| Title report (CSI 21 t) | Off | The classic way to inject text into the shell's input |
| Rectangle checksums (DECRQCRA) | Off; test suites such as esctest turn them on, as iTerm2 asks | A program could read, a cell at a time, what others showed on the screen |
| Window operations (XTWINOPS 1 to 4 t, 8 to 11 t, 13 t, 15 t and 19 t, DECSLPP, DECSNLS, DECCOLM) | Off, which is stricter than xterm: its `disallowedWindowOps` lets programs move and resize the window, and read these reports, by default, and DECCOLM needs only mode 40, which programs set themselves | A program could resize, move or iconify the window at will, clear the screen with DECCOLM, and learn where the window is and how large the display is; with the operations on, a side that changes takes 1000 cells at most |
| Report replies | Well-formed data only, never program-controlled text | Prevents injection through replies |
| Pasted text | Control characters stripped, ESC and the rest of C0, DEL and C1, except tab and line breaks, with or without bracketed paste | Stops a paste from ending bracketed paste from the inside (`\e[201~`), or from sending ESC to an editor |
| A paste of several lines into a program that does not ask for bracketed paste | Asks for confirmation, with the text's first lines as the program would get them; a single line with a line break after it pastes without the line break. `[clipboard] confirm-paste` asks always, or never | Avoids running commands by accident, as a line break reaches the program as Return |
| Links: OSC 8 hyperlinks, and the URLs and the paths of the text | `http`, `https`, `mailto` and `file` only, checked by the host for every plugin (a key of the config to change them comes later); a `file` URL of another machine refused; a URL or a file asks first, showing its target in full, unless `[links]` says otherwise; opened with ⌘-click, the link that would open underlined under the pointer while ⌘ is held, and the target shown on hover later in F3; a file that would run rather than open, as a program, an application, an installer, or a file that a terminal or another runner of documents would open, shown in the Finder, selected, as the file that a symbolic link or an alias leads to; decided in the portable layer, `app-core`, from what the platform tells of the target, and decided again as a question's answer comes, the platform's own open refusing a program too | No schemes that launch other apps, and no click that runs a program that the screen named |
| Quick Look of a path or a link (macOS): a force click, ⌘Y or the context menu | Shown with no question, as nothing opens or runs: a file, a folder, or the page of an `http` or `https` URL alone, which loads from its site. Asked by hand alone: a plugin's own request is refused but Lokyr's, and the command needs `user-commands`. The panel's title is the host that the system finds in the URL, which is the one that it loads, a long one's end; a URL without a host shows nothing. Of a text file that the system doesn't know, the panel shows a read-only copy in a folder that the account alone reads, removed as the panel closes, and at the next Quick Look after a crash. While `ssh` runs in the pane, a path shows no file, as it names one on the host · not released yet | No click that runs what the screen named, and no page that passes for another site's |
| What the system opens with Lokyr as the default terminal: `ssh` and `x-man-page` links, scripts and executables | Nothing until Lokyr › Make Lokyr the Default Terminal is chosen, which macOS confirms. An `ssh` link, which any web page can give, runs `ssh`, as the app's `PATH` finds it, of the link's port, of digits alone, then `--` and its user and host, each of the characters of a name, letters, digits, `.`, `_` and `-`, not from `-` or `.`, or an IPv6 address in brackets, never through a shell; a link of anything else opens nothing. A man page's link opens its page as Open man Page does, of a page's name alone. A script runs in the login shell of its path in single quotes, `exec` of it where it is executable, else of the interpreter that its first line or its extension names, each word in single quotes; a path or a word of a backslash, `!` or a control character, which a shell might read otherwise (tcsh and csh read `!` even in single quotes), does not run, of a notice; a file of no script's extension runs only if it is executable or its first line is `#!`. A script of macOS's quarantine attribute, a download's, of no approval of Gatekeeper's, runs only once Lokyr's question is answered Run | No link that runs an option of `ssh`, as `-oProxyCommand`, or a shell's command; no downloaded script that runs without a question |
| Notifications from sequences (OSC 9, 777, 99) | Only when the window is not focused, one every 2 seconds for each window at most, their title and text cut at 256 and 2,048 characters | Avoids spam |
| OSC/DCS/APC payloads | Size limits per type, 64 KiB, and per OSC command where one needs more, 1 MiB for OSC 52; a memory quota for inline images, `[terminal] image-memory` | Avoids memory exhaustion |
| Images that a program names rather than sends, by a file's path, a temporary file or shared memory, in the graphics protocol (`t=f`, `t=t`, `t=s`) | Read while every program of the pane's terminal, and every one that they started, is one of this Mac's own: refused while one of them may pass on what another machine, a container or another terminal prints, by its name, `ssh`, `docker`, `kubectl`, `tmux`, a serial line's and the like, and in the panes of tmux's tabs; in doubt, refused. A path is read of a regular file alone, as the account that runs Lokyr may read it, the file that its links lead to, never one under `/dev`, and of a PNG alone, looked at before its bytes are taken, and it is never removed. A temporary file is removed once read only where its real path is in the system's folders of temporary files and holds `tty-graphics-protocol`, as the protocol asks; shared memory once read whole, of the size that the program tells, and where it is a PNG if the program says so: of plain pixels nothing in it tells that it is an image, so that shared memory of a name that a program knows goes too. Each within `[terminal] image-memory`, read off the main thread, 5 seconds at most. A file that is not there, one that may not be read and one that is no image have the same reply · not released yet | A host at the other end of `ssh`, or a file that is only printed, could learn which files are there, or have one removed |
| Files dropped on a program that asks for drops (OSC 72) | Given only what was dropped, once it was dropped: a request for anything else, or before, is refused. A program of this Mac is told the paths, as a paste of them would tell it. One that says that it runs on another machine, or that says nothing while a program in front, by its name, may pass on what another machine or a container prints, as `ssh`, `docker` or `tmux`, is told the names alone, under a folder that no machine has, `/lokyr-dropped`, and reads the files through the terminal. Their folders are read as it asks for them, each entry within the folder that was dropped; a link is told as a link and never followed; a device, a socket or a pipe is never read. 128 requests at once, 16 MiB of names and 64 MiB of other data at most, and a program that reads nothing for 90 seconds, or asks for nothing for 5 minutes, ends its drop. Nothing goes to a read-only pane, nor while ⇧ is held · not released yet | A server could learn where the files are, or read through a link or a crafted request what was not dropped |
| What a program drags out of its pane (OSC 72) | Started by the left button held down over the program's own pane alone, once the pointer moves: an offer that comes at any other time is refused, and none of it is kept. Nothing is dragged while the program hides what is typed, out of a read-only pane, or with ⇧ held, which selects. Files go by their paths, and only of a program that runs on this Mac: one that says that it runs on another machine, a list that names another host, and a program behind `ssh`, `docker` or `tmux`, or in tmux's tabs, drag none. Links are of `http` and `https` alone. 64 MiB of data, 1000 files and 16 pictures at most, and data that doesn't come within 5 seconds of a drop is given up · not released yet | A server's output could have the user drop a file of their own Mac, named by its path, into another app, as what it shows on the screen |
| The command line tools' links (macOS) | Nothing until Lokyr › Install Command Line Tools… is chosen, which links `lokyr` and `sleip` into `/usr/local/bin`: an administrator's rights through `osascript`, of the system's question of a password, where the account that runs Lokyr may not write there, never a helper tool installed; another program's file or link replaced only once confirmed, a folder never | `/usr/local/bin` is the system's own, and the app holds no rights of its own |
| Names of files that complete the word typed at the prompt, `completions` | Quoted for the shell, so that a name such as `$(rm -r x)` is typed as the name it is; a control character, or one that hides or turns the text around, is shown and typed by its code, never as itself · not released yet | A file whose name was chosen by another, as in an archive, could run a command or show as another file |
| Secure Keyboard Entry (macOS) | Automatic while the terminal of the focused window echoes nothing in canonical mode, as a password's prompt sets it, which its output and each key tell, never a timer; not in raw mode, as vim's, which echoes itself; Lokyr › Secure Keyboard Entry keeps it on until Lokyr quits; never while another app is active; a 🔒 before the focused window's title while it is on; while the terminal hides the input, the cursor a lock in its cell · Since 1.8 | Stops other apps from reading keystrokes |
| Secure Keyboard Entry of tmux's panes (macOS) | Of a pane of tmux's tabs, the terminal of its tmux pane, as tmux names it, read where tmux's client runs in the foreground of the pane that started it on this Mac alone, opened for its settings and closed at once; none of a tmux on a server reached with `ssh` · Since 1.9.1 | Stops other apps from reading keystrokes typed into tmux |

## Plugins

- **Capabilities** are declared by the plugin, granted when Lokyr asks for them, stored in `permissions.toml`, and revocable ([PLUGIN-SYSTEM.md](PLUGIN-SYSTEM.md#capabilities)). So are the commands that a plugin runs, each of which needs the capabilities of its action, so that no command is a way around them; the environment's variables, the typing, the shell's history and the panes' processes have capabilities of their own.
- **Luau sandbox**: one VM per plugin, with only the libraries that compute, a memory limit and a deadline per call. A plugin that fails or misses its deadline is disabled.
- **Sources only**: packages carry Luau sources, never bytecode, and the host compiles every script itself.
- **Files that a plugin saves** go through the platform's save panel, of no capability: the place is chosen in the panel; the panel names the plugin and shows the whole name, which refuses characters that hide or move the text around them and marks of direction, and the host writes the bytes, of a temporary file of its own that no planted link redirects, marked as come from elsewhere, macOS's quarantine, so that Lokyr and Gatekeeper ask before a script or a program of a plugin's opens; a volume that keeps no such mark writes nothing. A folder that a plugin asks for goes through the platform's open panel alike, of no capability: the folder is chosen in the panel, which names the plugin, and the plugin learns its path alone · Since 1.9; a file that it asks for alike, of the path and nothing that the file holds · not released yet.
- **Audit log**: capability requests and grants are recorded and can be reviewed.
- **Networking**, after 1.0.0, in F6, refused until then: a plugin has none of its own; its requests go to the app, which checks their capability and their hosts, and logs them, then to a helper process, `sleip net-helper`, of the Sleip that the bundle holds, which enforces the allowed hosts too and parses the responses outside the app's process. Lokyr's own code has no HTTP client; Sparkle's updater is the app's one network client.
- **First-party plugins** are our own code, reviewed and limited to the SDK.

## Packages and the registry

- **Integrity**: Sleip verifies ed25519 signatures and SHA-256 checksums. The app re-checks the hash when it loads a plugin, but a dev entry's, which `sleip dev` writes in `plugins.lock` of a folder of the author's own, and which goes as `sleip dev` ends.
- **The registry's keys**: Sleip holds the public part of the registry's root key, offline, which signs the list of the index keys; it refuses an index file that a key of the list did not sign, or older than the one it holds, so that neither the index's host taken over nor an index key stolen makes it install what the registry did not publish.
- **Archives**: regular files only, no `..` or absolute paths, size limits and a compression-ratio limit.
- **Store and lockfile**: the store is content-addressed, and the lockfile is written atomically.
- **Names and versions**: `owner/name` namespaces with `lokyr/*` reserved, yanked versions, and security advisories (F7).
- **Provenance**: in v0 the registry packages plugins from their tagged sources, so every artifact traces back to a commit.

Details in [PACKAGE-MANAGER.md](PACKAGE-MANAGER.md).

## IPC

IPC is put off, of no phase yet ([ROADMAP](ROADMAP.md#put-off-ipc-mcp-and-the-agents-hooks)); its design stays here, as does the MCP server's below.

- **Socket location**: a Unix socket in a directory with 0700 permissions (`$XDG_RUNTIME_DIR/lokyr/` on Linux, `$TMPDIR/lokyr-<uid>/` on macOS).
- **Who can connect**: every connection is checked against the peer's credentials (`getpeereid`). Only the same account is accepted.
- **Sensitive commands**: reading the scrollback or sending text to a pane requires `ipc.allow-sensitive = true` or an explicit confirmation.
- **Child processes** receive `LOKYR_SOCKET`, so scripts can use the CLI, and `LOKYR_PANE_ID`, their pane's.

## MCP

The MCP server lets AI agents drive the terminal.

- **Transport**: `lokyr +mcp` speaks MCP over stdio. The agent starts it, and it reaches the app through the IPC socket, with the socket's checks. The app opens no port and speaks no HTTP.
- **An agent's scope**:
  - by default, its own pane, the one whose program it descends from, and the panes that it opened;
  - `lokyr +mcp` names its pane from `LOKYR_PANE_ID`, and the app checks it: the socket's peer process must descend from that pane's program;
  - reading or typing into another pane asks first, a pane at a time, with the agent's name, as MCP's `initialize` gives it, and the pane's.
- **The config**: the `[mcp]` section widens the scope, or turns the server off.
- **The agents' files**: the app writes none of them on its own. Lokyr › Install Claude Code Integration… adds Lokyr's hooks to the `settings.json` of each of Claude Code's configurations, asking of each first and keeping a copy of the file, of its permissions, as it was before; with F3b's IPC, `lokyr +agent-hooks <agent>` prints the lines that the other agents' configs take.

## Robustness

- **Panics**:
  - The release profile uses `panic = "unwind"`, with `catch_unwind` at the boundary of native plugins. A faulty plugin is disabled while the terminal keeps running.
  - A panic inside the core is still a bug to fix, not a handled case.
- **Crashes**:
  - A panic writes its backtrace to the app's log file, `~/Library/Logs/Lokyr/lokyr.log` on macOS, with the version, the time and the thread, before the process ends or its plugin is disabled; the app's standard error goes there too when no terminal reads it, as from the Finder. macOS's own crash reports keep the others, which `cargo xtask symbolicate` reads with the release's dSYM. Help › Report an Issue opens a new issue of the repository with the version and the system's.
  - An out-of-process crash handler (e.g. `crash-handler` + `minidumper`) writes a minidump, later.
  - dSYMs are archived for every release, for symbolication.
  - Nothing is uploaded automatically: whoever reports a problem decides whether to attach a minidump to the report.
- **Sessions**: windows, tabs, layouts and cwds are saved as Lokyr quits, in the state directory, so that they open again after an update or a restart of the Mac, as `[app] restore-windows` says; a crash or a force quit restores those of the quit before. A file of a newer format's version, or that does not read, is left aside with a notice. Each pane's scrollback is saved beside them, as `[app] restore-scrollback` says, off by default, within its `[scrollback] limit`: what the pane showed, which may hold a secret that a command printed, in a file of each pane, in a folder of the state's, `scrollback/`, both of their owner alone (`0700` and `0600`), each removed once its pane reads it, and all of them as the app saves anew or as the key is off; the input that a program hides, as a password, never reaches the grid, and is not saved · Since 1.5.
- **The commands' history**: while a plugin of `history-read` follows them, and never otherwise, the lines of the commands that the shells ran are kept in the state directory, `command-history.jsonl`, of its owner alone (`0600`), 10 000 of them and 8 MiB at most, each with its folder, its host, its status and its time. None typed after a space, of several lines, of a control character, or that the screen did not show as it was typed, as one that the shell hid. Those of the pane's own shell alone, which the integration's marks tell by the pane's token, and, over `ssh`, those that the marks tell while `ssh` is in the pane's foreground, kept as that host's and given back there alone, so that what a program prints puts no command in the history of this Mac. The shell's own file, whose place the integration notes with the token, is read, 4 MiB of it at most, and never written; none on a volume that may not answer. `history.clear` removes them once the question is answered, and `history.forget` a line, which leaves its SHA-256 digest for the shell's own file not to bring it back; a file that cannot be written is told in a notice · not released yet.
- **Config**: reloads are all-or-nothing. If the new config has errors, the previous one stays active and a notice shows the file, line and column.

## macOS environment

- **Locale**: when the app is launched from the Dock, `LANG` is not set. In that case we set a UTF-8 locale that matches the system preferences, of the first of the system's preferred languages that macOS has a UTF-8 locale of: the first of its regions in that list that macOS has, as `it_CH.UTF-8`; otherwise the language's own region, as `it_IT`, and `en_US` for English; otherwise its first region that macOS has, as `ja_JP` for Japanese in Switzerland. A later language comes only after: English in Switzerland, then Italian in Switzerland, gives `en_US.UTF-8`, and English in Switzerland, then in the United Kingdom, `en_GB.UTF-8`. Without any, `en_US.UTF-8`.
- **`PATH`**: the bundle's `Contents/MacOS`, the directory of the app's own executable, `lokyr`, and of Sleip's, `sleip`, at the end of the panes' `PATH`, unless it has it: the app's command line runs in a pane as `lokyr`, Sleip as `sleip`, and no command found earlier in the `PATH` is shadowed by them.
- **Login shell**: started the way Terminal.app does, through `login` (`/usr/bin/login -flp $USER /bin/bash --noprofile --norc -c "exec -l -a <name> <shell>"`).
- **TCC**:
  - Permissions requested by child processes (microphone, camera, Apple Events, protected folders, …) are attributed to the terminal.
  - The bundle therefore includes the required usage strings in `Info.plist`, worded like "A program started in the terminal wants to use…". Examples:
    - `NSMicrophoneUsageDescription`, `NSCameraUsageDescription`, `NSAppleEventsUsageDescription`;
    - `NSDesktopFolderUsageDescription`, `NSDocumentsFolderUsageDescription`, `NSDownloadsFolderUsageDescription`;
    - `NSRemovableVolumesUsageDescription`, `NSNetworkVolumesUsageDescription`.
- **Signing**:
  - Hardened Runtime and notarization.
  - The hardened runtime's entitlements of the resources that the child processes ask for, without which it refuses them with no prompt: `com.apple.security.automation.apple-events`, `com.apple.security.device.audio-input` and `com.apple.security.device.camera`, and `com.apple.security.personal-information.addressbook`, `.calendars`, `.location` and `.photos-library`. They let a program ask; macOS still asks for consent, with the usage strings above.
  - One hardened-runtime exception, `com.apple.security.cs.allow-jit`, for Luau's native code generator, which the bundle holds since the Luau host. Without it, plugins run in Luau's interpreter. Sleip's binary, `Contents/MacOS/sleip`, is signed on its own before the bundle, of the hardened runtime and that exception alone, as `sleip test` runs a plugin's Luau, and notarized with the app.
  - No App Sandbox, which is incompatible with a terminal.

## Supply chain of our own code

- `cargo-deny` checks advisories, allowed licenses, banned crates and allowed sources.
- The toolchain is pinned in `rust-toolchain.toml`, and `Cargo.lock` is committed.
- Release builds come from `just release`, on the maintainer's Mac, which holds the signing identities and the updates' key, from a commit that CI checked; each carries an SBOM of CycloneDX, of the crates of the app's and Sleip's binaries, Sparkle, Luau's type checker and the font of symbols, and the bundle the notices of their licenses, each crate's source linked.
- **Updates**: the feed, at `https://lokyr.dev/appcast.xml`, is signed with EdDSA, whose private key stays in the maintainer's keychain, with a copy offline; Sparkle checks that signature and Apple's of the new app before it replaces the old one, takes a disk image alone as an update, never an installer package, and reaches only the feed's and the releases' addresses. Each release's dSYMs are kept, to read its crashes.
