# What the panes' animations cost

Measured on 5 December 2026. Split panes slide into place, and floating panes and popups fade in and out, each in a fifth of a second. This report measures what that costs: the same bundle of `[window] animations` off and on, while a plugin opens and closes panes at a steady pace, the same opens and closes for both, so that what the config of the animations tells more is theirs alone. The sessions' reports are in [animations-F5b-227](animations-F5b-227/minor-2026-12-05-1735/release.md), of the scenarios [`animations`](../../tools/bench/sessions/scenarios/animations.toml), [`animations-rest`](../../tools/bench/sessions/scenarios/animations-rest.toml) and [`animations-keys`](../../tools/bench/sessions/scenarios/animations-keys.toml).

In short: while a pane animates, Lokyr draws a frame at every refresh, about a millisecond of the CPU each, and drops none; a window whose panes animated wakes nothing more at rest; and a key typed while panes animate beside its pane shows 3.3 ms later at the median, within the releases' budgets.

## While panes animate

A popup of a program at rest opens over the first pane, and closes; then the first pane is split to the right, and the new pane closes; and so on, a step every 300 ms: with the animations on, a fifth of a second of a pane that comes or goes, then a tenth of rest. Four cycles in turned orders, on a MacBook Pro of an M5 Pro, the display at 60 Hz: the frames of 12 seconds, the CPU of 24 seconds and the GPU's time of 12 seconds, each of a launch of its own.

| Measure | Animations off | Animations on | The animations' own |
|---|---|---|---|
| Frames a second | 10.87 | 47.48 | +36.61, of +36.17 … +37.69 |
| Refreshes of a new frame | 18.1 % | 78.9 % | +60.8 |
| Frames dropped | 0 | 0 | none |
| The gap between two frames, its median | 38.89 ms | 16.16 ms | a refresh |
| A frame's GPU time, its median | 0.837 ms | 0.882 ms | +0.045, of −0.387 … +0.202: within the noise |
| The CPU, of a core, its mean | 6.47 % | 10.00 % | +3.53 |
| Lokyr's GPU time a second | 18.17 ms | 79.47 ms | +61.30, of +60.52 … +62.91 |
| The window server's GPU time a second | 9.88 ms | 28.35 ms | +18.47, of +17.68 … +19.99 |
| The power that the kernel bills, its median | 39.1 mW | 69.6 mW | +30.5, of +19.1 … +39.8 |

- **A frame at every refresh, none dropped**: 36.6 frames a second more, 11 for each opening or closing, whose fifth of a second holds 12 refreshes. The gaps between frames are a refresh, 16.2 ms.
- **About a millisecond of the CPU a frame**: 3.53 points of a core more, 35.3 ms of the CPU a second, over 36.75 frames a second more, of the runs' means: 0.96 ms a frame, and 10.6 ms an opening or a closing. It is a figure of two measures, the CPU of one launch and the frames of another, as a trace of the frames adds its own work to the process that it records.
- **A frame of an animation costs the GPU what any frame does**: Lokyr's GPU time a second over its frames a second is 1.67 ms a frame for both configs, and a frame's own GPU time in the trace is within the noise. An opening or a closing takes 18 ms of the GPU's time, and 5.5 ms of the window server's.
- **Both configs open and close the same panes**: a popup's program and a split's shell start at each step, which is most of the CPU of the config of no animation.
- **Not measured**: a display at 120 Hz, where a fifth of a second holds twice the frames; and a zoomed pane, whose animation draws a picture of every split pane of the tab, the largest that an animation makes.

## At rest after them

The plugin opens and closes a popup and a split twenty times each, which ends some 26 seconds after the launch; then 30 seconds of rest, 45 seconds after the launch, in each of four cycles.

| Measure | Animations off | Animations on | Change |
|---|---|---|---|
| The CPU, of a core | 0.0533 % | 0.0526 % | −0.0007, of −0.0034 … +0.0018: within the noise |
| Package idle wakeups a second | 0 | 0 | none |
| Interrupt wakeups a second, their mean | 0.3634 | 0.3637 | +0.0003, of −0.1236 … +0.1240: within the noise |
| The power that the kernel bills | 0.0601 mW | 0.0607 mW | +0.0006, of −0.0026 … +0.0044: within the noise |

