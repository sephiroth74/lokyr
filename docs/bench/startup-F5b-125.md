# 1.7.0's startup of its notarized DMG

Measured on 2 December 2026, in two sessions, from 20:16 to 20:22 and from 20:36 to 20:42, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.7.0 copy is the release's candidate, of the same code as the release but for the fix below, which a pane's closing alone runs. The sessions' script, [`run.sh`](startup-F5b-125/run.sh), their log, [`session.log`](startup-F5b-125/session.log), and ttybench's reports are in [startup-F5b-125](startup-F5b-125/).

## Method

The copies were 1.6.2's app of its release's DMG, build 202612010821, and 1.7.0's app of its candidate's DMG, build 202612021822, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. Each kept its state in a folder of its own.

- **ttybench**, each session alike: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **Two sessions.** The first found the Mac holding 272 shells that panes closed as they started had left waiting, the tests' panes nearly all, as [below](#shells-left-waiting) tells. They were ended, and the second session measured the Mac without them. Its figures are the release's.

The Mac was an Apple M5 Pro on AC power, up for 7 days and 11 hours. The display was an external one at 60 Hz and a scale of 2, of 2560 × 1440 points, and the load average was 1.6 to 3.9 through the runs, as the reports' runs tell, a network filter taking up to 37 % of a core as some runs ended.

## Results

The second session, [its report](startup-F5b-125/ttybench-2026-12-02-2034/report.md):

| Measure | 1.6.2 | 1.7.0 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window, the median of 32 | 337.5 ms | 340.2 ms | +2.8 ms, −7.7 … +10.0 | |
| Its window after the floor app's | 87.9 ms | 94.7 ms | +6.7 ms, −9.3 … +15.8 | ≤ 70 ms ✘ both |
| The floor app's window | 245.5 ms | 244.6 ms | −0.8 ms, −9.8 … +6.7 | |
| The launch to running the shell's command | 649.8 ms | 645.1 ms | −4.7 ms, −12.2 … +4.3 | |

The first session, [its report](startup-F5b-125/ttybench-2026-12-02-2014/report.md), of the 272 waiting shells:

| Measure | 1.6.2 | 1.7.0 | Change, its 95 % interval |
|---|---|---|---|
| The launch to the window, the median of 32 | 349.7 ms | 347.1 ms | −2.6 ms, −7.7 … +5.1 |
| Its window after the floor app's | 94.0 ms | 94.7 ms | +0.6 ms, −15.2 … +22.3 |
| The floor app's window | 253.8 ms | 252.8 ms | −0.9 ms, −19.5 … +12.6 |

- **1.7.0 starts as 1.6.2**, in both sessions: the window within 3 ms of 1.6.2's, either way, and the gap within the noise. [The A/B of bundles](ab-F5b-125.md#results) found the same, 358.1 against 356.2 ms.
- **The startup's gap is past its budget for both versions**, 87.9 and 94.7 ms of 70, as in the A/B, 78.3 and 87.6. 1.6.2's startup is 1.6.1's code, whose gap was 59.0 ms on 29 November, [of the same script](startup-F5b-128.md#results), its window at 315.2 ms: the same code's window comes 22 ms later here, and the floor app's 11 ms sooner. The Mac's state, which moved the gap of the same copies by tens of milliseconds before, [after a restart](startup-F5b-45.md#why-the-gap-moves), is the lead, and the display's scale, of 3008 × 1692 points on 29 November and 2560 × 1440 here, another; no change of the release's code is.
- **Ending the waiting shells brought the windows some 10 ms sooner**, Lokyr's and the floor app's alike, so that the gap stayed where it was: they were not its cause.

## Shells left waiting

As the first session began, the Mac held 272 `login` processes whose terminal had gone, each with its shell, since 25 November: 816 processes, and 272 of the 511 pseudo-terminals that macOS gives at most. Each shell was zsh, waiting in its start to open `/dev/tty`. A pane closed while its shell still starts drops the terminal's carrier, and the open waits for a carrier that never comes again. Closing a pane hangs up its program, `login`, which runs as root and which an app's signal does not reach, and the terminal's foreground jobs but the program's own, which a shell still starting is part of; the system's hangup goes to `login` alone. Nearly all of them came of the app's tests, which open and close panes within milliseconds; four were plain shells. A pane closed as its shell starts, such as a tab opened and closed at once, left one too, in 1.6.2 as in the releases before. 1.7.0 hangs up the program's own process group too, which holds its shells.

## The sessions' files

- [ttybench-2026-12-02-2034](startup-F5b-125/ttybench-2026-12-02-2034/report.md): the second session, the release's figures.
- [ttybench-2026-12-02-2014](startup-F5b-125/ttybench-2026-12-02-2014/report.md): the first session, of the 272 waiting shells.
- [session.log](startup-F5b-125/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as each session started and ended.
