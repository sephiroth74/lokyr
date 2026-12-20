# ttybench session ttybench-2026-12-20-0904

Measured from 2026-12-20 09:06 to 09:12 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| a | 1.9.0 (202612162119) |
| b | 1.9.1 (202612200614) |

## Budgets

1 held, 1 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 69.92 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | b | 72.14 ms | ≤ 70 ms | ✘ not held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 318.2 | 316.7 | -1.5 (-0.5 %) | -9.9 … +2.3 | within the noise |
| startup · From the launch to running the payload (ms) | 764.6 | 788.0 | +23.4 (+3.1 %) | -58.7 … +63.9 | within the noise |
| startup · From the launch to the floor app's window (ms) | 248.8 | 244.5 | -4.3 (-1.7 %) | -16.4 … +9.7 | within the noise |
| startup · Its window after the floor app's (ms) | 69.92 | 72.14 | +2.22 (+3.2 %) | -9.35 … +12.08 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 318.2 | 314.8 … 325.8 | 331.7 | 319.1 ± 9.7 | 296.6 … 341.3 | 32 (4) | 323.1, 316.6, 321.2, 323.7 |
| b | 316.7 | 312.5 … 318.8 | 327.0 | 316.1 ± 7.9 | 298.7 … 338.3 | 32 (4) | 316.3, 313.1, 316.7, 316.9 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 764.6 | 737.2 … 813.3 | 887.5 | 785.3 ± 68.2 | 705.9 … 1016.1 | 32 (4) | 746.9, 806.6, 769.5, 770.2 |
| b | 788.0 | 728.1 … 812.5 | 848.5 | 779.3 ± 50.5 | 706.9 … 865.5 | 32 (4) | 722.3, 805.2, 805.7, 750.5 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 248.8 | 236.4 … 257.7 | 269.1 | 246.3 ± 18.8 | 200.0 … 270.7 | 32 (4) | 247.0, 237.4, 256.8, 250.0 |
| b | 244.5 | 238.2 … 249.1 | 268.4 | 243.0 ± 17.1 | 204.2 … 281.9 | 32 (4) | 247.5, 246.5, 239.7, 245.1 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 69.92 | 64.35 … 81.48 | 116.91 | 72.81 ± 22.26 | 32.45 … 125.71 | 32 (4) | 77.29, 69.92, 66.98, 73.91 |
| b | 72.14 | 67.72 … 79.05 | 103.45 | 73.13 ± 19.80 | 16.80 … 115.09 | 32 (4) | 71.54, 73.29, 76.93, 69.10 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-a` | 09:06:52 | 41 | done | 2.25 → 1.93 |  |
| `c1-r1-startup-b` | 09:07:34 | 40 | done | 1.77 → 1.24 |  |
| `c2-r1-startup-b` | 09:08:17 | 41 | done | 1.24 → 1.46 |  |
| `c2-r1-startup-a` | 09:09:00 | 41 | done | 1.35 → 1.78 |  |
| `c3-r1-startup-a` | 09:09:43 | 41 | done | 1.78 → 1.33 |  |
| `c3-r1-startup-b` | 09:10:26 | 41 | done | 1.30 → 1.48 |  |
| `c4-r1-startup-b` | 09:11:09 | 41 | done | 1.48 → 1.18 |  |
| `c4-r1-startup-a` | 09:11:51 | 41 | done | 1.25 → 1.43 |  |
