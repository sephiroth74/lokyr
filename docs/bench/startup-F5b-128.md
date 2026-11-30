# 1.6.1's startup of its notarized DMG

Measured on 29 November 2026, from 23:48 to 23:53, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.6.1 copy is the release's candidate, of the same code as the release. The session's script, [`run.sh`](startup-F5b-128/run.sh), its log, [`session.log`](startup-F5b-128/session.log), and ttybench's report are in [startup-F5b-128](startup-F5b-128/).

## Method

The copies were 1.6.0's app of its release's DMG, build 202611281352, and 1.6.1's app of its candidate's DMG, build 202611292151, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off.

- **ttybench**, [its session's report](startup-F5b-128/ttybench-2026-11-29-2345/report.md): each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- The first frame and its gap to a minimal app, which `lokyr-bench` measured for the releases before, were not measured: the releases' startup is ttybench's from 1.6.1 on.

The Mac was an Apple M5 Pro on AC power, up for 4 days and 15 hours. The display was an external one at 60 Hz and a scale of 2, of 3008 × 1692 points, and the load average was 2.6 to 6.5, as [the report's runs](startup-F5b-128/ttybench-2026-11-29-2345/report.md#runs) tell.

## Results

| Measure | 1.6.0 | 1.6.1 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window, the median of 32 | 329.0 ms | 315.2 ms | −13.8 ms, −19.5 … −3.0 | |
| Its window after the floor app's | 73.5 ms | 59.0 ms | −14.5 ms, −24.8 … +6.1 | ≤ 70 ms: 1.6.0 ✘, 1.6.1 ✔ |
| The floor app's window | 256.6 ms | 256.6 ms | ±0, −13.9 … +9.9 | |
| The launch to running the shell's command | 829.5 ms | 816.4 ms | −13.1 ms, −38.4 … +18.8 | |

- **1.6.1 starts quicker than 1.6.0**: its window comes 13.8 ms sooner, beyond the noise, and sooner in each of the four cycles, as the launch's last work, the menu bar, the global keys and the files' watches, comes after the first windows. [The A/B of bundles](ab-F5b-128.md#results) found 13.1 ms the same day.
- **The startup's gap holds its budget for 1.6.1**, 59.0 ms of 70, and not for 1.6.0, 73.5 ms. The change, 14.5 ms, is within the noise of this session's runs, whose gaps spread from 17 to 138 ms, though 1.6.1's cycle's median is below 1.6.0's in three cycles of four; [the A/B](ab-F5b-128.md#results) told it beyond the noise, 29.2 against 40.7 ms.
- **Both copies' windows came some 27 ms later than in the A/B's session**, the same day, and the floor app's 3 to 6 ms sooner, so that both gaps are longer here: a session of other hours, which only the A/B within one session compares.
- **A browser's page took nearly two cores** as one of 1.6.1's runs ended, the third cycle's, whose gap's median was its highest but one.
