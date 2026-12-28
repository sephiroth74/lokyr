# The app's texts, in English, the source of the other languages.

# The titles of the app's commands, which its menus show.
command-window-new = New Window
command-window-close = Close Window
command-window-set-title = Set Title…
command-window-goto = Go to Window
command-window-next-agent = Go to Next Agent
command-window-next = Cycle Through Windows
command-window-previous = Cycle Back Through Windows
command-window-toggle-float-on-top = Float on Top
command-window-toggle-cursor-guide = Show Cursor Guide
command-window-toggle-opacity = Use Transparency
command-window-new-session = New Session
command-window-switch-to-last-session = Switch to Last Session
command-window-rename-session = Rename Session…
command-window-close-session = Close Session
command-window-switch-session = Switch to Session
command-window-save-layout = Save Session as Layout…
command-window-open-layout = Open Layout
command-window-broadcast-off = Stop Broadcasting Input
command-window-broadcast-to-tab = Broadcast Input to the Tab's Panes
command-window-broadcast-to-window = Broadcast Input to the Window's Panes
command-window-detach-tmux = Detach tmux
command-window-show-tmux-gateway = Show tmux Gateway
command-pane-leave-broadcast = Leave Broadcast
command-pane-join-broadcast = Join Broadcast
command-pane-toggle-read-only = Read-Only
command-pane-annotate = Annotate…
command-pane-edit-annotation = Edit Annotation…
command-pane-remove-annotation = Remove Annotation
command-history-forget = Forget Command
command-history-clear = Clear Command History…
command-pane-take-suggestion = Accept Suggestion
command-pane-take-suggestion-word = Accept Next Word of Suggestion
command-pane-hide-suggestion = Hide Suggestion
command-pane-new-floating = New Floating Pane
command-pane-toggle-floating = Show or Hide Floating Panes
command-pane-float = Float Pane
command-pane-move-into-splits = Move Pane into Splits
command-pane-popup = Open Popup
command-pane-install-host-integration = Install Lokyr Integration on Host…
command-pane-remove-host-integration = Remove Lokyr Integration from Host…
command-app-about = About Lokyr
command-app-quit = Quit Lokyr
command-app-check-for-updates = Check for Updates…
command-app-settings = Settings…
command-app-report-issue = Report an Issue…
command-app-secure-keyboard-entry = Secure Keyboard Entry
command-app-make-default-terminal = Make Lokyr the Default Terminal
command-app-install-command-line-tools = Install Command Line Tools…
command-app-install-claude-code-integration = Install Claude Code Integration…
command-app-performance = Show Performance
command-app-open-themes-folder = Open Themes Folder
command-app-new-theme = New Theme from Current…
command-app-import-themes = Import Themes…
command-app-settings-window = Open Settings Window
performance-measuring = Measuring…
performance-frames = { $rate } FPS
performance-cpu = CPU { $median } ms, at most { $longest }
performance-wait = Display wait { $median } ms, at most { $longest }
performance-gpu = GPU { $mean } ms, at most { $longest }
performance-wakeups = { $wakeups } wakeups/s, { $idle } from idle
performance-memory = Memory { $memory } MB
performance-output = Output { $output } MB/s
command-appearance-system = Automatic Appearance
command-appearance-light = Light Appearance
command-appearance-dark = Dark Appearance
command-pane-look-up = Look Up
command-pane-man-page = Open man Page
command-pane-man-search = Search man Page Index
command-pane-search-web = Search the Web

# The notice of a plugin that a fault stopped, by its name.
plugin-stopped = The plugin { $name } stopped, and its views show as they were, taking no clicks: { $fault }
plugin-capability-withheld = The plugin { $name } asks for { $capability }, which no plugin has yet: it runs without it.
plugin-capability-first-party = The plugin { $name } asks for { $capability }, which Lokyr's own plugins alone have: it runs without it.
plugin-not-loaded = The plugin { $name } does not load: { $why }
plugin-other-api = The plugin { $name } takes the plugin API { $api }, and this Lokyr has { $version }: it does not load until it or Lokyr is updated.
plugins-lock-unread = The installed plugins do not load, as plugins.lock does not read: { $error }

