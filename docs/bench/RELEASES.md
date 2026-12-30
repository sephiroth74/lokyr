# The releases' benchmarks side by side

The last eight releases' measures, at a glance and in one table, each column of the A/B that measured it against the release before, at the conditions of [compare-F2-134](compare-F2-134.md): Menlo at 13 points, 120 × 40 cells, an opaque window, the main display at 60 Hz. Each release's notes tell the features that it brought and what they cost, as its session found. Each release's session adds its values, the window's motion among them, and its cells of the table of every measure with their notes, to [releases.json](releases.json), the data of the summary, the charts and the table below, which `just release-charts` draws again, and its features and their costs here; and takes the oldest release's away, which that release's own report keeps.

From 1.1.0 the sessions run of [a config of the least work](ab-F3b-20/config.toml) beside the terminal's own, no blinking nor ligatures, an opaque window, no quick tip, the same for every release from there, and 1.1.0's of the built-in display at 120 Hz: its column tells its latency, throughput and startup against 1.0.0's of its session, and the summary and the charts take its measures at rest alone, which neither the config nor the display moves. 1.2.0's session is of the display at 60 Hz again, of that config: its latency and its throughput join the charts, of a config that does less than the one before 1.1.0, as no blinking, which the releases before do not share; the startup's gap stays out of them, of a minimal app some 15 to 30 ms faster in the sessions from 1.1.0 on than before. 1.3.0's session is of a Dell U3417W at 60 Hz and a scale of 1, which halves the GPU's memory of both versions and takes away some of a live resize's missed refreshes, 1.2.0's 20 and 15 there against 33 and 31 in its own session; its minimal app started in 207 to 218 ms, as in the sessions before 1.1.0's, and its startup's gap joins the charts again. 1.4.0's session is of a Dell P2721Q at 60 Hz and a scale of 2, as 1.2.0's; its minimal app started in 170 to 195 ms, 15 to 40 ms quicker than before, which took the startup's gap of both versions past its budget, and its output on screen was slower for both, `cat` 266 and 270 MiB/s against 315 for both on that display in 1.2.0's session. [The startup and the output at rest](rest-F5a-123.md) took them again, and its values are the summary's, the charts' and the table's: its minimal app started in 217 to 230 ms, 1.3.0's notarized app's gap 30.7 ms, as a copy not notarized started 12.5 ms later in that session; 1.4.0's startup is of [its release's DMG against 1.3.0's](startup-F5a-79.md), both notarized.

