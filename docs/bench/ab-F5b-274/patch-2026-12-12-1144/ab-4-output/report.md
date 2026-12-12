# ttybench session ab-4-output

Measured from 2026-12-12 11:53 to 11:55 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612120931) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 296.6 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 304.6 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 296.7 | 304.7 | +8.0 (+2.7 %) | -3.9 … +20.0 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 270.1 | 277.3 | +7.3 (+2.7 %) | +4.1 … +10.4 | better |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 317.5 | 322.6 | +5.0 (+1.6 %) | -0.9 … +11.0 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 221.9 | 222.6 | +0.7 (+0.3 %) | -2.9 … +4.3 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 296.6 | 304.6 | +8.0 (+2.7 %) | -4.0 … +20.0 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 270.0 | 277.2 | +7.2 (+2.7 %) | +4.1 … +10.4 | better |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 317.4 | 322.4 | +5.0 (+1.6 %) | -0.9 … +11.0 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 220.6 | 221.6 | +1.0 (+0.5 %) | -2.7 … +4.7 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 296.7 | 290.9 … 302.5 | 301.9 | 296.7 ± 8.2 | 290.9 … 302.5 | 2 (2) | 290.9, 302.5 |
| lokyr-b | 304.7 | 298.5 … 310.9 | 310.3 | 304.7 ± 8.8 | 298.5 … 310.9 | 2 (2) | 310.9, 298.5 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 270.1 | 267.3 … 272.8 | 272.5 | 270.1 ± 3.9 | 267.3 … 272.8 | 2 (2) | 267.3, 272.8 |
| lokyr-b | 277.3 | 276.9 … 277.7 | 277.7 | 277.3 ± 0.5 | 276.9 … 277.7 | 2 (2) | 276.9, 277.7 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.5 | 312.8 … 322.3 | 321.8 | 317.5 ± 6.7 | 312.8 … 322.3 | 2 (2) | 312.8, 322.3 |
| lokyr-b | 322.6 | 321.4 … 323.8 | 323.6 | 322.6 ± 1.7 | 321.4 … 323.8 | 2 (2) | 323.8, 321.4 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 221.9 | 218.3 … 225.4 | 225.0 | 221.9 ± 5.0 | 218.3 … 225.4 | 2 (2) | 218.3, 225.4 |
| lokyr-b | 222.6 | 222.4 … 222.7 | 222.7 | 222.6 ± 0.2 | 222.4 … 222.7 | 2 (2) | 222.7, 222.4 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 296.6 | 290.8 … 302.3 | 301.7 | 296.6 ± 8.2 | 290.8 … 302.3 | 2 (2) | 290.8, 302.3 |
| lokyr-b | 304.6 | 298.4 … 310.8 | 310.2 | 304.6 ± 8.8 | 298.4 … 310.8 | 2 (2) | 310.8, 298.4 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 270.0 | 267.2 … 272.7 | 272.4 | 270.0 ± 3.9 | 267.2 … 272.7 | 2 (2) | 267.2, 272.7 |
| lokyr-b | 277.2 | 276.8 … 277.6 | 277.5 | 277.2 ± 0.5 | 276.8 … 277.6 | 2 (2) | 276.8, 277.6 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.4 | 312.6 … 322.2 | 321.7 | 317.4 ± 6.7 | 312.6 … 322.2 | 2 (2) | 312.6, 322.2 |
| lokyr-b | 322.4 | 321.3 … 323.6 | 323.5 | 322.4 ± 1.6 | 321.3 … 323.6 | 2 (2) | 323.6, 321.3 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 220.6 | 217.2 … 224.0 | 223.7 | 220.6 ± 4.8 | 217.2 … 224.0 | 2 (2) | 217.2, 224.0 |
| lokyr-b | 221.6 | 221.3 … 222.0 | 221.9 | 221.6 ± 0.5 | 221.3 … 222.0 | 2 (2) | 222.0, 221.3 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 11:53:48 | 4 | done | 2.57 → 2.57 | WindowServer 47 %, MenuBarAgent 17 %, Code Helper (Renderer) 14 % |
| `c1-r1-throughput-lokyr-b` | 11:53:55 | 4 | done | 2.44 → 2.48 | WindowServer 32 %, Code Helper (Renderer) 25 %, MenuBarAgent 17 % |
| `c1-r2-throughput-lokyr-a` | 11:54:01 | 5 | done | 2.48 → 2.61 | WindowServer 49 %, Code Helper (Renderer) 24 %, BiomeAgent 17 % |
| `c1-r2-throughput-lokyr-b` | 11:54:08 | 5 | done | 2.61 → 2.48 | WindowServer 28 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 17 % |
| `c1-r3-throughput-lokyr-a` | 11:54:14 | 4 | done | 2.44 → 2.72 | WindowServer 47 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 20 % |
| `c1-r3-throughput-lokyr-b` | 11:54:21 | 4 | done | 2.72 → 2.67 | WindowServer 30 %, Code Helper (Renderer) 26 %, MenuBarAgent 16 % |
| `c1-r4-throughput-lokyr-a` | 11:54:27 | 1 | done | 2.67 → 2.45 | WindowServer 43 %, Code Helper (Renderer) 22 %, MenuBarAgent 17 % |
| `c1-r4-throughput-lokyr-b` | 11:54:30 | 1 | done | 2.45 → 2.45 | WindowServer 32 %, netext 32 %, Code Helper (Renderer) 23 % |
| `c2-r1-throughput-lokyr-b` | 11:54:33 | 4 | done | 2.66 → 2.66 | WindowServer 30 %, Code Helper (Renderer) 24 %, MenuBarAgent 17 % |
| `c2-r1-throughput-lokyr-a` | 11:54:40 | 4 | done | 2.68 → 2.71 | WindowServer 48 %, MenuBarAgent 12 %, netext 11 % |
| `c2-r2-throughput-lokyr-b` | 11:54:46 | 5 | done | 2.71 → 2.81 | WindowServer 27 %, netext 18 %, MenuBarAgent 13 % |
| `c2-r2-throughput-lokyr-a` | 11:54:52 | 5 | done | 2.81 → 3.07 | WindowServer 44 %, Code Helper (Renderer) 27 %, netext 23 % |
| `c2-r3-throughput-lokyr-b` | 11:54:59 | 4 | done | 2.82 → 2.99 | WindowServer 25 %, MenuBarAgent 11 % |
| `c2-r3-throughput-lokyr-a` | 11:55:05 | 4 | done | 2.99 → 2.99 | WindowServer 49 %, MenuBarAgent 16 %, BambuStudio 11 % |
| `c2-r4-throughput-lokyr-b` | 11:55:11 | 1 | done | 2.99 → 2.99 | WindowServer 31 %, Code Helper (Renderer) 28 %, BiomeAgent 18 % |
| `c2-r4-throughput-lokyr-a` | 11:55:15 | 1 | done | 2.75 → 2.75 | WindowServer 39 %, Code Helper (Renderer) 32 %, BiomeAgent 18 % |
