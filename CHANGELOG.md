# Changelog

All notable changes to Lokyr are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html)
from 1.0.0; before it, a minor version may change what a previous one did.

## [Unreleased]

## [1.10.1] - 2027-01-01

### Added

- Five icons in clay for the Dock: Lokyr's serpent, `jormungandr-clay`, `jormungandr-clay-blue` and `jormungandr-clay-dark`, and the crab of Rust, `crab` and `crab-dark`.

### Fixed

- A tab that runs a shell script, such as `./build.sh`, shows that it runs, as with any other program: before, it looked idle, so that the `awake` plugin, in Sleep After Jobs, let the Mac sleep through a long build. The progress and the title that a script sets go with it as it ends, and an AI agent that a script starts gets its marks on the tab.
- So does a tab whose command is a pipeline into a shell, such as `curl … | sh`, or a shell that reads its commands from a file: before, it looked idle once the first program of the pipeline had ended. A shell that you start with `-s`, and that waits for what you type, no longer looks at work.
- Closing a tab or a window, or quitting, asks first while a shell script runs there, as it does for any other program, also when the script waits for an answer or is between two of its programs.
- Images that cover more than about one and a half 6K displays together, across all your windows, all show: before, one of them stayed blank, another at each frame, and Lokyr kept a processor core busy as long as they showed.
- In the tabs of `tmux -CC`, a large paste or drop in one pane no longer holds up what you type in another: a key goes after a few hundred of the paste's commands at most, where it waited for all of them, seconds for some megabytes.
- The settings window shows what each key does without Markdown's marks, such as the backquotes around a name or a link's address.
- A trigger's highlights and marks on lines printed right before a full-screen program started, as in `make; less build.log`, now show once that program quits, where they were lost.
- VoiceOver finds the words that start at the beginning of a wrapped row, as a long command or a paragraph has them, when you move word by word; and it no longer takes a cursor that a full-screen program hides for the place where you are.
- In the Settings window, Lokyr's icon and its language are chosen from a menu of the ones it has, in place of a field where you had to know their names; the guide to the config names every icon too.
- When you change the language, the tooltips of the tab bar's buttons, and what VoiceOver reads on them, change at once, as the menus do: before, they stayed in the old language until the bar changed.
- Deleting the first word of a command at the prompt, as with ⌥D at the line's start, no longer loses the suggestions, the names of the completions popup and the clicks that move the cursor until the next prompt.
- → accepts a suggestion, and the completions popup inserts the name that you choose, after a key that sends the shell a text of yours and shows nothing, such as a ⌘→ bound to go to the line's end, or a Tab that completes nothing.
- The icons that you choose with `[app] icon`, such as `laguz`, have in the Dock the size, the corners and the edge that macOS gives the icons of the other apps.

### Security

- Lokyr now tells where the name of an image's file comes from as the name arrives, rather than as it draws the image. A program on a server, in a container or in another terminal, which Lokyr doesn't let read an image of your Mac by its path, could have one read by ending right after it named it, while Lokyr was still behind on its output.
- What a plugin asks of Lokyr in one call holds 64 MiB at most, and the texts of what it declares, such as its commands and its keys, 1 MiB: past them, Lokyr refuses the rest, so that a plugin can't make it take gigabytes of memory.
- The windows of the man pages and the floating panes that a plugin opens through the app's commands count among the panes that a plugin may open, 16 in a call and 64 in a second, as the others do.

## [1.10.0] - 2026-12-29

### Added

