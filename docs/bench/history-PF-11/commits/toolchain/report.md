# ttybench session builds-output-2026-12-11-0824

Measured from 2026-12-11 08:25 to 08:31 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 64 runs: 64 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-162 | 1.6.2 (202612010821) |
| lokyr-170 | 1.7.0 (202612021959) |
| b-b162 | 1.6.2 (202612010909) |
| b-b170 | 1.7.0 (202612022108) |

## A/B: b-b170 against b-b162

Each metric's median of A, b-b162, and of B, b-b170, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), text plain | 314.1 | 307.7 | -6.4 (-2.0 %) | -13.2 … -2.6 | **worse** |
| throughput · Its rate to the last write (MiB/s), text colors | 282.7 | 277.9 | -4.8 (-1.7 %) | -8.8 … -1.5 | **worse** |
| throughput · Its rate to the quiet (MiB/s), text plain | 314.0 | 307.6 | -6.4 (-2.0 %) | -13.2 … -2.6 | **worse** |
| throughput · Its rate to the quiet (MiB/s), text colors | 282.5 | 277.8 | -4.7 (-1.7 %) | -8.8 … -1.5 | **worse** |

## throughput

### Its rate to the last write (MiB/s), text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-162 | 314.2 | 312.8 … 317.0 | 317.0 | 314.5 ± 2.0 | 311.5 … 317.1 | 8 (8) | 311.5, 317.0, 312.8, 314.1, 313.0, 317.1, 314.3, 315.8 |
| lokyr-170 | 306.5 | 302.5 … 308.9 | 310.5 | 305.4 ± 5.2 | 294.3 … 311.4 | 8 (8) | 308.9, 308.3, 305.2, 302.5, 305.9, 294.3, 307.0, 311.4 |
| b-b162 | 314.1 | 312.0 … 317.0 | 317.3 | 312.5 ± 7.0 | 295.9 … 317.4 | 8 (8) | 312.3, 314.3, 317.0, 317.4, 317.0, 312.0, 295.9, 313.9 |
| b-b170 | 307.7 | 302.5 … 310.0 | 311.5 | 306.5 ± 4.5 | 299.7 … 312.2 | 8 (8) | 301.1, 309.3, 310.0, 303.9, 309.5, 306.1, 312.2, 299.7 |

### Its rate to the last write (MiB/s), text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-162 | 283.6 | 281.4 … 286.0 | 286.4 | 283.8 ± 2.2 | 280.8 … 286.6 | 8 (8) | 283.1, 280.8, 286.0, 286.0, 284.0, 281.4, 286.6, 282.1 |
| lokyr-170 | 277.8 | 275.2 … 278.7 | 280.3 | 277.2 ± 2.5 | 273.2 … 281.2 | 8 (8) | 275.2, 281.2, 277.5, 278.0, 278.6, 278.7, 275.3, 273.2 |
| b-b162 | 282.7 | 280.6 … 285.2 | 285.6 | 283.0 ± 2.3 | 280.3 … 285.8 | 8 (8) | 280.3, 285.2, 281.3, 280.6, 285.1, 283.9, 285.8, 281.5 |
| b-b170 | 277.9 | 274.4 … 280.1 | 281.6 | 277.9 ± 2.8 | 274.2 … 281.7 | 8 (8) | 278.8, 278.5, 274.2, 277.3, 281.7, 274.4, 277.0, 281.2 |

### Its rate to the quiet (MiB/s), text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-162 | 314.1 | 312.7 … 316.8 | 316.9 | 314.3 ± 2.0 | 311.3 … 316.9 | 8 (8) | 311.3, 316.8, 312.7, 314.0, 312.8, 316.9, 314.1, 315.7 |
| lokyr-170 | 306.3 | 302.4 … 308.7 | 310.4 | 305.3 ± 5.2 | 294.2 … 311.3 | 8 (8) | 308.7, 308.1, 305.1, 302.4, 305.8, 294.2, 306.9, 311.3 |
| b-b162 | 314.0 | 311.8 … 316.9 | 317.2 | 312.3 ± 7.0 | 295.8 … 317.3 | 8 (8) | 312.1, 314.2, 316.9, 317.3, 316.9, 311.8, 295.8, 313.7 |
| b-b170 | 307.6 | 302.4 … 309.8 | 311.3 | 306.4 ± 4.5 | 299.6 … 312.1 | 8 (8) | 301.0, 309.2, 309.8, 303.8, 309.3, 306.0, 312.1, 299.6 |