- **A window whose panes animated wakes nothing more at rest**: the animations keep no timer, and ask for a frame only while a pane moves.
- **Every budget holds**: 0.5 interrupt wakeups a second at most, no package idle wakeup, and a change of 0.1 a second at most.

## A key while panes animate

The measured pane keeps the window's left three fifths and the keyboard; the plugin splits the pane at its right and closes the new pane, a step every 300 ms, so that panes slide and fade beside the pane that takes the keys. 100 keys a run, eight cycles in turned orders, 800 keys for each config.

| Measure | Animations off | Animations on | Change |
|---|---|---|---|
| A key to its echo, its median | 20.79 ms | 24.04 ms | +3.25 (+15.6 %), of +0.88 … +6.25 |
| Its 95th percentile | 42.63 ms | 43.16 ms | |
| Its 99th percentile | 50.00 ms | 53.75 ms | |
| Keys of no echo seen | 0 | 0 | none |

- **3.3 ms more at the median, in every cycle**: each cycle's median, of the animations off, 16.98, 16.19, 22.80, 21.45, 21.89, 21.14, 20.71 and 22.02 ms; of the animations on, 20.78, 18.67, 26.85, 24.94, 24.78, 26.84, 25.44 and 25.62 ms.
- **Why**: a window at rest draws a key's echo at once; one that draws a frame at every refresh draws it with the next one, up to a refresh later, as while it scrolls or prints. Here a pane animates two thirds of the time. In use it is the keys typed within the fifth of a second of a pane's animation, such as the first ones into a new split.
- **The tail is the same**, and every budget holds: 33.3 ms at the median and 75 ms at the 99th percentile, of a display at 60 Hz.
- **Both configs are slower than a window of one pane**, 12.2 ms in the quick check below, as a shell starts beside and a frame shows it every 300 ms.
- **Splits, not a popup**: the measure watches the left third of the window for the typed line, which a popup would cover, and a popup takes the keyboard as it shows.

## The quick check

Before the scenarios, the releases' quick check, of the base config: this bundle against 1.7.1, the release before, two cycles. Every measure is within the noise: the wakeups and the CPU at rest, the memory, a key's latency, 11.76 then 12.16 ms, a frame's time on the CPU, and the output. The releases' own tolerance told the interrupt wakeups at rest, 0.298 then 0.348 a second, 0.0501 more against a tolerance of 0.05, of an interval of −0.248 … +0.349 over two cycles, within the budget of 0.5: the release's own measures take a window at rest in a step of its own.

## How it was measured

- **The bundle** is the one of 5 December 2026, 1.7.1 (202612051524), signed and not notarized, of [ttybench](https://github.com/sephiroth74/ttybench) 0.4.1, on a MacBook Pro of an M5 Pro, macOS 27.2.1, its display at 60 Hz, left alone.
- **The config** is the releases' of the least work, [`configs/base`](../../tools/bench/sessions/configs/base/lokyr/config.toml), with `animations` named `true` or `false` and the scenario's plugin, [`animations`](../../tools/bench/sessions/scenarios/plugins/animations/src/init.luau), which opens and closes the panes of its own timer.
- **The sessions** took 30 minutes, from 17:35 to 18:05, then 7 minutes more for the keys: their scenario stopped after two cycles, as its budgets were decided, with a change of +3.64 ms of an interval that told nothing, −0.34 … +6.70, and went on for its six other cycles.

## The sessions' reports

- [minor-2026-12-05-1735](animations-F5b-227/minor-2026-12-05-1735/release.md), the steps' summary, written before the keys' scenario went on:
  - [check](animations-F5b-227/minor-2026-12-05-1735/check/report.md): the quick check, two cycles;
  - [scenarios-animations](animations-F5b-227/minor-2026-12-05-1735/scenarios-animations/report.md): the frames, the CPU and the GPU while panes animate, four cycles;
  - [scenarios-animations-rest](animations-F5b-227/minor-2026-12-05-1735/scenarios-animations-rest/report.md): the window at rest after them, four cycles;
  - [scenarios-animations-keys](animations-F5b-227/minor-2026-12-05-1735/scenarios-animations-keys/report.md): a key's latency, eight cycles.