- As you type at the prompt in zsh or bash, Lokyr suggests the rest of a command that you ran before, in faint text after the cursor: the last one that you ran in this folder first, then the last one anywhere, then your shell's own history, and never one that failed. Press → to accept it, or ⌥→ for its next word; click the key at its end to forget that command, clear the command history or turn the suggestions off. If you use zsh-autosuggestions, its own suggestion shows as before: set `replace-zsh-autosuggestions = true` to have Lokyr's in its place, with no change to your `~/.zshrc`. Over ssh to a host with Lokyr's integration, the commands are those that you ran there. To turn it off in your config, set `enabled = false` under `[plugins.suggestions]`.
- Press ⌥Escape or ⌃Space at the prompt in zsh or bash, and a popup shows what completes the word: the files and folders of the path, the commands of your `PATH`, then the commands that you ran before. In zsh, the popup also lists what each command takes, such as git's subcommands and branches or the options of `ls`, with what they do, from your own zsh's completions. ↑ and ↓ move, Return inserts, Tab inserts and goes on into a folder, and typing narrows it down. Set `[plugins.completions] as-you-type` to `"parameters"` or `"always"` to have it open by itself. macOS keeps ⌃Space for itself when you have several keyboard layouts. In programs and in fish the two keys work as before; to give ⌃Space back to the shell, set `"ctrl+space" = false` under `[keys]`.
- Set `[plugins.completions] replace-zsh-tab = true` to have Tab at zsh's prompt open Lokyr's popup, in place of zsh's own list or of a plugin's menu, such as fzf-tab's: it inserts the only completion at once, and goes to zsh where nothing completes the word. In bash, in fish, over `ssh` and in programs, Tab stays as it is.
- Sixel images show in the pane, as `img2sixel`, `chafa -f sixel` and `lsix` print them, and through tmux too: each at the cursor, under the text, over the cells that its pixels cover. Text and erases written over one, as a program that clears its preview of spaces writes them, take those cells out of it, and a new image over an older one takes its place, so that an animation's frames don't pile up. Programs that ask whether the terminal shows sixel, through its primary attributes, are told that it does while `[terminal] image-memory` is above 0.
- Programs on this Mac can send an image through the graphics protocol by the path of a PNG file, by a temporary file, which Lokyr removes once read, or by shared memory, rather than in the output, as `kitten icat` does by itself. Lokyr refuses them while a program of the pane, such as `ssh`, `docker` or `tmux`, may show what another machine, a container or another terminal prints, and `kitten icat` sends the image in the output there.
- Programs can place an image some cells from another through the graphics protocol: it moves with the other as the text scrolls or the pane changes size, and goes when the other is deleted.
- Images show inside tmux, in plain `tmux` and in the tabs of `tmux -CC`, as `kitten icat`, `timg -pk` and `chafa -f kitty --passthrough tmux` place them there: the program writes placeholder characters, which Lokyr draws as the image's cells, so that the image scrolls, moves and is cut with tmux's text. Some need a line in `~/.tmux.conf`, which the tmux page tells. Copied text and VoiceOver have a space for each of these cells.
- Animated images play in the pane, as `kitten icat` shows a GIF, inside tmux too: each frame for its own time, as many loops as the program asks. One that has ended, is scrolled out of view or is in a tab that doesn't show takes no processor time. An animation counts within `[terminal] image-memory`, and one that doesn't fit whole plays the frames that do.
- `[cursor] trail`: set it to `true` and the cursor leaves a trail, which fades in a quarter of a second, as it jumps, such as with `}` in vim or ⌃A in a long command line. A step to the next cell, as when you type, leaves none; nor does a program that prints by itself.
- A program can take the files, the text or the images that you drop on it, as `yazi` and `kitten dnd` ask: it gets the files rather than their paths typed, the pointer shows whether it takes them, and the drop goes to the pane under the pointer. Over ssh, `kitten dnd` receives the files' contents through the terminal, and never learns where they are on your Mac. Hold ⇧ to paste the paths, as before.
- Drag what a program shows out of its pane, where the program offers it, as `yazi` offers its files: press on it and move, and drop it in the Finder, in another app or on another pane. Hold ⇧ to select text instead. A drag starts only as you press and move, never by a program itself, and a program that runs on another machine, such as over ssh, can drag text and links, but no files.
- `[window] background-image` shows an image of yours behind the text, across the whole window: `background-image-fit` covers the window with it, shows it whole, repeats it as a pattern or shows it once in the middle, and `background-image-opacity` says how much of it shows over the theme's background, 30 % by default. It takes any image that macOS opens, and shows the file anew as you save it. On the settings window's Settings page, a button beside the field chooses the image in the open panel.
- `lokyr +list-fonts` draws a line of text in each font under its name, and one in each style with `--styles` or `--family`, in Lokyr and in any terminal that shows images. A list longer than the window stops at each screen: Space shows the next, Return one font more, `a` all the rest, and `q` stops. In a pipe, or with `--text`, it lists the names alone, as before.
- Click four times in a row to select the whole thing under the pointer, such as a URL, a path with its line, a mail or an IP address, a hash or quoted text, ready to copy; Make Smart Selection in the context menu selects it too. Add patterns of your own under `[plugins.links.smart-selection]`, and change or turn off the gesture by its binding, `quadruple-click`.
- ⌘-click opens a match of your own patterns that have a `url`, such as `PROJ-42` in the page of its ticket: those of `[plugins.links.hints]`, which until now opened from the hints alone, and those of `[plugins.links.smart-selection]`, which take a `url` too. Holding ⌘ underlines it, and Open Link and Copy Link Address in the context menu work on it.
- Quick Look shows the file, the folder or the web page under the pointer over the window, without opening it: force click a path or a link, press ⌘Y over it, or choose Quick Look in the context menu. A text file shows its text whatever its name, such as `main.rs`, `index.ts` or `Dockerfile`, which the Finder shows as an icon. Change or turn off the gesture by its binding, `force-click`.
- A key bound to a command that acts on a link, such as `"ctrl+o" = "links.open"`, acts on the one under the pointer.
- Show in Finder, in the context menu of a path, shows the file or the folder in the Finder, selected.
- Make a theme in your browser, on [lokyr.dev/theme-editor](https://lokyr.dev/theme-editor/): start from any of Lokyr's themes, or from a `.toml` or `.itermcolors` file of yours, change its colors and see the terminal and the whole interface as Lokyr draws them, then download the theme's file or copy a link that holds it. The page sends your theme nowhere.
- Rename a theme of yours from the Themes page: Rename… in the context menu of its card asks for the new name, renames the theme's file, and writes the new name in your config and in your themes that extend it, so a theme in use stays in use.
- On the settings window's Settings page, a slider sets the values that go up to 1, such as the window's opacity and the background image's, faint text's or the cursor's length, beside the field that takes the number.
- Programs can ask which parts of the graphics protocol Lokyr takes, by its query of an action's keys, and delete the images of a range of ids, or those over a cell at one z.
- The plugin API is 0.1.12, of what the next lines tell. A plugin that needs it asks for `api = "^0.1.12"`.
- The plugin API draws a slider, the node `slider`, whose `slide` event tells each value as its knob moves, and asks for a file that you choose in the open panel, `cx.choose_file`, which needs no permission as you choose the file, and its event `file-chosen`.
- The plugin API shows a file or a folder in the Finder, `cx.reveal_file`, of `open`.
- The plugin API tells the line that you type at the prompt, around the cursor, `cx.typed_line`, and its changes, the event `line-changed`, of `terminal-read`; and the test host types one, `set_typed_line`.
- The plugin API finds the commands run before that go on after what you type, `cx.past_commands`, of `history-read`, with its answer, the event `past-commands`: those of the same folder first, then the others, then those of zsh's or bash's own history file, and on a host over ssh that host's alone. While a plugin that follows them is on, Lokyr keeps the commands that you run, never one that starts with a space, in a file that only your account reads; Clear Command History… in the command palette empties it. The test host gives them, `set_past_commands`.
- The plugin API finds what completes the word at the prompt's cursor, `cx.completions`, of `terminal-read` and `process-read`, with its answer, the event `completions`: the files and folders of the path being typed, folders alone after `cd`, or the commands of a name, each with the text to type, quoted for zsh and bash, and the cell where the name starts; with `shell`, which takes `pty-write` too, what the pane's own zsh completes the word with, options and arguments with their descriptions; `cx.complete_line`, of `pty-write`, types one, and nothing on a line that changed meanwhile. `cx.unbind` takes away a plugin's own bindings of a key. The test host gives them, `set_completions` and `set_shell_completions`. For a popup of them, a binding's `when` takes `pane.prompt`, `pane.fish`, `pane.zsh` and `<plugin>.<panel>.selected`, a list can start with no item selected, `unselected`, and there are the icons `file` and `symbol-constant`.
- The plugin API suggests a line at the prompt, `cx.suggest_line`, of `decorate`, which Lokyr draws after the cursor and → accepts; `cx.replace_shell_suggestions` rests zsh-autosuggestions meanwhile; a binding's `when` takes `suggestion` while one shows; and the test host tells it, `suggestion`.

### Changed

- Files and text that you drop on a pane go to the pane under the pointer, which takes the keyboard, rather than to the pane that has it.
- Importing a theme that extends one that Lokyr doesn't have says which file to import too, as does the question of a theme that you open with a double click; until then the theme's card on the Themes page shows what it lacks, rather than an empty preview.
- The settings window's Themes page opens with the theme in use as its first card, so you find it at once among all the others. The cards stay where they are as you choose another.
- With `[clipboard] copy-on-select`, what an item of the context menu selects is copied too, as with Select Command Output, Select Block and Select All.

### Fixed

- The prompt no longer flickers while you resize the window when it takes the shell long to draw it, as one that shows the state of a large git repository does: the prompt as it was stays until the new one comes.
- In bash, a prompt of several lines keeps its first lines when you resize the window, rather than its last line alone, and a command of several lines stays whole. For the shells on a host, install Lokyr's integration there again.
- bash reads and keeps its history in `~/.bash_history`, or in the file that your `HISTFILE` names, as in any other terminal, rather than in `~/.sh_history`. The commands that you ran in Lokyr before are in `~/.sh_history`: `cat ~/.sh_history >> ~/.bash_history` adds them to the others. macOS's own `/bin/bash` was never affected.
- With the integration added to macOS's own `/bin/bash`, a folder whose name has accented letters, such as `caffè`, shows its name in a pane's title and in a block's details, rather than stray characters in their place.
- After a program that keeps its own prompt through a resize, such as an agent, ends, the shell's prompt no longer shows twice when you resize the window.
- The notice of a hints' pattern that doesn't read says what is wrong with it, such as `unclosed group`, rather than only that it doesn't parse.
- A letter no longer shows hollow, the insides of its strokes empty, until Lokyr quits, as one could, very rarely, when several were drawn at once right after Lokyr started.
- An animation that a program sends through the graphics protocol as plain pixels, rather than as PNG files, shows each image in the frame that it comes in: each left a frame without an image before it showed.
- An image that takes the place of another of its number and size, as the frames that a program sends one after another as PNG files or of more than some 2.5 million pixels, no longer leaves the place empty while Lokyr prepares it: the one before shows until then.
- An image that `kitten icat` sends in chunks through the pane, as it does with any image past some 100 KB, shows, rather than nothing: each chunk that names its action again ended the image before it.
- A program that deletes an image through the graphics protocol by its id gets no reply when that is done, as it expects none, rather than an `OK` that the shell could show as stray text at its prompt.
- A click no longer rings the bell and types characters such as `0;1458;473M` at the prompt after `kitten dnd` quits: Lokyr brings back the modes of a program that saves and restores them all at once, the mouse's among them.
- A trigger no longer misses a line now and then while the Mac is busy, such as one that a program prints above its status line as a build keeps every core at work.
- With the cursor guide on, the text of the cursor's row shows in the many themes, such as Dracula, whose guide is an opaque band of the text's own color: the band shows at 25% there.
- A URL followed by a curly or an angle quote, or by `…`, such as the one in `“see https://lokyr.dev”`, opens without the quote.
- `sleip check` takes a plugin's test that gives a view's event without a field that Lokyr fills in when it's left out, such as `alt` of a submitted field, which Lokyr 1.8 added, rather than refusing the test of the missing field.
- In a tab of `tmux -CC`, a new split takes the keyboard every time. Now and then, mostly while the Mac was busy, the keyboard stayed in the pane that you split.
- New… and Duplicate… on the Themes page refuse the name of a built-in theme in another case, such as `lokyr dark`. Its file took the built-in theme's place, as your Mac's disk doesn't tell the case of a name.

### Security

- Lokyr updates itself through Sparkle 2.11, which has security fixes, and takes only a disk image as an update, never an installer package.

## [1.9.1] - 2026-12-20

### Fixed

- As Lokyr starts and attaches again a tmux session that ended while Lokyr was closed, the pane where you ran tmux tells why in tmux's words, such as `[tmux: can't find session: work]`, rather than showing your shell's prompt again with no word.
- In tmux's tabs, a small pane, such as one of a row or two in a tall window, keeps its size as you drag another divider or resize another pane from the keyboard, rather than growing; dragging its own divider starts from where it is, and takes it down to a row, as tmux does.
- A swipe on a trackpad or a Magic Mouse keeps scrolling the pane or the panel where it began, its glide after you lift your fingers too, rather than scrolling another pane that the pointer moves over, or a list of a page that scrolls under it.
- With the find bar open, a full-screen program such as less or vim that starts or ends has the bar search again the screen that shows, its count and its matches of that screen's rows, rather than keep the other screen's, to which ⌘G stepped to nothing.
- The find bar's search of a full-screen program's screen counts the rows that show alone, rather than also those that the program scrolled off its screen before, which no step could show.
- ⌘G, ⇧⌘G and the find bar's arrows search what was printed since the search, such as a page that less scrolls to, so that the step finds its matches and the count grows with them.
- The header of a command, and Blocks' header, that comes as the pane scrolls stays under the find bar open over the pane, rather than covering it.
- The text that an input method composes at the prompt shows its accents and other combining marks on their letters, as it will once typed, rather than leaving them out; a flag or an emoji composed there takes the cells that it will take, rather than more, and so does a symbol of ambiguous width, as a circle or a Greek letter, two cells where `[terminal] ambiguous-width` makes it wide.
- Devanagari and the other Indic scripts take the cells that zsh, bash and fish count for them, so that the cursor stays on the text as you type and delete at the prompt: a vowel sign such as ा takes no cell of its own, and each consonant of a conjunct such as क्ष takes one, the syllable still drawn whole; and the tone marks of old Hangul take the two cells that the shells count. vim, and the shells of a Linux host, such as one that you reach over ssh, count such a vowel sign as a cell, and the cursor stands a cell past a syllable such as का.
- A notice of a path or another word longer than a line, such as a theme's file that cannot be read, shows Show More and, once clicked, the whole path across lines, rather than cutting it short of an ellipsis.
- In a table of the settings window, such as the folders of the sessions' switcher, a double click on a row that isn't selected opens its field to edit it and keeps it open, rather than showing the field and closing it at once.
- The open panel that chooses a folder, such as the one of the folder button in the table of the sessions' folders, opens at once when the folder that it starts from is on a network share whose server doesn't answer, rather than holding Lokyr's windows until macOS gives up on the share.

### Security

- A pane of tmux's tabs, with tmux on your Mac, now tells Lokyr when its program hides what you type, such as at a `sudo` prompt, as your own panes do: Secure Keyboard Entry keeps other apps from reading your keys, the cursor shows its lock, and a broadcast to the tab or the window keeps your password from the other panes. A pane of a tmux on a server that you reached with `ssh` can't tell it: turn the broadcast off before you type a password there.
- A third-party plugin's keys that you would type into a pane, those that start without ⌘, such as a letter, an arrow, Return or ⌃C, now hold only while that plugin's own panel has the keyboard. A plugin can no longer take what you type in a pane, such as a password, nor a key such as ⌃C from your program: Lokyr refuses such a key anywhere else, with a notice that names it, and `sleip check` tells it too.
- A tmux server that tells sizes of panes far larger than its windows, or names of programs megabytes long, such as one on a host that you don't trust, can no longer make Lokyr take gigabytes of memory until macOS ends it: a pane of tmux's tabs is at most as large as its place in the window, and what tmux sends is held within a bound.

## [1.9.0] - 2026-12-16

### Added

- `tmux -CC` in a pane starts tmux's control mode there: rather than tmux's protocol scrolling by as text, the pane shows a band of the session attached, such as `tmux: work attached`. Press Escape to detach from the session, or X to end the control mode on Lokyr's side if tmux no longer answers; other keys do nothing there, as tmux would read them as its commands. The pane becomes your shell again once tmux leaves.
- tmux's windows open as tabs of a window of their own, named as tmux names them, and each window's panes as its splits, in tmux's places and sizes. What you type in a pane goes to tmux's pane, and what its programs print shows there. As tmux adds, closes, renames, splits or zooms a window, or moves to another pane or window, the tabs and the splits follow. As tmux has no floating panes, a tab of tmux's takes none, nor popups, and tmux's panes don't float.
- As you attach, each of tmux's panes shows its screen and its history as tmux kept them, with their colors and links, up to the rows that your scrollback holds: a program such as vim on its alternate screen, the cursor where it was, and the modes that the program set, such as the mouse and bracketed paste.
- tmux learns the room of the tab that shows each of its windows: as you resize Lokyr's window, tmux lays that window out anew, and programs such as vim draw at the new size. A window that another client keeps smaller shows at tmux's size within the tab. The window of tmux's tabs opens at the size of tmux's window and keeps it until you resize it, so a session that you attach again opens as large as you left it. Each pane's programs draw at the size that tmux gives that pane, a row or a column smaller where tmux keeps one for a border's status line or a scroll bar.
- In tmux's tabs, what you do asks tmux, whether from the keys, the menus, the command palette or a pane's header: a new tab is a new tmux window and a split splits tmux's pane, both in the folder of the pane you're in; closing a pane or a tab kills tmux's pane or window, asking first while a program other than a shell runs there; renaming a tab renames tmux's window, and zooming, swapping panes, dragging a divider, reordering tabs and Move Pane to New Tab do the same in tmux. Clicking a pane or a tab makes it tmux's active pane or current window. Each change shows as tmux makes it, for every client attached alike. A tab or a pane of tmux's stays in tmux's window, and no other moves into it: a notice tells it, and Move Tab to New Window and Move Pane to New Window are dimmed there.
- Detaching from tmux, with Escape or by closing the window of tmux's tabs, closes the tabs while tmux's programs run on, and the pane where you ran tmux tells how its control mode ended above your shell's prompt, such as `[tmux: work detached; its programs run on in tmux]`. tmux's tabs close too as its session or its server ends, or as X ends the control mode.
- A pane of tmux's whose program prints faster than Lokyr reads it no longer holds up the others: tmux pauses it, and Lokyr has it go on at once and shows its screen as tmux has it.
- A tmux older than 3.2 is detached as it starts, and the pane tells its version.
- Quitting Lokyr while tmux's tabs show detaches tmux, whose session runs on, and asks nothing about its programs. As Lokyr opens your windows again, the pane where you ran tmux on your Mac attaches the session again, and tmux's tabs open where they were.
- Shell › tmux, in a window of tmux's tabs: Detach detaches tmux, and Show Gateway brings forward the pane where you ran it. That window's title names tmux's session, then the tab's, such as `work — logs`.
- `[terminal] tmux-integration` turns tmux's control mode off: with `false`, `tmux -CC` opens no tab, tmux's session runs on, and the pane tells how to turn it on.
- Plugins: the plugin API 0.1.11 tells whether a tab shows a window of tmux's, `tmux` of its info; asks for a folder that you choose in the open panel, `cx.choose_folder`, which needs no permission as you choose the folder, and its event `folder-chosen`; wraps a row of a view onto as many lines as its width takes, each of its children as wide as the others, `wrap` of its layout; and adds the icon `remove`. A plugin that needs it asks for `api = "^0.1.11"`.
- The command header's pill, and Blocks' pill, can show without the thin line across the pane: set `pill-line = false` in `[plugins.command-header]` or `[plugins.blocks]`.

### Changed

- `sleip` encrypts its connections to the plugin registry with a post-quantum key exchange where the server offers one, as the registry's site and its downloads do.
- The settings window's lists, such as the folders that the sessions' switcher shows or the programs that run AI agents, are tables of a row each: click a row to select it, click it again or double-click it to edit it, the add button below adds a row, and the remove button takes the selected one away. In the list of the sessions' folders, the folder button at the right of the row selected, edited or added chooses its folder in the open panel, so that you don't have to type its path.
- The settings window's Themes page fills its width with the themes' cards, as many to a row as fit, more as the window grows, rather than three to a row whatever its width.
- A notice whose text is longer than its card's two lines ends them with a Show More link, rather than an ellipsis: a click shows the whole text, the card growing down. A screen reader reads the whole text from the start.

### Fixed

- Dragging over a field's text, such as the find bar's, the command palette's or a field of the settings window's, selects it character by character as the pointer moves, rather than showing the selection only once the button is released.
- The first time that you run a plugin's command that saves a file, such as a screenshot plugin's, and the plugin asks for its permissions, the save panel shows once you allow them, however long you take to answer, rather than the command saving nothing. If you don't allow them, the command shows no save panel.

## [1.8.1] - 2026-12-12

### Added

- Lokyr's terminal core is a library of its own, [`lokyr-vt-core` on crates.io](https://crates.io/crates/lokyr-vt-core), for any Rust program that emulates a terminal: the escape sequences' parser, the terminal's state and its grid, of a version apart from Lokyr's.
- A search field at the top of the settings window's Themes page: type part of a theme's name, such as `solar`, and the page shows the themes whose names hold every word, whatever their case.

### Changed

- The dots that a tab shows while its program prints cost macOS less: they light and fade at 12 frames a second rather than at each refresh of the display, which looks the same, and the system's window server, which draws them, spends about a tenth of a core less while a program prints.

### Fixed

- A selection that you're dragging when another app or a dialog takes the focus ends there, as letting go of the button ends it, copied with `copy-on-select`: back in Lokyr, moving the pointer no longer extends it, nor scrolls the view.
- A drop of files on a pane whose `ssh` session runs on a Mac or a server of your tailnet offers Send with Taildrop again where the host's shell tells its system's whole name, such as `name.local` or `web01.example.com`, of which the device's name in your tailnet is the first part.
- The Theme Editor's swatches, token rows and preview parts take VoiceOver's press, and the pointer shows a hand over them. The Editor no longer lists `cursor-text` and `link`, which Lokyr does not use yet and which changed nothing; a theme's file keeps them.
- After you drag a divider, a floating pane, a scroll bar or the tab bar's edge, the pointer takes the shape of what is under it at once, rather than keeping the drag's shape until it moves. A drag or a program's mouse press whose release happens in another app, such as after ⌘Tab, ends as the window loses the focus: the next click goes to the pane under it, and the program learns that the button went up.
- The find bar keeps its current match through a resize when the match holds wide characters, such as `漢字`, across a wrapped row, rather than losing it as the row reflows.
- A tab dropped on another tab's pane, its keyboard on a floating pane, shows that tab's floating panes, rather than leaving them hidden and sending the keys to a pane not drawn.
- The output of a program that keeps a status line or a progress bar on the last row, such as `apt install`'s, stays in the scrollback: when you scroll back after it, you find its lines in order, rather than the lines from before it alone. The lines that scroll out at the top of the rows above the status line go into the scrollback, as do the lines that a program deletes at the screen's first row, while the status line stays where it is. A full-screen program's own screen, such as vim's, and a region that starts below the first row or between left and right margins scroll as before.
- The Settings window can no longer be made so small that its pages spill out of it: it keeps at least 800 by 520 points, in which every page shows whole. The Theme Editor's previews still need the window's full width, at which it opens.
- The Theme Editor's terminal sample is no longer cut at its right edge when the terminal's font is larger than the default: the Settings window opens wide enough for it, within the screen.
- The configuration guide's `ssh-integration` no longer says that `ssh` prints a line before your first session to a host that lacks Lokyr's terminfo entry: a notice names the host, with Install on Host and Ignore This Host, and nothing is printed in the terminal. It and `shell-integration` now name fish beside zsh and bash among the shells whose integration an install puts on a host.
- A config file, or a theme's file, that is a symbolic link to a file in your home folder itself, such as `~/lokyr.toml`, applies your edits as you save them, rather than at the next start alone. Lokyr watches that file alone, rather than the folder that holds your home folder with all that it holds.
- Shell › Connect to Host… no longer holds Lokyr's windows while your `~/.ssh/config` is slow to read, such as a config linked into a cloud's folder that is not on the Mac yet: the picker opens at once, and your config's hosts show in it as their read ends.
- The quick terminal stays shown under a question of Lokyr's that comes on its own, such as the one before quitting while a program runs, a plugin's request for permissions or a theme's install, rather than hiding behind it as the question takes the focus.
- With bash as your login shell, a popup's command, of your keys or of a plugin, and a script that Lokyr opens now run after bash's login files, `/etc/profile` and `~/.bash_profile`, as they already did after zsh's and fish's, so that they find the programs of the `PATH` that those files set, such as Homebrew's. `sh` reads `~/.profile` alike.
- A floating pane, a popup's too, has its scroll bar, inside its box at the right of its text: it shows as its text scrolls, when the pointer is over it, or always, as `[window] scrollbar` says, and its knob's drag and its track's clicks scroll that pane alone. Where the bars show always, the pane's text leaves the bar its own room.
- With fish as your shell and a function of yours that prints a line before each prompt, such as a blank line between prompts, Blocks' Run Command Again runs your commands at once again, rather than putting each at the prompt with a notice that Lokyr can't tell that it ran in your shell on this Mac.
- A click on a notification left in Notification Center from before Lokyr quit brings Lokyr forward alone, rather than a window or a pane that took that notification's number after the new start; and a new notification no longer takes the place of an unread one from before.
- A pane that doesn't have the keyboard now notices at once that its program quit, such as an `ssh` session that ends, rather than now and then not until it prints again: its header no longer names the host that it left, and a file dropped on it no longer offers Send with Taildrop to that host.

### Security

- A key that a third-party plugin presses in another pane, as you would press it, no longer takes your keys there while you type, or while a pane hides what you type, such as at a password prompt: the pane you type in keeps them, and the other pane takes them once you pause, or when you click it.
- A plugin can show the save panel only right after something that you do: a command that you run with a key, a menu or the command palette, a click or a choice in the plugin's view, or your answer to its question, within 2 seconds and once for each. A plugin can no longer show it on its own, nor again and again as you cancel it; and a plugin's own call, such as of a timer, that runs while you press a key or click no longer counts as yours, so that it can't show the save panel nor turn off a pane's Read-Only.
- With Blocks on, Run Command Again of a command of several lines that Lokyr can't tell ran in your shell, such as one in a file shown by `cat`, now asks before it pastes it into a shell that runs each line as it comes, such as macOS's `/bin/bash`, even when `confirm-paste` is `"never"`.

## [1.8.0] - 2026-12-09

### Added

- Floating panes and popups fade and grow into place when they open or show, and fade out when they close or hide, in a fifth of a second: New Floating Pane, a popup of your keys or of a plugin, Show or Hide Floating Panes, the ×, ⌘W, and a popup whose command ends. A pane that closes shows its last screen while it fades. A pane that you float from the splits goes from its place and size there to its box, and one that you move into the splits goes from its box to its room there. A new pane takes your keys at once, before it's in its place.
- Split panes slide into place, in a fifth of a second. When you split a pane, its edge slides to make room and the new pane fades in beside it; when you close one, the panes beside it slide over its room as it fades out; when you zoom a pane, its edges slide out to the tab's whole room over the others, and back when you zoom out. The same goes for a tab dropped on a pane, and for a pane floated out of the splits or moved into them. Each program learns its new size once, at the start, and the text keeps its size while the edges move: a pane that shrinks is cut by its moving edge, and one that grows shows its background until its program draws there. A new pane takes your keys at once. A divider's drag and a window's resize follow the pointer, as before.
- The picture of a tab dragged out of its bar comes out of the tab: it fades in and grows to its size, with a small bounce. It shrinks and fades back into the tab's place when you bring it back to its bar or press Escape. Over another window's tab bar, the picture shrinks into the tab alone, which follows the pointer over the place that the bar opens for it, and grows again when you leave that bar. macOS animates the picture itself: Lokyr draws no frame for it.
- `[window] animations`: set it to `false` and Lokyr animates nothing. Split panes, floating panes and popups show and hide at once, the tab bar, the find bar, the notices and the plugins' other views show in their places at once rather than sliding and fading, a scroll bar goes at once rather than fading, and the picture of a tab dragged out of its bar shows and goes at once, rather than growing from the tab and gliding back to it. It is what Reduce motion in macOS's Accessibility settings already did for the views; the cursor's movement and scrolling by pixels keep their own keys. While a pane animates, Lokyr draws a frame at every refresh of the display, about a millisecond of the CPU each, and a key typed meanwhile shows some 3 ms later; a window whose panes animated wakes nothing more at rest.
- `ssh` in zsh, bash and fish picks the `TERM` of each session while `[terminal] term` is `"xterm-lokyr"`: `xterm-lokyr` toward a host that holds Lokyr's terminfo entry, so that programs such as `vim` and `less` know what the terminal can do, and `xterm-256color`, which every host knows, toward any other. It opens no connection of its own and puts nothing on a host. `[terminal] ssh-integration = false` leaves `TERM` as it is, and `ssh-hosts-ignored` names the hosts that always get `xterm-256color`. `ssh` with a remote command, with `-T`, `-N` or `-W`, or with its input redirected, and an `ssh` function of your own, work as they always did; a remote command with a terminal, such as `ssh -t host vim notes`, picks its `TERM` as a session does.
- Shell › Install Lokyr Integration on Host…, in the pane's context menu too, installs Lokyr's terminfo entry on the host of the pane's ssh session. A floating pane shows the `ssh` command that it runs, from your login shell so that `ssh` has the `PATH` and the agent that your login files set, and runs nothing until you press Return; Esc closes it. Lokyr then remembers the host, and its next sessions get `TERM=xterm-lokyr`. When your first session to a host that lacks the entry starts, a notice names the host, once for each host: Install on Host opens the install for that session, and Ignore This Host adds the host to `ssh-hosts-ignored`. Nothing is printed in the terminal. `lokyr +ssh-install -- host`, with the arguments that you give `ssh`, installs it from a command line.
- The install also puts the shell integration of zsh, bash and fish on the host, so that a remote shell's commands get their blocks, their gutter's marks and the jumps between prompts. It adds two files in `~/.local/share/lokyr/shell-integration`, and one line at the end of each shell's startup file, such as `~/.zshrc` and `~/.bashrc`, that loads them; for fish, a file in `~/.config/fish/conf.d`, which fish reads by itself. The integration marks the commands of an interactive shell in any terminal but a `dumb` or `linux` one. The pane reports each part: what it couldn't install, such as a startup file that the host can't write, is told, the rest is installed, and the next install tries again. A host where Lokyr installed the entry alone gets the shell integration at its next install. `lokyr +ssh-install` ends with `1` when a part of the shell integration isn't installed.
- Shell › Remove Lokyr Integration from Host…, beside the install's item and in the pane's menu, takes Lokyr's integration away from the host of the pane's ssh session: the terminfo entry in your folders, the shell integration's files, fish's file, and the lines that an install added to your startup files, each with the blank line before it, your own lines as they were. A floating pane shows the `ssh` command first and runs nothing until you press Return, as the install's does, then reports each part, or that the host holds nothing of Lokyr's. The host's next sessions have `TERM=xterm-256color`. `lokyr +ssh-install --remove -- host`, with the arguments that you give `ssh`, removes it from a command line.
- A pane whose `ssh` session runs on a host that holds Lokyr's shell integration names the host and the remote shell's folder: its tab and the window's title show the host's name and the folder's last part, such as `build: src`, and its card's header shows the folder after the host, such as `build: /…/src`. When the session ends, they show your Mac's folder again. A new tab or a split of that pane starts on your Mac, in the folder where you started `ssh`.
- Shell › Connect to Host…, ⇧⌘K, lists your tailnet's hosts while Tailscale runs, those online first, with each one's system and whether it takes Tailscale SSH, then the hosts that your `~/.ssh/config` names, and finds them as you type. Return opens a new tab that runs `ssh` to the host at its shell's first prompt, with your config, keys and agent; Option-Return opens a split, and Shift-Return a new window.
- ⌘-click on a path with its line, such as `src/main.rs:42`, in a pane whose `ssh` session runs on a host that holds Lokyr's shell integration opens the file on that host, at its line, when `[links] editor` is `"vscode"`, `"vscode-insiders"`, `"cursor"` or `"zed"`: the editor connects to the host that you typed after `ssh`, as your ssh config tells it, and a relative path is read from the remote shell's folder. As the editor's address is a link, `[links] urls` decides whether Lokyr asks first, showing the address in full. Hints open the file the same way, and Open Link takes it. A path with no line, a path from `~`, and any path while the editor is another one, still open nothing, and a notice names the host.
- Files dropped from the Finder on a pane whose `ssh` session runs on a host of your tailnet that holds Lokyr's shell integration open a menu: Paste Paths pastes their paths, as before, and Send with Taildrop sends the files to the host through Tailscale's command line. A notice tells how far the send has gone, with a Stop button, then that it's done, or why it failed. A Linux host keeps the files in its Taildrop inbox, and the notice's Receive Here runs `tailscale file get` at the host's empty prompt, which moves them into the remote shell's folder, a file whose name is already there under a numbered name, such as `hello (1).txt`. Send with Taildrop is dimmed while the host is offline, and for a folder. Quitting Lokyr stops the sends under way.
- At a password's prompt, such as `sudo`'s, the cursor shows a lock in its cell, in its color and blinking as it does, while what you type stays hidden, then its shape again once the prompt is done. It shows in the window you type in; one in the background keeps its hollow block, and copy mode its own cursor.
- Shell › Pane › Read-Only, in a pane's context menu and a card's More menu too, makes the pane read-only, such as a log that you follow: its program takes none of your input, neither keys, an input method's text, pastes, drops and a broadcast, nor the clicks and scrolls that it would take, nor what plugins, Shortcuts and AppleScript send it, which they're told, though a key that runs a command there, such as ⌘C, still runs it, nor a trigger's command that writes to it; Blocks' Run Command Again and Taildrop's Receive Here tell you why they don't type there, and the pane can't be cleared. Its output, selecting, copying and finding go on. A key, a paste or ⌘K rings the bell instead, once a second at most. A lock at the pane's top right corner and on its tab shows it, and VoiceOver tells it. Choose Read-Only again to type into it; only you can, as a plugin, a shortcut or a script can make a pane read-only but not take that back. Your windows, opened again as Lokyr starts, and a layout that you save keep it, the layout as its pane's `read-only` key.
- Edit › Annotate…, in a pane's context menu too, adds a note to the text that you select, such as why a line of a build's log matters. A dotted line marks the text, in the theme's new `annotation` color, and the note shows when the pointer rests over it for a second. Right-click the marked text to edit the note or remove the annotation; a note that you empty removes it. The annotation follows its text while output scrolls it and when the lines wrap again at a new width, goes with its text when the scrollback drops it or a program writes over it, and comes back with the scrollback that `[app] restore-scrollback` keeps. A program's own screen, such as vim's, takes none.
- Plugins: the plugin API 0.1.10 reads a pane's host and remote folder and the host that its `ssh` connects to, lists your tailnet's hosts and the hosts that your ssh config names, opens a remote pane's file at its line in an editor that reaches the host, and tells a tab's read-only panes and whether a command may have run outside the pane's own shell. A list can title its groups: an item with `heading` set shows as a small, dimmed title over the items after it, which the selection, the pointer and the arrow keys pass by, and VoiceOver reads as a heading. A plugin that needs it asks for `api = "^0.1.10"`.
- `[keyboard] press-and-hold = false` makes every held key repeat in Lokyr, a letter too, as vim's `h`, `j`, `k` and `l` want, and shows no accents' popover; the default, `true`, keeps macOS's own press and hold, a held letter offering its accents. It changes no setting of the system's or of other apps.

### Changed

- A tab dragged along its bar leaves it 24 points past the window's edge, as it does 24 points past the bar: before, it left as soon as the pointer left the window.
- A floating pane's close button, the × in its header, closes the pane when you release the click over it, rather than at the press, and shows pressed meanwhile: move the pointer off it before you release, and the pane stays. The pointer is a hand over it.
- A tab whose input Secure Keyboard Entry protects, such as at a password's prompt, shows a key, rather than a lock, which now marks a tab of a read-only pane.
- A plugin's notice shows the plugin's name first, and the notice's own title on the line under it, rather than both on one line: a long name wraps, and a long title ends cut. Copying the notice, and VoiceOver, tell the name first too.
- The settings window's sidebar groups its sections under three headings, Lokyr, Built-In Plugins and Third-Party Plugins, each group in the order of its titles in the language that Lokyr shows, rather than the config's order and a line before the plugins that you installed. The arrow keys and clicks pass the headings by, a search keeps the groups of the sections that it shows, and the window opens at the first section in that order.

### Fixed

- When your Mac's name on the network changes, such as when you join another network, the panes that you opened before keep adding their folders to the session switcher's recent folders, and blocks no longer show your Mac's old name before their folders as if their commands ran on another machine.
- Run Command Again no longer runs a block's command on your Mac when the command ran on another machine, such as in a shell over ssh that you left since: a notice tells you where it ran, and Copy Command copies its line to run it there. A command from before a restart that ran on your Mac stays your Mac's, even when you renamed your Mac in between.
- After `exec zsh`, or another `exec` whose shell doesn't mark its prompt, Run Command Again tells you that the shell in its place doesn't mark its prompt and how to give it Lokyr's shell integration, rather than that a command is still running.
- A floating pane's close button lights up under the pointer: it showed its hover only while something else followed the pointer's moves there, such as a program in the pane that takes the mouse, or the Command key held.
- A new floating pane or a popup no longer turns the window black for a frame as it opens, with a theme whose background is not black.
- ⌘-click on a path in a pane whose `ssh` session runs on a host that holds Lokyr's shell integration no longer opens a file of the same path on your Mac: a notice names the host where the file is. Open Link, Copy Link Address, New Window at Folder and New Tab at Folder leave such a path out, and its hint copies it.
- In bash 5.2 and older with bash-preexec, which atuin uses, the first command that you run in a new pane reaches its hooks, so that atuin keeps it in its history: it was missed.
- Blocks keep the block of a running `ssh` session once a long output of the remote shell's own commands pushes the session's first rows out of the scrollback: the rows of its output selected no block, and a plugin that read the pane's commands missed it. At the remote shell's next prompt after such an output, the session no longer ends as if `ssh` had quit, with a notification of a long command's end while the window was in the background.

### Security

- What a plugin opens no longer takes the keyboard while Lokyr is behind another app, nor brings Lokyr in front of it: it waits until you are back, and a moment more.
- A plugin's panel or quick window no longer takes the keyboard while you type, or at a password's prompt: it shows, and takes the keys once you pause.
- Install Lokyr Integration on Host… shows its command whole before it asks: a command too long for the pane is refused, not scrolled out of view, and characters that draw nothing show as escapes.
- A key held as it chooses a menu's item or runs a command no longer types into the pane that opens: Install Lokyr Integration on Host… is not confirmed by the Return that chose it.
- Run Command Again in Blocks no longer runs a remote shell's command in your Mac's shell after the ssh session ends, when that shell didn't tell its host's name.
- Run Command Again in Blocks no longer runs a command that a program's output made look like one of your shell's: a block that Lokyr can't tell is your shell's has its command put at the prompt for you to read, then run with Return.

## [1.7.1] - 2026-12-04

### Fixed

- A floating pane or a popup that has the keyboard no longer changes the window's title and its tab's, such as a clock's every second: they stay those of the split pane under it, and the floating pane's own title shows in its header alone.
- With Blocks on, the prompt rows pinned at the top of the pane start at the prompt's first line of text, past the empty line that some prompts print first, so that a long command line is no longer cut; and the gutter's bar, its marks and a failed block's tint now show beside them too.
- With Blocks on, the prompt rows pinned at the top of the pane stay while you type in a shell started inside a command, such as after `ssh` to a host of no shell integration, `nix develop` or `docker exec`, where they went at its first prompt; a pager that it starts still hides them while its page reaches the top.
- The cursor no longer shows over a panel that covers it, such as the command palette, Find in All Tabs, the find bar or a menu.
- A trigger's pattern, or a regular expression in the find bar, of an escape such as `\S`, `\D` or `\W` matches either case again: the escape's letter no longer counts as a capital letter for the smart case.
- A swipe on the trackpad keeps to the direction that it starts in, its glide after the fingers lift too, so that a swipe up or down that drifts no longer sends a program that takes the mouse, such as vim or `less --mouse`, steps left or right.
- A command that you bind to other keys in `[keys]` shows your keys in the menus, the command palette and the quick tips, rather than its default keys, which still run it.
- A bell in a tab in the background no longer marks the tab you're on as well, with the tab bar in the titlebar or in a sidebar: only the tab that rang shows the bell, the tab you're on too when it rings while its window is in the background.
- A prompt or a program that sends another terminal's numbered command of OSC 9, such as the folder that some prompts send as `OSC 9;9`, no longer shows it as a notification: Lokyr takes that folder for new tabs and splits, as it takes OSC 7's, and ignores the other commands.
- Triggers no longer slow your programs' output down with a long scrollback, such as `[scrollback] limit` at 1 GiB, nor each frame while many of their highlights show.
- A trigger no longer highlights or marks a line longer than your scrollback keeps at a row in its middle, once the line's start has scrolled out: such a line isn't matched.
- Saving the triggers from the settings window no longer drops the ones that Lokyr refused, such as one whose pattern doesn't compile, when your config writes them inline, as `triggers = { … }`.
- A floating pane's header no longer shows the characters of its program's title that hide or turn the text around them, and cuts a title past 256 characters.
- A tab or a pane closed at the very moment its shell starts no longer leaves that shell running now and then, waiting for its closed terminal.
- A plugin that doesn't load, runs without a capability it asks for, or stops shows a notice titled with its name, rather than "A command failed" or "A plugin stopped". The same failure coming again shows once, with how many times it came, rather than one notice after another, and stays in place while the pointer rests on it; a burst of different failures leaves the latest eight.

### Security

- A plugin's popup now names the plugin in its header, and no longer takes the keyboard while you type, compose or paste, or while you type a password, even when the plugin asks for it: it takes it once you pause, or when you click it. A popup that you open with a key or a menu item takes it at once.
- A third-party plugin no longer takes your keys while you type, or while a pane hides what you type, such as at a password prompt: a tab, a pane, a window or a session that it opens or switches to waits, and comes to the front once you pause, or when you click it.
- A command line run by Run Command Again, a script's `execute` or a shortcut's Run Command Line now goes to the shell alone, never to a program in front of it that prints a prompt of its own.
- A plugin's notice now names a plugin that isn't Lokyr's own by its whole name, such as `acme/triggers`, so that it can't read as one of Lokyr's own, and a program's notifications no longer keep characters that hide or turn the text around them.

## [1.7.0] - 2026-12-02

### Added

- Triggers: a pattern of your programs' output and what to do when a line matches it, each a table of your config, `[triggers.<name>]`. A trigger highlights the text that matches; tells you the line in a notification, which bounces the Dock's icon and counts on its badge while Lokyr is behind; marks the line in the gutter, where ⌘↑ and ⌘↓ stop; or runs a command while its pane has the keyboard. The settings window's Triggers section edits them too. A trigger that is wrong is ignored alone, and a card tells you its line. A trigger whose command keeps matching its own output pauses until you save the config again. The screen of a full-screen program, such as vim or less, isn't matched.
- Split panes show as cards: each pane of a split tab is a card with rounded corners, with a darker gap between the cards that you drag to resize them. The card with the keyboard stands out, with a brighter edge and a shadow, and the others fade toward the gap. A click anywhere in a card, its padding too, gives it the keyboard. A tab of one pane and a zoomed pane fill the window, as before.
- Each card has a header with its program's icon, such as Rust's while `cargo` runs or Claude's while Claude Code does, its title and its folder. The card with the keyboard has buttons that split it right or down, zoom it and close it, and More for its other actions. `[plugins.splits] icons` gives programs icons of your own.
- Floating panes and popups show as cards too, with the same header and a × that closes them.
- `[plugins.splits] look = "plain"` shows the panes edge to edge, and floating panes in their box, as before. The theme's `pane.gap`, `pane.card.border`, `pane.card.focus`, `pane.card.outline` and `pane.card.bg.inactive` color the cards, and the Theme Editor's window preview shows a split as cards.
- Blocks' `header-while-running` chooses when a running command's prompt rows stay pinned at the pane's top: `auto`, the default, keeps them as its output scrolls, but not over what the program draws at the top of the screen; `always` keeps them over a pager too; `never` hides them until the command ends.
- Plugins: the plugin API 0.1.9 sets the panes' look and gives the headers' programs icons of a plugin's own, reads a pane's title of its parts, its program, its title and its folder, and chooses whether Blocks' prompt rows stay pinned while a command runs. A plugin that needs it asks for `api = "^0.1.9"`.

### Changed

- Plugins run on Luau 0.748, of its own fixes, and `sleip check` checks their types with the same Luau.
- The settings window's text is larger, as in System Settings: the settings' names and the sidebars' items are a point larger than the interface's text, 14 points by default, in the regular weight; the controls are of the regular size, with their text and their menus' of the interface's size; and the descriptions, links and notes under each setting are a point smaller than the interface's text.
- Blocks' settings start with the header's look, then the pill's settings. The Settings page dims the pill's settings while the header is the prompt rows, and `header-while-running` while the header is a pill, each with a note of the value that it applies with.

### Fixed

- A popup's title, and its window's, name the program that its command runs, such as `lazygit`, and its folder, rather than `login`.
- The Dock's badge of the agents that wait shows: Lokyr asks for the permission to badge its icon along with the one to send notifications. Badge application icon, in System Settings › Notifications › Lokyr, turns it on or off.
- Blocks no longer pins a running command's prompt rows over a pager that prints its page line by line, such as `less -X` or `git log`, at the bottom of the pane: they go as the pager reads your keys, as they do over a program that draws at the top of the screen.
- A tab or a pane closed as its shell starts, such as a tab opened and closed at once, no longer leaves the shell running for good, waiting for its closed terminal.

## [1.6.2] - 2026-12-01

### Fixed

- Blocks keeps a block's prompt rows pinned at the top of the pane while its command still runs and prints more than the pane shows, such as a build: they went until the command ended, unless you scrolled up. They still go while the command draws at the top of the screen, such as a pager, `watch` or a remote shell after `clear`, so that what it draws stays in sight.
- An image that a program sends whole in one command of the graphics protocol, past 64 KiB, as `kitten icat` sends it, shows: it showed nothing, and the command ended as if it had worked.

## [1.6.1] - 2026-11-29

### Changed

- When the scroll bars show always, as macOS shows them with a mouse or as `[window] scrollbar = "always"` asks, each pane keeps room for its scroll bar at its right edge, past its padding, as macOS's own scroll bars take theirs: the grid gives it a column or two, and no text lies under it. A pane with nothing to scroll, or a program that uses the whole screen such as vim or less, shows the bar's empty track.
- The first window shows sooner at the start, some 13 to 17 ms, as the Dock's icon, the menu bar, the global keys, the updates' checks and the watches of the config, the themes and the installed plugins start once it is on the screen.

### Fixed

- A program's progress, round its tab and in the bar across the window, now goes when the program ends without clearing it, such as a build that you stop with ⌃C: as your shell comes back, or as the command ends when shell integration is on.
- Moving the keyboard between split panes of different sizes no longer shows the size of the grid for a second.
- A click on a pane's last column or two, such as one that starts a selection, a double click, a ⌘-click on a link or a program's click, now reaches its cell when the scroll bars show always, rather than moving the scroll bar.
- A change of macOS's Show scroll bars setting, or a mouse plugged in or out, now applies to Lokyr's scroll bars at once.
- A click held on a scroll bar's track now goes on moving page after page until the bar's knob reaches the pointer, as macOS's own scroll bars do.
- A command's output in a shell that you started from another, such as over `ssh`, whose prompt marks its start alone, no longer vanishes as the window's size changes while the command runs.
- A package of themes that Lokyr 1.0 or 1.1 installed no longer stops Lokyr from loading your other plugins, nor `sleip list`, `remove`, `gc` and `update`: it's skipped, `sleip list` and `sleip doctor` tell it, and `sleip remove` or `sleip gc` takes it away.
- A value where a plugin's section goes in the config, such as `tabs = false` under `[plugins]`, no longer refuses the whole file: that plugin's section alone is refused, and the notice at its line tells that `enabled = false` in `[plugins.tabs]` turns a plugin off.
- The sessions' switcher, ⌃⌘S, opens at once whatever its folders hold: Lokyr lists them in the background and fills them in as they come, reads the first 500 entries of a folder of a last part `*`, and lists a folder on a network volume by its name alone, so that a large folder or a server that answers slowly no longer holds Lokyr as the switcher opens.

### Security

- A new tab, split or popup now opens in the folder where your shell works, as macOS tells it, rather than in a folder that a program's output, a file that you show or a remote host named. The folders that Lokyr keeps for your windows when you quit, those that a layout saves, and the sessions' switcher's recent folders are of where your shells worked too.
- A password typed while the input is broadcast now reaches only the panes at a password prompt too, and no longer shows in the other panes, in their shells' history or in their restored scrollback. A paste that asks first goes, once you answer, only to the panes that still take it.

## [1.6.0] - 2026-11-28

### Added

- AppleScript: Lokyr's dictionary has its windows, their tabs and their terminals, each with its id, name and folder, and commands that create windows, tabs and splits in a folder with a command to run and environment variables, run a command line at the shell's prompt, send text, press a key as you would, such as `"ctrl+c"` or `"cmd+a"`, focus, close, count and test them, as `count terminals of tab 1` and `exists window 2`, and perform any of Lokyr's commands by its name and arguments.
- Shortcuts: actions that open a window or a tab in a folder with a command to run and environment variables, split a terminal, run a command line in it, send it text or press a key in it as you would, send it mouse clicks, moves and scrolls, focus or close it, find terminals by their title or folder and get their details, show or hide the quick terminal, run any of Lokyr's commands by its name, or an entry of the palette's list, such as Split Right, switch to a session by its name, opening it when there is none, open a saved layout, and get a terminal's text or its selection. Spotlight finds New Window and New Tab too. Scripts and shortcuts stop working with `enabled = false` in `[plugins.automation]`.
- Before an app's first script or shortcut controls Lokyr, Lokyr asks you whether to allow it, Don't Allow by default, and remembers your answer. It tells apps apart by their code signature, a script run from another app's terminal by that app, and asks for each program that runs in one of its own terminals, an answer that holds in that terminal until its shell exits, so that a script in one terminal can't drive your other terminals without your answer.
- Find in All Tabs, ⇧⌘F or Edit › Find in All Tabs…: a search of every pane of the session's windows, each match a row of its line and its tab's title, with the find bar's toggles of case, whole words and regular expressions, which the two share. Return brings the pane forward, the match selected, and opens the find bar there with your text.
- A binding's `when` in `[keys]` can name one of a plugin's panels alone, by its id: `search.find-all.focused` holds while Find in All Tabs has the keyboard, and `search.find.focused` while the find bar has it, where `search.focused` holds of both.
- The find bar's filter: a toggle that shows the lines that match alone, each run of the others a blank line, and the matching lines of new output as they come. Turn it off, or press Escape, and the pane shows every line again, at the current match.
- `window.show-quick-terminal` and `window.hide-quick-terminal` show and hide the quick terminal, for a key or a shortcut of your own, where Quick Terminal toggles it.

### Changed

- The command palette's magnifying glass sits nearer the panel's edge, further from the text you type.
- The first window shows sooner at the start, some 7 to 11 ms, as the menu bar, the global keys and the updates' checks wait until it opens; when Lokyr starts to open a script, a folder or a link, that window no longer waits for them.
- A hidden session's windows give back part of the memory of their pictures, some 10 MB a window on a Retina display and more of a larger window, and draw themselves anew just before they show again.

### Fixed

- `tabs.set-color` and `tabs.set-group-color` take a color of three digits, such as `#d14`, as the tab bar's page shows, which they refused.
- Kept in the Dock, Lokyr shows the icon's variant that `[app] icon` names after it quits too, where the Dock showed the bundle's own icon.
- Lokyr's icon shows as itself in the system's lists of small icons, such as System Settings' privacy panes, where it showed as colored noise on a display of no scaling.
- The command palette lists the menu bar's items that run a command with an argument, as Split Right, Split Down and Select Pane Above, with their keys, which only the menus had.
- A search that a resize of the window, or a change of the font's size, interrupted while it went through a long scrollback finds every match, where the find bar counted those found before the resize alone.

