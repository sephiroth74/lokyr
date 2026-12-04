# 1.7.1's startup of its notarized DMG

Measured on 4 December 2026, from 20:36 to 20:42, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.7.1 copy is the release's candidate, of the release's code. The session ran of the releases' script, [`run.sh`](../../tools/bench/sessions/candidate/run.sh); its log, [`session.log`](startup-F5b-192/session.log), and ttybench's report are in [startup-F5b-192](startup-F5b-192/).

## Method

The copies were 1.7.0's app of its release's DMG, build 202612021959, and 1.7.1's app of its candidate's DMG, build 202612041736, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. Each kept its state in a folder of its own.

- **ttybench 0.4.1**: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **One session**, after a run of two rounds that checked the script end to end, which is not kept.

The Mac was an Apple M5 Pro on AC power, macOS 27.2.1, up for 9 days and 12 hours. The display was a Dell P2721Q at 60 Hz and a scale of 2, looking like 2560 × 1440 points, the display of 1.7.0's session. The load average was 2.2 to 4.7 through the runs, as [the report's runs](startup-F5b-192/ttybench-2026-12-04-2034/report.md#runs) tell: a system service took a whole core as the session started, and the file indexer half a core as one run ended.

## Results

[The session's report](startup-F5b-192/ttybench-2026-12-04-2034/report.md):

| Measure | 1.7.0 | 1.7.1 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window, the median of 32 | 309.5 ms | 308.4 ms | −1.1 ms, −7.5 … +5.7 | |
| Its window after the floor app's | 50.9 ms | 54.1 ms | +3.3 ms, −6.3 … +16.7 | ≤ 70 ms ✔ both |
| The floor app's window | 258.1 ms | 257.9 ms | −0.1 ms, −15.9 … +12.4 | |
| The launch to running the shell's command | 620.5 ms | 621.5 ms | +1.0 ms, −7.1 … +7.7 | |

- **1.7.1 starts as 1.7.0**: its window 1.1 ms sooner and its gap 3.3 ms longer, both within the noise. 1.7.1 changes no code of the launch's work, which is why [its A/B of bundles](ab-F5b-191.md#method) left the startup out.
- **The startup's gap is within its budget for both versions**, 50.9 and 54.1 ms of 70. On 2 December, [the same script and display](startup-F5b-125.md#results) measured 1.7.0's candidate at 94.7 ms of gap and 340.2 ms to its window, past the budget. 1.7.0's release differs from that candidate by a fix that runs as a pane closes, not as the app starts. Here 1.7.0's window comes 30.7 ms sooner than that day, and the floor app's 13.5 ms later, so that the gap is 43.8 ms shorter. No change of code explains it. The Mac's state moved the same copies' gap by tens of milliseconds before, [after a restart](startup-F5b-45.md#why-the-gap-moves) too, which is why each release measures the one before beside it, in one session.

## The session's files

- [ttybench-2026-12-04-2034](startup-F5b-192/ttybench-2026-12-04-2034/report.md): the session, the release's figures.
- [session.log](startup-F5b-192/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as the session started and ended.