# The question of the capabilities of a plugin that activates, which the user
# allows or not: a line of each capability, what it allows and its risk.
consent-message = Allow { $name } to use these capabilities?
consent-detail = Lokyr asks once: the answer is kept in permissions.toml, beside the config file, where it can be changed.
consent-allow = Allow
consent-refuse = Don't Allow
consent-line = • { $what }: { $risk }
consent-risk-very-high = very high risk
consent-risk-high = high risk
consent-risk-medium = medium risk
consent-risk-low = low risk
consent-capability-terminal-read = read the text of the screen and of the scrollback, and the selection
consent-capability-pty-write = type into the panes' programs, as into the shell
consent-capability-clipboard-read = read the clipboard
consent-capability-clipboard-write = write to the clipboard
consent-capability-notifications = show notifications
consent-capability-open = open web pages and files with their apps
consent-capability-process-spawn = start programs
consent-capability-net = connect to { $parameter }
consent-capability-fs-read = read { $parameter } and what it holds
consent-capability-fs-write = write to { $parameter } and to what it holds
consent-capability-global-hotkey = take keys in every app, and slide quick windows over them
consent-capability-env-read = read the environment variable { $parameter }
consent-capability-env-read-any = read every environment variable
consent-capability-input-read = see the keys typed before the programs do
consent-capability-history-read = read the commands that the shell ran, now and before, and their output
consent-capability-process-read = see the panes' programs, their command lines and folders
consent-capability-user-commands = run any command as you would, typing into the shell among them
consent-capability-workspace-write = open, close and move windows, tabs and panes, and quit the app
consent-capability-pane-view = scroll and select in the panes, clear them, and change the tabs' titles and colors
consent-capability-decorate = draw over the panes' text
consent-capability-pointer-read = see where the pointer is over the panes
consent-capability-keep-awake = keep the Mac and its display awake, which keeps the screen from locking and uses the battery
consent-capability-tailnet-read = see the hosts of your Tailscale network, their names, addresses and systems, and which are online
consent-capability-appearance-write = preview themes and font families, and name the ones chosen in the config file
consent-capability-packages = install, update and remove plugins, which run code of their own
consent-capability-automation = answer the requests of scripts and shortcuts from other apps, which run commands and read the panes' text
consent-capability-replaces = turn off the plugin { $parameter } while it runs, as both show in the same place
permissions-unread = The decisions on the plugins' capabilities do not read, and none applies: { $error }

# The credits of the About panel, under the version and the copyright: the
# license, and the links to the source code and to the licenses' notices of
# the software that Lokyr includes.
about-site = lokyr.dev
about-license = Released under the MIT License.
about-repository = Source code on GitHub
about-licenses = Licenses of the included software

# The menus of the menu bar, and the system's own items in them.
menu-shell = Shell
menu-edit = Edit
menu-view = View
menu-window = Window
menu-help = Help
menu-hide = Hide Lokyr
menu-hide-others = Hide Others
menu-show-all = Show All
menu-minimize = Minimize
menu-zoom = Zoom
menu-bring-all-to-front = Bring All to Front
menu-emoji-symbols = Emoji & Symbols
menu-appearance = Appearance
menu-sessions = Sessions
# The Shell menu's submenu of where the typed input goes, and its items.
menu-broadcast = Broadcast Input
menu-broadcast-off = Off
menu-broadcast-tab = To the Tab's Panes
menu-broadcast-window = To the Window's Panes
# The Shell menu's submenu of a window of tmux's windows, and its items.
menu-tmux = tmux
menu-tmux-detach = Detach
menu-tmux-gateway = Show Gateway
menu-appearance-system = Automatic
menu-appearance-light = Light
menu-appearance-dark = Dark
# The titlebar button that lists, in a menu, the titlebar buttons that find no room.
title-buttons-more = More
# The message over the save panel that a plugin shows, which names the plugin that saves the file.
save-panel-message = { $name } saves this file.
# The message over the open panel of a folder that a plugin shows, which names the plugin that asks.
folder-panel-message = { $name } asks for a folder.
# The message over the open panel of a folder that the settings window shows.
folder-panel-message-settings = Choose a folder.
# The message over the open panel of a file that a plugin shows, which names the plugin that asks.
file-panel-message = { $name } asks for a file.
# The message over the open panel of a file that the settings window shows.
file-panel-message-settings = Choose a file.
# A notice: a file that a plugin saved could not be written where the user chose.
save-failed = { $path } could not be saved: { $error }
# The context menu's Look Up, which names the selection, shortened.
menu-look-up = Look Up “{ $word }”
# A text field's context menu.
field-menu-cut = Cut
field-menu-copy = Copy
field-menu-paste = Paste
field-menu-select-all = Select All
# The context menu's man page, which names the page.
menu-man-page = Open man Page for “{ $page }”
# The context menu's search of the man pages, which names the words.
menu-man-search = Search man Page Index for “{ $words }”
# The context menu's search of the web, which names the selection,
# shortened.
menu-search-web = Search the Web for “{ $text }”

