# 1.10.0's startup of its notarized DMG

Measured on 29 December 2026, from 13:06 to 13:16, from a terminal with VS Code closed. As for the releases before, both copies here are of notarized disk images, because a copy that is not notarized starts otherwise than the same code notarized. The 1.10.0 copy is the release's candidate, of the release's code. The session ran of the releases' script, [`run.sh`](../../tools/bench/sessions/candidate/run.sh); its log, [`session.log`](startup-F5b-368/session.log), and ttybench's report are in [startup-F5b-368](startup-F5b-368/).

## Method

The copies were 1.9.1's app of its release's DMG, build 202612200821, and 1.10.0's app of its candidate's DMG, build 202612290950, both notarized, their tickets stapled, both accepted by Gatekeeper. Both used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml): Menlo at 13 points, 120 × 40 cells, smooth scrolling and Blocks off. Each kept its state in a folder of its own.

- **ttybench 0.5.2**: each copy and the floor app launched 30 times first, then four cycles of eight rounds of each copy, in the orders AB BA BA AB, the same pause of 2 s before each run. Each round launches Lokyr and ttybench's floor app, the least AppKit app that shows a window, both by `open`, and times both windows on screen. The gap is Lokyr's window less the floor app's, the releases' startup gap.
- **Each run waited for a quiet Mac**, and one that another program's work disturbed ran again, as [A quiet Mac](../../tools/bench/sessions/README.md#a-quiet-mac) tells.

The Mac was an Apple M5 Pro on AC power, macOS 27.3.1, up for 4 days and 16 hours. The display was a Samsung U28E590 at 60 Hz, looking like 2560 × 1440 at a scale of 2, as in 1.9.1's session. The load average was 1.6 to 3.5 through the runs kept, as [the report's runs](startup-F5b-368/ttybench-2026-12-29-1303/report.md#runs) tell.

## Results

[The session's report](startup-F5b-368/ttybench-2026-12-29-1303/report.md), the medians of 32 rounds of each copy, lower is better:

| Measure | 1.9.1 | 1.10.0 | Change, its 95 % interval | Budget |
|---|---|---|---|---|
| The launch to the window | 309.4 ms | 312.5 ms | +3.1 ms, −4.8 … +11.0 | |
| Its window after the floor app's | 81.9 ms | 82.4 ms | +0.4 ms, −10.9 … +12.1 | ≤ 70 ms ✘ both |
| The floor app's window | 230.7 ms | 232.4 ms | +1.7 ms, −4.8 … +11.6 | |
| The launch to running the shell's command | 839.1 ms | 829.1 ms | −10.0 ms, −157.7 … +120.3 | |

- **1.10.0 starts as 1.9.1**: its window 3.1 ms later, its gap 0.4 ms longer, every change within the noise. The A/B of bundles [found the same](ab-F5b-368.md#results), 2.3 and 1.7 ms. 1.10.0 starts two more plugins, the suggestions and the completions, and its binary is 1.6 MB larger.
- **The gap is past its budget for both versions**, 11.9 and 12.4 ms over 70. 1.9.1's own code had a gap of 72.1 ms on 20 December, [in its own session](startup-F5b-326.md#results), on the same display. Since then its window comes 7.3 ms sooner, 309.4 ms against 316.7, and the floor app's window 13.8 ms sooner, 230.7 against 244.5. The gap grew as the floor app gained more than Lokyr did, as [on 16 December](startup-F5b-305.md#results), when it was 81.1 ms for 1.9.0 with the floor app's window at 236.2.
- **The shell's own start varies more than Lokyr's**: from the window to its first command, the median of each round's, 532.0 ms for 1.9.1 and 512.8 for 1.10.0, against 473.9 for 1.9.1 on 20 December. The launch to the command took from 712 to 1624 ms over the rounds of both copies.
- **Every round ran**: eight runs, 32 rounds of each copy, none failed. One run of 1.9.1 ran again twice, disturbed by a service of macOS's and then by a browser, and its disturbed rounds are left out.

## The session's files

- [ttybench-2026-12-29-1303](startup-F5b-368/ttybench-2026-12-29-1303/report.md): the session, the release's figures.
- [session.log](startup-F5b-368/session.log): the copies' builds, stapling and Gatekeeper, and the Mac's conditions as the session started and ended. The Mac's security and management agents are told by what they are, not by their names.
