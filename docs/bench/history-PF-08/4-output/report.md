# ttybench session 4-output

Measured from 2026-12-11 00:25 to 00:31 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 64 runs: 64 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-100 | 1.0.0 (202611131033) |
| lokyr-140 | 1.4.0 (202611220721) |
| lokyr-161 | 1.6.1 (202611300738) |
| lokyr-180 | 1.8.0 (202612100630) |

## A/B: lokyr-180 against lokyr-100

Each metric's median of A, lokyr-100, and of B, lokyr-180, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), mib 1024, text plain | 318.1 | 312.6 | -5.5 (-1.7 %) | -9.8 … -0.1 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 1024, text colors | 282.0 | 277.4 | -4.7 (-1.7 %) | -10.7 … +1.1 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 1024, text wide | 328.0 | 326.8 | -1.2 (-0.4 %) | -6.1 … +2.3 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 226.2 | 220.7 | -5.5 (-2.4 %) | -12.7 … -2.5 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text plain | 317.9 | 312.4 | -5.5 (-1.7 %) | -9.8 … -0.1 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text colors | 281.9 | 277.3 | -4.6 (-1.6 %) | -10.7 … +1.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 1024, text wide | 327.8 | 326.6 | -1.2 (-0.4 %) | -6.1 … +2.3 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 225.1 | 219.7 | -5.4 (-2.4 %) | -12.6 … -2.5 | **worse** |

## throughput

### Its rate to the last write (MiB/s), mib 1024, text plain

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 318.1 | 312.8 … 322.4 | 321.8 | 317.8 ± 3.9 | 312.8 … 322.4 | 4 (4) | 318.3, 322.4, 312.8, 317.9 |
| lokyr-140 | 318.2 | 314.4 … 321.9 | 321.4 | 318.1 ± 3.1 | 314.4 … 321.9 | 4 (4) | 317.8, 318.6, 321.9, 314.4 |
| lokyr-161 | 320.4 | 316.3 … 321.6 | 321.6 | 319.7 ± 2.4 | 316.3 … 321.6 | 4 (4) | 321.6, 319.4, 321.4, 316.3 |
| lokyr-180 | 312.6 | 310.1 … 316.9 | 316.3 | 313.1 ± 2.8 | 310.1 … 316.9 | 4 (4) | 316.9, 312.7, 312.5, 310.1 |

### Its rate to the last write (MiB/s), mib 1024, text colors

`written_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 282.0 | 278.0 … 286.1 | 286.0 | 282.1 ± 4.1 | 278.0 … 286.1 | 4 (4) | 278.0, 279.1, 286.1, 285.0 |
| lokyr-140 | 282.8 | 281.9 … 284.1 | 284.0 | 282.9 ± 0.9 | 281.9 … 284.1 | 4 (4) | 284.1, 282.6, 281.9, 282.9 |
| lokyr-161 | 283.0 | 280.5 … 287.3 | 286.7 | 283.4 ± 2.9 | 280.5 … 287.3 | 4 (4) | 283.7, 287.3, 280.5, 282.2 |
| lokyr-180 | 277.4 | 273.4 … 280.9 | 280.5 | 277.3 ± 3.2 | 273.4 … 280.9 | 4 (4) | 280.9, 276.3, 278.4, 273.4 |

### Its rate to the last write (MiB/s), mib 1024, text wide

`written_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 328.0 | 326.0 … 330.1 | 329.9 | 328.0 ± 1.8 | 326.0 … 330.1 | 4 (4) | 327.0, 330.1, 326.0, 328.9 |
| lokyr-140 | 329.3 | 324.9 … 332.7 | 332.5 | 329.0 ± 3.6 | 324.9 … 332.7 | 4 (4) | 324.9, 331.4, 332.7, 327.2 |
| lokyr-161 | 326.1 | 314.1 … 330.2 | 329.7 | 324.2 ± 7.0 | 314.1 … 330.2 | 4 (4) | 325.8, 330.2, 314.1, 326.5 |
| lokyr-180 | 326.8 | 322.3 … 329.8 | 329.5 | 326.4 ± 3.2 | 322.3 … 329.8 | 4 (4) | 325.7, 327.8, 329.8, 322.3 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 226.2 | 223.2 … 226.8 | 226.7 | 225.6 ± 1.7 | 223.2 … 226.8 | 4 (4) | 223.2, 226.4, 226.1, 226.8 |
| lokyr-140 | 223.5 | 216.5 … 225.4 | 225.2 | 222.2 ± 4.0 | 216.5 … 225.4 | 4 (4) | 224.2, 216.5, 225.4, 222.7 |
| lokyr-161 | 225.4 | 220.3 … 227.0 | 227.0 | 224.5 ± 3.1 | 220.3 … 227.0 | 4 (4) | 227.0, 220.3, 224.1, 226.8 |
| lokyr-180 | 220.7 | 213.5 … 221.3 | 221.2 | 219.0 ± 3.7 | 213.5 … 221.3 | 4 (4) | 220.7, 220.7, 221.3, 213.5 |

