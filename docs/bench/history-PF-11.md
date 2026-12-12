# Where the app got slower from 1.0.0 to 1.8.0, and why

Measured on 11 December 2026. Each change that [the app from 1.0.0 to 1.8.0, one session](history-PF-08.md) found beyond the noise was bisected, first along the releases between, of their notarized disk images, then along the commits, of builds made with each revision's own toolchain. The measures are [ttybench](https://github.com/sephiroth74/ttybench) 0.4.1's. The causes come from Instruments' Time Profiler and System Trace and from `footprint`. The Mac was left alone while the sessions ran.

Each session's report and records are in [history-PF-11](history-PF-11/).

## In short

| What changed | Where | Its cause | Does a shell's window meet it? | What to do |
|---|---|---|---|---|
| The output 2 to 3 % slower, of plain and colored text | 1.7.0, `a13694eb` | From that commit, ttybench's payload is named as a program, so the single tab's title shows a spinner while it prints, and the window server draws it | Not as a change: a shell's commands were named as programs before it, and their output showed the spinner in 1.6.1 too | A spinner that costs the window server less |
| The memory at rest 10 MiB larger, all of it the GPU's | 1.7.0, `a13694eb` | The same naming: the title changes after the window's first frame, so the window draws a second frame, which takes its layer's second drawable and keeps it | No: a window of a shell holds two drawables in 1.6.1 too | None needed; a window at rest could let its spare drawable go |
| A wheel's scroll takes 12.7 % more of the CPU a frame | A little at most releases | The built-in themes of the Themes page's previews made at every frame (1.1.0); the window's size asked at each wheel's event (1.4.0); the foreground process looked up at each frame and each batch of output (1.7.0); the remote host's look at each frame (1.8.0) | Yes | Two fixes measured: −5.5 % of plain text and −6.8 % of wide characters together |
| Triggers, Blocks, annotations, the search's filter, the commands' marks, the remote hosts and the password lock, all off | — | Nothing on the output's path | — | — |

## Method

- **The releases**: the notarized disk images of 1.0.0, 1.1.0, 1.2.0, 1.3.0, 1.4.0, 1.6.1, 1.6.2, 1.7.0, 1.7.1 and 1.8.0, each from its GitHub release and accepted by Gatekeeper. Each was copied to a folder of its own and run of a home and a data folder of its own, with the config of the least work of the history's session, which every release reads alike. 1.5.0 and 1.6.0 were left out, as 1.4.0 and 1.6.1 measured alike.
- **The commits**: each revision built by `just bundle` with its own pinned toolchain, signed with a Developer ID and not notarized. The builds of 1.6.2's and 1.7.0's tags were checked against those releases' disk images first.
- **The fixes**: two patches of the code at the time of the measures, [previews.diff](history-PF-11/fixes/previews.diff) and [look.diff](history-PF-11/fixes/look.diff), each built alone and both together.
- **The sessions**: each of its own balanced orders, the copies in a turned order at each cycle and the same pause of 2 s before each run:
  - the output: `cat` of 1 GiB of plain and of colored text, and 10 000 000 lines of numbers, 8 cycles;
  - a wheel's scroll by lines of 10 s, of plain text and of wide characters, 6 cycles;
  - the memory at rest: `footprint` of the app 15 s after its launch, two rounds of each copy.

  560 runs of ttybench in all, none failed.
- **The profiles**: Time Profiler of 10 s, attached 5 s after the launch, of a wheel's scroll of 20 s or of `cat` of 3 GiB; the releases' binaries keep their functions' names. A System Trace of 2 s of `cat` for the system calls.
- **The tables** give each median and, under it, the 95 % interval of the median. A change between two copies is ttybench's bootstrap of their runs; a change whose interval holds 0 is within the noise.

## The output

### Along the releases

MiB/s, higher is better.

| Release | Plain text | Colored text | Lines of numbers |
|---|---:|---:|---:|
| 1.6.1 | 321.6 <sub>316.9 … 324.7</sub> | 284.5 <sub>281.7 … 287.9</sub> | 224.3 <sub>222.7 … 226.0</sub> |
| 1.6.2 | 322.2 <sub>315.5 … 325.3</sub> | 284.8 <sub>283.1 … 287.5</sub> | 223.6 <sub>220.0 … 225.1</sub> |
| 1.7.0 | 311.6 <sub>310.3 … 312.5</sub> | 280.6 <sub>276.9 … 281.4</sub> | 222.9 <sub>219.7 … 224.1</sub> |
| 1.7.1 | 312.5 <sub>311.5 … 315.6</sub> | 280.7 <sub>278.6 … 282.1</sub> | 223.3 <sub>222.3 … 223.9</sub> |
| 1.8.0 | 310.4 <sub>307.2 … 313.8</sub> | 280.9 <sub>277.2 … 281.8</sub> | 222.4 <sub>215.7 … 223.5</sub> |