# The alert of a program's read of the clipboard, and its buttons, the
# default one first.
clipboard-read-message = A program in this window wants to read the clipboard.
clipboard-read-detail = It would get the text that you copied last, which can hold a password. Allow it only if you trust the program, and the computer that it runs on.
clipboard-read-deny = Don't Allow
clipboard-read-allow = Allow

# The alert of a paste whose line breaks would reach a program as Return,
# with the text's first lines after the detail, and its buttons, the
# default one first.
paste-lines-message = { $lines ->
    [one] Paste a line with its line break?
   *[other] Paste { $lines } lines?
}
paste-lines-detail = The program in this window takes pasted text as typed: each line break reaches it as Return, which can run a command.
paste-lines-paste = Paste
paste-lines-one-line = Paste as One Line
paste-lines-cancel = Cancel
paste-lines-dont-ask = Don't ask again

# The questions before closing a window, or quitting, while a program other
# than a shell runs, which that ends, and their buttons, the default one
# first. A program whose name cannot be read is "a program".
close-running-message = Close this window?
close-running-detail = This window is running { $program }, and closing the window ends it.
close-running-close = Close
close-running-cancel = Cancel
close-tab-running-message = Close this tab?
close-tab-running-detail = This tab is running { $program }, and closing the tab ends it.
close-pane-running-message = Close this pane?
close-pane-running-detail = This pane is running { $program }, and closing the pane ends it.

# The question of a window's title, which a field holds, and its buttons,
# the default one first.
set-title-message = The window's title
set-title-detail = Leave it empty for the window's own: the program's title, or its folder, then the program that runs.
set-title-set = Set
set-title-cancel = Cancel

# The question of an annotation's note, which a field holds, and its
# buttons, the default one first: Annotate of a new one, Save of one that
# is there.
annotate-message = Annotate “{ $text }”
annotate-detail = The note shows when the pointer rests over the text. Leave it empty to remove the annotation.
annotate-add = Annotate
annotate-save = Save
annotate-cancel = Cancel
rename-session-message = The session's name
rename-session-detail = It shows in the titlebar of the session's windows, beside their numbers. Leave it empty for none.
rename-session-rename = Rename
rename-session-cancel = Cancel
close-session-message = Close this session?
close-session-detail = Its windows close, and { $program }, which runs in one of them, ends.
close-session-close = Close
close-session-cancel = Cancel
save-layout-message = Save the session as a layout
save-layout-detail = Its windows, tabs, splits and folders go to a file of this name in the layouts' folder, which the sessions' switcher lists.
save-layout-save = Save
save-layout-cancel = Cancel
replace-layout-message = Replace the layout “{ $name }”?
replace-layout-detail = A layout of this name exists already, and saving replaces it, the commands that you added to it too.
replace-layout-replace = Replace
replace-layout-cancel = Cancel
ask-text-ok = OK
ask-text-cancel = Cancel
ask-plugin = Asked by the plugin { $plugin }.

# The alert of Settings… that opens nothing: what went wrong, as the
# system tells it, under the message.
settings-failed-message = Lokyr cannot open its config file
settings-no-home = Without a home directory, there is no config file: the defaults apply.

# The alert of Open Themes Folder that opens nothing: what went wrong, as
# the system tells it, under the message.
themes-folder-failed-message = Lokyr cannot open its themes' folder

# The settings tab: its title, as its tab shows it, and the page that tells
# that no page is there yet.
settings-tab-title = Settings
settings-tab-empty = No page yet: Lokyr's plugins add theirs.

# The alert of a plugin that the plugin manager turns on or off, as the
# config cannot be written: what went wrong, under the message.
plugin-enabled-failed-message = Lokyr cannot turn the plugin on or off
setting-write-failed-message = Lokyr cannot write the setting into the config file
# The menu of the key shown after a suggested command line: forgets the
# command suggested, and turns the suggestions off.
suggestion-forget = Forget This Command
suggestion-turn-off = Turn Off Suggestions
clear-history-message = Clear the command history?
clear-history-detail = Lokyr forgets the commands that it kept to suggest them again, and they do not come back. The history that your shell keeps in a file of its own stays as it is, and Lokyr still reads it.
clear-history-clear = Clear
clear-history-cancel = Cancel
command-history-unwritten = The command history cannot be written: { $error }.
quit-running-message = Quit Lokyr?
quit-running-detail = { $windows ->
    [one] A window is running { $programs }, and quitting ends it.
   *[other] { $windows } windows are running programs: { $programs }. Quitting ends them.
}
quit-running-quit = Quit
quit-running-cancel = Cancel
program-unknown = a program

