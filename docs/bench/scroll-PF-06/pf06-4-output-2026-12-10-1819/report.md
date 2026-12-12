# ttybench session pf06-4-output-2026-12-10-1819

Measured from 2026-12-10 18:19 to 18:27 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 64 runs: 63 done, 1 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612101450) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 310.3 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 309.4 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 310.4 | 309.5 | -0.9 (-0.3 %) | -5.5 … +6.5 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 283.7 | 283.2 | -0.5 (-0.2 %) | -2.2 … +3.4 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 331.7 | 330.5 | -1.2 (-0.4 %) | -4.0 … +2.2 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 223.3 | 221.7 | -1.6 (-0.7 %) | -4.4 … +1.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 310.3 | 309.4 | -0.9 (-0.3 %) | -5.5 … +6.5 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 283.6 | 283.1 | -0.5 (-0.2 %) | -2.2 … +3.4 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 331.5 | 330.3 | -1.2 (-0.4 %) | -4.0 … +2.2 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 222.3 | 220.7 | -1.6 (-0.7 %) | -4.2 … +1.1 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 310.4 | 307.6 … 315.6 | 315.9 | 310.8 ± 4.1 | 304.9 … 316.1 | 8 (8) | 304.9, 315.6, 313.8, 307.9, 316.1, 311.2, 309.6, 307.6 |
| lokyr-b | 309.5 | 309.1 … 315.2 | 315.7 | 310.8 ± 3.5 | 306.3 … 315.9 | 7 (7) | 306.3, 309.5, 309.3, 315.9, 315.2, 310.4, 309.1 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 283.7 | 280.8 … 285.3 | 285.9 | 282.9 ± 2.7 | 278.4 … 286.2 | 8 (8) | 278.4, 283.6, 285.3, 284.5, 281.8, 286.2, 283.7, 279.8 |
| lokyr-b | 283.2 | 281.8 … 285.8 | 285.8 | 283.4 ± 1.7 | 281.1 … 285.9 | 8 (8) | 282.8, 285.8, 283.2, 283.7, 283.2, 281.1, 281.8, 285.9 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 331.7 | 328.4 … 333.3 | 334.7 | 331.2 ± 2.6 | 327.6 … 335.5 | 8 (8) | 329.4, 328.4, 332.2, 331.4, 333.3, 327.6, 335.5, 331.9 |
| lokyr-b | 330.5 | 327.7 … 331.6 | 332.4 | 330.2 ± 1.9 | 327.7 … 332.9 | 8 (8) | 329.6, 331.1, 331.6, 329.9, 327.7, 331.2, 327.7, 332.9 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 223.3 | 221.3 … 224.4 | 226.1 | 223.1 ± 2.4 | 218.6 … 227.0 | 8 (8) | 224.4, 221.3, 227.0, 222.7, 223.4, 224.2, 223.2, 218.6 |
| lokyr-b | 221.7 | 219.0 … 223.5 | 224.2 | 221.0 ± 3.4 | 213.8 … 224.4 | 8 (8) | 220.5, 221.9, 221.6, 219.0, 224.4, 213.8, 223.0, 224.0 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 310.3 | 307.4 … 315.4 | 315.8 | 310.7 ± 4.1 | 304.7 … 316.0 | 8 (8) | 304.7, 315.4, 313.6, 307.7, 316.0, 311.1, 309.5, 307.4 |
| lokyr-b | 309.4 | 309.0 … 315.1 | 315.6 | 310.7 ± 3.5 | 306.2 … 315.8 | 7 (7) | 306.2, 309.4, 309.2, 315.8, 315.1, 310.3, 309.0 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 283.6 | 280.6 … 285.1 | 285.7 | 282.8 ± 2.7 | 278.3 … 286.1 | 8 (8) | 278.3, 283.5, 285.1, 284.4, 281.7, 286.1, 283.6, 279.6 |
| lokyr-b | 283.1 | 281.7 … 285.7 | 285.7 | 283.3 ± 1.7 | 281.0 … 285.7 | 8 (8) | 282.7, 285.7, 283.1, 283.6, 283.1, 281.0, 281.7, 285.7 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 331.5 | 328.3 … 333.2 | 334.6 | 331.1 ± 2.6 | 327.4 … 335.3 | 8 (8) | 329.2, 328.3, 332.1, 331.3, 333.2, 327.4, 335.3, 331.8 |
| lokyr-b | 330.3 | 327.6 … 331.5 | 332.3 | 330.1 ± 1.8 | 327.5 … 332.7 | 8 (8) | 329.5, 331.0, 331.5, 329.7, 327.6, 331.1, 327.5, 332.7 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 222.3 | 220.3 … 223.4 | 225.0 | 222.1 ± 2.4 | 217.7 … 225.9 | 8 (8) | 223.4, 220.3, 225.9, 221.7, 222.3, 223.2, 222.3, 217.7 |
| lokyr-b | 220.7 | 218.1 … 222.5 | 223.2 | 220.0 ± 3.4 | 212.9 … 223.3 | 8 (8) | 219.5, 220.8, 220.6, 218.1, 223.3, 212.9, 222.0, 222.9 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 18:19:45 | 4 | done | 1.56 → 1.67 | WindowServer 42 %, Code Helper (Renderer) 25 %, netext 25 % |
| `c1-r1-throughput-lokyr-b` | 18:19:52 | 4 | done | 1.67 → 1.78 | WindowServer 43 %, launchd 31 %, Code Helper (Renderer) 18 % |
| `c1-r2-throughput-lokyr-a` | 18:19:58 | 5 | done | 1.71 → 1.71 | WindowServer 43 %, wdavdaemon_unprivileged 24 %, Code Helper (Renderer) 20 % |
| `c1-r2-throughput-lokyr-b` | 18:20:05 | 4 | done | 1.74 → 1.76 | WindowServer 43 %, Code Helper (Renderer) 18 %, MenuBarAgent 18 % |
| `c1-r3-throughput-lokyr-a` | 18:20:12 | 4 | done | 1.76 → 1.94 | WindowServer 44 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
| `c1-r3-throughput-lokyr-b` | 18:20:18 | 4 | done | 1.94 → 2.02 | wdavdaemon_unprivileged 63 %, WindowServer 43 %, MenuBarAgent 18 % |
| `c1-r4-throughput-lokyr-a` | 18:20:24 | 1 | done | 1.94 → 1.94 | WindowServer 41 %, Code Helper (Renderer) 19 %, MenuBarAgent 17 % |
| `c1-r4-throughput-lokyr-b` | 18:20:27 | 1 | done | 1.94 → 1.94 | WindowServer 42 %, wdavdaemon_unprivileged 32 %, Code Helper (Renderer) 21 % |
| `c2-r1-throughput-lokyr-b` | 18:20:30 | 120 | failed | 1.86 → 1.36 | WindowServer 15 %, MenuBarAgent 15 % |
| `c2-r1-throughput-lokyr-a` | 18:22:32 | 4 | done | 1.57 → 1.69 | WindowServer 44 % |
| `c2-r2-throughput-lokyr-b` | 18:22:39 | 4 | done | 1.69 → 1.87 | WindowServer 45 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 22 % |
| `c2-r2-throughput-lokyr-a` | 18:22:45 | 5 | done | 1.87 → 2.28 | WindowServer 45 %, Code Helper (Renderer) 19 %, MenuBarAgent 18 % |
| `c2-r3-throughput-lokyr-b` | 18:22:52 | 4 | done | 2.18 → 2.00 | WindowServer 40 % |
| `c2-r3-throughput-lokyr-a` | 18:22:58 | 4 | done | 2.00 → 2.16 | WindowServer 39 %, BiomeAgent 17 %, MenuBarAgent 15 % |
| `c2-r4-throughput-lokyr-b` | 18:23:04 | 1 | done | 2.16 → 2.16 | WindowServer 34 %, BiomeAgent 15 %, MenuBarAgent 14 % |
| `c2-r4-throughput-lokyr-a` | 18:23:07 | 1 | done | 2.23 → 2.23 | WindowServer 40 %, netext 11 %, telemetryd_v2 10 % |
| `c3-r1-throughput-lokyr-a` | 18:23:10 | 4 | done | 2.23 → 2.21 | WindowServer 44 %, Code Helper (Renderer) 28 %, MenuBarAgent 17 % |
| `c3-r1-throughput-lokyr-b` | 18:23:16 | 4 | done | 2.11 → 2.11 | WindowServer 41 % |
| `c3-r2-throughput-lokyr-a` | 18:23:22 | 5 | done | 2.35 → 2.32 | WindowServer 45 %, MenuBarAgent 18 %, Code Helper (Renderer) 17 % |
| `c3-r2-throughput-lokyr-b` | 18:23:29 | 4 | done | 2.32 → 2.45 | WindowServer 44 % |
| `c3-r3-throughput-lokyr-a` | 18:23:36 | 4 | done | 2.45 → 2.66 | WindowServer 45 %, MenuBarAgent 10 % |
| `c3-r3-throughput-lokyr-b` | 18:23:42 | 4 | done | 2.44 → 2.44 | WindowServer 45 %, MenuBarAgent 14 % |
| `c3-r4-throughput-lokyr-a` | 18:23:48 | 1 | done | 2.41 → 2.41 | WindowServer 38 %, MenuBarAgent 18 %, Code Helper (Renderer) 17 % |
| `c3-r4-throughput-lokyr-b` | 18:23:51 | 1 | done | 2.29 → 2.29 | WindowServer 38 %, Code Helper (Renderer) 24 %, MenuBarAgent 18 % |
| `c4-r1-throughput-lokyr-b` | 18:23:54 | 4 | done | 2.29 → 2.27 | WindowServer 42 %, netext 22 % |
| `c4-r1-throughput-lokyr-a` | 18:24:00 | 4 | done | 2.27 → 2.49 | WindowServer 42 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
| `c4-r2-throughput-lokyr-b` | 18:24:07 | 5 | done | 2.29 → 2.51 | WindowServer 42 % |
| `c4-r2-throughput-lokyr-a` | 18:24:13 | 4 | done | 2.51 → 2.55 | WindowServer 41 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c4-r3-throughput-lokyr-b` | 18:24:20 | 4 | done | 2.55 → 2.74 | WindowServer 40 %, Code Helper (Renderer) 24 %, MenuBarAgent 17 % |
| `c4-r3-throughput-lokyr-a` | 18:24:26 | 4 | done | 2.74 → 3.72 | WindowServer 42 %, netext 26 %, Code Helper (Renderer) 24 % |
| `c4-r4-throughput-lokyr-b` | 18:24:32 | 1 | done | 3.50 → 3.50 | WindowServer 38 %, MenuBarAgent 14 %, Code Helper 13 % |
| `c4-r4-throughput-lokyr-a` | 18:24:35 | 1 | done | 3.50 → 3.30 | Code Helper (Renderer) 82 %, WindowServer 38 %, MenuBarAgent 14 % |
| `c5-r1-throughput-lokyr-a` | 18:24:38 | 4 | done | 3.30 → 3.36 | WindowServer 45 %, MenuBarAgent 12 % |
| `c5-r1-throughput-lokyr-b` | 18:24:44 | 4 | done | 3.36 → 3.33 | WindowServer 39 %, BiomeAgent 15 %, MenuBarAgent 13 % |
| `c5-r2-throughput-lokyr-a` | 18:24:50 | 5 | done | 3.33 → 3.30 | WindowServer 42 %, Code Helper (Renderer) 23 %, MenuBarAgent 18 % |
| `c5-r2-throughput-lokyr-b` | 18:24:57 | 5 | done | 3.12 → 3.11 | WindowServer 40 %, Code Helper (Renderer) 18 %, MenuBarAgent 18 % |
| `c5-r3-throughput-lokyr-a` | 18:25:04 | 4 | done | 3.11 → 3.10 | WindowServer 46 %, jetbrains-toolbox 25 %, Code Helper (Renderer) 20 % |
| `c5-r3-throughput-lokyr-b` | 18:25:10 | 4 | done | 3.10 → 3.17 | WindowServer 46 %, Code Helper (Renderer) 36 %, MenuBarAgent 16 % |
| `c5-r4-throughput-lokyr-a` | 18:25:16 | 1 | done | 3.17 → 3.00 | WindowServer 39 %, Code Helper (Renderer) 21 %, MenuBarAgent 18 % |
| `c5-r4-throughput-lokyr-b` | 18:25:19 | 1 | done | 3.00 → 3.00 | WindowServer 37 %, Code Helper (Renderer) 29 %, wdavdaemon_unprivileged 18 % |
| `c6-r1-throughput-lokyr-b` | 18:25:22 | 4 | done | 2.84 → 2.85 | WindowServer 41 %, launchd 29 %, netext 21 % |
| `c6-r1-throughput-lokyr-a` | 18:25:28 | 4 | done | 2.85 → 2.94 | WindowServer 40 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c6-r2-throughput-lokyr-b` | 18:25:35 | 5 | done | 2.94 → 3.03 | WindowServer 44 %, Code Helper (Renderer) 20 %, MenuBarAgent 19 % |
| `c6-r2-throughput-lokyr-a` | 18:25:41 | 4 | done | 3.03 → 2.86 | WindowServer 40 %, Code Helper (Renderer) 23 %, MenuBarAgent 18 % |
| `c6-r3-throughput-lokyr-b` | 18:25:48 | 4 | done | 2.71 → 2.74 | WindowServer 45 %, wdavdaemon_unprivileged 34 %, Code Helper (Renderer) 30 % |
| `c6-r3-throughput-lokyr-a` | 18:25:54 | 4 | done | 2.74 → 2.76 | WindowServer 42 %, Code Helper (Renderer) 23 %, netext 21 % |
| `c6-r4-throughput-lokyr-b` | 18:26:00 | 1 | done | 2.76 → 2.76 | Code Helper (Renderer) 101 %, WindowServer 38 %, MenuBarAgent 22 % |
| `c6-r4-throughput-lokyr-a` | 18:26:03 | 1 | done | 2.62 → 2.62 | WindowServer 34 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
| `c7-r1-throughput-lokyr-a` | 18:26:06 | 4 | done | 2.62 → 2.65 | WindowServer 44 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
| `c7-r1-throughput-lokyr-b` | 18:26:12 | 4 | done | 2.44 → 2.56 | WindowServer 44 %, Code Helper (Renderer) 24 %, MenuBarAgent 19 % |
| `c7-r2-throughput-lokyr-a` | 18:26:19 | 4 | done | 2.56 → 2.60 | Code Helper (Renderer) 74 %, WindowServer 41 %, MenuBarAgent 17 % |
| `c7-r2-throughput-lokyr-b` | 18:26:25 | 4 | done | 2.60 → 2.63 | WindowServer 44 %, MenuBarAgent 14 %, Code Helper 12 % |
| `c7-r3-throughput-lokyr-a` | 18:26:32 | 4 | done | 3.06 → 3.06 | WindowServer 44 %, MenuBarAgent 16 % |
| `c7-r3-throughput-lokyr-b` | 18:26:38 | 4 | done | 2.81 → 2.83 | WindowServer 45 %, MenuBarAgent 10 % |
| `c7-r4-throughput-lokyr-a` | 18:26:44 | 1 | done | 2.83 → 2.83 | WindowServer 38 %, wdavdaemon_unprivileged 24 %, MenuBarAgent 15 % |
| `c7-r4-throughput-lokyr-b` | 18:26:47 | 1 | done | 2.60 → 2.60 | WindowServer 40 %, MenuBarAgent 18 %, Code Helper (Renderer) 16 % |
| `c8-r1-throughput-lokyr-b` | 18:26:50 | 4 | done | 2.60 → 2.63 | duetexpertd 75 %, Code Helper (Renderer) 70 %, WindowServer 46 % |
| `c8-r1-throughput-lokyr-a` | 18:26:56 | 4 | done | 2.63 → 2.74 | WindowServer 46 % |
| `c8-r2-throughput-lokyr-b` | 18:27:02 | 4 | done | 2.60 → 2.71 | Code Helper (Renderer) 92 %, WindowServer 38 %, wdavdaemon_unprivileged 18 % |
| `c8-r2-throughput-lokyr-a` | 18:27:09 | 5 | done | 2.71 → 2.66 | WindowServer 42 %, MenuBarAgent 18 %, Code Helper (Renderer) 15 % |
| `c8-r3-throughput-lokyr-b` | 18:27:16 | 4 | done | 2.66 → 2.68 | Code Helper (Renderer) 58 %, WindowServer 44 %, Code Helper (Renderer) 28 % |
| `c8-r3-throughput-lokyr-a` | 18:27:22 | 4 | done | 2.55 → 2.55 | WindowServer 40 %, Code Helper (Renderer) 24 %, MenuBarAgent 17 % |
| `c8-r4-throughput-lokyr-b` | 18:27:28 | 1 | done | 2.42 → 2.42 | WindowServer 33 % |
| `c8-r4-throughput-lokyr-a` | 18:27:31 | 1 | done | 2.42 → 2.47 | WindowServer 37 %, Code Helper (Renderer) 23 %, BiomeAgent 17 % |

## Runs that measured nothing

- `c2-r1-throughput-lokyr-b`, failed: it exited of 1: ttybench-throughput: lokyr-b ran no payload within 120 s