### Security

- A plugin's call opens 16 panes at most, and a plugin 64 a second, by new tabs, splits, popups, windows and sessions together, so that one cannot start thousands of shells at once and freeze Lokyr.

## [1.5.0] - 2026-11-25

### Added

- The plugin API draws a line above a list's row, `divider` of a list's item, as a sidebar divides its groups.
- Sessions, groups of windows that you switch between: Window › Sessions › New Session opens one with a window of a new shell and hides your other windows, whose programs keep running; Switch to Last Session, ⌃⌘L, brings back the session you used before, its windows where you left them; Rename Session… names it, the name showing in its windows' titlebars before their keys; and Close Session closes its windows, asking first while a program runs in one. Each session numbers its own windows from ⌥⌘1, and the quick terminal, the settings window and man pages' windows show in every session. With your windows, sessions come back as Lokyr starts, the one you used last showing; the windows of the others open the first time you switch to each, their shells starting then.
- Window › Sessions › Switch Session…, ⌃⌘S, lists your sessions, your layouts, then folders: those that `[sessions] folders` names, such as `["~/src/*"]` for every project in `~/src`, and the last 50 where your shells worked. As you type, the best match comes first. A session switches; a folder opens a session there, named after it, or switches to the session opened there already. `window.switch-session` switches to a session by its `name`, for a key of your own.
- Layouts: Window › Sessions › Save Session as Layout… writes the session's windows, tabs, splits and folders to `~/.config/lokyr/layouts/<name>.toml`, and the switcher lists the layouts, each opening as a new session with new shells. Add a `command` to a pane in the file, and its shell runs it as it starts. A layout that doesn't read tells its file and line in a notice. `window.open-layout` opens a layout by its `name`, for a key of your own.
- The plugin API reads and switches sessions, groups of windows of which the active one's show: `cx.sessions` reads them, in the order of their use, `cx.new_session` makes one of a name and switches to it, its first window in a folder, and `cx.switch_session` switches to another, of `workspace-write`; the event `session-changed` tells each change. A session tells the folder that it was opened in, `folder`, and `cx.session_folders`, both of `process-read`, reads the folders and the layouts that the sessions' switcher lists.
- Shell › Broadcast Input sends what you type into the pane with the keyboard to every pane of its tab, ⌥⌘I, or of the window, ⇧⌥⌘I, too: your keys, an input method's text and your pastes and drops, each as its own program asks, a paste of several lines asking once for all. A red ring marks each pane that takes it, of the theme's color `broadcast.ring`, and a megaphone marks its tab; a pane's context menu leaves it out with Leave Broadcast and takes it back with Join Broadcast. A popup, and the panes that a zoom hides, take none of it, and what you type into a popup goes to it alone. Your keys bound to `pane.send-text` reach every pane too.
- Floating panes: Shell › New Floating Pane, ⇧⌥⌘F, opens a pane over the tab's panes, in a box with its title, which you move by its title, resize by its edges and corners, and close by the × at its title's right; Show or Hide Floating Panes, ⌥⌘F, hides a tab's floating panes together and shows them again. A pane's context menu floats a pane of the splits, Float Pane, and moves a floating one back, Move Pane into Splits. ⌘W closes the pane you're in, not the tab, while the tab has floating panes, hidden ones too. They come back with their tab when your windows open again. The plugin API reads a tab's floating panes, `cx.floating_panes`.
- Popups: bind a key to `pane.popup` with a `command`, such as `lazygit`, which your login shell runs in a floating pane in the middle of the tab, in the folder of the pane you were in or the one that `folder` names, of the `width` and `height` you give. It closes when the command exits with 0 or you interrupt it; when the command fails, it stays open with a line of how it ended until you press a key. It shows on its own, the tab's floating panes that you hid staying hidden, and stays over its tab, closing with it.
- The plugin API opens popups, `cx.open_popup`, of a command, a folder and shares of the tab, which take `workspace-write` and `pty-write`, and tells a plugin as its popup closes, `popup-closed`, of its command's status.
- The plugin API broadcasts a window's typed input: `cx.set_broadcast` sends the keys, the input method's text and the pastes typed into the pane with the keyboard to every pane of its tab or of the window too, each as its own program asks, `cx.set_pane_broadcast` leaves a pane out, both of `workspace-write` and `pty-write`, and `cx.broadcast` reads it, its changes told by the event `broadcast-changed`. `cx.paste_broadcast` pastes as you do, into the panes that the window broadcasts to, asking once for all; `cx.send_text_broadcast` sends text to them as keys would.
- With `[app] restore-scrollback = true`, the panes that open again with your windows show what they showed as you quit: their scrollback, its colors and links, and the commands that your shell marked, whose gutter marks, blocks and jumps work as before, up to the prompt where you typed, then a line that tells when it was kept, then a new shell. Lokyr keeps all that a pane held within its `[scrollback] limit`, in a file of each pane that only your account can read, removed once the pane shows it again. It's off by default, as what the panes showed may hold what you wouldn't keep.

