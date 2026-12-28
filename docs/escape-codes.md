# Escape codes

<sub>macOS · for program and plugin authors</sub>

Programs control the terminal by writing escape codes among their output: to move the cursor, color text, ask what the terminal supports, or report their progress. This page explains how the codes are written here, how a program finds out that it runs in Lokyr, and lists every code that Lokyr reads, with the version that brought it and its specification.

## Try it

Run this command in Lokyr:

```sh
printf '\033[>q'; IFS= read -rs -t 1 -d '\' reply; reply=${reply#*|}; printf '%s\n' "${reply%$'\033'}"
```

It asks the terminal for its name and version, and prints Lokyr's answer. You should see Lokyr's version, such as:

```text
lokyr 1.2.0
```

## How the codes are written

The pages of this reference write each code the way xterm's [control sequences](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) do, with spaces between its parts to make it easier to read. A program sends it without the spaces.

| Name | Bytes | In `printf` |
|---|---|---|
| ESC | the escape character, `0x1B` | `\033` |
| CSI | ESC `[` | `\033[` |
| OSC | ESC `]` | `\033]` |
| DCS | ESC `P` | `\033P` |
| APC | ESC `_` | `\033_` |
| ST, the string terminator | ESC `\` | `\033\\` |
| BEL | `0x07`, which ends an OSC too | `\a` |

`Ps` stands for one number, `Pm` for several separated by `;`, and `Pt` for text. An OSC that ends with BEL gets its answer ended with BEL, and one that ends with ST gets ST.

## Find out that a program runs in Lokyr

Lokyr sets these variables for the programs of its panes:

| Variable | Value |
|---|---|
| `TERM_PROGRAM` | `lokyr` |
| `TERM_PROGRAM_VERSION` | Lokyr's version, such as `1.2.0` |
| `TERM` | `xterm-256color` by default, as [`[terminal] term`](CONFIGURATION.md#term) sets it |
| `COLORTERM` | `truecolor` |
| `LOKYR_RESOURCES_DIR` | The folder of Lokyr's resources, such as its [shell integration](shell-integration.md) scripts |
| `LOKYR_SHELL_TOKEN` | A random code of the pane's shell, which [shell integration](shell-integration.md) puts in its reports, so that Lokyr tells your shell's commands from what programs print · Since 1.8 |
| `LOKYR_SHELL_COMPLETIONS` | The pane's terminal, a colon, and the socket where zsh tells Lokyr what [completes](completions.md#how-it-works) a word · not released yet |
| `LOKYR_SHELL_SUGGESTIONS` | The pane's terminal and the file by which [shell integration](shell-integration.md) learns whether [Lokyr's suggestions](suggestions.md) take the place of the shell's own · not released yet |

The variables don't cross `ssh`, and a program started under `tmux` or `sudo` may not see them. To learn what the terminal supports wherever the program runs, ask the terminal itself: it answers these queries with these exact replies.

| Query | Asks | Lokyr replies |
|---|---|---|
| `CSI > q` | XTVERSION, the terminal's name and version | `DCS > \| lokyr 1.2.0 ST` |
| `CSI c` | DA1, the primary attributes | `CSI ? 62 ; 4 ; 22 c`: a VT220 with sixel graphics and ANSI colors · not released yet; `CSI ? 62 ; 22 c`, a VT220 with ANSI colors, while [`image-memory`](CONFIGURATION.md#image-memory) is `0` and in earlier versions |
| `CSI > c` | DA2, the secondary attributes | `CSI > 1 ; 10 ; 0 c` |
| `CSI = c` | DA3, the unit's identity | `DCS ! \| 00000000 ST` |
| `CSI ? Ps $ p` | DECRQM, whether a mode is set | `CSI ? Ps ; Pm $ y`: `1` set, `2` reset, `3` always set, `4` always reset, `0` unknown |
| `CSI ? u` | The keyboard's reporting flags | `CSI ? Ps u`, the flags in force |
| `CSI ? Pi ; 1 ; 0 S` | XTSMGRAPHICS, sixel's color registers (`Pi` 1) or the largest image in pixels (`Pi` 2) | `CSI ? 1 ; 0 ; 1024 S` and `CSI ? 2 ; 0 ; Pw ; Ph S`, the screen's size within 4096 by 4096; a status of `3` in place of `0` while [`image-memory`](CONFIGURATION.md#image-memory) is `0` · not released yet |
| `CSI ? 996 n` | The color scheme | `CSI ? 997 ; 1 n` for a dark theme, `CSI ? 997 ; 2 n` for a light one |
| `OSC 11 ; ? ST` | The background color, and `10` the text's, `12` the cursor's | `OSC 11 ; rgb:rrrr/gggg/bbbb ST` |
| `DCS + q Pt ST` | XTGETTCAP, a terminfo capability, its name in hexadecimal | `DCS 1 + r Pt = Pt ST`, the name and its value in hexadecimal; `DCS 1 + r Pt ST` for a capability that is true or false; `DCS 0 + r Pt ST` for a name that Lokyr doesn't know |

Prefer a query for each feature, such as DECRQM for a mode, to a check of the name or the version: a feature's query keeps working as Lokyr and other terminals change.

## The codes that Lokyr reads

xterm's [control sequences](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html) describe the standard codes, which Lokyr reads as xterm does unless the table says otherwise. The codes of a page of their own link to it: [progress and status](escape-codes/progress-and-status.md) and [notifications](escape-codes/notifications.md). The codes that a later version brought say so in the **Since** column. Lokyr ignores a code that it doesn't read, and shows nothing of it.

### Controls, the cursor and editing

| Family | Codes | Since |
|---|---|---|
| C0 controls | BEL, BS, HT, LF, VT, FF, CR, SO, SI | 0.2 |
| ESC | DECSC and DECRC (ESC 7 and 8), IND, NEL, HTS, RI, DECBI and DECFI (ESC 6 and 9), RIS, DECKPAM and DECKPNM, the G0 to G3 character sets, LS2 and LS3, SS2 and SS3, DECALN | 0.2 |
| The cursor | CUU, CUD, CUF, CUB, CNL, CPL, CHA, CUP, HVP, VPA, VPR, HPA, HPR, CHT, CBT, DECSCUSR (the cursor's shape) | 0.2 |
| Editing | ICH, DCH, IL, DL, ECH, ED, EL, DECSED, DECSEL, REP, SU, SD, DECSTBM, DECSLRM, SCOSC and SCORC, DECSCA, SPA and EPA (ESC V and W), TBC; DECIC and DECDC; the rectangles, DECCRA, DECERA, DECFRA, DECSERA | 0.2 |
| Resets and levels | RIS, DECSTR (soft reset), DECSCL (the conformance level, which DECRQSS reports) | 0.2 |

### Text attributes and modes

| Family | Codes | Since |
|---|---|---|
| SGR, the text's attributes | 0 to 9, 21 to 29, 30 to 37, 90 to 97, 38;5 and 38;2 (also with `:`), 39, 40 to 47, 100 to 107, 48, 49, 4:0 to 4:5 (the underline's styles), 53 and 55 (overline), 58 and 59 (the underline's color) | 0.2 |
| ANSI modes | IRM (4), LNM (20); GATM, SRTM, VEM, HEM, PUM, FEAM, FETM, MATM, TTM, SATM, TSM and EBM reported as always reset | 0.2 |
| DEC modes | 1 (DECCKM), 3 (DECCOLM), 4 (DECSCLM), 5 (DECSCNM), 6 (DECOM), 7 (DECAWM), 12 (the cursor's blink), 25 (DECTCEM), 40 (DECCOLM allowed), 41, 45 (reverse wrap), 1045 (extended reverse wrap), 47, 1047 and 1049 (the alternate screen), 1048, 66 (DECNKM), 67 (DECBKM), 69 (DECLRMM), 95 (DECNCSM), 9, 1000, 1002, 1003, 1006 and 1016 (the mouse), 1004 (focus), 1007 (alternate scroll), 1036 (Meta sends ESC), 2004 (bracketed paste) | 0.2 |
| Sixel's modes | 80 (DECSDM, sixel's display mode: an image at the screen's top left, the cursor staying), 1070 (each image of its own color registers, set by default), 8452 (the cursor beside an image, past its last column) | · not released yet |
| Synchronized output | Mode 2026, [its specification](https://gist.github.com/christianparpart/d8a62cc1ab659194337d73e399004036) | 0.2 |
| Grapheme clusters | Mode 2027, [its specification](https://github.com/contour-terminal/terminal-unicode-core) | 0.2 |
| The color scheme's reports | Mode 2031 and `CSI ? 996 n`, [their specification](https://contour-terminal.org/vt-extensions/color-palette-update-notifications/) | 0.7 |

### Reports

| Family | Codes | Since |
|---|---|---|
| Identity and state | DA1, DA2, DA3, DECID, DSR (5n and 6n), DECDSR (?6n, ?15n, ?25n, ?26n, ?53n, ?55n, ?56n, ?62n, ?63n, ?75n, ?85n), DECRQM, DECRQSS, XTVERSION, XTGETTCAP | 0.2 |
| Graphics | XTSMGRAPHICS (`CSI ? Pi ; Pa ; Pv S`): sixel's color registers read, set from 2 to 1024 and reset, and the largest image read | · not released yet |
| XTWINOPS | 14t, 16t and 18t (the sizes), 22t and 23t (the title's stack); the title modes (`CSI > Ps t` and `T`); XTSAVE and XTRESTORE (`CSI ? Pm s` and `r`), of every mode at once where the program names none · not released yet. A program can't move, resize or minimize the window, nor read its title (21t) or a rectangle's checksum (DECRQCRA) | 0.2 |

### OSC

| Code | What it does | Since | Specification |
|---|---|---|---|
| OSC 0, 1 and 2 | The window's and the tab's title | 0.2 | [xterm](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Operating-System-Commands) |
| OSC 4 and 104 | The palette's colors, set, asked for and reset | 0.2 | [xterm](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Operating-System-Commands) |
| OSC 5 and 105 | The special colors | 0.2 | [xterm](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Operating-System-Commands) |
| OSC 7 | The shell's folder, as a `file` URL, which new tabs and splits start in | 0.2 | [Shell integration](shell-integration.md#for-shell-authors) |
| OSC 8 | Hyperlinks | 0.2 | [Hyperlinks in terminals](https://gist.github.com/egmontkob/eb114294efbcd5adb1944c9f3cb5feda) |
| OSC 10, 11 and 12, and 110, 111 and 112 | The text's, the background's and the cursor's colors, set, asked for and reset | 0.2 | [xterm](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Operating-System-Commands) |
| OSC 52 | The clipboard: written, and read only as [`[clipboard] read`](CONFIGURATION.md#read) allows | 0.2 | [xterm](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Operating-System-Commands) |
| [OSC 9](escape-codes/notifications.md#osc-9-a-notification) and [777](escape-codes/notifications.md#osc-777-a-notification-with-a-title) | Desktop notifications | 0.2 | [OSC 9](https://conemu.github.io/en/AnsiEscapeCodes.html#OSC_Operating_system_commands) |
| OSC 6 ; 1 | The tab's color | 0.5.1 | [Its escape codes](https://iterm2.com/documentation-escape-codes.html) |
| [OSC 9 ; 4](escape-codes/progress-and-status.md#osc-94-progress) | A program's progress, on its tab | 0.5.1 | [Progress bar sequences](https://learn.microsoft.com/en-us/windows/terminal/tutorials/progress-bar-sequences) |
| [OSC 9 ; 9](escape-codes/notifications.md#osc-9-a-notification) | The shell's folder, as a path, which new tabs and splits start in, as OSC 7's | 1.7.1 | [OSC 9 ; 9](https://conemu.github.io/en/AnsiEscapeCodes.html#ConEmu_specific_OSC) |
| OSC 133 | Semantic prompts: where each prompt, command and output starts | 0.7 | [Semantic prompts](https://gitlab.freedesktop.org/Per_Bothner/specifications/blob/master/proposals/semantic-prompts.md), and [Shell integration](shell-integration.md#for-shell-authors) |
| OSC 133 `cl=`, `click_events=` and `P;k=r` | A click in the command line, and a right prompt's mark | 1.3 | [Semantic prompts](https://gitlab.freedesktop.org/Per_Bothner/specifications/blob/master/proposals/semantic-prompts.md), and [Shell integration](shell-integration.md#for-shell-authors) |
| OSC 133 `redraw=` | What the shell draws again of its prompt when the window's size changes | 0.7 | [Shell integration](shell-integration.md#for-shell-authors) |
| OSC 133 `P;k=s` | A secondary prompt's mark, such as `PS2`'s | · not released yet | [Semantic prompts](https://gitlab.freedesktop.org/Per_Bothner/specifications/blob/master/proposals/semantic-prompts.md), and [Shell integration](shell-integration.md#for-shell-authors) |
| OSC 133 `lokyr_spaced`, `lokyr_started=` and `lokyr_ended=` | Lokyr's own options, which a pane's restored scrollback holds: the blank row before a prompt that is there already, and a command's start and end times, in milliseconds since the Unix epoch | 1.5 | [Semantic prompts](https://gitlab.freedesktop.org/Per_Bothner/specifications/blob/master/proposals/semantic-prompts.md) |
| OSC 1337 `File=` | Inline images, whole or in parts (`MultipartFile=`, `FilePart=`, `FileEnd`) | 1.0 | [Inline images](https://iterm2.com/documentation-images.html) |
| OSC 72 | [Drops onto a program](mouse-and-selection.md#drop-onto-a-program): a program asks for what is dragged over it (`t=a` and `t=A`), accepts it or not (`t=m`), and reads what was dropped, its files too where it runs on another machine (`t=r`). [Drags out of a program](mouse-and-selection.md#drag-out-of-a-program): it offers what you drag from its pane (`t=o`, `t=p` and `t=P`), and sends its data (`t=e`). The files of another machine (`t=k`) aren't taken | · not released yet | [Drag and drop protocol](https://sw.kovidgoyal.net/kitty/dnd-protocol/) |
| [OSC 99](escape-codes/notifications.md#osc-99-a-notification-in-parts) | Desktop notifications with a title and a body, in parts, and the query of what the terminal supports | 1.3 | [Desktop notifications](https://sw.kovidgoyal.net/kitty/desktop-notifications/) |
| [OSC 7501](escape-codes/progress-and-status.md#osc-7501-a-programs-status) | A program's status, such as working, waiting or done | 1.3 | [Program Status Protocol](https://control-codes.page/proposals/osc-7501/) |
| [OSC 21337](escape-codes/progress-and-status.md#osc-21337-a-sessions-status) | A session's status, shown on its tab | 1.3 | [Session status](https://iterm2.com/documentation-session-status.html) |

### The keyboard and graphics

| Family | Codes | Since | Specification |
|---|---|---|---|
| The keyboard protocol that reports every key | `CSI > Ps u`, `CSI < Ps u`, `CSI = Ps ; Ps u` and `CSI ? u` | 0.2 | [Keyboard protocol](https://sw.kovidgoyal.net/kitty/keyboard-protocol/) |
| XTMODKEYS, the keys of modifyOtherKeys | `CSI > 4 ; Pv m`, its reset `CSI > 4 n`, and its query `CSI ? 4 m`, which Lokyr answers `CSI > 4 ; Pv m` | 0.2 | [xterm](https://invisible-island.net/xterm/ctlseqs/ctlseqs.html#h2-Functions-using-CSI-_-ordered-by-the-final-character_s_) |
| Graphics | APC `G`: images sent directly; and, from programs on this Mac, by the path of a PNG file, by a temporary file or by shared memory (`t=f`, `t=t` and `t=s`) · not released yet; an image some cells from another, which moves and goes with it (`P`, `Q`, `H` and `V`), 8 parents deep at most · not released yet; an image that the text shows, by the character U+10EEEE (`U=1`), as inside [tmux](tmux.md#show-images) · not released yet; an animated image, of the frames that the program sends, edits, composes and deletes, their gaps and the loops (`a=f`, `a=a`, `a=c` and `d=f`) · not released yet; and the query of an action's keys (`e`) · not released yet | 1.0 | [Graphics protocol](https://sw.kovidgoyal.net/kitty/graphics-protocol/) |
| Sixel graphics | DCS `q`: an image at the cursor, under the text, of 1024 color registers and 4096 by 4096 pixels at most; text and erases written over it take their cells out of it | · not released yet | [Sixel graphics](https://vt100.net/docs/vt3xx-gp/chapter14.html) |

## See also

- [Shell integration](shell-integration.md), the codes that a shell sends at each prompt
- [The configuration guide](CONFIGURATION.md): [`term`](CONFIGURATION.md#term), and [`[clipboard] read`](CONFIGURATION.md#read)
