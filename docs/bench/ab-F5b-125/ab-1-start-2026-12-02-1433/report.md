# ttybench session ab-1-start-2026-12-02-1433

Measured from 2026-12-02 14:35 to 14:46 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.2 (202612010909) |
| lokyr-b | 1.6.2 (202612021321) |

## Budgets

0 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | lokyr-a | 78.30 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | lokyr-b | 87.58 ms | ≤ 70 ms | ✘ not held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 356.2 | 358.1 | +1.9 (+0.5 %) | -6.9 … +8.9 | within the noise |
| startup · From the launch to running the payload (ms) | 698.2 | 700.8 | +2.5 (+0.4 %) | -12.3 … +15.7 | within the noise |
| startup · From the launch to the floor app's window (ms) | 275.1 | 273.3 | -1.8 (-0.6 %) | -15.1 … +9.3 | within the noise |
| startup · Its window after the floor app's (ms) | 78.30 | 87.58 | +9.28 (+11.9 %) | -6.18 … +20.33 | within the noise |
| memory · Its memory's footprint (MiB) | 49.45 | 60.26 | +10.81 (+21.9 %) | +10.45 … +11.03 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 30.68 | 31.12 | +0.44 (+1.4 %) | +0.08 … +0.66 | **worse** |
| memory · Its memory's peak footprint (MiB) | 211.8 | 226.2 | +14.4 (+6.8 %) | +12.3 … +14.6 | **worse** |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 356.2 | 351.3 … 363.2 | 380.9 | 357.4 ± 12.9 | 333.9 … 388.7 | 32 (4) | 354.4, 357.3, 363.7, 351.8 |
| lokyr-b | 358.1 | 351.2 … 362.6 | 371.9 | 356.3 ± 11.6 | 329.4 … 375.9 | 32 (4) | 360.2, 353.3, 357.2, 359.2 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 698.2 | 692.1 … 713.6 | 733.9 | 702.4 ± 21.0 | 658.1 … 772.2 | 32 (4) | 691.6, 699.7, 715.9, 694.3 |
| lokyr-b | 700.8 | 695.3 … 712.1 | 725.0 | 710.2 ± 53.0 | 658.2 … 989.4 | 32 (4) | 704.8, 697.3, 707.3, 701.4 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 275.1 | 265.7 … 285.5 | 293.6 | 276.1 ± 13.8 | 245.0 … 304.4 | 32 (4) | 265.3, 285.3, 275.1, 284.6 |
| lokyr-b | 273.3 | 267.7 … 277.0 | 285.7 | 271.7 ± 12.1 | 227.1 … 287.6 | 32 (4) | 274.4, 276.2, 273.5, 268.9 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 78.30 | 68.51 … 90.87 | 111.29 | 81.35 ± 17.73 | 51.32 … 127.61 | 32 (4) | 88.20, 78.37, 85.32, 67.13 |
| lokyr-b | 87.58 | 72.77 … 94.76 | 102.88 | 84.66 ± 14.55 | 53.31 … 120.22 | 32 (4) | 85.82, 82.09, 84.31, 94.84 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.45 | 49.33 … 49.66 | 49.70 | 49.47 ± 0.18 | 49.22 … 49.72 | 8 (4) | 49.42, 49.69, 49.35, 49.45 |
| lokyr-b | 60.26 | 60.06 … 60.39 | 60.39 | 60.23 ± 0.15 | 60.02 … 60.39 | 8 (4) | 60.14, 60.38, 60.21, 60.21 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.68 | 30.56 … 30.89 | 30.93 | 30.71 ± 0.18 | 30.46 … 30.96 | 8 (4) | 30.65, 30.92, 30.58, 30.68 |
| lokyr-b | 31.12 | 30.92 … 31.25 | 31.25 | 31.09 ± 0.15 | 30.88 … 31.25 | 8 (4) | 31.00, 31.24, 31.06, 31.06 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 211.8 | 211.7 … 212.0 | 212.1 | 211.8 ± 0.2 | 211.7 … 212.1 | 8 (4) | 211.8, 212.1, 211.7, 211.8 |
| lokyr-b | 226.2 | 224.1 … 226.3 | 226.3 | 225.7 ± 1.5 | 222.0 … 226.3 | 8 (4) | 226.1, 226.3, 224.1, 226.1 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-a` | 14:35:53 | 41 | done | 7.90 → 8.71 | netext 12 % |
| `c1-r1-startup-lokyr-b` | 14:36:36 | 41 | done | 8.09 → 7.23 | Storage 47 %, netext 32 % |
| `c1-r2-memory-lokyr-a` | 14:37:19 | 38 | done | 7.23 → 5.12 | Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 18 %, WindowServer 17 % |
| `c1-r2-memory-lokyr-b` | 14:37:59 | 38 | done | 5.12 → 3.06 | Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 19 %, WindowServer 19 % |
| `c2-r1-startup-lokyr-b` | 14:38:39 | 41 | done | 3.06 → 2.56 | Storage 37 %, netext 34 % |
| `c2-r1-startup-lokyr-a` | 14:39:21 | 41 | done | 2.44 → 2.15 | Code Helper 12 %, WindowServer 11 % |
| `c2-r2-memory-lokyr-b` | 14:40:04 | 38 | done | 2.15 → 2.11 | wdavdaemon_unprivileged 161 %, wdavdaemon 35 %, wdavdaemon_enterprise 24 % |
| `c2-r2-memory-lokyr-a` | 14:40:44 | 38 | done | 2.11 → 1.79 | Code Helper (Renderer) 20 %, WindowServer 17 %, wdavdaemon_unprivileged 16 % |
| `c3-r1-startup-lokyr-a` | 14:41:24 | 41 | done | 1.79 → 1.38 |  |
| `c3-r1-startup-lokyr-b` | 14:42:07 | 41 | done | 1.27 → 1.40 |  |
| `c3-r2-memory-lokyr-a` | 14:42:50 | 38 | done | 1.40 → 1.32 | wdavdaemon_unprivileged 22 %, Code Helper (Renderer) 20 %, WindowServer 19 % |
| `c3-r2-memory-lokyr-b` | 14:43:30 | 38 | done | 1.32 → 2.27 | Storage 55 %, netext 26 %, Code Helper (Renderer) 20 % |
| `c4-r1-startup-lokyr-b` | 14:44:10 | 41 | done | 2.27 → 1.78 | wdavdaemon_enterprise 15 % |
| `c4-r1-startup-lokyr-a` | 14:44:53 | 41 | done | 1.80 → 1.87 | Code Helper 13 %, netext 11 % |
| `c4-r2-memory-lokyr-b` | 14:45:36 | 38 | done | 1.87 → 2.61 | Code Helper (Renderer) 102 %, WindowServer 20 %, wdavdaemon_unprivileged 18 % |
| `c4-r2-memory-lokyr-a` | 14:46:16 | 38 | done | 2.61 → 1.96 | Code Helper (Renderer) 101 %, WindowServer 21 %, wdavdaemon_unprivileged 17 % |
