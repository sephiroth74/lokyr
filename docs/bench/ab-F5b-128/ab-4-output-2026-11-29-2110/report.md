# ttybench session ab-4-output-2026-11-29-2110

Measured from 2026-11-29 21:10 to 21:12 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, text plain | lokyr-a | 319.0 MiB/s | ≥ 275 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, text plain | lokyr-b | 324.2 MiB/s | ≥ 275 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), text plain | 319.3 | 324.5 | +5.2 (+1.6 %) | -9.6 … +7.4 | within the noise |
| throughput · Its rate to the last write (MiB/s), text colors | 284.7 | 285.9 | +1.2 (+0.4 %) | -4.0 … +6.3 | within the noise |
| throughput · Its rate to the last write (MiB/s), text wide | 329.8 | 330.0 | +0.2 (+0.1 %) | -3.8 … +7.5 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text plain | 319.0 | 324.2 | +5.2 (+1.6 %) | -9.6 … +7.4 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text colors | 284.5 | 285.7 | +1.2 (+0.4 %) | -4.0 … +6.2 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text wide | 329.5 | 329.8 | +0.2 (+0.1 %) | -3.7 … +7.5 | within the noise |

## throughput

### Its rate to the last write (MiB/s), text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 319.3 | 317.2 … 320.6 | 320.4 | 319.1 ± 1.4 | 317.2 … 320.6 | 4 (4) | 317.2, 320.6, 319.1, 319.5 |
| lokyr-b | 324.5 | 309.7 … 325.5 | 325.4 | 321.0 ± 7.6 | 309.7 … 325.5 | 4 (4) | 309.7, 324.6, 324.3, 325.5 |

### Its rate to the last write (MiB/s), text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 284.7 | 280.3 … 288.6 | 288.4 | 284.6 ± 4.0 | 280.3 … 288.6 | 4 (4) | 280.3, 287.5, 282.0, 288.6 |
| lokyr-b | 285.9 | 283.5 … 287.5 | 287.5 | 285.7 ± 2.0 | 283.5 … 287.5 | 4 (4) | 284.6, 287.5, 287.3, 283.5 |

### Its rate to the last write (MiB/s), text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 329.8 | 325.5 … 332.7 | 332.4 | 329.4 ± 3.0 | 325.5 … 332.7 | 4 (4) | 325.5, 329.1, 332.7, 330.5 |
| lokyr-b | 330.0 | 326.8 … 336.6 | 335.8 | 330.9 ± 4.2 | 326.8 … 336.6 | 4 (4) | 329.0, 331.1, 326.8, 336.6 |

### Its rate to the quiet (MiB/s), text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 319.0 | 317.0 … 320.3 | 320.1 | 318.8 ± 1.4 | 317.0 … 320.3 | 4 (4) | 317.0, 320.3, 318.8, 319.3 |
| lokyr-b | 324.2 | 309.5 … 325.3 | 325.1 | 320.8 ± 7.6 | 309.5 … 325.3 | 4 (4) | 309.5, 324.4, 324.1, 325.3 |

### Its rate to the quiet (MiB/s), text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 284.5 | 280.1 … 288.3 | 288.2 | 284.4 ± 4.0 | 280.1 … 288.3 | 4 (4) | 280.1, 287.3, 281.8, 288.3 |
| lokyr-b | 285.7 | 283.3 … 287.3 | 287.3 | 285.5 ± 2.0 | 283.3 … 287.3 | 4 (4) | 284.4, 287.3, 287.1, 283.3 |