### Changed

- When a pane's program ends with an error, the line that the pane shows says that a key closes the pane, rather than the window: in a tab of several panes, the key closes the pane alone.
- In the settings window, a key's More info and Docs links line up with its description above them, as a link shows no box.
- The settings window's sidebar lists Lokyr's own sections first, then, after a line, those of the plugins that you installed.
- The Shell menu gathers the splits into a Split submenu and the panes' other commands, such as Select Next Pane and Zoom Pane, into a Pane submenu, and sets the tab groups' commands, such as New Group with Tab, apart from the tabs' with a line.
- In the settings window, a key at its default shows no Reset link, rather than a dimmed one, and the Theme Editor's Reset shows under a color's field once you change the color.

### Fixed

- Quitting with more than 100 windows or 256 panes no longer loses every window at the next start: Lokyr keeps those of the session that shows first, up to that many, and a notice tells how many it left out.

### Security

- A plugin that runs Lokyr's own commands needs the capabilities of what they do: `workspace-write` to open, close, move or select windows, tabs and panes or to quit, `pane-view` for a tab's or a window's title, `open` for what opens in another app, and what the find bar and the copy mode read and draw; the commands of the system and the integrations, such as Make Lokyr the Default Terminal, run of `user-commands` alone. A plugin could run them of none before.