### Its rate to the quiet (MiB/s), mib 1024, text plain

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 317.9 | 312.6 … 322.2 | 321.6 | 317.7 ± 3.9 | 312.6 … 322.2 | 4 (4) | 318.1, 322.2, 312.6, 317.7 |
| lokyr-140 | 318.0 | 314.2 … 321.7 | 321.2 | 318.0 ± 3.1 | 314.2 … 321.7 | 4 (4) | 317.6, 318.4, 321.7, 314.2 |
| lokyr-161 | 320.2 | 316.2 … 321.5 | 321.4 | 319.5 ± 2.4 | 316.2 … 321.5 | 4 (4) | 321.5, 319.3, 321.2, 316.2 |
| lokyr-180 | 312.4 | 309.9 … 316.8 | 316.1 | 312.9 ± 2.8 | 309.9 … 316.8 | 4 (4) | 316.8, 312.5, 312.4, 309.9 |

### Its rate to the quiet (MiB/s), mib 1024, text colors

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text colors.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 281.9 | 277.9 … 286.0 | 285.9 | 281.9 ± 4.1 | 277.9 … 286.0 | 4 (4) | 277.9, 279.0, 286.0, 284.9 |
| lokyr-140 | 282.7 | 281.8 … 284.0 | 283.8 | 282.8 ± 0.9 | 281.8 … 284.0 | 4 (4) | 284.0, 282.5, 281.8, 282.8 |
| lokyr-161 | 282.8 | 280.4 … 287.1 | 286.6 | 283.3 ± 2.9 | 280.4 … 287.1 | 4 (4) | 283.6, 287.1, 280.4, 282.1 |
| lokyr-180 | 277.3 | 273.3 … 280.7 | 280.4 | 277.1 ± 3.1 | 273.3 … 280.7 | 4 (4) | 280.7, 276.2, 278.3, 273.3 |