### Its rate to the quiet (MiB/s), text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-162 | 283.5 | 281.2 … 285.9 | 286.3 | 283.6 ± 2.3 | 280.7 … 286.5 | 8 (8) | 283.0, 280.7, 285.9, 285.8, 283.9, 281.2, 286.5, 282.0 |
| lokyr-170 | 277.7 | 275.1 … 278.6 | 280.2 | 277.1 ± 2.5 | 273.0 … 281.1 | 8 (8) | 275.1, 281.1, 277.4, 277.9, 278.5, 278.6, 275.2, 273.0 |
| b-b162 | 282.5 | 280.5 … 285.1 | 285.5 | 282.8 ± 2.3 | 280.2 … 285.7 | 8 (8) | 280.2, 285.1, 281.2, 280.5, 284.9, 283.7, 285.7, 281.4 |
| b-b170 | 277.8 | 274.4 … 280.0 | 281.4 | 277.8 ± 2.8 | 274.1 … 281.6 | 8 (8) | 278.6, 278.4, 274.1, 277.2, 281.6, 274.4, 276.8, 281.1 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-162` | 08:25:06 | 4 | done | 2.55 → 2.55 | WindowServer 24 %, wdavdaemon_unprivileged 19 %, BiomeAgent 18 % |
| `c1-r1-throughput-lokyr-170` | 08:25:12 | 4 | done | 2.66 → 2.61 | WindowServer 42 %, wdavdaemon_unprivileged 18 %, BiomeAgent 16 % |
| `c1-r1-throughput-b-b162` | 08:25:18 | 4 | done | 2.61 → 2.56 | WindowServer 26 %, wdavdaemon_unprivileged 19 %, BiomeAgent 18 % |
| `c1-r1-throughput-b-b170` | 08:25:25 | 4 | done | 2.56 → 2.60 | WindowServer 40 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-throughput-lokyr-162` | 08:25:31 | 5 | done | 2.47 → 2.47 | WindowServer 27 %, wdavdaemon_unprivileged 23 %, BiomeAgent 17 % |
| `c1-r2-throughput-lokyr-170` | 08:25:38 | 5 | done | 2.35 → 2.40 | WindowServer 43 %, jetbrains-toolbox 30 %, MenuBarAgent 14 % |
| `c1-r2-throughput-b-b162` | 08:25:44 | 5 | done | 2.40 → 2.53 | WindowServer 27 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 15 % |
| `c1-r2-throughput-b-b170` | 08:25:51 | 5 | done | 2.41 → 2.41 | WindowServer 44 %, wdavdaemon_unprivileged 16 %, MenuBarAgent 12 % |
| `c2-r1-throughput-lokyr-170` | 08:25:58 | 4 | done | 2.21 → 2.28 | WindowServer 38 %, wdavdaemon_unprivileged 30 %, BiomeAgent 19 % |
| `c2-r1-throughput-b-b162` | 08:26:04 | 4 | done | 2.28 → 2.25 | WindowServer 26 %, MenuBarAgent 14 %, wdavdaemon_unprivileged 12 % |
| `c2-r1-throughput-b-b170` | 08:26:10 | 4 | done | 2.25 → 2.15 | WindowServer 39 %, BiomeAgent 19 %, MenuBarAgent 14 % |
| `c2-r1-throughput-lokyr-162` | 08:26:16 | 4 | done | 2.14 → 2.14 | WindowServer 23 %, BiomeAgent 16 %, netext 15 % |
| `c2-r2-throughput-lokyr-170` | 08:26:23 | 5 | done | 2.13 → 2.36 | WindowServer 38 %, BiomeAgent 19 %, netext 11 % |
| `c2-r2-throughput-b-b162` | 08:26:29 | 5 | done | 2.36 → 2.41 | WindowServer 27 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c2-r2-throughput-b-b170` | 08:26:36 | 5 | done | 2.30 → 2.30 | WindowServer 42 %, wdavdaemon_unprivileged 20 %, BiomeAgent 19 % |
| `c2-r2-throughput-lokyr-162` | 08:26:43 | 5 | done | 2.19 → 2.42 | WindowServer 26 %, wdavdaemon_unprivileged 21 %, BiomeAgent 17 % |
| `c3-r1-throughput-b-b162` | 08:26:49 | 4 | done | 2.42 → 2.62 | WindowServer 26 %, MenuBarAgent 14 % |
| `c3-r1-throughput-b-b170` | 08:26:55 | 4 | done | 2.62 → 3.05 | WindowServer 44 %, MenuBarAgent 16 % |
| `c3-r1-throughput-lokyr-162` | 08:27:02 | 4 | done | 2.81 → 2.81 | WindowServer 26 %, wdavdaemon_unprivileged 18 %, MenuBarAgent 13 % |
| `c3-r1-throughput-lokyr-170` | 08:27:08 | 4 | done | 2.75 → 2.77 | WindowServer 42 %, netext 33 %, wdavdaemon_unprivileged 17 % |
| `c3-r2-throughput-b-b162` | 08:27:14 | 5 | done | 2.77 → 2.78 | netext 30 %, WindowServer 26 %, wdavdaemon_unprivileged 21 % |
| `c3-r2-throughput-b-b170` | 08:27:21 | 5 | done | 2.78 → 2.72 | WindowServer 47 %, netext 24 %, MenuBarAgent 14 % |
| `c3-r2-throughput-lokyr-162` | 08:27:28 | 4 | done | 2.58 → 2.70 | netext 32 %, WindowServer 22 %, MenuBarAgent 11 % |
| `c3-r2-throughput-lokyr-170` | 08:27:34 | 5 | done | 2.70 → 2.80 | WindowServer 40 %, netext 34 %, wdavdaemon_unprivileged 17 % |
| `c4-r1-throughput-b-b170` | 08:27:41 | 4 | done | 2.80 → 4.26 | WindowServer 42 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c4-r1-throughput-lokyr-162` | 08:27:47 | 4 | done | 4.08 → 4.07 | WindowServer 28 %, BiomeAgent 20 %, wdavdaemon_unprivileged 19 % |
| `c4-r1-throughput-lokyr-170` | 08:27:53 | 4 | done | 4.07 → 4.06 | WindowServer 37 %, wdavdaemon_unprivileged 18 %, BiomeAgent 18 % |
| `c4-r1-throughput-b-b162` | 08:28:00 | 4 | done | 4.06 → 3.98 | WindowServer 27 %, wdavdaemon_unprivileged 15 %, MenuBarAgent 15 % |
| `c4-r2-throughput-b-b170` | 08:28:06 | 5 | done | 3.98 → 3.98 | WindowServer 41 %, MenuBarAgent 16 %, BiomeAgent 16 % |
| `c4-r2-throughput-lokyr-162` | 08:28:13 | 5 | done | 3.74 → 3.84 | WindowServer 27 %, wdavdaemon_unprivileged 14 %, MenuBarAgent 14 % |
| `c4-r2-throughput-lokyr-170` | 08:28:19 | 5 | done | 3.84 → 3.77 | WindowServer 44 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 12 % |
| `c4-r2-throughput-b-b162` | 08:28:26 | 5 | done | 3.77 → 3.87 | WindowServer 28 %, BiomeAgent 20 %, wdavdaemon_unprivileged 18 % |
| `c5-r1-throughput-lokyr-162` | 08:28:32 | 4 | done | 3.56 → 3.52 | WindowServer 23 % |
| `c5-r1-throughput-lokyr-170` | 08:28:38 | 4 | done | 3.52 → 3.63 | WindowServer 45 %, MenuBarAgent 15 %, netext 14 % |
| `c5-r1-throughput-b-b162` | 08:28:45 | 4 | done | 3.63 → 3.58 | WindowServer 26 %, BiomeAgent 18 % |
| `c5-r1-throughput-b-b170` | 08:28:51 | 4 | done | 3.58 → 4.90 | WindowServer 38 %, BiomeAgent 18 %, MenuBarAgent 13 % |
| `c5-r2-throughput-lokyr-162` | 08:28:57 | 5 | done | 4.59 → 4.46 | WindowServer 28 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 14 % |
| `c5-r2-throughput-lokyr-170` | 08:29:04 | 5 | done | 4.46 → 4.42 | WindowServer 44 %, MenuBarAgent 15 %, jetbrains-toolbox 13 % |
| `c5-r2-throughput-b-b162` | 08:29:10 | 4 | done | 4.42 → 4.47 | WindowServer 26 %, MenuBarAgent 13 % |
| `c5-r2-throughput-b-b170` | 08:29:17 | 4 | done | 4.19 → 4.33 | WindowServer 44 %, Code Helper (Renderer) 16 % |
| `c6-r1-throughput-lokyr-170` | 08:29:23 | 4 | done | 4.33 → 4.31 | WindowServer 45 %, Google Chrome Helper (Aperitif Renderer) 26 %, MenuBarAgent 13 % |
| `c6-r1-throughput-b-b162` | 08:29:30 | 4 | done | 4.31 → 4.20 | WindowServer 26 %, netext 18 %, BiomeAgent 17 % |
| `c6-r1-throughput-b-b170` | 08:29:36 | 4 | done | 4.20 → 5.23 | WindowServer 41 % |
| `c6-r1-throughput-lokyr-162` | 08:29:42 | 4 | done | 4.89 → 5.62 | WindowServer 26 %, MenuBarAgent 14 %, netext 13 % |
| `c6-r2-throughput-lokyr-170` | 08:29:48 | 5 | done | 5.62 → 5.41 | WindowServer 45 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 14 % |
| `c6-r2-throughput-b-b162` | 08:29:55 | 4 | done | 5.41 → 5.69 | WindowServer 25 %, BiomeAgent 16 %, netext 10 % |
| `c6-r2-throughput-b-b170` | 08:30:02 | 5 | done | 5.32 → 5.32 | WindowServer 45 %, selfservice 24 %, wdavdaemon_unprivileged 16 % |
| `c6-r2-throughput-lokyr-162` | 08:30:08 | 5 | done | 5.61 → 5.56 | WindowServer 27 %, BiomeAgent 21 %, wdavdaemon_unprivileged 20 % |
| `c7-r1-throughput-b-b162` | 08:30:15 | 4 | done | 5.56 → 5.36 | WindowServer 24 %, netext 20 %, wdavdaemon_unprivileged 15 % |
| `c7-r1-throughput-b-b170` | 08:30:21 | 4 | done | 5.36 → 5.25 | BackgroundShortcutRunner 63 %, WindowServer 42 %, siriactionsd 28 % |
| `c7-r1-throughput-lokyr-162` | 08:30:28 | 4 | done | 4.99 → 4.83 | WindowServer 16 % |
| `c7-r1-throughput-lokyr-170` | 08:30:34 | 5 | done | 4.83 → 4.68 | WindowServer 41 %, wdavdaemon_unprivileged 19 %, BiomeAgent 17 % |
| `c7-r2-throughput-b-b162` | 08:30:40 | 6 | done | 4.68 → 4.39 | WindowServer 25 %, netext 22 %, MenuBarAgent 13 % |
| `c7-r2-throughput-b-b170` | 08:30:48 | 5 | done | 4.52 → 4.56 | WindowServer 41 %, wdavdaemon_unprivileged 17 %, BiomeAgent 16 % |
| `c7-r2-throughput-lokyr-162` | 08:30:55 | 4 | done | 4.56 → 4.51 | WindowServer 26 %, netext 22 %, MenuBarAgent 14 % |
| `c7-r2-throughput-lokyr-170` | 08:31:01 | 5 | done | 4.51 → 4.71 | WindowServer 39 %, wdavdaemon_unprivileged 24 %, BiomeAgent 20 % |
| `c8-r1-throughput-b-b170` | 08:31:08 | 4 | done | 4.41 → 4.22 | WindowServer 41 %, BiomeAgent 18 %, netext 15 % |
| `c8-r1-throughput-lokyr-162` | 08:31:14 | 4 | done | 4.22 → 4.12 | WindowServer 24 %, BiomeAgent 16 %, MenuBarAgent 16 % |
| `c8-r1-throughput-lokyr-170` | 08:31:21 | 4 | done | 4.12 → 4.35 | WindowServer 43 %, BiomeAgent 18 %, wdavdaemon_unprivileged 18 % |
| `c8-r1-throughput-b-b162` | 08:31:27 | 4 | done | 4.08 → 4.08 | WindowServer 23 %, BiomeAgent 18 % |
| `c8-r2-throughput-b-b170` | 08:31:33 | 4 | done | 4.00 → 3.92 | WindowServer 41 % |
| `c8-r2-throughput-lokyr-162` | 08:31:39 | 5 | done | 3.92 → 3.84 | WindowServer 26 %, wdavdaemon_unprivileged 16 %, BiomeAgent 15 % |
| `c8-r2-throughput-lokyr-170` | 08:31:46 | 5 | done | 3.84 → 3.53 | WindowServer 46 %, wdavdaemon_unprivileged 20 %, BiomeAgent 18 % |
| `c8-r2-throughput-b-b162` | 08:31:53 | 5 | done | 3.33 → 3.54 | WindowServer 26 %, BiomeAgent 19 %, wdavdaemon 11 % |
