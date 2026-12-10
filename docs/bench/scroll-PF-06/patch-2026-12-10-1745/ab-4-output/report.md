# ttybench session ab-4-output

Measured from 2026-12-10 17:57 to 17:58 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612101450) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 317.1 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 309.8 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 317.3 | 310.0 | -7.3 (-2.3 %) | -12.1 … -2.5 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 282.3 | 283.0 | +0.7 (+0.2 %) | -2.6 … +3.9 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 330.4 | 333.1 | +2.7 (+0.8 %) | +1.7 … +3.8 | better |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 221.2 | 219.2 | -1.9 (-0.9 %) | -6.2 … +2.3 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 317.1 | 309.8 | -7.3 (-2.3 %) | -12.1 … -2.5 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 282.2 | 282.9 | +0.7 (+0.2 %) | -2.6 … +3.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 330.2 | 332.9 | +2.7 (+0.8 %) | +1.7 … +3.8 | better |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 220.2 | 218.3 | -1.9 (-0.9 %) | -6.2 … +2.5 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.3 | 315.6 … 318.9 | 318.8 | 317.3 ± 2.4 | 315.6 … 318.9 | 2 (2) | 318.9, 315.6 |
| lokyr-b | 310.0 | 306.8 … 313.1 | 312.8 | 310.0 ± 4.4 | 306.8 … 313.1 | 2 (2) | 313.1, 306.8 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 282.3 | 279.7 … 284.9 | 284.6 | 282.3 ± 3.6 | 279.7 … 284.9 | 2 (2) | 279.7, 284.9 |
| lokyr-b | 283.0 | 282.3 … 283.7 | 283.6 | 283.0 ± 1.0 | 282.3 … 283.7 | 2 (2) | 283.7, 282.3 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 330.4 | 329.5 … 331.2 | 331.1 | 330.4 ± 1.2 | 329.5 … 331.2 | 2 (2) | 329.5, 331.2 |
| lokyr-b | 333.1 | 332.9 … 333.3 | 333.3 | 333.1 ± 0.3 | 332.9 … 333.3 | 2 (2) | 333.3, 332.9 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 221.2 | 221.0 … 221.4 | 221.4 | 221.2 ± 0.3 | 221.0 … 221.4 | 2 (2) | 221.4, 221.0 |
| lokyr-b | 219.2 | 215.2 … 223.3 | 222.9 | 219.2 ± 5.8 | 215.2 … 223.3 | 2 (2) | 223.3, 215.2 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.1 | 315.5 … 318.8 | 318.6 | 317.1 ± 2.3 | 315.5 … 318.8 | 2 (2) | 318.8, 315.5 |
| lokyr-b | 309.8 | 306.7 … 313.0 | 312.7 | 309.8 ± 4.4 | 306.7 … 313.0 | 2 (2) | 313.0, 306.7 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 282.2 | 279.6 … 284.7 | 284.5 | 282.2 ± 3.6 | 279.6 … 284.7 | 2 (2) | 279.6, 284.7 |
| lokyr-b | 282.9 | 282.2 … 283.5 | 283.5 | 282.9 ± 1.0 | 282.2 … 283.5 | 2 (2) | 283.5, 282.2 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 330.2 | 329.4 … 331.0 | 331.0 | 330.2 ± 1.2 | 329.4 … 331.0 | 2 (2) | 329.4, 331.0 |
| lokyr-b | 332.9 | 332.7 … 333.2 | 333.2 | 332.9 ± 0.3 | 332.7 … 333.2 | 2 (2) | 333.2, 332.7 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 220.2 | 219.9 … 220.4 | 220.4 | 220.2 ± 0.3 | 219.9 … 220.4 | 2 (2) | 220.4, 219.9 |
| lokyr-b | 218.3 | 214.2 … 222.4 | 222.0 | 218.3 ± 5.8 | 214.2 … 222.4 | 2 (2) | 222.4, 214.2 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 17:57:03 | 5 | done | 1.36 → 2.05 | WindowServer 43 %, MenuBarAgent 14 %, Code Helper (Renderer) 12 % |
| `c1-r1-throughput-lokyr-b` | 17:57:10 | 4 | done | 1.96 → 1.97 | WindowServer 41 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-throughput-lokyr-a` | 17:57:16 | 5 | done | 1.97 → 2.13 | WindowServer 45 %, MenuBarAgent 15 %, Code Helper (Renderer) 12 % |
| `c1-r2-throughput-lokyr-b` | 17:57:23 | 5 | done | 2.13 → 2.28 | WindowServer 40 %, netext 26 %, BiomeAgent 18 % |
| `c1-r3-throughput-lokyr-a` | 17:57:30 | 5 | done | 2.42 → 2.46 | WindowServer 42 %, Code Helper (Renderer) 23 %, netext 19 % |
| `c1-r3-throughput-lokyr-b` | 17:57:37 | 4 | done | 2.46 → 2.59 | WindowServer 42 %, Code Helper (Renderer) 24 %, MenuBarAgent 17 % |
| `c1-r4-throughput-lokyr-a` | 17:57:43 | 1 | done | 2.59 → 2.59 | WindowServer 39 %, Code Helper (Renderer) 26 %, MenuBarAgent 17 % |
| `c1-r4-throughput-lokyr-b` | 17:57:46 | 1 | done | 2.46 → 2.46 | WindowServer 38 %, Code Helper (Renderer) 23 %, MenuBarAgent 19 % |
| `c2-r1-throughput-lokyr-b` | 17:57:49 | 4 | done | 2.46 → 2.50 | WindowServer 45 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 20 % |
| `c2-r1-throughput-lokyr-a` | 17:57:55 | 4 | done | 2.38 → 2.43 | WindowServer 39 % |
| `c2-r2-throughput-lokyr-b` | 17:58:01 | 4 | done | 2.43 → 2.40 | WindowServer 44 %, MenuBarAgent 13 % |
| `c2-r2-throughput-lokyr-a` | 17:58:08 | 4 | done | 2.40 → 2.52 | WindowServer 43 %, MenuBarAgent 15 %, Code Helper (Renderer) 12 % |
| `c2-r3-throughput-lokyr-b` | 17:58:14 | 4 | done | 2.32 → 2.32 | WindowServer 44 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 13 % |
| `c2-r3-throughput-lokyr-a` | 17:58:21 | 4 | done | 2.22 → 2.36 | WindowServer 42 %, MenuBarAgent 19 %, Code Helper (Renderer) 18 % |
| `c2-r4-throughput-lokyr-b` | 17:58:27 | 3 | done | 2.36 → 2.49 | WindowServer 37 %, MenuBarAgent 14 %, Code Helper (Renderer) 14 % |
| `c2-r4-throughput-lokyr-a` | 17:58:32 | 4 | done | 2.49 → 2.61 | WindowServer 37 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
