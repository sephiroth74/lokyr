# ttybench session bisect-2-2026-12-11-0907

Measured from 2026-12-11 09:08 to 09:17 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 80 runs: 80 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| b-c2 | 1.6.2 (202612011738) |
| b-e1 | 1.6.2 (202612011840) |
| b-e2 | 1.6.2 (202612012012) |
| b-e3 | 1.6.2 (202612020719) |
| b-c3 | 1.6.2 (202612020838) |

## A/B: b-c3 against b-c2

Each metric's median of A, b-c2, and of B, b-c3, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), text plain | 311.6 | 302.1 | -9.5 (-3.0 %) | -13.1 … -5.3 | **worse** |
| throughput · Its rate to the last write (MiB/s), text colors | 282.0 | 279.5 | -2.5 (-0.9 %) | -5.2 … +2.0 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text plain | 311.4 | 302.0 | -9.5 (-3.0 %) | -13.2 … -5.3 | **worse** |
| throughput · Its rate to the quiet (MiB/s), text colors | 281.9 | 279.2 | -2.7 (-0.9 %) | -5.9 … +1.4 | within the noise |

## throughput

### Its rate to the last write (MiB/s), text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-c2 | 311.6 | 307.7 … 315.1 | 315.8 | 310.8 ± 4.9 | 301.0 … 316.0 | 8 (8) | 307.7, 316.0, 311.7, 301.0, 309.2, 314.2, 315.4, 311.5 |
| b-e1 | 314.5 | 306.3 … 316.5 | 316.8 | 311.0 ± 8.3 | 292.9 … 317.0 | 8 (8) | 317.0, 316.4, 316.0, 313.0, 310.1, 306.3, 292.9, 316.6 |
| b-e2 | 312.6 | 310.8 … 316.9 | 317.7 | 313.2 ± 3.9 | 306.4 … 318.0 | 8 (8) | 311.5, 306.4, 316.8, 310.8, 316.9, 311.4, 318.0, 313.7 |
| b-e3 | 313.7 | 308.3 … 316.3 | 317.7 | 312.7 ± 4.4 | 305.6 … 318.2 | 8 (8) | 312.9, 311.1, 307.5, 314.8, 318.2, 314.4, 305.6, 316.8 |
| b-c3 | 302.1 | 301.7 … 304.1 | 305.2 | 302.6 ± 1.7 | 300.2 … 305.8 | 8 (8) | 305.8, 304.1, 301.7, 301.8, 302.0, 302.6, 302.3, 300.2 |

### Its rate to the last write (MiB/s), text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-c2 | 282.0 | 277.4 … 284.7 | 284.8 | 280.7 ± 5.0 | 269.8 … 284.8 | 8 (8) | 281.4, 284.7, 277.4, 284.8, 282.3, 269.8, 283.7, 281.7 |
| b-e1 | 284.9 | 282.6 … 285.5 | 285.7 | 284.2 ± 1.9 | 280.7 … 285.8 | 8 (8) | 285.8, 284.5, 284.1, 285.5, 280.7, 285.5, 285.3, 281.8 |
| b-e2 | 282.4 | 278.5 … 284.2 | 285.6 | 281.6 ± 3.4 | 275.6 … 286.3 | 8 (8) | 280.7, 275.6, 284.2, 278.5, 282.4, 283.2, 282.4, 286.3 |
| b-e3 | 283.2 | 280.7 … 285.7 | 285.8 | 283.0 ± 2.5 | 278.3 … 285.9 | 8 (8) | 285.9, 278.3, 280.6, 285.7, 283.0, 283.3, 283.1, 284.1 |
| b-c3 | 279.5 | 279.1 … 279.9 | 280.2 | 278.8 ± 2.4 | 272.9 … 280.4 | 8 (8) | 279.4, 279.1, 279.4, 280.4, 279.7, 279.6, 279.9, 272.9 |

