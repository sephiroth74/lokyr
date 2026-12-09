# ttybench session ab-4-output

Measured from 2026-12-09 18:52 to 18:53 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612042241) |
| lokyr-b | 1.7.1 (202612091320) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 308.2 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 304.3 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 308.3 | 304.4 | -3.9 (-1.3 %) | -6.2 … -1.7 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 270.5 | 272.2 | +1.6 (+0.6 %) | +0.2 … +3.0 | better |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 317.7 | 314.6 | -3.1 (-1.0 %) | -6.3 … -0.0 | **worse** |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 213.8 | 210.3 | -3.5 (-1.6 %) | -8.2 … +1.2 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 308.2 | 304.3 | -3.9 (-1.3 %) | -6.2 … -1.7 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 270.4 | 272.1 | +1.6 (+0.6 %) | +0.2 … +3.0 | better |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 317.6 | 314.5 | -3.1 (-1.0 %) | -6.2 … -0.0 | **worse** |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 213.0 | 209.5 | -3.4 (-1.6 %) | -7.9 … +1.0 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 308.3 | 308.2 … 308.5 | 308.4 | 308.3 ± 0.2 | 308.2 … 308.5 | 2 (2) | 308.2, 308.5 |
| lokyr-b | 304.4 | 302.3 … 306.5 | 306.3 | 304.4 ± 3.0 | 302.3 … 306.5 | 2 (2) | 306.5, 302.3 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 270.5 | 269.3 … 271.8 | 271.6 | 270.5 ± 1.7 | 269.3 … 271.8 | 2 (2) | 269.3, 271.8 |
| lokyr-b | 272.2 | 272.0 … 272.3 | 272.3 | 272.2 ± 0.2 | 272.0 … 272.3 | 2 (2) | 272.0, 272.3 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.7 | 314.9 … 320.5 | 320.3 | 317.7 ± 4.0 | 314.9 … 320.5 | 2 (2) | 320.5, 314.9 |
| lokyr-b | 314.6 | 314.3 … 314.9 | 314.9 | 314.6 ± 0.4 | 314.3 … 314.9 | 2 (2) | 314.9, 314.3 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 213.8 | 211.1 … 216.5 | 216.2 | 213.8 ± 3.8 | 211.1 … 216.5 | 2 (2) | 211.1, 216.5 |
| lokyr-b | 210.3 | 208.3 … 212.3 | 212.1 | 210.3 ± 2.8 | 208.3 … 212.3 | 2 (2) | 208.3, 212.3 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 308.2 | 308.1 … 308.4 | 308.3 | 308.2 ± 0.2 | 308.1 … 308.4 | 2 (2) | 308.1, 308.4 |
| lokyr-b | 304.3 | 302.2 … 306.4 | 306.2 | 304.3 ± 3.0 | 302.2 … 306.4 | 2 (2) | 306.4, 302.2 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 270.4 | 269.2 … 271.7 | 271.5 | 270.4 ± 1.7 | 269.2 … 271.7 | 2 (2) | 269.2, 271.7 |
| lokyr-b | 272.1 | 271.9 … 272.2 | 272.2 | 272.1 ± 0.3 | 271.9 … 272.2 | 2 (2) | 271.9, 272.2 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.6 | 314.8 … 320.4 | 320.1 | 317.6 ± 4.0 | 314.8 … 320.4 | 2 (2) | 320.4, 314.8 |
| lokyr-b | 314.5 | 314.2 … 314.8 | 314.7 | 314.5 ± 0.4 | 314.2 … 314.8 | 2 (2) | 314.8, 314.2 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 213.0 | 210.4 … 215.6 | 215.3 | 213.0 ± 3.7 | 210.4 … 215.6 | 2 (2) | 210.4, 215.6 |
| lokyr-b | 209.5 | 207.6 … 211.4 | 211.2 | 209.5 ± 2.7 | 207.6 … 211.4 | 2 (2) | 207.6, 211.4 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 18:52:26 | 5 | done | 2.13 → 2.12 | mds 47 %, WindowServer 40 %, BiomeAgent 18 % |
| `c1-r1-throughput-lokyr-b` | 18:52:33 | 4 | done | 2.12 → 2.27 | WindowServer 40 %, mds 36 %, BiomeAgent 18 % |
| `c1-r2-throughput-lokyr-a` | 18:52:39 | 5 | done | 2.73 → 2.83 | WindowServer 42 %, mds 32 %, BiomeAgent 20 % |
| `c1-r2-throughput-lokyr-b` | 18:52:46 | 5 | done | 2.83 → 2.85 | Google Chrome Helper (Aperitif Renderer) 54 %, WindowServer 52 %, mds 47 % |
| `c1-r3-throughput-lokyr-a` | 18:52:53 | 5 | done | 2.85 → 2.70 | WindowServer 44 %, BiomeAgent 20 %, wdavdaemon_unprivileged 18 % |
| `c1-r3-throughput-lokyr-b` | 18:53:00 | 4 | done | 2.48 → 2.68 | duetexpertd 81 %, WindowServer 48 %, mds 39 % |
| `c1-r4-throughput-lokyr-a` | 18:53:06 | 1 | done | 2.68 → 2.68 | mds 43 %, WindowServer 40 %, BiomeAgent 24 % |
| `c1-r4-throughput-lokyr-b` | 18:53:09 | 1 | done | 2.71 → 2.71 | mds 42 %, WindowServer 34 %, wdavdaemon_unprivileged 20 % |
| `c2-r1-throughput-lokyr-b` | 18:53:12 | 4 | done | 2.71 → 2.73 | WindowServer 43 %, mds 31 %, wdavdaemon_unprivileged 17 % |
| `c2-r1-throughput-lokyr-a` | 18:53:19 | 4 | done | 2.91 → 2.91 | WindowServer 40 %, mds 35 %, wdavdaemon_unprivileged 24 % |
| `c2-r2-throughput-lokyr-b` | 18:53:25 | 5 | done | 3.16 → 3.15 | WindowServer 45 %, mds 42 % |
| `c2-r2-throughput-lokyr-a` | 18:53:32 | 5 | done | 3.15 → 3.21 | mds 49 %, WindowServer 46 %, wdavdaemon_unprivileged 23 % |
| `c2-r3-throughput-lokyr-b` | 18:53:38 | 4 | done | 3.21 → 3.36 | mds 48 %, WindowServer 45 %, MenuBarAgent 14 % |
| `c2-r3-throughput-lokyr-a` | 18:53:44 | 4 | done | 3.41 → 3.41 | WindowServer 46 %, MenuBarAgent 13 % |
| `c2-r4-throughput-lokyr-b` | 18:53:51 | 1 | done | 3.38 → 3.38 | WindowServer 39 %, BiomeAgent 20 %, wdavdaemon_unprivileged 16 % |
| `c2-r4-throughput-lokyr-a` | 18:53:54 | 1 | done | 3.19 → 3.19 | WindowServer 43 %, mds 28 % |