## [1.4.0] - 2026-11-22

### Added

- Shortcuts drawn as key caps, as ⇧ ⌘ N, in the Keys page and the command palette; callouts, tinted boxes of a level's icon, of a config file that does not read, a value refused and a plugin's failure; tags of the Plugins page's Active, Disabled and Replaced; and an empty state of a search that finds nothing, in the Settings and Keys pages and the plugins' registry. Plugins draw key caps of `kind = "keys"` or a button's `keycaps`, and themes color them of `keycap.bg`, `keycap.fg` and `callout.info`, `.success`, `.warning` and `.error`'s `bg` and `fg`.
- Group boxes, as macOS 27's forms: the Settings page's keys and the Keys page's bindings, and the Plugins page's lists, show in rounded groups of a faint fill and a hairline between each two rows, as System Settings groups its rows. Plugins draw one of `kind = "group"`, and themes color it of `group.bg` and `group.separator`.
- Search fields, as macOS 27's: the Settings page's search, the Keys page's and the Theme Editor's filters, the Plugins page's registry field and the command palette are capsules of a magnifying glass at their left and, while they hold text, a button at their right that empties them; Escape empties them first, but in the palette, which it closes. The find bar takes their glyphs, within a box of rounded corners: the magnifying glass that lists your recent searches, and the same button. Plugins draw one of a field's `search = true`, and the icons `magnifying-glass` and `clear-circle`.
- Pop-up buttons, as macOS 27's: a plugin draws one of `kind = "pop-up"`, of its `choices`, the one `chosen`, and a `placeholder` of none, its text beside a pair of chevrons; a click, or Space, Return or an arrow key while it has the focus, opens macOS's own menu over it, the choice in force ticked over its text, which tells a `highlight` of the choice under the pointer or the arrow keys and a `select` of the choice made. VoiceOver reads it as a pop-up button of its value.
- Checkboxes and groups of radio buttons, as macOS 27's: a plugin draws a checkbox of `kind = "checkbox"`, which tells a `toggle` as a switch does, its check a bold line of round ends, and `mixed = true` of a dash, neither on nor off, as a checkbox over others of which some are on; and a group of one choice of `kind = "radios"`, of its options down a column or across a row, which a click or the arrow keys choose, telling a `select`; VoiceOver reads them as a check box, mixed too, and a radio group. Themes color them of `check.off.bg`, `check.on.bg`, `check.mark`, and `check.off.pressed.bg` and `check.on.pressed.bg` of a checkbox pressed.
- Default and destructive buttons: a dialog's main action, such as the Keys page's Add, is filled with the accent and Return presses it wherever the focus is, but in a field or a list; an action that removes something, such as the Plugins page's Remove, has a red label. Plugins draw them of a button's `variant`, and themes color them of `button.default.bg`, `button.default.pressed.bg`, `button.default.fg` and `button.destructive.fg`.
- A plugin can stand in for another that shows in the same place, of its manifest's `replaces`, such as a tab bar of its own in place of Lokyr's: Lokyr turns the other off while it runs, and on again as it is turned off or removed, writing nothing to your config. A plugin that you install asks for it with its other capabilities, the Plugins page shows the other as Replaced by it, `sleip list` tells it, and `sleip add` refuses plugins that would replace each other. Nothing replaces the Plugins page itself.
- Blocks, off by default, which `[plugins.blocks] enabled = true` or the Plugins page turns on: each command that your shell marks, with its output, is a block. While you scroll through a long output, the block's prompt rows, its prompt and its command line as your shell drew them, stay pinned at the pane's top, and a click on them goes to the command's prompt. `[plugins.blocks] header = "pill"` shows the command line in a pill instead, as the command header showed it, with an arrow beside it to the block's end, the output's last row at the pane's bottom, or the screen for a command that still runs. Blocks takes the place of the command header, which comes back when you turn Blocks off, and has the same keys, in `[plugins.blocks]`; keys left in `[plugins.command-header]` apply only while Blocks is off, so move them to `[plugins.blocks]` to keep the header's look; the settings window notes it above a replaced plugin's keys, naming the plugin that replaces it.
- Right-click a block and open its Block submenu to copy its command line, Copy Command, its output, Copy Command Output, or both, Copy Command and Output, or to select its output, Select Command Output, or the whole block, Select Block, from its prompt to its output's end. They are in the Edit menu and the command palette too, where they take the last command. A right-click on the block's prompt rows pinned at the pane's top, or on its pill, opens a menu of the block's actions alone.
- Right-click a block and choose Block › Block Details to see its command line, its exit status, when it started, how long it ran and the folder where it ran, each copied by a click. Edit › Block Details shows the last command that started, which tells Running until it ends.
- Select a block with the keyboard: ⌘↑ selects the last block, tinted, ↑ and ↓ move to the block before or after, the view following, ⌘C copies its command line and output unless text is selected, and Escape, a key typed or a click ends the selection. When you have scrolled up, ⌘↑ and ⌘↓ jump to the prompt above or below the view's top and select its block. The Edit menu's block commands act on the selected block. Themes color the outline of `blocks.selected`.
- A thin line divides each command's block from the one before, and the gutter's bar of each command runs along its whole block while Blocks runs; `[plugins.blocks] dividers` turns the line off, and `failed-tint` tints a failed block's rows too. Themes color them of `blocks.divider` and `blocks.failed`, in a `[blocks]` section that the plugin's own tokens share, and of `blocks.selected` for the block that the keyboard selects; the Theme Editor shows them in its terminal's preview.
- Click a block to select it: its rows are tinted across the pane, as when ⌘↑ selects it, and the block's actions, such as ⌘C, act on it; a click at the prompt where you type, a drag that selects text, or a key ends the selection; a click in a command that still runs, such as a remote shell, selects none. Themes color it with `blocks.selected.bg`.
- Right-click a block and choose Run Command Again to type its command line at the shell's prompt and run it, while the command line is empty; otherwise a notice tells why nothing ran, such as a command that still runs or text that you typed.
- `[plugins.blocks] spacing = true` puts a blank row before each prompt that follows a command, as room between the blocks, the line between them through its middle and a selected or failed block's tint reaching it; Lokyr puts the row there itself, in any shell that marks its prompts, none before the first prompt, after an empty command line or at the top of a cleared pane.
- Smooth scrolling, off by default, which `[window] smooth-scroll = true` turns on: the text follows your fingers on a trackpad or a Magic Mouse pixel by pixel, at every refresh of the display and at an even pace however the trackpad's events fall, and keeps gliding as you lift them, a mouse wheel's step glides over its rows, and the scroll bar's knob moves the text by pixels as you drag it, a click on its track gliding there; a click, a selection and a ⌘-click take the text where you see it, halfway through a row too. The keys still scroll by whole rows, a program that takes the wheel, such as `less` or vim, still gets whole steps, ⇧ scrolling the scrollback by pixels anyway, and the text stops at the scrollback's top and at the screen, with no bounce.

