# ttybench session ab-4-output

Measured from 2026-12-29 00:04 to 00:15 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612201005) |
| lokyr-b | 1.9.1 (202612281812) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-a | 336.4 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median, mib 1024, text plain | lokyr-b | 333.2 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 336.5 | 333.3 | -3.2 (-0.9 %) | -4.9 … -1.4 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 293.6 | 291.9 | -1.7 (-0.6 %) | -2.6 … -0.7 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 341.2 | 339.3 | -1.9 (-0.5 %) | -4.6 … +0.8 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 227.6 | 235.3 | +7.7 (+3.4 %) | +5.5 … +10.0 | better |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 336.4 | 333.2 | -3.2 (-1.0 %) | -5.0 … -1.4 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 293.5 | 291.9 | -1.6 (-0.5 %) | -2.5 … -0.6 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 341.0 | 339.1 | -1.9 (-0.5 %) | -4.6 … +0.8 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 226.6 | 234.3 | +7.7 (+3.4 %) | +5.5 … +9.9 | better |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 336.5 | 335.2 … 337.8 | 337.7 | 336.5 ± 1.8 | 335.2 … 337.8 | 2 (2) | 335.2, 337.8 |
| lokyr-b | 333.3 | 332.9 … 333.8 | 333.8 | 333.3 ± 0.7 | 332.9 … 333.8 | 2 (2) | 332.9, 333.8 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 293.6 | 293.0 … 294.2 | 294.1 | 293.6 ± 0.8 | 293.0 … 294.2 | 2 (2) | 293.0, 294.2 |
| lokyr-b | 291.9 | 291.6 … 292.3 | 292.3 | 291.9 ± 0.5 | 291.6 … 292.3 | 2 (2) | 292.3, 291.6 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 341.2 | 340.8 … 341.5 | 341.4 | 341.2 ± 0.4 | 340.8 … 341.5 | 2 (2) | 340.8, 341.5 |
| lokyr-b | 339.3 | 336.9 … 341.7 | 341.4 | 339.3 ± 3.4 | 336.9 … 341.7 | 2 (2) | 336.9, 341.7 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 227.6 | 227.5 … 227.7 | 227.7 | 227.6 ± 0.2 | 227.5 … 227.7 | 2 (2) | 227.7, 227.5 |
| lokyr-b | 235.3 | 233.2 … 237.4 | 237.2 | 235.3 ± 3.0 | 233.2 … 237.4 | 2 (2) | 233.2, 237.4 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 336.4 | 335.1 … 337.7 | 337.6 | 336.4 ± 1.9 | 335.1 … 337.7 | 2 (2) | 335.1, 337.7 |
| lokyr-b | 333.2 | 332.7 … 333.7 | 333.7 | 333.2 ± 0.7 | 332.7 … 333.7 | 2 (2) | 332.7, 333.7 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 293.5 | 292.9 … 294.1 | 294.0 | 293.5 ± 0.8 | 292.9 … 294.1 | 2 (2) | 292.9, 294.1 |
| lokyr-b | 291.9 | 291.5 … 292.2 | 292.2 | 291.9 ± 0.5 | 291.5 … 292.2 | 2 (2) | 292.2, 291.5 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 341.0 | 340.7 … 341.3 | 341.3 | 341.0 ± 0.4 | 340.7 … 341.3 | 2 (2) | 340.7, 341.3 |
| lokyr-b | 339.1 | 336.7 … 341.5 | 341.3 | 339.1 ± 3.4 | 336.7 … 341.5 | 2 (2) | 336.7, 341.5 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.6 | 226.5 … 226.8 | 226.8 | 226.6 ± 0.2 | 226.5 … 226.8 | 2 (2) | 226.8, 226.5 |
| lokyr-b | 234.3 | 232.3 … 236.4 | 236.2 | 234.3 ± 2.9 | 232.3 … 236.4 | 2 (2) | 232.3, 236.4 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 00:04:06 | 5 | done | 32 s | 1.52 → 1.64 | WindowServer 13 % |  |
| `c1-r1-throughput-lokyr-b` | 00:04:39 | 4 | done | 21 s | 1.68 → 1.70 | WindowServer 26 %, Code Helper (Renderer) 24 %, BiomeAgent 16 % |  |
| `c1-r2-throughput-lokyr-a` | 00:05:12 | 5 | done | 21 s | 1.34 → 1.48 | WindowServer 24 %, Code Helper (Renderer) 12 % |  |
| `c1-r2-throughput-lokyr-b` | 00:05:57 | 4 | done | 32 s | 1.31 → 1.52 | WindowServer 24 %, BiomeAgent 16 % |  |
| `c1-r3-throughput-lokyr-a` | 00:07:34 | 5 | done | 1 min 25 s | 1.28 → 1.42 | WindowServer 24 %, Code Helper (Renderer) 22 %, BiomeAgent 18 % |  |
| `c1-r3-throughput-lokyr-b` | 00:08:07 | 4 | done | 21 s | 1.21 → 1.35 | WindowServer 32 % |  |
| `c1-r4-throughput-lokyr-a` | 00:09:01 | 1 | done | 43 s | 1.20 → 1.20 | WindowServer 23 %, Code Helper (Renderer) 13 % |  |
| `c1-r4-throughput-lokyr-b` | 00:09:42 | 1 | done | 32 s | 1.32 → 1.32 | WindowServer 27 %, a security agent 25 %, Code Helper (Renderer) 12 % |  |
| `c2-r1-throughput-lokyr-b` | 00:10:13 | 4 | done | 21 s | 1.37 → 1.50 | WindowServer 25 %, Code Helper (Renderer) 22 %, a security agent 22 % |  |
| `c2-r1-throughput-lokyr-a` | 00:11:18 | 4 | done | 53 s | 1.25 → 1.31 | WindowServer 24 % |  |
| `c2-r2-throughput-lokyr-b` | 00:11:51 | 4 | done | 21 s | 1.20 → 1.34 | WindowServer 24 %, Code Helper (Renderer) 18 %, a security agent 13 % |  |
| `c2-r2-throughput-lokyr-a` | 00:12:56 | 5 | done | 53 s | 1.20 → 1.20 | WindowServer 21 % |  |
| `c2-r3-throughput-lokyr-b` | 00:13:30 | 4 | done | 21 s | 1.70 → 1.80 | WindowServer 25 %, Code Helper (Renderer) 22 %, a security agent 20 % |  |
| `c2-r3-throughput-lokyr-a` | 00:14:03 | 4 | done | 21 s | 1.68 → 1.78 | WindowServer 25 %, Code Helper (Renderer) 18 %, a security agent 11 % |  |
| `c2-r4-throughput-lokyr-b` | 00:14:36 | 1 | done | 21 s | 1.43 → 1.56 | WindowServer 28 %, Code Helper (Renderer) 27 %, a security agent 22 % |  |
| `c2-r4-throughput-lokyr-a` | 00:15:06 | 2 | done | 21 s | 1.36 → 1.33 | Code Helper (Renderer) 42 %, Code Helper (Renderer) 24 %, WindowServer 23 % |  |
