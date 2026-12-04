# ttybench session ab-4-output

Measured from 2026-12-04 16:28 to 16:29 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 0 intervals wholly within their limits and 2 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.0 (202612022108) |
| lokyr-b | 1.7.0 (202612041340) |

## Budgets

0 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 276.2 MiB/s | ≥ 284.8 MiB/s | ✘ not held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 273.5 MiB/s | ≥ 284.8 MiB/s | ✘ not held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 276.3 | 273.6 | -2.7 (-1.0 %) | -17.3 … +12.0 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 252.4 | 254.8 | +2.4 (+1.0 %) | +2.0 … +2.8 | better |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 260.9 | 292.2 | +31.3 (+12.0 %) | +0.3 … +62.3 | better |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 203.0 | 189.1 | -13.8 (-6.8 %) | -28.0 … +0.4 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 276.2 | 273.5 | -2.7 (-1.0 %) | -17.3 … +11.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 252.3 | 254.7 | +2.4 (+1.0 %) | +2.0 … +2.8 | better |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 260.8 | 292.1 | +31.3 (+12.0 %) | +0.3 … +62.2 | better |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 202.4 | 188.6 | -13.8 (-6.8 %) | -27.9 … +0.3 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 276.3 | 270.6 … 282.0 | 281.4 | 276.3 ± 8.0 | 270.6 … 282.0 | 2 (2) | 282.0, 270.6 |
| lokyr-b | 273.6 | 264.7 … 282.6 | 281.7 | 273.6 ± 12.7 | 264.7 … 282.6 | 2 (2) | 282.6, 264.7 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 252.4 | 252.0 … 252.8 | 252.7 | 252.4 ± 0.5 | 252.0 … 252.8 | 2 (2) | 252.0, 252.8 |
| lokyr-b | 254.8 | 254.8 … 254.8 | 254.8 | 254.8 ± 0.0 | 254.8 … 254.8 | 2 (2) | 254.8, 254.8 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 260.9 | 232.4 … 289.4 | 286.6 | 260.9 ± 40.3 | 232.4 … 289.4 | 2 (2) | 289.4, 232.4 |
| lokyr-b | 292.2 | 289.7 … 294.6 | 294.4 | 292.2 ± 3.5 | 289.7 … 294.6 | 2 (2) | 294.6, 289.7 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 203.0 | 201.1 … 204.9 | 204.7 | 203.0 ± 2.7 | 201.1 … 204.9 | 2 (2) | 204.9, 201.1 |
| lokyr-b | 189.1 | 176.8 … 201.4 | 200.2 | 189.1 ± 17.4 | 176.8 … 201.4 | 2 (2) | 176.8, 201.4 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 276.2 | 270.6 … 281.9 | 281.3 | 276.2 ± 8.0 | 270.6 … 281.9 | 2 (2) | 281.9, 270.6 |
| lokyr-b | 273.5 | 264.6 … 282.5 | 281.6 | 273.5 ± 12.7 | 264.6 … 282.5 | 2 (2) | 282.5, 264.6 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 252.3 | 252.0 … 252.7 | 252.7 | 252.3 ± 0.5 | 252.0 … 252.7 | 2 (2) | 252.0, 252.7 |
| lokyr-b | 254.7 | 254.7 … 254.8 | 254.8 | 254.7 ± 0.0 | 254.7 … 254.8 | 2 (2) | 254.7, 254.8 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 260.8 | 232.3 … 289.3 | 286.4 | 260.8 ± 40.3 | 232.3 … 289.3 | 2 (2) | 289.3, 232.3 |
| lokyr-b | 292.1 | 289.6 … 294.5 | 294.3 | 292.1 ± 3.4 | 289.6 … 294.5 | 2 (2) | 294.5, 289.6 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 202.4 | 200.5 … 204.3 | 204.2 | 202.4 ± 2.7 | 200.5 … 204.3 | 2 (2) | 204.3, 200.5 |
| lokyr-b | 188.6 | 176.5 … 200.8 | 199.6 | 188.6 ± 17.2 | 176.5 … 200.8 | 2 (2) | 176.5, 200.8 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 16:28:08 | 5 | done | 3.55 → 3.55 | studio 51 %, Code Helper (Renderer) 48 %, WindowServer 42 % |
| `c1-r1-throughput-lokyr-b` | 16:28:14 | 5 | done | 3.27 → 3.80 | studio 63 %, WindowServer 44 %, wdavdaemon_unprivileged 19 % |
| `c1-r2-throughput-lokyr-a` | 16:28:21 | 5 | done | 3.80 → 3.82 | studio 58 %, WindowServer 48 %, netext 18 % |
| `c1-r2-throughput-lokyr-b` | 16:28:28 | 5 | done | 3.59 → 3.55 | studio 70 %, WindowServer 41 %, wdavdaemon_unprivileged 17 % |
| `c1-r3-throughput-lokyr-a` | 16:28:35 | 4 | done | 3.55 → 3.42 | studio 66 %, WindowServer 41 %, MenuBarAgent 13 % |
| `c1-r3-throughput-lokyr-b` | 16:28:41 | 4 | done | 3.42 → 3.95 | copilot-language-server 82 %, studio 57 %, WindowServer 44 % |
| `c1-r4-throughput-lokyr-a` | 16:28:48 | 1 | done | 3.71 → 3.71 | Code Helper (Renderer) 92 %, studio 62 %, WindowServer 43 % |
| `c1-r4-throughput-lokyr-b` | 16:28:51 | 1 | done | 3.71 → 3.71 | studio 43 %, WindowServer 40 %, wdavdaemon_unprivileged 35 % |
| `c2-r1-throughput-lokyr-b` | 16:28:54 | 5 | done | 3.90 → 4.14 | wdavdaemon_unprivileged 110 %, studio 56 %, WindowServer 44 % |
| `c2-r1-throughput-lokyr-a` | 16:29:01 | 5 | done | 4.14 → 4.13 | wdavdaemon_unprivileged 204 %, studio 53 %, WindowServer 49 % |
| `c2-r2-throughput-lokyr-b` | 16:29:08 | 5 | done | 4.20 → 4.10 | wdavdaemon_unprivileged 205 %, studio 64 %, WindowServer 49 % |
| `c2-r2-throughput-lokyr-a` | 16:29:15 | 5 | done | 4.10 → 4.26 | wdavdaemon_unprivileged 201 %, studio 59 %, WindowServer 42 % |
| `c2-r3-throughput-lokyr-b` | 16:29:22 | 4 | done | 4.26 → 4.48 | wdavdaemon_unprivileged 208 %, studio 53 %, WindowServer 46 % |
| `c2-r3-throughput-lokyr-a` | 16:29:28 | 5 | done | 4.20 → 4.74 | wdavdaemon_unprivileged 205 %, studio 56 %, WindowServer 46 % |
| `c2-r4-throughput-lokyr-b` | 16:29:35 | 1 | done | 4.74 → 4.74 | wdavdaemon_unprivileged 207 %, studio 44 %, WindowServer 43 % |
| `c2-r4-throughput-lokyr-a` | 16:29:38 | 1 | done | 4.84 → 4.84 | wdavdaemon_unprivileged 206 %, Code Helper (Renderer) 88 %, studio 51 % |