# The question before opening a link, a URL or a file, with the URL or the
# path in full under it, and its buttons, the default one first; a file can
# show in the Finder instead.
open-url-message = Open this link?
open-file-message = Open this file?
open-open = Open
open-reveal = Show in Finder
open-cancel = Cancel
open-url-dont-ask = Don't ask again for links
open-file-dont-ask = Don't ask again for files

# The notice's card at the panes' top right: its title, what it is about,
# above the error's own text, which the log has too; its buttons' tooltips.
notice-config = The config file does not apply
notice-font = A font is missing
notice-global-keys = A global key does not work
notice-double-taps = A double tap does not work
notice-term = The terminal type is unknown
notice-theme = A theme does not apply
notice-background-image = The background image does not show
notice-keys = Keys written twice
notice-triggers = A trigger is ignored
notice-plugin-config = A plugin's section of the config does not apply
notice-kept-windows = The windows of the last run do not open again
notice-permissions = The plugins' permissions do not read
notice-installed-plugins = The installed plugins do not load
notice-failed = A command failed
notice-fault = A plugin stopped
# The title of the notice of a plugin that does not load or runs without a
# capability: the plugin's name.
notice-plugin-failed = { $plugin }
notice-plugin-fault = { $plugin } stopped
# The title of a notice that came several times, of how many.
notice-repeated = { $title } · { $times } times
notice-copy = Copy the details
# A plugin's notice of a title of its own, in a line, as its copy and a
# screen reader tell it: the plugin's name, then the title.
notice-plugin-titled = { $plugin } — { $title }
notice-close = Close
# The link after a notice's text cut short, which shows it whole.
notice-more = Show More

# What an accessibility client, as VoiceOver, calls a pane, and one that
# takes its window's broadcast of the typed input.
access-pane = Terminal
access-pane-broadcast = Terminal, Broadcasting Input
access-pane-read-only = Terminal, Read-Only
access-pane-tmux = Terminal, { $title }
# The command line suggested at the prompt, as VoiceOver reads it, and the
# key that accepts it, as → or "Right Arrow".
access-suggestion = Suggestion: { $line }
access-suggestion-keys = Suggestion: { $line }. Press { $keys } to accept it.

# The band across a pane whose program runs tmux's control mode: its title
# as tmux's session attaches, once it is attached, and as it detaches; and
# its keys' actions, Escape's and X's.
tmux-attaching = tmux: attaching…
tmux-attached = tmux: { $session } attached
tmux-detaching = tmux: detaching…
tmux-detach = Detach
tmux-end = End Control Mode

# The line in a pane whose tmux control mode ended, after tmux's last
# line: Lokyr detached it, as tmux's version is too old, as Escape was
# pressed or tmux's window closed; Lokyr ended it of its own side, as X
# was pressed; or tmux ended it, of no reason that it tells apart.
tmux-line-refused = tmux { $version } is older than 3.2, which Lokyr needs; its session runs on in tmux
tmux-line-refused-unknown = this tmux is older than 3.2, which Lokyr needs; its session runs on in tmux
tmux-line-detached = tmux: { $session } detached; its programs run on in tmux
tmux-line-detached-none = tmux: detached; its programs run on in tmux
tmux-line-ended-here = tmux: control mode ended by Lokyr; tmux's client still runs
tmux-line-ended = tmux: { $session } detached or ended
tmux-line-ended-none = tmux: control mode ended
tmux-line-off = tmux: integration off, so its session runs on in tmux; set [terminal] tmux-integration = true to turn it on

# The notice of a floating pane or a popup asked for over a tab of tmux's
# windows, and of Float Pane asked for one of tmux's panes: tmux has no
# floating panes.
tmux-floats-not = A tab of tmux's windows shows tmux's panes alone, so it takes no floating panes or popups.
tmux-floats-not-split = tmux's panes stay splits, as tmux has no floating panes.

# The notice of a tab or a pane of tmux's moved out of tmux's window, or
# of another moved into it: tmux knows only its own.
tmux-keeps = tmux's tabs and panes move only within tmux's window, and other tabs and panes can't move into it.

