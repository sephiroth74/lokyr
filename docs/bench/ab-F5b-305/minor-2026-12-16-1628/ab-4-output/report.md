# ttybench session ab-4-output

Measured from 2026-12-16 16:54 to 16:56 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.1 (202612121604) |
| lokyr-b | 1.8.1 (202612161419) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 326.5 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 325.7 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 326.7 | 325.9 | -0.8 (-0.3 %) | -16.4 … +14.7 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 286.2 | 282.3 | -3.9 (-1.4 %) | -8.9 … +1.1 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 329.4 | 323.2 | -6.2 (-1.9 %) | -12.6 … +0.1 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 220.5 | 219.0 | -1.5 (-0.7 %) | -3.9 … +1.0 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 326.5 | 325.7 | -0.8 (-0.3 %) | -16.4 … +14.7 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 286.0 | 282.1 | -3.9 (-1.4 %) | -8.9 … +1.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 329.2 | 323.0 | -6.2 (-1.9 %) | -12.6 … +0.2 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 219.7 | 218.1 | -1.6 (-0.7 %) | -3.9 … +0.8 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 326.7 | 324.8 … 328.6 | 328.4 | 326.7 ± 2.7 | 324.8 … 328.6 | 2 (2) | 328.6, 324.8 |
| lokyr-b | 325.9 | 312.2 … 339.5 | 338.2 | 325.9 ± 19.3 | 312.2 … 339.5 | 2 (2) | 339.5, 312.2 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 286.2 | 281.8 … 290.6 | 290.1 | 286.2 ± 6.2 | 281.8 … 290.6 | 2 (2) | 290.6, 281.8 |
| lokyr-b | 282.3 | 281.7 … 282.9 | 282.8 | 282.3 ± 0.9 | 281.7 … 282.9 | 2 (2) | 282.9, 281.7 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 329.4 | 326.3 … 332.5 | 332.2 | 329.4 ± 4.4 | 326.3 … 332.5 | 2 (2) | 326.3, 332.5 |
| lokyr-b | 323.2 | 319.9 … 326.5 | 326.1 | 323.2 ± 4.6 | 319.9 … 326.5 | 2 (2) | 326.5, 319.9 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 220.5 | 219.8 … 221.1 | 221.1 | 220.5 ± 1.0 | 219.8 … 221.1 | 2 (2) | 221.1, 219.8 |
| lokyr-b | 219.0 | 217.3 … 220.7 | 220.6 | 219.0 ± 2.4 | 217.3 … 220.7 | 2 (2) | 217.3, 220.7 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 326.5 | 324.6 … 328.4 | 328.2 | 326.5 ± 2.7 | 324.6 … 328.4 | 2 (2) | 328.4, 324.6 |
| lokyr-b | 325.7 | 312.0 … 339.3 | 337.9 | 325.7 ± 19.3 | 312.0 … 339.3 | 2 (2) | 339.3, 312.0 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 286.0 | 281.7 … 290.4 | 290.0 | 286.0 ± 6.2 | 281.7 … 290.4 | 2 (2) | 290.4, 281.7 |
| lokyr-b | 282.1 | 281.5 … 282.7 | 282.7 | 282.1 ± 0.8 | 281.5 … 282.7 | 2 (2) | 282.7, 281.5 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 329.2 | 326.2 … 332.3 | 332.0 | 329.2 ± 4.4 | 326.2 … 332.3 | 2 (2) | 326.2, 332.3 |
| lokyr-b | 323.0 | 319.8 … 326.3 | 326.0 | 323.0 ± 4.6 | 319.8 … 326.3 | 2 (2) | 326.3, 319.8 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 219.7 | 219.1 … 220.3 | 220.3 | 219.7 ± 0.9 | 219.1 … 220.3 | 2 (2) | 220.3, 219.1 |
| lokyr-b | 218.1 | 216.4 … 219.9 | 219.7 | 218.1 ± 2.5 | 216.4 … 219.9 | 2 (2) | 216.4, 219.9 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 16:54:40 | 5 | done | 1.32 → 1.37 | WindowServer 27 %, wdavdaemon_unprivileged 16 %, BiomeAgent 15 % |
| `c1-r1-throughput-lokyr-b` | 16:54:47 | 4 | done | 1.37 → 1.58 | WindowServer 23 % |
| `c1-r2-throughput-lokyr-a` | 16:54:53 | 5 | done | 1.62 → 1.81 | WindowServer 28 %, wdavdaemon_unprivileged 18 %, BiomeAgent 17 % |
| `c1-r2-throughput-lokyr-b` | 16:55:00 | 5 | done | 1.81 → 1.90 | WindowServer 54 %, BiomeAgent 15 % |
| `c1-r3-throughput-lokyr-a` | 16:55:07 | 5 | done | 1.90 → 1.91 | WindowServer 50 %, BiomeAgent 15 %, wdavdaemon_unprivileged 15 % |
| `c1-r3-throughput-lokyr-b` | 16:55:13 | 4 | done | 1.84 → 2.01 | WindowServer 57 %, claude 43 %, BiomeAgent 15 % |
| `c1-r4-throughput-lokyr-a` | 16:55:20 | 1 | done | 2.01 → 2.01 | WindowServer 45 %, wdavdaemon_unprivileged 17 %, BiomeAgent 15 % |
| `c1-r4-throughput-lokyr-b` | 16:55:23 | 1 | done | 2.17 → 2.17 | WindowServer 46 %, wdavdaemon_unprivileged 15 %, BiomeAgent 13 % |
| `c2-r1-throughput-lokyr-b` | 16:55:26 | 4 | done | 2.17 → 2.32 | WindowServer 56 %, wdavdaemon_unprivileged 13 % |
| `c2-r1-throughput-lokyr-a` | 16:55:32 | 4 | done | 2.21 → 2.21 | WindowServer 64 % |
| `c2-r2-throughput-lokyr-b` | 16:55:38 | 5 | done | 2.11 → 2.42 | WindowServer 63 %, wdavdaemon_unprivileged 22 %, BiomeAgent 15 % |
| `c2-r2-throughput-lokyr-a` | 16:55:45 | 5 | done | 2.42 → 2.55 | WindowServer 55 %, wdavdaemon_unprivileged 14 %, BiomeAgent 13 % |
| `c2-r3-throughput-lokyr-b` | 16:55:52 | 5 | done | 2.55 → 2.67 | WindowServer 49 %, wdavdaemon_unprivileged 18 %, BiomeAgent 14 % |
| `c2-r3-throughput-lokyr-a` | 16:55:59 | 4 | done | 2.53 → 2.81 | WindowServer 60 % |
| `c2-r4-throughput-lokyr-b` | 16:56:05 | 1 | done | 2.81 → 2.81 | WindowServer 49 %, wdavdaemon_unprivileged 18 %, BiomeAgent 16 % |
| `c2-r4-throughput-lokyr-a` | 16:56:08 | 1 | done | 2.74 → 2.74 | WindowServer 49 %, wdavdaemon_enterprise 12 % |
