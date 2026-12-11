# ttybench session bisect-1-2026-12-11-0846

Measured from 2026-12-11 08:46 to 08:56 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 96 runs: 96 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| b-b162 | 1.6.2 (202612010909) |
| b-c1 | 1.6.2 (202612011031) |
| b-c2 | 1.6.2 (202612011738) |
| b-c3 | 1.6.2 (202612020838) |
| b-c4 | 1.6.2 (202612021117) |
| b-b170 | 1.7.0 (202612022108) |

## A/B: b-b170 against b-b162

Each metric's median of A, b-b162, and of B, b-b170, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), text plain | 313.5 | 305.0 | -8.4 (-2.7 %) | -12.9 … +0.7 | within the noise |
| throughput · Its rate to the last write (MiB/s), text colors | 285.1 | 277.2 | -7.9 (-2.8 %) | -10.0 … -5.4 | **worse** |
| throughput · Its rate to the quiet (MiB/s), text plain | 313.3 | 304.9 | -8.4 (-2.7 %) | -12.9 … +0.7 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text colors | 285.0 | 277.1 | -7.9 (-2.8 %) | -10.0 … -5.4 | **worse** |

## throughput

### Its rate to the last write (MiB/s), text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-b162 | 313.5 | 309.2 … 317.5 | 320.2 | 313.3 ± 4.8 | 306.4 … 321.6 | 8 (8) | 321.6, 314.4, 313.6, 317.5, 310.3, 309.2, 306.4, 313.3 |
| b-c1 | 309.1 | 305.9 … 313.7 | 315.8 | 309.8 ± 4.5 | 304.9 … 316.9 | 8 (8) | 316.9, 306.5, 313.7, 313.2, 305.2, 311.3, 306.9, 304.9 |
| b-c2 | 309.3 | 305.6 … 310.2 | 312.6 | 308.5 ± 3.3 | 303.0 … 314.0 | 8 (8) | 309.5, 314.0, 309.6, 305.6, 309.0, 307.2, 303.0, 310.2 |
| b-c3 | 301.8 | 298.8 … 306.8 | 307.0 | 302.2 ± 4.1 | 296.5 … 307.1 | 8 (8) | 306.1, 301.9, 306.8, 307.1, 297.7, 299.9, 301.7, 296.5 |
| b-c4 | 303.3 | 298.9 … 309.5 | 310.1 | 303.5 ± 5.0 | 295.8 … 310.5 | 8 (8) | 305.0, 309.5, 298.9, 310.5, 301.5, 301.6, 304.9, 295.8 |
| b-b170 | 305.0 | 302.4 … 312.3 | 313.0 | 306.7 ± 5.0 | 300.8 … 313.4 | 8 (8) | 312.3, 303.0, 311.6, 313.4, 300.8, 304.0, 306.0, 302.2 |

### Its rate to the last write (MiB/s), text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-b162 | 285.1 | 282.7 … 286.2 | 286.7 | 284.5 ± 2.1 | 280.6 … 286.8 | 8 (8) | 286.5, 284.8, 280.6, 285.4, 286.8, 283.4, 285.6, 282.7 |
| b-c1 | 284.2 | 280.7 … 284.8 | 285.1 | 282.9 ± 3.2 | 275.7 … 285.2 | 8 (8) | 284.9, 285.2, 275.7, 283.5, 284.1, 280.7, 284.4, 284.3 |
| b-c2 | 283.5 | 282.2 … 284.9 | 285.3 | 283.1 ± 2.3 | 278.2 … 285.6 | 8 (8) | 283.6, 282.2, 282.6, 278.2, 284.4, 285.6, 284.9, 283.4 |
| b-c3 | 279.0 | 276.3 … 281.5 | 281.8 | 278.8 ± 2.6 | 275.5 … 281.8 | 8 (8) | 281.8, 281.6, 281.1, 275.6, 278.8, 277.2, 275.5, 279.2 |
| b-c4 | 278.2 | 276.6 … 279.4 | 279.9 | 277.6 ± 2.8 | 271.3 … 279.9 | 8 (8) | 276.6, 271.3, 278.4, 279.9, 278.0, 278.9, 279.8, 278.1 |
| b-b170 | 277.2 | 275.6 … 278.3 | 278.9 | 276.3 ± 3.1 | 269.2 … 279.2 | 8 (8) | 269.2, 275.6, 279.2, 278.3, 277.2, 277.8, 275.9, 277.2 |

