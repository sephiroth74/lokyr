# Lokyr's sessions of ttybench

The releases' A/B and the comparison of the terminals, as sessions of [ttybench](https://github.com/sephiroth74/ttybench), the toolkit that measures terminal emulators on macOS: each session a file of the terminals and the tools that it runs, in balanced orders, whose report, charts and page ttybench writes into its folder at its end.

- [`terminals.toml`](terminals.toml): the terminals, `lokyr-a` and `lokyr-b` the two copies of an A/B, `lokyr` a copy of the installed app, and the terminals that the comparison measures beside it.
- [`configs/base`](configs/base): each terminal's config, alike: Menlo at 13 points, 120 × 40 cells, no ligatures, a cursor that doesn't blink, an opaque window. Lokyr's is the releases' config of the least work, smooth scrolling off. It names no key that the release before does not know, as a copy refuses a config of an unknown key: so the animations of 1.8, `[window] animations`, stay at their default in 1.8.0's A/B, alike for both copies, whose steps open no pane while they measure but the latency's split beside, before its keys; the base turns them off from the A/B after 1.8.0, their cost a scenario of its own. [`configs/smooth-scroll`](configs/smooth-scroll) turns Lokyr's smooth scrolling on, the feature `smooth-scroll`, and [`configs/blur`](configs/blur) makes its window translucent of a blur, the feature `blur`, which the sessions measure of Lokyr alone and tell skipped of the others.
- [`ab/`](ab): a release's quick check, [`ab/check.toml`](ab/check.toml), and its A/B in six steps of a few minutes each, and the first frame's step of Instruments' traces, `1-first-frame`, each of its own balanced orders, AB BA BA AB, so that the Mac is free between them, and [`ab/dry.toml`](ab/dry.toml), every step's tools of the least rounds, to check everything end to end first; [`release.py`](release.py), a release's tier of them in one command.
- [`candidate/`](candidate): a release candidate's startup at rest, of its notarized DMG against the last release's.
- [`compare/`](compare): the terminals compared, in fourteen steps of a tool each, and its two dry runs.
- [`history/`](history): the releases' history, the notarized DMGs of 1.0.0, 1.4.0, 1.6.1 and 1.8.0 in six steps of the same tools, of [`configs/history`](configs/history), which all four read alike, and each copy's state and installed plugins in a home of its own; [`history/prepare.sh`](history/prepare.sh) puts the copies in place, [`history/run.sh`](history/run.sh) runs the steps in a row, `dry` first. The bisections of a change between two of them take every release between, of [`history/bisect-output.toml`](history/bisect-output.toml) and [`history/bisect-scroll.toml`](history/bisect-scroll.toml) (`bisect-dry.toml` first), each copy put in place by `prepare.sh` of the releases as its arguments.

## Apart from the installed Lokyr

No session reads or writes what the Lokyr installed in `/Applications` keeps, which [`apart.py`](apart.py) sees to:

- Each copy reads its config of `XDG_CONFIG_HOME`, keeps its state and installed plugins in `LOKYR_DATA_HOME`, and its log in a home of its own, `HOME` of `/tmp/lokyr/ttybench/home/<copy>`; the shell of a pane takes the account's own home of `login`, so that the payloads run as in any session.
- A copy that is not notarized, a tag's bundle or the code checked out's, takes an identifier of its own, `io.github.sephiroth74.lokyr.bench-<copy>`, and its Dock tile plug-in's after it, a feed of updates that never resolves and no checks, and is signed again alike, of the identity that `LOKYR_SIGN_IDENTITY` names or ad hoc, each part of its own entitlements: its defaults and its registrations with the system are its own. `just bench-prepare` does it of both copies.
- A notarized copy, a DMG's, keeps its identifier, which its signature holds, and so writes into the installed Lokyr's defaults: every session saves them first and gives them back as it ends, however it ends, and takes the copies out of Launch Services' registrations then, as `just bench-session`, `just bench-release`, `history/run.sh` and `candidate/run.sh` do. A change of the installed Lokyr's own settings while a session runs goes with them, so leave the Mac alone.
- The comparison measures a copy of the installed app, which `just bench-configs` makes, never the app itself.

