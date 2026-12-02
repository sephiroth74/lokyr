# ttybench session ttybench-2026-12-02-2034

Measured from 2026-12-02 20:36 to 20:42 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| v162 | 1.6.2 (202612010821) |
| v170 | 1.7.0 (202612021822) |

## Budgets

0 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | v162 | 87.95 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | v170 | 94.66 ms | ≤ 70 ms | ✘ not held |

## A/B: v170 against v162

Each metric's median of A, v162, and of B, v170, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 337.5 | 340.2 | +2.8 (+0.8 %) | -7.7 … +10.0 | within the noise |
| startup · From the launch to running the payload (ms) | 649.8 | 645.1 | -4.7 (-0.7 %) | -12.2 … +4.3 | within the noise |
| startup · From the launch to the floor app's window (ms) | 245.5 | 244.6 | -0.8 (-0.3 %) | -9.8 … +6.7 | within the noise |
| startup · Its window after the floor app's (ms) | 87.95 | 94.66 | +6.72 (+7.6 %) | -9.30 … +15.84 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 337.5 | 329.8 … 345.6 | 351.3 | 337.7 ± 12.2 | 311.3 … 371.5 | 32 (4) | 336.0, 345.6, 339.5, 331.3 |
| v170 | 340.2 | 334.7 … 342.8 | 355.7 | 336.8 ± 14.1 | 305.8 … 368.6 | 32 (4) | 341.5, 341.3, 337.9, 340.3 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 649.8 | 642.9 … 655.9 | 699.6 | 666.5 ± 88.6 | 611.7 … 1141.4 | 32 (4) | 648.5, 653.6, 653.8, 643.9 |
| v170 | 645.1 | 640.7 … 649.5 | 666.9 | 645.7 ± 12.8 | 623.6 … 676.0 | 32 (4) | 647.7, 644.5, 645.6, 641.9 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 245.5 | 241.6 … 253.5 | 260.9 | 245.6 ± 11.9 | 217.9 … 261.8 | 32 (4) | 244.5, 242.4, 252.1, 243.9 |
| v170 | 244.6 | 239.9 … 250.1 | 259.4 | 244.9 ± 10.2 | 225.2 … 270.5 | 32 (4) | 243.9, 244.6, 250.1, 242.5 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v162 | 87.95 | 80.48 … 102.07 | 123.66 | 92.06 ± 17.96 | 50.74 … 128.56 | 32 (4) | 86.19, 103.52, 87.88, 82.35 |
| v170 | 94.66 | 84.93 … 100.05 | 116.68 | 91.88 ± 16.52 | 43.79 … 123.81 | 32 (4) | 95.80, 96.21, 90.62, 96.54 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-v162` | 20:36:54 | 40 | done | 2.25 → 2.50 | jetbrains-toolbox 12 % |
| `c1-r1-startup-v170` | 20:37:36 | 40 | done | 2.50 → 2.12 | netext 27 % |
| `c2-r1-startup-v170` | 20:38:18 | 40 | done | 1.95 → 1.66 |  |
| `c2-r1-startup-v162` | 20:39:00 | 40 | done | 1.66 → 3.02 |  |
| `c3-r1-startup-v162` | 20:39:42 | 40 | done | 3.02 → 2.99 | netext 14 % |
| `c3-r1-startup-v170` | 20:40:24 | 40 | done | 2.83 → 1.86 |  |
| `c4-r1-startup-v170` | 20:41:06 | 40 | done | 1.86 → 3.84 |  |
| `c4-r1-startup-v162` | 20:41:48 | 40 | done | 3.84 → 2.93 | WindowServer 11 % |
