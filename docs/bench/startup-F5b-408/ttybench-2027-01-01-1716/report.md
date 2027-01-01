# ttybench session ttybench-2027-01-01-1716

Measured from 2027-01-01 17:29 to 19:06 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped; 7 run again, disturbed by another process, 1 kept disturbed, 9 started not quiet.

| Terminal | Version |
|---|---|
| a | 1.10.0 (202612291631) |
| b | 1.10.1 (202612301559) |

## Budgets

1 held, 1 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 74.75 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | b | 69.30 ms | ≤ 70 ms | ✔ held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 320.1 | 315.0 | -5.1 (-1.6 %) | -12.2 … +5.8 | within the noise |
| startup · From the launch to running the payload (ms) | 809.4 | 797.1 | -12.3 (-1.5 %) | -62.2 … +49.6 | within the noise |
| startup · From the launch to the floor app's window (ms) | 243.3 | 246.4 | +3.2 (+1.3 %) | -5.0 … +10.4 | within the noise |
| startup · Its window after the floor app's (ms) | 74.75 | 69.30 | -5.45 (-7.3 %) | -17.89 … +6.88 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 320.1 | 309.2 … 324.7 | 339.5 | 324.1 ± 30.3 | 294.3 … 480.2 | 32 (4) | 320.5, 323.7, 320.4, 308.4 |
| b | 315.0 | 309.4 … 320.7 | 332.8 | 315.7 ± 10.1 | 299.4 … 346.5 | 32 (4) | 322.2, 310.9, 317.0, 310.0 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 809.4 | 750.3 … 838.2 | 1044.7 | 828.5 ± 115.8 | 716.6 … 1283.7 | 32 (4) | 826.0, 745.2, 835.2, 804.2 |
| b | 797.1 | 755.6 … 809.5 | 877.2 | 800.7 ± 60.9 | 724.9 … 1041.5 | 32 (4) | 804.7, 756.6, 801.7, 796.3 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 243.3 | 237.3 … 250.7 | 261.4 | 240.6 ± 16.2 | 193.4 … 265.2 | 32 (4) | 247.0, 242.2, 243.0, 243.6 |
| b | 246.4 | 242.9 … 249.8 | 258.7 | 243.2 ± 14.0 | 210.0 … 262.1 | 32 (4) | 243.5, 248.3, 248.0, 241.1 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 74.75 | 64.00 … 84.75 | 127.53 | 83.50 ± 35.01 | 57.43 … 243.60 | 32 (4) | 70.35, 76.38, 80.05, 68.64 |
| b | 69.30 | 63.16 … 77.51 | 107.75 | 72.53 ± 18.25 | 45.47 … 136.50 | 32 (4) | 74.72, 62.53, 68.84, 69.57 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-startup-a` | 17:29:21 | 41 | disturbed, run again | 10 min 3 s, not quiet | 2.07 → 2.50 | WindowServer 31 %, NotificationCenter 14 % | duetexpertd 70 % for 6 s |
| `c1-r1-startup-a` | 17:40:12 | 41 | done | 10 min 3 s, not quiet | 1.55 → 2.14 | WindowServer 14 % |  |
| `c1-r1-startup-b` | 17:51:04 | 41 | disturbed, run again | 10 min 3 s, not quiet | 2.62 → 3.00 | WindowServer 12 % | BackgroundShortcutRunner 60 % for 6 s, siriactionsd 36 % for 4 s |
| `c1-r1-startup-b` | 18:01:50 | 41 | done | 9 min 58 s, not quiet | 1.84 → 1.71 |  |  |
| `c2-r1-startup-b` | 18:12:39 | 41 | done | 10 min, not quiet | 1.42 → 1.91 |  |  |
| `c2-r1-startup-a` | 18:23:27 | 41 | disturbed, run again | 10 min, not quiet | 2.39 → 5.93 |  | duetexpertd 69 % for 6 s |
| `c2-r1-startup-a` | 18:34:16 | 41 | done | 10 min, not quiet | 2.10 → 6.04 |  |  |
| `c3-r1-startup-a` | 18:45:05 | 40 | disturbed, run again | 10 min, not quiet | 1.68 → 2.88 |  | duetexpertd 69 % for 10 s, BackgroundShortcutRunner 64 % for 6 s |
| `c3-r1-startup-a` | 18:55:53 | 41 | disturbed, run again | 10 min, not quiet | 1.51 → 5.20 | corespotlightd 131 %, WindowServer 11 % | corespotlightd 140 % for 18 s, duetexpertd 68 % for 6 s, modelcatalogd 92 % for 4 s |
| `c3-r1-startup-a` | 19:01:11 | 41 | done | 4 min 29 s | 1.96 → 1.78 |  |  |
| `c3-r1-startup-b` | 19:02:41 | 41 | done | 41 s | 1.80 → 1.34 |  |  |
| `c4-r1-startup-b` | 19:03:29 | 41 | disturbed, run again | 0 s | 1.32 → 1.39 |  | duetexpertd 69 % for 6 s |
| `c4-r1-startup-b` | 19:04:17 | 41 | disturbed, run again | 0 s | 1.71 → 1.92 |  | duetexpertd 60 % for 6 s |
| `c4-r1-startup-b` | 19:05:06 | 41 | kept disturbed | 0 s | 1.84 → 2.34 |  | BackgroundShortcutRunner 65 % for 6 s, siriactionsd 42 % for 4 s |
| `c4-r1-startup-a` | 19:05:54 | 41 | done | 0 s | 2.29 → 3.02 |  |  |
