# ttybench session ab-4-output

Measured from 2026-12-19 13:42 to 13:43 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.0 (202612170551) |
| lokyr-b | 1.9.0 (202612190847) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 331.0 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 333.9 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 331.2 | 334.2 | +2.9 (+0.9 %) | -4.2 … +10.1 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 289.9 | 292.0 | +2.1 (+0.7 %) | -2.3 … +6.5 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 338.5 | 342.8 | +4.3 (+1.3 %) | +0.5 … +8.1 | better |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 226.1 | 228.0 | +1.9 (+0.8 %) | -6.3 … +10.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 331.0 | 333.9 | +3.0 (+0.9 %) | -4.2 … +10.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 289.8 | 291.8 | +2.1 (+0.7 %) | -2.3 … +6.5 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 338.2 | 342.6 | +4.3 (+1.3 %) | +0.6 … +8.1 | better |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 225.0 | 226.6 | +1.6 (+0.7 %) | -6.7 … +10.0 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 331.2 | 328.9 … 333.5 | 333.3 | 331.2 ± 3.3 | 328.9 … 333.5 | 2 (2) | 328.9, 333.5 |
| lokyr-b | 334.2 | 329.3 … 339.0 | 338.5 | 334.2 ± 6.8 | 329.3 … 339.0 | 2 (2) | 329.3, 339.0 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 289.9 | 287.4 … 292.4 | 292.1 | 289.9 ± 3.5 | 287.4 … 292.4 | 2 (2) | 287.4, 292.4 |
| lokyr-b | 292.0 | 290.1 … 293.9 | 293.7 | 292.0 ± 2.7 | 290.1 … 293.9 | 2 (2) | 290.1, 293.9 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 338.5 | 336.0 … 340.9 | 340.7 | 338.5 ± 3.5 | 336.0 … 340.9 | 2 (2) | 336.0, 340.9 |
| lokyr-b | 342.8 | 341.5 … 344.1 | 344.0 | 342.8 ± 1.9 | 341.5 … 344.1 | 2 (2) | 341.5, 344.1 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.1 | 222.6 … 229.7 | 229.3 | 226.1 ± 5.0 | 222.6 … 229.7 | 2 (2) | 229.7, 222.6 |
| lokyr-b | 228.0 | 223.4 … 232.6 | 232.2 | 228.0 ± 6.5 | 223.4 … 232.6 | 2 (2) | 223.4, 232.6 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 331.0 | 328.7 … 333.3 | 333.1 | 331.0 ± 3.3 | 328.7 … 333.3 | 2 (2) | 328.7, 333.3 |
| lokyr-b | 333.9 | 329.1 … 338.8 | 338.3 | 333.9 ± 6.8 | 329.1 … 338.8 | 2 (2) | 329.1, 338.8 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 289.8 | 287.3 … 292.2 | 292.0 | 289.8 ± 3.5 | 287.3 … 292.2 | 2 (2) | 287.3, 292.2 |
| lokyr-b | 291.8 | 289.9 … 293.8 | 293.6 | 291.8 ± 2.7 | 289.9 … 293.8 | 2 (2) | 289.9, 293.8 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 338.2 | 335.8 … 340.7 | 340.4 | 338.2 ± 3.5 | 335.8 … 340.7 | 2 (2) | 335.8, 340.7 |
| lokyr-b | 342.6 | 341.2 … 343.9 | 343.8 | 342.6 ± 1.9 | 341.2 … 343.9 | 2 (2) | 341.2, 343.9 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 225.0 | 221.3 … 228.7 | 228.4 | 225.0 ± 5.3 | 221.3 … 228.7 | 2 (2) | 228.7, 221.3 |
| lokyr-b | 226.6 | 222.1 … 231.2 | 230.8 | 226.6 ± 6.5 | 222.1 … 231.2 | 2 (2) | 222.1, 231.2 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 13:42:20 | 4 | done | 1.30 → 1.30 | WindowServer 20 % |
| `c1-r1-throughput-lokyr-b` | 13:42:26 | 4 | done | 1.20 → 1.34 | WindowServer 33 %, BiomeAgent 18 %, Code Helper (Renderer) 18 % |
| `c1-r2-throughput-lokyr-a` | 13:42:32 | 5 | done | 1.34 → 1.55 | Code Helper (Renderer) 52 %, WindowServer 33 %, wdavdaemon_unprivileged 14 % |
| `c1-r2-throughput-lokyr-b` | 13:42:39 | 5 | done | 1.55 → 1.67 | WindowServer 28 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 18 % |
| `c1-r3-throughput-lokyr-a` | 13:42:46 | 4 | done | 1.61 → 1.73 | Creative Cloud UI Helper (Renderer) 54 %, WindowServer 26 % |
| `c1-r3-throughput-lokyr-b` | 13:42:52 | 4 | done | 1.73 → 1.83 | WindowServer 31 %, Code Helper (Renderer) 20 %, BiomeAgent 17 % |
| `c1-r4-throughput-lokyr-a` | 13:42:58 | 1 | done | 1.83 → 1.83 | WindowServer 30 %, Code Helper (Renderer) 23 %, BiomeAgent 17 % |
| `c1-r4-throughput-lokyr-b` | 13:43:01 | 1 | done | 1.84 → 1.84 | Code Helper (Renderer) 36 %, WindowServer 32 % |
| `c2-r1-throughput-lokyr-b` | 13:43:04 | 4 | done | 1.84 → 1.77 | WindowServer 30 %, launchd 26 %, Code Helper (Renderer) 18 % |
| `c2-r1-throughput-lokyr-a` | 13:43:11 | 4 | done | 1.71 → 1.65 | WindowServer 28 %, Code Helper (Renderer) 18 %, BiomeAgent 15 % |
| `c2-r2-throughput-lokyr-b` | 13:43:17 | 4 | done | 1.65 → 1.76 | WindowServer 36 %, wdavdaemon_unprivileged 18 %, Code Helper (Renderer) 15 % |
| `c2-r2-throughput-lokyr-a` | 13:43:23 | 5 | done | 1.76 → 1.86 | Google Chrome Helper (Aperitif Renderer) 38 %, WindowServer 31 %, Code Helper (Renderer) 20 % |
| `c2-r3-throughput-lokyr-b` | 13:43:30 | 4 | done | 1.79 → 1.79 | WindowServer 26 %, Code Helper (Renderer) 15 %, wdavdaemon_unprivileged 12 % |
| `c2-r3-throughput-lokyr-a` | 13:43:36 | 4 | done | 1.73 → 1.83 | WindowServer 30 %, Code Helper (Renderer) 20 %, BiomeAgent 15 % |
| `c2-r4-throughput-lokyr-b` | 13:43:42 | 1 | done | 1.83 → 1.83 | WindowServer 27 % |
| `c2-r4-throughput-lokyr-a` | 13:43:45 | 1 | done | 2.08 → 2.08 | WindowServer 31 %, Code Helper (Renderer) 16 % |