Of each pair of releases next to each other, 1.6.2 → 1.7.0 alone is beyond the noise: −3.3 % of plain text and −1.5 % of colored text. The lines of numbers are alike at every step.

### Not the toolchain

1.6.2 and 1.7.0 were each built of its tag with its own toolchain, and measured against its disk image in one session. MiB/s, higher is better.

| Copy | Plain text | Colored text |
|---|---:|---:|
| 1.6.2, its disk image | 314.2 <sub>312.8 … 317.0</sub> | 283.6 <sub>281.4 … 286.0</sub> |
| 1.6.2, a build of its tag | 314.1 <sub>312.0 … 317.0</sub> | 282.7 <sub>280.6 … 285.2</sub> |
| 1.7.0, its disk image | 306.5 <sub>302.5 … 308.9</sub> | 277.8 <sub>275.2 … 278.7</sub> |
| 1.7.0, a build of its tag | 307.7 <sub>302.5 … 310.0</sub> | 277.9 <sub>274.4 … 280.1</sub> |

The builds repeat the disk images' step, so the commits between them hold it.

### Along the commits

The merges between 1.6.2 and 1.7.0, then the commits of the one that held the step. MiB/s, higher is better.

| Build | Plain text | Colored text |
|---|---:|---:|
| 1.6.2's tag | 313.5 <sub>309.2 … 317.5</sub> | 285.1 <sub>282.7 … 286.2</sub> |
| `7c8987b6`, the dependencies' merge | 309.1 <sub>305.9 … 313.7</sub> | 284.2 <sub>280.7 … 284.8</sub> |
| `83a6e0f5`, the triggers' merge | 309.3 <sub>305.6 … 310.2</sub> | 283.5 <sub>282.2 … 284.9</sub> |
| `dfbd6cac`, the cards' merge | 301.8 <sub>298.8 … 306.8</sub> | 279.0 <sub>276.3 … 281.5</sub> |
| `40a5eaaf`, the next merge | 303.3 <sub>298.9 … 309.5</sub> | 278.2 <sub>276.6 … 279.4</sub> |
| 1.7.0's tag | 305.0 <sub>302.4 … 312.3</sub> | 277.2 <sub>275.6 … 278.3</sub> |

| Build | Plain text | Colored text |
|---|---:|---:|
| `83a6e0f5`, the triggers' merge | 311.6 <sub>307.7 … 315.1</sub> | 282.0 <sub>277.4 … 284.7</sub> |
| `3e0a3999`, the cards' rims | 314.5 <sub>306.3 … 316.5</sub> | 284.9 <sub>282.6 … 285.5</sub> |
| `2bfe0941`, a pane's title of its parts | 312.6 <sub>310.8 … 316.9</sub> | 282.4 <sub>278.5 … 284.2</sub> |
| `7022c00c`, the programs' icons | 313.7 <sub>308.3 … 316.3</sub> | 283.2 <sub>280.7 … 285.7</sub> |
| `dfbd6cac`, the cards' merge | 302.1 <sub>301.7 … 304.1</sub> | 279.5 <sub>279.1 … 279.9</sub> |

Of the four commits left after `7022c00c`, one touches the output's path: `a13694eb`, which names the program of a popup.

### The cause

To name a popup's program, `a13694eb` looks up the program of a foreground process group that is the `login` process's own, as a command of no job control runs. ttybench's payload is such a command, as `login` starts it through a shell's `-c`. From that commit, Lokyr takes the payload for a program that runs. The tab bar shows a spinner in a single tab's title while a program other than a shell prints, and the window server animates it.

The code of the measures with the tab bar's plugin and without it, and with the look of 1.6.2 (`look.diff`). MiB/s higher is better; the window server's share of a core, among the busiest processes that ttybench records with each run, lower is better.

| Build | The tab bar | Plain text | The window server |
|---|---|---:|---:|
| The code of the measures | on | 308.0 <sub>304.7 … 309.7</sub> | 44.1 % |
| The look of 1.6.2 | on | 312.3 <sub>306.7 … 314.8</sub> | 25.6 % |
| The code of the measures | off | 310.7 <sub>304.4 … 316.6</sub> | 27.5 % |
| The look of 1.6.2 | off | 312.7 <sub>310.4 … 316.7</sub> | 26.7 % |