## A quiet Mac

ttybench 0.5.1 or later sees that each run measures Lokyr alone, as every session's `[quiet]` tells, and the recipes and scripts here refuse an older one:

- **Before each run**, after its pause, it waits until the Mac is quiet: the load of a minute below 3, WindowServer below 5 % of a core as nothing on screen moves, no app above 3 % and no other process above 10 %. Every minute it tells what to close and what it waits for; past 10 minutes the run goes on, marked not quiet.
- **During each run**, it looks every 2 seconds at the processes outside the measure. One above a quarter of a core for 4 seconds or more disturbs the run: its records are left out, and it runs again at once, twice at most, then is kept and told.
- **The dry sessions and the trials** wait for nothing, as they measure nothing worth a wait.
- **A security agent that reacts to every Instruments trace**, which no antivirus exclusion stops, is the machine's own: name its executables in `TTYBENCH_TOLERATE_DURING_TRACES`, split by commas, in the untracked `private/lokyr.env`, which `just` reads, as `history/run.sh` does. Their work then disturbs no run of `frames`, `motion` or `startup --first-frame`; another run that they disturb still runs again, and each report tells their work.

Each session's report tells every run's wait and every run run again in its runs' table, and `runs.jsonl` keeps them.

## A release's measures, in tiers

Every release measures what its changes can move, not every step: a minor within an hour, a patch within half an hour, the Mac left alone, and the candidate's startup at rest beside them.

| Tier | The quick check | The A/B's steps | The scenarios | The candidate's startup |
|---|---|---|---|---|
| Every release | first, A against B | | | at rest, of its notarized DMG |
| A minor | ✔ | of the areas that its changes touch | of its new features | ✔ |
| A patch | ✔ | of the areas that its fixes touch | | ✔ |

The quick check, `ab/check`, about 7 minutes, runs a round of each of the measures that a change of the app's work most often moves: the wakeups at rest, the memory, a key's latency, a frame's time on the CPU and the output. It stops the session there, to be fixed and measured again before anything else runs, of a run that failed or a record missing, a budget that B or its change breaks or that could not be judged, a change of too few runs to tell, or a measure of [`releases.json`](../../../docs/bench/releases.json) that B makes worse past its tolerance there. A's own budgets, which a Mac not at rest breaks, and a change beyond the noise within a release's tolerance are told in `release.md`, and stop nothing.

The areas of the app's changes and the steps that measure them:

| A change of | Moves | Steps |
|---|---|---|
| The start, the bundle, its dependencies, the launch's work | the startup and the memory | `1-start` |
| The renderer's first frame, the window's first show | the first frame | `1-first-frame` |
| Anything that runs at rest: timers, watches, threads, plugins' activations, the shells' integration | the wakeups at rest | `2-idle` |
| The keys, the keymap, the input method, a key's path to its frame | a key's latency | `3-latency` |
| The VT core, the parser, the grid, the session's output, the search's follow | the output's throughput | `4-output`, and `4-output-large` of the frames' work |
| The renderer, the text's shaping and its atlas, the frame's display list | a frame's time on the CPU, the scroll's frames | `5-scroll` |
| The window's drags and resizes, its layers, its frames' pacing | the window's motion and a smooth scroll's frames | `6-motion` |
| A new feature | its own cost, of B against itself | its scenario, of `scenarios/` |
| The memory's caches and their limits | the memory at rest | `1-start` |

A change of the dependencies, which each minor starts with, measures the idle of each major one before and after, in a session of its own, as a major dependency can wake more at rest; its release then runs `2-idle` too. A step of budgets stops once its budgets are decided, from its second cycle, as ttybench 0.4.0 does, `3-latency` from its fourth: its report tells the cycles that ran.

