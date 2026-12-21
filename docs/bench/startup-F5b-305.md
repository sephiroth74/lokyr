# 1.9.0's startup of its notarized DMG

Measured on 16 December 2026 in two sessions, from 21:31 to 21:39 and from 21:48 to 21:56, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.9.0 copy is the release's candidate, of the release's code. The sessions ran of the releases' script, [`run.sh`](../../tools/bench/sessions/candidate/run.sh); its log, [`session.log`](startup-F5b-305/session.log), and ttybench's reports are in [startup-F5b-305](startup-F5b-305/).

## Method

The copies were 1.8.1's app of its release's DMG, build 202612121520, and 1.9.0's app of its candidate's DMG, build 202612161854, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. Each kept its state in a folder of its own.

- **ttybench 0.4.1**: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **The second session is the release's figures.** The first ran on the display looking like 3008 × 1692 at a scale of 2, 6016 × 3384 pixels to compose, as the A/B's steps had, with WindowServer at 30 % of a core as it started, before any launch, as something on screen kept drawing. For the second, the display looked like 2560 × 1440, 5120 × 2880 pixels, as many as the display of 1.8.1's session, and the script waited for the Mac to be quiet first, as [`quiet.py`](https://github.com/sephiroth74/lokyr/blob/v1.9.0/tools/bench/sessions/quiet.py) tells: the load below 3, WindowServer at 5 % of a core at most, no app above 3 % and none of the system's processes above 10 %. It started with WindowServer at 1.6 %. Both sessions found the same.

The Mac was an Apple M5 Pro on AC power, macOS 27.3, up for a day and 7 hours. The display was a Samsung U28E590 at 60 Hz and a scale of 2. In the second session the load average was 1.6 to 6.9 through the runs, as [the report's runs](startup-F5b-305/ttybench-2026-12-16-2148/report.md#runs) tell, of the system's work.

## Results

[The second session's report](startup-F5b-305/ttybench-2026-12-16-2148/report.md), the medians of 32 rounds of 1.8.1 and 24 of 1.9.0, lower is better:

| Measure | 1.8.1 | 1.9.0 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window | 316.1 ms | 314.7 ms | −1.3 ms, −6.1 … +6.6 | |
| Its window after the floor app's | 78.1 ms | 81.1 ms | +3.0 ms, −8.7 … +16.9 | ≤ 70 ms ✘ both |
| The floor app's window | 237.8 ms | 236.2 ms | −1.6 ms, −13.4 … +6.3 | |
| The launch to running the shell's command | 826.4 ms | 824.9 ms | −1.5 ms, −93.2 … +30.6 | |

- **1.9.0's window comes as 1.8.1's** in both sessions: 1.3 ms sooner here and 5.4 ms sooner in [the first](startup-F5b-305/ttybench-2026-12-16-2131/report.md), 307.1 ms against 312.5; its gap 3.0 ms longer here and 1.5 ms shorter in the first, 79.5 ms against 81.0. Every change is within the noise.
- **The startup's gap is past its budget for both versions**, 78.1 and 81.1 ms of 70, and in the first session 81.0 and 79.5, of the Mac's state rather than of 1.9's code. 1.8.1's code measured 53.0 ms on 12 December, [in its own session](startup-F5b-274.md#results), of macOS 27.2.1 and another display. Since then Lokyr's window comes 19 ms later, 316.1 ms against 297.0, and the floor app's 6 ms sooner, 237.8 against 243.9, for both versions alike. The shell's own start, from the window to its first command, the median of each round's, takes 508.8 ms for 1.8.1 and 510.6 for 1.9.0, against 353.3 on 12 December: the Mac starts the shell's processes some 155 ms later than it did. The next version looks into the gap past the budget, which no change of the code here explains.
- **One launch of 1.9.0 ran no command.** In the second session's fourth cycle, 1.9.0's window showed in the run's first round, and its shell had not run ttybench's payload 30 s later, so that the run failed and its eight rounds are missing. The load was 6.4 as it started, and as it ended the Mac's antivirus took 21 % of a core, BiomeAgent 19 % and WindowServer 18 %. Lokyr's log holds nothing, and no crash was reported. No other round of 1.9's code failed that day: the A/B's startup step launched it 32 times, the first session 32 and the second 24 more, besides each one's 30 launches first. 1.9 does not change how a pane starts its shell, and later sessions watch for it again.

## The session's files

- [ttybench-2026-12-16-2148](startup-F5b-305/ttybench-2026-12-16-2148/report.md): the second session, the Mac quiet, the release's figures.
- [ttybench-2026-12-16-2131](startup-F5b-305/ttybench-2026-12-16-2131/report.md): the first session, WindowServer busy.
- [session.log](startup-F5b-305/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as each session started and ended.