### Its rate to the quiet (MiB/s), text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-b162 | 313.3 | 309.0 … 317.3 | 320.0 | 313.1 ± 4.8 | 306.2 … 321.5 | 8 (8) | 321.5, 314.3, 313.5, 317.3, 310.1, 309.0, 306.2, 313.1 |
| b-c1 | 308.9 | 305.8 … 313.6 | 315.7 | 309.7 ± 4.5 | 304.7 … 316.8 | 8 (8) | 316.8, 306.4, 313.6, 313.0, 305.1, 311.1, 306.8, 304.7 |
| b-c2 | 309.1 | 305.4 … 310.0 | 312.5 | 308.3 ± 3.3 | 302.8 … 313.8 | 8 (8) | 309.4, 313.8, 309.4, 305.4, 308.8, 307.0, 302.8, 310.0 |
| b-c3 | 301.7 | 298.7 … 306.6 | 306.8 | 302.1 ± 4.1 | 296.3 … 307.0 | 8 (8) | 306.0, 301.8, 306.6, 307.0, 297.5, 299.8, 301.6, 296.3 |
| b-c4 | 303.1 | 298.8 … 309.3 | 309.9 | 303.3 ± 5.0 | 295.7 … 310.3 | 8 (8) | 304.8, 309.3, 298.8, 310.3, 301.3, 301.5, 304.8, 295.7 |
| b-b170 | 304.9 | 302.3 … 312.1 | 312.8 | 306.5 ± 5.0 | 300.7 … 313.2 | 8 (8) | 312.1, 302.9, 311.4, 313.2, 300.7, 303.9, 305.9, 302.0 |