# The question of a theme's file that the Finder opens with Lokyr, or that
# is dropped on its icon, and its buttons, the default one first; and the
# alert of a file that cannot be installed.
theme-install-message = Install the theme “{ $name }”?
theme-install-detail = Lokyr copies it into its themes' folder, { $folder }, where the config's [theme] can name it.
theme-install-replace = A theme of its name is there already, which this one replaces.
theme-install-use = Install and Use
theme-install-only = Install
theme-install-cancel = Cancel
theme-install-variant = { $variant ->
    [light] It is a light theme, which Lokyr uses in the light appearance, not the one in force now.
   *[dark] It is a dark theme, which Lokyr uses in the dark appearance, not the one in force now.
}
theme-install-switch = { $variant ->
    [light] Switch Lokyr to the light appearance
   *[dark] Switch Lokyr to the dark appearance
}
theme-install-failed = The theme cannot be installed.
theme-install-no-folder = Lokyr has no config folder to hold its themes.
theme-install-not-copied = It cannot be copied into { $folder }: { $error }

# A theme's file imported, or about to be, that cannot be used yet: the theme
# { $name } extends { $base }, which is not there; or the error of its file.
theme-lacks = “{ $name }” extends the theme “{ $base }”, which Lokyr doesn't have: import that theme's file too, as “{ $name }” can't be used without it.
theme-unusable = “{ $name }” can't be used: { $error }

# The question of a new theme's name, made of the theme { $name }: the
# field's first name, the buttons, and why a name given cannot be one.
new-theme-message = New theme of “{ $name }”
new-theme-detail = Its name, which the config's [theme] names it by. Lokyr writes every color of the theme into { $folder }, uses it and opens it in your editor.
new-theme-detail-used = Its name, which the config's [theme] names it by. Lokyr writes every color of the theme into { $folder } and uses it.
new-theme-name = { $name } Copy
# A new theme of Lokyr's own values of an appearance, light or dark: the
# question's title and the field's first name.
new-theme-fresh-message = { $variant ->
    [light] New light theme
   *[dark] New dark theme
}
new-theme-fresh-name = { $variant ->
    [light] New Light Theme
   *[dark] New Dark Theme
}
new-theme-create = Create
new-theme-cancel = Cancel
new-theme-not-a-name = “{ $name }” cannot name a theme: a name is not empty, holds no / nor \, and does not start with a dot.
new-theme-taken = A theme named “{ $name }” is there already: choose another name.
new-theme-failed = The new theme cannot be made.
convert-theme-message = Convert “{ $name }” to Lokyr's format?
convert-theme-detail = To edit it, Lokyr writes its colors as a theme of its own format, of the same name, into { $folder }, and moves its .itermcolors file to the Trash, from which you can put it back.
convert-theme-detail-both = Its file holds “{ $other }” too, of the other appearance: to edit them, Lokyr writes each as a theme of its own format, of the same names, into { $folder }, and moves the .itermcolors file to the Trash, from which you can put it back.
convert-theme-no-file = No .itermcolors file of { $folder } holds “{ $name }”.
convert-theme-convert = Convert
convert-theme-cancel = Cancel
convert-theme-failed = The theme cannot be converted.
# The question of the new name of a theme of the themes' folder { $folder },
# of the other theme of its file, { $other }, where the file holds two; and
# why it cannot be renamed.
rename-theme-message = Rename “{ $name }”
rename-theme-detail = Its file in { $folder } takes the new name, and so does what names the theme: your config, and your themes that extend it.
rename-theme-detail-both = Its file in { $folder } holds “{ $other }” too: type the name without (Light) or (Dark), which Lokyr adds to each. What names the two takes the new names: your config, and your themes that extend them.
rename-theme-rename = Rename
rename-theme-cancel = Cancel
rename-theme-no-file = No file of { $folder } holds “{ $name }”.
rename-theme-failed = The theme cannot be renamed.
theme-value-failed = The theme's color cannot be written.

# Themes imported: the open panel's message, the question of the files of a
# name in the themes' folder already, its buttons, and the files that are
# not imported, each of why.
import-themes-panel = Choose the themes to import, .itermcolors or .toml: Lokyr copies them into its themes' folder as they are.
import-themes-taken-message = { $count ->
    [one] Replace the theme that is there already?
   *[other] Replace the { $count } themes that are there already?
}
import-themes-taken-detail = The themes' folder, { $folder }, holds files of these names: { $names }.
import-themes-replace = Replace
import-themes-skip = Skip
import-themes-failed = { $count ->
    [one] A file is not imported.
   *[other] { $count } files are not imported.
}
import-themes-done = { $count ->
    [one] One theme imported
   *[other] { $count } themes imported
}
import-themes-done-detail = { $names }: in the themes' folder, { $folder }, and on the Themes page.
import-themes-not-imported = Not imported:

