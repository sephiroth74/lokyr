# 1.10.1's startup of its notarized DMG

Measured on 1 January 2027, from 17:16 to 19:06, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.10.1 copy is the release's candidate: what came after it is a fix of a test and the pages. The session ran of the releases' script, [`run.sh`](../../tools/bench/sessions/candidate/run.sh); its log, [`session.log`](startup-F5b-408/session.log), and ttybench's report are in [startup-F5b-408](startup-F5b-408/).

## Method

The copies were 1.10.0's app of its release's DMG, build 202612291631, and 1.10.1's app of its candidate's DMG, build 202612301559, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. Each kept its state in a folder of its own.

- **ttybench 0.5.2**: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **Each run waited for a quiet Mac**, ten minutes at most, and one that another program's work disturbed ran again, twice at most, as [A quiet Mac](../../tools/bench/sessions/README.md#a-quiet-mac) tells.

The Mac was an Apple M5 Pro on AC power, macOS 27.3.1, up for 7 days and 20 hours. The display was a Samsung U28E590 at 60 Hz, looking like 2560 × 1440 at a scale of 2, as in 1.10.0's session. The load average was 1.3 to 6.0 through the runs kept, as [the report's runs](startup-F5b-408/ttybench-2027-01-01-1716/report.md#runs) tell.

## Results

[The session's report](startup-F5b-408/ttybench-2027-01-01-1716/report.md), the medians of 32 rounds of each copy, lower is better:

| Measure | 1.10.0 | 1.10.1 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window | 320.1 ms | 315.0 ms | −5.1 ms, −12.2 … +5.8 | |
| Its window after the floor app's | 74.7 ms | 69.3 ms | −5.4 ms, −17.9 … +6.9 | ≤ 70 ms ✔ 1.10.1, ✘ 1.10.0 |
| The floor app's window | 243.3 ms | 246.4 ms | +3.2 ms, −5.0 … +10.4 | |
| The launch to running the shell's command | 809.4 ms | 797.1 ms | −12.3 ms, −62.2 … +49.6 | |

- **1.10.1 starts as 1.10.0**: its window 5.1 ms sooner, its gap 5.4 ms shorter, every change within the noise. 1.10.1 changes no code of the launch's work, so that neither is a gain to count on.
- **The gap is at its budget**, 0.7 ms within 70 for 1.10.1 and 4.7 ms over it for 1.10.0. 1.10.0's own code had a gap of 82.4 ms on 29 December, [in its own session](startup-F5b-368.md#results), on the same display: since then its window comes 7.6 ms later, 320.1 ms against 312.5, and the floor app's window 10.9 ms later, 243.3 against 232.4.
- **Half of the runs started on a Mac that was not quiet.** Something on screen kept drawing for the first hour and a half, WindowServer at 6 to 20 % of a core, so that the first two cycles started after their ten minutes of waiting. The last two started quiet. The two halves tell the same: a gap of 73.7 ms against 70.1 in the first, and of 75.6 against 68.8 in the second.
- **Every round ran**: eight runs, 32 rounds of each copy, none failed. Seven more runs were disturbed, by macOS's own services, and their rounds are left out. 1.10.1's run of the last cycle was disturbed three times, by two services of Shortcuts and Siri the last one, and is kept; its median gap, 69.6 ms, is its copy's.

## The session's files

- [ttybench-2027-01-01-1716](startup-F5b-408/ttybench-2027-01-01-1716/report.md): the session, the release's figures.
- [session.log](startup-F5b-408/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as the session started and ended. The Mac's security and management agents are told by what they are, not by their names.
