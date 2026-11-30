# Performance and memory

## Principles

- **Budgets are requirements**: every metric has a numeric target, and a regression fails CI just like a failing test.
- **Measure first**: no optimization without a benchmark that justifies it and then protects it.
- **Idle means zero**: no frames, timers or wakeups when nothing changes.
- **What you can't see costs nothing**:
  - hidden panes are not drawn;
  - unused plugins are not loaded;
  - occluded windows draw nothing, and keep one drawable alone, the one that shows their last frame.
- **Memory is accounted per category**: heap, GPU and mappings are tracked separately, because a single total hides problems.

## Budgets

Figures are for Apple Silicon (M-series), release builds. Every release is measured against them before it ships; changing one is an explicit decision, never a silent one. The [F0 baseline](bench/baseline-F0.md) of existing terminals revised the startup, footprint and idle budgets. Every release's measures stand side by side in [the releases' table](bench/RELEASES.md), with the features that each brought and what they cost.

| Metric | Target | How it is measured |
|---|---|---|
| First presented frame | Warm, ≤ 35 ms past the first window of a minimal AppKit app, at the median, measured in the same session, since 31 October 2026, as a fixed 200 ms could not be measured: the minimal app alone took 193 to 226 ms on one machine on one day; cold, ≤ 1 s at the 90th percentile, after `sudo purge`, as [the startup's measures](bench/startup-F2-53.md) set it | The process's start → `addPresentedHandler`, with `lokyr-bench startup --first-frame`; for other terminals, `lokyr-bench startup`, which times the first window on screen; `wp_presentation` on Linux |
| Key → presented frame, at 120 Hz | p50 ≤ 2 frames, p99 ≤ 4.5, set on 31 October 2026 from [the latency's measures](bench/latency-F2-54.md), where macOS's composition now and then takes 24 ms from a frame's commit to the display; one extra frame allowed next to a pane flooding output | `NSEvent.timestamp` → presentation time, with `lokyr --bench latency` |
| Idle | 0 package idle wakeups/s and ≤ 0.5 interrupt wakeups/s, once the cursor stops blinking (15 s after the last key or output, by default); while it blinks, ≤ 2/s at the default interval, faded or not, and with blinking text, as the window server blinks the cursor's layer and the blinking text's without the app, as [the idle's measures](bench/idle-memory-F2-55.md) show | `lokyr-bench idle`: package idle wakeups, which `top -stats idlew` shows, and interrupt wakeups; `powermetrics`; `voluntary_ctxt_switches` deltas on Linux |
| Footprint excluding GPU memory | ≤ 35 MB with 1 window and 1 pane; ≤ 1 MB per additional pane; ≤ 2 MB per active Luau plugin; back to baseline ±2 MB after closing tabs | `lokyr-bench memory`: `phys_footprint` minus the GPU categories of `footprint`; on Linux PSS and heaptrack, never RSS |
| Scrollback | ≤ configured limit + 5%; ≈ 8 B per cell | memory tests in CI |
| GPU memory (accounted separately) | 2 BGRA8 `framebufferOnly` drawables per window (≈ 31 MB each at 3456×2234), three with the build's feature `three-drawables`, none per pane, of which a window that others cover keeps one, the one that shows its last frame, and a window that its session hides one at most; Metal's own memory while frames are drawn, about 85 to 95 MB on an M5 Pro, whatever the window's size, which the driver keeps and the system can take back about two seconds after the last frame, is any Metal app's, not counted against the budget; the glyph atlas, shared by every window, at most 32 MB: a grayscale texture up to 4096² and a color one up to 2048² | The GPU categories of `lokyr-bench memory`; Instruments (Metal System Trace); DRM `fdinfo` on Linux |
| Throughput | Within 10% of the faster of Ghostty and Alacritty, but in vtebench's bottom region, with its lines of one character | vtebench; `cat` of a 1 GB file, headless and on screen |
| CPU per frame | ≤ 2 ms p99 (4K, 4 panes); a frame that draws glyphs that the atlas lacks, ≤ 10 ms, of which it starts looking up faces for 2 ms and draws glyphs for 2 ms at most, the rest left to the frames after, set on 31 October 2026 from [the glyphs' measures](bench/glyphs-F2-146.md) | `tracing` spans + signposts; `lokyr --bench output` |
| Luau plugin activation | ≤ 5 ms, compilation included | `just bench-luau`: a fresh VM's making, its code's compilation and its `activate`, of the template that `sleip new` makes and of a plugin of 2000 lines, in both executions, and its VM's heap |

## Where Lokyr stands

Lokyr 1.6.1, of 29 November 2026, against its budgets, of [its A/B against 1.6.0](bench/ab-F5b-128.md) and [its notarized DMG's startup](bench/startup-F5b-128.md), and against the other terminals of [the comparison of 21 and 22 November 2026](bench/compare-F5a-78.md), of 1.4.0's code and each terminal's version of that day. [The releases' table](bench/RELEASES.md) holds these figures for the last eight releases.

| Measure | 1.6.1 | Budget | Against the other terminals |
|---|---|---|---|
| Startup, its window after the window of ttybench's floor app, launched alike | 59.0 ms of [the release's notarized DMG](bench/startup-F5b-128.md), 1.6.0's 73.5 in the same session; 29.2 against 40.7 of bundles in the A/B | ≤ 70 ms | The first window in 253 ms of 1.4.0's code, the first of five; Alacritty 271 ms |
| A key to its echo on screen at 60 Hz, of ttybench, median and 99th percentile | 16.9 and 28.6 ms | ≤ 33.3 and ≤ 75 ms | By Typometer, 22.4 and 29.5 ms of 1.4.0's code, the first of five at both; Alacritty 23.6 at the median, kitty 33.1 at the 99th percentile |
| Memory at rest, without the GPU's | 28.6 MB | ≤ 35 MB | The least of five; Alacritty 31.3 MB |
| Interrupt wakeups at rest | 0.33 a second, and no package idle wakeup | ≤ 0.5 a second | As Alacritty's, 0.33, the least of five with it; 0.35 of 1.4.0's code in the comparison |
| `cat` of 1 GiB of ASCII on screen | 324.2 MiB/s, of ttybench | ≥ 275 MiB/s | Ghostty 305.5 MiB/s in the comparison, of another day; 293.5 of 1.4.0's code there, the second of five |
| The CPU's energy to show that GiB | — | — | 16.8 J in the comparison, the least of five; kitty 42.2 J |
| A frame on the CPU, ASCII, 99th percentile | 0.447 ms | ≤ 2 ms | — |
| Scrolling by pixels, a trackpad's swipe, the frames a second | 60.7 at 60 Hz, a frame at 99.1 % of the refreshes; 123.3 at 120 Hz and 98.6 %, of [1.4.0's sessions](bench/ab-F5a-78.md#scrolling-by-pixels) | — | — |

The figures of one session compare within it alone: a session's load and display move them by a few percent, which is why each release's A/B measures the release before beside it.

## How to measure

**Startup**
- **Lokyr**: `lokyr --bench startup` records when the process started (`proc_pidinfo`) and when the drawable's first `addPresentedHandler` fires. It then exits and prints JSON. `lokyr-bench startup --app target/Lokyr.app --first-frame` runs it 10 times after 2 warmup runs, and summarizes it as below.
- **The floor**: `lokyr-bench startup --app <minimal app>`, in the same session, as the warm budget is the gap to it: a minimal AppKit app that opens one empty window, as the F0 spike's `Spike.app`. A scanner that looks at each launch, as an antivirus's, and the power source move both together.
- **Any app**: `lokyr-bench startup --app <path> [--runs <n>] [--warmup <n>]`:
  - launches the app through LaunchServices, as the Dock does, 10 times after 2 warmup runs;
  - times its first window on screen from the process start, by polling the window server. This approximates the first presented frame, and works for any terminal;
  - prints the median, the 90th percentile and the spread: the range from the 10th to the 90th percentile, as a fraction of the median;
  - needs the app not to be running, and the app takes the focus at every launch.
- **Cold**: after `sudo purge` on macOS, or after dropping the page cache on Linux. `lokyr-bench startup --cold --warmup 0` runs `sudo purge` before each launch, after a `sudo -v`. Cold, a window shows before its first frame, as the font and the shaders come from the disk: the first window understates the startup.

**Latency**
- **In the app**: for every key press, `NSEvent.timestamp` is compared with the presentation time (`MTLDrawable.presentedTime`) of the first frame with new output after it. `lokyr --bench latency [--keys <n>] [--flood]` opens a window whose program echoes the keys, `cat` in raw mode, and prints a histogram as JSON as it quits: of `n` keys that it posts to its own queue of events, one every 40 to 62 ms, or of those typed in it; with `--flood`, beside a window that `yes` floods.
- **External check**: an occasional run with Typometer or a high-speed camera calibrates the internal measurement.

**Idle**
- macOS:
  - `lokyr-bench idle --pid <pid> [--interval <ms>] [--duration <s>]` reads the wakeup counters of `proc_pid_rusage` every second, over 60 s by default.
  - The budget limits two counters: package idle wakeups, which bring the CPU out of idle and which `top -stats idlew` shows, and interrupt wakeups, which count every wakeup caused by an interrupt, such as a timer, whether the CPU was idle or not.
  - `powermetrics --samplers tasks` gives the picture of the whole system.
- Linux: the change in `voluntary_ctxt_switches` in `/proc/<pid>/status` over 60 s.

**Memory**
- **macOS**:
  - `lokyr-bench memory --pid <pid> [--interval <ms>] [--duration <s>]` samples `phys_footprint` through `proc_pid_rusage`, and subtracts the GPU memory that `footprint -j` reports by category: IOSurface, IOAccelerator, and the graphics ledger (`… (graphics)`), which includes GPU memory the process owns without mapping it. It works on any process of the same account, so it measures other terminals too.
  - `footprint <pid>` and `vmmap -summary <pid>` give the details.
  - In the app, `task_info(TASK_VM_INFO)` → `phys_footprint`, shown in a debug overlay and over IPC.
- **Linux**:
  - PSS from `/proc/<pid>/smaps_rollup`. Never RSS, which counts shared pages more than once.
  - heaptrack for allocations.
  - DRM `fdinfo` (`drm-memory-*`) for the GPU.
- **GPU on macOS**: Instruments, Metal System Trace.

**Throughput**
- Alacritty's vtebench, with the standard scenarios.
- `lokyr-replay --bench <file>`: parsing only, headless.
- On screen:
  - `cat` of a 1 GB file;
  - `seq 1 10000000`;
  - dense colored (SGR) output;
  - CJK text and emoji.

**CPU per frame**: `tracing` spans and `os_signpost` (Instruments *Points of Interest*) for each phase: snapshot, shaping, display list, encoding, present.
- **A list of the interface**: `cargo test --release -p lokyr-app --test list_frame -- --ignored --nocapture` times the frames of a list that scrolls, of 100 000 rows and of 1 000, in the system's font: its rows' layout, the plugin's render of the items that it asks for, and the paint. On an M-series Mac on 3 November 2026, about 25 µs a frame of either, 140 µs at most past the first, which draws the glyphs.

## Benchmarks and CI

| Level | Tool | Where | Threshold |
|---|---|---|---|
| Micro: parser per scenario, cell writes, style dedup, reflow, search over 100k and 1M lines, shaping cache | `criterion` | locally and on the dedicated Mac | report |
| Instruction counts of vtebench's scenarios and of text as `cat` prints it, against those of the commit that a push or a pull request starts from | `gungraun` (callgrind), `just instructions` | Linux CI (valgrind does not run on Apple Silicon) | +3% blocks |
| End-to-end: startup, latency, idle, memory, output, frames on the CPU, the window's motion, scrolling | `lokyr-bench`, `lokyr --bench`, Typometer | each release's A/B on a Mac, against the release before, in one session of balanced orders | a budget missed, or a cost past the session's spread, is fixed or decided before the release |
| Memory: opening and closing tabs, full scrollback | integration tests | macOS and Linux CI | the budgets above |
| The bundle's and the disk image's sizes | the release's build | each release | told in its notes |

Every release's results are kept in [`releases.json`](bench/releases.json) and shown side by side in [the releases' table](bench/RELEASES.md), with their charts, so trends are visible and not just jumps.

## Techniques and the budgets they serve

| Technique | Budget |
|---|---|
| 8-byte cells, deduplicated styles, pages recycled from a pool | Memory, throughput |
| Fast path for printable ASCII, written straight into the cells | Throughput |
| Unicode properties in one table lookup | Throughput |
| Grid lock taken per slice and released fairly | Latency under load |
| Copying only the visible rows that changed | CPU per frame |
| One GPU surface per window, and the cursor's layer, and the blinking text's while it shows; 2 drawables; one kept when occluded | GPU memory |
| Display link running only when there is work; immediate draw after idle | Idle, latency |
| Per-run shaping cache, shared glyph atlas | CPU per frame, memory |
| Luau plugins loaded only when needed; no VM before the first one | Startup, memory |
| A plugin watchdog that steps in only at the deadline, and runs only while a plugin executes | Idle, CPU per frame |
| No async runtime in the app | Memory, startup |
| System allocator; mimalloc only if measurements justify it | Memory |

## Comparing with other terminals

To compare Lokyr fairly with Ghostty, Alacritty, kitty, WezTerm and iTerm2:
- same machine, on AC power;
- same font, same font size, same window size in pixels;
- release builds, with ligatures and blur disabled everywhere;
- same shell, without a complex prompt;
- multiple runs, reporting median and spread;
- terminal versions recorded alongside the results.

[The comparison of 31 October 2026](bench/compare-F2-134.md) takes these conditions, and more, with the tools of each measure; [the comparison of 13 November 2026](bench/compare-F3-268.md) and [the comparison of 21 and 22 November 2026](bench/compare-F5a-78.md), of 1.4.0's code, take them again, of every terminal's version of each day. The README's charts are of the latest.
