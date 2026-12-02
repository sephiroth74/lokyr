# Lokyr's sessions of ttybench

The releases' A/B and the comparison of the terminals, as sessions of [ttybench](https://github.com/sephiroth74/ttybench), the toolkit that measures terminal emulators on macOS: each session a file of the terminals and the tools that it runs, in balanced orders, whose report, charts and page ttybench writes into its folder at its end.

- [`terminals.toml`](terminals.toml): the terminals, `lokyr-a` and `lokyr-b` the two copies of an A/B, `lokyr` the installed app, and the terminals that the comparison measures beside it.
- [`configs/base`](configs/base): each terminal's config, alike: Menlo at 13 points, 120 × 40 cells, no ligatures, a cursor that doesn't blink, an opaque window. Lokyr's is the releases' config of the least work, smooth scrolling off. [`configs/smooth-scroll`](configs/smooth-scroll) turns Lokyr's smooth scrolling on, the feature `smooth-scroll`, and [`configs/blur`](configs/blur) makes its window translucent of a blur, the feature `blur`, which the sessions measure of Lokyr alone and tell skipped of the others.
- [`ab/`](ab): a release's quick check, [`ab/check.toml`](ab/check.toml), and its A/B in six steps of a few minutes each, and the first frame's step of Instruments' traces, `1-first-frame`, each of its own balanced orders, AB BA BA AB, so that the Mac is free between them, and [`ab/dry.toml`](ab/dry.toml), every step's tools of the least rounds, to check everything end to end first.
- [`compare/`](compare): the terminals compared, in fourteen steps of a tool each, and its two dry runs.

## A release's A/B

1. Install ttybench, `cargo install ttybench --locked`, whose binaries go on the `PATH`, or name another dispatcher in `TTYBENCH`.
2. Give the Mac's app that runs ttybench the Accessibility and the Screen Recording permissions, as ttybench's README tells.
3. Put the two copies and the configs in `/tmp/lokyr/ttybench`: the release before of its DMG, the one measured of its DMG or its bundle. Sign both alike: a copy that is not notarized starts slower than one that is.

   ```sh
   just bench-prepare ~/Downloads/Lokyr-1.4.0.dmg target/Lokyr.app
   ```

4. Run the quick check first, about 7 minutes, a round of each of the measures that a change of the app's work most often moves, the wakeups at rest, the memory, the latency, a frame's time on the CPU and the output: fix what it finds before the steps, which take an hour and more. Then the dry session, then each step, the Mac left alone while it runs. Put the tools' temporary files where the Mac's antivirus does not scan them, as it scans each trace of Instruments that they write: `export TMPDIR=/tmp/lokyr/ttybench-tmp/` of a folder that it excludes.

   ```sh
   just bench-session ab/check
   just bench-session ab/dry
   just bench-session ab/1-start
   just bench-session ab/1-first-frame
   just bench-session ab/2-idle
   just bench-session ab/3-latency
   just bench-session ab/4-output
   just bench-session ab/5-scroll
   just bench-session ab/6-motion
   ```

   Each step's folder, `/tmp/lokyr/ttybench/sessions/ab-<step>-<date>`, holds its `report.md`, its charts and its `index.html`. A step cut off goes on of `ttybench run --resume <folder>`.

5. Give the release's values to [`releases.json`](../../../docs/bench/releases.json), of the measures that name their ttybench record, B's statistic the release's value and A's its baseline, then draw the page and the charts again:

   ```sh
   just bench-import 1.5.0 1.4.0 ab-<report>.md /tmp/lokyr/ttybench/sessions/ab-*
   just release-charts
   ```

   Every measure of the releases is a ttybench record from 1.7.0 on. The startup's gap is ttybench's from 1.6.0 on, each round's window less ttybench's floor app's, launched alike, of `ab/1-start`, and the first frames' gap of `ab/1-first-frame`; the gap to a minimal app's first window keeps its values up to 1.5.0. `seq`'s throughput is of `ab/4-output`'s lines of numbers, the translucent window's motion of `ab/6-motion`'s feature `blur`. Two measures count otherwise than their earlier tools, so that they are new from 1.7.0 and the old ones their history: the memory without the GPU's of the terminal's processes, its shell and the payload too, of `ab/1-start`, where the earlier tool read the app alone; and a frame's time on the CPU of a wheel's scroll, of every thread, of `ab/5-scroll`, where the app timed its main thread's phases of steady output.

The budgets of the steps are the releases': the startup's window 70 ms at most after the floor app's, of the median of its rounds, the latency's 2 refreshes at the median and 4.5 at the 99th percentile of a display at 60 Hz, the interrupt wakeups at rest 0.5 a second at most and the package's none, of the mean of their intervals, as a wakeup comes a few times a minute and most intervals of a second hold none, and `cat`'s 284.8 MiB/s, the fastest of the other terminals less 10 %.

## The scenarios of a release's features

A feature that the release before lacks has no A/B of the two copies: its scenario measures the copy measured, B, against itself, of a config whose plugin builds the scenario as Lokyr starts. Each scenario's config in `configs/<scenario>` names its plugin of [`scenarios/plugins`](scenarios/plugins) in its `plugins.lock`, as a folder that `sleip dev` would name, and grants its capabilities in its `permissions.toml`, so that Lokyr asks nothing; `just bench-prepare` puts both in place.