# The notification of a long command's end, under the command as its title:
# whether it succeeded, or its exit status, or neither as the shell told
# none; and how long it ran, of seconds, of minutes and seconds, or of hours
# and minutes.
command-succeeded = Succeeded after { $took }
command-failed = Failed with status { $status } after { $took }
command-ended = Ended after { $took }
command-took-seconds = { $seconds } s
command-took-minutes = { $minutes } min { $seconds } s
command-took-hours = { $hours } h { $minutes } min

# The notification of an AI agent, under its tab's title: its program's
# name, as `claude`, waits for the user, or is done with what it was asked;
# of the message that it told, as "Allow Bash: npm test?"; or of what it
# asks for, a permission, an answer or a login.
agent-waiting = { $agent } is waiting for you
agent-done = { $agent } is done
agent-failed = { $agent } stopped on an error
agent-told = { $agent }: { $message }
agent-failed-told = { $agent } stopped on an error: { $message }
agent-permission = { $agent } asks for your permission
agent-question = { $agent } has a question for you
agent-auth = { $agent } asks you to log in

# Claude Code's integration: the question of each of its configurations,
# the file that does not read or write, and what was done.
claude-code-ask = Add Lokyr's hooks to { $path }?
claude-code-ask-detail = Claude Code then tells Lokyr exactly when it works, waits for you, is done or stops on an error, while it runs in Lokyr; in another terminal they do nothing. The rest of the file stays as it is, and a copy of it is kept beside it, as settings.json.lokyr-backup.
claude-code-add = Add Hooks
claude-code-skip = Skip
claude-code-unreadable = { $path } is not Claude Code's settings as Lokyr reads them
claude-code-failed = Lokyr could not write { $path }
claude-code-added-message = Claude Code's integration is installed
claude-code-added-detail = The Claude Code sessions that start from now on tell Lokyr their state, of the hooks in:
    { $places }
claude-code-none-message = No settings changed
claude-code-none-detail = Claude Code's settings have Lokyr's hooks already, or you skipped them.

script-downloaded-message = “{ $name }” was downloaded from the internet.
script-downloaded-detail = Running a script from the internet can harm your Mac. Run it only if you trust where it came from.
script-downloaded-run = Run
script-downloaded-cancel = Cancel

# The command line tools, `lokyr` and `sleip`, linked into a folder of the
# shells' PATH: $value is a folder, a path or why it failed, $folder the
# folder, $path a link's path, $target the file that a link points to. The
# reason shows in the system's question of an administrator's password.
tools-reason = Lokyr wants to link lokyr and sleip into { $folder }.
tools-linked-message = The command line tools are installed
tools-linked-detail = Other terminals and scripts now run lokyr and sleip, linked in { $value }.
tools-there-message = The command line tools are installed already
tools-there-detail = lokyr and sleip in { $value } are this Lokyr's.
tools-replace-message = Replace what is in { $folder }?
tools-replace-link = { $path } is a link to { $target }.
tools-replace-file = { $path } is a file of another program.
tools-replace-replace = Replace
tools-replace-cancel = Cancel
tools-folder-message = { $value } is a folder
tools-folder-detail = Lokyr leaves it as it is: move it away, then install the command line tools again.
tools-missing-message = The command line tools are not beside Lokyr
tools-missing-detail = { $value } is not there, as when Lokyr runs outside its bundle.
tools-temporary-message = Move Lokyr to the Applications folder first
tools-temporary-detail = Lokyr runs from its disk image, or from a copy that macOS keeps aside until it is moved: the links would lead nowhere once it goes. Move Lokyr to the Applications folder, open it from there, then install the command line tools.
tools-failed-message = The command line tools could not be installed
tools-failed-detail = { $value }

