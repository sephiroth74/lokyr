# ttybench session ttybench-2026-11-29-2345

Measured from 2026-11-29 23:48 to 23:53 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| v160 | 1.6.0 (202611281352) |
| v161 | 1.6.1 (202611292151) |

## Budgets

1 held, 1 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | v160 | 73.50 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | v161 | 58.98 ms | ≤ 70 ms | ✔ held |

## A/B: v161 against v160

Each metric's median of A, v160, and of B, v161, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 329.0 | 315.2 | -13.8 (-4.2 %) | -19.5 … -3.0 | better |
| startup · From the launch to running the payload (ms) | 829.5 | 816.4 | -13.1 (-1.6 %) | -38.4 … +18.8 | within the noise |
| startup · From the launch to the floor app's window (ms) | 256.6 | 256.6 | +0.0 (+0.0 %) | -13.9 … +9.9 | within the noise |
| startup · Its window after the floor app's (ms) | 73.50 | 58.98 | -14.51 (-19.7 %) | -24.80 … +6.08 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 329.0 | 321.7 … 331.1 | 347.3 | 327.3 ± 11.1 | 300.9 … 349.0 | 32 (4) | 328.2, 329.1, 321.3, 328.7 |
| v161 | 315.2 | 310.6 … 323.3 | 326.4 | 313.7 ± 10.7 | 286.1 … 328.1 | 32 (4) | 323.7, 311.9, 320.4, 310.8 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 829.5 | 820.8 … 844.0 | 926.7 | 831.4 ± 72.0 | 716.9 … 1105.4 | 32 (4) | 813.4, 837.0, 839.0, 829.2 |
| v161 | 816.4 | 800.5 … 845.1 | 985.9 | 822.5 ± 78.6 | 701.7 … 1057.0 | 32 (4) | 833.7, 833.2, 806.3, 818.9 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 256.6 | 250.3 … 266.2 | 277.2 | 255.7 ± 17.4 | 191.2 … 284.1 | 32 (4) | 251.3, 256.6, 267.1, 262.5 |
| v161 | 256.6 | 247.3 … 262.8 | 268.1 | 253.4 ± 12.2 | 216.2 … 269.3 | 32 (4) | 249.2, 258.5, 263.2, 256.5 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 73.50 | 55.24 … 77.56 | 101.62 | 71.59 ± 20.89 | 37.42 … 137.95 | 32 (4) | 73.50, 72.58, 55.24, 76.67 |
| v161 | 58.98 | 50.66 … 69.51 | 86.46 | 60.24 ± 18.27 | 16.85 … 106.59 | 32 (4) | 71.08, 51.19, 57.31, 55.05 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-v160` | 23:48:07 | 41 | done | 4.03 → 3.91 | WindowServer 15 % |
| `c1-r1-startup-v161` | 23:48:50 | 41 | done | 3.91 → 3.61 | WindowServer 16 % |
| `c2-r1-startup-v161` | 23:49:33 | 42 | done | 3.64 → 6.47 | WindowServer 20 % |
| `c2-r1-startup-v160` | 23:50:17 | 41 | done | 6.47 → 4.77 | WindowServer 15 % |
| `c3-r1-startup-v160` | 23:51:01 | 42 | done | 4.77 → 4.98 | WindowServer 17 %, backgroundtaskmanagementd 14 % |
| `c3-r1-startup-v161` | 23:51:44 | 41 | done | 4.82 → 4.13 | Google Chrome Helper (Aperitif Renderer) 99 %, Google Chrome Helper (Aperitif Renderer) 93 %, WindowServer 23 % |
| `c4-r1-startup-v161` | 23:52:27 | 41 | done | 4.13 → 2.86 | WindowServer 14 % |
| `c4-r1-startup-v160` | 23:53:11 | 41 | done | 2.86 → 2.59 | jetbrains-toolbox 32 %, WindowServer 16 % |