- [`scenarios/broadcast.toml`](scenarios/broadcast.toml): a key's latency of B alone, and of B whose typed input goes to eight panes of the tab: the measured pane above, of the window's whole width, and seven below, each of a program that takes the keys and draws nothing, so that the capture sees the measured pane alone while every key goes to eight terminals.
- [`scenarios/hidden-session.toml`](scenarios/hidden-session.toml): a window at rest of B alone, and of B whose second session's window hides, of a program at rest in its shell's place, as a login shell's prompt may wake each second of its own.
- [`scenarios/floating.toml`](scenarios/floating.toml): a window at rest, its memory and its frames, of B alone and of B of a popup of `cat` at rest over its pane.
- [`scenarios/triggers.toml`](scenarios/triggers.toml): `cat` of 1 GiB of plain text on the screen of B of no trigger, of one and of ten, none of which matches the text.
- [`scenarios/four-panes.toml`](scenarios/four-panes.toml): a tab of four panes of B, as cards against plain, the measured pane on the left under the window's middle and three beside it: a window at rest, its memory, a wheel's scroll by lines and a frame's time on the CPU, and the GPU's time of the same scroll.

```sh
just bench-session scenarios/broadcast
just bench-session scenarios/hidden-session
just bench-session scenarios/floating
just bench-session scenarios/triggers
just bench-session scenarios/four-panes
```

## The terminals compared

Six terminals, each of the configs alike in [`configs/base`](configs/base), Lokyr's smooth scrolling off: Lokyr, Ghostty, kitty, iTerm2, Warp and Terminal.app; Alacritty's cask, which Homebrew disabled as it does not pass Gatekeeper, is left out. Each config is given at the launch, and nothing of yours changes for good:

- Lokyr, Ghostty and kitty read their configs' folder of `XDG_CONFIG_HOME`.
- Warp launches in a home of its own, `HOME` of `/tmp/lokyr/ttybench/home/warp`, whose `.warp/settings.toml` is [`configs/base/warp/settings.toml`](configs/base/warp/settings.toml).
- Terminal.app and iTerm2 read no config folder, and write a profile given at their launch into their preferences: [`profiles.py`](profiles.py) exports their preferences, adds the profile `ttybench` of [`configs/base/terminal`](configs/base/terminal) and [`configs/base/iterm2`](configs/base/iterm2) and makes it the default, and gives them back as they were once the step ends, however it ends, which `just bench-session compare/...` does of each step. Both launch of none of their saved windows (`-ApplePersistenceIgnoreState YES`, of the terminals' `args`, which ttybench takes from 0.3.1).

Run the steps from an app other than Terminal.app and iTerm2, such as Lokyr or Ghostty, of the Accessibility and the Screen Recording permissions: `profiles.py` refuses while either runs.

1. Put the configs in place: `just bench-configs`.
2. Run the dry runs, which check that every terminal takes every tool, then each step, from a terminal of yours, the Mac left alone while it runs, one at a time:

   ```sh
   just bench-session compare/dry           # about 12 minutes
   just bench-session compare/dry-traces    # about 15 minutes, of Instruments' traces
   just bench-session compare/1-start
   just bench-session compare/2-first-frame
   just bench-session compare/3-memory
   just bench-session compare/4-idle
   just bench-session compare/5-latency
   just bench-session compare/6-latency-flood
   just bench-session compare/7-output
   just bench-session compare/8-output-texts
   just bench-session compare/9-scroll
   just bench-session compare/10-frame-cpu
   just bench-session compare/11-frames
   just bench-session compare/12-gpu          # asks for sudo's password once
   just bench-session compare/13-motion-drag
   just bench-session compare/14-motion-resize
   ```

   Each step tells its length in its first lines, from 4 to 12 minutes, some 75 in all: six terminals take six cycles to balance their orders, which the steps of a costly tool trade for fewer. A terminal that a tool cannot take, such as one that opens no pane beside of its keys for a flood, is left out of that tool's step, and one that is not installed fails its runs.

   Each step's session goes into its report's folder in `docs/bench`, of no `runs/` folder, as its `records.jsonl` holds every run's records, and of charts drawn of the comparison's style file, which names each terminal and has Lokyr stand out: [compare-F5b-153](../../../docs/bench/compare-F5b-153.md)'s [`charts.sh`](../../../docs/bench/compare-F5b-153/charts.sh) and [`style.toml`](../../../docs/bench/compare-F5b-153/style.toml), of ttybench 0.3.2.

   A trackpad's scroll by pixels draws as many frames as a terminal moves its text: one that scrolls by rows, as Lokyr of its base config, moves it as a row's worth of pixels comes, a quarter of the frames of one that follows the trackpad at every refresh. So `9-scroll` tells how each terminal follows the trackpad, of its base config and then of Lokyr's smooth scrolling, the feature `smooth-scroll`, the others skipped; and the steps that weigh a frame's cost, `10-frame-cpu`, `11-frames` and `12-gpu`'s scroll, scroll by lines, a frame each wheel's step, 20 a second for every terminal, so that their figures, of a frame or of a second, compare the same frames.

## The one tool

ttybench takes every measure of Lokyr's, the releases', the scenarios' and the comparisons', of any terminal alike. The probes and the scripts of `tools/bench` that measured before it, and the Typometer driver, are gone; the old reports in `docs/bench` keep their scripts, which run from their report's own commit, where those tools still are. `releases.py` stays, the releases' table and its charts, which `just bench-import` gives a release's values of ttybench's sessions.
