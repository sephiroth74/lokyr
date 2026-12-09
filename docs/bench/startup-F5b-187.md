# 1.8.0's startup of its notarized DMG

Measured on 9 December 2026, from 21:14 to 21:22, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.8.0 copy is the release's candidate, of the release's code. The session ran of the releases' script, [`run.sh`](../../tools/bench/sessions/candidate/run.sh); its log, [`session.log`](startup-F5b-187/session.log), and ttybench's report are in [startup-F5b-187](startup-F5b-187/).

## Method

The copies were 1.7.1's app of its release's DMG, build 202612041948, and 1.8.0's app of its candidate's DMG, build 202612091907, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. 1.8.0's panes' animations were at their default, on, as 1.7.1 doesn't know their key; a launch opens one pane, which doesn't animate. Each copy kept its state in a folder of its own.

- **ttybench 0.4.1**: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **One session**, after a run of two rounds that checked the script end to end, which is not kept.

The Mac was an Apple M5 Pro on AC power, macOS 27.2.1, up for 14 days and 12 hours. The display was a Dell P2721Q at 60 Hz and a scale of 2, looking like 2560 × 1440 points, the display of 1.7.1's session. The load average was 1.9 to 3.7 through the runs, as [the report's runs](startup-F5b-187/ttybench-2026-12-09-2114/report.md#runs) tell.

## Results

[The session's report](startup-F5b-187/ttybench-2026-12-09-2114/report.md):

| Measure | 1.7.1 | 1.8.0 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window, the median of 32 | 288.6 ms | 295.2 ms | +6.6 ms, −0.6 … +17.3 | |
| Its window after the floor app's | 50.4 ms | 53.2 ms | +2.8 ms, −4.6 … +15.8 | ≤ 70 ms ✔ both |
| The floor app's window | 239.0 ms | 240.8 ms | +1.8 ms, −4.3 … +8.5 | |
| The launch to running the shell's command | 649.7 ms | 660.8 ms | +11.1 ms, +1.1 … +23.3 | |

- **1.8.0's window comes as 1.7.1's**: 6.6 ms later and its gap 2.8 ms longer, both within the noise, as [the A/B of bundles](ab-F5b-187.md#results) found them too.
- **The startup's gap is within its budget for both versions**, 50.4 and 53.2 ms of 70.
- **The shell runs its first command 11.1 ms later**, an interval just past 0, though [the A/B](ab-F5b-187.md#results) found it 1.1 ms sooner, within the noise. Of those 11.1 ms, the window's 6.6 are within the noise. The shell's own start, from the window to its first command, takes 364.7 ms against 358.0 for 1.7.1: 6.7 ms more, its interval −3.5 … +12.4 holding 0, though each of the four cycles found 1.8.0's 2 to 6 ms longer. 1.8 adds the functions of `ssh`'s integration to the shell integration that each new shell reads. A cost of a few milliseconds there is possible; its cause is not found yet.
- **1.7.1 started its window 19.8 ms sooner** than its candidate, of the same code, in [its own session of 4 December](startup-F5b-192.md#results), 288.6 ms against 308.4, and its gap was 3.7 ms shorter, 50.4 against 54.1, of the Mac's state, which is why each release measures the one before beside it, in one session.

## The session's files

- [ttybench-2026-12-09-2114](startup-F5b-187/ttybench-2026-12-09-2114/report.md): the session, the release's figures.
- [session.log](startup-F5b-187/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as the session started and ended.
