# ttybench session ttybench-2026-12-09-2114

Measured from 2026-12-09 21:17 to 21:22 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| a | 1.7.1 (202612041948) |
| b | 1.8.0 (202612091907) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 50.38 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | b | 53.17 ms | ≤ 70 ms | ✔ held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 288.6 | 295.2 | +6.6 (+2.3 %) | -0.6 … +17.3 | within the noise |
| startup · From the launch to running the payload (ms) | 649.7 | 660.8 | +11.1 (+1.7 %) | +1.1 … +23.3 | **worse** |
| startup · From the launch to the floor app's window (ms) | 239.0 | 240.8 | +1.8 (+0.8 %) | -4.3 … +8.5 | within the noise |
| startup · Its window after the floor app's (ms) | 50.38 | 53.17 | +2.80 (+5.6 %) | -4.62 … +15.82 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 288.6 | 284.5 … 292.4 | 300.3 | 289.1 ± 7.8 | 276.7 … 310.8 | 32 (4) | 291.5, 291.6, 287.4, 285.9 |
| b | 295.2 | 289.7 … 306.3 | 313.3 | 296.5 ± 11.3 | 272.3 … 323.0 | 32 (4) | 297.1, 307.5, 291.0, 291.9 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 649.7 | 645.7 … 655.6 | 666.3 | 650.3 ± 11.3 | 630.5 … 683.1 | 32 (4) | 654.4, 646.3, 653.8, 649.0 |
| b | 660.8 | 652.9 … 674.4 | 724.4 | 666.5 ± 27.0 | 636.1 … 753.3 | 32 (4) | 665.9, 661.8, 662.1, 655.7 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 239.0 | 237.0 … 244.0 | 248.3 | 237.3 ± 12.5 | 181.8 … 251.4 | 32 (4) | 242.3, 239.3, 237.4, 238.5 |
| b | 240.8 | 235.6 … 246.2 | 252.8 | 241.2 ± 8.1 | 222.2 … 258.6 | 32 (4) | 243.9, 240.5, 245.8, 236.4 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 50.38 | 44.73 … 53.89 | 73.54 | 51.83 ± 14.39 | 30.33 … 106.24 | 32 (4) | 51.03, 51.64, 49.51, 46.09 |
| b | 53.17 | 47.09 … 64.83 | 75.55 | 55.30 ± 13.09 | 30.22 … 88.27 | 32 (4) | 52.44, 65.54, 43.93, 56.91 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-a` | 21:17:20 | 40 | done | 2.05 → 2.69 |  |
| `c1-r1-startup-b` | 21:18:02 | 40 | done | 2.47 → 1.91 |  |
| `c2-r1-startup-b` | 21:18:43 | 40 | done | 1.91 → 2.68 |  |
| `c2-r1-startup-a` | 21:19:25 | 40 | done | 2.68 → 2.53 | Vorssaint 17 % |
| `c3-r1-startup-a` | 21:20:07 | 40 | done | 2.33 → 2.77 |  |
| `c3-r1-startup-b` | 21:20:49 | 40 | done | 2.71 → 1.96 |  |
| `c4-r1-startup-b` | 21:21:31 | 40 | done | 1.96 → 2.31 |  |
| `c4-r1-startup-a` | 21:22:13 | 40 | done | 2.31 → 3.69 |  |
