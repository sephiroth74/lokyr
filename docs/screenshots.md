# Screenshots

Lokyr on macOS, each window as it shows: floating panes and splits, tabs and a build's progress, the command palette, find, themes and the Theme Editor, plugins and inline images.

## Floating panes

A floating pane floats over a tab's splits as a card, with its program's icon, its title and its folder at the top: here lazygit in a popup over Rust source, a build and a system monitor. ⇧⌥⌘F opens one and ⌥⌘F shows or hides them; a popup runs one command in the middle of the tab and closes as it ends. [Floating panes and popups](floating-panes.md) tells more. · not released yet

<img src="images/screens/floating-panes-1224.webp" srcset="images/screens/floating-panes-1224.webp 1224w, images/screens/floating-panes-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window of three panes as cards, Rust source in nvim, a cargo build and a system monitor, each card's header showing its program's icon, its title and its folder, and a popup of lazygit over them, a card too, with its icon, its title and a close button at its top.">

## Splits as cards

Three panes as cards, each with its program's icon, its title and its folder at the top: Rust source in nvim, a cargo build, whose command shows in a pill once its line has scrolled away, and a system monitor. The card with the keyboard has the buttons that split, zoom and close it, and the others fade toward the gap between them. · not released yet

<img src="images/screens/splits-1224.webp" srcset="images/screens/splits-1224.webp 1224w, images/screens/splits-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window of three panes as cards: Rust source in nvim on the left, a cargo build at the top right and a system monitor below it, each card's header showing its program's icon, its title and its folder, the left one's with the buttons that split, zoom and close it.">

## Tabs and a build's progress

Tabs in the titlebar, each named by its folder and its program. A program that tells its progress, as cargo does, fills its tab's outline and a thin bar across the window; the tab whose program runs is marked by a ring, a tab of new output by a dot, and the command whose output you are reading shows at the pane's top.

<img src="images/screens/progress-1224.webp" srcset="images/screens/progress-1224.webp 1224w, images/screens/progress-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window of three tabs during a cargo build: the first tab's outline mostly drawn in blue, a blue bar under the titlebar, the command cargo build in a pill at the pane's top, and cargo's progress bar at the bottom.">

## The command palette

Every command, the plugins' too, in one list ranked as you type, each with its keys: ⇧⌘P opens it.

<img src="images/screens/command-palette-1224.webp" srcset="images/screens/command-palette-1224.webp 1224w, images/screens/command-palette-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window with the command palette open over a file listing, listing Show a Tip, Choose Theme, Copy Command Output, Choose Font and other commands with their shortcuts.">

## Find, and its filter

A pane's screen and scrollback searched as you type, every match highlighted and counted, with the options of case, whole words and regular expressions: ⌘F. The filter, the last toggle, shows only the lines that match, a blank line where it hides others.

<img src="images/screens/search-1224.webp" srcset="images/screens/search-1224.webp 1224w, images/screens/search-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window with the find bar at the top right searching for lokyr-, its filter on: the build's output shows only the lines that compile Lokyr's own crates, each match highlighted, twelve in all.">

## Find in All Tabs

Every pane of every window searched at once, the hidden tabs' too: ⇧⌘F. Each match names its tab, and Return goes to it.

<img src="images/screens/find-all-1224.webp" srcset="images/screens/find-all-1224.webp 1224w, images/screens/find-all-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window with Find in All Tabs open over a file, searching for error: five matching lines of two windows, each with its line's number and its tab's title.">

## Themes

htop in one of the 278 themes that come with Lokyr, the tab bar in the theme's own colours. Your own iTerm2 `.itermcolors` files work as they are.

<img src="images/screens/themes-1224.webp" srcset="images/screens/themes-1224.webp 1224w, images/screens/themes-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="htop running in a Lokyr window of a dark blue theme, its process list and meters in the theme's colours, two tabs in the titlebar.">

## The Theme Editor

Every color of a theme in one list, edited of the system's color panel or a field, with a preview of a terminal window and of a plugin's panel in the theme as you edit it: Settings › Themes › Editor.

<img src="images/screens/theme-editor-1224.webp" srcset="images/screens/theme-editor-1224.webp 1224w, images/screens/theme-editor-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="Lokyr's Settings window on its Themes page, in the dark appearance: the Theme Editor lists a green theme's colors with their values at the left, and previews a terminal window and a plugin's panel in it at the right.">

## Plugins from the registry

Plugins that anyone can write in Luau, installed from the registry with `sleip`, the command line that comes with Lokyr, and loaded at once, each of the capabilities that it asks for. [Plugins](plugins/README.md) tells more.

<img src="images/screens/plugins-1224.webp" srcset="images/screens/plugins-1224.webp 1224w, images/screens/plugins-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window of three tabs, one tab group named sleip: sleip search lists six plugins of the registry with their versions and descriptions, then sleip add installs open-in-editor and tells the capabilities that it asks for.">

## Inline images

Pictures in the terminal, of the [graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/) and of [OSC 1337's inline images](https://iterm2.com/documentation-images.html), as `chafa`, `imgcat` and file managers send them: here Lokyr's icon drawn by `chafa`.

<img src="images/screens/inline-images-1224.webp" srcset="images/screens/inline-images-1224.webp 1224w, images/screens/inline-images-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window showing Lokyr's icon drawn inline after the command chafa, then a file listing.">

## Previews in a file manager

yazi previews an image beside its file list, as other terminal file managers do.

<img src="images/screens/yazi-1224.webp" srcset="images/screens/yazi-1224.webp 1224w, images/screens/yazi-2448.webp 2448w" sizes="(max-width: 748px) calc(100vw - 48px), 700px" width="1224" height="770" loading="lazy" decoding="async" alt="A dark Lokyr window of two tabs running the yazi file manager: folders on the left, a list of screenshots in the middle, and a preview of one of them on the right.">
