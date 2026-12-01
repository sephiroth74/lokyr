# Lokyr against the other terminals, of 1.6.1

Measured on 30 November and 1 December 2026, from 22:23 to 06:00, by [ttybench](https://github.com/sephiroth74/ttybench) 0.3.1, on Lokyr 1.6.1's notarized app against Ghostty, kitty, iTerm2, Warp and Terminal.app, each of its version of that day, in fourteen steps of a tool each, the sessions of [`tools/bench/sessions/compare`](../../tools/bench/sessions/compare). Alacritty is left out, as Homebrew disabled its cask, which does not pass Gatekeeper; WezTerm too, as in the comparisons before. Each step's session is in [compare-F5b-153/](compare-F5b-153/): its file, its terminals, every record, each run's load, its report and its page of charts (`index.html`); [`charts.sh`](compare-F5b-153/charts.sh) draws the charts of [the comparison's style](compare-F5b-153/style.toml), of ttybench 0.3.2, and `ttybench report <folder>` writes a session's report again, the same, of its records.

The figures of this report compare within it alone: a session's load and display move such figures by a few percent from a day to the next. Each figure is the median of every run of its terminal, the runs of the terminals turned in order at each cycle, so that each terminal took each place.

## In short

| Measure | Lokyr | Its place | The best of the others |
|---|---|---|---|
| Startup, the window beyond a least app's | 60.6 ms | 1st of 6 | Terminal.app, 119.4 ms |
| Startup, the first frame beyond a least app's | 111.6 ms | 1st of 6 | Ghostty, 165.7 ms, of one round |
| Memory at rest, without the GPU's | 30.3 MiB | 1st of 6 | Ghostty, 39.6 MiB |
| Memory at rest, the GPU's too | 49.1 MiB | 1st of 6 | Terminal.app, 54.0 MiB |
| Interrupt wakeups at rest, the mean | 0.37 a second | 2nd of 6 | Terminal.app, 0.35 |
| The CPU at rest | 0.058 % | 1st of 6 | Terminal.app, 0.063 % |
| A key to its echo at 60 Hz, median | 17.3 ms | 1st of 6 | kitty, 22.1 ms |
| A key to its echo at 60 Hz, p99 | 29.4 ms | 1st of 6 | kitty, 33.5 ms |
| A key to its echo beside a flood, median | 16.8 ms | 1st of 3 | Ghostty, 29.6 ms |
| 1 GiB of plain text on screen | 320.6 MiB/s | 1st of 6 | Ghostty, 316.4 MiB/s |
| The lines of `seq 1 10000000` | 226.8 MiB/s | 1st of 6 | Ghostty, 206.3 MiB/s |
| 256 MiB of colored text | 281.1 MiB/s | 1st of 6 | Ghostty, 259.2 MiB/s |
| 256 MiB of wide characters | 322.4 MiB/s | 1st of 6 | Ghostty, 312.2 MiB/s |
| A frame's time on the CPU, a wheel's scroll | 2.54 ms | 1st of 6 | kitty, 2.66 ms |
| A frame's time on the GPU, a wheel's scroll | 0.27 ms | 1st of 6 | kitty and Ghostty, 0.44 ms |
| The GPU's time a second, a wheel's scroll | 19.5 ms | 1st of 6 | Terminal.app, 25.0 ms |
| A trackpad's scroll, frames a second | 15.9 by rows, of its default; 60.6 of smooth scrolling | 5th of 6; — | kitty, 59.9 |
| A drag of the window, frames a second | 57.5 | 6th of 6 | Warp, 59.8 |
| A live resize, frames a second | 56.7 | 3rd of 6 | Ghostty, 57.9 |

Lokyr is not first where the window server does the work, the window's drag and resize, all six within 57.5 to 59.8 frames a second of a drag but Terminal.app's resize, of one run each; of a trackpad's scroll of its default, which moves the view a row at a time as Ghostty's does, where the others follow the trackpad at every refresh, as Lokyr's smooth scrolling does, off by default; and of the wakeups at rest, 0.02 a second more than Terminal.app's. Of the window alone, before the launch's floor is taken out, Ghostty's shows first, as it launches from its binary rather than through Launch Services: see [Startup](#startup).

## Conditions

- **The machine**: an Apple M5 Pro (Mac17,8), macOS 27.2.1, on AC power; the main display at 60 Hz, on which every window opened. The Mac was left alone while each step ran; the load averaged 1.3 to 4.2 over the minute as each run began, up to 7.4 in the startup's step, of its launches, and to 10 in the window's motion, of Instruments' traces, which Microsoft Defender scanned as each was written, alike for every terminal. Each run's load and busiest processes are in its session's `runs.jsonl`.
- **Each terminal**, of its config in [`configs/base`](../../tools/bench/sessions/configs/base): Menlo at 13 points, no ligatures, a grid of 120 by 40 cells, a cursor that does not blink, an opaque window without blur, about 10 000 rows of scrollback, no window restored, no shell integration, every feature off that another terminal lacks, such as Lokyr's smooth scrolling and Blocks, off by default. Lokyr, Ghostty and kitty read their configs' folder; Warp launched in a home of its own; Terminal.app and iTerm2 took the sessions' profile for each step's time alone, their preferences given back after it. Warp's window, of 120 by 40 cells in its settings, holds 119 by 37 of the terminal's, as its editor takes some of its rows: its startup and its latency are of that grid, told after its name.
- **What each terminal ran**: ttybench's payload, which prints, reads keys or rests as each tool asks, of no shell. Lokyr, iTerm2, Warp and Terminal.app launched it by `open` of a script, through Launch Services, as a click in the Dock or the Finder does; Ghostty and kitty from their executables, of the payload's command.
- **The defaults that the measures depend on**, left as they are: Ghostty's `window-vsync = true`; kitty's `input_delay 3`, `repaint_delay 10` and `sync_to_monitor yes`.
- **The versions**:

| Terminal | Version |
|---|---|
| Lokyr | 1.6.1, the notarized app, build 202611300738 |
| Ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iTerm2 | 3.7.9 |
| Warp | 0.2026.11.18.08.17.06 |
| Terminal.app | 2.15 (488.9) |

## Startup

`ttybench startup --floor`: six cycles of a launch each, after three that season the copies, a launch as the terminal's of ttybench's floor app, the least app of AppKit that shows a window, in each round, before the terminal in one round and after it in the next. The floor app launches as its terminal does, by `open` or of its executable: launched by `open`, through Launch Services, its window showed in 253 to 269 ms; of its executable, in 136 to 139 ms. The window's gap beyond the floor's of the same round takes out what both take alike, the launch's path and the Mac's state, and is the startup's measure.

| Terminal | Median | p95 | 95 % interval of the median |
|---|---|---|---|
| **Lokyr** | **60.6 ms** | 91.5 | 24.0 to 81.5 |
| Terminal.app | 119.4 ms | 160.8 | 109.0 to 157.0 |
| Ghostty | 128.5 ms | 144.6 | 112.4 to 139.6 |
| Warp (119 × 37) | 166.3 ms | 202.6 | 156.3 to 194.3 |
| iTerm2 | 355.5 ms | 371.5 | 347.0 to 369.4 |
| kitty | 464.1 ms | 484.4 | 443.4 to 481.5 |

The window from the launch, whose path the gap takes out: Ghostty and kitty launched of their executables, the others by `open`.

| Terminal | Median | p95 | Fastest |
|---|---|---|---|
| Ghostty | 264.7 ms | 279.7 | 251.5 |
| **Lokyr** | **314.0 ms** | 321.3 | 280.6 |
| Terminal.app | 389.2 ms | 397.7 | 365.1 |
| Warp (119 × 37) | 430.3 ms | 440.0 | 421.0 |
| kitty | 600.8 ms | 617.3 | 594.7 |
| iTerm2 | 624.3 ms | 634.2 | 619.8 |

The floor app's window, launched as each terminal was, in its rounds:

| Terminal | Median |
|---|---|
| kitty | 135.9 ms |
| Ghostty | 138.7 ms |
| **Lokyr** | **252.9 ms** |
| Terminal.app | 263.3 ms |
| Warp (119 × 37) | 263.9 ms |
| iTerm2 | 268.7 ms |

And until the payload reports that it runs, which the window precedes by some 40 ms for Ghostty and 110 ms for kitty, launched of their command, and by 318 to 726 ms for the terminals that `open` a script, which reaches them as an event of Launch Services after the launch; Terminal.app's p95 is of one launch of 3.1 s.

| Terminal | Median | p95 |
|---|---|---|
| Ghostty | 305.1 ms | 310.7 |
| **Lokyr** | **631.8 ms** | 642.9 |
| kitty | 711.4 ms | 726.9 |
| Terminal.app | 947.1 ms | 3088.6 |
| iTerm2 | 1121.9 ms | 1137.6 |
| Warp (119 × 37) | 1155.9 ms | 1159.9 |

### The first frame

`ttybench startup --floor --first-frame`, two cycles of Instruments' Metal System Trace of every process, of the display's own record of the first frame that it showed of each, less the floor app's first frame, of one Metal frame as its window shows. A trace of every process slows the Mac a little, and its windows come later than without it: these figures compare with the first frame's sessions alone. Ghostty's and kitty's gaps are of one round each, the floor's first frame of the other not in its trace.

| Terminal | Median | p95 | 95 % interval of the median |
|---|---|---|---|
| **Lokyr** | **111.6 ms** | 136.6 | 83.9 to 139.4 |
| Ghostty | 165.7 ms | 165.7 | 165.7 to 165.7 |
| Terminal.app | 327.1 ms | 383.9 | 264.1 to 390.2 |
| Warp (119 × 37) | 392.5 ms | 544.6 | 223.4 to 561.5 |
| kitty | 526.4 ms | 526.4 | 526.4 to 526.4 |
| iTerm2 | 614.9 ms | 750.9 | 463.7 to 766.0 |

From the launch to the first frame, under the trace:

| Terminal | Median |
|---|---|
| Ghostty | 316.0 ms |
| **Lokyr** | **347.1 ms** |
| Terminal.app | 568.3 ms |
| Warp (119 × 37) | 638.2 ms |
| kitty | 818.5 ms |
| iTerm2 | 854.3 ms |

## At rest

`ttybench memory`, two cycles, the terminal's processes, its payload's too, 17 s after the launch, once the start's own memory has gone; with and without the GPU's memory that Apple's `footprint` tells apart. Terminal.app's `login`, which runs as root, is in neither figure, as macOS tells another account nothing of its memory.

Without the GPU's memory:

| Terminal | Median | Most |
|---|---|---|
| **Lokyr** | **30.3 MiB** | 30.5 |
| Ghostty | 39.6 MiB | 39.7 |
| Terminal.app | 39.9 MiB | 40.0 |
| iTerm2 | 90.0 MiB | 90.7 |
| kitty | 98.2 MiB | 99.0 |
| Warp | 389.9 MiB | 394.3 |

With it:

| Terminal | Median | Most |
|---|---|---|
| **Lokyr** | **49.1 MiB** | 49.2 |
| Terminal.app | 54.0 MiB | 54.1 |
| kitty | 138.9 MiB | 139.7 |
| Ghostty | 166.3 MiB | 166.4 |
| iTerm2 | 255.9 MiB | 256.3 |
| Warp | 522.3 MiB | 527.8 |

The most memory that each terminal's processes held at once, of the launch's work: Lokyr's 211.5 MiB, of 49.1 at rest, the third of six.

| Terminal | Median |
|---|---|
| Ghostty | 173.1 MiB |
| Terminal.app | 179.3 MiB |
| **Lokyr** | **211.5 MiB** |
| kitty | 250.2 MiB |
| iTerm2 | 282.0 MiB |
| Warp | 542.8 MiB |

`ttybench idle`, one cycle, the wakeups, the CPU and the power that macOS bills the terminal's processes, read each second over 40 s from 20 s after the launch. Each figure is the mean of the seconds; most seconds of Lokyr and Terminal.app had no wakeup, whose median is 0. No terminal brought the CPU out of its idle state: none had a package idle wakeup.

Interrupt wakeups a second:

| Terminal | Mean | Median | p95 |
|---|---|---|---|
| **Lokyr** | **0.37 /s** | 0.00 | 1.00 |
| Terminal.app | 0.35 /s | 0.00 | 1.00 |
| iTerm2 | 5.17 /s | 4.95 | 5.98 |
| Ghostty | 17.31 /s | 15.80 | 41.02 |
| kitty | 28.76 /s | 19.88 | 78.18 |
| Warp | 60.95 /s | 57.52 | 79.53 |

The CPU, in percent of a core:

| Terminal | Mean | Median |
|---|---|---|
| **Lokyr** | **0.058 %** | 0.062 |
| Terminal.app | 0.063 % | 0.065 |
| kitty | 0.163 % | 0.154 |
| Ghostty | 0.381 % | 0.419 |
| Warp | 0.745 % | 0.577 |
| iTerm2 | 0.975 % | 0.889 |

The power that macOS bills the processes:

| Terminal | Mean | Median |
|---|---|---|
| **Lokyr** | **0.066 mW** | 0.068 |
| Terminal.app | 0.072 mW | 0.072 |
| kitty | 0.217 mW | 0.178 |
| Ghostty | 0.490 mW | 0.516 |
| Warp | 1.042 mW | 0.670 |
| iTerm2 | 2.479 mW | 2.462 |

The GPU at rest, of `ttybench gpu --workload rest`: Lokyr, kitty and Terminal.app drew nothing, of no GPU time of their own; WindowServer's time composing their windows, and the GPU's power that `powermetrics` tells for the whole system over each terminal's 10 s:

| Terminal | Its own GPU time | WindowServer's | The system's GPU power |
|---|---|---|---|
| **Lokyr** | **0 ms a second** | 0.63 ms | 0.03 mW |
| kitty | 0 ms a second | 0.94 ms | 0.50 mW |
| Terminal.app | 0 ms a second | 1.29 ms | 1.00 mW |
| iTerm2 | 1.24 ms a second | 1.79 ms | 1.13 mW |
| Ghostty | 2.17 ms a second | 3.30 ms | 3.13 mW |
| Warp | 3.79 ms a second | 3.27 ms | 10.10 mW |

## Latency

`ttybench latency`, two cycles of 100 keys each, struck at every phase of the display's refresh, 150 ms apart, a key's echo by the terminal's line discipline; from the key posted to the first frame of the window, as the window server took it, that shows its echo, of a capture of the window. A refresh lasts 16.7 ms at 60 Hz.

| Terminal | Median | p95 | p99 | Slowest |
|---|---|---|---|---|
| **Lokyr** | **17.3 ms** | 27.8 | 29.4 | 33.4 |
| kitty | 22.1 ms | 30.3 | 33.5 | 34.9 |
| iTerm2 | 25.0 ms | 33.1 | 34.1 | 52.1 |
| Warp (119 × 37) | 36.7 ms | 45.0 | 46.5 | 47.1 |
| Ghostty | 37.3 ms | 45.6 | 46.2 | 46.7 |
| Terminal.app | 37.7 ms | 45.7 | 46.9 | 55.7 |

Lokyr's keys came at the median more than a refresh sooner than Ghostty's, Warp's and Terminal.app's, its slowest of 200 at 33.4 ms, two refreshes. Ghostty 1.4.0, the same version, echoed a key at every phase in 20.2 ms in ttybench's sessions of 24 November, beside Typometer's 19.6, and in 32.2 ms beside a flood, as [ttybench's README](https://github.com/sephiroth74/ttybench#beside-typometer) tells; on this night, at rest, 37.8 and 37.0 ms in each cycle and 31 to 34 ms in the dry runs before, and 29.6 beside a flood: its keys at rest came later than that day's, of a cause not found, as its config is the same as that day's. kitty's came some 3 ms later than that day's too, and Lokyr's as in its release's session, 16.9 ms.

A check on 1 December at 06:47, of [`check-ghostty-latency`](../../tools/bench/sessions/compare/check-ghostty-latency.toml), step 5's tool and configs, Lokyr and kitty beside Ghostty, two cycles of 100 keys, the load at 1.2: Ghostty 39.5 and 40.0 ms at the median in each cycle, kitty 20.8 and 24.7, Lokyr 12.3 and 12.5, 82 % of its keys within 11 and 15 ms and 5 % past 20, where on the night 32 % came within 11 and 15 ms and 41 % past 20, a refresh later. Ghostty's figure of this comparison holds; Lokyr's is the night's, a few milliseconds above the morning's.

### Beside a flood

`ttybench latency --flood`, the same keys, a pane beside the measured one printing `yes` without pause, of the terminals that open a pane beside of their keys: Lokyr, Ghostty and kitty. iTerm2 splits no pane of a key posted to it, and Warp and Terminal.app open none of a key.

| Terminal | Median | p95 | p99 | Slowest |
|---|---|---|---|---|
| **Lokyr** | **16.8 ms** | 29.0 | 32.9 | 34.5 |
| Ghostty | 29.6 ms | 39.6 | 41.6 | 41.9 |
| kitty | 100.8 ms | 231.0 | 268.0 | 287.9 |

## Throughput

`ttybench throughput`, two cycles: a file printed on screen by `cat`, until the terminal's processes stay below 5 % of a core for 60 ms, having drawn what they took. 1 GiB of plain text and the lines of `seq 1 10000000`; 256 MiB of text of a color before each character and of wide characters, two cells each.

1 GiB of plain text:

| Terminal | Median | Slowest run | Fastest run |
|---|---|---|---|
| **Lokyr** | **320.6 MiB/s** | 316.4 | 324.8 |
| Ghostty | 316.4 MiB/s | 314.2 | 318.6 |
| kitty | 144.1 MiB/s | 144.0 | 144.1 |
| iTerm2 | 98.1 MiB/s | 97.7 | 98.4 |
| Warp | 50.6 MiB/s | 50.0 | 51.3 |
| Terminal.app | 42.9 MiB/s | 42.8 | 43.1 |

The lines of `seq 1 10000000`:

| Terminal | Median | Slowest run | Fastest run |
|---|---|---|---|
| **Lokyr** | **226.8 MiB/s** | 225.2 | 228.4 |
| Ghostty | 206.3 MiB/s | 201.9 | 210.8 |
| iTerm2 | 83.7 MiB/s | 83.3 | 84.0 |
| kitty | 44.5 MiB/s | 44.5 | 44.5 |
| Warp | 43.6 MiB/s | 43.2 | 44.0 |
| Terminal.app | 19.2 MiB/s | 19.2 | 19.2 |

256 MiB of colored text:

| Terminal | Median | Slowest run | Fastest run |
|---|---|---|---|
| **Lokyr** | **281.1 MiB/s** | 280.9 | 281.4 |
| Ghostty | 259.2 MiB/s | 258.9 | 259.5 |
| kitty | 143.7 MiB/s | 142.5 | 144.9 |
| Warp | 81.3 MiB/s | 81.3 | 81.3 |
| iTerm2 | 14.0 MiB/s | 14.0 | 14.0 |
| Terminal.app | 3.8 MiB/s | 3.5 | 4.1 |

256 MiB of wide characters:

| Terminal | Median | Slowest run | Fastest run |
|---|---|---|---|
| **Lokyr** | **322.4 MiB/s** | 321.2 | 323.7 |
| Ghostty | 312.2 MiB/s | 310.3 | 314.0 |
| kitty | 140.7 MiB/s | 140.4 | 140.9 |
| Warp | 74.3 MiB/s | 73.7 | 74.8 |
| Terminal.app | 42.1 MiB/s | 41.9 | 42.3 |
| iTerm2 | 27.5 MiB/s | 27.2 | 27.9 |

## Scrolling

A trackpad's scroll by pixels, of `ttybench scroll --by pixels`, 120 events a second over 10 s, back and forth over 200 points: a terminal that scrolls by rows, as Lokyr of its default and Ghostty, moves its text as a row's worth of pixels comes, some 16 times a second here; kitty, Warp, Terminal.app and iTerm2 moved theirs at every refresh, as Lokyr does of its smooth scrolling, the feature `smooth-scroll`, which the session measured of Lokyr alone. The frames a second count those that showed the text moved.

| Terminal | Median |
|---|---|
| kitty | 59.9 frames/s |
| Warp | 59.4 frames/s |
| Terminal.app | 59.2 frames/s |
| iTerm2 | 55.4 frames/s |
| **Lokyr** | **15.9 frames/s** |
| Ghostty | 14.8 frames/s |

Of smooth scrolling: Lokyr 60.6 frames a second, a frame at every refresh, of 2.02 ms of the CPU each.

### A frame's cost

As a trackpad's scroll draws as many frames as a terminal moves its text, the frame's cost compares of a wheel's scroll by lines, a frame each step, 20 a second for every terminal. `ttybench scroll --by lines`, one cycle: the terminal's processes' CPU time over the scroll, of every thread, the parser's and the PTY's too, by the frames that showed the text moved; of plain lines and of wide characters.

Plain lines:

| Terminal | Median |
|---|---|
| **Lokyr** | **2.54 ms** |
| kitty | 2.66 ms |
| Terminal.app | 3.01 ms |
| Ghostty | 4.36 ms |
| Warp | 4.95 ms |
| iTerm2 | 6.32 ms |

Wide characters:

| Terminal | Median |
|---|---|
| **Lokyr** | **2.50 ms** |
| kitty | 2.77 ms |
| Terminal.app | 4.25 ms |
| Ghostty | 4.37 ms |
| Warp | 4.55 ms |
| iTerm2 | 5.75 ms |

`ttybench frames`, one cycle of Instruments' Metal System Trace, the same scroll: each frame's time on the GPU, the frames that the terminal drew, those that the display showed, and those that it dropped, drawn and never shown.

| Terminal | A frame's GPU time | Frames drawn a second | Shown a second | Dropped |
|---|---|---|---|---|
| **Lokyr** | **0.27 ms** | 19.7 | 19.6 | 0 |
| kitty | 0.44 ms | 39.2 | 19.6 | 194 |
| Ghostty | 0.44 ms | 21.3 | 21.1 | 0 |
| Terminal.app | 0.46 ms | 19.6 | 19.5 | 0 |
| iTerm2 | 0.46 ms | 19.6 | 9.5 | 100 |
| Warp | 2.44 ms | 20.7 | 20.6 | 0 |

kitty drew two frames of each step, the display showing one; iTerm2 drew one of each, the display showing half.

`ttybench gpu --workload scroll --by lines`, one cycle: the GPU's time a second of each terminal's own work, then WindowServer's, which composes its windows, and the system's GPU power, of `powermetrics`.

| Terminal | Its own GPU time | WindowServer's | The system's GPU power |
|---|---|---|---|
| **Lokyr** | **19.5 ms a second** | 27.0 ms | 21.2 mW |
| Terminal.app | 25.0 ms a second | 30.9 ms | 29.4 mW |
| iTerm2 | 25.2 ms a second | 21.5 ms | 31.4 mW |
| Ghostty | 25.5 ms a second | 33.9 ms | 35.0 mW |
| kitty | 34.6 ms a second | 30.6 ms | 43.2 mW |
| Warp | 66.6 ms a second | 55.3 ms | 176.7 mW |

## The window's motion

`ttybench motion`, one run of each, of Instruments' Animation Hitches: the window dragged by its titlebar, then resized by its corner, along a sine of 200 points and 2 seconds, 120 events a second, over 10 s; the frames that the display showed, those missed, of a gap past a refresh and a half, the compositor's delay at the median, and the terminal's CPU. The window server does most of this work: of a drag, every terminal showed 57.5 to 59.8 frames a second, Lokyr the fewest by 0.1, within a run's noise.

| Terminal | A drag, frames a second | Missed | The compositor's delay | The terminal's CPU |
|---|---|---|---|---|
| Warp | 59.8 | 2 | 11.6 ms | 25.8 % |
| kitty | 59.0 | 10 | 11.9 ms | 4.3 % |
| iTerm2 | 57.9 | 20 | 11.9 ms | 5.9 % |
| Terminal.app | 57.9 | 20 | 12.1 ms | 4.0 % |
| Ghostty | 57.6 | 22 | 12.2 ms | 4.5 % |
| **Lokyr** | **57.5** | 23 | 12.4 ms | 3.4 % |

| Terminal | A resize, frames a second | Missed | The compositor's delay | The terminal's CPU |
|---|---|---|---|---|
| Ghostty | 57.9 | 20 | 10.5 ms | 27.2 % |
| iTerm2 | 57.1 | 27 | 12.5 ms | 1.2 % |
| **Lokyr** | **56.7** | 31 | 10.7 ms | 31.5 % |
| Warp | 56.4 | 34 | 10.5 ms | 38.9 % |
| kitty | 55.7 | 40 | 13.0 ms | 20.4 % |
| Terminal.app | 26.5 | 84 | 11.0 ms | 15.2 % |

A resize lays the grid out anew at each size, which the terminal draws: iTerm2's 1.2 % of the CPU suggests that it draws its grid anew once the resize ends.

## Since 21 and 22 November

[The comparison of 21 and 22 November](compare-F5a-78.md) measured Lokyr of 1.4.0's code, of the tools before ttybench and of Typometer for the latency, and Alacritty, not Warp nor Terminal.app. Its figures compare with this report's loosely: ttybench's memory counts the terminal's processes with its payload, some 2 MiB more than Lokyr alone; its latency falls at every phase of a refresh, where Typometer's synchronous mode struck at one; its throughput of the quiet is the same `cat` of 1 GiB. Lokyr's memory without the GPU's 30.3 MiB against 28.6 MB then, of Lokyr alone; its wakeups 0.37 a second against 0.35; `cat` 320.6 MiB/s against 293.5, the session's own, as Ghostty's of the same version went from 305.5 to 316.4. The CPU's energy to show `cat`, which that comparison measured of `powermetrics`, is not of ttybench, nor the latency at 120 Hz, which this session did not take.

## The sessions

Each step of [`tools/bench/sessions/compare`](../../tools/bench/sessions/compare), its session's report of every metric, as ttybench wrote it, and its page of charts beside it, `index.html`.

| Step | What it measures | Its report |
|---|---|---|
| 1 | Startup, the window beside the floor app's | [compare-1-start-2026-11-30-2311](compare-F5b-153/compare-1-start-2026-11-30-2311/report.md) |
| 2 | Startup, the first frame beside the floor app's, of Instruments' traces | [compare-2-first-frame-2026-11-30-2316](compare-F5b-153/compare-2-first-frame-2026-11-30-2316/report.md) |
| 3 | Memory at rest | [compare-3-memory-2026-11-30-2223](compare-F5b-153/compare-3-memory-2026-11-30-2223/report.md) |
| 4 | Idle | [compare-4-idle-2026-11-30-2227](compare-F5b-153/compare-4-idle-2026-11-30-2227/report.md) |
| 5 | Latency | [compare-5-latency-2026-11-30-2322](compare-F5b-153/compare-5-latency-2026-11-30-2322/report.md) |
| 5, again | Latency, a check of Ghostty's beside Lokyr's and kitty's | [check-ghostty-latency-2026-12-01-0647](compare-F5b-153/check-ghostty-latency-2026-12-01-0647/report.md) |
| 6 | Latency beside a flood | [compare-6-latency-flood-2026-11-30-2303](compare-F5b-153/compare-6-latency-flood-2026-11-30-2303/report.md) |
| 7 | Throughput, plain text and `seq`'s lines | [compare-7-output-2026-11-30-2327](compare-F5b-153/compare-7-output-2026-11-30-2327/report.md) |
| 8 | Throughput, colored text and wide characters | [compare-8-output-texts-2026-11-30-2330](compare-F5b-153/compare-8-output-texts-2026-11-30-2330/report.md) |
| 9 | A trackpad's scroll, of the base configs and of smooth scrolling | [compare-9-scroll-2026-12-01-0550](compare-F5b-153/compare-9-scroll-2026-12-01-0550/report.md) |
| 10 | A frame's time on the CPU, a wheel's scroll | [compare-10-frame-cpu-2026-11-30-2339](compare-F5b-153/compare-10-frame-cpu-2026-11-30-2339/report.md) |
| 11 | Each frame on the GPU and on the display, of Instruments' traces | [compare-11-frames-2026-12-01-0554](compare-F5b-153/compare-11-frames-2026-12-01-0554/report.md) |
| 12 | The GPU at rest and while a wheel scrolls | [compare-12-gpu-2026-12-01-0558](compare-F5b-153/compare-12-gpu-2026-12-01-0558/report.md) |
| 13 | A drag of the window, of Instruments' traces | [compare-13-motion-drag-2026-11-30-2356](compare-F5b-153/compare-13-motion-drag-2026-11-30-2356/report.md) |
| 14 | A live resize, of Instruments' traces | [compare-14-motion-resize-2026-12-01-0007](compare-F5b-153/compare-14-motion-resize-2026-12-01-0007/report.md) |

## Limits

- One machine and one display, at 60 Hz. A display at 120 Hz halves a refresh and moves the latency and the frames.
- The first frame's gaps of Ghostty and kitty are of one round each; the window's motion of one run each, and Lokyr's 23 missed frames of a drag are within a run's noise.
- A trackpad's scroll is the same events for every terminal, which scrolls them as it chooses: by rows or at every refresh.
- The steps of Instruments' traces ran under Microsoft Defender's scans of each trace, alike for every terminal; the frames' and the motion's figures may be a little lower than on a Mac without it.
