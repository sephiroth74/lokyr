# ttybench session ab-1-start-2026-11-29-2046

Measured from 2026-11-29 20:49 to 20:56 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | lokyr-a | 40.67 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | lokyr-b | 29.25 ms | ≤ 70 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 302.1 | 289.0 | -13.1 (-4.3 %) | -19.0 … -8.4 | better |
| startup · From the launch to running the payload (ms) | 752.7 | 726.6 | -26.1 (-3.5 %) | -86.7 … +38.8 | within the noise |
| startup · From the launch to the floor app's window (ms) | 262.5 | 259.4 | -3.1 (-1.2 %) | -12.0 … +3.4 | within the noise |
| startup · Its window after the floor app's (ms) | 40.67 | 29.25 | -11.42 (-28.1 %) | -17.71 … -0.40 | better |
| memory · Its memory's footprint (MiB) | 54.63 | 54.56 | -0.07 (-0.1 %) | -0.25 … +0.30 | within the noise |
| memory · Its memory's peak footprint (MiB) | 211.4 | 211.4 | -0.1 (-0.0 %) | -0.2 … +0.3 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 302.1 | 298.5 … 306.6 | 324.6 | 304.2 ± 12.2 | 271.2 … 337.3 | 32 (4) | 300.9, 305.1, 302.5, 299.5 |
| lokyr-b | 289.0 | 285.8 … 291.8 | 301.8 | 288.6 ± 7.6 | 265.3 … 304.1 | 32 (4) | 290.0, 290.5, 288.7, 286.2 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 752.7 | 715.5 … 800.3 | 828.7 | 755.3 ± 55.6 | 664.4 … 874.7 | 32 (4) | 768.3, 716.7, 807.3, 736.8 |
| lokyr-b | 726.6 | 700.0 … 765.1 | 865.4 | 752.9 ± 103.4 | 655.7 … 1224.8 | 32 (4) | 700.8, 737.3, 724.4, 762.9 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 262.5 | 258.1 … 267.6 | 272.1 | 260.6 ± 11.5 | 232.8 … 280.5 | 32 (4) | 266.3, 259.3, 261.5, 264.4 |
| lokyr-b | 259.4 | 252.8 … 263.2 | 275.9 | 257.8 ± 12.1 | 226.0 … 282.9 | 32 (4) | 254.6, 257.7, 258.8, 261.1 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 40.67 | 31.28 … 45.00 | 78.11 | 43.64 ± 20.55 | -0.57 … 98.03 | 32 (4) | 31.08, 44.54, 39.80, 40.66 |
| lokyr-b | 29.25 | 25.08 … 39.79 | 51.49 | 30.77 ± 15.74 | -12.99 … 75.82 | 32 (4) | 34.98, 28.26, 29.41, 27.34 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 2, settle_s 3.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 54.63 | 54.46 … 54.80 | 54.81 | 54.63 ± 0.16 | 54.44 … 54.81 | 8 (4) | 54.52, 54.78, 54.60, 54.62 |
| lokyr-b | 54.56 | 54.53 … 54.85 | 54.90 | 54.64 ± 0.16 | 54.47 … 54.92 | 8 (4) | 54.63, 54.66, 54.54, 54.74 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 2, settle_s 3.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 211.4 | 211.3 … 211.6 | 211.6 | 211.4 ± 0.2 | 211.2 … 211.6 | 8 (4) | 211.3, 211.6, 211.4, 211.4 |
| lokyr-b | 211.4 | 211.3 … 211.7 | 211.7 | 211.5 ± 0.2 | 211.3 … 211.7 | 8 (4) | 211.4, 211.5, 211.4, 211.5 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-a` | 20:49:02 | 41 | done | 3.82 → 2.72 |  |
| `c1-r1-startup-lokyr-b` | 20:49:45 | 40 | done | 2.72 → 2.88 |  |
| `c1-r2-memory-lokyr-a` | 20:50:27 | 10 | done | 2.81 → 7.10 | Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 20 %, BiomeAgent 17 % |
| `c1-r2-memory-lokyr-b` | 20:50:40 | 10 | done | 7.10 → 6.09 |  |
| `c2-r1-startup-lokyr-b` | 20:50:51 | 41 | done | 6.09 → 6.03 |  |
| `c2-r1-startup-lokyr-a` | 20:51:34 | 41 | done | 6.03 → 4.47 |  |
| `c2-r2-memory-lokyr-b` | 20:52:17 | 10 | done | 4.47 → 3.94 | Code Helper (Renderer) 97 %, wdavdaemon_unprivileged 18 %, WindowServer 16 % |
| `c2-r2-memory-lokyr-a` | 20:52:29 | 10 | done | 3.78 → 3.94 | Code Helper (Renderer) 94 %, wdavdaemon_unprivileged 18 %, BiomeAgent 16 % |
| `c3-r1-startup-lokyr-a` | 20:52:41 | 41 | done | 3.94 → 2.73 |  |
| `c3-r1-startup-lokyr-b` | 20:53:24 | 41 | done | 2.51 → 2.51 | jetbrains-toolbox 13 % |
| `c3-r2-memory-lokyr-a` | 20:54:07 | 10 | done | 2.51 → 2.20 | MenuBarAgent 16 %, WindowServer 14 %, BiomeAgent 12 % |
| `c3-r2-memory-lokyr-b` | 20:54:19 | 10 | done | 2.02 → 2.01 | Code Helper (Renderer) 96 %, wdavdaemon_unprivileged 18 %, BiomeAgent 15 % |
| `c4-r1-startup-lokyr-b` | 20:54:31 | 41 | done | 2.01 → 2.89 |  |
| `c4-r1-startup-lokyr-a` | 20:55:14 | 41 | done | 2.66 → 1.93 |  |
| `c4-r2-memory-lokyr-b` | 20:55:57 | 10 | done | 1.93 → 1.93 | Code Helper (Renderer) 20 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 17 % |
| `c4-r2-memory-lokyr-a` | 20:56:08 | 11 | done | 1.93 → 1.72 | Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 20 %, BiomeAgent 16 % |
