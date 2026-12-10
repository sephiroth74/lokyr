# The VT core's scroll, measured again

Measured on 2026-12-10, after the work on the VT core's scroll: the print of a short line, a line's CR LF handed over in one call, a new row's push, and the way a scroll region scrolls kept as its margins change. Two comparisons, each in one session of the Mac left alone:

- **The VT core alone**, headless: `d9ad8429`, the commit before the work, against the head of `feature/scroll`, `6fd46e8b`, of `lokyr-throughput` against `alacritty_terminal` 0.26.0, of criterion's benches of the core and of the search, and of the instructions that callgrind counts.
- **The app**, of [ttybench](https://github.com/sephiroth74/ttybench): A is 1.8.0's tag built into a bundle, 1.8.0 (202612100630); B is the bundle of the head's code, 1.8.0 (202612101450). Both are signed alike, and neither is notarized.

Each session's report and records are in [scroll-PF-06](scroll-PF-06/), the VT core's tables in [scroll-PF-06/core](scroll-PF-06/core/).

## Method

- **The VT core's throughput**: `lokyr-throughput --runs 5` of vtebench's twelve scenarios and of `cat` of 1 GiB of source code, the bytes fed in reads of 64 KiB into a terminal of 120 by 40 of 10 000 lines of scrollback, each the median of 5 runs, in the order base, head, head, base, 30 s before each pass; each build's value is the mean of its two passes.
- **criterion's benches**, 43 of the core and of the search: the base saving its baseline, then the head against it, 30 s before each. One pass a side, so that a drift of the machine between the two shows as a change: the search's code is the same in both, and it came out 1.0 to 3.5 % slower, which tells that pass's drift.
- **The instructions**: the CI's `instructions` benchmark, callgrind's count of vtebench's scenarios, of kitty's tests of CSI sequences and of unique clusters, and of `cat`'s text, in the Linux container, against the base's counts.
- **The app**, a patch's tier of ttybench 0.4.1: the quick check, then `2-idle`, `4-output` and `5-scroll`, each a session of its own balanced orders, AB BA BA AB, and the same pause of 2 s before each run; then `4-output` again alone, of 8 cycles all run. The config is the releases' of the least work: Menlo at 13 points, 120 × 40 cells, no ligatures, a cursor that doesn't blink, an opaque window, no quick tip, no windows restored, smooth scrolling and Blocks off. Each copy keeps its state and installed plugins in a folder of its own.
- **The other measures were not taken**: the work changes the VT core alone, none of the launch, the first frame, the keys' path nor the window's motion; the quick check's round of the latency and the memory stands for them.

## What the sessions found

- **The VT core's scroll is faster in every scrolling scenario**: the bottom region, of every row but the last, 48.9 % faster, at 0.95 of `alacritty_terminal`'s rate from 0.64; the whole screen 42.5 %; the top region 38.0 %; the small regions 27.5 and 29.6 %; `cat` 15.5 %. No scenario is slower beyond the spread of its two passes: `cursor_motion` 0.7 % slower, its head's passes 2.6 % apart.
- **The instructions agree**: every one of the CI's inputs takes fewer, none more; the bottom region 30.7 % fewer, the whole screen 28.7 %, `cat` 21.3 %. A line of 8 characters, as `seq`'s lines are, takes 469 instructions of the whole screen's scroll, from 655 before the work, 28 % fewer.
- **criterion's benches** move within 2 % either way, that pass's drift as the search tells it, but `feed/moves`, the bytes of cursor moves fed in reads, 5.6 % slower: 2.170 ms at the head, as `terminal/moves` and `noting/moves` of the same bytes, 2.173 and 2.198 ms, where the base's was 2.055 ms, 5 % faster than its own `terminal/moves`, 2.170. The instructions of `cursor_motion` are 0.7 % fewer and the throughput's within its spread: the base's lead was not of less work.
- **The app is 1.8.0's in every measure taken**: the output of plain text, colored text, wide characters and the lines of numbers, within 0.7 % and within the noise, of 8 runs a copy; the scrolls by rows, by pixels and smooth, and a frame's time on the CPU; the window at rest; the memory; a key's latency in the quick check.
- **The lines of numbers print no faster in the app**, 220.7 MiB/s against 222.3, though the VT core does 28 % less work for each and takes them at some 700 MiB/s alone: what bounds the app's output of short lines is not the VT core's share.
- **The quick check stopped the first session** on the interrupt wakeups at rest: 0.30 a second of A against 0.40 of B, 0.10 more, past the release measure's tolerance of 0.05 and within the budget of 0.5, of 10 s twice a copy. The second session's quick check found the same, 0.30 against 0.40, and `2-idle`, of 30 s a run, found B at 0.33 against A's 0.36, within the noise. The work adds nothing that runs at rest. 1.7.1's A/B, on 4 December, stopped the same way, 0.30 against 0.40, of a copy built that day, and its `2-idle` found B at 0.33, within the noise.
- **The first quick check told a frame's time on the CPU 0.03 ms longer**, 2.70 against 2.67 ms of a wheel's scroll by rows, beyond the noise of its runs and within the release measure's tolerance; the second told it 0.03 ms shorter, 2.64 against 2.67, and `5-scroll` within the noise of every scroll. The first also told the memory 0.13 MiB smaller, the second 0.10 MiB larger, within the noise.
- **The quick checks told plain text 0.6 % and 2.9 % slower**, of 256 MiB and two runs a copy, the second beyond the noise of those runs alone; the second session's `4-output`, stopped after two cycles once its budget was decided, 2.3 % slower. Run again alone of its 8 cycles, B's plain text was A's: 309.4 against 310.3 MiB/s, their means 310.7 each.
- **One run of the 64 failed**: B's second plain text, no payload within 120 s, of no crash nor log of Lokyr's; the dry session of 1.8.0's A/B, on 9 December, failed one of 1.7.1's runs the same way, a drag's. B's plain text is of 7 runs.

## Machine

- Apple M5 Pro, macOS 27.2.1, on AC power; a Dell P2721Q at 60 Hz, at a scale of 2, looking like 2560 × 1440 points.
- Rust 1.100.1, release builds.
- The load average 1.0 to 3.7 through ttybench's steps, of the system's work, an editor and an IDE open, as each session's runs' table tells.

## Results

### The VT core, MiB/s

The mean of two passes of `lokyr-throughput`, each the median of 5 runs.

| Input | `d9ad8429` | Head | Change | Ratio to `alacritty_terminal`, before | After |
|---|---:|---:|---:|---:|---:|
| `cat` of 1 GiB | 934.5 | 1,078.9 | +15.5 % | 4.16 | 4.79 |
| light_cells | 4,411.5 | 4,598.6 | +4.2 % | 13.36 | 13.99 |
| medium_cells | 335.2 | 351.6 | +4.9 % | 1.24 | 1.30 |
| dense_cells | 556.5 | 567.5 | +2.0 % | 1.24 | 1.34 |
| sync_medium_cells | 341.7 | 367.5 | +7.6 % | 1.16 | 1.23 |
| unicode | 403.9 | 406.6 | +0.7 % | 1.02 | 1.01 |
| cursor_motion | 487.9 | 484.6 | −0.7 % | 1.17 | 1.21 |
| scrolling | 172.6 | 245.9 | +42.5 % | 1.72 | 2.41 |
| scrolling_fullscreen | 3,960.4 | 4,523.8 | +14.2 % | 13.05 | 14.77 |
| scrolling_top_region | 146.5 | 202.1 | +38.0 % | 3.19 | 4.44 |
| scrolling_bottom_region | 156.7 | 233.2 | +48.9 % | 0.64 | 0.95 |
| scrolling_top_small_region | 128.2 | 163.6 | +27.5 % | 1.60 | 2.02 |
| scrolling_bottom_small_region | 124.0 | 160.8 | +29.6 % | 1.59 | 2.05 |

### The instructions, against `d9ad8429`

| Input | Change |
|---|---:|
| scrolling_bottom_region | −30.7 % |
| scrolling | −28.7 % |
| scrolling_top_region | −23.6 % |
| `cat` | −21.3 % |
| scrolling_bottom_small_region | −19.5 % |
| scrolling_top_small_region | −18.5 % |
| scrolling_fullscreen | −18.2 % |
| kitty's CSI sequences | −7.0 % |
| kitty's unique clusters | −6.3 % |
| medium_cells | −3.2 % |
| sync_medium_cells | −3.1 % |
| cursor_motion | −0.7 % |
| light_cells | −0.6 % |
| unicode | −0.5 % |
| dense_cells | −0.0 % |

### The app

| Measure | 1.8.0 | Head | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| 1 GiB of plain text on screen, to the quiet, 8 cycles | 310.3 MiB/s | 309.4 MiB/s | −0.9, −5.5 … +6.5 | ≥ 284.8 MiB/s ✔ both |
| Colored text, 8 cycles | 283.6 MiB/s | 283.1 MiB/s | −0.5, −2.2 … +3.4 | |
| Wide characters, 8 cycles | 331.5 MiB/s | 330.3 MiB/s | −1.2, −4.0 … +2.2 | |
| The lines of `seq 1 10000000`, 8 cycles | 222.3 MiB/s | 220.7 MiB/s | −1.6, −4.2 … +1.1 | |
| At rest, interrupt wakeups | 0.36/s | 0.33/s | −0.03, −0.19 … +0.11 | ≤ 0.5/s ✔ both |
| At rest, package idle wakeups | 0/s | 0/s | ±0 | 0 ✔ both |
| At rest, its CPU | 0.052 % | 0.052 % | ±0.000, −0.003 … +0.001 | |
| A wheel's scroll by rows of plain text, a frame on the CPU | 2.63 ms | 2.68 ms | +0.04, −0.08 … +0.08 | |
| Of wide characters | 2.57 ms | 2.58 ms | +0.01, −0.03 … +0.13 | |
| A trackpad's scroll by pixels, a frame on the CPU | 3.88 ms | 3.85 ms | −0.03, −0.09 … +0.06 | |
| A smooth scroll, a frame on the CPU | 2.04 ms | 2.06 ms | +0.02, −0.02 … +0.03 | |
| A smooth scroll, frames a second | 60.69 | 60.69 | ±0.00, −0.10 … +0.10 | |
| Memory, the processes' footprint without the GPU's, of the quick check | 31.51 MiB | 31.61 MiB | +0.10, −0.14 … +0.34 | ≤ 35 MiB ✔ both |
| Latency, a key to its echo, p50, of the quick check | 11.61 ms | 11.82 ms | +0.20, −0.29 … +0.52 | ≤ 33.3 ms ✔ both |

## The files

The VT core's, in [scroll-PF-06/core](scroll-PF-06/core/):

- [throughput-base-1.md](scroll-PF-06/core/throughput-base-1.md), [throughput-head-1.md](scroll-PF-06/core/throughput-head-1.md), [throughput-head-2.md](scroll-PF-06/core/throughput-head-2.md) and [throughput-base-2.md](scroll-PF-06/core/throughput-base-2.md): `lokyr-throughput`'s four passes, in the order that they ran.
- [instructions.txt](scroll-PF-06/core/instructions.txt): callgrind's counts against the base's.
- [criterion-base-save.txt](scroll-PF-06/core/criterion-base-save.txt) and [criterion-head-vs-base.txt](scroll-PF-06/core/criterion-head-vs-base.txt): criterion's two passes.

Each session's report, of ttybench, in the order that they ran:

- [patch-2026-12-10-1722](scroll-PF-06/patch-2026-12-10-1722/release.md): the first quick check, [its report](scroll-PF-06/patch-2026-12-10-1722/check/report.md), which stopped on the wakeups at rest.
- [patch-2026-12-10-1745](scroll-PF-06/patch-2026-12-10-1745/release.md): the quick check again, [its report](scroll-PF-06/patch-2026-12-10-1745/check/report.md), then the steps past it:
  - [ab-2-idle](scroll-PF-06/patch-2026-12-10-1745/ab-2-idle/report.md): a window at rest, three cycles;
  - [ab-4-output](scroll-PF-06/patch-2026-12-10-1745/ab-4-output/report.md): the output, two cycles;
  - [ab-5-scroll](scroll-PF-06/patch-2026-12-10-1745/ab-5-scroll/report.md): the scrolls, four cycles.
- [pf06-4-output-2026-12-10-1819](scroll-PF-06/pf06-4-output-2026-12-10-1819/report.md): the output again, its eight cycles, whose figures the results give.