- The plugin API reads a command by its id, `cx.shell_command`, and the command whose block holds a row, `cx.command_at`, of `history-read`.
- The plugin API tells a command's start and end times, `started` and `ended`, and the folder where it started, `folder`, of its machine, `host`, where it is another one, the folder to a plugin of `process-read` alone; and the system's time and the local time zone's offset from UTC, `cx.now`, of no capability.
- A bundled plugin's section of the Settings page starts with an Enabled switch, which turns the plugin on or off as the Plugins page does; while the plugin is off, such as Blocks by default, its settings are dimmed and their controls disabled, and they apply once you turn it on.
- The plugin API disables a text field, `disabled` of a field: dimmed, it takes neither a click, the focus nor a value.
- The status bar lays its plugins' views out on three sides, `start`, `center` and `end`, each at its own width rather than an equal share of the bar, over a band across the whole window that themes color of `status-bar.bg`, the tab bar's color by default: a plugin's manifest names its side in `[contributes.status-bar] side`, and the plugin API moves it, `cx.set_status_bar_side`, of no capability. Plugins draw the icon `git-branch`.
- The plugin API writes a temporary text file of the plugin's own, `cx.temp_file`, of no capability, readable by your account alone, in a folder that Lokyr empties as it quits and as it starts, marked as downloaded, so that macOS asks before it opens as a program, its path the answer, as an editor opens it; and reads the branch of a folder's git repository, `cx.git_branch`, of `process-read`, without running git.
- The plugin API reads the cells of a range of rows by their numbers, `cx.row_cells`, of `terminal-read`, as an image draws them, such as a command's block's rows.
- A Luau plugin's tests give the pane the commands that its shell marked, `host.set_commands`, tell what the plugin's calls read, `host.reads`, and cut its reads of rows short, as a resize does, `host.cut_reads`.
- The plugin API tells a plugin of `process-read` as a command that the shell marked starts and ends, `command-started` and `command-ended`, of no exit status, which `history-read` tells, as a folder's branch may change then.
- The plugin API tells of a right-click on a block's pinned prompt rows, the `prompt-rows-menu` event, of `pointer-read`, and a context menu's item of a command of a cell, of no arguments of its own, runs of the cell clicked.
- The plugin API draws the commands' blocks of every pane, `cx.set_block_looks`, of `pane-view`: the gutter's bars along them, their dividers, a failed block's tint, the block's prompt rows pinned at the view's top, `prompt_rows`, and a blank row before each prompt that follows a command, `spacing`.
- The plugin API selects a block of a pane, `cx.select_block`, of `pane-view`, which the host tints and ends as a key is typed or the pane clicked, and reads it, `cx.selected_block`, of `history-read`; a binding's `when` takes `<namespace>.selected` while it lasts.
- The plugin API reads the command line that the shell edits at its prompt, `cx.edited_line`, of `terminal-read`, and runs a command line there, `cx.run_line`, of `pty-write`, while that line is empty.
- The plugin API tells a plain click on a pane's cell, the `click` event, of `pointer-read`: one click of no modifier that selects no text, as Blocks selects the block under it.
- The plugin API tells the folds that a pane's view shows, `folds` of `cx.viewport`, each in place of a command's output or of its whole block, from its first row to its last, so that the view shows the rows past its own count too.
- The plugin API 0.1.6 draws a switch, a view node of `kind = "switch"`, as macOS's, of two sizes, which tells its plugin a `toggle` as a toggle does; a theme colors it of `switch.off.bg`, `switch.on.bg`, `switch.knob.bg` and `switch.knob.shadow`, which the Theme Editor lists under Toggles and shows in its panel's preview.

### Changed

- The pane's context menu is shorter: Split Right, Left, Down and Up, Move Pane to New Tab, Move Pane to New Window and Close Pane are in its Pane submenu.
- Lokyr's controls take macOS 27's sizes: buttons, toggles, fields and segmented controls are 24 points high, as macOS's regular controls, with rounder corners; a disabled control dims whole, its box too; the highlight under the pointer is fainter. The plugin API gives each control a size, large, regular, small or mini, 28, 24, 20 or 16 points high, of smaller text at small and mini, and a switch's sizes are macOS's.
- The Settings page shows each on-or-off key as a switch, as macOS's, in place of an On or Off button: its knob slides across as you click it, at once where Reduce motion is on, and VoiceOver reads it as a switch of the key's name.
- The Settings page's menus of values, such as a key's few values, a font's family and style, and a plugin's color, are pop-up buttons, as macOS's: the menu opens over the button, the value in force ticked over its text, and a font's family or style still shows in the panes as its item rests highlighted.

### Fixed

- A Luau plugin that hands back an empty list that Lokyr gave it, such as a setting's value of `[]`, hands back a list, no longer an empty map.
- Show Hints labels the links and paths of a long line of no spaces, such as a minified JSON wrapped over more rows than the pane shows, where it labelled none.
- A text field that has the keyboard, such as the find bar's, the command palette's or the settings window's, leaves Option-Command and an arrow, as the move between panes, and Shift-Command-C, Copy Mode, to Lokyr, where it took them as its own.
- In zsh, with a plugin that switches the history list as you type, such as Oh My Zsh's per-directory-history together with `share_history`, the shell integration reports each command's line again, so that the command's header leaves the right prompt out.
- A plugin that starts while a pane's view stays still, such as the command header when you turn Blocks off, sees the view at once, rather than at the next scroll or output.
- A program that prints the shell's mark of a command's start while a command runs, such as `cat` of a file that holds one, no longer replaces the command line that the command's header shows, nor moves the command's marks.

## [1.3.0] - 2026-11-18

### Added

- The settings link the documentation's page of a key's topic beside its More info, such as shell integration's, which tells how to add it by hand to macOS's own bash or to a shell that you start from another one.
- A program that tells its status of OSC 7501, the Program Status Protocol, as Claude Code and Codex do, shows it exactly on its tab, whether `[agents] programs` lists it or not: at work, of its progress in the tab's ring; waiting for you, of what it asks for, a permission, an answer or a login, and of its message in the tab's tooltip; done, or failed of a red mark, until you look at its tab or type into its pane; idle, of no mark. Its output, its quiet and its bell no longer guess its state while it tells it, until it leaves the foreground; Lokyr answers the protocol's query, `OSC 7501 ; ?`, as such programs ask before they tell anything.
- The plugin API 0.1.5 reads what an agent that waits asks for, the `kind` of each agent of `cx.agents`, of a program that tells it.
- A program's status of its session, as OSC 21337 tells it and Codex sends it: its tab shows a dot of its color, unless an agent's mark, and its text and detail in its tooltip; it goes as the program exits.
- Desktop notifications of OSC 99, as programs send them: their title and body, in parts or in base64, shown once their last part comes, as those of OSC 9 and 777; Lokyr answers the protocol's query, as programs ask before they send one. Their icons and buttons are not shown.
- The plugin API reads the status that a program tells of its session, `status` of a tab, of its text, its colors and its detail.
- A click in the command line moves the shell's cursor there, as in a text field, in zsh, bash and fish of Lokyr's shell integration, and in any shell that announces it, as Nushell: Lokyr hands the click to the shell, or sends the arrow keys to the clicked character; a drag still selects, and a click on the prompt, or past the command's end, moves it no further than the end.
- Backspace, Delete or a typed character over a selection of the command line takes its place, in those shells, as in a text field; `[cursor] click-to-move` turns both off.
- ⌃Tab shows the tab you used before. Press Tab again while you hold Control to go further back; the tab that shows when you release Control becomes the most recent. ⌃⇧Tab goes the other way. Set `[plugins.tabs] control-tab = "order"` to step through the bar's order instead.
- The plugin API reads a window's tabs in the order they were used, `cx.recent_tabs`.
- Pinned tabs: right-click a tab and choose Pin Tab, or run `tabs.toggle-pin`. A pinned tab stays at the start of the bar, narrow, with a pin and its most urgent mark, its full title in its tooltip with what an agent asked for or the status that a program tells. ⌘W doesn't close it, nor does Close Other Tabs, but ⌘W still closes one of its panes when it has several. Restored windows keep their pinned tabs.
- The plugin API pins and unpins tabs, `cx.set_tab_pinned`, and tells whether a tab is pinned, `pinned` of a tab.
- Hints: press ⇧⌘E, or choose View › Show Hints, to label every URL, path, path with its line, git hash and IP address on the screen with a letter or two, then type a label to open it as a ⌘-click would, a path at its line in your editor. A capital copies it; Tab switches what a pick does between open, copy, type at the prompt and select. Your own patterns, as a ticket's number to its page, join them in `[plugins.links] hints`, each opening an `http`, `https`, `mailto` or `file` URL, or a path, which the settings window's Links section adds, changes, renames and removes too, under Hints, each a table of its own in your config file, and `[plugins.links] alphabet` sets the labels' letters; themes color the labels with `hints.label.bg` and `hints.label.fg`.
- Tab groups: right-click a tab and choose New Group with Tab, which asks for its name, to gather tabs under a name and a color. The group shows as a pill before its tabs, which take a tint of its color; click the pill to fold the group behind it, and right-click it to rename the group, change its color or ungroup it. Drag a tab right after a group's pill, between two of its tabs or after its last to put it in, and elsewhere to take it out; a tab's context menu also adds it to a group or takes it out. Restored windows keep their groups. The Shell menu and the command palette have them too, for the tab you're on: `tabs.new-group`, `tabs.add-to-group`, `tabs.remove-from-group`, `tabs.rename-group`, `tabs.set-group-color`, `tabs.fold-group` and `tabs.ungroup`, which you can bind to keys.
- The plugin API groups a window's tabs: `cx.new_group` makes a group of tabs, of a name and a color, its tabs next to one another; `cx.add_to_group`, `cx.remove_from_group`, `cx.rename_group`, `cx.set_group_color`, `cx.fold_group` and `cx.ungroup` change it; `cx.groups` reads a window's groups, `group` of a tab tells its group, and the event `group-changed` tells each change. A tab moved between two tabs of a group joins it, one moved out of it leaves it, and restored windows keep their groups.
- A plugin's decoration takes a label of one to three letters or digits, `label` of its look, which Lokyr draws over the decoration's first cells in the accent's colors, as hints' letters.
- Show or hide the quick terminal from any app with a double tap of a modifier: set `[plugins.quick-terminal] double-tap` to `"ctrl"`, `"alt"`, `"cmd"` or `"shift"`, then press that key twice quickly, alone. A key or a click while it is held, or between the taps, doesn't count, so Control-C twice is no double tap. macOS asks you to allow Lokyr in System Settings › Privacy & Security › Input Monitoring the first time; Lokyr reads the modifiers alone, never what you type.
- The plugin API hears the double tap of a modifier from any app, `cx.watch_double_tap`, of `global-hotkey`, and its event `double-tapped`, to the plugin alone.
- Press ⌘U, or choose View › Use Transparency, to show a translucent window opaque while you read, and again to see through it once more. Each window keeps its own choice, and your config's opacity and blur stay as they are; changing them in the config shows them in every window.
- Reopen a tab you just closed: Shell › Reopen Closed Tab, ⇧⌘T, brings back the tab you closed last, at its place, as you left it. For 10 seconds after you close a tab, its programs keep running and their output is read; then it closes for good. Set the time with `[plugins.tabs] reopen-seconds`, or `0` to close tabs at once. A tab whose program ends, the last tab of a window and a window you close don't wait, nor a tab you close while a program other than a shell runs there, as closing it ends the program. At most 16 closed tabs wait; closing another closes the oldest for good.
- The plugin API keeps a closed tab to give back, `keep` of `cx.close_tab`, 16 at most, and gives it back, `cx.reopen_tab`.
- The text fields have a context menu of Cut, Copy, Paste and Select All, each dimmed where it does nothing, and take macOS's Control-T, which swaps the characters around the caret, Control-P and Control-N, and Control-Y, which types back what Control-K took.

### Changed

- The settings window's sidebar is wider, and its search field and its sections line up at the same distance from its edges, on both sides.
- The scroll indicator of a list or a scrolling area, such as the settings window's sidebar or the command palette, shows while you scroll it and fades a moment after, like macOS's scroll bars, or stays when System Settings shows scroll bars always.
- ⌃Tab and ⌃⇧Tab follow the order you used the tabs in, not the bar's order. ⇧⌘] and ⇧⌘[ still follow the bar.
- An agent's notification tells the message that it told, as "claude: Claude needs your permission to use Bash", or, of none, what it asks for while it waits, as "codex asks for your permission".

### Fixed

- The command's header across a pane's top stays within the pane: a long command is cut at its end of an ellipsis, past `[plugins.command-header] max-length`'s characters, 80 by default, and wherever the pane is narrower, its tooltip and what VoiceOver reads keeping it whole.
- The text fields, such as the settings window's, its search and the find bar's, take their editing keys before Lokyr's shortcuts: Shift-Command-← selects to the field's start rather than move the tab, and Command-↑ moves the caret rather than jump to the previous prompt.
- A command's mark in the gutter shows on its prompt's first line of text, not on the empty line that some prompt themes print before the prompt.
- A tab's context menu no longer runs the item that the pointer moves over, such as Rename Tab…: it waits for you to click an item.
- The cursor no longer shows, as it blinks, the character of another cell, as a few moves at once, of a click in the command line or of quick output, find its drawing busy: it stays where it was drawn until its next frame draws it in its new cell.
- A plugin whose command fails while you answer its earlier question can ask you again, rather than being refused every question until Lokyr starts again.

## [1.2.0] - 2026-11-16

### Added