### Its rate to the quiet (MiB/s), mib 1024, text wide

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 327.8 | 325.9 … 329.9 | 329.7 | 327.8 ± 1.8 | 325.9 … 329.9 | 4 (4) | 326.9, 329.9, 325.9, 328.7 |
| lokyr-140 | 329.1 | 324.7 … 332.5 | 332.3 | 328.9 ± 3.6 | 324.7 … 332.5 | 4 (4) | 324.7, 331.3, 332.5, 327.0 |
| lokyr-161 | 326.0 | 314.0 … 330.1 | 329.5 | 324.0 ± 7.0 | 314.0 … 330.1 | 4 (4) | 325.6, 330.1, 314.0, 326.3 |
| lokyr-180 | 326.6 | 322.0 … 329.7 | 329.4 | 326.2 ± 3.3 | 322.0 … 329.7 | 4 (4) | 325.5, 327.7, 329.7, 322.0 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 225.1 | 222.2 … 225.7 | 225.6 | 224.5 ± 1.6 | 222.2 … 225.7 | 4 (4) | 222.2, 225.2, 225.0, 225.7 |
| lokyr-140 | 222.5 | 215.5 … 224.3 | 224.1 | 221.2 ± 3.9 | 215.5 … 224.3 | 4 (4) | 223.3, 215.5, 224.3, 221.6 |
| lokyr-161 | 224.3 | 219.2 … 225.9 | 225.9 | 223.4 ± 3.1 | 219.2 … 225.9 | 4 (4) | 225.9, 219.2, 223.0, 225.7 |
| lokyr-180 | 219.7 | 212.6 … 220.2 | 220.1 | 218.0 ± 3.7 | 212.6 … 220.2 | 4 (4) | 219.7, 219.7, 220.2, 212.6 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-100` | 00:25:07 | 4 | done | 1.86 → 1.96 | WindowServer 17 % |
| `c1-r1-throughput-lokyr-140` | 00:25:14 | 4 | done | 1.96 → 2.04 | WindowServer 25 % |
| `c1-r1-throughput-lokyr-161` | 00:25:20 | 4 | done | 2.04 → 1.96 | netext 27 %, WindowServer 24 % |
| `c1-r1-throughput-lokyr-180` | 00:25:26 | 4 | done | 1.88 → 1.88 | WindowServer 46 %, Code Helper (Renderer) 19 %, wdavdaemon_unprivileged 17 % |
| `c1-r2-throughput-lokyr-100` | 00:25:32 | 5 | done | 1.81 → 1.90 | WindowServer 25 %, MenuBarAgent 12 % |
| `c1-r2-throughput-lokyr-140` | 00:25:39 | 5 | done | 1.90 → 2.07 | WindowServer 29 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-throughput-lokyr-161` | 00:25:45 | 5 | done | 2.07 → 2.06 | WindowServer 28 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-throughput-lokyr-180` | 00:25:52 | 5 | done | 2.06 → 2.21 | WindowServer 42 %, Code Helper (Renderer) 24 %, BiomeAgent 16 % |
| `c1-r3-throughput-lokyr-100` | 00:25:58 | 4 | done | 2.21 → 2.36 | netext 31 %, WindowServer 26 %, MenuBarAgent 14 % |
| `c1-r3-throughput-lokyr-140` | 00:26:05 | 4 | done | 2.36 → 2.33 | WindowServer 26 %, MenuBarAgent 18 %, Code Helper (Renderer) 12 % |
| `c1-r3-throughput-lokyr-161` | 00:26:11 | 4 | done | 2.22 → 2.22 | Code Helper (Renderer) 92 %, WindowServer 25 %, MenuBarAgent 17 % |
| `c1-r3-throughput-lokyr-180` | 00:26:17 | 4 | done | 2.12 → 2.27 | WindowServer 45 %, Code Helper (Renderer) 22 %, MenuBarAgent 17 % |
| `c1-r4-throughput-lokyr-100` | 00:26:23 | 1 | done | 2.27 → 2.27 | WindowServer 26 %, MenuBarAgent 10 % |
| `c1-r4-throughput-lokyr-140` | 00:26:26 | 1 | done | 2.25 → 2.25 | WindowServer 27 %, Code Helper (Renderer) 20 %, MenuBarAgent 19 % |
| `c1-r4-throughput-lokyr-161` | 00:26:29 | 1 | done | 2.25 → 2.31 | WindowServer 25 %, MenuBarAgent 13 % |
| `c1-r4-throughput-lokyr-180` | 00:26:33 | 1 | done | 2.31 → 2.31 | Code Helper (Renderer) 43 %, WindowServer 39 %, wdavdaemon_unprivileged 22 % |
| `c2-r1-throughput-lokyr-140` | 00:26:36 | 4 | done | 2.21 → 2.21 | WindowServer 27 %, MenuBarAgent 17 %, netext 15 % |
| `c2-r1-throughput-lokyr-161` | 00:26:42 | 4 | done | 2.11 → 2.18 | WindowServer 26 %, BiomeAgent 21 %, MenuBarAgent 14 % |
| `c2-r1-throughput-lokyr-180` | 00:26:48 | 4 | done | 2.18 → 2.41 | WindowServer 38 %, BiomeAgent 14 %, MenuBarAgent 11 % |
| `c2-r1-throughput-lokyr-100` | 00:26:55 | 4 | done | 2.41 → 2.45 | netext 29 %, WindowServer 26 %, BiomeAgent 15 % |
| `c2-r2-throughput-lokyr-140` | 00:27:01 | 5 | done | 2.26 → 2.26 | wdavdaemon_enterprise 38 %, WindowServer 27 %, Code Helper (Renderer) 20 % |
| `c2-r2-throughput-lokyr-161` | 00:27:07 | 4 | done | 2.40 → 2.44 | WindowServer 27 %, Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 20 % |
| `c2-r2-throughput-lokyr-180` | 00:27:14 | 5 | done | 2.44 → 2.49 | WindowServer 46 %, MenuBarAgent 14 % |
| `c2-r2-throughput-lokyr-100` | 00:27:21 | 5 | done | 2.37 → 2.37 | Code Helper (Renderer) 100 %, wdavdaemon_enterprise 38 %, WindowServer 27 % |
| `c2-r3-throughput-lokyr-140` | 00:27:27 | 4 | done | 2.18 → 2.32 | WindowServer 28 %, MenuBarAgent 18 %, Code Helper (Renderer) 15 % |
| `c2-r3-throughput-lokyr-161` | 00:27:33 | 4 | done | 2.32 → 2.30 | WindowServer 30 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 18 % |
| `c2-r3-throughput-lokyr-180` | 00:27:39 | 4 | done | 2.30 → 2.35 | WindowServer 47 %, MenuBarAgent 16 %, netext 13 % |
| `c2-r3-throughput-lokyr-100` | 00:27:45 | 4 | done | 2.35 → 2.57 | WindowServer 27 %, Code Helper (Renderer) 23 %, MenuBarAgent 16 % |
| `c2-r4-throughput-lokyr-140` | 00:27:51 | 1 | done | 2.52 → 2.52 | WindowServer 29 %, MenuBarAgent 15 %, Code Helper (Renderer) 13 % |
| `c2-r4-throughput-lokyr-161` | 00:27:55 | 1 | done | 2.52 → 2.56 | WindowServer 29 %, BiomeAgent 17 %, MenuBarAgent 16 % |
| `c2-r4-throughput-lokyr-180` | 00:27:58 | 1 | done | 2.56 → 2.56 | Code Helper (Renderer) 80 %, WindowServer 38 %, wdavdaemon_unprivileged 19 % |
| `c2-r4-throughput-lokyr-100` | 00:28:01 | 1 | done | 2.67 → 2.67 | WindowServer 26 %, MenuBarAgent 17 %, Code Helper (Renderer) 16 % |
| `c3-r1-throughput-lokyr-161` | 00:28:05 | 4 | done | 2.67 → 2.70 | WindowServer 23 %, netext 16 %, MenuBarAgent 11 % |
| `c3-r1-throughput-lokyr-180` | 00:28:11 | 4 | done | 2.72 → 2.72 | duetexpertd 79 %, WindowServer 50 %, MenuBarAgent 10 % |
| `c3-r1-throughput-lokyr-100` | 00:28:17 | 4 | done | 2.58 → 2.54 | WindowServer 28 %, MenuBarAgent 12 %, Code Helper (Renderer) 11 % |
| `c3-r1-throughput-lokyr-140` | 00:28:23 | 4 | done | 2.54 → 2.57 | WindowServer 27 %, netext 27 %, Code Helper (Renderer) 25 % |
| `c3-r2-throughput-lokyr-161` | 00:28:29 | 5 | done | 2.57 → 2.61 | WindowServer 28 %, netext 21 %, wdavdaemon_unprivileged 19 % |
| `c3-r2-throughput-lokyr-180` | 00:28:36 | 5 | done | 2.48 → 2.48 | WindowServer 42 %, netext 30 %, Code Helper (Renderer) 24 % |
| `c3-r2-throughput-lokyr-100` | 00:28:43 | 5 | done | 2.44 → 2.49 | BiomeAgent 30 %, WindowServer 28 %, netext 28 % |
| `c3-r2-throughput-lokyr-140` | 00:28:49 | 4 | done | 2.49 → 3.09 | WindowServer 20 % |
| `c3-r3-throughput-lokyr-161` | 00:28:56 | 4 | done | 3.09 → 3.40 | WindowServer 26 %, Microsoft Update Assistant 23 %, Code Helper (Renderer) 20 % |
| `c3-r3-throughput-lokyr-180` | 00:29:02 | 4 | done | 3.45 → 4.53 | Google Chrome Helper (Aperitif Renderer) 67 %, WindowServer 53 %, MenuBarAgent 15 % |
| `c3-r3-throughput-lokyr-100` | 00:29:08 | 4 | done | 4.53 → 4.33 | WindowServer 26 %, Code Helper (Renderer) 18 %, MenuBarAgent 16 % |
| `c3-r3-throughput-lokyr-140` | 00:29:14 | 4 | done | 4.33 → 4.30 | WindowServer 27 % |
| `c3-r4-throughput-lokyr-161` | 00:29:20 | 1 | done | 4.30 → 4.20 | WindowServer 28 %, Code Helper (Renderer) 26 %, BiomeAgent 21 % |
| `c3-r4-throughput-lokyr-180` | 00:29:23 | 1 | done | 4.20 → 4.20 | WindowServer 40 %, Code Helper (Renderer) 20 %, MenuBarAgent 18 % |
| `c3-r4-throughput-lokyr-100` | 00:29:27 | 1 | done | 4.26 → 4.26 | WindowServer 28 %, MenuBarAgent 13 % |
| `c3-r4-throughput-lokyr-140` | 00:29:30 | 1 | done | 4.26 → 4.16 | WindowServer 28 %, Code Helper (Renderer) 24 %, BiomeAgent 19 % |
| `c4-r1-throughput-lokyr-180` | 00:29:33 | 4 | done | 4.16 → 4.23 | WindowServer 43 %, Code Helper (Renderer) 23 %, BiomeAgent 21 % |
| `c4-r1-throughput-lokyr-100` | 00:29:40 | 4 | done | 4.23 → 4.13 | WindowServer 25 %, netext 16 % |
| `c4-r1-throughput-lokyr-140` | 00:29:46 | 4 | done | 4.13 → 4.76 | WindowServer 27 %, MenuBarAgent 11 % |
| `c4-r1-throughput-lokyr-161` | 00:29:52 | 4 | done | 4.78 → 4.72 | WindowServer 27 %, Code Helper (Renderer) 21 %, launchd 19 % |
| `c4-r2-throughput-lokyr-180` | 00:29:58 | 5 | done | 4.72 → 4.50 | WindowServer 42 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 19 % |
| `c4-r2-throughput-lokyr-100` | 00:30:05 | 5 | done | 4.50 → 4.30 | WindowServer 26 %, wdavdaemon_unprivileged 17 %, Code Helper (Renderer) 17 % |
| `c4-r2-throughput-lokyr-140` | 00:30:11 | 5 | done | 4.03 → 4.11 | WindowServer 25 %, MenuBarAgent 16 %, wdavdaemon_enterprise 15 % |
| `c4-r2-throughput-lokyr-161` | 00:30:18 | 5 | done | 4.11 → 4.10 | wdavdaemon_unprivileged 104 %, wdavdaemon 35 %, Code Helper (Renderer) 34 % |
| `c4-r3-throughput-lokyr-180` | 00:30:25 | 4 | done | 4.10 → 4.33 | WindowServer 48 %, MenuBarAgent 16 % |
| `c4-r3-throughput-lokyr-100` | 00:30:31 | 4 | done | 4.33 → 4.79 | Code Helper (Renderer) 38 %, WindowServer 27 %, MenuBarAgent 17 % |
| `c4-r3-throughput-lokyr-140` | 00:30:37 | 4 | done | 4.56 → 4.56 | WindowServer 28 %, Code Helper (Renderer) 24 %, Google Chrome Helper (Aperitif Renderer) 21 % |
| `c4-r3-throughput-lokyr-161` | 00:30:43 | 4 | done | 4.52 → 4.40 | Code Helper (Renderer) 79 %, WindowServer 28 %, MenuBarAgent 17 % |
| `c4-r4-throughput-lokyr-180` | 00:30:49 | 1 | done | 4.40 → 4.40 | WindowServer 43 %, netext 18 %, MenuBarAgent 12 % |
| `c4-r4-throughput-lokyr-100` | 00:30:52 | 1 | done | 4.12 → 4.12 | Google Chrome Helper (Aperitif Renderer) 42 %, WindowServer 22 %, netext 17 % |
| `c4-r4-throughput-lokyr-140` | 00:30:56 | 1 | done | 4.12 → 3.95 | WindowServer 30 %, BiomeAgent 18 %, MenuBarAgent 13 % |
| `c4-r4-throughput-lokyr-161` | 00:30:59 | 1 | done | 3.95 → 3.95 | WindowServer 30 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
