# The startup's gap cut

Measured on 29 November 2026, from 06:11 to 06:21. [Where the startup's gap goes](startup-F5b-110.md) pointed to two cuts. This report measures each against 1.6.0, by ttybench's startup gap: Lokyr's window on screen less the window of ttybench's floor app. The session's script, [`run.sh`](startup-F5b-111/run.sh), [its log](startup-F5b-111/session.log) and [ttybench's report](startup-F5b-111/ttybench-2026-11-29-0608/report.md) are in [startup-F5b-111](startup-F5b-111/).

## Method

- **The copies**: three bundles, signed alike with a Developer ID and the hardened runtime, none notarized:
  - `v160`, 1.6.0's tag, build 202611281431;
  - `b1`, the first cut: the thread that makes the GPU's device and the font starts once AppKit's application is made, rather than beside it, build 202611282212;
  - `b2`, both cuts: the launch's end, of the menu bar, the global keys, the Dock's icon, the config's watch, the updates and the watches of the themes and the installed plugins, comes on the run loop's next turn, once the first window is committed to the window server, build 202611282215.
- **The config**: every copy used the sessions' [base config](../../tools/bench/sessions/configs/base/lokyr/config.toml), and each kept its state in a folder of its own, of an empty store. 1.6.0 does not read that folder, and starts no installed plugin in the measures anyway.
- **ttybench**: each copy and the floor app launched 30 times first. Then six cycles of six rounds of each copy, in turned orders, each copy first, second and third twice. The same pause of 2 s came before each run, and each round launched Lokyr and the floor app by `open`.
- **The machine**: an Apple M5 Pro on AC power, a 4K display at 60 Hz, the load average from 1.3 to 6.2. VS Code was open, as all three copies ran beside it alike.

## Results

The median of 36 rounds of each copy, ms, and each change against 1.6.0 with its 95 % bootstrap interval:

| Measure | `v160` | `b1` | `b2` | `b1` less `v160` | `b2` less `v160` | Budget |
|---|---|---|---|---|---|---|
| The launch to the window | 310.8 | 312.3 | 293.3 | +1.5, −8.8 … +10.8 | **−17.5, −21.6 … −8.6** | |
| The window after the floor app's | 48.1 | 49.0 | 37.2 | +1.0, −9.9 … +8.8 | **−10.9, −22.8 … −1.3** | ≤ 70 ✔ all |
| The floor app's window | 261.9 | 263.3 | 258.2 | +1.3, −6.2 … +9.8 | −3.8, −9.5 … +2.7 | |
| The launch to running the payload | 700.1 | 693.4 | 706.4 | −6.7, −52.7 … +68.9 | +6.3, −48.4 … +78.4 | |

- **The launch's end after the first window cuts the gap by a fifth.** `b2`'s window came 17.5 ms sooner than 1.6.0's, and its gap was 10.9 ms shorter, both beyond the noise. Its window was the quickest of the three in every cycle, and its rounds the least spread: a standard deviation of 8.5 ms, against 1.6.0's 12.6.
- **The GPU and the font started later moved nothing.** `b1` was 1.6.0 within the noise in every measure. The longer waits in AppKit's first call, for the window server's display state and the privacy service, are not that thread's. Their cause is still open. The cut was reverted, so that 1.6.1 holds the second cut alone.
- **The payload ran no sooner.** The launch to the shell running the payload is the shell's start, which neither cut moves.
- **Every copy's gap held its budget** of 70 ms in this session, 1.6.0's too. The gap moves with the Mac's state from one session to the next: 1.6.0's notarized app had 76.6 ms in [the startup of the releases' notarized DMGs](startup-F5b-68.md). Only a change within one session counts. 1.6.1's own measures take its notarized candidate at rest.

1.6.1 holds the second cut without the first. The first moved nothing on its own, so 1.6.1 should start as `b2` did; 1.6.1's A/B against 1.6.0 measures the code as it ships.