- The Themes page's Editor, in the settings window, shows every color of the theme in force, or of the one that a card's Edit or its menu of the themes chooses, by groups, of its value and where it comes from, its file's line, a theme of no file or its rule, lit as a saved file changes it: a button opens its line in your editor or copies it; beside them, in the colors of the theme shown, which your terminals take only if they use it, a window of the theme, its tab bar, its scroll bar, a second pane and a terminal of every combination that it colors, drawn as the panes draw, and a plugin's panel of real controls, fields, toggles, a segmented control, a list, progresses and buttons, which take the pointer; a click on a part of them marks the tokens that it takes in the list.
- The Theme Editor edits your themes of Lokyr's format: a click on a color's row opens a field of its value as the file writes it, a color, or for an interface color an expression of other colors, as `accent / 40%`, written as you pause, press Return or leave the field, and shown at once; a value whose colors do not resolve is told under the field and not written, and Reset puts a color back as it was when the Editor showed the theme; the file keeps its comments and its order. A click on a color's swatch opens the system's color panel of its color, its opacity too for an interface color: the color shows at once as you move in it, the screen's eyedropper too, and is written into the file once the panel rests. A link at the foot of its colors opens the guide for theme authors.
- On the Themes page, a click on a theme of the appearance not in force, or its card's Use, asks whether to use it for its appearance alone or for both, a light theme for the dark appearance too.
- In the Theme Editor, a theme of the collection or a built-in one shows a lock beside its name, which makes a copy of it in your themes folder, its name asked, and shows the copy; an `.itermcolors` theme asks first whether to convert it to Lokyr's format, of the same name, the other appearance's theme of the same file too, its file moved to the Trash, from which you can put it back.
- The plugin API 0.1.4 reads every token of a theme as it resolves, each of its color and its origin, a file's path to Lokyr's own plugins alone and its name to the others, `cx.theme_tokens`, and tells a change of the theme in force, `theme-changed`; its read of the themes tells each one's format, `lokyr` or `itermcolors`; Lokyr's own plugins copy a theme, `cx.copy_theme`, make a new one, `cx.new_theme`, and convert an `.itermcolors` one, `cx.convert_theme`, each once its question is answered, and write a theme's colors, `cx.set_theme_value`, or show them before, `cx.preview_theme_value`; a plugin shows the system's color panel, `cx.show_color_panel`, of no capability, which one of Lokyr's own plugins keeps from the others while it shows it and which closes as its plugin stops, and hears its colors, `color-picked`; a plugin asks a question of buttons, `cx.ask_choice`, its answer `chosen`; `cx.set_theme` names a theme of either appearance; each color that the read of a theme gives tells its value as the theme gives it; a view's node, `themed`, draws its children in a theme of a name, whatever the window's theme.
- An HDR cursor, brighter than white on a display of extended dynamic range, as the MacBook Pro's: `[cursor] hdr` and `hdr-brightness`, from 1 to 4 times white; off by default, as the display then takes more power while the cursor shows.
- The cursor guide, a band across the cursor's row under the text, as iTerm2's: View › Show Cursor Guide, ⌥⌘;, or `[cursor] guide`; its color the theme's `cursor.guide`, or an `.itermcolors` file's Cursor Guide Color.
- `[text] faint-opacity`, from 0.1 to 1, 0.5 by default, the opacity of the dim text that programs write over its background, its underlines too.
- A theme's color can be an expression of other colors, as `accent / 40%`, `mix(background, foreground, 8%)` or `contrasting(list.selection.bg)`, which follows them as they change, as the authors' guide tells.
- New… on the Themes page makes a new theme of Lokyr's own light or dark values, as the page shows, every key written, the terminal's optional ones as comments of their defaults and the interface colors that it leaves to their rules as comments of the rules, so that the file shows every color: Lokyr asks its name, "New Dark Theme" first, writes it into the themes folder, uses it and shows it in the Theme Editor.
- View › Import Themes…, and Import… on the Themes page, beside Show in Finder, which opens the themes folder, imports `.itermcolors` and `.toml` themes, several chosen at once in the system's open panel: each is copied into the themes folder as it is, one question asking whether to replace those of a name there already; then one alert tells the themes imported, by their names, and the files that were not, as one that holds no theme.
- View › New Theme from Current… makes a new theme of every color of the theme in force, the interface colors that it leaves to their rules as comments of the rules: Lokyr asks its name, writes it into the themes folder, uses it and opens it in your editor; a theme's card on the Themes page has Use, Edit and Duplicate… in its context menu, Duplicate… making a copy of it, its name asked, used and its card chosen.
- The settings window's Keys page has a field at its top that filters its shortcuts as you type, by their commands' titles or names, their keys, as ⌘K or `cmd+k`, or their contexts.
- Window › Cycle Through Windows, ⌘`, brings forward your next window, the settings window too, and ⇧⌘` the previous one, of the key left of 1 by its place, as macOS's: ⌘\ on the Italian layout.

### Changed

- The settings window has a theme of its own, Lokyr Light in the light appearance and Lokyr Dark in the dark one, whatever theme your terminals use: a theme being edited no longer changes the page that edits it.
- A plugin's question names the plugin in its alert, unless it is one of Lokyr's own; its message and its detail are bounded, 256 and 1024 characters, of no character that hides or turns the text around them, and a plugin asks one question at a time, the next once the last is answered.
- A theme that extends Lokyr Light or Lokyr Dark and gives its own accent, text or background colors their interface colors that follow those, as the focus ring, the selected rows, a field's focus, the toggles and the cursor guide, of its own, where it kept Lokyr's before.
- What a theme colors nothing with no longer refuses it: a token's value that does not read, a name of no color, tokens that name each other and a token's name that Lokyr does not know are told in the card, of their line, the rest of the theme in force.
- A theme's interface colors follow the colors that it gives: a theme's `accent` colors the focus ring, a field's focus, the selected rows, the toggles, the chosen segments, the progress and the gutter of running commands too, and its text the fainter texts and the lines made of it, unless it gives them too; a theme of the terminal's colors alone looks as it did.
- The settings window's Keys are a page of their own, a tab between Settings and Themes, no longer a part of the Settings page's sidebar, whose search no longer lists the shortcuts.
- The settings window's pages draw anew faster, the Keys page above all, as the plugins' texts are read once a language rather than at each title and message; Lokyr starts a little sooner too.

### Fixed

- A block cursor on the cursor guide's row keeps its own color, rather than turning black as the band's color, of no opacity, read as too near it.
- A saved theme that changes the interface's colors alone, as its accent, colors the tab bar, the panels and the settings window at once, not once another theme was chosen and this one again; and the Themes page's preview of a theme in force follows its file as you save it.
- The settings' Keys page no longer lists ⌘W's Close Window, which Close Tab hides while the tabs run, nor a default that your config's binding of the same keys replaces, written another way, as `cmd+}` for ⇧⌘]; a new binding's shortcut tells the binding that runs it now, the last of its keys, and a binding that would do what its shortcut already does is none to add.
- `sleip check`, and the registry's checks, refuse a plugin's config schema larger than 64 KiB, the most that Lokyr reads of one; a schema of objects of nested defaults holds each default once.
- A part of a plugin's view no longer slides on its own as a part around it starts or stops sliding, as a dragged tab's close button did.
- A resize no longer clears a running command's output of a shell whose prompt marks its start alone: its prompt clears as the shell draws it again only where the shell tells its input or its commands too.
- The keyboard and a zoom stay on one pane: a pane that takes the keyboard, as Go to Next Agent or a notification's click brings it forward, ends its tab's zoom of another, and a pane zoomed takes the keyboard.
- A right click on a word, or ⌘ over it, no longer waits on a volume that does not answer, as a network's: a path there shows no link's underline, and a ⌘-click still opens it.
- A ⌘-click on a path of a volume that does not answer, as a network's, no longer holds Lokyr: the path resolves on a thread of its own, and opens as it answers.
- A binding of a character that the US layout types with Shift, as `cmd+}`, is its key with Shift, ⇧⌘], the same keys as `cmd+shift+]`: it runs as they are pressed, takes the place of a default of them, and `"cmd+}" = false` takes that default away.
- Two entries of `[keys]` of the same keys written two ways, as `opt+x` and `alt+x`, or `cmd++` and `cmd+shift+=`, read, the later of the file holding, and the notice's card tells them, where the whole config was refused.

## [1.1.0] - 2026-11-14

### Added

- A settings window, "Settings", of its own, which Lokyr › Open Settings Window opens, as does the command palette, or brings forward where it is open: its pages as tabs across the top, the page chosen below them; ⌘W, or Shell › Close Tab, closes it, no terminal's tab goes into it, and it shows none of the bars, buttons, tips, notices and panels of the terminals' windows, and stays opaque whatever `[window] background-opacity` says.
- A plugin's config schema may hold annotations of `x-`, as the text of a guide, which Lokyr checks no value against.
- `sleip check` checks a plugin's config schema as Lokyr reads it, at its line: a key twice in one object, which Lokyr now refuses, or the key `enabled`, which is Lokyr's.
- Themes color two more tokens of the interface, `text.success` and `text.warning`, the palette's green and yellow where a theme gives none.
- The settings window's Themes page shows every theme, the built-in ones, the collection's and yours, of a sidebar of the appearances, Dark and Light, each a card of a preview of its colors, a sample terminal that Lokyr draws, and its name, the theme in force marked: a click uses it for its appearance in your config's `[theme]`. The themes are read off the main thread, a progress showing meanwhile and each preview a placeholder until its colors come.
- Plugins' views show a theme's preview, a sample terminal in its colors that Lokyr draws, `theme-preview` of a theme's name; plugins hear `themes-changed` as the themes' list is read or changes, which Lokyr reads off its main thread, a read of the themes telling `loading` meanwhile.
- The settings window's first page, Settings, shows every key of the config and of the bundled plugins' sections, by section in a sidebar of an icon each, whose search field shows the sections and the keys that hold its words, of their names, what they do and their sections' titles, the bindings too by their keys or commands, each of what it does, its platforms where it does not apply everywhere, a More info link to its text in the config guide, and its value in force, and changes it: a toggle, a menu of the key's values, or a field, a number's stepped by the arrow keys, written as typing pauses, on Return and as it is left, writes the key into the config file, its comments kept, the Reset link taking it back to its default, and a value that the key does not take tells why; a list's values, as the agents' programs, are removed and added one by one; a font's family and style and a plugin's color are picked from menus of the system's fonts and the theme's colors, the terminal's family and styles showing in the panes as their items rest highlighted, by the arrows or the pointer, until the menu closes, a family chosen commenting out the config's styles that it lacks; its Keys part lists every binding of keys, Lokyr's defaults and your config's, by the categories of their commands, each of its command's title, arguments and context, whose keys a click lets you press anew, writing the new keys and `false` for a default's old ones, a shortcut that another binding takes told and taken by a second press, Remove taking a default away and Restore giving it back, a default whose keys other defaults share staying, and Add, a panel that records the shortcut that you press, ⌘ and the menus' shortcuts too, while the settings window is in front, and offers the commands by category, telling a shortcut that another binding takes, macOS's own shortcuts, as Quit's ⌘Q, staying as they are; and a config file that does not read shows its error, at its line, the page writing nothing until it reads.
- Lokyr › Plugins… opens the settings window at its Plugins page: every plugin, the installed ones and the bundled ones, with its state, active or disabled, and its capabilities, to disable or enable, or, of an installed one, to update or remove, without editing the config; and the registry's plugins, which a field filters as you type, each of its versions and capabilities, to install without restarting.
- View › Open Themes Folder, which the command palette runs too, opens the folder of your own themes in the Finder, making it first if it is not there, so that a theme's file can be dragged in.
- Plugins show a notice in Lokyr's notice card, as Lokyr tells a config that does not read, `cx.notify(text, level?, title?)`: of an icon and a color of its level, info, success, warning or error, of the plugin's title beside its name, or its name alone, under Lokyr's own notices, going by itself after 4 seconds, 8 of a warning or an error, unless the pointer rests on it.
- Plugins read a window's title as its titlebar shows it, `WindowInfo.title`, to draw it in the system's place; a plugin without the permission to read the processes reads its tab's title alone, of no folder nor program.

### Changed

- The config's texts have bounds: a name, as a font's family or a theme's, 256 characters at most, a path or an address 1024; a longer one is an error at its line, where it took any length before.

### Fixed

- Choosing in a font picker the family that the config names already, after previewing another, shows it again, where the family previewed stayed in the panes.
- A file of the themes' folder that is no regular file, as a pipe, or of more than 1 MiB, or an `.itermcolors` file whose property list nests or repeats its values past what a color preset holds, is refused as a theme that does not read, where it could hold Lokyr or make it quit.
- With the tab bar out of the titlebar, at the bottom, in a column or below a titled bar, and two tabs or more, the window's title stands centred, as with a single tab, and no longer lies over the plugins' buttons beside the window's buttons.
- A single tab's title in the titlebar is the window's title, the grid's size too, in the system title's look, bold, and dims as the window loses the focus, alike with one tab and with several.

## [1.0.0] - 2026-11-13

### Added

- AI agents on their tabs: a tab running Claude Code, Codex, Gemini CLI, Aider or another agent that `[agents] programs` lists shows whether the agent is working, waiting for you, or done with what you asked.
- A notification tells when an agent waits for you or is done while its window has no focus, and the Dock's icon counts the agents that wait, as `[agents] notify` and `dock-badge` say.
- An agent that waits for you tells what it asked in its tab's tooltip, as "Claude needs your permission to use Bash", and in a tab of several panes a ring goes round the pane that waits.
- Window › Go to Next Agent, ⌥⌘A, brings forward the next agent that waits for you, or is done, or works, across every window.
- Window › Show Agents…, ⇧⌥⌘A, lists the agents of every window in the palette, the most urgent first, each with what it asked or its tab, its state and how long it has been in it; Return brings it forward.
- Lokyr › Install Claude Code Integration… adds hooks to Claude Code's settings, asking of each of its configurations and keeping a copy of the file, so that Claude Code tells its tab exactly when it works, waits for you, is done, or stops on an error, a red mark of its own.
- Quick tips for the agents, Go to Next Agent, Show Agents and Claude Code's integration.
- The plugin API 0.1.2: a plugin lists the agents of every window and opens a file at a line in the editor, of the capabilities `process-read` and `open`.

- ⌘-click on a path's line, as `src/main.rs:42:7` that compilers, tests and AI agents print, opens the file at that line in the editor that `[links] editor` names: VS Code, Cursor, Windsurf, Zed, Sublime Text, TextMate or an address of your own.

- Edit › Copy Command Output, ⌥⇧⌘C, and Select Command Output, ⇧⌘A, copy or select the output of the last command, or, from the pane's context menu, of the command under the pointer, without its prompt and its command line.

