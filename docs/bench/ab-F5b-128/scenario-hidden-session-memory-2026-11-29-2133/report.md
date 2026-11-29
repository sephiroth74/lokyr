# ttybench session scenario-hidden-session-memory-2026-11-29-2133

Measured from 2026-11-29 21:33 to 21:37 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-a-hidden-session | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |
| lokyr-b-hidden-session | 1.6.0 (202611291936) |

## A/B: lokyr-b-hidden-session against lokyr-a-hidden-session

Each metric's median of A, lokyr-a-hidden-session, and of B, lokyr-b-hidden-session, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| memory · Its memory's footprint (MiB) | 83.17 | 81.86 | -1.31 (-1.6 %) | -2.55 … +0.98 | within the noise |
| memory · Its memory's peak footprint (MiB) | 273.0 | 265.1 | -7.9 (-2.9 %) | -21.2 … +10.8 | within the noise |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 10.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.71 | 49.41 … 54.81 | 54.06 | 50.91 ± 2.61 | 49.41 … 54.81 | 4 (4) | 54.81, 49.80, 49.63, 49.41 |
| lokyr-a-hidden-session | 83.17 | 81.99 … 84.36 | 84.36 | 83.17 ± 1.35 | 81.99 … 84.36 | 4 (4) | 81.99, 82.02, 84.36, 84.33 |
| lokyr-b | 52.06 | 49.47 … 54.60 | 54.59 | 52.05 ± 2.92 | 49.47 … 54.60 | 4 (4) | 54.56, 54.60, 49.56, 49.47 |
| lokyr-b-hidden-session | 81.86 | 81.77 … 84.08 | 83.75 | 82.39 ± 1.13 | 81.77 … 84.08 | 4 (4) | 81.77, 81.86, 81.86, 84.08 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 10.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 211.7 | 211.4 … 211.8 | 211.8 | 211.6 ± 0.2 | 211.4 … 211.8 | 4 (4) | 211.8, 211.8, 211.6, 211.4 |
| lokyr-a-hidden-session | 273.0 | 257.7 … 277.6 | 277.3 | 270.3 ± 8.9 | 257.7 … 277.6 | 4 (4) | 270.7, 275.3, 257.7, 277.6 |
| lokyr-b | 211.5 | 211.5 … 211.5 | 211.5 | 211.5 ± 0.0 | 211.5 … 211.5 | 4 (4) | 211.5, 211.5, 211.5, 211.5 |
| lokyr-b-hidden-session | 265.1 | 255.3 … 275.0 | 275.0 | 265.1 ± 11.4 | 255.3 … 275.0 | 4 (4) | 274.9, 255.3, 275.0, 255.3 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-memory-lokyr-a` | 21:33:39 | 11 | done | 3.80 → 3.36 | WindowServer 18 %, BiomeAgent 16 %, wdavdaemon 12 % |
| `c1-r1-memory-lokyr-a-hidden-session` | 21:33:52 | 11 | done | 3.36 → 3.93 | MenuBarAgent 16 %, WindowServer 14 % |
| `c1-r1-memory-lokyr-b` | 21:34:05 | 11 | done | 3.93 → 3.41 | MenuBarAgent 16 %, WindowServer 14 %, Code Helper (Renderer) 12 % |
| `c1-r1-memory-lokyr-b-hidden-session` | 21:34:18 | 11 | done | 3.21 → 3.17 | launchd 28 %, WindowServer 23 %, Code Helper (Renderer) 22 % |
| `c2-r1-memory-lokyr-a-hidden-session` | 21:34:31 | 11 | done | 3.17 → 2.76 | MenuBarAgent 17 %, wdavdaemon_unprivileged 16 %, WindowServer 16 % |
| `c2-r1-memory-lokyr-b` | 21:34:44 | 11 | done | 2.54 → 2.30 | Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 21 %, BiomeAgent 16 % |
| `c2-r1-memory-lokyr-b-hidden-session` | 21:34:57 | 11 | done | 2.30 → 1.87 | Code Helper (Renderer) 94 %, Google Chrome Helper (Aperitif Renderer) 24 %, WindowServer 17 % |
| `c2-r1-memory-lokyr-a` | 21:35:10 | 11 | done | 1.87 → 1.74 | WindowServer 16 %, MenuBarAgent 15 %, BiomeAgent 14 % |
| `c3-r1-memory-lokyr-b` | 21:35:23 | 11 | done | 1.74 → 1.56 | WindowServer 15 %, MenuBarAgent 15 %, wdavdaemon_unprivileged 13 % |
| `c3-r1-memory-lokyr-b-hidden-session` | 21:35:36 | 11 | done | 1.56 → 1.47 | Code Helper (Renderer) 97 %, WindowServer 18 %, wdavdaemon_unprivileged 16 % |
| `c3-r1-memory-lokyr-a` | 21:35:49 | 11 | done | 1.52 → 1.60 | WindowServer 18 %, BiomeAgent 17 %, wdavdaemon 12 % |
| `c3-r1-memory-lokyr-a-hidden-session` | 21:36:02 | 11 | done | 1.60 → 1.50 | Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 17 %, MenuBarAgent 16 % |
| `c4-r1-memory-lokyr-b-hidden-session` | 21:36:15 | 11 | done | 1.54 → 1.92 | WindowServer 18 %, BiomeAgent 14 %, Code Helper (Renderer) 13 % |
| `c4-r1-memory-lokyr-a` | 21:36:28 | 11 | done | 1.92 → 2.41 | Code Helper (Renderer) 25 %, BiomeAgent 16 %, wdavdaemon_unprivileged 16 % |
| `c4-r1-memory-lokyr-a-hidden-session` | 21:36:41 | 11 | done | 2.41 → 2.50 | WindowServer 20 %, MenuBarAgent 18 %, Code Helper (Renderer) 18 % |
| `c4-r1-memory-lokyr-b` | 21:36:54 | 11 | done | 2.46 → 2.31 | Code Helper (Renderer) 26 %, WindowServer 17 %, BiomeAgent 17 % |
