# ttybench session ab-4-output-2026-12-04-1639

Measured from 2026-12-04 16:39 to 16:42 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.0 (202612022108) |
| lokyr-b | 1.7.0 (202612041340) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 286.8 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 292.2 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 286.9 | 292.3 | +5.3 (+1.9 %) | -1.7 … +10.0 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 257.5 | 258.9 | +1.4 (+0.6 %) | -2.4 … +6.9 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 297.7 | 297.7 | -0.0 (-0.0 %) | -4.5 … +3.5 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 208.0 | 208.2 | +0.2 (+0.1 %) | -2.5 … +5.7 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 286.8 | 292.2 | +5.3 (+1.9 %) | -1.7 … +10.0 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 257.4 | 258.8 | +1.4 (+0.6 %) | -2.4 … +6.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 297.6 | 297.6 | -0.0 (-0.0 %) | -4.5 … +3.6 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 207.3 | 207.4 | +0.2 (+0.1 %) | -2.5 … +6.0 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 286.9 | 283.7 … 293.9 | 292.9 | 287.9 ± 4.3 | 283.7 … 293.9 | 4 (4) | 286.5, 287.3, 293.9, 283.7 |
| lokyr-b | 292.3 | 289.8 … 296.1 | 295.7 | 292.6 ± 2.8 | 289.8 … 296.1 | 4 (4) | 289.8, 296.1, 293.7, 290.9 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 257.5 | 251.9 … 261.3 | 260.7 | 257.0 ± 3.9 | 251.9 … 261.3 | 4 (4) | 257.5, 251.9, 257.5, 261.3 |
| lokyr-b | 258.9 | 258.1 … 259.5 | 259.5 | 258.9 ± 0.8 | 258.1 … 259.5 | 4 (4) | 259.5, 258.3, 259.5, 258.1 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 297.7 | 294.3 … 301.2 | 300.8 | 297.7 ± 3.0 | 294.3 … 301.2 | 4 (4) | 296.6, 294.3, 298.8, 301.2 |
| lokyr-b | 297.7 | 294.7 … 299.3 | 299.2 | 297.3 ± 2.1 | 294.7 … 299.3 | 4 (4) | 294.7, 296.7, 299.3, 298.6 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 208.0 | 202.6 … 209.8 | 209.7 | 207.1 ± 3.3 | 202.6 … 209.8 | 4 (4) | 202.6, 206.5, 209.8, 209.5 |
| lokyr-b | 208.2 | 206.8 … 210.3 | 210.1 | 208.3 ± 1.6 | 206.8 … 210.3 | 4 (4) | 208.9, 206.8, 207.4, 210.3 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 286.8 | 283.6 … 293.8 | 292.8 | 287.8 ± 4.3 | 283.6 … 293.8 | 4 (4) | 286.4, 287.2, 293.8, 283.6 |
| lokyr-b | 292.2 | 289.7 … 296.0 | 295.6 | 292.5 ± 2.8 | 289.7 … 296.0 | 4 (4) | 289.7, 296.0, 293.6, 290.8 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 257.4 | 251.8 … 261.2 | 260.7 | 257.0 ± 3.9 | 251.8 … 261.2 | 4 (4) | 257.4, 251.8, 257.4, 261.2 |
| lokyr-b | 258.8 | 258.0 … 259.5 | 259.5 | 258.8 ± 0.8 | 258.0 … 259.5 | 4 (4) | 259.5, 258.2, 259.5, 258.0 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 297.6 | 294.2 … 301.1 | 300.7 | 297.6 ± 3.0 | 294.2 … 301.1 | 4 (4) | 296.5, 294.2, 298.7, 301.1 |
| lokyr-b | 297.6 | 294.6 … 299.2 | 299.1 | 297.2 ± 2.1 | 294.6 … 299.2 | 4 (4) | 294.6, 296.6, 299.2, 298.5 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 207.3 | 201.6 … 209.1 | 209.0 | 206.3 ± 3.5 | 201.6 … 209.1 | 4 (4) | 201.6, 205.8, 209.1, 208.7 |
| lokyr-b | 207.4 | 206.1 … 209.7 | 209.4 | 207.6 ± 1.6 | 206.1 … 209.7 | 4 (4) | 208.2, 206.1, 206.7, 209.7 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 16:39:34 | 4 | done | 2.29 → 2.29 | studio 64 %, WindowServer 38 %, netext 22 % |
| `c1-r1-throughput-lokyr-b` | 16:39:41 | 4 | done | 2.26 → 2.32 | studio 53 %, WindowServer 47 %, MenuBarAgent 16 % |
| `c1-r2-throughput-lokyr-a` | 16:39:47 | 5 | done | 2.32 → 3.10 | studio 61 %, WindowServer 45 %, launchd 34 % |
| `c1-r2-throughput-lokyr-b` | 16:39:54 | 5 | done | 2.93 → 7.02 | studio 66 %, WindowServer 47 % |
| `c1-r3-throughput-lokyr-a` | 16:40:01 | 4 | done | 7.02 → 6.70 | studio 60 %, WindowServer 48 %, MenuBarAgent 16 % |
| `c1-r3-throughput-lokyr-b` | 16:40:07 | 4 | done | 6.70 → 6.40 | studio 64 %, WindowServer 42 %, BiomeAgent 19 % |
| `c1-r4-throughput-lokyr-a` | 16:40:14 | 1 | done | 6.40 → 5.97 | studio 56 %, WindowServer 48 %, BambuStudio 20 % |
| `c1-r4-throughput-lokyr-b` | 16:40:17 | 1 | done | 5.97 → 5.97 | studio 55 %, WindowServer 40 %, BambuStudio 20 % |
| `c2-r1-throughput-lokyr-b` | 16:40:20 | 4 | done | 5.81 → 5.50 | studio 61 %, WindowServer 41 %, wdavdaemon_unprivileged 24 % |
| `c2-r1-throughput-lokyr-a` | 16:40:27 | 4 | done | 5.50 → 5.30 | studio 60 %, WindowServer 41 % |
| `c2-r2-throughput-lokyr-b` | 16:40:33 | 5 | done | 5.30 → 4.88 | studio 61 %, WindowServer 48 %, MenuBarAgent 16 % |
| `c2-r2-throughput-lokyr-a` | 16:40:40 | 5 | done | 4.57 → 4.68 | Code Helper (Renderer) 87 %, studio 64 %, WindowServer 41 % |
| `c2-r3-throughput-lokyr-b` | 16:40:47 | 4 | done | 4.68 → 4.47 | studio 55 %, WindowServer 40 %, epsext 21 % |
| `c2-r3-throughput-lokyr-a` | 16:40:54 | 4 | done | 4.47 → 4.59 | studio 62 %, WindowServer 46 %, BiomeAgent 18 % |
| `c2-r4-throughput-lokyr-b` | 16:41:00 | 1 | done | 6.06 → 6.06 | studio 51 %, WindowServer 44 %, MenuBarAgent 19 % |
| `c2-r4-throughput-lokyr-a` | 16:41:03 | 1 | done | 6.06 → 6.22 | studio 51 %, WindowServer 38 %, BiomeAgent 20 % |
| `c3-r1-throughput-lokyr-a` | 16:41:07 | 4 | done | 6.22 → 6.04 | studio 57 %, WindowServer 44 %, wdavdaemon_unprivileged 20 % |
| `c3-r1-throughput-lokyr-b` | 16:41:13 | 4 | done | 6.04 → 5.72 | studio 62 %, WindowServer 38 % |
| `c3-r2-throughput-lokyr-a` | 16:41:19 | 5 | done | 5.34 → 5.23 | studio 64 %, WindowServer 40 %, BiomeAgent 18 % |
| `c3-r2-throughput-lokyr-b` | 16:41:26 | 5 | done | 5.23 → 5.05 | studio 66 %, WindowServer 43 %, BiomeAgent 19 % |
| `c3-r3-throughput-lokyr-a` | 16:41:33 | 4 | done | 5.05 → 4.97 | Code Helper (Renderer) 93 %, studio 57 %, WindowServer 40 % |
| `c3-r3-throughput-lokyr-b` | 16:41:40 | 4 | done | 4.73 → 4.73 | studio 64 %, WindowServer 48 %, MenuBarAgent 16 % |
| `c3-r4-throughput-lokyr-a` | 16:41:46 | 1 | done | 4.35 → 4.35 | studio 51 %, WindowServer 41 %, BiomeAgent 21 % |
| `c3-r4-throughput-lokyr-b` | 16:41:49 | 1 | done | 4.08 → 4.08 | studio 50 %, WindowServer 40 %, BambuStudio 16 % |
| `c4-r1-throughput-lokyr-b` | 16:41:53 | 4 | done | 4.08 → 4.00 | studio 59 %, WindowServer 46 %, MenuBarAgent 17 % |
| `c4-r1-throughput-lokyr-a` | 16:41:59 | 5 | done | 4.00 → 4.32 | studio 58 %, WindowServer 44 %, MenuBarAgent 12 % |
| `c4-r2-throughput-lokyr-b` | 16:42:06 | 5 | done | 4.37 → 4.26 | Code Helper (Renderer) 96 %, studio 58 %, WindowServer 43 % |
| `c4-r2-throughput-lokyr-a` | 16:42:12 | 5 | done | 4.26 → 5.52 | studio 62 %, WindowServer 48 %, MenuBarAgent 16 % |
| `c4-r3-throughput-lokyr-b` | 16:42:19 | 4 | done | 5.24 → 5.24 | studio 53 %, wdavdaemon_unprivileged 39 %, WindowServer 35 % |
| `c4-r3-throughput-lokyr-a` | 16:42:26 | 4 | done | 4.98 → 4.74 | studio 50 %, WindowServer 48 %, wdavdaemon_unprivileged 21 % |
| `c4-r4-throughput-lokyr-b` | 16:42:32 | 1 | done | 4.74 → 4.74 | studio 53 %, WindowServer 38 %, BiomeAgent 19 % |
| `c4-r4-throughput-lokyr-a` | 16:42:35 | 1 | done | 4.44 → 4.44 | studio 55 %, WindowServer 44 %, MenuBarAgent 20 % |
