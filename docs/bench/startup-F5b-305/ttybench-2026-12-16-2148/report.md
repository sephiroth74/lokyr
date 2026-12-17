# ttybench session ttybench-2026-12-16-2148

Measured from 2026-12-16 21:51 to 21:56 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 8 runs: 7 done, 1 failed, 0 skipped.

| Terminal | Version |
|---|---|
| a | 1.8.1 (202612121520) |
| b | 1.9.0 (202612161854) |

## Budgets

0 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 78.10 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | b | 81.13 ms | ≤ 70 ms | ✘ not held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 316.1 | 314.7 | -1.3 (-0.4 %) | -6.1 … +6.6 | within the noise |
| startup · From the launch to running the payload (ms) | 826.4 | 824.9 | -1.5 (-0.2 %) | -93.2 … +30.6 | within the noise |
| startup · From the launch to the floor app's window (ms) | 237.8 | 236.2 | -1.6 (-0.7 %) | -13.4 … +6.3 | within the noise |
| startup · Its window after the floor app's (ms) | 78.10 | 81.13 | +3.03 (+3.9 %) | -8.66 … +16.87 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 316.1 | 313.2 … 319.2 | 329.4 | 315.2 ± 10.8 | 290.4 … 343.6 | 32 (4) | 316.4, 315.2, 314.3, 318.8 |
| b | 314.7 | 312.0 … 321.5 | 324.1 | 315.6 ± 6.8 | 302.0 … 327.6 | 24 (3) | 319.9, 320.6, 312.2 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 826.4 | 805.7 … 838.8 | 935.4 | 825.8 ± 83.8 | 718.0 … 1164.0 | 32 (4) | 805.7, 824.6, 832.7, 834.2 |
| b | 824.9 | 734.6 … 844.8 | 894.1 | 814.3 ± 57.6 | 711.2 … 919.2 | 24 (3) | 733.2, 841.2, 817.6 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 237.8 | 232.8 … 247.3 | 255.9 | 238.0 ± 12.5 | 206.4 … 259.0 | 32 (4) | 243.3, 233.5, 238.9, 247.3 |
| b | 236.2 | 230.1 … 240.8 | 250.4 | 235.6 ± 10.0 | 215.7 … 251.5 | 24 (3) | 232.3, 237.7, 236.9 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 78.10 | 68.63 … 84.81 | 103.13 | 77.17 ± 16.54 | 40.09 … 115.40 | 32 (4) | 77.94, 79.82, 78.45, 73.74 |
| b | 81.13 | 72.41 … 88.12 | 97.65 | 79.97 ± 12.89 | 50.50 … 99.50 | 24 (3) | 87.61, 83.30, 75.35 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-a` | 21:51:03 | 41 | done | 5.09 → 3.25 |  |
| `c1-r1-startup-b` | 21:51:46 | 41 | done | 3.25 → 2.14 |  |
| `c2-r1-startup-b` | 21:52:28 | 41 | done | 2.13 → 1.58 |  |
| `c2-r1-startup-a` | 21:53:12 | 41 | done | 1.58 → 5.56 |  |
| `c3-r1-startup-a` | 21:53:55 | 41 | done | 5.36 → 3.91 | launchd 14 % |
| `c3-r1-startup-b` | 21:54:38 | 41 | done | 3.91 → 6.85 |  |
| `c4-r1-startup-b` | 21:55:21 | 32 | failed | 6.38 → 4.25 | wdavdaemon_unprivileged 21 %, BiomeAgent 19 %, WindowServer 18 % |
| `c4-r1-startup-a` | 21:55:56 | 41 | done | 3.91 → 2.75 |  |

## Runs that measured nothing

- `c4-r1-startup-b`, failed: it exited of 1: ttybench-startup: b showed no ready payload within 30 s