# The lines of the install of Lokyr's integration on the host of an ssh
# session, `lokyr +ssh-install`, which the menus' item runs in a floating
# pane: what it asks before anything runs, over the command and its
# folder; the host that it found; how the install ended, of the terminfo
# entry, of the shell integration's files and of each shell's startup
# files; what comes next; and why it runs nothing.
ssh-install-ask = Install Lokyr's integration on the host of this ssh session?
ssh-install-ask-detail = It puts Lokyr's terminfo entry there, so that the programs on the host know what the terminal does, and the shell integration of zsh, bash and fish, so that your commands there get their marks: a line in the startup files of zsh and bash loads it, and fish reads a file of its own. Lokyr runs this command: once for the host's name, then to connect and install, with no terminal and nothing forwarded. ssh may ask what it asks at a login.
ssh-install-ask-folder = in { $folder }
ssh-install-ask-keys = Nothing runs until you press Return. Esc cancels.
ssh-install-too-long = The command is { $length } characters long, too long to show whole here: nothing ran. From a shell, lokyr +ssh-install -- with the arguments that you give ssh installs the integration.
ssh-install-no-room = The command does not fit in a window of { $columns } columns and { $rows } rows, so it cannot show whole: nothing ran. Try a larger window. Or, from a shell, lokyr +ssh-install -- with the arguments that you give ssh installs the integration.
ssh-install-no-terminal = lokyr: +ssh-install --ask asks in a terminal, and its output is none, or one that tells no size: nothing ran
ssh-install-title = Install Lokyr Integration on Host
ssh-install-no-program = lokyr: { $program } is not a program's file
ssh-install-no-session = lokyr: these are not the arguments of an ssh session to a host
ssh-install-installing = Installing Lokyr's integration on { $host }
ssh-install-up-to-date = Nothing to do: Lokyr remembers that { $host } holds its integration.
ssh-install-again = To install it again, remove the host's line from { $path }
ssh-install-installed = Installed: { $host } holds the entry of xterm-lokyr.
ssh-install-there-already = { $host } cannot compile the entry and holds one already, kept as it is.
ssh-install-failed = The terminfo entry is not installed: { $host } cannot take it, as it has no tic or no folder of yours to write it in.
ssh-install-not-run = Not installed: the install did not run to its end on { $host }.
ssh-install-no-connection = Not installed: ssh did not connect to { $host }.
ssh-install-from-shell = If this session's ssh connects from its own shell, run lokyr +ssh-install -- there, with the arguments that you give ssh: it connects with that shell's environment, such as an agent that the shell's startup files set.
ssh-install-files-failed = Lokyr's shell integration of zsh and bash is not installed: { $folder } can't be written on the host.
ssh-install-files-unnamed = Lokyr's shell integration of zsh and bash is not installed: the name of its folder on the host has a line break.
ssh-install-shell-added = { $shell } loads Lokyr's shell integration: a line that loads it was added to { $file }.
ssh-install-shell-already = { $shell } loads Lokyr's shell integration: { $file } has its line already.
ssh-install-shell-updated = { $shell } loads Lokyr's shell integration: the line that loads it in { $file } was updated.
ssh-install-fish-added = fish loads Lokyr's shell integration from its own file, { $file }.
ssh-install-fish-theirs = { $file } isn't Lokyr's, so the install leaves it as it is, and fish doesn't load Lokyr's shell integration. Rename it, then install again.
ssh-install-shell-unwritable = { $file } can't be written, so { $shell } doesn't load Lokyr's shell integration from it. Make it writable, then install again.
ssh-install-shell-unnamed = A startup file of { $shell } has a line break in its name, so { $shell } doesn't load Lokyr's shell integration from it.
ssh-install-no-shell = None of zsh, bash and fish is on the host, so no shell there loads Lokyr's shell integration.
ssh-install-next = The next sessions to this host get TERM={ $term }. In a session that is open, run:
ssh-install-next-ignored = ssh-hosts-ignored names this host, so its next sessions keep TERM={ $term }. To use the entry in a session, run there:
ssh-install-next-term = The next sessions to this host keep TERM={ $term }, as term under [terminal] is not "xterm-lokyr". To use the entry in a session, run there:
ssh-install-shells-open = Commands in the next sessions to this host get their marks. In a session that is open, start its shell again:
ssh-install-close = Press a key to close.
# The lines of the removal of Lokyr's integration from the host of an ssh
# session, `lokyr +ssh-install --remove`, which the menus' item runs in a
# floating pane, as the install's: what it asks, how the removal ended, of
# the terminfo entry, of the shell integration's files and of each shell's
# startup files, and what a session that is open does.
ssh-remove-ask = Remove Lokyr's integration from the host of this ssh session?
ssh-remove-ask-detail = It takes away what an install put there: Lokyr's terminfo entry in your folders, the files of the shell integration, fish's file, and the lines that load it from the startup files of zsh and bash, your own lines as they were. Lokyr runs this command: once for the host's name, then to connect and remove, with no terminal and nothing forwarded. ssh may ask what it asks at a login.
ssh-remove-too-long = The command is { $length } characters long, too long to show whole here: nothing ran. From a shell, lokyr +ssh-install --remove -- with the arguments that you give ssh removes the integration.
ssh-remove-no-room = The command does not fit in a window of { $columns } columns and { $rows } rows, so it cannot show whole: nothing ran. Try a larger window. Or, from a shell, lokyr +ssh-install --remove -- with the arguments that you give ssh removes the integration.
ssh-remove-title = Remove Lokyr Integration from Host
ssh-remove-removing = Removing Lokyr's integration from { $host }
ssh-remove-removed = Removed: nothing of Lokyr's integration is left on { $host }.
ssh-remove-nothing = Nothing to remove: { $host } holds nothing of Lokyr's integration.
ssh-remove-part = Part of Lokyr's integration stays on { $host }:
ssh-remove-not-run = Not removed: the removal did not run to its end on { $host }, or found no home there. Its next sessions get TERM=xterm-256color.
ssh-remove-no-connection = Not removed: ssh did not connect to { $host }.
ssh-remove-from-shell = If this session's ssh connects from its own shell, run lokyr +ssh-install --remove -- there, with the arguments that you give ssh: it connects with that shell's environment, such as an agent that the shell's startup files set.
ssh-remove-entry-removed = The terminfo entry of xterm-lokyr is gone from your folders on the host.
ssh-remove-entry-kept = The host still holds an entry of xterm-lokyr, in a folder that the removal can't change or doesn't touch, such as the system's.
ssh-remove-files-removed = The files of Lokyr's shell integration are gone from { $folder }.
ssh-remove-files-failed = { $folder } still holds files of Lokyr's shell integration that can't be removed.
ssh-remove-files-unnamed = The files of Lokyr's shell integration stay: the name of their folder on the host has a line break.
ssh-remove-shell-removed = { $file } no longer loads Lokyr's shell integration for { $shell }: its line is gone.
ssh-remove-shell-unwritable = { $file } can't be written, so its line that loads Lokyr's shell integration for { $shell } stays. Make it writable, then remove again.
ssh-remove-shell-cut = A write of a startup file of { $shell } failed and may have cut it. Its lines, without the one that loads Lokyr's shell integration, are whole in { $file }: give that file back the name before its number.
ssh-remove-shell-unnamed = A startup file of { $shell } has a line break in its name, so its line stays.
ssh-remove-fish-removed = fish no longer loads Lokyr's shell integration: { $file } is gone.
ssh-remove-fish-failed = { $file } can't be removed, so fish still loads Lokyr's shell integration.
ssh-remove-fish-unnamed = fish's config folder on the host has a line break in its name, so its file of Lokyr's shell integration stays.
ssh-remove-next = The next sessions to this host get TERM=xterm-256color. In a session that is open, run:
ssh-remove-shells-open = A session that is open keeps the shell integration until its shell starts again:
# The notice of a host that lacks the entry, as its first session starts,
# headed by the host, and its buttons.
ssh-lacking = This host lacks Lokyr's terminfo entry, so this session's TERM is xterm-256color.
ssh-lacking-install = Install on Host
ssh-lacking-ignore = Ignore This Host
# The notice of Install on Host once the session has ended.
ssh-lacking-gone = The session to { $host } has ended. To install Lokyr's integration there, choose { menu-shell } › { command-pane-install-host-integration } in a session to it.
# The notice of Ignore This Host, once the config names the host.
ssh-lacking-ignored = Sessions to { $host } keep TERM=xterm-256color, and no notice tells about it again. The ssh-hosts-ignored setting names it.

# The menu of files dropped on a pane whose shell runs on a tailnet host.
drop-paste-paths = Paste Paths
drop-taildrop = Send with Taildrop to { $host }
# The notices of a Taildrop send: its files, as the others name them.
taildrop-files = { $count ->
    [one] { $name }
   *[other] { $count } files
}
taildrop-sending = Sending { $files } to { $host }… { $percent } %
taildrop-stop = Stop
taildrop-sent = Sent { $files } to { $host }.
taildrop-sent-inbox = Sent { $files } to { $host }. Receive Here moves what waits in its Taildrop inbox into the pane's folder.
taildrop-receive = Receive Here
taildrop-stopped = Stopped sending { $files } to { $host }.
taildrop-failed = Couldn't send { $files } to { $host }: { $reason }
taildrop-no-cli = Tailscale's command line isn't installed
taildrop-pane-gone = The pane is closed. To receive the files, run `{ $line }` on the host.
taildrop-receive-refused = Receive Here types `{ $line }` at the pane's prompt while it's empty, the pane isn't read-only, and the host's shell has Lokyr's integration. Run it there yourself.