1. Install ttybench 0.5.1 or later, `cargo install ttybench --locked`, whose binaries go on the `PATH`, or name another dispatcher in `TTYBENCH`.
2. Give the Mac's app that runs ttybench the Accessibility and the Screen Recording permissions, as ttybench's README tells.
3. Put the two copies and the configs in `/tmp/lokyr/ttybench`: the release before of its DMG, the one measured of its DMG or its bundle. Sign both alike: a copy that is not notarized starts slower than one that is. A copy that is not notarized takes an identifier of its own, and is signed again, as the section above tells.

   ```sh
   just bench-prepare ~/Downloads/Lokyr-1.7.0.dmg target/Lokyr.app
   ```

4. Run the dry session once, about 6 minutes, which checks the copies, the configs and ttybench end to end; then the release's tier and its steps, the Mac left alone while they run. `--dry-run` tells the steps and their lengths at most first; `--trial` runs the tier's check and steps of a cycle and a round of each tool, some minutes a step, whose figures tell nothing, to check them end to end where the steps are new.

   ```sh
   just bench-session ab/dry
   just bench-release patch 4-output 3-latency --dry-run
   just bench-release patch 4-output 3-latency --trial
   just bench-release patch 4-output 3-latency
   just bench-release minor 1-start 2-idle 5-scroll scenarios/triggers
   ```

   The quick check runs first, then each step named; every step goes into one folder, `/tmp/lokyr/ttybench/sessions/<tier>-<date>`, each of its `report.md`, its charts and its `index.html`, and `release.md` tells each step's area, its cycles, its minutes and its budgets, against the tier's aim. `--go-on` runs the steps past the check's findings, once they are understood. The tools' temporary files go to `/tmp/lokyr/ttybench-tmp`, where the Mac's antivirus does not scan them, as it scans each trace of Instruments that they write. A step cut off goes on of `ttybench run --resume <folder>`; `just bench-session ab/<step>` runs one alone.

5. Measure the candidate's startup at rest, of its notarized DMG against the release before's, from a terminal, VS Code closed, about 10 minutes once the Mac is quiet, every release whatever its tier: [`candidate/run.sh`](candidate/run.sh). ttybench waits before each run until the Mac is quiet, and runs again a run that another program's work disturbed, as [A quiet Mac](#a-quiet-mac) tells; its dry run waits for nothing.

   ```sh
   sh tools/bench/sessions/candidate/run.sh prepare ~/Downloads/Lokyr-1.7.0.dmg ~/Downloads/Lokyr-1.7.1-rc.1.dmg
   sh tools/bench/sessions/candidate/run.sh dry
   sh tools/bench/sessions/candidate/run.sh
   ```

6. Give the release's values to [`releases.json`](../../../docs/bench/releases.json), of the measures that name their ttybench record, B's statistic the release's value and A's its baseline, then draw the page and the charts again. A measure that the release did not take stays empty in its column, and the page tells the last release that took it.

   ```sh
   just bench-import 1.7.1 1.7.0 ab-<report>.md /tmp/lokyr/ttybench/sessions/patch-<date>/ab-*
   just release-charts
   ```

   Every measure of the releases is a ttybench record from 1.7.0 on. The startup's gap is ttybench's from 1.6.0 on, each round's window less ttybench's floor app's, launched alike, of `ab/1-start`, and the first frames' gap of `ab/1-first-frame`; the gap to a minimal app's first window keeps its values up to 1.5.0. `seq`'s throughput is of `ab/4-output`'s lines of numbers, the translucent window's motion of `ab/6-motion`'s feature `blur`. Two measures count otherwise than their earlier tools, so that they are new from 1.7.0 and the old ones their history: the memory without the GPU's of the terminal's processes, its shell and the payload too, of `ab/1-start`, where the earlier tool read the app alone; and a frame's time on the CPU of a wheel's scroll, of every thread, of `ab/5-scroll`, where the app timed its main thread's phases of steady output. The window's motion is of the display's record alone from 1.7.1 on: the earlier recording of every process held the window server, so that 1.7.0's drag showed half its frames.

The budgets of the steps are the releases': the startup's window 70 ms at most after the floor app's, of the median of its rounds, the latency's 2 refreshes at the median and 4.5 at the 99th percentile of a display at 60 Hz, the interrupt wakeups at rest 0.5 a second at most and the package's none, of the mean of their intervals, as a wakeup comes a few times a minute and most intervals of a second hold none, and `cat`'s 284.8 MiB/s, the fastest of the other terminals less 10 %.

