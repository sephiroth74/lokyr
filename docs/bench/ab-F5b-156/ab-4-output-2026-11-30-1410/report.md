# ttybench session ab-4-output-2026-11-30-1410

Measured from 2026-11-30 14:10 to 14:12 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.1 (202611300831) |
| lokyr-b | 1.6.1 (202611301055) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, text plain | lokyr-a | 317.1 MiB/s | ≥ 275 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, text plain | lokyr-b | 313.0 MiB/s | ≥ 275 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), text plain | 317.4 | 313.3 | -4.1 (-1.3 %) | -9.3 … +8.3 | within the noise |
| throughput · Its rate to the last write (MiB/s), text colors | 283.1 | 286.0 | +2.9 (+1.0 %) | -0.3 … +6.7 | within the noise |
| throughput · Its rate to the last write (MiB/s), text wide | 325.4 | 328.7 | +3.2 (+1.0 %) | -2.1 … +5.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text plain | 317.1 | 313.0 | -4.1 (-1.3 %) | -9.3 … +8.3 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text colors | 282.9 | 285.7 | +2.9 (+1.0 %) | -0.3 … +6.7 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text wide | 325.1 | 328.4 | +3.3 (+1.0 %) | -2.1 … +5.1 | within the noise |

## throughput

### Its rate to the last write (MiB/s), text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.4 | 311.1 … 321.4 | 320.9 | 316.8 ± 4.3 | 311.1 … 321.4 | 4 (4) | 321.4, 317.9, 316.8, 311.1 |
| lokyr-b | 313.3 | 310.1 … 325.1 | 323.7 | 315.4 ± 7.0 | 310.1 … 325.1 | 4 (4) | 325.1, 310.6, 316.0, 310.1 |

### Its rate to the last write (MiB/s), text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 283.1 | 279.2 … 286.3 | 285.9 | 282.9 ± 3.0 | 279.2 … 286.3 | 4 (4) | 282.2, 286.3, 279.2, 283.9 |
| lokyr-b | 286.0 | 284.0 … 286.4 | 286.4 | 285.6 ± 1.1 | 284.0 … 286.4 | 4 (4) | 284.0, 285.8, 286.1, 286.4 |

### Its rate to the last write (MiB/s), text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 325.4 | 323.9 … 330.8 | 330.0 | 326.4 ± 3.1 | 323.9 … 330.8 | 4 (4) | 323.9, 325.6, 330.8, 325.3 |
| lokyr-b | 328.7 | 327.9 … 329.9 | 329.7 | 328.8 ± 0.9 | 327.9 … 329.9 | 4 (4) | 328.9, 328.4, 329.9, 327.9 |

### Its rate to the quiet (MiB/s), text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.1 | 310.9 … 321.1 | 320.6 | 316.6 ± 4.2 | 310.9 … 321.1 | 4 (4) | 321.1, 317.7, 316.6, 310.9 |
| lokyr-b | 313.0 | 309.8 … 324.8 | 323.5 | 315.2 ± 7.0 | 309.8 … 324.8 | 4 (4) | 324.8, 310.3, 315.7, 309.8 |

### Its rate to the quiet (MiB/s), text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 282.9 | 279.0 … 286.1 | 285.7 | 282.7 ± 3.0 | 279.0 … 286.1 | 4 (4) | 282.0, 286.1, 279.0, 283.7 |
| lokyr-b | 285.7 | 283.8 … 286.2 | 286.1 | 285.4 ± 1.1 | 283.8 … 286.2 | 4 (4) | 283.8, 285.6, 285.9, 286.2 |

