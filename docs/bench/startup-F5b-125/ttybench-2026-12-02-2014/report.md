# ttybench session ttybench-2026-12-02-2014

Measured from 2026-12-02 20:16 to 20:22 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| v162 | 1.6.2 (202612010821) |
| v170 | 1.7.0 (202612021822) |

## Budgets

0 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | v162 | 94.04 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | v170 | 94.65 ms | ≤ 70 ms | ✘ not held |

## A/B: v170 against v162

Each metric's median of A, v162, and of B, v170, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 349.7 | 347.1 | -2.6 (-0.7 %) | -7.7 … +5.1 | within the noise |
| startup · From the launch to running the payload (ms) | 661.3 | 660.0 | -1.3 (-0.2 %) | -9.1 … +6.9 | within the noise |
| startup · From the launch to the floor app's window (ms) | 253.8 | 252.8 | -0.9 (-0.4 %) | -19.5 … +12.6 | within the noise |
| startup · Its window after the floor app's (ms) | 94.04 | 94.65 | +0.62 (+0.7 %) | -15.21 … +22.33 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 349.7 | 343.7 … 352.9 | 355.5 | 346.6 ± 11.4 | 307.4 … 370.6 | 32 (4) | 346.7, 352.4, 351.0, 344.9 |
| v170 | 347.1 | 343.3 … 352.1 | 359.7 | 344.1 ± 14.2 | 305.4 … 365.1 | 32 (4) | 348.1, 348.3, 346.7, 345.8 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 661.3 | 654.6 … 664.1 | 681.9 | 661.5 ± 16.6 | 613.6 … 717.1 | 32 (4) | 660.9, 661.0, 663.7, 655.9 |
| v170 | 660.0 | 653.8 … 665.0 | 677.8 | 658.1 ± 15.2 | 621.6 … 686.0 | 32 (4) | 662.1, 660.9, 661.2, 653.8 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 253.8 | 243.0 … 269.4 | 275.3 | 253.9 ± 18.0 | 218.2 … 294.6 | 32 (4) | 245.4, 247.7, 269.6, 251.4 |
| v170 | 252.8 | 241.4 … 259.7 | 276.1 | 249.7 ± 19.0 | 205.4 … 283.2 | 32 (4) | 254.0, 252.9, 256.5, 239.9 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 94.04 | 81.43 … 105.52 | 123.54 | 92.70 ± 18.50 | 58.31 … 128.78 | 32 (4) | 103.91, 98.01, 81.71, 94.04 |
| v170 | 94.65 | 85.49 … 111.37 | 129.03 | 94.39 ± 23.83 | 38.55 … 135.82 | 32 (4) | 91.45, 95.59, 86.84, 114.09 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-v162` | 20:16:53 | 40 | done | 3.88 → 3.60 | netext 37 % |
| `c1-r1-startup-v170` | 20:17:35 | 40 | done | 3.60 → 2.34 |  |
| `c2-r1-startup-v170` | 20:18:17 | 40 | done | 2.23 → 2.07 | netext 12 % |
| `c2-r1-startup-v162` | 20:18:59 | 40 | done | 2.07 → 2.81 |  |
| `c3-r1-startup-v162` | 20:19:41 | 40 | done | 2.81 → 2.32 | netext 20 % |
| `c3-r1-startup-v170` | 20:20:23 | 40 | done | 2.13 → 1.57 |  |
| `c4-r1-startup-v170` | 20:21:05 | 40 | done | 1.57 → 1.87 |  |
| `c4-r1-startup-v162` | 20:21:47 | 40 | done | 2.04 → 3.99 |  |