## The scenarios of a release's features

A feature that the release before lacks has no A/B of the two copies: its scenario measures the copy measured, B, against itself, of a config whose plugin builds the scenario as Lokyr starts. Each scenario's config in `configs/<scenario>` names its plugin of [`scenarios/plugins`](scenarios/plugins) in its `plugins.lock`, as a folder that `sleip dev` would name, and grants its capabilities in its `permissions.toml`, so that Lokyr asks nothing; `just bench-prepare` puts both in place.

- [`scenarios/broadcast.toml`](scenarios/broadcast.toml): a key's latency of B alone, and of B whose typed input goes to eight panes of the tab: the measured pane above, of the window's whole width, and seven below, each of a program that takes the keys and draws nothing, so that the capture sees the measured pane alone while every key goes to eight terminals.
- [`scenarios/hidden-session.toml`](scenarios/hidden-session.toml): a window at rest of B alone, and of B whose second session's window hides, of a program at rest in its shell's place, as a login shell's prompt may wake each second of its own.
- [`scenarios/floating.toml`](scenarios/floating.toml): a window at rest, its memory and its frames, of B alone and of B of a popup of `cat` at rest over its pane.
- [`scenarios/triggers.toml`](scenarios/triggers.toml): `cat` of 1 GiB of plain text on the screen of B of no trigger, of one and of ten, none of which matches the text.
- [`scenarios/four-panes.toml`](scenarios/four-panes.toml): a tab of four panes of B, as cards against plain, the measured pane on the left under the window's middle and three beside it: a window at rest, its memory, a wheel's scroll by lines and a frame's time on the CPU, and the GPU's time of the same scroll.
- [`scenarios/animations.toml`](scenarios/animations.toml): B of the panes' animations off against on, while the scenario's plugin opens and closes a popup, then a split, in turn, a step every 300 ms, the same opens and closes for both: the frames on the GPU and on the display, the CPU and the GPU's time. What the config of the animations tells more is their cost; a frame's time on the CPU is the CPU that it takes more over the frames that it draws more.
- [`scenarios/animations-rest.toml`](scenarios/animations-rest.toml): the window at rest after the plugin opened and closed a popup and a split twenty times each, of the animations off against on.
- [`scenarios/animations-keys.toml`](scenarios/animations-keys.toml): a key's latency while the plugin splits the pane beside the one that takes the keys and closes the new pane, of the animations off against on; the measured pane keeps its room and the keyboard, as the measure watches its typed line, which a popup would cover.
- [`scenarios/cursor-trail.toml`](scenarios/cursor-trail.toml): a key's latency of the cursor's trail off against on, the keys further apart than a trail lasts.
- [`scenarios/background-image.toml`](scenarios/background-image.toml): B of no background image against a photo that covers the window: the window after the launch, a window at rest, its memory, a wheel's scroll by lines and a frame's time on the CPU, and the GPU's time of the same scroll.

```sh
just bench-session scenarios/broadcast
just bench-session scenarios/hidden-session
just bench-session scenarios/floating
just bench-session scenarios/triggers
just bench-session scenarios/four-panes
just bench-session scenarios/animations
just bench-session scenarios/animations-rest
just bench-session scenarios/animations-keys
just bench-session scenarios/cursor-trail
just bench-session scenarios/background-image
```

## The terminals compared

Six terminals, each of the configs alike in [`configs/base`](configs/base), Lokyr's smooth scrolling off: Lokyr, Ghostty, kitty, iTerm2, Warp and Terminal.app; Alacritty's cask, which Homebrew disabled as it does not pass Gatekeeper, is left out. Each config is given at the launch, and nothing of yours changes for good:

- Lokyr, Ghostty and kitty read their configs' folder of `XDG_CONFIG_HOME`; Lokyr's is `lokyr` of a release's build, a DMG's, and `lokyr-dev` of a development's, a bundle of `just bundle`, which `just bench-configs` copies alike.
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
