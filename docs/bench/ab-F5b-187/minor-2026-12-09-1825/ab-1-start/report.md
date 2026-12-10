# ttybench session ab-1-start

Measured from 2026-12-09 18:40 to 18:45 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612042241) |
| lokyr-b | 1.7.1 (202612091320) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | lokyr-a | 21.08 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | lokyr-b | 27.41 ms | ≤ 70 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 272.0 | 274.0 | +2.0 (+0.7 %) | -6.3 … +7.3 | within the noise |
| startup · From the launch to running the payload (ms) | 609.6 | 608.5 | -1.1 (-0.2 %) | -8.9 … +13.7 | within the noise |
| startup · From the launch to the floor app's window (ms) | 246.2 | 247.3 | +1.1 (+0.4 %) | -9.7 … +7.9 | within the noise |
| startup · Its window after the floor app's (ms) | 21.08 | 27.41 | +6.33 (+30.0 %) | -10.08 … +12.83 | within the noise |
| memory · Its memory's footprint (MiB) | 59.81 | 60.38 | +0.57 (+1.0 %) | +0.27 … +0.91 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 30.67 | 31.24 | +0.57 (+1.9 %) | +0.27 … +0.91 | **worse** |
| memory · Its memory's peak footprint (MiB) | 225.8 | 226.3 | +0.5 (+0.2 %) | +0.3 … +0.9 | **worse** |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 272.0 | 268.5 … 276.1 | 289.7 | 273.4 ± 8.9 | 260.7 … 295.9 | 16 (2) | 272.0, 273.4 |
| lokyr-b | 274.0 | 268.0 … 279.7 | 286.1 | 274.4 ± 8.1 | 262.4 … 295.6 | 16 (2) | 271.2, 274.6 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 609.6 | 602.1 … 612.1 | 619.5 | 607.2 ± 9.5 | 588.8 … 619.6 | 16 (2) | 608.7, 609.7 |
| lokyr-b | 608.5 | 599.5 … 623.4 | 626.4 | 610.5 ± 10.1 | 597.3 … 631.0 | 16 (2) | 616.5, 606.5 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 246.2 | 242.6 … 253.8 | 264.1 | 247.2 ± 12.1 | 216.9 … 266.9 | 16 (2) | 250.3, 244.1 |
| lokyr-b | 247.3 | 241.2 … 253.5 | 267.2 | 247.4 ± 12.1 | 225.2 … 274.2 | 16 (2) | 250.0, 244.1 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 21.08 | 16.36 … 36.61 | 53.53 | 26.19 ± 15.48 | 5.99 … 54.23 | 16 (2) | 20.00, 26.55 |
| lokyr-b | 27.41 | 22.60 … 32.28 | 48.82 | 26.99 ± 13.22 | -2.56 … 49.67 | 16 (2) | 26.02, 28.23 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.81 | 59.64 … 60.08 | 60.06 | 59.83 ± 0.21 | 59.64 … 60.08 | 4 (2) | 59.86, 59.81 |
| lokyr-b | 60.38 | 60.25 … 60.64 | 60.61 | 60.41 ± 0.18 | 60.25 … 60.64 | 4 (2) | 60.28, 60.55 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.67 | 30.50 … 30.94 | 30.92 | 30.69 ± 0.21 | 30.50 … 30.94 | 4 (2) | 30.72, 30.67 |
| lokyr-b | 31.24 | 31.11 … 31.50 | 31.47 | 31.27 ± 0.18 | 31.11 … 31.50 | 4 (2) | 31.13, 31.41 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 225.8 | 225.6 … 226.0 | 226.0 | 225.8 ± 0.2 | 225.6 … 226.0 | 4 (2) | 225.8, 225.8 |
| lokyr-b | 226.3 | 226.2 … 226.6 | 226.6 | 226.4 ± 0.2 | 226.2 … 226.6 | 4 (2) | 226.2, 226.5 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-a` | 18:40:09 | 39 | done | 4.26 → 3.98 | mds 104 %, mds_stores 21 % |
| `c1-r1-startup-lokyr-b` | 18:40:51 | 39 | done | 4.70 → 10.37 | mds 55 %, mds_stores 11 % |
| `c1-r2-memory-lokyr-a` | 18:41:32 | 38 | done | 10.10 → 8.16 | mds 98 %, mds_stores 18 %, WindowServer 16 % |
| `c1-r2-memory-lokyr-b` | 18:42:12 | 38 | done | 7.51 → 6.03 | mds 81 %, WindowServer 16 %, BiomeAgent 15 % |
| `c2-r1-startup-lokyr-b` | 18:42:51 | 39 | done | 6.67 → 7.03 | mds 11 % |
| `c2-r1-startup-lokyr-a` | 18:43:33 | 39 | done | 6.63 → 4.24 | mdworker_shared 20 %, mdworker_shared 16 % |
| `c2-r2-memory-lokyr-b` | 18:44:14 | 38 | done | 4.24 → 3.20 | BiomeAgent 18 %, wdavdaemon_unprivileged 16 %, WindowServer 14 % |
| `c2-r2-memory-lokyr-a` | 18:44:54 | 37 | done | 3.20 → 5.88 | BackgroundShortcutRunner 96 %, mds 79 %, duetexpertd 55 % |