The spinner costs some 18 % of a core of the window server, and 1.4 to 3.7 % of the output across the sessions. The look's own system calls cost less: of a System Trace, the main thread's calls of `proc_info` went from 315 to 1515 a second and of `ioctl` from 997 to 1403. A small tool that made the same calls at those rates beside 1.6.2 slowed its output by 0.2 to 0.7 %, within the noise.

A shell of job control, as an interactive shell is, puts each command in a process group of its own, whose program Lokyr named before `a13694eb` too. So a command such as `cat` in a shell's window showed the spinner in 1.6.1 already. The step is the measure's: ttybench's payload is shown as a shell's commands were. The spinner's cost is real for every program that prints, and a lighter spinner is the fix.

### What bounds the output

In each version the thread that reads the pseudo-terminal spends 92 to 94 % of its time in the kernel's `read`, some 960 000 to 980 000 reads a second of 290 bytes each. The thread that parses the output is busy 15 to 50 % of the time. The lines of numbers, some 220 MiB/s, are bound by those reads, not by the VT core, which parses them some three times faster on its own.

## A wheel's scroll

### Along the releases

A frame's time on the CPU, of every thread, over the frames that moved the text. ms, lower is better.

| Release | Plain text | Wide characters |
|---|---:|---:|
| 1.0.0 | 2.363 <sub>2.316 … 2.388</sub> | 2.289 <sub>2.259 … 2.325</sub> |
| 1.1.0 | 2.393 <sub>2.344 … 2.426</sub> | 2.360 <sub>2.306 … 2.379</sub> |
| 1.2.0 | 2.426 <sub>2.390 … 2.443</sub> | 2.382 <sub>2.325 … 2.400</sub> |
| 1.3.0 | 2.450 <sub>2.403 … 2.470</sub> | 2.356 <sub>2.298 … 2.382</sub> |
| 1.4.0 | 2.479 <sub>2.411 … 2.533</sub> | 2.445 <sub>2.396 … 2.458</sub> |
| 1.6.1 | 2.531 <sub>2.466 … 2.557</sub> | 2.443 <sub>2.412 … 2.485</sub> |
| 1.6.2 | 2.497 <sub>2.479 … 2.533</sub> | 2.469 <sub>2.379 … 2.481</sub> |
| 1.7.0 | 2.607 <sub>2.548 … 2.632</sub> | 2.512 <sub>2.418 … 2.550</sub> |
| 1.7.1 | 2.593 <sub>2.563 … 2.598</sub> | 2.550 <sub>2.498 … 2.564</sub> |
| 1.8.0 | 2.663 <sub>2.610 … 2.694</sub> | 2.579 <sub>2.559 … 2.614</sub> |

From 1.0.0 to 1.8.0, +12.7 % of plain text and of wide characters. Every copy drew 20 frames a second, as the wheel's events came. Of each pair next to each other, four are beyond the noise:
- 1.0.0 → 1.1.0: +3.1 % of wide characters;
- 1.3.0 → 1.4.0: +3.8 % of wide characters;
- 1.6.2 → 1.7.0: +4.4 % of plain text;
- 1.7.1 → 1.8.0: +2.7 % of plain text and +1.2 % of wide characters.

Each other step is a little within the noise, of the same causes.

### The causes

Of Time Profiler, 10 s of 200 frames, the main thread of each pair compared:

1. **1.1.0, the Themes page's previews** (`a67163e2`). The function that keeps the previews runs at every frame, and makes the built-in light and dark themes before it knows whether a preview is new. Since 1.2.0's theme rules the built-in themes cost more to make: some 13 ms each in 10 s.
2. **1.4.0, smooth scrolling's events.** Each wheel's event asks the window for its size, of AppKit's layout rectangle and the buttons' frames: 15 ms in 10 s, and the accessibility tree 11 ms more.
3. **1.7.0, the foreground process** (`a13694eb`, `2bfe0941`). The foreground process is looked up at each frame and each batch of output, by the window's place, the agents' marks, the tab's place and the panes' headers. Since `a13694eb` each lookup of a group that is `login`'s own asks the system for the group's members and the program's path. Together, 31 to 41 ms more in 10 s.
4. **1.8.0, the remote hosts** (`14e431b4`). The remote host's look adds a lookup of the foreground group at each frame, some 6 ms in 10 s, about half of the step. The rest is within the profiles' noise. The display list's groups that 1.8.0 brought for the panes' animations (`4119dcb5`) are not it: a frame of no group adds only a scan of the list's few tens of drawings and a check of each.