### Its rate to the quiet (MiB/s), text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-c2 | 311.4 | 307.6 … 314.9 | 315.6 | 310.7 ± 4.9 | 300.8 … 315.8 | 8 (8) | 307.6, 315.8, 311.6, 300.8, 309.1, 314.1, 315.3, 311.3 |
| b-e1 | 314.4 | 306.2 … 316.4 | 316.7 | 310.9 ± 8.2 | 292.7 … 316.8 | 8 (8) | 316.8, 316.2, 315.9, 312.8, 309.9, 306.2, 292.7, 316.5 |
| b-e2 | 312.5 | 310.6 … 316.8 | 317.5 | 313.1 ± 3.9 | 306.2 … 317.9 | 8 (8) | 311.4, 306.2, 316.6, 310.6, 316.8, 311.3, 317.9, 313.6 |
| b-e3 | 313.5 | 308.2 … 316.2 | 317.6 | 312.5 ± 4.4 | 305.5 … 318.1 | 8 (8) | 312.7, 310.9, 307.4, 314.7, 318.1, 314.3, 305.5, 316.6 |
| b-c3 | 302.0 | 301.6 … 304.0 | 305.1 | 302.4 ± 1.7 | 300.0 … 305.7 | 8 (8) | 305.7, 304.0, 301.6, 301.6, 301.8, 302.4, 302.1, 300.0 |

