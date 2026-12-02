# ttybench session scenario-triggers-2026-12-02-1840

Measured from 2026-12-02 18:40 to 18:42 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 15 runs: 15 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-b | 1.6.2 (202612021602) |
| lokyr-b-triggers-1 | 1.6.2 (202612021602) |
| lokyr-b-triggers-10 | 1.6.2 (202612021602) |

## Budgets

3 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median | lokyr-b | 299.3 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median | lokyr-b-triggers-1 | 302.2 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median | lokyr-b-triggers-10 | 305.9 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b-triggers-10 against lokyr-b

Each metric's median of A, lokyr-b, and of B, lokyr-b-triggers-10, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 299.4 | 306.2 | +6.8 (+2.3 %) | -3.9 … +9.5 | within the noise |
| throughput · Its rate to the quiet (MiB/s) | 299.3 | 305.9 | +6.7 (+2.2 %) | -3.9 … +9.4 | within the noise |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b | 299.4 | 298.5 … 309.0 | 308.7 | 302.7 ± 5.0 | 298.5 … 309.0 | 5 (5) | 298.5, 309.0, 307.1, 299.3, 299.4 |
| lokyr-b-triggers-1 | 302.4 | 298.6 … 306.7 | 306.4 | 302.7 ± 3.3 | 298.6 … 306.7 | 5 (5) | 305.2, 300.4, 302.4, 298.6, 306.7 |
| lokyr-b-triggers-10 | 306.2 | 303.2 … 308.9 | 308.6 | 306.1 ± 2.3 | 303.2 … 308.9 | 5 (5) | 306.2, 307.5, 308.9, 303.2, 304.6 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b | 299.3 | 298.3 … 308.8 | 308.4 | 302.5 ± 5.0 | 298.3 … 308.8 | 5 (5) | 298.3, 308.8, 306.9, 299.1, 299.3 |
| lokyr-b-triggers-1 | 302.2 | 298.4 … 306.5 | 306.2 | 302.4 ± 3.3 | 298.4 … 306.5 | 5 (5) | 305.0, 300.2, 302.2, 298.4, 306.5 |
| lokyr-b-triggers-10 | 305.9 | 303.0 … 308.7 | 308.4 | 305.9 ± 2.3 | 303.0 … 308.7 | 5 (5) | 305.9, 307.3, 308.7, 303.0, 304.4 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-b` | 18:40:47 | 4 | done | 6.52 → 6.32 | Code Helper (Renderer) 95 %, WindowServer 40 %, wdavdaemon_unprivileged 17 % |
| `c1-r1-throughput-lokyr-b-triggers-1` | 18:40:53 | 4 | done | 5.97 → 5.97 | WindowServer 42 %, Storage 20 %, netext 15 % |
| `c1-r1-throughput-lokyr-b-triggers-10` | 18:41:00 | 4 | done | 5.65 → 5.52 | WindowServer 38 %, BiomeAgent 13 %, Code Helper (Renderer) 12 % |
| `c2-r1-throughput-lokyr-b-triggers-1` | 18:41:06 | 4 | done | 5.52 → 6.52 | WindowServer 44 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 19 % |
| `c2-r1-throughput-lokyr-b-triggers-10` | 18:41:13 | 4 | done | 6.52 → 6.48 | WindowServer 40 %, netext 40 %, Code Helper (Renderer) 24 % |
| `c2-r1-throughput-lokyr-b` | 18:41:19 | 4 | done | 5.96 → 5.96 | WindowServer 48 %, Code Helper (Renderer) 18 %, MenuBarAgent 17 % |
| `c3-r1-throughput-lokyr-b-triggers-10` | 18:41:25 | 4 | done | 5.56 → 5.76 | WindowServer 48 %, netext 33 %, MenuBarAgent 16 % |
| `c3-r1-throughput-lokyr-b` | 18:41:32 | 4 | done | 5.76 → 5.70 | WindowServer 38 %, BiomeAgent 15 %, Code Helper (Renderer) 12 % |
| `c3-r1-throughput-lokyr-b-triggers-1` | 18:41:38 | 4 | done | 5.70 → 5.48 | WindowServer 44 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 18 % |
| `c4-r1-throughput-lokyr-b` | 18:41:45 | 4 | done | 5.20 → 5.02 | WindowServer 42 %, netext 38 %, Code Helper (Renderer) 23 % |
| `c4-r1-throughput-lokyr-b-triggers-1` | 18:41:51 | 4 | done | 5.02 → 5.42 | WindowServer 48 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
| `c4-r1-throughput-lokyr-b-triggers-10` | 18:41:57 | 4 | done | 5.42 → 5.23 | WindowServer 42 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 19 % |
| `c5-r1-throughput-lokyr-b-triggers-1` | 18:42:04 | 4 | done | 4.97 → 4.97 | WindowServer 42 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 20 % |
| `c5-r1-throughput-lokyr-b-triggers-10` | 18:42:10 | 4 | done | 4.73 → 4.67 | WindowServer 47 %, Code Helper (Renderer) 24 %, MenuBarAgent 17 % |
| `c5-r1-throughput-lokyr-b` | 18:42:17 | 4 | done | 4.67 → 4.54 | WindowServer 42 %, Code Helper (Renderer) 24 %, netext 20 % |