### Two fixes, measured

The code of the measures, with each fix and with both. ms, lower is better; the change is against the code of the measures, and each is beyond the noise.

| Build | Plain text | Wide characters |
|---|---:|---:|
| The code of the measures | 2.522 <sub>2.488 … 2.644</sub> | 2.478 <sub>2.454 … 2.557</sub> |
| The built-in themes made only for a new preview (`previews.diff`) | 2.434 <sub>2.329 … 2.445</sub>, −3.5 % | 2.380 <sub>2.241 … 2.414</sub>, −4.0 % |
| The look of 1.6.2 (`look.diff`) | 2.439 <sub>2.327 … 2.458</sub>, −3.3 % | 2.385 <sub>2.366 … 2.413</sub>, −3.8 % |
| Both | 2.382 <sub>2.372 … 2.408</sub>, −5.5 % | 2.309 <sub>2.300 … 2.336</sub>, −6.8 % |

`look.diff` drops the naming that a popup's program needs, so it is the bound of what a lighter lookup can give. The fix to make keeps the naming: one lookup a pane each turn of the main loop, shared by all its readers, none at a frame of no output, and the `login` group's program kept while the group stays.

## The memory at rest

The app's footprint 15 s after its launch, the mean of two rounds. MiB, lower is better.

| Release | All of it | The GPU's | The rest |
|---|---:|---:|---:|
| 1.6.1 | 46.1 | 18.8 | 27.4 |
| 1.7.0 | 57.0 | 29.1 | 27.9 |
| 1.7.1 | 56.8 | 29.1 | 27.6 |
| 1.8.0 | 57.3 | 29.1 | 28.1 |

All of the step is in IOSurface memory, 10 MiB more. 1.6.1's window holds one drawable of its 1936 × 1320 pixels at rest; 1.7.0's holds two. While a wheel scrolls, both versions hold two. Along the commits, the second drawable comes with `a13694eb`, and the look of 1.6.2 (`look.diff`) takes it away again. The window's title changes after its first frame, as ttybench's payload is named as a program; the window draws a second frame, which takes its layer's second drawable and keeps it.

1.6.1 and 1.8.0 opened alone, of the account's login shell and its prompt, hold two drawables each at rest, some 57 MiB each: a shell's prompt draws a second frame. The step is the measure's, as the output's is. Before 1.7.0, ttybench's quiet payload gave the window a single frame and a drawable less than a shell's window holds.

Without the GPU's, 1.8.0 holds 0.75 MiB more than 1.6.1.

## The features that are off

Of Time Profiler of 1.8.0's output, `cat` of 3 GiB of plain text and 150 000 000 lines of numbers: the thread that parses the output runs the VT core's functions alone. Triggers, Blocks, annotations, the search's filter, the commands' marks, the remote hosts and the password lock do no work there while they are off. On the main thread, what runs of them is the foreground lookups of the scroll's third cause.

## What got better

- **A key's echo is 9 ms quicker since 1.4.0**: 20.9 ms in 1.0.0, 11.8 in 1.4.0, of [the history's session](history-PF-08.md). Within one refresh of 16.7 ms: 27 % of 1.0.0's keys, 90 to 91 % of the later releases'. The change behind it is not in this report.
- **The VT core's scroll**, measured in [scroll-PF-06](scroll-PF-06.md) after 1.8.0, comes with the next release.

## Against the other terminals

