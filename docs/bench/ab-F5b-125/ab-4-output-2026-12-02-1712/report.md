# ttybench session ab-4-output-2026-12-02-1712

Measured from 2026-12-02 17:12 to 17:15 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.2 (202612010909) |
| lokyr-b | 1.6.2 (202612021602) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 310.0 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 304.3 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 310.3 | 304.6 | -5.7 (-1.8 %) | -14.3 … +3.1 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 282.7 | 277.0 | -5.7 (-2.0 %) | -22.1 … -2.7 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 324.9 | 322.8 | -2.1 (-0.7 %) | -57.2 … +151.6 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 220.8 | 217.3 | -3.5 (-1.6 %) | -26.4 … -0.3 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 310.0 | 304.3 | -5.7 (-1.8 %) | -14.2 … +3.2 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 282.5 | 276.8 | -5.7 (-2.0 %) | -22.0 … -2.7 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 324.6 | 322.6 | -2.0 (-0.6 %) | -57.1 … +151.5 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 219.1 | 215.8 | -3.3 (-1.5 %) | -25.9 … -0.2 | **worse** |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 310.3 | 306.8 … 318.8 | 317.8 | 311.5 ± 5.3 | 306.8 … 318.8 | 4 (4) | 306.8, 318.8, 308.6, 311.9 |
| lokyr-b | 304.6 | 301.3 … 313.4 | 312.3 | 305.9 ± 5.4 | 301.3 … 313.4 | 4 (4) | 313.4, 306.3, 301.3, 302.8 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 282.7 | 280.4 … 283.1 | 283.0 | 282.2 ± 1.2 | 280.4 … 283.1 | 4 (4) | 280.4, 283.1, 282.5, 282.9 |
| lokyr-b | 277.0 | 260.6 … 279.0 | 278.8 | 273.4 ± 8.6 | 260.6 … 279.0 | 4 (4) | 279.0, 277.7, 260.6, 276.3 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 324.9 | 171.2 … 330.5 | 330.2 | 287.9 ± 77.9 | 171.2 … 330.5 | 4 (4) | 320.7, 329.1, 171.2, 330.5 |
| lokyr-b | 322.8 | 267.7 … 327.0 | 326.4 | 310.1 ± 28.3 | 267.7 … 327.0 | 4 (4) | 322.8, 322.7, 267.7, 327.0 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 220.8 | 219.5 … 231.1 | 229.6 | 223.0 ± 5.4 | 219.5 … 231.1 | 4 (4) | 219.5, 220.4, 231.1, 221.1 |
| lokyr-b | 217.3 | 194.5 … 219.8 | 219.7 | 212.2 ± 12.0 | 194.5 … 219.8 | 4 (4) | 215.0, 219.5, 194.5, 219.8 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 310.0 | 306.5 … 318.6 | 317.5 | 311.3 ± 5.3 | 306.5 … 318.6 | 4 (4) | 306.5, 318.6, 308.4, 311.6 |
| lokyr-b | 304.3 | 301.1 … 313.2 | 312.1 | 305.7 ± 5.4 | 301.1 … 313.2 | 4 (4) | 313.2, 306.1, 301.1, 302.6 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 282.5 | 280.2 … 282.9 | 282.8 | 282.0 ± 1.2 | 280.2 … 282.9 | 4 (4) | 280.2, 282.9, 282.2, 282.7 |
| lokyr-b | 276.8 | 260.5 … 278.8 | 278.6 | 273.2 ± 8.6 | 260.5 … 278.8 | 4 (4) | 278.8, 277.5, 260.5, 276.1 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 324.6 | 171.1 … 330.2 | 329.9 | 287.6 ± 77.8 | 171.1 … 330.2 | 4 (4) | 320.5, 328.8, 171.1, 330.2 |
| lokyr-b | 322.6 | 267.5 … 326.7 | 326.1 | 309.9 ± 28.3 | 267.5 … 326.7 | 4 (4) | 322.7, 322.5, 267.5, 326.7 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 219.1 | 218.2 … 229.5 | 228.0 | 221.5 ± 5.4 | 218.2 … 229.5 | 4 (4) | 218.2, 218.7, 229.5, 219.6 |
| lokyr-b | 215.8 | 193.5 … 218.5 | 218.5 | 210.9 ± 11.8 | 193.5 … 218.5 | 4 (4) | 213.7, 218.0, 193.5, 218.5 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 17:12:56 | 4 | done | 2.03 → 2.19 | WindowServer 30 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 18 % |
| `c1-r1-throughput-lokyr-b` | 17:13:02 | 4 | done | 2.19 → 2.25 | WindowServer 46 %, Code Helper (Renderer) 22 %, wdavdaemon_unprivileged 21 % |
| `c1-r2-throughput-lokyr-a` | 17:13:08 | 5 | done | 2.25 → 2.47 | Google Chrome Helper (Aperitif Renderer) 39 %, WindowServer 32 %, Code Helper (Renderer) 24 % |
| `c1-r2-throughput-lokyr-b` | 17:13:15 | 5 | done | 2.60 → 2.63 | Code Helper (Renderer) 98 %, WindowServer 42 %, BiomeAgent 19 % |
| `c1-r3-throughput-lokyr-a` | 17:13:22 | 4 | done | 2.63 → 2.66 | WindowServer 31 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 24 % |
| `c1-r3-throughput-lokyr-b` | 17:13:28 | 4 | done | 2.66 → 2.76 | WindowServer 40 %, BiomeAgent 16 %, MenuBarAgent 12 % |
| `c1-r4-throughput-lokyr-a` | 17:13:34 | 1 | done | 2.62 → 2.62 | WindowServer 30 %, Code Helper (Renderer) 26 %, jetbrains-toolbox 20 % |
| `c1-r4-throughput-lokyr-b` | 17:13:38 | 1 | done | 2.62 → 2.89 | wdavdaemon_unprivileged 84 %, WindowServer 44 %, Code Helper (Renderer) 21 % |
| `c2-r1-throughput-lokyr-b` | 17:13:41 | 4 | done | 2.89 → 2.90 | WindowServer 47 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 18 % |
| `c2-r1-throughput-lokyr-a` | 17:13:48 | 4 | done | 2.90 → 2.83 | WindowServer 31 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 21 % |
| `c2-r2-throughput-lokyr-b` | 17:13:54 | 5 | done | 2.83 → 4.12 | Code Helper (Renderer) 100 %, WindowServer 43 %, wdavdaemon_unprivileged 22 % |
| `c2-r2-throughput-lokyr-a` | 17:14:01 | 5 | done | 4.59 → 4.63 | WindowServer 32 %, Code Helper (Renderer) 25 %, MenuBarAgent 16 % |
| `c2-r3-throughput-lokyr-b` | 17:14:07 | 4 | done | 4.63 → 4.82 | WindowServer 42 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
| `c2-r3-throughput-lokyr-a` | 17:14:13 | 4 | done | 4.82 → 4.51 | WindowServer 29 %, Code Helper (Renderer) 24 %, MenuBarAgent 17 % |
| `c2-r4-throughput-lokyr-b` | 17:14:20 | 1 | done | 4.31 → 4.31 | WindowServer 42 %, Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 19 % |
| `c2-r4-throughput-lokyr-a` | 17:14:23 | 1 | done | 4.31 → 4.12 | WindowServer 30 %, BiomeAgent 15 %, netext 12 % |
| `c3-r1-throughput-lokyr-a` | 17:14:26 | 4 | done | 4.12 → 4.03 | WindowServer 27 %, MenuBarAgent 16 %, Code Helper (Renderer) 16 % |
| `c3-r1-throughput-lokyr-b` | 17:14:33 | 4 | done | 4.03 → 4.11 | WindowServer 42 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 18 % |
| `c3-r2-throughput-lokyr-a` | 17:14:39 | 5 | done | 3.94 → 3.94 | WindowServer 30 %, MenuBarAgent 18 %, Code Helper (Renderer) 18 % |
| `c3-r2-throughput-lokyr-b` | 17:14:46 | 5 | done | 3.87 → 4.04 | epsext 50 %, WindowServer 48 %, wdavdaemon_unprivileged 48 % |
| `c3-r3-throughput-lokyr-a` | 17:14:53 | 7 | done | 4.04 → 4.92 | epsext 60 %, wdavdaemon 28 %, WindowServer 27 % |
| `c3-r3-throughput-lokyr-b` | 17:15:02 | 5 | done | 4.92 → 4.77 | WindowServer 47 %, Storage 39 %, Code Helper (Renderer) 23 % |
| `c3-r4-throughput-lokyr-a` | 17:15:09 | 1 | done | 4.77 → 4.54 | Code Helper (Renderer) 99 %, WindowServer 29 %, wdavdaemon_unprivileged 19 % |
| `c3-r4-throughput-lokyr-b` | 17:15:12 | 2 | done | 4.54 → 4.54 | jetbrains-toolbox 157 %, WindowServer 42 %, wdavdaemon_enterprise 16 % |
| `c4-r1-throughput-lokyr-b` | 17:15:16 | 4 | done | 4.50 → 4.62 | WindowServer 44 %, netext 35 %, Code Helper (Renderer) 24 % |
| `c4-r1-throughput-lokyr-a` | 17:15:22 | 4 | done | 4.62 → 4.57 | WindowServer 26 %, BiomeAgent 14 %, Code Helper (Renderer) 12 % |
| `c4-r2-throughput-lokyr-b` | 17:15:28 | 5 | done | 4.57 → 4.52 | WindowServer 41 %, Code Helper (Renderer) 22 %, BiomeAgent 14 % |
| `c4-r2-throughput-lokyr-a` | 17:15:35 | 5 | done | 4.24 → 4.14 | Code Helper (Renderer) 87 %, netext 45 %, Google Chrome Helper (Aperitif Renderer) 34 % |
| `c4-r3-throughput-lokyr-b` | 17:15:42 | 4 | done | 4.14 → 4.13 | WindowServer 45 %, Code Helper (Renderer) 18 %, netext 16 % |
| `c4-r3-throughput-lokyr-a` | 17:15:48 | 4 | done | 4.13 → 4.52 | Google Chrome Helper (Aperitif Renderer) 69 %, Code Helper (Renderer) 50 %, WindowServer 32 % |
| `c4-r4-throughput-lokyr-b` | 17:15:54 | 1 | done | 4.52 → 4.64 | WindowServer 41 %, BiomeAgent 20 %, wdavdaemon 16 % |
| `c4-r4-throughput-lokyr-a` | 17:15:57 | 1 | done | 4.64 → 4.64 | WindowServer 29 %, BiomeAgent 18 %, wdavdaemon 12 % |
