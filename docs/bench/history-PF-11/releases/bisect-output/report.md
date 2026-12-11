# ttybench session bisect-output

Measured from 2026-12-11 07:06 to 07:17 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 120 runs: 120 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-161 | 1.6.1 (202611300738) |
| lokyr-162 | 1.6.2 (202612010821) |
| lokyr-170 | 1.7.0 (202612021959) |
| lokyr-171 | 1.7.1 (202612041948) |
| lokyr-180 | 1.8.0 (202612100630) |

## A/B: lokyr-180 against lokyr-161

Each metric's median of A, lokyr-161, and of B, lokyr-180, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 321.6 | 310.4 | -11.2 (-3.5 %) | -16.6 … -5.0 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 284.5 | 280.9 | -3.6 (-1.3 %) | -9.5 … -1.1 | **worse** |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 224.3 | 222.4 | -1.9 (-0.8 %) | -8.2 … +0.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 321.4 | 310.2 | -11.2 (-3.5 %) | -16.6 … -5.0 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 284.4 | 280.8 | -3.6 (-1.3 %) | -9.5 … -1.1 | **worse** |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 223.2 | 221.4 | -1.9 (-0.8 %) | -8.0 … +0.1 | within the noise |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-161 | 321.6 | 316.9 … 324.7 | 326.7 | 320.7 ± 5.6 | 310.3 … 327.8 | 8 (8) | 310.3, 324.6, 318.6, 327.8, 324.7, 324.0, 319.1, 316.9 |
| lokyr-162 | 322.2 | 315.5 … 325.3 | 326.4 | 319.6 ± 7.3 | 304.4 … 327.0 | 8 (8) | 322.8, 325.3, 323.6, 317.0, 321.6, 327.0, 304.4, 315.5 |
| lokyr-170 | 311.6 | 310.3 … 312.5 | 313.7 | 311.3 ± 2.3 | 306.6 … 314.3 | 8 (8) | 310.3, 311.7, 311.4, 311.1, 314.3, 312.5, 306.6, 312.4 |
| lokyr-171 | 312.5 | 311.5 … 315.6 | 318.1 | 313.0 ± 3.6 | 307.2 … 319.5 | 8 (8) | 312.9, 313.4, 312.1, 319.5, 315.6, 307.2, 311.5, 311.6 |
| lokyr-180 | 310.4 | 307.2 … 313.8 | 314.4 | 310.5 ± 3.0 | 307.0 … 314.7 | 8 (8) | 314.7, 309.1, 313.8, 312.2, 307.2, 311.6, 307.0, 308.4 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-161 | 284.5 | 281.7 … 287.9 | 288.9 | 284.1 ± 4.7 | 274.4 … 289.4 | 8 (8) | 282.9, 281.7, 274.4, 285.3, 287.6, 287.9, 283.8, 289.4 |
| lokyr-162 | 284.8 | 283.1 … 287.5 | 287.5 | 284.9 ± 2.1 | 281.6 … 287.5 | 8 (8) | 283.5, 281.6, 287.5, 283.1, 286.2, 287.5, 284.7, 284.9 |
| lokyr-170 | 280.6 | 276.9 … 281.4 | 281.7 | 279.4 ± 2.8 | 273.8 … 281.9 | 8 (8) | 280.8, 281.4, 278.7, 273.8, 280.9, 281.9, 280.4, 276.9 |
| lokyr-171 | 280.7 | 278.6 … 282.1 | 282.9 | 280.4 ± 2.0 | 277.2 … 283.3 | 8 (8) | 281.5, 280.9, 277.9, 280.0, 283.3, 282.1, 280.6, 277.2 |
| lokyr-180 | 280.9 | 277.2 … 281.8 | 281.9 | 279.8 ± 2.2 | 276.4 … 282.0 | 8 (8) | 276.4, 281.2, 280.6, 281.8, 278.1, 282.0, 277.0, 281.2 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-161 | 224.3 | 222.7 … 226.0 | 226.3 | 223.9 ± 2.5 | 218.8 … 226.5 | 8 (8) | 218.8, 223.0, 224.4, 224.1, 225.7, 226.0, 222.7, 226.5 |
| lokyr-162 | 223.6 | 220.0 … 225.1 | 226.3 | 223.0 ± 3.3 | 216.6 … 227.0 | 8 (8) | 223.4, 216.6, 222.9, 220.0, 227.0, 223.7, 225.0, 225.1 |
| lokyr-170 | 222.9 | 219.7 … 224.1 | 224.2 | 221.9 ± 2.8 | 216.6 … 224.2 | 8 (8) | 223.5, 224.2, 218.5, 224.1, 222.6, 223.0, 216.6, 222.8 |
| lokyr-171 | 223.3 | 222.3 … 223.9 | 224.1 | 223.1 ± 0.9 | 221.7 … 224.2 | 8 (8) | 223.4, 221.7, 221.9, 223.2, 223.9, 223.5, 224.2, 222.7 |
| lokyr-180 | 222.4 | 215.7 … 223.5 | 226.0 | 220.9 ± 4.4 | 213.7 … 227.3 | 8 (8) | 222.7, 222.3, 219.7, 213.7, 215.7, 227.3, 222.5, 223.5 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-161 | 321.4 | 316.7 … 324.5 | 326.5 | 320.6 ± 5.6 | 310.2 … 327.6 | 8 (8) | 310.2, 324.5, 318.4, 327.6, 324.5, 323.9, 319.0, 316.7 |
| lokyr-162 | 322.0 | 315.4 … 325.1 | 326.2 | 319.5 ± 7.3 | 304.2 … 326.8 | 8 (8) | 322.7, 325.1, 323.4, 316.8, 321.3, 326.8, 304.2, 315.4 |
| lokyr-170 | 311.4 | 310.1 … 312.4 | 313.5 | 311.1 ± 2.2 | 306.5 … 314.2 | 8 (8) | 310.1, 311.5, 311.3, 311.0, 314.2, 312.4, 306.5, 312.3 |
| lokyr-171 | 312.3 | 311.4 … 315.4 | 318.0 | 312.8 ± 3.6 | 307.0 … 319.4 | 8 (8) | 312.8, 313.2, 311.9, 319.4, 315.4, 307.0, 311.4, 311.5 |
| lokyr-180 | 310.2 | 307.1 … 313.7 | 314.3 | 310.4 ± 3.0 | 306.8 … 314.6 | 8 (8) | 314.6, 309.0, 313.7, 312.0, 307.1, 311.5, 306.8, 308.3 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-161 | 284.4 | 281.6 … 287.8 | 288.8 | 284.0 ± 4.7 | 274.3 … 289.3 | 8 (8) | 282.8, 281.6, 274.3, 285.2, 287.5, 287.8, 283.6, 289.3 |
| lokyr-162 | 284.7 | 283.0 … 287.3 | 287.4 | 284.7 ± 2.1 | 281.5 … 287.4 | 8 (8) | 283.3, 281.5, 287.3, 283.0, 286.0, 287.4, 284.6, 284.7 |
| lokyr-170 | 280.5 | 276.8 … 281.3 | 281.6 | 279.2 ± 2.8 | 273.7 … 281.8 | 8 (8) | 280.7, 281.3, 278.5, 273.7, 280.8, 281.8, 280.3, 276.8 |
| lokyr-171 | 280.6 | 278.5 … 281.9 | 282.7 | 280.3 ± 2.0 | 277.0 … 283.1 | 8 (8) | 281.3, 280.8, 277.8, 279.9, 283.1, 281.9, 280.5, 277.0 |
| lokyr-180 | 280.8 | 277.1 … 281.6 | 281.8 | 279.7 ± 2.2 | 276.3 … 281.8 | 8 (8) | 276.3, 281.1, 280.5, 281.6, 277.9, 281.8, 276.9, 281.1 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-161 | 223.2 | 221.7 … 224.9 | 225.3 | 222.9 ± 2.5 | 217.8 … 225.5 | 8 (8) | 217.8, 221.9, 223.4, 223.1, 224.6, 224.9, 221.7, 225.5 |
| lokyr-162 | 222.6 | 219.0 … 224.1 | 225.3 | 222.0 ± 3.2 | 215.7 … 225.9 | 8 (8) | 222.4, 215.7, 221.9, 219.0, 225.9, 222.7, 223.9, 224.1 |
| lokyr-170 | 221.9 | 218.7 … 223.0 | 223.2 | 220.9 ± 2.7 | 215.7 … 223.2 | 8 (8) | 222.5, 223.2, 217.5, 223.0, 221.5, 221.9, 215.7, 221.8 |
| lokyr-171 | 222.3 | 221.3 … 222.8 | 223.0 | 222.0 ± 0.8 | 220.7 … 223.1 | 8 (8) | 222.4, 220.7, 221.0, 222.2, 222.8, 222.4, 223.1, 221.6 |
| lokyr-180 | 221.4 | 215.1 … 222.5 | 224.9 | 220.0 ± 4.3 | 212.8 … 226.2 | 8 (8) | 221.6, 221.2, 218.7, 212.8, 215.1, 226.2, 221.6, 222.5 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-161` | 07:06:43 | 4 | done | 2.42 → 2.46 | Code Helper (Renderer) 82 %, WindowServer 28 %, wdavdaemon_unprivileged 21 % |
| `c1-r1-throughput-lokyr-162` | 07:06:50 | 4 | done | 2.46 → 2.67 | WindowServer 23 %, MenuBarAgent 18 %, Code Helper (Renderer) 18 % |
| `c1-r1-throughput-lokyr-170` | 07:06:56 | 4 | done | 2.45 → 2.45 | WindowServer 39 % |
| `c1-r1-throughput-lokyr-171` | 07:07:02 | 4 | done | 2.33 → 2.55 | WindowServer 44 %, Code Helper (Renderer) 23 %, MenuBarAgent 17 % |
| `c1-r1-throughput-lokyr-180` | 07:07:08 | 4 | done | 2.55 → 2.58 | WindowServer 38 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c1-r2-throughput-lokyr-161` | 07:07:15 | 5 | done | 2.58 → 2.78 | WindowServer 27 %, wdavdaemon_unprivileged 18 %, Code Helper (Renderer) 18 % |
| `c1-r2-throughput-lokyr-162` | 07:07:21 | 4 | done | 2.64 → 2.64 | WindowServer 25 %, MenuBarAgent 11 % |
| `c1-r2-throughput-lokyr-170` | 07:07:28 | 5 | done | 2.58 → 2.62 | WindowServer 43 %, MenuBarAgent 13 % |
| `c1-r2-throughput-lokyr-171` | 07:07:34 | 5 | done | 2.62 → 2.65 | WindowServer 42 %, Code Helper (Renderer) 22 %, wdavdaemon_unprivileged 19 % |
| `c1-r2-throughput-lokyr-180` | 07:07:41 | 5 | done | 2.65 → 2.52 | WindowServer 44 %, MenuBarAgent 17 %, Code Helper (Renderer) 12 % |
| `c1-r3-throughput-lokyr-161` | 07:07:47 | 1 | done | 2.39 → 2.39 | WindowServer 28 %, MenuBarAgent 17 %, Code Helper (Renderer) 16 % |
| `c1-r3-throughput-lokyr-162` | 07:07:51 | 1 | done | 2.39 → 2.68 | WindowServer 24 %, BiomeAgent 16 %, MenuBarAgent 16 % |
| `c1-r3-throughput-lokyr-170` | 07:07:54 | 1 | done | 2.68 → 2.68 | WindowServer 41 % |
| `c1-r3-throughput-lokyr-171` | 07:07:57 | 1 | done | 2.55 → 2.55 | WindowServer 36 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 20 % |
| `c1-r3-throughput-lokyr-180` | 07:08:01 | 1 | done | 2.55 → 2.74 | WindowServer 37 %, Code Helper (Renderer) 26 %, BiomeAgent 20 % |
| `c2-r1-throughput-lokyr-162` | 07:08:04 | 4 | done | 2.74 → 2.92 | WindowServer 26 %, BiomeAgent 22 %, MenuBarAgent 14 % |
| `c2-r1-throughput-lokyr-170` | 07:08:10 | 4 | done | 2.92 → 2.93 | Code Helper (Renderer) 56 %, WindowServer 42 %, netext 15 % |
| `c2-r1-throughput-lokyr-171` | 07:08:16 | 4 | done | 2.78 → 2.78 | WindowServer 43 %, jetbrains-toolbox 21 %, Code Helper (Renderer) 20 % |
| `c2-r1-throughput-lokyr-180` | 07:08:22 | 4 | done | 2.63 → 2.58 | WindowServer 44 %, MenuBarAgent 18 %, Code Helper (Renderer) 18 % |
| `c2-r1-throughput-lokyr-161` | 07:08:29 | 4 | done | 2.58 → 2.62 | WindowServer 28 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 21 % |
| `c2-r2-throughput-lokyr-162` | 07:08:35 | 5 | done | 2.62 → 2.57 | WindowServer 29 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 19 % |
| `c2-r2-throughput-lokyr-170` | 07:08:41 | 5 | done | 2.36 → 2.36 | WindowServer 40 %, BiomeAgent 15 %, MenuBarAgent 15 % |
| `c2-r2-throughput-lokyr-171` | 07:08:48 | 5 | done | 2.41 → 2.46 | WindowServer 44 %, MenuBarAgent 16 %, Code Helper (Renderer) 13 % |
| `c2-r2-throughput-lokyr-180` | 07:08:55 | 5 | done | 2.46 → 2.58 | Code Helper (Renderer) 88 %, WindowServer 42 %, MenuBarAgent 17 % |
| `c2-r2-throughput-lokyr-161` | 07:09:01 | 5 | done | 2.45 → 2.45 | wdavdaemon_unprivileged 26 %, WindowServer 25 %, osqueryi 17 % |
| `c2-r3-throughput-lokyr-162` | 07:09:08 | 1 | done | 2.50 → 2.50 | Code Helper (Renderer) 92 %, WindowServer 27 %, Vorssaint 20 % |
| `c2-r3-throughput-lokyr-170` | 07:09:11 | 1 | done | 2.38 → 2.38 | WindowServer 38 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c2-r3-throughput-lokyr-171` | 07:09:14 | 1 | done | 2.38 → 2.38 | WindowServer 30 %, netext 14 % |
| `c2-r3-throughput-lokyr-180` | 07:09:18 | 1 | done | 4.51 → 4.51 | WindowServer 36 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c2-r3-throughput-lokyr-161` | 07:09:21 | 1 | done | 4.51 → 5.19 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
| `c3-r1-throughput-lokyr-170` | 07:09:24 | 4 | done | 5.19 → 5.17 | WindowServer 40 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c3-r1-throughput-lokyr-171` | 07:09:30 | 4 | done | 5.17 → 5.00 | WindowServer 45 %, MenuBarAgent 14 % |
| `c3-r1-throughput-lokyr-180` | 07:09:37 | 4 | done | 4.76 → 4.76 | WindowServer 44 %, Code Helper (Renderer) 19 %, wdavdaemon_unprivileged 17 % |
| `c3-r1-throughput-lokyr-161` | 07:09:43 | 4 | done | 4.54 → 4.33 | WindowServer 24 %, MenuBarAgent 16 % |
| `c3-r1-throughput-lokyr-162` | 07:09:49 | 4 | done | 4.33 → 4.23 | WindowServer 24 %, MenuBarAgent 14 % |
| `c3-r2-throughput-lokyr-170` | 07:09:55 | 5 | done | 4.23 → 4.21 | WindowServer 44 %, MenuBarAgent 16 %, Code Helper (Renderer) 15 % |
| `c3-r2-throughput-lokyr-171` | 07:10:02 | 5 | done | 3.95 → 3.71 | WindowServer 45 %, MenuBarAgent 14 % |
| `c3-r2-throughput-lokyr-180` | 07:10:09 | 5 | done | 3.71 → 3.74 | Code Helper (Renderer) 79 %, WindowServer 47 %, wdavdaemon_unprivileged 21 % |
| `c3-r2-throughput-lokyr-161` | 07:10:15 | 5 | done | 3.74 → 3.68 | wdavdaemon_unprivileged 47 %, WindowServer 24 %, MenuBarAgent 14 % |
| `c3-r2-throughput-lokyr-162` | 07:10:22 | 4 | done | 3.86 → 3.86 | WindowServer 26 %, launchd 25 %, epsext 18 % |
| `c3-r3-throughput-lokyr-170` | 07:10:28 | 1 | done | 4.03 → 4.03 | Code Helper (Renderer) 93 %, WindowServer 38 %, MenuBarAgent 18 % |
| `c3-r3-throughput-lokyr-171` | 07:10:32 | 1 | done | 3.87 → 3.87 | WindowServer 35 %, Code Helper (Renderer) 24 %, BiomeAgent 16 % |
| `c3-r3-throughput-lokyr-180` | 07:10:35 | 1 | done | 3.87 → 3.87 | Code Helper (Renderer) 88 %, WindowServer 37 %, wdavdaemon_unprivileged 17 % |
| `c3-r3-throughput-lokyr-161` | 07:10:38 | 1 | done | 3.56 → 3.56 | WindowServer 27 %, Code Helper (Renderer) 22 %, wdavdaemon_unprivileged 20 % |
| `c3-r3-throughput-lokyr-162` | 07:10:41 | 1 | done | 3.76 → 3.76 | WindowServer 23 % |
| `c4-r1-throughput-lokyr-171` | 07:10:45 | 4 | done | 3.76 → 3.94 | WindowServer 46 %, netext 27 %, MenuBarAgent 16 % |
| `c4-r1-throughput-lokyr-180` | 07:10:51 | 4 | done | 3.94 → 4.18 | WindowServer 44 % |
| `c4-r1-throughput-lokyr-161` | 07:10:57 | 4 | done | 3.93 → 3.93 | WindowServer 25 %, MenuBarAgent 17 %, netext 16 % |
| `c4-r1-throughput-lokyr-162` | 07:11:03 | 4 | done | 3.69 → 3.64 | WindowServer 23 %, MenuBarAgent 13 % |
| `c4-r1-throughput-lokyr-170` | 07:11:09 | 4 | done | 3.64 → 3.50 | WindowServer 42 % |
| `c4-r2-throughput-lokyr-171` | 07:11:15 | 5 | done | 3.50 → 3.62 | WindowServer 47 %, MenuBarAgent 17 %, Code Helper (Renderer) 12 % |
| `c4-r2-throughput-lokyr-180` | 07:11:22 | 5 | done | 3.33 → 3.33 | WindowServer 47 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 16 % |
| `c4-r2-throughput-lokyr-161` | 07:11:29 | 5 | done | 3.07 → 3.06 | WindowServer 24 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c4-r2-throughput-lokyr-162` | 07:11:35 | 5 | done | 3.06 → 3.06 | WindowServer 25 %, MenuBarAgent 15 %, Code Helper (Renderer) 12 % |
| `c4-r2-throughput-lokyr-170` | 07:11:42 | 5 | done | 2.89 → 2.89 | WindowServer 39 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 19 % |
| `c4-r3-throughput-lokyr-171` | 07:11:48 | 1 | done | 2.82 → 2.82 | WindowServer 38 %, Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 18 % |
| `c4-r3-throughput-lokyr-180` | 07:11:52 | 1 | done | 2.75 → 2.75 | WindowServer 42 %, MenuBarAgent 16 %, spotlightknowledged.updater 15 % |
| `c4-r3-throughput-lokyr-161` | 07:11:55 | 1 | done | 2.75 → 2.75 | WindowServer 27 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 17 % |
| `c4-r3-throughput-lokyr-162` | 07:11:58 | 1 | done | 2.53 → 2.53 | WindowServer 29 %, Code Helper (Renderer) 25 %, Google Chrome Helper (Aperitif Renderer) 25 % |
| `c4-r3-throughput-lokyr-170` | 07:12:02 | 1 | done | 2.49 → 2.49 | WindowServer 38 %, MenuBarAgent 16 %, Code Helper (Renderer) 15 % |
| `c5-r1-throughput-lokyr-180` | 07:12:05 | 4 | done | 2.49 → 2.77 | Code Helper (Renderer) 100 %, WindowServer 42 %, wdavdaemon_unprivileged 21 % |
| `c5-r1-throughput-lokyr-161` | 07:12:11 | 4 | done | 2.77 → 2.95 | WindowServer 22 % |
| `c5-r1-throughput-lokyr-162` | 07:12:17 | 4 | done | 2.79 → 2.79 | WindowServer 26 %, Code Helper (Renderer) 18 %, MenuBarAgent 16 % |
| `c5-r1-throughput-lokyr-170` | 07:12:24 | 4 | done | 2.73 → 2.91 | WindowServer 39 %, Code Helper (Renderer) 23 %, netext 23 % |
| `c5-r1-throughput-lokyr-171` | 07:12:30 | 4 | done | 2.91 → 3.00 | WindowServer 42 %, Code Helper (Renderer) 18 %, MenuBarAgent 17 % |
| `c5-r2-throughput-lokyr-180` | 07:12:36 | 5 | done | 3.00 → 3.24 | WindowServer 46 %, MenuBarAgent 14 % |
| `c5-r2-throughput-lokyr-161` | 07:12:43 | 4 | done | 3.46 → 3.34 | WindowServer 27 %, BiomeAgent 15 %, MenuBarAgent 12 % |
| `c5-r2-throughput-lokyr-162` | 07:12:49 | 5 | done | 3.34 → 3.31 | Code Helper (Renderer) 100 %, WindowServer 26 %, wdavdaemon_unprivileged 16 % |
| `c5-r2-throughput-lokyr-170` | 07:12:56 | 5 | done | 3.31 → 3.37 | WindowServer 45 %, MenuBarAgent 13 %, wdavdaemon_unprivileged 10 % |
| `c5-r2-throughput-lokyr-171` | 07:13:02 | 5 | done | 3.18 → 3.18 | WindowServer 42 %, Code Helper (Renderer) 23 %, MenuBarAgent 19 % |
| `c5-r3-throughput-lokyr-180` | 07:13:09 | 1 | done | 3.08 → 3.08 | WindowServer 38 %, MenuBarAgent 17 % |
| `c5-r3-throughput-lokyr-161` | 07:13:12 | 1 | done | 2.92 → 2.92 | WindowServer 29 %, Code Helper (Renderer) 25 %, BiomeAgent 18 % |
| `c5-r3-throughput-lokyr-162` | 07:13:15 | 1 | done | 2.92 → 2.92 | Code Helper (Renderer) 101 %, WindowServer 25 %, wdavdaemon_unprivileged 17 % |
| `c5-r3-throughput-lokyr-170` | 07:13:19 | 1 | done | 2.76 → 2.76 | WindowServer 38 %, Code Helper (Renderer) 19 %, wdavdaemon_unprivileged 19 % |
| `c5-r3-throughput-lokyr-171` | 07:13:22 | 1 | done | 2.76 → 2.70 | WindowServer 42 %, MenuBarAgent 16 %, Code Helper (Renderer) 10 % |
| `c6-r1-throughput-lokyr-161` | 07:13:25 | 4 | done | 2.70 → 2.73 | WindowServer 22 %, BiomeAgent 15 %, MenuBarAgent 13 % |
| `c6-r1-throughput-lokyr-162` | 07:13:31 | 4 | done | 2.73 → 2.51 | WindowServer 24 %, MenuBarAgent 17 %, Code Helper (Renderer) 11 % |
| `c6-r1-throughput-lokyr-170` | 07:13:38 | 4 | done | 2.55 → 2.55 | PerfPowerServices 84 %, WindowServer 47 %, wdavdaemon_unprivileged 28 % |
| `c6-r1-throughput-lokyr-171` | 07:13:44 | 4 | done | 2.66 → 2.85 | duetexpertd 82 %, WindowServer 44 %, wdavdaemon_unprivileged 27 % |
| `c6-r1-throughput-lokyr-180` | 07:13:50 | 4 | done | 2.85 → 3.02 | WindowServer 38 %, MenuBarAgent 16 %, BiomeAgent 15 % |
| `c6-r2-throughput-lokyr-161` | 07:13:56 | 4 | done | 3.02 → 3.02 | WindowServer 27 %, Code Helper (Renderer) 23 %, BiomeAgent 17 % |
| `c6-r2-throughput-lokyr-162` | 07:14:03 | 4 | done | 2.94 → 2.94 | WindowServer 27 %, Code Helper (Renderer) 22 %, BiomeAgent 19 % |
| `c6-r2-throughput-lokyr-170` | 07:14:09 | 5 | done | 2.94 → 3.11 | WindowServer 42 %, wdavdaemon_unprivileged 20 %, MenuBarAgent 16 % |
| `c6-r2-throughput-lokyr-171` | 07:14:16 | 5 | done | 3.11 → 3.34 | WindowServer 41 %, Code Helper (Renderer) 23 %, MenuBarAgent 18 % |
| `c6-r2-throughput-lokyr-180` | 07:14:23 | 5 | done | 3.15 → 3.15 | WindowServer 45 %, MenuBarAgent 15 %, Code Helper (Renderer) 12 % |
| `c6-r3-throughput-lokyr-161` | 07:14:29 | 1 | done | 3.06 → 3.06 | WindowServer 25 %, BiomeAgent 17 %, MenuBarAgent 12 % |
| `c6-r3-throughput-lokyr-162` | 07:14:33 | 1 | done | 2.97 → 2.97 | WindowServer 28 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 20 % |
| `c6-r3-throughput-lokyr-170` | 07:14:36 | 1 | done | 2.97 → 2.97 | WindowServer 37 %, Code Helper (Renderer) 22 %, wdavdaemon_unprivileged 18 % |
| `c6-r3-throughput-lokyr-171` | 07:14:39 | 1 | done | 2.98 → 2.98 | WindowServer 37 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
| `c6-r3-throughput-lokyr-180` | 07:14:42 | 1 | done | 2.82 → 2.82 | Code Helper (Renderer) 64 %, Code 56 %, WindowServer 37 % |
| `c7-r1-throughput-lokyr-162` | 07:14:46 | 4 | done | 2.82 → 2.83 | Google Chrome Helper (Aperitif Renderer) 96 %, WindowServer 21 % |
| `c7-r1-throughput-lokyr-170` | 07:14:52 | 4 | done | 2.83 → 3.33 | WindowServer 44 %, launchd 26 %, netext 23 % |
| `c7-r1-throughput-lokyr-171` | 07:14:58 | 4 | done | 3.62 → 3.65 | WindowServer 42 %, Code Helper (Renderer) 22 %, wdavdaemon_unprivileged 19 % |
| `c7-r1-throughput-lokyr-180` | 07:15:05 | 4 | done | 3.65 → 3.52 | WindowServer 44 %, Code Helper (Renderer) 35 %, MenuBarAgent 15 % |
| `c7-r1-throughput-lokyr-161` | 07:15:11 | 4 | done | 3.52 → 4.20 | Code Helper (Renderer) 100 %, WindowServer 24 %, MenuBarAgent 16 % |
| `c7-r2-throughput-lokyr-162` | 07:15:17 | 4 | done | 4.20 → 4.50 | WindowServer 26 %, MenuBarAgent 15 % |
| `c7-r2-throughput-lokyr-170` | 07:15:24 | 5 | done | 4.22 → 4.04 | WindowServer 44 % |
| `c7-r2-throughput-lokyr-171` | 07:15:30 | 5 | done | 4.04 → 4.04 | WindowServer 44 %, MenuBarAgent 16 %, Code Helper (Renderer) 12 % |
| `c7-r2-throughput-lokyr-180` | 07:15:37 | 5 | done | 4.04 → 3.87 | WindowServer 46 %, MenuBarAgent 12 % |
| `c7-r2-throughput-lokyr-161` | 07:15:43 | 4 | done | 3.64 → 3.59 | WindowServer 21 %, Code Helper (Renderer) 16 % |
| `c7-r3-throughput-lokyr-162` | 07:15:50 | 1 | done | 3.59 → 3.59 | WindowServer 25 %, Code Helper (Renderer) 19 %, MenuBarAgent 17 % |
| `c7-r3-throughput-lokyr-170` | 07:15:53 | 1 | done | 3.38 → 3.38 | WindowServer 37 %, BiomeAgent 16 %, MenuBarAgent 16 % |
| `c7-r3-throughput-lokyr-171` | 07:15:57 | 1 | done | 3.38 → 3.35 | WindowServer 38 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
| `c7-r3-throughput-lokyr-180` | 07:16:00 | 1 | done | 3.35 → 3.35 | WindowServer 38 %, Code Helper (Renderer) 20 %, MenuBarAgent 17 % |
| `c7-r3-throughput-lokyr-161` | 07:16:03 | 1 | done | 3.32 → 3.32 | WindowServer 28 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c8-r1-throughput-lokyr-170` | 07:16:07 | 4 | done | 3.32 → 3.22 | WindowServer 45 %, netext 23 %, MenuBarAgent 12 % |
| `c8-r1-throughput-lokyr-171` | 07:16:13 | 4 | done | 3.04 → 3.04 | WindowServer 41 %, Code Helper (Renderer) 22 %, MenuBarAgent 18 % |
| `c8-r1-throughput-lokyr-180` | 07:16:19 | 4 | done | 2.88 → 3.21 | WindowServer 42 %, MenuBarAgent 18 %, wdavdaemon_unprivileged 17 % |
| `c8-r1-throughput-lokyr-161` | 07:16:25 | 4 | done | 3.21 → 3.43 | Code Helper (Renderer) 96 %, WindowServer 24 %, netext 19 % |
| `c8-r1-throughput-lokyr-162` | 07:16:31 | 4 | done | 3.43 → 3.64 | WindowServer 24 %, MenuBarAgent 16 %, Code Helper (Renderer) 15 % |
| `c8-r2-throughput-lokyr-170` | 07:16:38 | 5 | done | 3.64 → 6.31 | Code Helper (Renderer) 91 %, WindowServer 41 %, BiomeAgent 19 % |
| `c8-r2-throughput-lokyr-171` | 07:16:44 | 5 | done | 5.80 → 5.66 | WindowServer 38 % |
| `c8-r2-throughput-lokyr-180` | 07:16:51 | 5 | done | 5.66 → 5.52 | Code Helper (Renderer) 76 %, WindowServer 43 %, wdavdaemon_unprivileged 19 % |
| `c8-r2-throughput-lokyr-161` | 07:16:58 | 4 | done | 5.52 → 6.52 | WindowServer 16 % |
| `c8-r2-throughput-lokyr-162` | 07:17:04 | 5 | done | 6.00 → 5.76 | WindowServer 25 %, MenuBarAgent 14 % |
| `c8-r3-throughput-lokyr-170` | 07:17:11 | 1 | done | 5.76 → 5.76 | WindowServer 37 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c8-r3-throughput-lokyr-171` | 07:17:14 | 1 | done | 5.46 → 5.46 | WindowServer 36 %, Code Helper (Renderer) 25 %, BiomeAgent 16 % |
| `c8-r3-throughput-lokyr-180` | 07:17:17 | 1 | done | 5.46 → 5.58 | WindowServer 33 % |
| `c8-r3-throughput-lokyr-161` | 07:17:20 | 1 | done | 5.58 → 5.58 | WindowServer 25 %, Code Helper (Renderer) 24 %, BiomeAgent 17 % |
| `c8-r3-throughput-lokyr-162` | 07:17:24 | 1 | done | 5.21 → 5.21 | Code Helper (Renderer) 74 %, WindowServer 26 %, wdavdaemon_unprivileged 18 % |