### Its rate to the quiet (MiB/s), text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-b162 | 285.0 | 282.5 … 286.1 | 286.6 | 284.4 ± 2.1 | 280.5 … 286.7 | 8 (8) | 286.4, 284.7, 280.5, 285.3, 286.7, 283.3, 285.5, 282.5 |
| b-c1 | 284.1 | 280.6 … 284.7 | 285.0 | 282.8 ± 3.2 | 275.6 … 285.1 | 8 (8) | 284.8, 285.1, 275.6, 283.4, 284.0, 280.6, 284.3, 284.2 |
| b-c2 | 283.4 | 282.0 … 284.8 | 285.2 | 283.0 ± 2.3 | 278.1 … 285.4 | 8 (8) | 283.5, 282.0, 282.5, 278.1, 284.3, 285.4, 284.8, 283.3 |
| b-c3 | 278.8 | 276.2 … 281.3 | 281.6 | 278.7 ± 2.6 | 275.3 … 281.7 | 8 (8) | 281.7, 281.5, 280.9, 275.5, 278.6, 277.0, 275.3, 279.0 |
| b-c4 | 278.0 | 276.4 … 278.8 | 279.4 | 277.3 ± 2.6 | 271.2 … 279.8 | 8 (8) | 276.4, 271.2, 278.2, 279.8, 277.9, 278.8, 278.1, 278.0 |
| b-b170 | 277.1 | 275.4 … 278.2 | 278.8 | 276.2 ± 3.1 | 269.1 … 279.1 | 8 (8) | 269.1, 275.4, 279.1, 278.2, 277.1, 277.6, 275.8, 277.1 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-b-b162` | 08:46:37 | 4 | done | 5.15 → 4.98 | netext 32 %, WindowServer 25 %, Code Helper (Renderer) 19 % |
| `c1-r1-throughput-b-c1` | 08:46:43 | 4 | done | 4.98 → 4.74 | jetbrains-toolbox 36 %, WindowServer 25 %, MenuBarAgent 12 % |
| `c1-r1-throughput-b-c2` | 08:46:50 | 4 | done | 4.74 → 4.76 | WindowServer 26 %, MenuBarAgent 16 %, Code Helper (Renderer) 12 % |
| `c1-r1-throughput-b-c3` | 08:46:56 | 4 | done | 4.76 → 5.34 | WindowServer 45 %, netext 30 %, MenuBarAgent 14 % |
| `c1-r1-throughput-b-c4` | 08:47:02 | 4 | done | 5.23 → 5.05 | WindowServer 40 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 19 % |
| `c1-r1-throughput-b-b170` | 08:47:08 | 4 | done | 5.05 → 5.05 | WindowServer 39 %, BiomeAgent 15 %, MenuBarAgent 14 % |
| `c1-r2-throughput-b-b162` | 08:47:15 | 4 | done | 5.05 → 4.88 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-throughput-b-c1` | 08:47:21 | 4 | done | 4.57 → 4.57 | WindowServer 18 % |
| `c1-r2-throughput-b-c2` | 08:47:28 | 5 | done | 4.37 → 4.34 | WindowServer 24 %, MenuBarAgent 14 %, BiomeAgent 13 % |
| `c1-r2-throughput-b-c3` | 08:47:34 | 5 | done | 4.34 → 4.31 | WindowServer 43 %, Code Helper (Renderer) 22 %, MenuBarAgent 18 % |
| `c1-r2-throughput-b-c4` | 08:47:41 | 5 | done | 4.31 → 4.44 | WindowServer 46 %, MenuBarAgent 18 %, Code Helper (Renderer) 15 % |
| `c1-r2-throughput-b-b170` | 08:47:47 | 5 | done | 4.09 → 4.24 | WindowServer 46 %, Code Helper (Renderer) 18 %, MenuBarAgent 17 % |
| `c2-r1-throughput-b-c1` | 08:47:54 | 4 | done | 4.24 → 4.14 | WindowServer 24 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c2-r1-throughput-b-c2` | 08:48:01 | 4 | done | 4.14 → 4.13 | WindowServer 26 %, Code Helper (Renderer) 20 %, MenuBarAgent 20 % |
| `c2-r1-throughput-b-c3` | 08:48:07 | 4 | done | 3.88 → 3.88 | WindowServer 37 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 16 % |
| `c2-r1-throughput-b-c4` | 08:48:13 | 4 | done | 3.65 → 3.84 | WindowServer 38 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 19 % |
| `c2-r1-throughput-b-b170` | 08:48:19 | 4 | done | 3.84 → 4.33 | WindowServer 43 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
| `c2-r1-throughput-b-b162` | 08:48:26 | 4 | done | 4.33 → 3.98 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c2-r2-throughput-b-c1` | 08:48:32 | 5 | done | 3.82 → 4.40 | WindowServer 25 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 16 % |
| `c2-r2-throughput-b-c2` | 08:48:38 | 4 | done | 4.40 → 4.37 | WindowServer 22 % |
| `c2-r2-throughput-b-c3` | 08:48:45 | 5 | done | 4.37 → 4.26 | WindowServer 44 %, MenuBarAgent 12 %, netext 10 % |
| `c2-r2-throughput-b-c4` | 08:48:52 | 5 | done | 4.00 → 4.00 | BackgroundShortcutRunner 97 %, duetexpertd 80 %, WindowServer 44 % |
| `c2-r2-throughput-b-b170` | 08:48:58 | 5 | done | 4.56 → 4.43 | WindowServer 42 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 23 % |
| `c2-r2-throughput-b-b162` | 08:49:05 | 4 | done | 4.43 → 4.40 | BackgroundShortcutRunner 65 %, siriactionsd 27 %, WindowServer 17 % |
| `c3-r1-throughput-b-c2` | 08:49:11 | 4 | done | 4.40 → 4.28 | WindowServer 13 % |
| `c3-r1-throughput-b-c3` | 08:49:18 | 4 | done | 4.02 → 3.94 | WindowServer 40 % |
| `c3-r1-throughput-b-c4` | 08:49:24 | 4 | done | 3.94 → 4.26 | WindowServer 45 %, netext 17 % |
| `c3-r1-throughput-b-b170` | 08:49:30 | 4 | done | 4.26 → 4.32 | WindowServer 44 %, MenuBarAgent 15 %, Code Helper (Renderer) 12 % |
| `c3-r1-throughput-b-b162` | 08:49:36 | 4 | done | 4.32 → 4.22 | WindowServer 27 %, Code Helper (Renderer) 23 %, MenuBarAgent 16 % |
| `c3-r1-throughput-b-c1` | 08:49:43 | 4 | done | 5.08 → 4.99 | WindowServer 24 %, BiomeAgent 16 %, netext 14 % |
| `c3-r2-throughput-b-c2` | 08:49:49 | 5 | done | 4.99 → 4.91 | WindowServer 26 %, Code Helper (Renderer) 24 %, MenuBarAgent 19 % |
| `c3-r2-throughput-b-c3` | 08:49:55 | 4 | done | 4.91 → 4.84 | WindowServer 47 %, jetbrains-toolbox 18 %, MenuBarAgent 10 % |
| `c3-r2-throughput-b-c4` | 08:50:02 | 5 | done | 4.53 → 4.53 | Code Helper (Renderer) 104 %, WindowServer 44 %, wdavdaemon_unprivileged 19 % |
| `c3-r2-throughput-b-b170` | 08:50:09 | 4 | done | 4.33 → 4.22 | WindowServer 41 % |
| `c3-r2-throughput-b-b162` | 08:50:15 | 5 | done | 4.22 → 4.69 | wdavdaemon_unprivileged 151 %, Code Helper (Renderer) 107 %, wdavdaemon_enterprise 32 % |
| `c3-r2-throughput-b-c1` | 08:50:22 | 5 | done | 4.31 → 4.31 | launchd 41 %, wdavdaemon_unprivileged 39 %, WindowServer 27 % |
| `c4-r1-throughput-b-c3` | 08:50:28 | 4 | done | 3.96 → 3.89 | WindowServer 44 %, MenuBarAgent 16 %, Code Helper (Renderer) 13 % |
| `c4-r1-throughput-b-c4` | 08:50:35 | 4 | done | 3.89 → 3.98 | WindowServer 42 %, netext 26 %, Code Helper (Renderer) 23 % |
| `c4-r1-throughput-b-b170` | 08:50:41 | 4 | done | 3.98 → 4.14 | WindowServer 43 %, Code Helper (Renderer) 19 %, MenuBarAgent 16 % |
| `c4-r1-throughput-b-b162` | 08:50:47 | 4 | done | 4.45 → 4.45 | WindowServer 27 %, Code Helper (Renderer) 18 %, MenuBarAgent 18 % |
| `c4-r1-throughput-b-c1` | 08:50:53 | 4 | done | 4.17 → 4.00 | WindowServer 25 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c4-r1-throughput-b-c2` | 08:50:59 | 4 | done | 4.00 → 3.92 | WindowServer 24 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 18 % |
| `c4-r2-throughput-b-c3` | 08:51:06 | 5 | done | 3.92 → 3.92 | WindowServer 45 %, wdavdaemon_unprivileged 18 %, Code Helper (Renderer) 18 % |
| `c4-r2-throughput-b-c4` | 08:51:12 | 5 | done | 3.77 → 6.03 | WindowServer 43 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
| `c4-r2-throughput-b-b170` | 08:51:19 | 5 | done | 6.03 → 5.79 | WindowServer 42 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 20 % |
| `c4-r2-throughput-b-b162` | 08:51:26 | 4 | done | 5.79 → 5.56 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 21 % |
| `c4-r2-throughput-b-c1` | 08:51:32 | 4 | done | 5.20 → 5.20 | WindowServer 26 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 20 % |
| `c4-r2-throughput-b-c2` | 08:51:39 | 5 | done | 4.86 → 4.71 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
| `c5-r1-throughput-b-c4` | 08:51:45 | 4 | done | 4.71 → 4.57 | WindowServer 46 %, netext 28 %, Code Helper (Renderer) 15 % |
| `c5-r1-throughput-b-b170` | 08:51:52 | 4 | done | 4.57 → 4.45 | WindowServer 43 %, Code Helper (Renderer) 24 %, BiomeAgent 20 % |
| `c5-r1-throughput-b-b162` | 08:51:58 | 4 | done | 4.09 → 4.00 | Code Helper (Renderer) 92 %, WindowServer 26 %, MenuBarAgent 15 % |
| `c5-r1-throughput-b-c1` | 08:52:04 | 4 | done | 4.00 → 3.92 | WindowServer 29 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 19 % |
| `c5-r1-throughput-b-c2` | 08:52:11 | 4 | done | 3.92 → 3.85 | WindowServer 26 %, BiomeAgent 15 %, MenuBarAgent 13 % |
| `c5-r1-throughput-b-c3` | 08:52:17 | 4 | done | 3.85 → 4.10 | WindowServer 38 %, BiomeAgent 15 %, MenuBarAgent 14 % |
| `c5-r2-throughput-b-c4` | 08:52:23 | 5 | done | 3.93 → 3.86 | WindowServer 47 %, MenuBarAgent 12 %, wdavdaemon_unprivileged 10 % |
| `c5-r2-throughput-b-b170` | 08:52:30 | 5 | done | 3.86 → 3.87 | WindowServer 46 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
| `c5-r2-throughput-b-b162` | 08:52:36 | 4 | done | 3.87 → 3.80 | WindowServer 26 %, MenuBarAgent 19 %, Code Helper (Renderer) 18 % |
| `c5-r2-throughput-b-c1` | 08:52:43 | 4 | done | 3.49 → 3.45 | WindowServer 21 %, netext 10 % |
| `c5-r2-throughput-b-c2` | 08:52:49 | 4 | done | 3.45 → 3.50 | WindowServer 22 %, netext 14 % |
| `c5-r2-throughput-b-c3` | 08:52:56 | 5 | done | 3.50 → 3.54 | Code Helper (Renderer) 99 %, WindowServer 42 %, wdavdaemon_unprivileged 18 % |
| `c6-r1-throughput-b-b170` | 08:53:02 | 4 | done | 3.33 → 3.33 | WindowServer 41 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 21 % |
| `c6-r1-throughput-b-b162` | 08:53:09 | 4 | done | 3.23 → 3.21 | WindowServer 24 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c6-r1-throughput-b-c1` | 08:53:15 | 4 | done | 3.21 → 3.19 | WindowServer 25 %, MenuBarAgent 17 %, netext 11 % |
| `c6-r1-throughput-b-c2` | 08:53:21 | 4 | done | 3.19 → 3.10 | netext 28 %, WindowServer 25 %, BiomeAgent 18 % |
| `c6-r1-throughput-b-c3` | 08:53:28 | 4 | done | 3.01 → 3.01 | WindowServer 45 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 16 % |
| `c6-r1-throughput-b-c4` | 08:53:34 | 4 | done | 2.77 → 2.87 | WindowServer 38 %, BiomeAgent 15 %, MenuBarAgent 13 % |
| `c6-r2-throughput-b-b170` | 08:53:40 | 5 | done | 2.87 → 2.88 | WindowServer 42 %, MenuBarAgent 16 %, Code Helper (Renderer) 12 % |
| `c6-r2-throughput-b-b162` | 08:53:47 | 4 | done | 2.88 → 3.05 | WindowServer 17 %, Google Chrome Helper (Aperitif Renderer) 11 % |
| `c6-r2-throughput-b-c1` | 08:53:53 | 4 | done | 2.88 → 2.89 | WindowServer 21 % |
| `c6-r2-throughput-b-c2` | 08:54:00 | 4 | done | 2.89 → 3.06 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
| `c6-r2-throughput-b-c3` | 08:54:06 | 5 | done | 3.06 → 3.06 | WindowServer 40 %, Code Helper (Renderer) 23 %, BiomeAgent 15 % |
| `c6-r2-throughput-b-c4` | 08:54:13 | 5 | done | 2.89 → 3.78 | WindowServer 43 %, MenuBarAgent 14 %, Code Helper (Renderer) 12 % |
| `c7-r1-throughput-b-b162` | 08:54:20 | 4 | done | 3.78 → 3.72 | netext 26 %, WindowServer 24 %, BiomeAgent 20 % |
| `c7-r1-throughput-b-c1` | 08:54:26 | 4 | done | 3.72 → 3.74 | WindowServer 22 %, BiomeAgent 16 %, MenuBarAgent 13 % |
| `c7-r1-throughput-b-c2` | 08:54:32 | 4 | done | 3.74 → 3.92 | WindowServer 25 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 18 % |
| `c7-r1-throughput-b-c3` | 08:54:38 | 4 | done | 3.69 → 3.55 | WindowServer 44 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 20 % |
| `c7-r1-throughput-b-c4` | 08:54:45 | 4 | done | 3.55 → 3.59 | WindowServer 44 %, Code Helper (Renderer) 19 %, wdavdaemon_unprivileged 18 % |
| `c7-r1-throughput-b-b170` | 08:54:51 | 4 | done | 3.59 → 3.54 | Code Helper (Renderer) 85 %, WindowServer 47 %, MenuBarAgent 16 % |
| `c7-r2-throughput-b-b162` | 08:54:57 | 4 | done | 3.54 → 4.22 | WindowServer 27 %, MenuBarAgent 16 %, Code Helper (Renderer) 11 % |
| `c7-r2-throughput-b-c1` | 08:55:04 | 5 | done | 3.96 → 3.96 | WindowServer 27 %, BiomeAgent 14 %, MenuBarAgent 12 % |
| `c7-r2-throughput-b-c2` | 08:55:10 | 4 | done | 3.96 → 3.88 | WindowServer 27 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 20 % |
| `c7-r2-throughput-b-c3` | 08:55:17 | 5 | done | 3.88 → 3.81 | Code Helper (Renderer) 66 %, WindowServer 43 %, BiomeAgent 22 % |
| `c7-r2-throughput-b-c4` | 08:55:24 | 5 | done | 3.51 → 3.55 | WindowServer 45 %, MenuBarAgent 19 %, Code Helper (Renderer) 19 % |
| `c7-r2-throughput-b-b170` | 08:55:30 | 5 | done | 3.55 → 3.58 | WindowServer 45 %, Code Helper (Renderer) 19 %, MenuBarAgent 17 % |
| `c8-r1-throughput-b-c1` | 08:55:37 | 4 | done | 3.58 → 3.54 | WindowServer 24 %, netext 10 % |
| `c8-r1-throughput-b-c2` | 08:55:43 | 4 | done | 3.25 → 3.25 | WindowServer 28 %, MenuBarAgent 17 %, Code Helper (Renderer) 12 % |
| `c8-r1-throughput-b-c3` | 08:55:49 | 4 | done | 3.23 → 3.29 | WindowServer 44 %, MenuBarAgent 16 %, Code Helper (Renderer) 15 % |
| `c8-r1-throughput-b-c4` | 08:55:56 | 4 | done | 3.29 → 3.27 | WindowServer 45 %, MenuBarAgent 17 %, Code Helper (Renderer) 11 % |
| `c8-r1-throughput-b-b170` | 08:56:02 | 4 | done | 3.27 → 3.25 | WindowServer 38 %, MenuBarAgent 15 %, BiomeAgent 15 % |
| `c8-r1-throughput-b-b162` | 08:56:08 | 4 | done | 3.07 → 3.07 | Code Helper (Renderer) 38 %, WindowServer 27 %, Code Helper (Renderer) 22 % |
| `c8-r2-throughput-b-c1` | 08:56:15 | 4 | done | 3.06 → 3.06 | WindowServer 25 %, Code Helper (Renderer) 22 %, wdavdaemon_unprivileged 18 % |
| `c8-r2-throughput-b-c2` | 08:56:21 | 4 | done | 3.06 → 3.05 | WindowServer 26 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 15 % |
| `c8-r2-throughput-b-c3` | 08:56:28 | 5 | done | 3.05 → 3.05 | duetexpertd 81 %, WindowServer 48 %, wdavdaemon_unprivileged 22 % |
| `c8-r2-throughput-b-c4` | 08:56:34 | 5 | done | 2.88 → 3.05 | WindowServer 41 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 19 % |
| `c8-r2-throughput-b-b170` | 08:56:41 | 5 | done | 3.05 → 3.05 | WindowServer 46 %, MenuBarAgent 13 %, dasd 12 % |
| `c8-r2-throughput-b-b162` | 08:56:48 | 5 | done | 3.05 → 2.96 | Code Helper (Renderer) 100 %, WindowServer 28 %, MenuBarAgent 17 % |