1.5.0's session is of [ttybench](https://github.com/sephiroth74/ttybench), the toolkit that measures any terminal alike, [ab-F5b-20](ab-F5b-20.md): 1.4.0's tag of a bundle against 1.5's bundle, signed alike and neither notarized, on a 5K display at 60 Hz and a scale of 2 from its latency on. Its latency is of ttybench's capture of the window and of keys at every phase of the refresh, its wakeups at rest the mean of intervals of a second 20 s after the launch, its throughput to the quiet of a window of 120 × 40 cells, its window's motion of that window, which tell other figures than the releases' before of their tools: 1.4.0's values of that session are its column's notes, which the summary compares 1.5.0 with, and the trends between 1.4.0's column and 1.5.0's mix the two methods. The startup and its gap to the minimal app are of [the releases' notarized DMGs](startup-F5b-21.md), as 1.4.0's, whose gap was past its budget for both versions there, 1.4.0's DMG's 20.8 ms of 22 November 54.6 in that session, a gap that [a later session](startup-F5b-45.md) found within its budget after a restart and past it again within the same session, as the minimal app's launch moved of the Mac's state, Lokyr's first frame falling on the display's refreshes and the minimal app's window not; the memory without the GPU's and a frame on the CPU are of `lokyr-bench`, as before; the translucent window's motion and the scroll's CPU were not measured.

1.6.0's session is of ttybench too, [ab-F5b-67](ab-F5b-67.md): 1.5.0's tag of a bundle against 1.6's bundle, signed alike and neither notarized, on a 4K display at 60 Hz and a scale of 2, a display that the sessions before had not, which gave both versions a shorter latency than 1.5.0's session, 11.4 ms at the p50 for both. Its startup is of [the releases' notarized DMGs](startup-F5b-68.md), at rest: ttybench's launch to the window and its gap to the floor app's window, the releases' startup gap from 1.6.0 on, past its budget for both versions there, 1.6.0's 4.4 ms shorter than 1.5.0's, within the noise; and `lokyr-bench`'s first frame and its gap to the minimal app's first window, as before. The memory without the GPU's, a frame on the CPU and `seq` are of `lokyr-bench`, as before.

1.6.1's session is of ttybench too, [ab-F5b-128](ab-F5b-128.md): 1.6.0's tag of a bundle against 1.6.1's bundle, signed alike and neither notarized, on the display of 1.6.0's session. Its startup is of [the releases' notarized DMGs](startup-F5b-128.md), at rest, of ttybench alone: the launch to the window, 13.8 ms sooner than 1.6.0's, and the gap to the floor app's window, 59.0 ms against 73.5, within the budget for 1.6.1 alone, a change within that session's noise that the A/B of bundles told beyond it, 29.2 ms against 40.7; `lokyr-bench`'s first frame and its gap to the minimal app were not measured. The memory without the GPU's, a frame on the CPU and `seq` are of `lokyr-bench`, as before.

1.6.2's session is of ttybench too, [ab-F5b-156](ab-F5b-156.md): 1.6.1's tag of a bundle against 1.6.2's bundle, signed alike and neither notarized, on the display of 1.6.1's session, of the two steps that its one change could move, the output on screen and the latency: 1.6.2 changes how the terminal takes a program's cursor moves alone. Its other cells are 1.6.1's, not measured again, as 1.6.2 changes no code that they measure, and its column joins the charts of those two steps alone.

1.7.0's session is of ttybench too, [ab-F5b-125](ab-F5b-125.md): 1.6.2's tag of a bundle against 1.7's bundle, signed alike and neither notarized, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2. Its startup is of [the releases' notarized DMGs](startup-F5b-125.md), at rest, of ttybench alone: the launch to the window, 1.6.2's within 3 ms, and the gap to the floor app's window, 94.7 ms against 87.9, within the noise and past the budget for both, as of the bundles in the A/B, 87.6 against 78.3. Its window's motion was not compared with the releases before: both versions drew about half the frames of 1.6.1's session, of the Mac's state that day, within each other's noise, and its cells are empty.

From 1.7.0 every measure is of ttybench alone, of [Lokyr's sessions](../../tools/bench/sessions), the tools that measured before it gone. Four measures come anew from there, each of the way that ttybench measures any terminal: the first frame's gap to the floor app's first frame, of Instruments' trace; the memory without the GPU's of the terminal's processes, its shell and ttybench's payload too, where the earlier figure was Lokyr's alone; and a frame's time on the CPU of a wheel's scroll, of plain and of wide text, of every thread, where the earlier figures timed the main thread's phases of steady output. The earlier measures keep their values to 1.6.x as their history. `seq`'s throughput and the translucent window's motion keep their rows, of ttybench's lines of numbers and of its feature `blur`.

1.7.1's session is of ttybench too, [ab-F5b-191](ab-F5b-191.md): 1.7.0's tag of a bundle against 1.7.1's bundle, signed alike and neither notarized, on the display of 1.7.0's session. It is the first release measured in tiers: the quick check, then the steps of the areas that its fixes touch, the latency, the output, the scrolls and a window at rest. Its other cells are empty, as 1.7.1 changes no code that they measure, and the summary tells the last release that took each. Its startup is of [the releases' notarized DMGs](startup-F5b-192.md), at rest, of ttybench alone: the launch to the window, 1.7.0's within 1.1 ms, and the gap to the floor app's window, 54.1 ms against 50.9, within the noise and within the budget for both, where 1.7.0's own session of 2 December found 1.7.0's candidate at 94.7.

1.8.0's session is of ttybench too, [ab-F5b-187](ab-F5b-187.md): 1.7.1's tag of a bundle against 1.8's bundle, signed alike and neither notarized, on the display of 1.7.0's session, as a minor's tiers: the quick check, then the steps of the areas that 1.8 touches, the startup and the memory, a window at rest, the latency, the output, the scrolls and the window's motion. The first frame's trace was left out, and its cell is empty. Its window's motion drew 56 to 58 frames a second for both versions, as 1.6.1's session did, and its cells join the table again. Its startup is of [the releases' notarized DMGs](startup-F5b-187.md), at rest, of ttybench alone: the launch to the window, 295.2 ms against 288.6, and the gap to the floor app's window, 53.2 ms against 50.4, both within the noise, the gap within the budget for both; the shell ran its first command 11.1 ms later, an interval just past 0, which the A/B found none of.

1.8.1's session is of ttybench too, [ab-F5b-274](ab-F5b-274.md): 1.8.0's tag of a bundle against 1.8.1's bundle, signed alike and neither notarized, on the display of 1.7.0's session, as a patch's tiers: the quick check, then the steps of the areas that its fixes touch, a window at rest, the output and the scrolls. Its latency's p50 and its memory are the quick check's, of two runs, its latency's p99 left empty of too few keys; the first frame and the window's motion were not measured again, as 1.8.1 changes no code that they measure, and their cells are empty. Its first quick check stopped on the wakeups at rest, 0.50 a second against 0.35 of two runs of 10 s, which the window at rest's step of 30 s a run found within the noise, 0.33 against 0.35. Its startup is of [the releases' notarized DMGs](startup-F5b-274.md), at rest, of ttybench alone: the launch to the window, 297.0 ms against 300.5, and the gap to the floor app's window, 53.0 ms against 52.7, both within the noise, the gap within the budget for both.

1.9.0's session is of ttybench too, [ab-F5b-305](ab-F5b-305.md): 1.8.1's tag of a bundle against 1.9's bundle, signed alike and neither notarized, on a 4K display at 60 Hz looking like 3008 × 1692 at a scale of 2, a display that the sessions before had not, as a minor's tiers: the quick check, then the steps of the areas that 1.9 touches, the startup and the memory, a window at rest, the latency and the output. The scrolls, the window's motion and the first frame's trace were left out, as 1.9 changes nothing of them beyond what the steps measure, and their cells are empty. Its startup is of [the releases' notarized DMGs](startup-F5b-305.md), at rest, of ttybench alone: the launch to the window, 314.7 ms against 316.1, and the gap to the floor app's window, 81.1 ms against 78.1, both within the noise. The gap is past the budget for both versions, of the Mac's state: 1.8.1's code took 53.0 ms on 12 December, and the Mac now starts the shell's processes some 155 ms later for both. One round of 1.9.0 of 25 ran no command within 30 s, its run's rounds missing.

1.9.1's session is of ttybench too, [ab-F5b-326](ab-F5b-326.md): 1.9.0's tag of a bundle against 1.9.1's bundle, signed alike and neither notarized, on the 4K display at 60 Hz looking like 2560 × 1440 at a scale of 2, as a patch's tiers: the quick check, then the steps of the areas that its fixes touch, the latency, the output and the scrolls. Its memory and its wakeups at rest are the quick check's, of two runs, its wakeups of 10 s a run, 0.40 a second for both copies, where 1.9.0's step of 30 s a run found 0.33. The window's motion and the first frame's trace were left out, as 1.9.1 changes no code that they measure, and their cells are empty. Its startup is of [the releases' notarized DMGs](startup-F5b-326.md), at rest, of ttybench alone: the launch to the window, 316.7 ms against 318.2, and the gap to the floor app's window, 72.1 ms against 69.9, both within the noise, the gap at the budget for both, 2.1 ms past it for 1.9.1 and 0.1 ms within it for 1.9.0.

1.10.0's session is of ttybench too, [ab-F5b-368](ab-F5b-368.md): 1.9.1's tag of a bundle against 1.10's bundle, signed alike and neither notarized, on the 4K display at 60 Hz looking like 2560 × 1440 at a scale of 2, as a minor's tiers: the quick check, then every step but the first frame's trace, whose cell is empty, so that the window's motion joins the table again, of 1.8.0's before it. Its startup is of [the releases' notarized DMGs](startup-F5b-368.md), at rest, of ttybench alone: the launch to the window, 312.5 ms against 309.4, and the gap to the floor app's window, 82.4 ms against 81.9, both within the noise. The gap is past the budget for both versions, of the Mac's state: 1.9.1's code took 72.1 on 20 December, as the floor app's window came 13.8 ms later that day and Lokyr's 7.3. ttybench waited before each run until the Mac was quiet, and ran again each run that another program's work disturbed.

1.10.1's session is of ttybench too, [ab-F5b-408](ab-F5b-408.md): 1.10.0's tag of a bundle against 1.10.1's bundle, signed alike and neither notarized, on the 4K display at 60 Hz looking like 2560 × 1440 at a scale of 2, as a patch's tiers: the quick check, then the steps of the areas that its fixes touch, the latency and the output. Its memory, its wakeups at rest and its frame on the CPU are the quick check's, of two runs. The startup, the scrolls, the window's motion and the first frame's trace were left out, as 1.10.1 changes no code that they measure, and their cells are empty.

Measures of different sessions compare within a few percent alone: a session's load and display move them, as each report tells; the A/B of a release against the one before, in one session of balanced orders, is what tells a cost. The window's motion, a drag by the titlebar and a live resize along a sine of 200 points, is measured as [motion-F3-152](motion-F3-152.md) measured it, of ttybench's `motion` from 1.5.0 on.

<!-- The summary and the charts, which tools/bench/releases.py writes from releases.json: edit those, not this. -->

## At a glance

1.10.1 against 1.10.0, both measured in 1.10.1's session, [ab-F5b-408](ab-F5b-408.md), but a measure that names another: each measure's change, the share of its budget, the best of the other terminals, of [the comparison of 30 November and 1 December 2026](compare-F5b-153.md), and of [the window's motion](motion-F3-152.md) for a translucent window's, with Lokyr's own value of that session, and whether it is as before, better, or worse beyond its rounds' spread.

| Measure | 1.10.0 | 1.10.1 | Change | Budget | The best of the others | |
|---|---|---|---|---|---|---|
| Latency, a key to its echo, p50 | 11.1 ms | 11.3 ms | +0.2 ms, +2 % | ≤ 33.3 ms, 34 % of it | kitty 22.1, Lokyr 17.3 then | ✔ As before |
| Latency, a key to its echo, p99 | 24.7 ms | 27.1 ms | +2.3 ms, +9 % | ≤ 75 ms, 36 % of it | kitty 33.5, Lokyr 29.4 then | ✔ As before |
| Memory at rest, its processes without the GPU's, of ttybench | 31.3 MiB | 31.4 MiB | +0.0 MiB, +0 % | ≤ 35 MiB, 90 % of it | Ghostty 39.6, Lokyr 30.3 then | ✔ As before |
| Idle, interrupt wakeups | 0.30/s | 0.30/s | −0.00/s, −0 % | ≤ 0.5/s, 60 % of it | Terminal.app 0.35, Lokyr 0.37 then | ✔ As before |
| Idle, package idle wakeups | 0.00/s | 0.00/s | ±0.00/s | ≤ 0/s | — | ✔ As before |
| `cat` of 1 GiB of ASCII on screen | 331.5 MiB/s | 330.7 MiB/s | −0.8 MiB/s, −0 % | ≥ 284.8 MiB/s | Ghostty 316.4, Lokyr 320.6 then | ✔ As before |
| `seq 1 10000000` | 232.4 MiB/s | 226.8 MiB/s | −5.5 MiB/s, −2 % | — | Ghostty 206.3, Lokyr 226.8 then | ✔ As before |
| Colored text, SGR | 291.3 MiB/s | 297.2 MiB/s | +5.9 MiB/s, +2 % | — | Ghostty 259.2, Lokyr 281.1 then | ✔ As before |
| CJK and emoji | 335.3 MiB/s | 335.2 MiB/s | −0.1 MiB/s, −0 % | — | Ghostty 312.2, Lokyr 322.4 then | ✔ As before |
| A frame on the CPU, a wheel's scroll of plain lines, of ttybench | 2.48 ms | 2.51 ms | +0.03 ms, +1 % | — | kitty 2.66, Lokyr 2.54 then | ✔ As before |

Left out of 1.10.1's measures, each of the last release that took it: Startup, its window after the floor app's, of ttybench (1.10.0); Startup, its first frame after the floor app's, of ttybench's trace (1.7.0); A frame on the CPU, a wheel's scroll of wide characters, of ttybench (1.10.0); A drag of the window, opaque, frames a second (1.10.0); A drag of the window, translucent with a blur, frames a second (1.10.0); A live resize, opaque, frames a second (1.10.0); A live resize, translucent with a blur, frames a second (1.10.0); A live resize, opaque, refreshes missed of 600 (1.10.0); A live resize, translucent with a blur, refreshes missed of 600 (1.10.0); A live resize, opaque, the compositor's delay, p95 (1.10.0); A live resize, translucent with a blur, the compositor's delay, p95 (1.10.0).

The latency's budgets, 2 refreshes at the p50 and 4.5 at the p99, set of a display at 120 Hz, are of these sessions' 60 Hz here: 33.3 and 75 ms. The throughput's of `cat` is the fastest of the other terminals less 10 %, of [the comparison of 30 November and 1 December 2026](compare-F5b-153.md): Ghostty's 316.4 MiB/s.

## Over the releases

Each measure over the last eight releases, a dot of each release, its budget a dashed line, and the best of the other terminals a dotted one, of [the comparison of 30 November and 1 December 2026](compare-F5b-153.md), and of [the window's motion](motion-F3-152.md) for a translucent window's, measured once of their versions then, by ttybench as the releases' sessions, Lokyr's own value of that session beside it; of the columns of [the table](#every-measure): different sessions, which compare within a few percent alone. A panel without a dashed line has no budget, as `seq`'s, SGR's, CJK's, a frame's and the window's motion; without a dotted one, no other terminal was measured of it.

![Starting and typing: the startup's gap to ttybench's floor app; a key to its echo, at 60 Hz](releases/start.svg)

![At rest: a window idle, its memory without the GPU's and its wakeups](releases/rest.svg)

![Output on screen: the throughput of four workloads, MiB/s, higher is better](releases/output.svg)

![A frame on the CPU: every thread's CPU over a wheel's scroll, of each frame that moved the text, the median, ms](releases/frames.svg)

![The window's motion: a drag by the titlebar and a live resize along a sine, 60 Hz](releases/motion.svg)

<!-- The end of what tools/bench/releases.py writes. -->

## Every measure

<!-- The table of every measure, which tools/bench/releases.py writes from releases.json's `table`: edit that, not this. -->

Each release's measures in its own session: ▲ better and ▼ worse than the release before, as that session measured both, beyond the rounds' spread; ✖ past the budget; — not measured; the numbers, the notes under the table.

| Measure | Budget | [1.7.0](ab-F5b-125.md) | [1.7.1](ab-F5b-191.md) | [1.8.0](ab-F5b-187.md) | [1.8.1](ab-F5b-274.md) | [1.9.0](ab-F5b-305.md) | [1.9.1](ab-F5b-326.md) | [1.10.0](ab-F5b-368.md) | [1.10.1](ab-F5b-408.md) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| **Startup** | | | | | | | | | |
| Startup, warm, first frame, ms |  | — | — | — | — | — | — | — | — |
| Its gap to the minimal app's first window, ms | ≤ 35 | — | — | — | — | — | — | — | — |
| Its window after the floor app's, of ttybench, ms | ≤ 70 | 94.7 ✖ ¹ | 54.1 ² | 53.2 ³ | 53.0 ⁴ | 81.1 ✖ ⁵ | 72.1 ✖ ⁶ | 82.4 ✖ ⁷ | — |
| Its first frame after the floor app's, of ttybench's trace, ms |  | 74.1 ⁸ | — | — | — | — | — | — | — |
| From the launch to its window, of ttybench, ms |  | 340.2 ⁹ | 308.4 ¹⁰ | 295.2 ¹¹ | 297.0 ¹² | 314.7 ¹³ | 316.7 ¹⁴ | 312.5 ¹⁵ | — |
| **Latency** | | | | | | | | | |
| A key to its echo, p50, ms | ≤ 33.3 ¹⁶ | 12.3 ¹⁷ | 11.8 ¹⁸ | 13.0 ¹⁹ | 12.8 ²⁰ | 11.6 ²¹ | 12.1 ²² | 10.9 ²³ | 11.3 ²⁴ |
| A key to its echo, p99, ms | ≤ 75 ²⁵ | 29.9 ²⁶ | 30.0 ²⁷ | 30.6 ²⁸ | — | 28.4 ²⁹ | 28.3 ³⁰ | 27.0 ³¹ | 27.1 ³² |
| Its samples in the fourth refresh or later |  | — | — | — | — | — | — | — | — |
| **At rest** | | | | | | | | | |
| Package idle wakeups, a second | 0 | 0 ³³ | 0 ³⁴ | 0 ³⁵ | 0 ³⁶ | 0 ³⁷ | 0 ³⁸ | 0 ³⁹ | 0 ⁴⁰ |
| Interrupt wakeups, a second | ≤ 0.5 | 0.33 ⁴¹ | 0.33 ⁴² | 0.33 ⁴³ | 0.33 ⁴⁴ | 0.33 ⁴⁵ | 0.40 ⁴⁶ | 0.33 ⁴⁷ | 0.30 ⁴⁸ |
| Footprint without the GPU's, MB | ≤ 35 | — | — | — | — | — | — | — | — |
| Its processes' footprint without the GPU's, of ttybench, MiB |  | 31.1 ⁴⁹ | 31.3 ⁵⁰ | 31.2 ⁵¹ | 31.5 ⁵² | 30.8 ⁵³ | 31.6 ⁵⁴ | 31.5 ⁵⁵ | 31.4 ⁵⁶ |
| GPU memory, MB |  | — | — | — | — | — | — | — | — |
| **Output on screen** | | | | | | | | | |
| `cat` of 1 GiB of ASCII, MiB/s | ≥ 284.8 ⁵⁷ | 304.3 ⁵⁸ | 292.2 ⁵⁹ | 304.3 ⁶⁰ | 304.6 ⁶¹ | 325.7 ⁶² | 333.9 ⁶³ | 333.2 ⁶⁴ | 330.7 ⁶⁵ |
| `seq 1 10000000`, MiB/s |  | 215.8 ⁶⁶ | 207.4 ⁶⁷ | 209.5 ⁶⁸ | 221.6 ⁶⁹ | 218.1 ⁷⁰ | 226.6 ⁷¹ | 234.3 ⁷² | 226.8 ⁷³ |
| Colored text, SGR, MiB/s |  | 276.8 ⁷⁴ | 258.8 ⁷⁵ | 272.1 ⁷⁶ | 277.2 ⁷⁷ | 282.1 ⁷⁸ | 291.8 ⁷⁹ | 291.9 ⁸⁰ | 297.2 ⁸¹ |
| CJK and emoji, MiB/s |  | 322.6 ⁸² | 297.6 ⁸³ | 314.5 ⁸⁴ | 322.4 ⁸⁵ | 323.0 ⁸⁶ | 342.6 ⁸⁷ | 339.1 ⁸⁸ | 335.2 ⁸⁹ |
| **A frame on the CPU** | | | | | | | | | |
| ASCII, p50, ms |  | — | — | — | — | — | — | — | — |
| ASCII, p99, ms | ≤ 2 | — | — | — | — | — | — | — | — |
| CJK and emoji, p50, ms |  | — | — | — | — | — | — | — | — |
| A wheel's scroll of plain lines, of ttybench, ms |  | 2.44 ⁹⁰ | 2.45 ⁹¹ | 2.66 ⁹² | 2.42 ⁹³ | — | 2.47 ⁹⁴ | 2.64 ⁹⁵ | 2.51 ⁹⁶ |
| A wheel's scroll of wide characters, of ttybench, ms |  | 2.44 ⁹⁷ | 2.38 ⁹⁸ | 2.61 ⁹⁹ | 2.42 ¹⁰⁰ | — | 2.37 ¹⁰¹ | 2.60 ¹⁰² | — |
| **The window's motion** | | | | | | | | | |
| A drag, opaque, frames a second |  | — ¹⁰³ | — | 58.1 ¹⁰⁴ | — | — | — | 58.6 ¹⁰⁵ | — |
| A drag, with a blur, frames a second |  | — ¹⁰⁶ | — | 57.4 ¹⁰⁷ | — | — | — | 57.6 ¹⁰⁸ | — |
| A drag, opaque, refreshes missed of 600 |  | — ¹⁰⁶ | — | 18 ¹⁰⁹ | — | — | — | 13.5 ¹¹⁰ | — |
| A drag, with a blur, refreshes missed of 600 |  | — ¹⁰⁶ | — | 24 ¹¹¹ | — | — | — | 22 ¹¹² | — |
| A live resize, opaque, frames a second |  | — ¹⁰⁶ | — | 56.3 ¹¹³ | — | — | — | 56.1 ¹¹⁴ | — |
| A live resize, with a blur, frames a second |  | — ¹⁰⁶ | — | 56.2 ¹¹⁵ | — | — | — | 56.2 ¹¹⁶ | — |
| A live resize, opaque, refreshes missed of 600 |  | — ¹⁰⁶ | — | 35 ¹¹⁷ | — | — | — | 37 ¹¹⁸ | — |
| A live resize, with a blur, refreshes missed of 600 |  | — ¹⁰⁶ | — | 36 ¹¹⁹ | — | — | — | 35.5 ¹²⁰ | — |
| A live resize, opaque, the window server's CPU, % |  | — ¹⁰⁶ | — | 43 ¹²¹ | — | — | — | 38 ¹²² | — |
| A live resize, opaque, the app's CPU, % |  | — ¹⁰⁶ | — | 31 ¹²³ | — | — | — | 30 ¹²⁴ | — |
| A live resize, with a blur, the window server's CPU, % |  | — ¹⁰⁶ | — | 39 ¹²⁵ | — | — | — | 40 ¹²⁶ | — |
| A live resize, with a blur, the app's CPU, % |  | — ¹⁰⁶ | — | 27 ¹²⁷ | — | — | — | 31 ¹²⁸ | — |
| A live resize, opaque, the compositor's delay, p95, ms |  | — ¹⁰⁶ | — | 25.3 ¹²⁹ | — | — | — | 13.5 ¹³⁰ | — |
| A live resize, with a blur, the compositor's delay, p95, ms |  | — ¹⁰⁶ | — | 13.0 ¹³¹ | — | — | — | 28.3 ¹³² | — |
| **Scrolling by pixels** | | | | | | | | | |
| A trackpad's scroll, the app's frames a second, at 60 Hz |  | 60.7 ¹³³ | 60.7 ¹³⁴ | 60.7 ¹³⁵ | 60.7 ¹³⁶ | — | 60.7 ¹³⁷ | 60.7 ¹³⁸ | — |
| Its refreshes with a frame, % |  | 99.8 ¹³⁹ | — | 100 ¹⁴⁰ | — | — | — | 100 ¹⁴¹ | — |
| Its app's CPU, % |  | — | — | — | — | — | — | — | — |
| Package idle wakeups after it, a second |  | — | — | — | — | — | — | — | — |
| The same at 120 Hz, the app's frames a second |  | — | — | — | — | — | — | — | — |
| Its refreshes with a frame at 120 Hz, % |  | — | — | — | — | — | — | — | — |
| Its app's CPU at 120 Hz, % |  | — | — | — | — | — | — | — | — |

Notes:

1. 1.7.0 · Its window after the floor app's, of ttybench, ms: the median of 32 rounds of the notarized DMGs, each beside ttybench's floor app launched alike, 1.6.2's 87.9 in the same session, within the noise, past the budget for both, [startup-F5b-125](startup-F5b-125.md#results); 87.6 against 78.3 of bundles not notarized in the A/B, [ab-F5b-125](ab-F5b-125.md#results).
2. 1.7.1 · Its window after the floor app's, of ttybench, ms: the median of 32 rounds of the notarized DMGs, each beside ttybench's floor app launched alike, 1.7.0's 50.9 in the same session, within the noise, within the budget for both, [startup-F5b-192](startup-F5b-192.md#results); the A/B of bundles left it out, as 1.7.1 changes no code of the launch's work.
3. 1.8.0 · Its window after the floor app's, of ttybench, ms: the median of 32 rounds of the notarized DMGs, each beside ttybench's floor app launched alike, 1.7.1's 50.4 in the same session, within the noise, within the budget for both, [startup-F5b-187](startup-F5b-187.md#results); 27.4 against 21.1 of bundles not notarized in the A/B, [ab-F5b-187](ab-F5b-187.md#results).
4. 1.8.1 · Its window after the floor app's, of ttybench, ms: the median of 32 rounds of the notarized DMGs, each beside ttybench's floor app launched alike, 1.8.0's 52.7 in the same session, within the noise, within the budget for both, [startup-F5b-274](startup-F5b-274.md#results); the A/B of bundles left it out, as 1.8.1 changes no code of the launch's work.
5. 1.9.0 · Its window after the floor app's, of ttybench, ms: the median of 24 rounds of the notarized DMGs, each beside ttybench's floor app launched alike, 1.8.1's 78.1 in the same session, within the noise, past the budget for both, of the Mac's state, 1.8.1's code 53.0 on 12 December, [startup-F5b-305](startup-F5b-305.md#results); 66.8 against 63.5 of bundles not notarized in the A/B, [ab-F5b-305](ab-F5b-305.md#results).
6. 1.9.1 · Its window after the floor app's, of ttybench, ms: the median of 32 rounds of the notarized DMGs, each beside ttybench's floor app launched alike, 1.9.0's 69.9 in the same session, within the noise, at the budget for both, [startup-F5b-326](startup-F5b-326.md#results); the A/B of bundles left it out, as 1.9.1 changes no code of the launch's work.
7. 1.10.0 · Its window after the floor app's, of ttybench, ms: the median of 32 rounds of the notarized DMGs, each beside ttybench's floor app launched alike, 1.9.1's 81.9 in the same session, within the noise, past the budget for both, of the Mac's state, 1.9.1's code 72.1 on 20 December, [startup-F5b-368](startup-F5b-368.md#results); 69.0 against 67.3 of bundles not notarized in the A/B, [ab-F5b-368](ab-F5b-368.md#results).
8. 1.7.0 · Its first frame after the floor app's, of ttybench's trace, ms: of Instruments' trace, 1.6.2's 92.2 in the same session, within the noise.
9. 1.7.0 · From the launch to its window, of ttybench, ms: the median of 32 rounds of the notarized DMGs, 1.6.2's 337.5 in the same session, [startup-F5b-125](startup-F5b-125.md#results); 358.1 against 356.2 of bundles not notarized in the A/B.
10. 1.7.1 · From the launch to its window, of ttybench, ms: the median of 32 rounds of the notarized DMGs, 1.7.0's 309.5 in the same session, within the noise, [startup-F5b-192](startup-F5b-192.md#results).
11. 1.8.0 · From the launch to its window, of ttybench, ms: the median of 32 rounds of the notarized DMGs, 1.7.1's 288.6 in the same session, within the noise, [startup-F5b-187](startup-F5b-187.md#results); 274.0 against 272.0 of bundles not notarized in the A/B.
12. 1.8.1 · From the launch to its window, of ttybench, ms: the median of 32 rounds of the notarized DMGs, 1.8.0's 300.5 in the same session, within the noise, [startup-F5b-274](startup-F5b-274.md#results).
13. 1.9.0 · From the launch to its window, of ttybench, ms: the median of 24 rounds of the notarized DMGs, 1.8.1's 316.1 in the same session, within the noise, [startup-F5b-305](startup-F5b-305.md#results); 292.6 against 291.0 of bundles not notarized in the A/B.
14. 1.9.1 · From the launch to its window, of ttybench, ms: the median of 32 rounds of the notarized DMGs, 1.9.0's 318.2 in the same session, within the noise, [startup-F5b-326](startup-F5b-326.md#results).
15. 1.10.0 · From the launch to its window, of ttybench, ms: the median of 32 rounds of the notarized DMGs, 1.9.1's 309.4 in the same session, within the noise, [startup-F5b-368](startup-F5b-368.md#results); 315.5 against 313.2 of bundles not notarized in the A/B.
16. The budget · A key to its echo, p50, ms: 2 refreshes at 60 Hz, as the budget of 2 at 120 Hz.
17. 1.7.0 · A key to its echo, p50, ms: of ttybench, eight runs of 100 keys, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2; 1.6.2's 12.3 in the same session, [ab-F5b-125](ab-F5b-125.md#results).
18. 1.7.1 · A key to its echo, p50, ms: of ttybench, four runs of 100 keys, the step stopped once its budgets were decided, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2; 1.7.0's 11.7 in the same session, within the noise, [ab-F5b-191](ab-F5b-191.md#results).
19. 1.8.0 · A key to its echo, p50, ms: of ttybench, four runs of 100 keys, the step stopped once its budgets were decided, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2; 1.7.1's 13.0 in the same session, within the noise, [ab-F5b-187](ab-F5b-187.md#results).
20. 1.8.1 · A key to its echo, p50, ms: of ttybench, the quick check's two runs of 50 keys, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2; 1.8.0's 12.6 in the same session, within the noise, [ab-F5b-274](ab-F5b-274.md#results); the latency's step left out, as 1.8.1 changes no key's path to its frame.
21. 1.9.0 · A key to its echo, p50, ms: of ttybench, four runs of 100 keys, the step stopped once its budgets were decided, on a display at 60 Hz looking like 3008 × 1692 at a scale of 2; 1.8.1's 11.7 in the same session, within the noise, [ab-F5b-305](ab-F5b-305.md#results).
22. 1.9.1 · A key to its echo, p50, ms: of ttybench, four runs of 100 keys, the step stopped once its budgets were decided, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2; 1.9.0's 12.3 in the same session, within the noise, [ab-F5b-326](ab-F5b-326.md#results).
23. 1.10.0 · A key to its echo, p50, ms: of ttybench, four runs of 100 keys, the step stopped once its budgets were decided, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2; 1.9.1's 10.8 in the same session, within the noise, [ab-F5b-368](ab-F5b-368.md#results).
24. 1.10.1 · A key to its echo, p50, ms: of ttybench, four runs of 100 keys, the step stopped once its budgets were decided, on a display at 60 Hz looking like 2560 × 1440 at a scale of 2; 1.10.0's 11.1 in the same session, within the noise, [ab-F5b-408](ab-F5b-408.md#results).
25. The budget · A key to its echo, p99, ms: 4.5 refreshes at 60 Hz, as the budget of 4.5 at 120 Hz.
26. 1.7.0 · A key to its echo, p99, ms: of ttybench; 1.6.2's 29.9 in the same session.
27. 1.7.1 · A key to its echo, p99, ms: of ttybench; 1.7.0's 29.8 in the same session.
28. 1.8.0 · A key to its echo, p99, ms: of ttybench; 1.7.1's 30.6 in the same session.
29. 1.9.0 · A key to its echo, p99, ms: of ttybench; 1.8.1's 27.3 in the same session.
30. 1.9.1 · A key to its echo, p99, ms: of ttybench; 1.9.0's 28.5 in the same session.
31. 1.10.0 · A key to its echo, p99, ms: of ttybench; 1.9.1's 26.8 in the same session.
32. 1.10.1 · A key to its echo, p99, ms: of ttybench; 1.10.0's 24.7 in the same session, of one run of the four beside another program's work.
33. 1.7.0 · Package idle wakeups, a second: of ttybench, 30 s of each of four runs; 1.6.2's 0 in the same session.
34. 1.7.1 · Package idle wakeups, a second: of ttybench, 30 s of each of three runs; 1.7.0's 0 in the same session.
35. 1.8.0 · Package idle wakeups, a second: of ttybench, 30 s of each of two runs; 1.7.1's 0 in the same session.
36. 1.8.1 · Package idle wakeups, a second: of ttybench, 30 s of each of two runs; 1.8.0's 0 in the same session.
37. 1.9.0 · Package idle wakeups, a second: of ttybench, 30 s of each of two runs; 1.8.1's 0 in the same session.
38. 1.9.1 · Package idle wakeups, a second: of ttybench, the quick check's 10 s of each of two runs; 1.9.0's 0 in the same session.
39. 1.10.0 · Package idle wakeups, a second: of ttybench, 30 s of each of two runs; 1.9.1's 0 in the same session.
40. 1.10.1 · Package idle wakeups, a second: of ttybench, the quick check's 10 s of each of two runs; 1.10.0's 0 in the same session.
41. 1.7.0 · Interrupt wakeups, a second: of ttybench, the mean of 30 s of each of four runs; 1.6.2's 0.33 in the same session.
42. 1.7.1 · Interrupt wakeups, a second: of ttybench, the mean of 30 s of each of three runs; 1.7.0's 0.36 in the same session, within the noise.
43. 1.8.0 · Interrupt wakeups, a second: of ttybench, the mean of 30 s of each of two runs; 1.7.1's 0.36 in the same session, within the noise.
44. 1.8.1 · Interrupt wakeups, a second: of ttybench, the mean of 30 s of each of two runs; 1.8.0's 0.35 in the same session, within the noise.
45. 1.9.0 · Interrupt wakeups, a second: of ttybench, the mean of 30 s of each of two runs; 1.8.1's 0.33 in the same session, within the noise.
46. 1.9.1 · Interrupt wakeups, a second: of ttybench, the mean of the quick check's 10 s of each of two runs; 1.9.0's 0.40 in the same session, within the noise; the window at rest's step of 30 s a run left out, as 1.9.1 adds nothing that runs at rest.
47. 1.10.0 · Interrupt wakeups, a second: of ttybench, the mean of 30 s of each of two runs; 1.9.1's 0.33 in the same session, within the noise.
48. 1.10.1 · Interrupt wakeups, a second: of ttybench, the mean of the quick check's 10 s of each of two runs; 1.10.0's 0.30 in the same session, within the noise; the window at rest's step of 30 s a run left out, as 1.10.1 adds nothing that runs at rest.
49. 1.7.0 · Its processes' footprint without the GPU's, of ttybench, MiB: the app, its shell and ttybench's payload, 17 s after the launch; 1.6.2's 30.7 in the same session.
50. 1.7.1 · Its processes' footprint without the GPU's, of ttybench, MiB: of the quick check's two runs, the app, its shell and ttybench's payload, 17 s after the launch; 1.7.0's 31.1 in the same session, within the noise.
51. 1.8.0 · Its processes' footprint without the GPU's, of ttybench, MiB: of the startup's step, the app, its shell and ttybench's payload, 17 s after the launch; 1.7.1's 30.7 in the same session, 0.6 MiB more, of a binary 0.8 MB larger.
52. 1.8.1 · Its processes' footprint without the GPU's, of ttybench, MiB: of the quick check's two runs, the app, its shell and ttybench's payload, 17 s after the launch; 1.8.0's 31.7 in the same session, within the noise.
53. 1.9.0 · Its processes' footprint without the GPU's, of ttybench, MiB: of the startup's step, four runs, the app, its shell and ttybench's payload, 17 s after the launch; 1.8.1's 30.8 in the same session, within the noise.
54. 1.9.1 · Its processes' footprint without the GPU's, of ttybench, MiB: of the quick check's two runs, the app, its shell and ttybench's payload, 17 s after the launch; 1.9.0's 31.8 in the same session, 0.12 MiB less.
55. 1.10.0 · Its processes' footprint without the GPU's, of ttybench, MiB: of the startup's step, four runs, the app, its shell and ttybench's payload, 17 s after the launch; 1.9.1's 31.5 in the same session, within the noise, of a binary 1.6 MB larger.
56. 1.10.1 · Its processes' footprint without the GPU's, of ttybench, MiB: of the quick check's two runs, the app, its shell and ttybench's payload, 17 s after the launch; 1.10.0's 31.3 in the same session, within the noise.
57. The budget · `cat` of 1 GiB of ASCII, MiB/s: Ghostty's 316.4 MiB/s of the comparison of 30 November and 1 December 2026 less 10 %; 275.0 of the comparison of 21 and 22 November 2026 before, 294.9 of the comparison of 13 November 2026 before that, 275 of the first comparison's before that.
58. 1.7.0 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, 1.6.2's 310.0 in the same session, within the noise, [ab-F5b-125](ab-F5b-125.md#results).
59. 1.7.1 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, four runs, 1.7.0's 286.8 in the same session, within the noise, [ab-F5b-191](ab-F5b-191.md#results).
60. 1.8.0 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, two runs, the step stopped once its budget was decided; 1.7.1's 308.2 in the same session, 1.3 % less, its interval just short of 0, [ab-F5b-187](ab-F5b-187.md#results).
61. 1.8.1 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, two runs, the step stopped once its budget was decided; 1.8.0's 296.6 in the same session, within the noise, [ab-F5b-274](ab-F5b-274.md#results).
62. 1.9.0 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, two runs, the step stopped once its budget was decided; 1.8.1's 326.5 in the same session, within the noise, [ab-F5b-305](ab-F5b-305.md#results).
63. 1.9.1 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, two runs, the step stopped once its budget was decided; 1.9.0's 331.0 in the same session, within the noise, [ab-F5b-326](ab-F5b-326.md#results).
64. 1.10.0 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, two runs, the step stopped once its budget was decided; 1.9.1's 336.4 in the same session, 1.0 % less, [ab-F5b-368](ab-F5b-368.md#results); in a large window 338.1 against 337.4, within the noise.
65. 1.10.1 · `cat` of 1 GiB of ASCII, MiB/s: of ttybench, to the quiet, a window of 120 × 40 cells, two runs, the step stopped once its budget was decided; 1.10.0's 331.5 in the same session, within the noise, [ab-F5b-408](ab-F5b-408.md#results).
66. 1.7.0 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.6.2's 219.1 in the same session, 1.5 % slower.
67. 1.7.1 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.7.0's 207.3 in the same session.
68. 1.8.0 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.7.1's 213.0 in the same session, within the noise.
69. 1.8.1 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.8.0's 220.6 in the same session, within the noise.
70. 1.9.0 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.8.1's 219.7 in the same session, within the noise.
71. 1.9.1 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.9.0's 225.0 in the same session, within the noise.
72. 1.10.0 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.9.1's 226.6 in the same session, 3.4 % more.
73. 1.10.1 · `seq 1 10000000`, MiB/s: of ttybench's lines of numbers, 1.10.0's 232.4 in the same session, within the noise, and some 2 % less in the quick check too.
74. 1.7.0 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.6.2's 282.5 in the same session, 2.0 % slower.
75. 1.7.1 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.7.0's 257.4 in the same session.
76. 1.8.0 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.7.1's 270.4 in the same session, 0.6 % more.
77. 1.8.1 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.8.0's 270.0 in the same session, 2.7 % more.
78. 1.9.0 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.8.1's 286.0 in the same session, within the noise.
79. 1.9.1 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.9.0's 289.8 in the same session, within the noise.
80. 1.10.0 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.9.1's 293.5 in the same session, 0.5 % less.
81. 1.10.1 · Colored text, SGR, MiB/s: of ttybench's colored text, 1.10.0's 291.3 in the same session, within the noise.
82. 1.7.0 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.6.2's 324.6 in the same session.
83. 1.7.1 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.7.0's 297.6 in the same session.
84. 1.8.0 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.7.1's 317.6 in the same session, 1.0 % less, its interval just short of 0.
85. 1.8.1 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.8.0's 317.4 in the same session, within the noise.
86. 1.9.0 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.8.1's 329.2 in the same session, within the noise.
87. 1.9.1 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.9.0's 338.2 in the same session, 1.3 % more.
88. 1.10.0 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.9.1's 341.0 in the same session, within the noise.
89. 1.10.1 · CJK and emoji, MiB/s: of ttybench's wide characters, two cells each, 1.10.0's 335.3 in the same session, within the noise.
90. 1.7.0 · A wheel's scroll of plain lines, of ttybench, ms: every thread's CPU over 10 s of a wheel's scroll, of each frame that moved the text; 1.6.2's 2.39 in the same session, within the noise.
91. 1.7.1 · A wheel's scroll of plain lines, of ttybench, ms: every thread's CPU over 10 s of a wheel's scroll, of each frame that moved the text; 1.7.0's 2.47 in the same session, within the noise.
92. 1.8.0 · A wheel's scroll of plain lines, of ttybench, ms: every thread's CPU over 10 s of a wheel's scroll, of each frame that moved the text; 1.7.1's 2.60 in the same session, within the noise.
93. 1.8.1 · A wheel's scroll of plain lines, of ttybench, ms: every thread's CPU over 10 s of a wheel's scroll, of each frame that moved the text, four cycles; 1.8.0's 2.52 in the same session, 3.8 % less.
94. 1.9.1 · A wheel's scroll of plain lines, of ttybench, ms: every thread's CPU over 10 s of a wheel's scroll, of each frame that moved the text, four cycles; 1.9.0's 2.47 in the same session, within the noise.
95. 1.10.0 · A wheel's scroll of plain lines, of ttybench, ms: of ttybench, every thread's CPU over 10 s of a wheel's scroll, of each frame that moved the text, four cycles; 1.9.1's 2.66 in the same session, within the noise.
96. 1.10.1 · A wheel's scroll of plain lines, of ttybench, ms: every thread's CPU over 10 s of a wheel's scroll, of each frame that moved the text, of the quick check's two runs; 1.10.0's 2.48 in the same session, within the noise.
97. 1.7.0 · A wheel's scroll of wide characters, of ttybench, ms: 1.6.2's 2.36 in the same session, within the noise.
98. 1.7.1 · A wheel's scroll of wide characters, of ttybench, ms: 1.7.0's 2.39 in the same session, within the noise.
99. 1.8.0 · A wheel's scroll of wide characters, of ttybench, ms: 1.7.1's 2.54 in the same session, within the noise.
100. 1.8.1 · A wheel's scroll of wide characters, of ttybench, ms: 1.8.0's 2.48 in the same session, 2.5 % less.
101. 1.9.1 · A wheel's scroll of wide characters, of ttybench, ms: 1.9.0's 2.39 in the same session, within the noise.
102. 1.10.0 · A wheel's scroll of wide characters, of ttybench, ms: of ttybench; 1.9.1's 2.51 in the same session, within the noise.
103. 1.7.0 · A drag, opaque, frames a second: not compared: both versions drew about half the frames of 1.6.1's session, of the Mac's state that day, within each other's noise, [ab-F5b-125](ab-F5b-125.md#the-windows-motion).
104. 1.8.0 · A drag, opaque, frames a second: of ttybench, a window of 120 × 40 cells of Menlo at 13 points on a display at 60 Hz and a scale of 2, two cycles; 1.7.1's 57.5 in the same session, [ab-F5b-187](ab-F5b-187.md#the-windows-motion).
105. 1.10.0 · A drag, opaque, frames a second: of ttybench, a window of 120 × 40 cells of Menlo at 13 points on a display at 60 Hz and a scale of 2, two cycles; 1.9.1's 58.0 in the same session, [ab-F5b-368](ab-F5b-368.md#the-windows-motion).
106. 1.7.0: not compared, as above.
107. 1.8.0 · A drag, with a blur, frames a second: 1.7.1's 58.2 in the same session, within the noise.
108. 1.10.0 · A drag, with a blur, frames a second: 1.9.1's 58.0 in the same session, within the noise.
109. 1.8.0 · A drag, opaque, refreshes missed of 600: 1.7.1's 23.5 in the same session.
110. 1.10.0 · A drag, opaque, refreshes missed of 600: 1.9.1's 19 in the same session, within the noise.
111. 1.8.0 · A drag, with a blur, refreshes missed of 600: 1.7.1's 17.5 in the same session, within the noise.
112. 1.10.0 · A drag, with a blur, refreshes missed of 600: 1.9.1's 18.5 in the same session, within the noise.
113. 1.8.0 · A live resize, opaque, frames a second: of ttybench, two cycles; 1.7.1's 56.5.
114. 1.10.0 · A live resize, opaque, frames a second: of ttybench, two cycles; 1.9.1's 56.0, within the noise.
115. 1.8.0 · A live resize, with a blur, frames a second: 1.7.1's 56.4.
116. 1.10.0 · A live resize, with a blur, frames a second: 1.9.1's 56.8, within the noise.
117. 1.8.0 · A live resize, opaque, refreshes missed of 600: 1.7.1's 33.
118. 1.10.0 · A live resize, opaque, refreshes missed of 600: 1.9.1's 37.5.
119. 1.8.0 · A live resize, with a blur, refreshes missed of 600: 1.7.1's 33.5.
120. 1.10.0 · A live resize, with a blur, refreshes missed of 600: 1.9.1's 30, within the noise.
121. 1.8.0 · A live resize, opaque, the window server's CPU, %: two cycles, 1.7.1's 44.
122. 1.10.0 · A live resize, opaque, the window server's CPU, %: two cycles, 1.9.1's 38.
123. 1.8.0 · A live resize, opaque, the app's CPU, %: of ttybench, of the app's processes, 1.7.1's 32.
124. 1.10.0 · A live resize, opaque, the app's CPU, %: of ttybench, of the app's processes, 1.9.1's 30.
125. 1.8.0 · A live resize, with a blur, the window server's CPU, %: 1.7.1's 45, within the noise.
126. 1.10.0 · A live resize, with a blur, the window server's CPU, %: 1.9.1's 40.
127. 1.8.0 · A live resize, with a blur, the app's CPU, %: 1.7.1's 30, within the noise.
128. 1.10.0 · A live resize, with a blur, the app's CPU, %: 1.9.1's 30, 1.7 % more.
129. 1.8.0 · A live resize, opaque, the compositor's delay, p95, ms: of ttybench, two cycles; 1.7.1's 25.7 in the same session, its median 11.1 against 11.0.
130. 1.10.0 · A live resize, opaque, the compositor's delay, p95, ms: of ttybench, two cycles; 1.9.1's 13.1 in the same session, its median 11.8 against 11.7.
131. 1.8.0 · A live resize, with a blur, the compositor's delay, p95, ms: 1.7.1's 12.2 in the same session, its median 11.5 against 10.7, within the noise.
132. 1.10.0 · A live resize, with a blur, the compositor's delay, p95, ms: 1.9.1's 27.2 in the same session, its median 11.5 for both, within the noise.
133. 1.7.0 · A trackpad's scroll, the app's frames a second, at 60 Hz: smooth scrolling, of ttybench; 1.6.2's 60.7 in the same session.
134. 1.7.1 · A trackpad's scroll, the app's frames a second, at 60 Hz: smooth scrolling, of ttybench; 1.7.0's 60.7 in the same session.
135. 1.8.0 · A trackpad's scroll, the app's frames a second, at 60 Hz: smooth scrolling, of ttybench, four cycles; 1.7.1's 60.8 in the same session; by rows 15.9 for both.
136. 1.8.1 · A trackpad's scroll, the app's frames a second, at 60 Hz: smooth scrolling, of ttybench, four cycles; 1.8.0's 60.8 in the same session, within the noise; by rows 15.9 for both.
137. 1.9.1 · A trackpad's scroll, the app's frames a second, at 60 Hz: smooth scrolling, of ttybench, four cycles; 1.9.0's 60.8 in the same session, within the noise; by rows 15.9 for both.
138. 1.10.0 · A trackpad's scroll, the app's frames a second, at 60 Hz: smooth scrolling, of ttybench, four cycles; 1.9.1's 60.7 in the same session, within the noise; by rows 15.9 for both.
139. 1.7.0 · Its refreshes with a frame, %: of Instruments' trace of the display; 1.6.2's 99.8 in the same session.
140. 1.8.0 · Its refreshes with a frame, %: of Instruments' trace of the display, two cycles; 1.7.1's 100 in the same session.
141. 1.10.0 · Its refreshes with a frame, %: of Instruments' trace of the display, two cycles; 1.9.1's 100 in the same session.

<!-- The end of the table that tools/bench/releases.py writes. -->

The window's motion was first measured of 0.5.0, in [a motion session of 6 November](ab-F3-49.md#the-windows-motion), of the means of two rounds; [motion-F3-152](motion-F3-152.md) measured it of the builds before 0.5.0, against Ghostty's; 1.3.0's of two rounds of the opaque look and three of the blur. The latency's p50 and p99 are the means of the session's eight rounds. Scrolling by pixels, new in 1.4.0, was first measured in its session, of synthetic swipes at 60 Hz, then at 120 Hz on the built-in display. The releases before 0.7.0 and the builds between them are in their own reports, from [ab-F3-13](ab-F3-13.md) on.

## The releases' features and their costs

- **0.7.0**, the plugins' block's end and the daily features: the themes and their picker, the command palette, the shells' integration with its marks, gutter, header and notifications, the copy mode, the scroll bar, the programs' progress, the cursor's slide, windows restored, the Finder's services, the default terminal, Float on Top and the color scheme's reports. Against 0.5.1 in [0.7.0's session](ab-F3-77.md), every budget holds but the startup's gap: the latency's p50, idle, the memory, the throughput, the frames and the window's motion are 0.5.1's within their spread, the latency's p99 5.6 ms longer, within 0.7.0's spread, 7 samples in the fourth refresh against 1. The startup 30 ms longer in the session, its gap 46.9 ms past the budget of 35, of a copy freshly out of its DMG, which Microsoft Defender scanned at its starts; at rest, each copy started before, [startup-F3-228](startup-F3-228.md) found its gap 18.8 ms against 0.5.1's 15.1, within the budget and the spread, which the summary and the charts take, and the default terminal's look, on a thread of its own since the first draft, taking nothing of the start. The first draft's window, started from a shell, opened a second late and behind the app in front, which the motion's session found and a fix took away before the release.
- **0.8.0**, the Luau host's block: third-party plugins in Luau, each of a VM of its own and its sandbox, limits and watchdog, installed in a store and reloaded at once, the consent to their capabilities, and Sleip in the bundle, of `new`, `check`, `test`, `dev`, `add` and `update`. Against 0.7.0 in [0.8.0's session](ab-F4-25.md), every budget holds: the latency's p50, idle, the memory, the throughput and the frames are 0.7.0's within their spread; the latency's p99 7.4 ms longer, in seven rounds of eight, and the startup's gap 7 ms, of its first two rounds, within their budgets. [rest-F4-58](rest-F4-58.md) measured both again at rest: the startup 0.7.0's within its rounds' spread, the tail longer in some sessions of the managed Mac and not in others, of no code between the two, and of `allow-jit`, the entitlement of Luau's native code, not at all on a Mac of no management, an M1 Max, where the window's motion is 0.7.0's too; `allow-jit` stays. A Luau plugin active costs 0.9 MB, none without one; the app's code 2.6 MB larger, Luau's runtime 1.1 MB of it, the bundle 35.3 MB of Sleip's 13.1 and the DMG 14.7 MB.
- **0.9.0**, the plugin ecosystem's block: the registry, pkg.lokyr.dev, of its signed index, Sleip's `search`, `info`, `add` and `publish` of it, `snap`, `awake` and the font picker published, the host's images, save panel, power assertion and titlebar's buttons, the notices as cards and the quick tips. Against 0.8.0 in [0.9.0's session](ab-F4-42.md), every budget holds and no measure is worse beyond its spread: the latency's p50 0.2 ms shorter and its p99 1.1 ms longer, within the rounds' deviations; the startup's gap 1.5 ms longer, of its first round; the interrupt wakeups 0.38 a second against 0.35, of the account's own home alone, 0.35 of a home of its own. `awake` active and `snap` installed cost 1.6 and 1.9 MB, none at rest; the quick tips no timer at a start of no tip due. The bundle 40.4 MB, Sleip's 16.1 of its registry's client, and the released DMG of 17.7 MB. The window's motion, measured while Microsoft Defender scanned Instruments' recordings, as in 0.8.0's session, showed both apps at half their frames, 0.9.0 0.8.0's within that noise.
- **1.0.0**, the first public release: the AI agents on their tabs, their notifications, the Dock's badge and Claude Code's integration, a path opened at its line in the editor, a command's output copied or selected, inline images of iTerm2's and kitty's protocols, and the Homebrew cask. Against 0.9.0 in [1.0.0's session](ab-F3-85.md), every budget holds and no measure is worse beyond its spread: the latency's p50 0.9.0's and its p99 1.1 ms longer, within the rounds' deviation; the startup's gap 2.1 ms shorter; the footprint 0.5 MB larger, of a binary 0.5 MB larger; idle and the throughputs 0.9.0's. The window's motion was not measured.
- **1.1.0**, the settings in a window of their own: every key of the config, the keys' bindings, the themes' previews and the plugins, without editing a file. Against 1.0.0 in [1.1.0's sessions](ab-F3b-20.md), of the new config and the built-in display at 120 Hz, no measure is worse beyond its spread: the latency's p50 0.5 ms shorter and its p99 1.0.0's; idle 1.0.0's; the footprint 0.4 MB larger, of a binary 1 MB larger; the throughputs within their runs' spread; a frame of ASCII 0.018 ms longer on the CPU, 5 %, of no throughput lost. The startup is 2.7 ms longer, of copies started as often, within the rounds' spread: the sessions found 6.6 and 9.7 ms of a new copy, which a binary that the system has seen little of starts slower, as 1.0.0 rebuilt of its tag did by 16 ms. The startup's gap to the minimal app and `cat`'s throughput held for neither version, of a minimal app 15 ms faster than in the sessions before and of the display at 120 Hz. The window's motion was not measured.
- **1.2.0**, themes made in the app: the Theme Editor of every color of a theme, its values edited of a field or the system's color panel and written into the theme's file, and its previews of a window and of a plugin's panel in the theme edited; themes made, duplicated, converted and imported in the app; the interface's colors of rules that follow the theme's own; faint text, the cursor guide and the HDR cursor; the settings' Keys page; the settings window of Lokyr's own themes. Against 1.1.0 in [1.2.0's sessions](ab-F3b-29.md), of the display at 60 Hz, every budget holds but the startup's gap, which holds for neither version, and no measure is worse beyond its spread: the latency's p50 1.1 ms shorter, in seven rounds of eight, and its p99 1.1.0's; idle, the throughputs and the frames 1.1.0's; the footprint 0.5 MB larger, in each of four rounds, of the app's heap, of a binary 0.7 MB larger. The startup is 5.3 ms longer, of copies started as often, within the rounds' spread. The window's motion, measured of both in its session, is 1.1.0's: as many frames a second of a drag and of a resize, as many refreshes missed, the same CPU; the compositor's delay at the 95th percentile a refresh longer in more of 1.2.0's runs, in a session whose load rose, its median 13 ms for both.
- **1.3.0**, the programs' status, the prompt's click and the tabs: a program's status of OSC 7501 on its tab, a session's status of OSC 21337 and the notifications of OSC 99; a click in the command line that moves the shell's cursor, and a selection there that typing replaces; ⌃Tab of the tabs used last, pinned tabs, tab groups and a closed tab reopened; hints of the screen's URLs, paths, hashes and addresses, labeled to open or copy; the quick terminal of a double-tapped modifier; Use Transparency; the settings' editor of the hints' patterns; and the text fields' keys and context menu. Against 1.2.0 in [1.3.0's session](ab-F5a-17.md), of a display at a scale of 1, every budget holds and no measure is worse beyond its spread: the latency's p50 1.2.0's and its p99 0.9 ms shorter; the startup 1.5 ms shorter, of copies started as often, its gap to the minimal app 27.2 ms, within the budget; the footprint 0.2 MB larger, of a binary 0.7 MB larger; idle 1.2.0's, of no package idle wakeup over four minutes of each, the two of 1.3.0's in the rounds of 60 s chance of the same interrupt wakeups; `cat` 3 % faster and CJK and emoji 1.8 % slower, within their tolerance of 5 %, of the same frames' CPU. The window's motion is 1.2.0's, as many frames a second of a drag and of a resize, the compositor's delay at the 95th percentile of runs of 13 or 28 ms for both.
- **1.4.0**, the commands' blocks and smooth scrolling: Blocks, off by default, each command and its output a block, its prompt rows pinned at the view's top while its output scrolls, selected by a click or the keys, copied, run again or told of in Block Details; smooth scrolling, off by default, the trackpad's and the Magic Mouse's scroll pixel by pixel at every refresh, a wheel's step gliding, the scroll bar's knob by pixels; the status bar's three sides; a plugin that stands in for another; the controls of macOS 27's sizes, switches, checkboxes and radio buttons, pop-up buttons, search fields, group boxes, key caps, callouts and tags; `open-in-editor` and `git-folder` in the registry. Against 1.3.0 in [1.4.0's session](ab-F5a-78.md), the latency, idle, the memory, the throughputs and the frames are 1.3.0's within their spread, and the window's motion too; the startup's gap and `cat`'s throughput held for neither version there, of a minimal app 15 to 40 ms quicker than before and of a session's slower output for both, and the startup was 7.5 ms longer in one step's eight rounds, 0.9 ms in the other's four. [At rest](rest-F5a-123.md), `cat` runs at 304 MiB/s for both and the other workloads at 1.3.0's own session's rates; **1.4.0's code starts as 1.3.0's**, 0.2 ms apart of bundles built and signed alike; the A/B's 7.5 ms, and the bundles' gap of 43 ms, are of a copy that is not notarized, 12.5 ms slower to start than the same code notarized in that session; [of the releases' notarized DMGs](startup-F5a-79.md), 1.4.0 starts 0.8 ms quicker than 1.3.0, its gap 20.8 ms against 21.7. **Scrolling by pixels draws a frame at every refresh while the view moves**, 60.8 a second against 32 by rows, of 99 % of the refreshes, the app's CPU 6.9 % against 4.8 % and the window server's 20 % against 13 %; at 120 Hz, of the built-in display, 123.3 a second against 34 by rows, of 98.6 % of the refreshes, the app's CPU 10.7 % against 6.8 %; none at rest. Blocks and smooth scrolling off, as by default, cost nothing measured; the commands' folds that the VT core keeps cost nothing that counts. The app's binary 0.5 MB larger, the bundle 45.0 MB.
- **1.5.0**, sessions, broadcast and floating panes: sessions of windows of their own, the others hidden while their programs run, switched by a switcher of the sessions, the layouts and the folders; a session saved as a layout and opened as a new one; the typed input broadcast to a tab's or a window's panes; floating panes and popups over a tab's panes; the scrollback kept at the quit within its limit, off by default; the plugin API 0.1.7. Against 1.4.0 in [1.5.0's sessions](ab-F5b-20.md), of ttybench, every budget holds and no measure is worse beyond its runs' spread: the latency's p50 0.5 ms shorter and its p99 3.2 ms shorter; the wakeups at rest 0.33 a second against 0.35; the memory, the throughputs, the scroll and the window's motion 1.4.0's. **A key broadcast to eight panes costs nothing measurable**; a hidden session and a floating pane at rest wake nothing, their surfaces some 39 and 18 MiB; the scrollback's quit takes 127 ms at most, and ten full panes restored start 8.8 ms later before the first frame. [Of the releases' notarized DMGs](startup-F5b-21.md), **1.5.0 starts as 1.4.0**, 0.4 ms later, later in 7 rounds of 12; the startup's gap was past its budget for both there, 55.0 and 54.6 ms, while 1.4.0's DMG had 20.8 ms on 22 November, of the Mac's state rather than the release, as [a session after a restart](startup-F5b-45.md) showed: 28.3 ms, then 51.5 within the same session, of no change to the copies. The bundle 45.8 MB.
- **1.6.0**, Shortcuts and AppleScript, the search's filter and the releases by the CI: an AppleScript dictionary of windows, tabs and terminals, and Shortcuts' actions of windows, tabs, panes, sessions, layouts, text, keys and the mouse, of a consent to control Lokyr; the find bar's filter of the matching rows, and Find in All Tabs; each release built, signed, notarized and published by the CI at the merge of its release's branch. Against 1.5.0 in [1.6.0's sessions](ab-F5b-67.md), of ttybench, every budget holds but the startup's gap, past it for both bundles not notarized, and no measure is worse beyond its runs' spread: **the automation wakes nothing at rest**; the latency, the output and the window's motion 1.5.0's; a hidden session takes some 9.6 MiB less. [Of the releases' notarized DMGs](startup-F5b-68.md), 1.6.0's window shows 8.2 ms sooner than 1.5.0's, its gap to the floor app's window 76.6 ms against 80.9, past the budget for both.
- **1.6.1**, the backlog's first patch: the launch's last work after the first windows; the sessions' switcher off the main thread; an old lockfile's packages of themes and a value in a plugin's section's place, each refused alone; a nested shell's output kept through a resize; the scroll bar's own room where it shows always, and a click held on its track; a program's progress gone with it; the size label between splits; a new pane's folder of where its shell works; a password typed under broadcast kept to the panes at a password's prompt. Against 1.6.0 in [1.6.1's sessions](ab-F5b-128.md), of ttybench, every budget holds and no measure is worse beyond its runs' spread: **the window shows 13.1 ms sooner**, its gap to the floor app's window 29.2 ms against 40.7; the window at rest, the latency, the output, the scroll and the window's motion 1.6.0's. [Of the releases' notarized DMGs](startup-F5b-128.md), 1.6.1's window shows 13.8 ms sooner than 1.6.0's, its gap to the floor app's window 59.0 ms against 73.5, within the budget for 1.6.1 alone. The bundle 46.9 MB.
- **1.6.2**, a patch of the pinned prompt rows: a block's prompt rows stay pinned at the top of the pane while its command still prints past them, such as a build, and go while it draws at the top of the screen, such as a pager. Against 1.6.1 in [1.6.2's sessions](ab-F5b-156.md), of ttybench, of the output and the latency, every budget holds and no change is beyond its interval's noise: the output within 1.3 % either way; the latency's p50 16.55 ms against 15.49, past the summary's tolerance of 1 ms by 0.06 ms, its interval holding 0. The other measures 1.6.1's, not measured again.
- **1.7.0**, triggers and the panes as cards: triggers that highlight a pattern of the output, notify, mark the line or run a command; the panes of a split tab as cards of rounded corners and a header of the program's icon, its title and its folder, the card with the keyboard standing out, floating panes and popups alike; Blocks' pinned prompt rows while a command runs of a setting; the settings' larger text. Against 1.6.2 in [1.7.0's sessions](ab-F5b-125.md), of ttybench, every budget holds but the startup's gap, over it for both bundles, which are not notarized, and the startup, the window at rest, the latency, the scroll and the smooth scroll's frames are 1.6.2's. **Colored text is 2.0 % slower and the lines of numbers 1.5 % slower**, plain text and wide characters 1.6.2's; a trackpad's scroll by rows takes 0.11 ms more of a frame on the CPU. **Ten triggers cost nothing measurable**, `cat` at 306 MiB/s against 299 of none. **The cards cost nothing at rest** and 4.9 % more of a frame on the CPU than plain panes, and some 0.9 ms more of the GPU a frame of a scroll. The memory with the GPU's is 10.8 MiB larger, of the window's second drawable kept as the title names a script's program, both versions alike of a shell. The sessions found two costs that 1.7 fixed before them: the file watcher's new major version woke the app 3 times a second at rest, and a script's program was looked up at every frame, 0.7 ms of a frame on the CPU. [Of the releases' notarized DMGs](startup-F5b-125.md), 1.7.0 starts as 1.6.2, its window 2.8 ms later, within the noise, its gap to the floor app's window 94.7 ms against 87.9, past the budget for both; that session found the Mac holding 272 shells that panes closed as they started had left waiting, which 1.7.0 hangs up.
- **1.7.1**, the backlog's second patch: a floating pane's title kept to its header; Blocks' pinned prompt rows past a prompt's empty first line and in a shell started inside a command; the cursor hidden under a panel; a swipe kept to its direction; the keys of `[keys]` in the menus; a background tab's bell its own; OSC 9's numbered commands taken as a folder or ignored; triggers of no cost of a long scrollback; a plugin's notices named by their plugin, and its popups and the windows it opens kept from taking the keys while one types. Against 1.7.0 in [1.7.1's sessions](ab-F5b-191.md), of ttybench, of the areas that its fixes touch, every budget holds and no measure is worse: the latency, the window at rest, the output and the scrolls are 1.7.0's, the smooth scroll's frame on the CPU 1.5 % less. [Of the releases' notarized DMGs](startup-F5b-192.md), 1.7.1 starts as 1.7.0, its window 1.1 ms sooner, its gap to the floor app's window 54.1 ms against 50.9, within the noise and within the budget for both.

- **1.8.0**, remote hosts and the context menu: `ssh` of a terminal type that each host knows, Lokyr's integration installed on a host from a menu so that its commands get their blocks, a remote `file:line` opened in an editor that reaches the host, the tailnet's hosts and the ssh config's a key away, and files sent with Taildrop; the panes' animations as they split, float and close; a read-only pane; annotations of the selected text; a lock at a password's prompt; held keys that repeat; the settings' sidebar in groups; `snippets` in the registry. Against 1.7.1 in [1.8.0's sessions](ab-F5b-187.md), of ttybench, of the areas that it touches, every budget holds: the startup, the window at rest, the latency, the scrolls by rows and of a wheel, the smooth scroll's frames and the window's motion are 1.7.1's. **Plain text prints 1.3 % slower and wide characters 1.0 % slower**, each interval just short of 0, colored text 0.6 % faster and the lines of numbers 1.7.1's; a smooth scroll's frame takes 0.04 ms more of the CPU, 1.9 %. The memory is 0.6 MiB larger, of a binary 0.8 MB larger. The panes' animations [cost](animations-F5b-227.md) a frame at every refresh while a pane animates, about a millisecond of the CPU each, and nothing at rest.
- **1.8.1**, the backlog's third patch: the output of a program that keeps a status line on the last row kept in the scrollback; a line's end and a new row taken by the terminal in fewer steps; the tab's dots at 12 frames a second; a wheel's scroll that reads the window's scale at its own events alone; Connect to Host…'s ssh config read off the main thread; a config linked to a file of the home folder applied as it is saved; a floating pane's scroll bar; a drag or a selection ended as another app takes the focus; the Settings window's least size and a search on its Themes page; the terminal's core a library of its own on crates.io. Against 1.8.0 in [1.8.1's sessions](ab-F5b-274.md), of ttybench, of the areas that its fixes touch, every budget holds and no measure is worse: the window at rest, the latency, the memory, plain text's and wide characters' output, the lines of numbers and the smooth scroll's frames are 1.8.0's. **Colored text prints 2.7 % faster**, and a frame takes less of the CPU: 3.8 % of a wheel's scroll of plain text, 2.5 % of wide characters, 4.0 % of a smooth scroll.
- **1.9.0**, tmux: tmux's windows and panes as tabs and splits through its control mode, local or over ssh, detached as the window closes and a local session attached again at the next start; the settings' lists as tables, a folder's row chosen in the open panel; the Themes page's cards as many to a row as the window fits; a long notice's Show More; the command header's pill without its line; the dependencies at their latest versions. Against 1.8.1 in [1.9.0's sessions](ab-F5b-305.md), of ttybench, of the areas that it touches, every budget holds and no measure is worse: the startup, the memory, the window at rest, the latency and the output are 1.8.1's, each interval holding 0. The app's binary is 0.7 MB larger, of tmux's control mode and the grid layout, and the memory is 1.8.1's.
- **1.9.1**, the backlog's fourth patch: a tmux session that ended told in its pane; a small tmux pane kept as another divider moves; a tmux pane's password prompt kept from other apps and from the broadcast, as a pane's of its own on the Mac; a swipe's glide kept on the pane where it began; the find bar's search of the screen that shows and of what was printed since; the composed text's accents and its cells; Indic scripts in the cells that the shells count; a long path's notice shown whole; a plugin's own keys while its panel has the keyboard. Against 1.9.0 in [1.9.1's sessions](ab-F5b-326.md), of ttybench, of the areas that its fixes touch, every budget holds and no measure is worse: the latency, the window at rest, the output and the scrolls are 1.9.0's. **Wide characters print 1.3 % faster**, their interval just above 0, and the memory is 0.12 MiB smaller, of the quick check's two runs; the app's binary is 44 KB larger. [Its notarized DMG](startup-F5b-326.md) starts as 1.9.0's, its gap to the floor app's window at the budget for both, 72.1 ms against 69.9, within the noise.
- **1.10.0**, graphics, suggestions and themes: sixel images, images named by a file, placeholders and animations, inside tmux too; suggestions as one types at the prompt and a popup of completions, zsh's own among them; files dragged into a program and out of it; the cursor's trail and a background image; a drawn list of the fonts; a smart selection of four clicks, patterns of one's own and Quick Look; the Theme Editor in the browser and themes renamed. Against 1.9.1 in [1.10.0's sessions](ab-F5b-368.md), of ttybench, every budget holds: the startup, the memory, the window at rest, the latency, the scrolls and the window's motion are 1.9.1's. **Plain text prints 1.0 % slower and colored text 0.5 %**, each interval short of 0, wide characters within the noise, and **the lines of numbers 3.4 % faster**. A suggestion on screen adds 0.27 ms to a key's echo, within the noise. [A background image](background-image-F5c-13.md) costs 24 MiB and 0.23 ms of the GPU a frame while one shows, and [a screen of four sixel images](sixel-F5c-03.md) 24 MiB. The app's binary is 1.6 MB larger, and the memory is 1.9.1's.
- **1.10.1**, the backlog's fifth patch: a shell script's tab, and a pipeline's into a shell, told as a program that runs; the images that show drawn past `image-memory`; an image named by a file when its program ends at once; a large paste behind the keys in a tmux pane; a trigger's highlights kept behind a full-screen program; a suggestion kept through every way of editing the line; VoiceOver's words across rows; Lokyr's icon and its language chosen in a menu, the tab bar's texts in the language chosen, five icons in clay and every icon at the size of macOS's own. Against 1.10.0 in [1.10.1's sessions](ab-F5b-408.md), of ttybench, of the areas that its fixes touch, every budget holds: the latency, the memory, the window at rest and the output are 1.10.0's. **The lines of numbers print some 2 % slower** in both sessions, beyond the noise in the quick check and within it in the output's step.

## Every report

Every session's report, the newest first.

| Date | Report |
|---|---|
| 30 December 2026 | [1.10.1 against 1.10.0](ab-F5b-408.md) |
| 29 December 2026 | [1.10.0's startup of its notarized DMG](startup-F5b-368.md) |
| 28 and 29 December 2026 | [1.10.0 against 1.9.1](ab-F5b-368.md) |
| 24 December 2026 | [What a background image costs](background-image-F5c-13.md) |
| 22 December 2026 | [What sixel images cost](sixel-F5c-03.md) |
| 20 December 2026 | [1.9.1's startup of its notarized DMG](startup-F5b-326.md) |
| 19 December 2026 | [1.9.1 against 1.9.0](ab-F5b-326.md) |
| 16 December 2026 | [1.9.0's startup of its notarized DMG](startup-F5b-305.md) |
| 16 December 2026 | [1.9.0 against 1.8.1](ab-F5b-305.md) |
| 12 December 2026 | [1.8.1's startup of its notarized DMG](startup-F5b-274.md) |
| 12 December 2026 | [1.8.1 against 1.8.0](ab-F5b-274.md) |
| 11 December 2026 | [Where the app got slower from 1.0.0 to 1.8.0, and why](history-PF-11.md) |
| 11 December 2026 | [The app from 1.0.0 to 1.8.0, one session](history-PF-08.md) |
| 10 December 2026 | [The VT core's scroll, measured again](scroll-PF-06.md) |
| 9 December 2026 | [1.8.0's startup of its notarized DMG](startup-F5b-187.md) |
| 9 December 2026 | [1.8.0 against 1.7.1](ab-F5b-187.md) |
| 5 December 2026 | [What the panes' animations cost](animations-F5b-227.md) |
| 4 December 2026 | [1.7.1's startup of its notarized DMG](startup-F5b-192.md) |
| 4 December 2026 | [1.7.1 against 1.7.0](ab-F5b-191.md) |
| 2 December 2026 | [1.7.0's startup of its notarized DMG](startup-F5b-125.md) |
| 2 December 2026 | [1.7.0 against 1.6.2](ab-F5b-125.md) |
| 1 December 2026 | [What triggers cost](triggers-F5b-115.md) |
| 1 December 2026 | [Lokyr against the other terminals, of 1.6.1](compare-F5b-153.md) |
| 30 November 2026 | [1.6.2 against 1.6.1](ab-F5b-156.md) |
| 29 November 2026 | [1.6.1's startup of its notarized DMG](startup-F5b-128.md) |
| 29 November 2026 | [1.6.1 against 1.6.0](ab-F5b-128.md) |
| 29 November 2026 | [The startup's gap cut](startup-F5b-111.md) |
| 28 November 2026 | [Where the startup's gap goes](startup-F5b-110.md) |
| 28 November 2026 | [1.6.0's startup of its notarized DMG](startup-F5b-68.md) |
| 28 November 2026 | [1.6.0 against 1.5.0](ab-F5b-67.md) |
| 25 November 2026 | [The first windows first](startup-F5b-78.md) |
| 25 November 2026 | [The startup's gap, beside a floor app](startup-TB-23.md) |
| 25 November 2026 | [`cat` in a large window, 1.4.0 against 1.5.0](output-F5b-46.md) |
| 25 November 2026 | [A hidden session's windows and their frames](hidden-session-F5b-47.md) |
| 25 November 2026 | [Where 1.5.0's startup went](startup-F5b-45.md) |
| 25 November 2026 | [1.5.0's startup of its release's DMG](startup-F5b-21.md) |
| 24 November 2026 | [1.5.0 against 1.4.0](ab-F5b-20.md) |
| 22 November 2026 | [The restored scrollback's cost at the quit and the start](scrollback-F5b-04.md) |
| 22 November 2026 | [Lokyr against the other terminals, of 1.4.0's code](compare-F5a-78.md) |
| 21 November 2026 | [1.4.0 against 1.3.0](ab-F5a-78.md) |
| 18 November 2026 | [1.3.0 against 1.2.0](ab-F5a-17.md) |
| 16 November 2026 | [1.2.0 against 1.1.0](ab-F3b-29.md) |
| 14 November 2026 | [1.1.0 against 1.0.0](ab-F3b-20.md) |
| 13 November 2026 | [Lokyr against the other terminals, again](compare-F3-268.md) |
| 13 November 2026 | [1.0.0 against 0.9.0](ab-F3-85.md) |
| 12 November 2026 | [The inline images' cost when none shows](ab-F3-249.md) |
| 11 November 2026 | [0.9.0 against 0.8.0](ab-F4-42.md) |
| 9 November 2026 | [0.8.0's latency tail, startup and motion again, and `allow-jit`](rest-F4-58.md) |
| 9 November 2026 | [0.8.0 against 0.7.0](ab-F4-25.md) |
| 8 November 2026 | [The startup's gap at rest](startup-F3-228.md) |
| 8 November 2026 | [The cursor's movement's cost](movement-F3-72.md) |
| 8 November 2026 | [Lokyr again, against the other terminals of the first comparison](compare-F3-72.md) |
| 8 November 2026 | [0.7.0 against 0.5.1](ab-F3-77.md) |
| 7 November 2026 | [The search of 100 000 lines through the app's service](search-F3-52.md) |
| 7 November 2026 | [0.5.1 against 0.5.0](ab-F3-190.md) |
| 6 November 2026 | [The build of 6 November against 0.5.0, and the single tab's title](ab-F3-49.md) |
| 5 November 2026 | [The window's motion, its resize and the cursor's fades](motion-F3-152.md) |
| 5 November 2026 | [The latency beside a plugin on its own thread that renders without pause](latency-F3-35.md) |
| 5 November 2026 | [The latency's tail and the startup of 0.5.0, bisected](latency-F3-163.md) |
| 5 November 2026 | [0.5.0 against 0.4.0](ab-F3-40.md) |
| 4 November 2026 | [The latency's tail of 0.4.0, a first session](latency-F3-135.md) |
| 4 November 2026 | [0.4.0 against 0.3.0](ab-F3-29.md) |
| 2 November 2026 | [The first frame a refresh later than 0.2.0's](startup-F3-105.md) |
| 2 November 2026 | [0.3.0 against 0.2.0](ab-F3-83.md) |
| 2 November 2026 | [The architecture of the MVP against the single pane's](ab-F3-13.md) |
| 31 October 2026 | [Startup](startup-F2-53.md) |
| 31 October 2026 | [CPU per frame and throughput on screen](onscreen-F2-56.md) |
| 31 October 2026 | [Latency](latency-F2-54.md) |
| 31 October 2026 | [A frame's new glyphs](glyphs-F2-146.md) |
| 31 October 2026 | [Lokyr against the other terminals](compare-F2-134.md) |
| 30 October 2026 | [Drawables at 60 Hz](drawables-F2-57.md) |
| 29 October 2026 | [Idle, memory and GPU memory](idle-memory-F2-55.md) |
| 25 October 2026 | [Throughput of the finished VT core](throughput-F1-56.md) |
| 23 October 2026 | [Throughput after the performance fixes](throughput-F1-51.md) |
| 23 October 2026 | [Throughput of the review fixes](throughput-F1-133.md) |
| 20 October 2026 | [Instruction counts in CI](instructions-F1-52.md) |
| 19 October 2026 | [Throughput of the VT core](throughput-F1-50.md) |
| 19 October 2026 | [Search over the scrollback](search-F1-54.md) |
| 18 October 2026 | [esctest, after the second compatibility fixes](esctest-F1-46.md) |
| 18 October 2026 | [esctest, after the first compatibility fixes](esctest-F1-45.md) |
| 18 October 2026 | [esctest, before the compatibility fixes](esctest-F1-44.md) |
| 12 October 2026 | [The baseline of the existing terminals](baseline-F0.md) |
