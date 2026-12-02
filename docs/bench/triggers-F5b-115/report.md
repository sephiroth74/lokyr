# ttybench session scenario-triggers-2026-12-01-1717

Measured from 2026-12-01 17:17 to 17:18 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 15 runs: 15 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-b | 1.6.2 (202612011555) |
| lokyr-b-triggers-1 | 1.6.2 (202612011555) |
| lokyr-b-triggers-10 | 1.6.2 (202612011555) |

## Budgets

3 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| throughput · Its rate to the quiet, its median | lokyr-b | 307.0 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median | lokyr-b-triggers-1 | 306.4 MiB/s | ≥ 284.8 MiB/s | ✔ held |
| throughput · Its rate to the quiet, its median | lokyr-b-triggers-10 | 309.2 MiB/s | ≥ 284.8 MiB/s | ✔ held |

## A/B: lokyr-b-triggers-10 against lokyr-b

Each metric's median of A, lokyr-b, and of B, lokyr-b-triggers-10, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 307.3 | 309.4 | +2.2 (+0.7 %) | -5.5 … +3.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s) | 307.0 | 309.2 | +2.2 (+0.7 %) | -5.4 … +3.9 | within the noise |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b | 307.3 | 306.7 … 314.1 | 313.9 | 309.6 ± 3.6 | 306.7 … 314.1 | 5 (5) | 306.7, 313.0, 314.1, 307.3, 306.8 |
| lokyr-b-triggers-1 | 306.6 | 304.7 … 315.1 | 313.6 | 307.8 ± 4.3 | 304.7 … 315.1 | 5 (5) | 315.1, 304.7, 306.6, 307.7, 304.9 |
| lokyr-b-triggers-10 | 309.4 | 305.6 … 311.1 | 310.9 | 309.0 ± 2.1 | 305.6 … 311.1 | 5 (5) | 311.1, 310.1, 309.4, 308.6, 305.6 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b | 307.0 | 306.5 … 313.8 | 313.6 | 309.4 ± 3.6 | 306.5 … 313.8 | 5 (5) | 306.5, 312.8, 313.8, 307.0, 306.6 |
| lokyr-b-triggers-1 | 306.4 | 304.4 … 314.9 | 313.4 | 307.6 ± 4.3 | 304.4 … 314.9 | 5 (5) | 314.9, 304.4, 306.4, 307.5, 304.7 |
| lokyr-b-triggers-10 | 309.2 | 305.4 … 310.9 | 310.7 | 308.8 ± 2.1 | 305.4 … 310.9 | 5 (5) | 310.9, 309.8, 309.2, 308.4, 305.4 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-b` | 17:17:09 | 4 | done | 1.89 → 2.62 | WindowServer 28 %, Code Helper (Renderer) 24 %, MenuBarAgent 18 % |
| `c1-r1-throughput-lokyr-b-triggers-1` | 17:17:15 | 4 | done | 2.62 → 2.73 | BackgroundShortcutRunner 66 %, siriactionsd 27 %, Code Helper (Renderer) 26 % |
| `c1-r1-throughput-lokyr-b-triggers-10` | 17:17:21 | 4 | done | 2.59 → 2.59 | WindowServer 26 %, MenuBarAgent 18 %, Code Helper (Renderer) 18 % |
| `c2-r1-throughput-lokyr-b-triggers-1` | 17:17:28 | 4 | done | 2.38 → 2.59 | WindowServer 27 %, Code Helper (Renderer) 22 %, BiomeAgent 17 % |
| `c2-r1-throughput-lokyr-b-triggers-10` | 17:17:34 | 4 | done | 2.59 → 2.62 | WindowServer 28 %, Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 17 % |
| `c2-r1-throughput-lokyr-b` | 17:17:40 | 4 | done | 2.62 → 2.57 | WindowServer 27 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 19 % |
| `c3-r1-throughput-lokyr-b-triggers-10` | 17:17:47 | 4 | done | 2.45 → 2.45 | WindowServer 25 %, MenuBarAgent 16 %, Code Helper (Renderer) 12 % |
| `c3-r1-throughput-lokyr-b` | 17:17:53 | 4 | done | 2.33 → 2.30 | WindowServer 29 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 19 % |
| `c3-r1-throughput-lokyr-b-triggers-1` | 17:17:59 | 4 | done | 2.30 → 2.36 | Storage 48 %, Google Chrome Helper (Aperitif Renderer) 28 %, WindowServer 26 % |
| `c4-r1-throughput-lokyr-b` | 17:18:05 | 4 | done | 2.36 → 2.41 | WindowServer 27 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 21 % |
| `c4-r1-throughput-lokyr-b-triggers-1` | 17:18:12 | 4 | done | 2.30 → 2.30 | WindowServer 29 %, Code Helper (Renderer) 24 %, BiomeAgent 18 % |
| `c4-r1-throughput-lokyr-b-triggers-10` | 17:18:18 | 4 | done | 2.11 → 2.50 | WindowServer 28 %, Code Helper (Renderer) 20 %, MenuBarAgent 17 % |
| `c5-r1-throughput-lokyr-b-triggers-1` | 17:18:24 | 4 | done | 2.50 → 2.54 | WindowServer 24 %, wdavdaemon 12 %, MenuBarAgent 11 % |
| `c5-r1-throughput-lokyr-b-triggers-10` | 17:18:30 | 4 | done | 2.54 → 2.90 | WindowServer 28 %, Code Helper (Renderer) 25 %, BiomeAgent 16 % |
| `c5-r1-throughput-lokyr-b` | 17:18:37 | 4 | done | 3.15 → 3.15 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