### Its rate to the quiet (MiB/s), text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-c2 | 281.9 | 277.3 … 284.6 | 284.7 | 280.6 ± 5.0 | 269.7 … 284.7 | 8 (8) | 281.3, 284.6, 277.3, 284.7, 282.2, 269.7, 283.6, 281.6 |
| b-e1 | 284.8 | 282.5 … 285.4 | 285.6 | 284.0 ± 1.9 | 280.6 … 285.7 | 8 (8) | 285.7, 284.4, 284.0, 285.4, 280.6, 285.4, 285.2, 281.7 |
| b-e2 | 282.2 | 278.3 … 284.0 | 285.4 | 281.5 ± 3.4 | 275.4 … 286.2 | 8 (8) | 280.5, 275.4, 284.0, 278.3, 282.3, 283.1, 282.2, 286.2 |
| b-e3 | 283.1 | 280.5 … 285.5 | 285.7 | 282.9 ± 2.5 | 278.2 … 285.8 | 8 (8) | 285.8, 278.2, 280.5, 285.5, 282.8, 283.2, 283.0, 284.0 |
| b-c3 | 279.2 | 277.6 … 279.7 | 280.0 | 278.3 ± 2.4 | 272.8 … 280.2 | 8 (8) | 277.8, 279.0, 277.6, 280.2, 279.6, 279.5, 279.7, 272.8 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-b-c2` | 09:08:33 | 4 | done | 2.97 → 2.97 | WindowServer 19 % |
| `c1-r1-throughput-b-e1` | 09:08:39 | 4 | done | 2.97 → 2.97 | WindowServer 25 %, BiomeAgent 19 %, netext 19 % |
| `c1-r1-throughput-b-e2` | 09:08:45 | 4 | done | 2.97 → 2.90 | WindowServer 26 %, MenuBarAgent 14 % |
| `c1-r1-throughput-b-e3` | 09:08:52 | 4 | done | 2.98 → 3.06 | WindowServer 26 %, BiomeAgent 19 %, netext 14 % |
| `c1-r1-throughput-b-c3` | 09:08:58 | 4 | done | 3.06 → 3.22 | WindowServer 43 %, BiomeAgent 18 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-throughput-b-c2` | 09:09:04 | 5 | done | 3.22 → 3.36 | Google Chrome Helper (Aperitif Renderer) 46 %, wdavdaemon_unprivileged 29 %, WindowServer 23 % |
| `c1-r2-throughput-b-e1` | 09:09:11 | 4 | done | 3.17 → 3.17 | WindowServer 27 %, MenuBarAgent 13 % |
| `c1-r2-throughput-b-e2` | 09:09:17 | 4 | done | 3.00 → 3.08 | WindowServer 20 % |
| `c1-r2-throughput-b-e3` | 09:09:24 | 4 | done | 3.08 → 3.15 | WindowServer 21 % |
| `c1-r2-throughput-b-c3` | 09:09:30 | 5 | done | 3.15 → 3.46 | WindowServer 43 %, BiomeAgent 22 %, wdavdaemon_unprivileged 20 % |
| `c2-r1-throughput-b-e1` | 09:09:37 | 4 | done | 3.34 → 3.31 | WindowServer 26 %, BiomeAgent 18 % |
| `c2-r1-throughput-b-e2` | 09:09:43 | 4 | done | 3.31 → 3.37 | WindowServer 27 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c2-r1-throughput-b-e3` | 09:09:50 | 4 | done | 3.37 → 3.18 | WindowServer 28 %, netext 26 %, wdavdaemon_unprivileged 21 % |
| `c2-r1-throughput-b-c3` | 09:09:56 | 4 | done | 3.00 → 3.00 | WindowServer 37 %, BiomeAgent 16 %, MenuBarAgent 12 % |
| `c2-r1-throughput-b-c2` | 09:10:02 | 4 | done | 2.84 → 3.34 | Google Chrome Helper (Aperitif Renderer) 84 %, WindowServer 26 %, wdavdaemon_unprivileged 14 % |
| `c2-r2-throughput-b-e1` | 09:10:08 | 5 | done | 3.34 → 3.39 | WindowServer 27 %, BiomeAgent 19 %, MenuBarAgent 13 % |
| `c2-r2-throughput-b-e2` | 09:10:15 | 5 | done | 3.39 → 3.44 | WindowServer 21 %, netext 20 %, jetbrains-toolbox 18 % |
| `c2-r2-throughput-b-e3` | 09:10:22 | 5 | done | 3.24 → 3.22 | launchd 28 %, WindowServer 27 %, netext 27 % |
| `c2-r2-throughput-b-c3` | 09:10:28 | 4 | done | 3.22 → 3.29 | WindowServer 44 % |
| `c2-r2-throughput-b-c2` | 09:10:35 | 4 | done | 3.29 → 3.26 | WindowServer 28 %, jetbrains-toolbox 18 %, BiomeAgent 16 % |
| `c3-r1-throughput-b-e2` | 09:10:41 | 4 | done | 3.08 → 3.08 | WindowServer 28 %, BiomeAgent 17 %, wdavdaemon_unprivileged 17 % |
| `c3-r1-throughput-b-e3` | 09:10:47 | 4 | done | 2.83 → 2.77 | netext 28 %, WindowServer 28 %, wdavdaemon_unprivileged 16 % |
| `c3-r1-throughput-b-c3` | 09:10:54 | 4 | done | 2.77 → 2.79 | WindowServer 42 %, wdavdaemon_unprivileged 18 %, BiomeAgent 17 % |
| `c3-r1-throughput-b-c2` | 09:11:00 | 4 | done | 2.79 → 3.28 | WindowServer 27 %, wdavdaemon_unprivileged 21 %, BiomeAgent 20 % |
| `c3-r1-throughput-b-e1` | 09:11:06 | 4 | done | 3.18 → 3.18 | WindowServer 26 %, netext 22 %, BiomeAgent 19 % |
| `c3-r2-throughput-b-e2` | 09:11:13 | 5 | done | 3.17 → 3.31 | WindowServer 29 %, wdavdaemon_unprivileged 19 %, BiomeAgent 16 % |
| `c3-r2-throughput-b-e3` | 09:11:19 | 5 | done | 3.31 → 3.37 | WindowServer 29 %, wdavdaemon_unprivileged 19 %, BiomeAgent 15 % |
| `c3-r2-throughput-b-c3` | 09:11:26 | 5 | done | 3.37 → 3.42 | WindowServer 49 %, MenuBarAgent 13 %, com.apple.quicklook.ThumbnailsAgent 12 % |
| `c3-r2-throughput-b-c2` | 09:11:33 | 5 | done | 3.22 → 3.21 | WindowServer 28 %, BiomeAgent 20 %, wdavdaemon 12 % |
| `c3-r2-throughput-b-e1` | 09:11:39 | 4 | done | 3.21 → 3.35 | WindowServer 28 %, wdavdaemon_unprivileged 20 %, BiomeAgent 18 % |
| `c4-r1-throughput-b-e3` | 09:11:46 | 4 | done | 3.35 → 3.80 | jetbrains-toolbox 32 %, WindowServer 26 %, netext 12 % |
| `c4-r1-throughput-b-c3` | 09:11:52 | 4 | done | 3.58 → 3.61 | WindowServer 44 %, launchd 31 %, wdavdaemon_unprivileged 17 % |
| `c4-r1-throughput-b-c2` | 09:11:58 | 4 | done | 3.61 → 3.64 | Google Chrome Helper (Aperitif Renderer) 43 %, WindowServer 26 %, BiomeAgent 18 % |
| `c4-r1-throughput-b-e1` | 09:12:05 | 4 | done | 3.64 → 3.59 | WindowServer 27 %, BiomeAgent 17 %, wdavdaemon_unprivileged 17 % |
| `c4-r1-throughput-b-e2` | 09:12:11 | 4 | done | 3.59 → 3.54 | WindowServer 16 % |
| `c4-r2-throughput-b-e3` | 09:12:17 | 4 | done | 3.34 → 3.55 | WindowServer 29 %, wdavdaemon_unprivileged 17 %, MenuBarAgent 17 % |
| `c4-r2-throughput-b-c3` | 09:12:24 | 5 | done | 3.55 → 3.59 | WindowServer 45 %, BiomeAgent 19 %, wdavdaemon_unprivileged 19 % |
| `c4-r2-throughput-b-c2` | 09:12:30 | 4 | done | 3.59 → 3.54 | WindowServer 29 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 16 % |
| `c4-r2-throughput-b-e1` | 09:12:37 | 4 | done | 3.42 → 3.42 | WindowServer 28 %, netext 18 %, MenuBarAgent 15 % |
| `c4-r2-throughput-b-e2` | 09:12:43 | 5 | done | 3.46 → 3.42 | netext 35 %, WindowServer 28 %, wdavdaemon_unprivileged 23 % |
| `c5-r1-throughput-b-c3` | 09:12:50 | 4 | done | 3.42 → 3.47 | WindowServer 53 %, MenuBarAgent 13 % |
| `c5-r1-throughput-b-c2` | 09:12:56 | 4 | done | 3.47 → 3.35 | jetbrains-toolbox 31 %, WindowServer 27 %, netext 19 % |
| `c5-r1-throughput-b-e1` | 09:13:02 | 4 | done | 3.16 → 3.07 | WindowServer 28 %, wdavdaemon_unprivileged 19 %, BiomeAgent 18 % |
| `c5-r1-throughput-b-e2` | 09:13:09 | 4 | done | 3.07 → 3.15 | WindowServer 26 %, wdavdaemon_unprivileged 16 %, BiomeAgent 15 % |
| `c5-r1-throughput-b-e3` | 09:13:15 | 4 | done | 3.15 → 3.13 | WindowServer 27 %, MenuBarAgent 14 % |
| `c5-r2-throughput-b-c3` | 09:13:21 | 5 | done | 3.13 → 3.04 | WindowServer 47 %, MenuBarAgent 15 % |
| `c5-r2-throughput-b-c2` | 09:13:28 | 5 | done | 2.88 → 2.89 | WindowServer 27 %, wdavdaemon_unprivileged 16 %, BiomeAgent 13 % |
| `c5-r2-throughput-b-e1` | 09:13:34 | 5 | done | 2.89 → 2.98 | WindowServer 26 %, BiomeAgent 20 %, wdavdaemon_unprivileged 20 % |
| `c5-r2-throughput-b-e2` | 09:13:41 | 5 | done | 2.98 → 2.74 | WindowServer 29 %, MenuBarAgent 14 %, wdavdaemon_unprivileged 13 % |
| `c5-r2-throughput-b-e3` | 09:13:47 | 5 | done | 2.68 → 2.70 | WindowServer 26 %, wdavdaemon_unprivileged 18 %, BiomeAgent 17 % |
| `c6-r1-throughput-b-c2` | 09:13:54 | 4 | done | 2.70 → 2.73 | netext 27 %, WindowServer 25 %, MenuBarAgent 14 % |
| `c6-r1-throughput-b-e1` | 09:14:00 | 4 | done | 2.73 → 2.83 | WindowServer 24 %, BiomeAgent 16 %, wdavdaemon 10 % |
| `c6-r1-throughput-b-e2` | 09:14:06 | 4 | done | 2.76 → 2.76 | jetbrains-toolbox 41 %, WindowServer 27 %, wdavdaemon_unprivileged 16 % |
| `c6-r1-throughput-b-e3` | 09:14:13 | 4 | done | 2.70 → 2.81 | netext 27 %, WindowServer 24 %, BiomeAgent 15 % |
| `c6-r1-throughput-b-c3` | 09:14:19 | 4 | done | 2.81 → 2.82 | WindowServer 42 %, wdavdaemon_unprivileged 18 %, BiomeAgent 18 % |
| `c6-r2-throughput-b-c2` | 09:14:25 | 5 | done | 2.82 → 2.83 | WindowServer 28 %, BiomeAgent 20 %, wdavdaemon_unprivileged 18 % |
| `c6-r2-throughput-b-e1` | 09:14:32 | 4 | done | 2.61 → 2.61 | WindowServer 17 % |
| `c6-r2-throughput-b-e2` | 09:14:38 | 4 | done | 2.48 → 2.60 | WindowServer 28 %, wdavdaemon_unprivileged 16 %, BiomeAgent 16 % |
| `c6-r2-throughput-b-e3` | 09:14:45 | 4 | done | 2.60 → 2.63 | duetexpertd 84 %, WindowServer 26 %, BiomeAgent 17 % |
| `c6-r2-throughput-b-c3` | 09:14:51 | 4 | done | 2.63 → 2.66 | WindowServer 45 %, netext 12 % |
| `c7-r1-throughput-b-e1` | 09:14:58 | 4 | done | 2.61 → 2.88 | jetbrains-toolbox 100 %, netext 32 %, WindowServer 25 % |
| `c7-r1-throughput-b-e2` | 09:15:04 | 4 | done | 2.88 → 2.97 | WindowServer 23 %, MenuBarAgent 12 % |
| `c7-r1-throughput-b-e3` | 09:15:10 | 4 | done | 2.97 → 2.97 | WindowServer 23 %, MenuBarAgent 14 % |
| `c7-r1-throughput-b-c3` | 09:15:17 | 4 | done | 2.81 → 2.81 | WindowServer 43 %, wdavdaemon_unprivileged 17 %, BiomeAgent 16 % |
| `c7-r1-throughput-b-c2` | 09:15:23 | 4 | done | 2.67 → 2.77 | netext 26 %, WindowServer 25 %, Vorssaint 16 % |
| `c7-r2-throughput-b-e1` | 09:15:29 | 4 | done | 2.77 → 3.03 | WindowServer 27 %, MenuBarAgent 13 %, backgroundtaskmanagementd 10 % |
| `c7-r2-throughput-b-e2` | 09:15:36 | 5 | done | 3.03 → 3.11 | WindowServer 27 %, wdavdaemon_enterprise 19 %, wdavdaemon_unprivileged 18 % |
| `c7-r2-throughput-b-e3` | 09:15:42 | 4 | done | 2.94 → 4.31 | WindowServer 24 %, BiomeAgent 15 % |
| `c7-r2-throughput-b-c3` | 09:15:49 | 5 | done | 4.31 → 4.44 | WindowServer 48 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 15 % |
| `c7-r2-throughput-b-c2` | 09:15:55 | 4 | done | 4.44 → 4.57 | WindowServer 25 %, BiomeAgent 17 %, wdavdaemon 10 % |
| `c8-r1-throughput-b-e2` | 09:16:02 | 4 | done | 4.28 → 4.28 | netext 32 %, WindowServer 26 %, wdavdaemon_unprivileged 19 % |
| `c8-r1-throughput-b-e3` | 09:16:08 | 6 | done | 4.02 → 3.86 | WindowServer 28 %, wdavdaemon_unprivileged 17 %, BiomeAgent 17 % |
| `c8-r1-throughput-b-c3` | 09:16:17 | 4 | done | 3.86 → 4.19 | WindowServer 39 %, wdavdaemon_unprivileged 26 %, BiomeAgent 17 % |
| `c8-r1-throughput-b-c2` | 09:16:23 | 4 | done | 4.25 → 4.15 | WindowServer 24 % |
| `c8-r1-throughput-b-e1` | 09:16:29 | 4 | done | 4.15 → 4.46 | WindowServer 26 %, wdavdaemon_unprivileged 16 %, BiomeAgent 14 % |
| `c8-r2-throughput-b-e2` | 09:16:35 | 4 | done | 4.46 → 4.34 | WindowServer 26 %, MenuBarAgent 15 %, wdavdaemon_unprivileged 14 % |
| `c8-r2-throughput-b-e3` | 09:16:42 | 4 | done | 4.34 → 4.56 | WindowServer 26 %, BiomeAgent 14 %, netext 13 % |
| `c8-r2-throughput-b-c3` | 09:16:48 | 5 | done | 4.27 → 4.25 | WindowServer 41 %, netext 12 % |
| `c8-r2-throughput-b-c2` | 09:16:55 | 5 | done | 4.25 → 4.31 | WindowServer 25 %, BiomeAgent 19 %, netext 13 % |
| `c8-r2-throughput-b-e1` | 09:17:01 | 5 | done | 4.31 → 4.28 | WindowServer 27 %, wdavdaemon_unprivileged 25 %, netext 24 % |
