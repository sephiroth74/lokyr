# 1.8.1's startup of its notarized DMG

Measured on 12 December 2026, from 14:58 to 15:06, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.8.1 copy is the release's candidate, of the release's code. The session ran of the releases' script, [`run.sh`](../../tools/bench/sessions/candidate/run.sh); its log, [`session.log`](startup-F5b-274/session.log), and ttybench's report are in [startup-F5b-274](startup-F5b-274/).

## Method

The copies were 1.8.0's app of its release's DMG, build 202612100630, and 1.8.1's app of its candidate's DMG, build 202612121228, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. Each kept its state in a folder of its own.

- **ttybench 0.4.1**: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **The second of two sessions**: a first session of the same copies, from 14:41 to 14:49, lost its files to a cleaning of the repository's build folder before they were copied here, so that this one ran again of the same steps. The first found the same: 1.8.1's window 303.6 ms against 299.7, and its gap 61.8 ms against 55.4, both within the noise, the gap within the budget for both.

The Mac was an Apple M5 Pro on AC power, macOS 27.2.1, up for 17 days and 6 hours. The display was a Dell P2721Q at 60 Hz and a scale of 2, looking like 2560 × 1440 points, the display of 1.8.0's session. The load average was 1.3 to 5.0 through the runs, as [the report's runs](startup-F5b-274/ttybench-2026-12-12-1458/report.md#runs) tell, of the system's work: a network extension of the Mac's took 12 to 21 % of a core as three runs ended.

## Results

[The session's report](startup-F5b-274/ttybench-2026-12-12-1458/report.md), the medians of 32 rounds, lower is better:

| Measure | 1.8.0 | 1.8.1 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window | 300.5 ms | 297.0 ms | −3.5 ms, −15.9 … +3.2 | |
| Its window after the floor app's | 52.7 ms | 53.0 ms | +0.3 ms, −11.1 … +10.5 | ≤ 70 ms ✔ both |
| The floor app's window | 247.0 ms | 243.9 ms | −3.1 ms, −10.1 … +4.0 | |
| The launch to running the shell's command | 656.0 ms | 650.1 ms | −5.9 ms, −12.5 … +6.0 | |

- **1.8.1's window comes as 1.8.0's**: 3.5 ms sooner and its gap 0.3 ms longer, both within the noise. 1.8.1 changes no code of the launch's work, and [its A/B of bundles](ab-F5b-274.md#method) left the startup out.
- **The startup's gap is within its budget for both versions**, 52.7 and 53.0 ms of 70.
- **The shell runs its first command as 1.8.0's**, 5.9 ms sooner, within the noise. The shell's own start, from the window to its first command, the median of each round's, takes 353.3 ms against 353.2 for 1.8.0. In [1.8.0's own session of 9 December](startup-F5b-187.md#results), 1.8.0's took 6.7 ms more than 1.7.1's, within the noise; here 1.8.1 adds nothing to it.
- **1.8.0's release started its window 5.3 ms later** than its candidate, of the same code on macOS, in [its own session of 9 December](startup-F5b-187.md#results), 300.5 ms against 295.2, and its gap was 0.5 ms shorter, 52.7 against 53.2, of the Mac's state, which is why each release measures the one before beside it, in one session.

## The session's files

- [ttybench-2026-12-12-1458](startup-F5b-274/ttybench-2026-12-12-1458/report.md): the session, the release's figures.
- [session.log](startup-F5b-274/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as the session started and ended.