- About Lokyr links to lokyr.dev, the project's site.
- Lokyr installs with Homebrew, `brew install --cask sephiroth74/tap/lokyr`, which links `lokyr` and `sleip` too and leaves the updates to Lokyr's own.
- Inline images: programs show pictures in the terminal, as `imgcat` sends them (iTerm2's protocol) and as `kitten icat`, `chafa`, `timg` and file managers' previews send them (kitty's graphics protocol, images sent in the output itself); the images scroll with their lines and stay within 64 MiB of memory.

### Changed

- The icon's variant that `[app] icon` chooses stays in the Dock after Lokyr quits, rather than going back to the default.
- A click on a notification, a program's, an agent's or a long command's, brings forward the pane that sent it, with its tab and its window, rather than the window alone.

### Fixed

- `sleip add` of a plugin no longer fails telling that another plugin has "one version" made for an older Lokyr when the other is kept at the version that `plugins.lock` holds: Sleip says so, and that `sleip update` of it takes a newer version.
- `sleip info` no longer counts a yanked version when it tells that this Lokyr takes none of a plugin's versions.
- `sleip dev` checks again a plugin saved while it was linking it.
- An agent that a shell starts with `exec` no longer misses its first request for you.
- A tab no longer keeps the title of a program that ended, as the remote shell's after you leave `ssh`: the title from before comes back, unless your shell sets its own at its prompt.

## [0.9.0] - 2026-11-12

### Added

- Plugins from the registry: `sleip search` lists the plugins on [pkg.lokyr.dev](https://pkg.lokyr.dev), each marked when it needs another version of Lokyr, `sleip info owner/name` tells one, and `sleip add owner/name` installs it, checked against the registry's signed index; `sleip update` takes the new versions. Lokyr loads a plugin as it is installed, without restarting.
- The first plugins: `sephiroth74/snap` makes an image of the terminal's text, of the selection or the screen, in a frame like a macOS window's, to copy or to save; `sephiroth74/awake` keeps the Mac awake from a button beside the window's buttons, always or while a tab runs a program; `sephiroth74/font-picker` chooses the terminal's font among the monospaced families, previewed as you move through them.
- `sleip publish` proposes a version of a plugin to the registry; a guide for plugin authors goes from `sleip new` to a published plugin, and a guide for theme authors tells every color of a theme.
- Notices as cards: an error or a warning comes down from the top right of the window in a card of two lines, whose buttons copy the whole message and close it; a failure goes by itself after a few seconds, unless the pointer rests on it.
- Quick tips: once a week at most, as Lokyr starts, a card at the window's bottom right tells a shortcut as your keymap binds it, or a feature that shows in no menu; More shows a long tip whole, Don't show again stops them, Help › Show a Tip shows one at once, and `[plugins.quick-tips] every` sets the days between two tips.
- Lokyr › Install Command Line Tools… links `lokyr` and `sleip` into `/usr/local/bin`, so that they run in any terminal.
- `[cursor] length`, from 0.1 to 1, the share of the cell that a bar or an underline cursor takes.

### Fixed

- Lokyr run from its disk image asks to be moved to Applications first, as its updates and its command line tools need.
- A tab shows its program running while any of its panes runs one.
- A plugin whose installed folder moved keeps running.
- A failed `sleip add` or `sleip update` leaves the installed plugins as they were.
- A `permissions.toml` that does not read keeps your answers, and its notice shows once.

### Security

- A file that a plugin saves through the save panel is marked as downloaded, as a browser's are, so that macOS checks it before it opens.

## [0.8.0] - 2026-11-09

### Added

- Plugins in Luau, each in a sandbox of its own, which reach only what you allowed them: the first time a plugin runs, Lokyr asks for the capabilities that it declares, and again for those that a new version adds; your answers are kept in `permissions.toml`, beside your config, and a plugin whose permission you take back there stops at once. A plugin that runs too long, takes too much memory or keeps failing is stopped, and Lokyr goes on.
- Sleip, the plugins' package manager, comes with Lokyr: `sleip add --path <folder>` or `sleip add --git <url> --tag <tag>` installs a plugin, `sleip update` takes its new version, `sleip remove` takes it away, and `sleip list` and `sleip doctor` tell what is installed and whether it is sound. Lokyr loads a plugin as it is installed or updated, without restarting.
- Writing a plugin: `sleip new owner/name` makes one that runs, with its test; `sleip check` checks its manifest, its translations and its code's types, `sleip test` runs its tests, and `sleip dev` loads it into Lokyr as you write it, again at each save.

### Changed

- The download grows from 9.0 MB to 14.7 MB, and the app from 16.5 MB to 35.3 MB, as it holds Sleip and Luau.

### Fixed

- With `quit-after-last-window-closed` on, the windows you had open come back at the next start.
- A window kept on a display that is no longer there opens on one that is, at a size that fits it.
- A script opened from the Finder runs with its own interpreter, as a Python or a Ruby script.
- Lokyr › Make Lokyr the Default Terminal follows another app taking the default while Lokyr runs.

### Security

- Lokyr asks before it runs a script that you downloaded.

## [0.7.0] - 2026-11-08

### Added

- Themes: about 280 themes of the iTerm2-Color-Schemes collection, a light one and a dark one in force, as `[theme]` names them, which follow macOS's appearance; View › Choose Theme… previews each as you move through them. Double-click an `.itermcolors` file, or drop it on Lokyr's icon in the Dock, to install it; your own themes go in `~/.config/lokyr/themes/`, and `minimum-contrast` keeps text readable on any of them.
- The command palette: ⇧⌘P finds any command by its name, and runs it.
- Shell integration for zsh, bash and fish, without touching your files: ⌘↑ and ⌘↓ jump between prompts, ⇧⌘↑ and ⇧⌘↓ by line; a bar beside each prompt tells whether its command succeeded; the command whose output you read stays at the pane's top as it scrolls; a notification tells when a command of 10 seconds or more ends while you look elsewhere, as `[notifications] long-command` says.
- Copy mode: ⇧⌘C moves a cursor through the screen and the scrollback with vi's keys; `v`, `V` and ⌃V select characters, lines or a block, and `y` copies.
- A scroll bar over each pane, as macOS shows its own, with the find bar's matches marked along it.
- Programs' progress, as build tools and Claude Code tell it, in a thin bar across the window's top, besides round its tab.
- Windows that open again as Lokyr starts, each where it was, with its tabs, splits and folders, as macOS's "Close windows when quitting an application" says, or as `[app] restore-windows` decides.
- New Lokyr Window Here and New Lokyr Tab Here on a folder in the Finder, and a folder dropped on Lokyr's icon in the Dock opens a window there.
- Lokyr › Make Lokyr the Default Terminal opens your `.command` scripts, `ssh://` links and man pages' links in Lokyr.
- Window › Float on Top keeps a window above the other apps'.
- A tab's color from its context menu, of macOS's colors.
- `[cursor] movement = "snappy"` slides the cursor to its new place.
- Editors such as Neovim and Helix learn whether the theme is light or dark, and follow its changes.
- Split Left and Split Up, Close Pane, Copy Link Address, New Window and New Tab at Folder, Search man Page Index, and Search the Web, of `[links] search-engine`, in the menus.

### Changed

- Translucent windows show the desktop through the tab bar too, with clean corners.
- The quick terminal's settings move from `[quick-terminal]` to `[plugins.quick-terminal]`: Lokyr tells you of an old `[quick-terminal]` section, and ignores it.
- ⇧⌘C starts the copy mode.

### Fixed

- The find bar keeps its matches through a resize and as the scrollback drops old lines, highlights wide characters whole, and follows text that a program rewrites in place.
- A find bar or the copy mode in a tab that you leave gives the keyboard back to the tab that you go to.
- The bell of a window whose tab bar sits in the titlebar marks the right tab.
- bash's integration works under `set -u`, and keeps its own `$_` and DEBUG trap.

## [0.5.1] - 2026-11-07

### Added

- Tabs: ⌘T opens a tab, ⌘1 to ⌘9 select one, ⇧⌘] and ⇧⌘[ the next and the previous. The tab bar sits in the titlebar by default, or at the bottom, or in a column on the left or the right, in three looks, `standard`, `unified` and `seamless`, as `[plugins.tabs]` says. Each tab shows its title, the keys that select it, its color and a close button, and tells what happens in it while you look elsewhere: new output, a bell, a program that runs, Secure Keyboard Entry, and a program's progress round its outline.
- Tabs with the mouse: a middle click closes a tab, a double click renames it, and its context menu renames it, closes it, or closes the others. Drag a tab to reorder it, to another window's bar, onto a pane, which it splits, or out of the window, into a window of its own; Escape puts it back.
- A single tab hides the bar, and the window shows its title and its marks in the titlebar.
- Split panes: ⌘D splits the pane to the right, ⇧⌘D down; ⌥⌘ and an arrow move to the pane beside, ⌘] and ⌘[ to the next and the previous; ⌃⌘ and an arrow resize, and ⇧⌘Return zooms a pane to the whole tab. Shell › Equalize Panes shares the room again, and a pane moves out to a tab or a window of its own. Drag a divider to resize, or double-click it to share half and half. `[plugins.splits]` sets how much the panes without the keyboard fade, shows each pane's title, and has the keyboard follow the pointer.
- Find: ⌘F opens a find bar at the top right of the pane, which searches the screen and the scrollback as you type, highlights every match that shows and counts them; Return and ⌘G go to the next match, ⇧Return and ⇧⌘G to the previous one. Its toggles match case, whole words and regular expressions, and its magnifying glass lists your recent searches.
- ⌥⌘1 to ⌥⌘9 bring a window forward, its number shown in its titlebar, which `[window] title-shortcut = false` hides.
- `[app] quit-after-last-window-closed = true` quits Lokyr as its last window closes.
- The default shortcuts are a plugin of their own, which `[plugins.keymap-macos] enabled = false` turns off, so that your `[keys]` bind every key.

### Changed

- ⌘W closes the tab, or its pane in a tab of several; ⇧⌘W closes the whole window.
- A program that follows the mouse keeps a drag in its pane until you release the button, wherever the pointer goes.
- Moving between panes tells their programs that they gained or lost the keyboard, and each tab shows the title of its pane that has the keyboard.

### Fixed

- The underline of a link under a still pointer, while you hold ⌘, goes as soon as its text changes or scrolls away.

## [0.5.0] - 2026-11-05

### Added

- Lokyr › About Lokyr shows the version and build, the copyright and license, and links to the source code and to the licenses of the software that Lokyr includes.
- `enabled = false` in a built-in plugin's section of the config, as `[plugins.links]` or `[plugins.core-actions]`, turns that plugin off as soon as you save the file, and `true` turns it on again; a wrong value of a plugin's key is told in the window at its line, and the rest of the config applies.

### Changed

- Resizing a window: the text follows the window's edge as you drag it, at the display's rate, 60 or 120 Hz, no longer stretched or held for seconds, and a prompt that the shell draws no longer flickers.
- When a built-in plugin stops on an error, a notice in the window tells it, and the rest of Lokyr goes on.

### Fixed

- VoiceOver follows the cursor when it moves without new output, as with the arrow keys at a shell's prompt.

## [0.4.0] - 2026-11-04

### Added

- VoiceOver reads the terminal's screen and follows its cursor as programs write.
- Edit › Emoji & Symbols, ⌃⌘Space, opens macOS's palette of emoji and symbols, and the character you choose goes to the program in the terminal.
- `[font] system-weight = true` draws the text as macOS draws its own, dark text on a light background thinner; off by default.
- When `[terminal] term` names a type that the Mac has no terminfo description of, Lokyr tells it in the window, and `lokyr +validate-config` tells it too.

### Changed

- The first window shows a refresh sooner, as it did before 0.3.0.
- Lokyr's log keeps its last lines when Lokyr quits or stops on an error, and starts a new file once it passes a megabyte during a session.

### Fixed

- A path written with escaped spaces, as `My\ File.txt`, is underlined again under ⌘, and a click opens it.
- A full disk, or an error writing the log, no longer ends Lokyr with every shell in its windows.
- When the config has an error, or names a font that is not installed, Lokyr no longer checks for updates against `[updates] check = false`.
- The notices of the licenses list only the software that Lokyr includes.

## [0.3.0] - 2026-11-02

### Added

- Links under ⌘: hold Command and move the pointer over a link, a web address, a file or a folder: Lokyr underlines it and shows the pointing hand, and a click opens it.
- Updates: Lokyr checks for a newer version once a day at most, and Lokyr › Check for Updates… checks at once; a new version shows with its notes, to install now or as Lokyr quits. `[updates] check = false` turns the daily check off.
- Lokyr comes as a disk image, signed and notarized by Apple.
- Lokyr writes what went wrong to its log, `~/Library/Logs/Lokyr/lokyr.log`, and Help › Report an Issue… opens a new issue with Lokyr's version and macOS's already written.
- The notices of the licenses of the software that Lokyr includes, in `Lokyr.app/Contents/Resources/licenses`.

### Fixed

- A `file:` link without a path no longer ends Lokyr as it opens.
- After output scrolls the window, the context menu's commands act on the text that was clicked, not on what came to its place.

## [0.2.0] - 2026-11-02

### Added

- The first numbered version, not distributed: the macOS app, a window of one pane, of Lokyr's own terminal core and Metal renderer, configured by `~/.config/lokyr/config.toml`.

[Unreleased]: https://github.com/sephiroth74/lokyr/compare/v1.10.1...HEAD
[1.10.1]: https://github.com/sephiroth74/lokyr/compare/v1.10.0...v1.10.1
[1.10.0]: https://github.com/sephiroth74/lokyr/compare/v1.9.1...v1.10.0
[1.9.1]: https://github.com/sephiroth74/lokyr/compare/v1.9.0...v1.9.1
[1.9.0]: https://github.com/sephiroth74/lokyr/compare/v1.8.1...v1.9.0
[1.8.1]: https://github.com/sephiroth74/lokyr/compare/v1.8.0...v1.8.1
[1.8.0]: https://github.com/sephiroth74/lokyr/compare/v1.7.1...v1.8.0
[1.7.1]: https://github.com/sephiroth74/lokyr/compare/v1.7.0...v1.7.1
[1.7.0]: https://github.com/sephiroth74/lokyr/compare/v1.6.2...v1.7.0
[1.6.2]: https://github.com/sephiroth74/lokyr/compare/v1.6.1...v1.6.2
[1.6.1]: https://github.com/sephiroth74/lokyr/compare/v1.6.0...v1.6.1
[1.6.0]: https://github.com/sephiroth74/lokyr/compare/v1.5.0...v1.6.0
[1.5.0]: https://github.com/sephiroth74/lokyr/compare/v1.4.0...v1.5.0
[1.4.0]: https://github.com/sephiroth74/lokyr/compare/v1.3.0...v1.4.0
[1.3.0]: https://github.com/sephiroth74/lokyr/compare/v1.2.0...v1.3.0
[1.2.0]: https://github.com/sephiroth74/lokyr/compare/v1.1.0...v1.2.0
[1.1.0]: https://github.com/sephiroth74/lokyr/compare/v1.0.0...v1.1.0
[1.0.0]: https://github.com/sephiroth74/lokyr/compare/v0.9.0...v1.0.0
[0.9.0]: https://github.com/sephiroth74/lokyr/compare/v0.8.0...v0.9.0
[0.8.0]: https://github.com/sephiroth74/lokyr/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/sephiroth74/lokyr/compare/v0.5.1...v0.7.0
[0.5.1]: https://github.com/sephiroth74/lokyr/compare/v0.5.0...v0.5.1
[0.5.0]: https://github.com/sephiroth74/lokyr/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/sephiroth74/lokyr/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/sephiroth74/lokyr/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/sephiroth74/lokyr/releases/tag/v0.2.0
