# ttybench session ab-4-output

Measured from 2026-12-30 16:47 to 16:57 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.10.0 (202612291631) |
| lokyr-b | 1.10.0 (202612301353) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 331.5 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 330.7 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 331.6 | 330.9 | -0.7 (-0.2 %) | -6.1 … +4.6 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 291.4 | 297.3 | +5.9 (+2.0 %) | -1.3 … +13.2 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 335.4 | 335.4 | -0.0 (-0.0 %) | -2.4 … +2.4 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 233.4 | 227.9 | -5.5 (-2.4 %) | -12.9 … +1.8 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 331.5 | 330.7 | -0.8 (-0.2 %) | -6.2 … +4.6 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 291.3 | 297.2 | +5.9 (+2.0 %) | -1.4 … +13.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 335.3 | 335.2 | -0.1 (-0.0 %) | -2.5 … +2.3 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 232.4 | 226.8 | -5.5 (-2.4 %) | -12.8 … +1.7 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 331.6 | 327.5 … 335.7 | 335.3 | 331.6 ± 5.8 | 327.5 … 335.7 | 2 (2) | 327.5, 335.7 |
| lokyr-b | 330.9 | 329.6 … 332.2 | 332.1 | 330.9 ± 1.8 | 329.6 … 332.2 | 2 (2) | 332.2, 329.6 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 291.4 | 284.7 … 298.1 | 297.4 | 291.4 ± 9.4 | 284.7 … 298.1 | 2 (2) | 284.7, 298.1 |
| lokyr-b | 297.3 | 296.8 … 297.9 | 297.9 | 297.3 ± 0.8 | 296.8 … 297.9 | 2 (2) | 296.8, 297.9 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 335.4 | 335.4 … 335.5 | 335.5 | 335.4 ± 0.0 | 335.4 … 335.5 | 2 (2) | 335.5, 335.4 |
| lokyr-b | 335.4 | 333.1 … 337.8 | 337.5 | 335.4 ± 3.3 | 333.1 … 337.8 | 2 (2) | 337.8, 333.1 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 233.4 | 232.8 … 234.1 | 234.0 | 233.4 ± 0.9 | 232.8 … 234.1 | 2 (2) | 232.8, 234.1 |
| lokyr-b | 227.9 | 221.2 … 234.6 | 233.9 | 227.9 ± 9.5 | 221.2 … 234.6 | 2 (2) | 234.6, 221.2 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 331.5 | 327.4 … 335.6 | 335.2 | 331.5 ± 5.8 | 327.4 … 335.6 | 2 (2) | 327.4, 335.6 |
| lokyr-b | 330.7 | 329.4 … 332.0 | 331.9 | 330.7 ± 1.8 | 329.4 … 332.0 | 2 (2) | 332.0, 329.4 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 291.3 | 284.6 … 298.0 | 297.3 | 291.3 ± 9.5 | 284.6 … 298.0 | 2 (2) | 284.6, 298.0 |
| lokyr-b | 297.2 | 296.6 … 297.8 | 297.7 | 297.2 ± 0.8 | 296.6 … 297.8 | 2 (2) | 296.6, 297.8 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 335.3 | 335.2 … 335.4 | 335.4 | 335.3 ± 0.1 | 335.2 … 335.4 | 2 (2) | 335.4, 335.2 |
| lokyr-b | 335.2 | 332.9 … 337.6 | 337.4 | 335.2 ± 3.3 | 332.9 … 337.6 | 2 (2) | 337.6, 332.9 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 232.4 | 231.8 … 232.9 | 232.9 | 232.4 ± 0.8 | 231.8 … 232.9 | 2 (2) | 231.8, 232.9 |
| lokyr-b | 226.8 | 220.1 … 233.5 | 232.8 | 226.8 ± 9.4 | 220.1 … 233.5 | 2 (2) | 233.5, 220.1 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 16:47:29 | 4 | done | 0 s | 1.32 → 1.62 | WindowServer 23 %, a security agent 18 %, BiomeAgent 18 % |  |
| `c1-r1-throughput-lokyr-b` | 16:47:41 | 4 | done | 0 s | 2.23 → 2.29 | WindowServer 22 %, a security agent 18 %, BiomeAgent 15 % |  |
| `c1-r2-throughput-lokyr-a` | 16:47:53 | 5 | done | 0 s | 2.19 → 2.33 | Google Chrome Helper (Aperitif Renderer) 73 %, WindowServer 25 %, a security agent 20 % |  |
| `c1-r2-throughput-lokyr-b` | 16:53:27 | 5 | done | 5 min 22 s | 2.45 → 2.65 | WindowServer 24 % |  |
| `c1-r3-throughput-lokyr-a` | 16:54:01 | 5 | done | 21 s | 2.08 → 2.08 | WindowServer 27 % |  |
| `c1-r3-throughput-lokyr-b` | 16:54:13 | 4 | done | 0 s | 2.06 → 2.30 | WindowServer 26 %, a security agent 13 % |  |
| `c1-r4-throughput-lokyr-a` | 16:54:25 | 1 | done | 0 s | 2.11 → 2.11 | WindowServer 23 %, BiomeAgent 18 % |  |
| `c1-r4-throughput-lokyr-b` | 16:54:34 | 1 | done | 0 s | 1.86 → 1.86 | WindowServer 24 %, a security agent 19 %, BiomeAgent 18 % |  |
| `c2-r1-throughput-lokyr-b` | 16:54:43 | 5 | done | 0 s | 1.80 → 1.90 | WindowServer 25 %, BiomeAgent 18 %, a security agent 17 % |  |
| `c2-r1-throughput-lokyr-a` | 16:54:55 | 4 | done | 0 s | 1.83 → 1.92 | WindowServer 24 %, BiomeAgent 18 % |  |
| `c2-r2-throughput-lokyr-b` | 16:55:07 | 4 | done | 0 s | 1.93 → 1.93 | WindowServer 23 %, a security agent 19 %, BiomeAgent 18 % |  |
| `c2-r2-throughput-lokyr-a` | 16:55:19 | 4 | done | 0 s | 2.04 → 2.11 | WindowServer 25 %, BiomeAgent 18 %, a security agent 18 % |  |
| `c2-r3-throughput-lokyr-b` | 16:55:32 | 4 | done | 0 s | 2.02 → 2.18 | WindowServer 24 %, a security agent 12 % |  |
| `c2-r3-throughput-lokyr-a` | 16:56:37 | 4 | done | 53 s | 1.90 → 1.91 | WindowServer 24 %, BiomeAgent 18 %, a security agent 17 % |  |
| `c2-r4-throughput-lokyr-b` | 16:56:49 | 1 | done | 0 s | 1.92 → 1.92 | a security agent 58 %, WindowServer 23 %, a security agent 22 % |  |
| `c2-r4-throughput-lokyr-a` | 16:56:58 | 1 | done | 0 s | 1.84 → 2.18 | WindowServer 26 %, BiomeAgent 19 %, a security agent 19 % |  |
