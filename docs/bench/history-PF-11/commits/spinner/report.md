# ttybench session spinner-2026-12-11-0930

Measured from 2026-12-11 09:30 to 09:33 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| b-h0 | 1.8.0 (202612110742) |
| b-h1 | 1.8.0 (202612110742) |
| b-h0-nt | 1.8.0 (202612110742) |
| b-h1-nt | 1.8.0 (202612110742) |

## A/B: b-h1 against b-h0

Each metric's median of A, b-h0, and of B, b-h1, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 308.0 | 312.3 | +4.3 (+1.4 %) | -2.1 … +9.4 | within the noise |
| throughput · Its rate to the quiet (MiB/s) | 307.9 | 312.2 | +4.3 (+1.4 %) | -2.1 … +9.4 | within the noise |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 308.0 | 304.7 … 309.7 | 310.0 | 306.9 ± 3.3 | 300.6 … 310.2 | 8 (8) | 304.7, 300.6, 309.7, 307.5, 309.0, 310.2, 305.0, 308.5 |
| b-h1 | 312.3 | 306.7 … 314.8 | 317.4 | 311.4 ± 4.9 | 305.2 … 318.8 | 8 (8) | 314.3, 306.1, 305.2, 314.8, 307.2, 318.8, 310.6, 314.0 |
| b-h0-nt | 310.7 | 304.4 … 316.6 | 318.9 | 308.0 ± 12.8 | 279.0 … 319.8 | 8 (8) | 313.4, 314.7, 317.1, 304.4, 319.8, 308.1, 307.2, 279.0 |
| b-h1-nt | 312.7 | 310.4 … 316.7 | 317.9 | 313.3 ± 3.5 | 309.0 … 318.5 | 8 (8) | 318.5, 316.0, 316.7, 311.2, 309.0, 313.7, 311.7, 309.9 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 307.9 | 304.5 … 309.5 | 309.9 | 306.7 ± 3.3 | 300.4 … 310.1 | 8 (8) | 304.5, 300.4, 309.5, 307.4, 308.8, 310.1, 304.9, 308.3 |
| b-h1 | 312.2 | 306.5 … 314.7 | 317.2 | 311.2 ± 4.9 | 305.1 … 318.6 | 8 (8) | 314.1, 306.0, 305.1, 314.7, 307.1, 318.6, 310.4, 313.9 |
| b-h0-nt | 310.6 | 304.2 … 316.4 | 318.7 | 307.8 ± 12.8 | 278.9 … 319.6 | 8 (8) | 313.2, 314.6, 317.0, 304.2, 319.6, 307.9, 307.0, 278.9 |
| b-h1-nt | 312.6 | 310.2 … 316.5 | 317.7 | 313.2 ± 3.5 | 308.9 … 318.4 | 8 (8) | 318.4, 315.9, 316.5, 311.1, 308.9, 313.6, 311.6, 309.7 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-b-h0` | 09:30:19 | 4 | done | 1.74 → 1.74 | wdavdaemon_unprivileged 50 %, WindowServer 45 %, Code Helper (Renderer) 20 % |
| `c1-r1-throughput-b-h1` | 09:30:26 | 4 | done | 1.76 → 1.78 | WindowServer 23 %, netext 10 % |
| `c1-r1-throughput-b-h0-nt` | 09:30:32 | 4 | done | 1.78 → 1.96 | WindowServer 28 %, MenuBarAgent 14 %, Code Helper (Renderer) 10 % |
| `c1-r1-throughput-b-h1-nt` | 09:30:38 | 4 | done | 1.96 → 1.96 | netext 36 %, WindowServer 24 %, MenuBarAgent 16 % |
| `c2-r1-throughput-b-h1` | 09:30:44 | 4 | done | 1.88 → 1.88 | Google Chrome Helper (Aperitif Renderer) 74 %, WindowServer 28 %, Code Helper (Renderer) 23 % |
| `c2-r1-throughput-b-h0-nt` | 09:30:50 | 4 | done | 2.21 → 2.28 | WindowServer 19 %, netext 13 % |
| `c2-r1-throughput-b-h1-nt` | 09:30:56 | 4 | done | 2.28 → 2.49 | WindowServer 23 % |
| `c2-r1-throughput-b-h0` | 09:31:03 | 4 | done | 2.49 → 2.45 | WindowServer 42 %, netext 28 % |
| `c3-r1-throughput-b-h0-nt` | 09:31:09 | 4 | done | 2.45 → 2.34 | WindowServer 27 %, Code Helper (Renderer) 18 %, MenuBarAgent 17 % |
| `c3-r1-throughput-b-h1-nt` | 09:31:15 | 4 | done | 2.47 → 2.35 | WindowServer 27 %, BiomeAgent 16 %, dasd 12 % |
| `c3-r1-throughput-b-h0` | 09:31:21 | 4 | done | 2.35 → 2.40 | WindowServer 45 %, corespotlightd 18 %, Code Helper (Renderer) 18 % |
| `c3-r1-throughput-b-h1` | 09:31:27 | 4 | done | 2.40 → 2.53 | WindowServer 23 %, netext 14 %, logioptionsplus_agent 11 % |
| `c4-r1-throughput-b-h1-nt` | 09:31:34 | 4 | done | 2.53 → 2.89 | Code Helper (Renderer) 110 %, WindowServer 28 %, BiomeAgent 17 % |
| `c4-r1-throughput-b-h0` | 09:31:40 | 4 | done | 2.82 → 2.75 | WindowServer 45 %, Code Helper (Renderer) 18 %, MenuBarAgent 17 % |
| `c4-r1-throughput-b-h1` | 09:31:46 | 4 | done | 2.75 → 2.69 | WindowServer 25 %, netext 23 %, BiomeAgent 17 % |
| `c4-r1-throughput-b-h0-nt` | 09:31:52 | 4 | done | 2.69 → 2.80 | WindowServer 29 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 21 % |
| `c5-r1-throughput-b-h0` | 09:31:59 | 4 | done | 2.80 → 3.13 | WindowServer 42 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 21 % |
| `c5-r1-throughput-b-h1` | 09:32:05 | 4 | done | 2.96 → 2.80 | WindowServer 17 % |
| `c5-r1-throughput-b-h0-nt` | 09:32:11 | 4 | done | 2.80 → 2.82 | WindowServer 31 %, netext 19 %, MenuBarAgent 15 % |
| `c5-r1-throughput-b-h1-nt` | 09:32:17 | 4 | done | 2.82 → 3.07 | WindowServer 26 %, MenuBarAgent 16 %, Code Helper (Renderer) 14 % |
| `c6-r1-throughput-b-h1` | 09:32:23 | 4 | done | 3.07 → 2.83 | WindowServer 26 %, netext 14 %, MenuBarAgent 12 % |
| `c6-r1-throughput-b-h0-nt` | 09:32:30 | 4 | done | 2.68 → 2.68 | Code Helper (Renderer) 67 %, WindowServer 28 %, BiomeAgent 16 % |
| `c6-r1-throughput-b-h1-nt` | 09:32:36 | 4 | done | 2.87 → 3.04 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
| `c6-r1-throughput-b-h0` | 09:32:42 | 4 | done | 3.04 → 3.03 | WindowServer 45 %, netext 31 %, Code Helper (Renderer) 21 % |
| `c7-r1-throughput-b-h0-nt` | 09:32:48 | 4 | done | 3.03 → 3.03 | duetexpertd 92 %, WindowServer 20 %, mds_stores 12 % |
| `c7-r1-throughput-b-h1-nt` | 09:32:54 | 4 | done | 2.95 → 2.95 | WindowServer 28 %, netext 23 %, Code Helper (Renderer) 23 % |
| `c7-r1-throughput-b-h0` | 09:33:01 | 4 | done | 2.79 → 2.97 | WindowServer 43 %, Code Helper 11 % |
| `c7-r1-throughput-b-h1` | 09:33:07 | 4 | done | 2.97 → 2.97 | WindowServer 28 %, Code Helper (Renderer) 24 %, MenuBarAgent 18 % |
| `c8-r1-throughput-b-h1-nt` | 09:33:13 | 4 | done | 2.97 → 2.89 | WindowServer 25 % |
| `c8-r1-throughput-b-h0` | 09:33:19 | 4 | done | 2.66 → 2.66 | WindowServer 44 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 18 % |
| `c8-r1-throughput-b-h1` | 09:33:26 | 4 | done | 2.53 → 2.48 | WindowServer 29 %, BiomeAgent 16 %, MenuBarAgent 13 % |
| `c8-r1-throughput-b-h0-nt` | 09:33:32 | 5 | done | 2.48 → 2.61 | WindowServer 28 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 20 % |
