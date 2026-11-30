# ttybench session ttybench-2026-11-29-0608

Measured from 2026-11-29 06:11 to 06:21 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 18 runs: 18 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| v160 | 1.6.0 (202611281431) |
| b1 | 1.6.0 (202611282212) |
| b2 | 1.6.0 (202611282215) |

## Budgets

3 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | v160 | 48.06 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | b1 | 49.04 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | b2 | 37.18 ms | ≤ 70 ms | ✔ held |

## A/B: b2 against v160

Each metric's median of A, v160, and of B, b2, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 310.8 | 293.3 | -17.5 (-5.6 %) | -21.6 … -8.6 | better |
| startup · From the launch to running the payload (ms) | 700.1 | 706.4 | +6.3 (+0.9 %) | -48.4 … +78.4 | within the noise |
| startup · From the launch to the floor app's window (ms) | 261.9 | 258.2 | -3.8 (-1.4 %) | -9.5 … +2.7 | within the noise |
| startup · Its window after the floor app's (ms) | 48.06 | 37.18 | -10.88 (-22.6 %) | -22.77 … -1.30 | better |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 310.8 | 304.1 … 314.1 | 332.6 | 312.3 ± 12.6 | 293.5 … 348.8 | 36 (6) | 309.2, 311.1, 306.9, 312.4, 309.0, 306.0 |
| b1 | 312.3 | 302.4 … 320.5 | 335.8 | 313.4 ± 13.2 | 293.2 … 345.3 | 36 (6) | 318.0, 313.9, 319.8, 311.6, 300.7, 308.0 |
| b2 | 293.3 | 290.6 … 300.6 | 309.1 | 294.9 ± 8.5 | 275.0 … 310.8 | 36 (6) | 295.9, 295.9, 289.9, 300.6, 294.0, 295.3 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 700.1 | 674.5 … 750.2 | 1081.0 | 829.2 ± 603.2 | 367.8 … 4135.9 | 36 (6) | 678.6, 733.5, 740.9, 673.4, 713.9, 723.0 |
| b1 | 693.4 | 672.0 … 754.7 | 1073.2 | 767.5 ± 205.4 | 648.0 … 1759.9 | 36 (6) | 693.4, 667.6, 744.0, 907.7, 675.9, 742.9 |
| b2 | 706.4 | 677.1 … 762.7 | 806.5 | 718.9 ± 54.6 | 643.8 … 826.7 | 36 (6) | 654.7, 673.2, 758.6, 731.4, 705.1, 773.2 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 261.9 | 257.6 … 267.0 | 277.8 | 262.5 ± 9.9 | 237.7 … 283.3 | 36 (6) | 261.4, 260.7, 262.2, 257.9, 265.4, 262.0 |
| b1 | 263.3 | 258.3 … 270.7 | 280.4 | 262.8 ± 12.3 | 239.0 … 282.0 | 36 (6) | 269.2, 267.0, 268.7, 253.2, 262.3, 258.6 |
| b2 | 258.2 | 255.1 … 262.8 | 278.0 | 258.4 ± 10.4 | 234.0 … 282.6 | 36 (6) | 257.8, 260.5, 262.5, 263.4, 252.8, 257.3 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| v160 | 48.06 | 41.24 … 55.45 | 78.84 | 49.89 ± 17.98 | 17.04 … 101.80 | 36 (6) | 51.61, 53.76, 44.22, 53.88, 43.56, 46.89 |
| b1 | 49.04 | 40.84 … 54.19 | 85.76 | 50.63 ± 17.73 | 18.57 … 91.92 | 36 (6) | 46.97, 50.91, 52.94, 45.63, 43.57, 47.25 |
| b2 | 37.18 | 29.57 … 44.91 | 57.67 | 36.51 ± 15.44 | 5.90 … 71.41 | 36 (6) | 40.01, 37.93, 27.96, 37.22, 41.98, 38.55 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-v160` | 06:11:47 | 30 | done | 5.03 → 3.71 | Code Helper 14 % |
| `c1-r1-startup-b1` | 06:12:20 | 30 | done | 3.71 → 3.09 | Code Helper 11 % |
| `c1-r1-startup-b2` | 06:12:52 | 30 | done | 2.92 → 2.09 |  |
| `c2-r1-startup-b1` | 06:13:25 | 30 | done | 2.09 → 2.56 |  |
| `c2-r1-startup-b2` | 06:13:57 | 30 | done | 2.56 → 6.21 |  |
| `c2-r1-startup-v160` | 06:14:29 | 32 | done | 5.80 → 3.94 |  |
| `c3-r1-startup-b2` | 06:15:03 | 31 | done | 3.94 → 3.17 |  |
| `c3-r1-startup-v160` | 06:15:36 | 31 | done | 3.17 → 4.38 |  |
| `c3-r1-startup-b1` | 06:16:08 | 31 | done | 4.38 → 4.26 | mdworker_shared 15 %, Code Helper 12 % |
| `c4-r1-startup-v160` | 06:16:41 | 30 | done | 4.26 → 3.46 | Code Helper 32 % |
| `c4-r1-startup-b1` | 06:17:13 | 31 | done | 3.46 → 3.38 | Code Helper 16 % |
| `c4-r1-startup-b2` | 06:17:47 | 31 | done | 3.38 → 2.60 | Code Helper 19 % |
| `c5-r1-startup-b1` | 06:18:19 | 31 | done | 2.47 → 1.94 |  |
| `c5-r1-startup-b2` | 06:18:53 | 30 | done | 1.94 → 1.46 | Google Chrome Helper (Aperitif Renderer) 28 %, Code Helper 19 % |
| `c5-r1-startup-v160` | 06:19:25 | 31 | done | 1.34 → 1.43 | Code Helper 10 % |
| `c6-r1-startup-b2` | 06:19:58 | 31 | done | 1.43 → 1.52 | PerfPowerServices 21 % |
| `c6-r1-startup-v160` | 06:20:31 | 34 | done | 1.56 → 1.48 |  |
| `c6-r1-startup-b1` | 06:21:06 | 31 | done | 1.36 → 1.37 |  |