Lokyr 1.6.1 and the best of the other terminals, of [the comparison of 30 November and 1 December 2026](compare-F5b-153.md); 1.8.0 against 1.6.1, of [the history's session](history-PF-08.md). The last column joins two sessions, an estimate that the next comparison measures.

| Measure | Better | Lokyr 1.6.1, its place | The best of the others | 1.8.0 against 1.6.1 |
|---|---|---|---|---|
| 1 GiB of plain text on screen | higher | 320.6 MiB/s, 1st of 6 | Ghostty, 316.4 MiB/s | −2.4 %, the spinner's |
| The lines of `seq 1 10000000` | higher | 226.8 MiB/s, 1st of 6 | Ghostty, 206.3 MiB/s | −2.1 % |
| Colored text | higher | 281.1 MiB/s, 1st of 6 | Ghostty, 259.2 MiB/s | −2.0 % |
| A wheel's scroll, a frame's time on the CPU | lower | 2.54 ms, 1st of 6 | kitty, 2.66 ms | +7.8 % |
| Memory at rest, the GPU's too | lower | 49.1 MiB, 1st of 6 | Terminal.app, 54.0 MiB | +11.2 MiB, the second drawable that a shell's window holds |
| Memory at rest, without the GPU's | lower | 30.3 MiB, 1st of 6 | Ghostty, 39.6 MiB | +0.7 MiB |
| A key to its echo at 60 Hz, median | lower | 17.3 ms, 1st of 6 | kitty, 22.1 ms | alike |
| Interrupt wakeups at rest | lower | 0.37 a second, 2nd of 6 | Terminal.app, 0.35 | alike |
| A drag of the window, frames a second | higher | 57.5, 6th of 6 | Warp, 59.8 | alike |
| A live resize, frames a second | higher | 56.7, 3rd of 6 | Ghostty, 57.9 | alike |

The room to improve:
- **A wheel's scroll**: 1.8.0's frame takes about what kitty's took, or a little more. The two fixes measured above would bring it back to about 1.6.1's.
- **The output**: 1.8.0's plain text is about Ghostty's. A lighter spinner gives back what the spinner takes; beyond it, the reads of the pseudo-terminal bound the output.
- **The memory at rest**: the comparison measured 1.6.1's window of one drawable, 10 MiB below what a shell's window holds. A window at rest that lets its spare drawable go would hold 10 MiB less at this size and some 30 MiB less in full screen at a scale of 2.
- **The window's drag and resize**, where the window server does the work, are within 2 frames a second of the best.

## The fixes proposed

Each of its measured gain, for the next releases to weigh:

1. **The built-in themes made only for a new preview**: −3.5 % and −4.0 % of a wheel's scroll's frame.
2. **One lookup of the foreground process a pane each turn**, none at a frame of no output, the `login` group's program kept while the group stays: up to −3.3 % and −3.8 %.
3. **A lighter spinner**, of fewer frames: some 18 % of a core of the window server and 1.4 to 3.7 % of the output while a program prints.
4. **Fewer and larger reads of the pseudo-terminal**, to try, as they bound the output; a key's echo must not get slower.
5. **The window's size kept between a wheel's events**: up to 1.4.0's 3.8 % of a wheel's scroll of wide characters, to measure.
6. **A window at rest that lets its spare drawable go**: 10 MiB at this size, to measure against the next frame's time.

## For the measures

From 1.7.0, Lokyr names ttybench's payload as a program, as it names a shell's commands. The output's rows of [the releases' table](RELEASES.md) from 1.7.0 include the spinner's cost, and its memory rows from 1.7.0 the second drawable; the rows before 1.7.0 measured a window that showed neither, which a shell's window shows. The other terminals ran the same payload in each comparison.

## Machine

- Apple M5 Pro (Mac17,8), macOS 27.2.1, on AC power; a Dell P2721Q at 60 Hz, at a scale of 2.
- ttybench 0.4.1; the display kept on, no activity declared to the system.
- The load average 1.0 to 6.0 as the runs began, of the system's work, an editor and an IDE open, as each session's runs tell. The releases' sessions from 07:06 to 07:50, the commits' from 08:25 to 09:54, the memory's from 11:06 to 11:17.

## The files

- [releases](history-PF-11/releases/): the releases' sessions, [the output](history-PF-11/releases/bisect-output/report.md) and [the scroll](history-PF-11/releases/bisect-scroll/report.md), and [times.txt](history-PF-11/releases/times.txt).
- [commits](history-PF-11/commits/): the builds' sessions, [the toolchain](history-PF-11/commits/toolchain/report.md), [the merges](history-PF-11/commits/merges/report.md), [the cards' commits](history-PF-11/commits/cards/report.md), [the spinner](history-PF-11/commits/spinner/report.md) and [the fixes' scroll](history-PF-11/commits/fixes-scroll/report.md). In their terminals, `b-b162` and `b-b170` are the tags' builds; `b-c1` to `b-c4` the merges and `b-e1` to `b-e3` the cards' commits, as the tables above name them; `b-h0` the code of the measures, `b-h1` with `look.diff`, `b-h2` with `previews.diff`, `b-h3` with both, and `-nt` without the tab bar.
- [profiles](history-PF-11/profiles/): Time Profiler's comparisons of the main thread, function by function, of each scroll's step and of the output's, and the threads of 1.8.0's output.
- [memory](history-PF-11/memory/): each footprint by category, and [drawables.txt](history-PF-11/memory/drawables.txt), each footprint's drawables.
- [fixes](history-PF-11/fixes/): the two patches.
