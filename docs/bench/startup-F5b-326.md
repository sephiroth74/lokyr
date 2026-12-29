# 1.9.1's startup of its notarized DMG

Measured on 20 December 2026, from 09:04 to 09:12, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.9.1 copy is the release's candidate, of the release's code. The session ran of the releases' script, [`run.sh`](../../tools/bench/sessions/candidate/run.sh); its log, [`session.log`](startup-F5b-326/session.log), and ttybench's report are in [startup-F5b-326](startup-F5b-326/).

## Method

The copies were 1.9.0's app of its release's DMG, build 202612162119, and 1.9.1's app of its candidate's DMG, build 202612200614, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. Each kept its state in a folder of its own.

- **ttybench 0.4.1**: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **The Mac quiet first**: the script waited for it, as [`quiet.py`](https://github.com/sephiroth74/lokyr/blob/v1.9.1/tools/bench/sessions/quiet.py) tells: the load below 3, WindowServer at 5 % of a core at most, no app above 3 % and none of the system's processes above 10 %. It started at a load of 0.91, with WindowServer at 1.7 %.

The Mac was an Apple M5 Pro on AC power, macOS 27.3, up for 4 days and 18 hours. The display was a Samsung U28E590 at 60 Hz, looking like 2560 × 1440 at a scale of 2, as in 1.9.0's session. The load average was 1.2 to 2.3 through the runs, as [the report's runs](startup-F5b-326/ttybench-2026-12-20-0904/report.md#runs) tell.

## Results

[The session's report](startup-F5b-326/ttybench-2026-12-20-0904/report.md), the medians of 32 rounds of each copy, lower is better:

| Measure | 1.9.0 | 1.9.1 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window | 318.2 ms | 316.7 ms | −1.5 ms, −9.9 … +2.3 | |
| Its window after the floor app's | 69.9 ms | 72.1 ms | +2.2 ms, −9.4 … +12.1 | ≤ 70 ms, ✔ 1.9.0, ✘ 1.9.1 |
| The floor app's window | 248.8 ms | 244.5 ms | −4.3 ms, −16.4 … +9.7 | |
| The launch to running the shell's command | 764.6 ms | 788.0 ms | +23.4 ms, −58.7 … +63.9 | |

- **1.9.1 starts as 1.9.0**: its window 1.5 ms sooner, its gap 2.2 ms longer, every change within the noise. 1.9.1 changes no code of the launch's work.
- **The gap is at its budget for both versions**: 1.9.0's median 0.1 ms within it, 1.9.1's 2.1 ms past it. Each cycle's medians of the two copies overlap, from 67.0 to 77.3 ms for 1.9.0 and from 69.1 to 76.9 for 1.9.1. On 16 December, [in 1.9.0's own session](startup-F5b-305.md#results), 1.9.0's candidate, of build 202612161854, had a gap of 81.1 ms on the same display, and its window came in 314.7 ms: the floor app's window came 12.6 ms sooner that day, 236.2 ms against 248.8 now, so that the gap moved with the floor app's start more than with Lokyr's, 3.5 ms later now.
- **The shell's own start is shorter than on 16 December**: from the window to its first command, the median of each round's, 453.5 ms for 1.9.0 and 473.9 for 1.9.1, against 510.6 for 1.9.0 on 16 December, of the Mac's state, as 1.9.0's code took both.
- **Every round ran**: eight runs, 32 rounds of each copy, none failed. The launch of 1.9.0 that ran no command on 16 December did not happen again.

## The session's files

- [ttybench-2026-12-20-0904](startup-F5b-326/ttybench-2026-12-20-0904/report.md): the session, the release's figures.
- [session.log](startup-F5b-326/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as the session started and ended.
