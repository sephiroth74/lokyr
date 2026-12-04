# ttybench session ttybench-2026-12-04-2034

Measured from 2026-12-04 20:36 to 20:42 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| a | 1.7.0 (202612021959) |
| b | 1.7.1 (202612041736) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 50.87 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | b | 54.13 ms | ≤ 70 ms | ✔ held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 309.5 | 308.4 | -1.1 (-0.4 %) | -7.5 … +5.7 | within the noise |
| startup · From the launch to running the payload (ms) | 620.5 | 621.5 | +1.0 (+0.2 %) | -7.1 … +7.7 | within the noise |
| startup · From the launch to the floor app's window (ms) | 258.1 | 257.9 | -0.1 (-0.0 %) | -15.9 … +12.4 | within the noise |
| startup · Its window after the floor app's (ms) | 50.87 | 54.13 | +3.26 (+6.4 %) | -6.26 … +16.75 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 309.5 | 305.3 … 313.2 | 324.7 | 310.3 ± 8.3 | 298.4 … 335.4 | 32 (4) | 309.1, 311.2, 305.5, 311.5 |
| b | 308.4 | 303.6 … 313.6 | 324.7 | 309.6 ± 9.3 | 289.6 … 329.7 | 32 (4) | 309.3, 309.0, 304.3, 309.4 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 620.5 | 616.5 … 625.7 | 635.8 | 621.1 ± 10.0 | 604.8 … 653.9 | 32 (4) | 623.2, 620.4, 618.3, 621.8 |
| b | 621.5 | 614.3 … 626.0 | 640.0 | 630.4 ± 62.2 | 590.4 … 964.8 | 32 (4) | 618.5, 624.2, 617.7, 620.2 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 258.1 | 246.9 … 268.1 | 282.8 | 256.7 ± 18.7 | 209.7 … 291.3 | 32 (4) | 246.1, 264.6, 263.3, 251.0 |
| b | 257.9 | 244.9 … 261.6 | 268.1 | 252.4 ± 14.2 | 215.7 … 278.7 | 32 (4) | 260.8, 252.6, 252.9, 260.2 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 50.87 | 38.42 … 56.69 | 92.10 | 53.56 ± 21.37 | 22.67 … 113.49 | 32 (4) | 54.68, 45.48, 39.10, 53.55 |
| b | 54.13 | 47.06 … 59.28 | 89.04 | 57.14 ± 16.02 | 32.05 … 104.38 | 32 (4) | 47.77, 55.80, 57.84, 49.10 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-a` | 20:36:47 | 40 | done | 3.56 → 2.92 | WindowServer 19 %, netext 13 % |
| `c1-r1-startup-b` | 20:37:29 | 40 | done | 2.92 → 2.27 | WindowServer 21 % |
| `c2-r1-startup-b` | 20:38:11 | 40 | done | 2.17 → 4.68 | WindowServer 17 %, netext 12 % |
| `c2-r1-startup-a` | 20:38:53 | 40 | done | 4.39 → 4.20 | mds 52 %, netext 23 %, WindowServer 18 % |
| `c3-r1-startup-a` | 20:39:34 | 40 | done | 4.20 → 3.24 | WindowServer 19 %, backgroundtaskmanagementd 12 % |
| `c3-r1-startup-b` | 20:40:16 | 40 | done | 3.06 → 4.63 | netext 17 %, WindowServer 15 % |
| `c4-r1-startup-b` | 20:40:58 | 40 | done | 4.34 → 3.49 | WindowServer 19 % |
| `c4-r1-startup-a` | 20:41:39 | 40 | done | 3.49 → 3.25 | WindowServer 16 % |