### Its rate to the quiet (MiB/s), text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 329.5 | 325.2 … 332.4 | 332.1 | 329.2 ± 3.0 | 325.2 … 332.4 | 4 (4) | 325.2, 328.8, 332.4, 330.2 |
| lokyr-b | 329.8 | 326.5 … 336.3 | 335.5 | 330.6 ± 4.2 | 326.5 … 336.3 | 4 (4) | 328.7, 330.8, 326.5, 336.3 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 21:10:02 | 4 | done | 1.31 → 1.37 | wdavdaemon_unprivileged 23 %, Code Helper (Renderer) 23 %, WindowServer 22 % |
| `c1-r1-throughput-lokyr-b` | 21:10:09 | 4 | done | 1.26 → 1.32 | wdavdaemon_unprivileged 59 %, WindowServer 22 %, Code Helper (Renderer) 18 % |
| `c1-r2-throughput-lokyr-a` | 21:10:15 | 5 | done | 1.32 → 1.45 | wdavdaemon_unprivileged 54 %, Code Helper (Renderer) 28 %, WindowServer 25 % |
| `c1-r2-throughput-lokyr-b` | 21:10:22 | 5 | done | 1.45 → 1.82 | WindowServer 25 %, BiomeAgent 14 %, MenuBarAgent 13 % |
| `c1-r3-throughput-lokyr-a` | 21:10:29 | 4 | done | 1.75 → 1.85 | WindowServer 15 % |
| `c1-r3-throughput-lokyr-b` | 21:10:35 | 4 | done | 1.85 → 2.02 | WindowServer 23 %, Code Helper (Renderer) 21 %, MenuBarAgent 16 % |
| `c2-r1-throughput-lokyr-b` | 21:10:41 | 4 | done | 2.02 → 2.02 | WindowServer 23 %, BiomeAgent 16 %, wdavdaemon 11 % |
| `c2-r1-throughput-lokyr-a` | 21:10:47 | 4 | done | 2.02 → 2.58 | Code Helper (Renderer) 27 %, WindowServer 23 %, wdavdaemon_unprivileged 19 % |
| `c2-r2-throughput-lokyr-b` | 21:10:53 | 5 | done | 2.45 → 2.50 | Code Helper (Renderer) 25 %, WindowServer 23 %, wdavdaemon_unprivileged 16 % |
| `c2-r2-throughput-lokyr-a` | 21:11:00 | 5 | done | 2.50 → 2.70 | WindowServer 24 %, BiomeAgent 15 %, wdavdaemon 13 % |
| `c2-r3-throughput-lokyr-b` | 21:11:07 | 4 | done | 2.70 → 2.72 | WindowServer 23 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 20 % |
| `c2-r3-throughput-lokyr-a` | 21:11:13 | 4 | done | 2.50 → 2.50 | WindowServer 22 %, BiomeAgent 15 %, MenuBarAgent 12 % |
| `c3-r1-throughput-lokyr-a` | 21:11:19 | 4 | done | 2.54 → 2.58 | Code Helper (Renderer) 26 %, WindowServer 24 %, wdavdaemon_unprivileged 21 % |
| `c3-r1-throughput-lokyr-b` | 21:11:25 | 4 | done | 2.58 → 2.69 | Code Helper (Renderer) 53 %, WindowServer 23 %, wdavdaemon_unprivileged 18 % |
| `c3-r2-throughput-lokyr-a` | 21:11:31 | 5 | done | 2.69 → 2.72 | WindowServer 23 % |
| `c3-r2-throughput-lokyr-b` | 21:11:38 | 5 | done | 2.82 → 2.82 | Code Helper (Renderer) 99 %, WindowServer 24 %, wdavdaemon_unprivileged 21 % |
| `c3-r3-throughput-lokyr-a` | 21:11:45 | 6 | done | 2.83 → 3.41 | WindowServer 25 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 16 % |
| `c3-r3-throughput-lokyr-b` | 21:11:53 | 4 | done | 3.21 → 3.21 | Google Chrome Helper (Aperitif Renderer) 34 %, WindowServer 23 %, Code Helper (Renderer) 20 % |
| `c4-r1-throughput-lokyr-b` | 21:11:59 | 4 | done | 2.96 → 2.96 | WindowServer 22 %, MenuBarAgent 16 %, Code Helper (Renderer) 15 % |
| `c4-r1-throughput-lokyr-a` | 21:12:05 | 4 | done | 2.96 → 3.04 | WindowServer 21 %, Code Helper (Renderer) 16 %, MenuBarAgent 16 % |
| `c4-r2-throughput-lokyr-b` | 21:12:12 | 5 | done | 3.04 → 3.20 | WindowServer 23 %, Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 19 % |
| `c4-r2-throughput-lokyr-a` | 21:12:18 | 5 | done | 2.94 → 2.71 | Code Helper (Renderer) 38 %, WindowServer 23 %, wdavdaemon_unprivileged 18 % |
| `c4-r3-throughput-lokyr-b` | 21:12:25 | 4 | done | 2.71 → 2.89 | Code Helper (Renderer) 25 %, WindowServer 25 %, launchd 20 % |
| `c4-r3-throughput-lokyr-a` | 21:12:31 | 4 | done | 2.89 → 2.90 | Code Helper (Renderer) 88 %, WindowServer 25 %, wdavdaemon_unprivileged 17 % |
