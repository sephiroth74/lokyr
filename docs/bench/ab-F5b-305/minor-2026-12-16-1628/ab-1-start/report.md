# ttybench session ab-1-start

Measured from 2026-12-16 16:36 to 16:47 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.1 (202612121604) |
| lokyr-b | 1.8.1 (202612161419) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | lokyr-a | 63.49 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | lokyr-b | 66.78 ms | ≤ 70 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 291.0 | 292.6 | +1.6 (+0.6 %) | -8.8 … +8.2 | within the noise |
| startup · From the launch to running the payload (ms) | 746.1 | 723.5 | -22.5 (-3.0 %) | -59.0 … +53.7 | within the noise |
| startup · From the launch to the floor app's window (ms) | 225.9 | 224.4 | -1.6 (-0.7 %) | -10.0 … +8.8 | within the noise |
| startup · Its window after the floor app's (ms) | 63.49 | 66.78 | +3.30 (+5.2 %) | -7.00 … +13.52 | within the noise |
| memory · Its memory's footprint (MiB) | 59.96 | 59.91 | -0.05 (-0.1 %) | -0.35 … +0.20 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 30.82 | 30.77 | -0.05 (-0.2 %) | -0.35 … +0.20 | within the noise |
| memory · Its memory's peak footprint (MiB) | 221.9 | 221.9 | -0.1 (-0.0 %) | -4.1 … +0.2 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 291.0 | 285.7 … 296.5 | 310.6 | 291.7 ± 12.5 | 272.1 … 329.3 | 32 (4) | 294.0, 291.1, 290.9, 288.1 |
| lokyr-b | 292.6 | 284.3 … 296.8 | 311.6 | 291.8 ± 12.9 | 264.7 … 329.4 | 32 (4) | 290.7, 292.9, 295.6, 285.6 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 746.1 | 684.1 … 756.0 | 810.5 | 741.0 ± 74.3 | 657.6 … 1059.7 | 32 (4) | 754.5, 716.5, 688.2, 732.0 |
| lokyr-b | 723.5 | 692.0 … 755.7 | 802.0 | 730.1 ± 58.5 | 644.8 … 919.1 | 32 (4) | 704.3, 745.8, 716.4, 723.5 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 225.9 | 220.9 … 232.6 | 241.2 | 226.7 ± 9.0 | 211.3 … 244.9 | 32 (4) | 220.4, 230.6, 233.2, 225.7 |
| lokyr-b | 224.4 | 220.4 … 233.4 | 238.4 | 225.9 ± 8.7 | 207.7 … 246.4 | 32 (4) | 220.9, 229.1, 232.0, 222.5 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 63.49 | 55.47 … 68.71 | 90.66 | 64.99 ± 16.99 | 33.07 … 115.27 | 32 (4) | 68.71, 64.89, 56.50, 61.52 |
| lokyr-b | 66.78 | 58.88 … 72.64 | 90.77 | 65.88 ± 14.50 | 36.40 … 98.79 | 32 (4) | 70.29, 67.74, 60.43, 69.70 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.96 | 59.81 … 60.16 | 60.17 | 59.98 ± 0.16 | 59.74 … 60.17 | 8 (4) | 60.03, 59.78, 60.07, 60.04 |
| lokyr-b | 59.91 | 59.75 … 60.14 | 60.15 | 59.93 ± 0.17 | 59.72 … 60.16 | 8 (4) | 59.97, 59.93, 60.06, 59.74 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.82 | 30.67 … 31.02 | 31.03 | 30.84 ± 0.16 | 30.60 … 31.03 | 8 (4) | 30.89, 30.63, 30.93, 30.90 |
| lokyr-b | 30.77 | 30.61 … 31.00 | 31.01 | 30.78 ± 0.17 | 30.58 … 31.02 | 8 (4) | 30.83, 30.79, 30.92, 30.60 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 221.9 | 221.8 … 225.9 | 226.0 | 222.9 ± 1.9 | 221.7 … 226.1 | 8 (4) | 222.0, 221.7, 226.0, 221.9 |
| lokyr-b | 221.9 | 221.8 … 222.1 | 222.2 | 221.9 ± 0.2 | 221.7 … 222.2 | 8 (4) | 221.9, 221.9, 222.1, 221.7 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-a` | 16:36:38 | 40 | done | 3.03 → 4.22 | WindowServer 47 % |
| `c1-r1-startup-lokyr-b` | 16:37:20 | 40 | done | 4.22 → 3.72 | WindowServer 38 % |
| `c1-r2-memory-lokyr-a` | 16:38:02 | 38 | done | 3.72 → 2.72 | wdavdaemon_unprivileged 17 %, BiomeAgent 15 %, WindowServer 12 % |
| `c1-r2-memory-lokyr-b` | 16:38:43 | 38 | done | 2.72 → 1.82 | wdavdaemon_unprivileged 20 %, BiomeAgent 15 %, PerfPowerServices 15 % |
| `c2-r1-startup-lokyr-b` | 16:39:23 | 40 | done | 1.82 → 1.86 | WindowServer 36 % |
| `c2-r1-startup-lokyr-a` | 16:40:05 | 40 | done | 2.11 → 1.86 | WindowServer 48 % |
| `c2-r2-memory-lokyr-b` | 16:40:47 | 38 | done | 1.86 → 2.35 | WindowServer 12 % |
| `c2-r2-memory-lokyr-a` | 16:41:27 | 38 | done | 2.35 → 1.83 | wdavdaemon_unprivileged 16 %, BiomeAgent 15 %, WindowServer 12 % |
| `c3-r1-startup-lokyr-a` | 16:42:07 | 40 | done | 2.09 → 2.06 | WindowServer 33 % |
| `c3-r1-startup-lokyr-b` | 16:42:49 | 40 | done | 2.06 → 1.89 | WindowServer 38 % |
| `c3-r2-memory-lokyr-a` | 16:43:31 | 38 | done | 1.82 → 1.74 | wdavdaemon_unprivileged 12 %, WindowServer 11 % |
| `c3-r2-memory-lokyr-b` | 16:44:11 | 38 | done | 1.68 → 2.50 | WindowServer 18 %, wdavdaemon_unprivileged 11 % |
| `c4-r1-startup-lokyr-b` | 16:44:51 | 40 | done | 2.50 → 1.98 | WindowServer 38 % |
| `c4-r1-startup-lokyr-a` | 16:45:33 | 41 | done | 1.90 → 1.61 | WindowServer 35 % |
| `c4-r2-memory-lokyr-b` | 16:46:16 | 38 | done | 1.61 → 1.12 | wdavdaemon_unprivileged 19 %, BiomeAgent 14 %, WindowServer 12 % |
| `c4-r2-memory-lokyr-a` | 16:46:56 | 38 | done | 1.12 → 0.94 | WindowServer 11 % |