### Its rate to the quiet (MiB/s), text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 325.1 | 323.6 … 330.5 | 329.7 | 326.1 ± 3.0 | 323.6 … 330.5 | 4 (4) | 323.6, 325.3, 330.5, 325.0 |
| lokyr-b | 328.4 | 327.6 … 329.6 | 329.5 | 328.5 ± 0.9 | 327.6 … 329.6 | 4 (4) | 328.6, 328.2, 329.6, 327.6 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 14:10:21 | 5 | done | 2.96 → 3.32 | WindowServer 31 %, wdavdaemon_unprivileged 24 %, BiomeAgent 19 % |
| `c1-r1-throughput-lokyr-b` | 14:10:28 | 5 | done | 3.32 → 3.22 | WindowServer 30 %, mdbulkimport 21 %, BiomeAgent 17 % |
| `c1-r2-throughput-lokyr-a` | 14:10:35 | 5 | done | 3.22 → 3.36 | WindowServer 33 %, wdavdaemon_unprivileged 18 %, BiomeAgent 18 % |
| `c1-r2-throughput-lokyr-b` | 14:10:42 | 5 | done | 3.09 → 3.16 | WindowServer 34 %, wdavdaemon_unprivileged 22 %, BiomeAgent 18 % |
| `c1-r3-throughput-lokyr-a` | 14:10:48 | 4 | done | 3.16 → 5.63 | contactsd 107 %, WindowServer 36 %, accountsd 14 % |
| `c1-r3-throughput-lokyr-b` | 14:10:55 | 4 | done | 5.63 → 5.42 | WindowServer 37 %, wdavdaemon_unprivileged 22 %, BiomeAgent 20 % |
| `c2-r1-throughput-lokyr-b` | 14:11:01 | 4 | done | 5.42 → 5.23 | WindowServer 32 %, wdavdaemon_unprivileged 20 %, BiomeAgent 17 % |
| `c2-r1-throughput-lokyr-a` | 14:11:07 | 4 | done | 4.81 → 4.58 | WindowServer 37 %, Google Chrome Helper (Aperitif Renderer) 32 %, wdavdaemon_unprivileged 25 % |
| `c2-r2-throughput-lokyr-b` | 14:11:13 | 5 | done | 4.58 → 4.70 | WindowServer 34 %, wdavdaemon_unprivileged 18 %, BiomeAgent 13 % |
| `c2-r2-throughput-lokyr-a` | 14:11:20 | 5 | done | 4.70 → 4.48 | WindowServer 31 %, BiomeAgent 16 %, wdavdaemon 13 % |
| `c2-r3-throughput-lokyr-b` | 14:11:27 | 4 | done | 4.28 → 3.94 | WindowServer 32 %, BiomeAgent 17 %, wdavdaemon_unprivileged 15 % |
| `c2-r3-throughput-lokyr-a` | 14:11:33 | 4 | done | 3.94 → 3.86 | WindowServer 32 %, wdavdaemon_unprivileged 18 %, BiomeAgent 18 % |
| `c3-r1-throughput-lokyr-a` | 14:11:39 | 4 | done | 3.86 → 3.79 | WindowServer 34 %, wdavdaemon_unprivileged 18 %, BiomeAgent 16 % |
| `c3-r1-throughput-lokyr-b` | 14:11:46 | 4 | done | 3.79 → 4.85 | WindowServer 30 %, wdavdaemon_unprivileged 14 %, MenuBarAgent 13 % |
| `c3-r2-throughput-lokyr-a` | 14:11:52 | 5 | done | 4.54 → 4.50 | WindowServer 29 %, wdavdaemon_unprivileged 23 %, BiomeAgent 20 % |
| `c3-r2-throughput-lokyr-b` | 14:11:59 | 5 | done | 4.50 → 4.46 | WindowServer 29 %, MenuBarAgent 13 %, wdavdaemon 11 % |
| `c3-r3-throughput-lokyr-a` | 14:12:05 | 4 | done | 4.46 → 4.10 | WindowServer 29 %, MenuBarAgent 13 % |
| `c3-r3-throughput-lokyr-b` | 14:12:11 | 4 | done | 4.09 → 4.09 | WindowServer 32 %, BiomeAgent 18 %, wdavdaemon 12 % |
| `c4-r1-throughput-lokyr-b` | 14:12:18 | 4 | done | 3.76 → 3.70 | WindowServer 36 %, wdavdaemon_unprivileged 18 %, BiomeAgent 15 % |
| `c4-r1-throughput-lokyr-a` | 14:12:24 | 4 | done | 3.70 → 3.65 | WindowServer 33 %, wdavdaemon_unprivileged 20 %, BiomeAgent 17 % |
| `c4-r2-throughput-lokyr-b` | 14:12:30 | 5 | done | 3.65 → 3.91 | WindowServer 33 %, wdavdaemon_unprivileged 20 %, BiomeAgent 20 % |
| `c4-r2-throughput-lokyr-a` | 14:12:37 | 5 | done | 3.68 → 3.63 | WindowServer 33 %, BiomeAgent 18 %, wdavdaemon_unprivileged 12 % |
| `c4-r3-throughput-lokyr-b` | 14:12:44 | 4 | done | 3.63 → 3.66 | WindowServer 33 %, BiomeAgent 20 %, wdavdaemon_unprivileged 18 % |
| `c4-r3-throughput-lokyr-a` | 14:12:50 | 4 | done | 3.66 → 3.68 | WindowServer 36 %, wdavdaemon_unprivileged 20 %, BiomeAgent 18 % |
