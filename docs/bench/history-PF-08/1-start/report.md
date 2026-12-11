# ttybench session 1-start

Measured from 2026-12-10 23:35 to 23:57 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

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
| startup · From the launch to its window (ms) | 315.4 | 309.0 | -6.4 (-2.0 %) | -15.2 … +2.7 | within the noise |
| startup · From the launch to running the payload (ms) | 684.2 | 671.1 | -13.1 (-1.9 %) | -26.4 … +1.4 | within the noise |
| startup · From the launch to the floor app's window (ms) | 256.1 | 254.6 | -1.5 (-0.6 %) | -17.1 … +18.2 | within the noise |
| startup · Its window after the floor app's (ms) | 64.35 | 58.46 | -5.89 (-9.2 %) | -25.22 … +13.39 | within the noise |
| memory · Its memory's footprint (MiB) | 48.58 | 60.78 | +12.20 (+25.1 %) | +11.98 … +12.47 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 29.81 | 31.63 | +1.82 (+6.1 %) | +1.61 … +2.09 | **worse** |
| memory · Its memory's peak footprint (MiB) | 211.0 | 222.7 | +11.7 (+5.6 %) | +11.5 … +12.0 | **worse** |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 315.4 | 309.7 … 323.7 | 336.6 | 317.7 ± 13.0 | 297.5 … 350.1 | 32 (4) | 319.0, 316.4, 313.5, 315.5 |
| lokyr-140 | 323.8 | 312.9 … 331.3 | 338.7 | 321.1 ± 13.1 | 293.6 … 341.5 | 32 (4) | 310.1, 326.3, 321.8, 330.2 |
| lokyr-161 | 312.1 | 306.5 … 317.4 | 322.7 | 309.2 ± 12.1 | 275.4 … 327.3 | 32 (4) | 301.3, 317.4, 309.8, 313.2 |
| lokyr-180 | 309.0 | 305.7 … 316.4 | 325.9 | 308.2 ± 12.6 | 279.0 … 329.2 | 32 (4) | 308.9, 306.9, 318.9, 307.7 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 684.2 | 675.4 … 691.5 | 997.9 | 760.4 ± 345.1 | 655.3 … 2536.1 | 32 (4) | 672.2, 682.6, 691.2, 681.3 |
| lokyr-140 | 688.8 | 671.7 … 705.2 | 713.1 | 688.4 ± 18.4 | 649.4 … 724.1 | 32 (4) | 664.4, 683.8, 696.4, 705.6 |
| lokyr-161 | 675.2 | 665.2 … 683.1 | 689.3 | 690.8 ± 126.9 | 628.3 … 1380.4 | 32 (4) | 661.9, 668.5, 670.9, 683.5 |
| lokyr-180 | 671.1 | 659.1 … 680.6 | 726.8 | 674.5 ± 22.4 | 646.4 … 744.1 | 32 (4) | 669.8, 658.4, 674.0, 680.1 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 256.1 | 241.7 … 259.5 | 274.0 | 251.6 ± 17.5 | 204.7 … 282.1 | 32 (4) | 255.3, 258.5, 234.5, 256.1 |
| lokyr-140 | 254.2 | 243.8 … 265.5 | 276.9 | 251.3 ± 18.5 | 213.5 … 283.1 | 32 (4) | 267.7, 244.2, 252.7, 254.1 |
| lokyr-161 | 255.0 | 245.2 … 266.9 | 279.0 | 256.8 ± 14.4 | 233.2 … 285.2 | 32 (4) | 244.3, 253.1, 254.0, 266.5 |
| lokyr-180 | 254.6 | 238.8 … 262.3 | 273.2 | 251.2 ± 16.8 | 208.6 … 284.3 | 32 (4) | 257.1, 262.4, 235.7, 255.8 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 64.35 | 50.51 … 79.67 | 98.93 | 66.08 ± 21.52 | 30.57 … 120.45 | 32 (4) | 68.41, 50.91, 71.98, 66.59 |
| lokyr-140 | 69.19 | 48.71 … 76.09 | 118.16 | 69.75 ± 24.54 | 24.91 … 119.52 | 32 (4) | 46.62, 75.06, 69.23, 75.29 |
| lokyr-161 | 50.94 | 46.58 … 65.72 | 79.50 | 52.39 ± 18.90 | 12.17 … 85.41 | 32 (4) | 48.66, 65.72, 55.45, 47.72 |
| lokyr-180 | 58.46 | 44.09 … 70.46 | 94.83 | 57.00 ± 21.84 | 3.10 … 101.60 | 32 (4) | 58.89, 45.64, 73.58, 52.11 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 48.58 | 48.36 … 48.74 | 48.86 | 48.57 ± 0.21 | 48.30 … 48.96 | 8 (4) | 48.49, 48.66, 48.49, 48.66 |
| lokyr-140 | 49.50 | 49.46 … 49.71 | 49.77 | 49.55 ± 0.13 | 49.41 … 49.80 | 8 (4) | 49.46, 49.49, 49.65, 49.63 |
| lokyr-161 | 49.63 | 49.44 … 49.69 | 49.72 | 49.60 ± 0.11 | 49.44 … 49.74 | 8 (4) | 49.54, 49.61, 49.64, 49.59 |
| lokyr-180 | 60.78 | 60.67 … 60.92 | 60.96 | 60.79 ± 0.13 | 60.56 … 60.99 | 8 (4) | 60.75, 60.91, 60.67, 60.82 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 29.81 | 29.60 … 29.98 | 30.10 | 29.81 ± 0.21 | 29.53 … 30.19 | 8 (4) | 29.73, 29.89, 29.72, 29.89 |
| lokyr-140 | 30.74 | 30.69 … 30.94 | 31.00 | 30.79 ± 0.13 | 30.64 … 31.03 | 8 (4) | 30.69, 30.72, 30.88, 30.86 |
| lokyr-161 | 30.87 | 30.67 … 30.92 | 30.95 | 30.83 ± 0.11 | 30.67 … 30.97 | 8 (4) | 30.78, 30.85, 30.88, 30.82 |
| lokyr-180 | 31.63 | 31.53 … 31.78 | 31.82 | 31.65 ± 0.13 | 31.42 … 31.85 | 8 (4) | 31.61, 31.77, 31.53, 31.68 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 211.0 | 210.8 … 211.2 | 211.2 | 211.0 ± 0.2 | 210.7 … 211.3 | 8 (4) | 210.9, 211.0, 210.9, 211.1 |
| lokyr-140 | 211.9 | 211.8 … 212.1 | 212.1 | 211.9 ± 0.1 | 211.7 … 212.2 | 8 (4) | 211.8, 211.9, 212.0, 212.0 |
| lokyr-161 | 212.0 | 211.8 … 212.1 | 212.1 | 212.0 ± 0.1 | 211.7 … 212.1 | 8 (4) | 212.0, 212.0, 212.0, 211.9 |
| lokyr-180 | 222.7 | 222.6 … 222.9 | 222.9 | 222.7 ± 0.1 | 222.5 … 222.9 | 8 (4) | 222.7, 222.8, 222.6, 222.8 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-100` | 23:35:19 | 40 | done | 4.96 → 4.54 | netext 22 % |
| `c1-r1-startup-lokyr-140` | 23:36:01 | 40 | done | 4.54 → 3.07 |  |
| `c1-r1-startup-lokyr-161` | 23:36:43 | 41 | done | 2.82 → 2.68 | netext 30 % |
| `c1-r1-startup-lokyr-180` | 23:37:26 | 40 | done | 2.68 → 2.22 |  |
| `c1-r2-memory-lokyr-100` | 23:38:08 | 38 | done | 2.22 → 1.99 | Code Helper (Renderer) 20 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-memory-lokyr-140` | 23:38:47 | 38 | done | 1.99 → 1.50 | MenuBarAgent 13 %, Code Helper (Renderer) 12 % |
| `c1-r2-memory-lokyr-161` | 23:39:27 | 38 | done | 1.50 → 1.40 | Code Helper (Renderer) 98 %, BiomeAgent 17 %, wdavdaemon_unprivileged 17 % |
| `c1-r2-memory-lokyr-180` | 23:40:07 | 38 | done | 1.40 → 1.24 | WindowServer 18 % |
| `c2-r1-startup-lokyr-140` | 23:40:47 | 40 | done | 1.14 → 1.26 | launchd 21 % |
| `c2-r1-startup-lokyr-161` | 23:41:29 | 40 | done | 1.26 → 1.68 |  |
| `c2-r1-startup-lokyr-180` | 23:42:11 | 40 | done | 1.63 → 1.38 | Google Chrome Helper (Aperitif Renderer) 25 %, Code Helper 19 %, netext 12 % |
| `c2-r1-startup-lokyr-100` | 23:42:53 | 40 | done | 1.38 → 2.08 | netext 26 % |
| `c2-r2-memory-lokyr-140` | 23:43:35 | 38 | done | 2.08 → 1.92 | Code Helper (Renderer) 98 %, wdavdaemon_enterprise 26 %, wdavdaemon_unprivileged 19 % |
| `c2-r2-memory-lokyr-161` | 23:44:15 | 38 | done | 1.92 → 1.44 | netext 16 % |
| `c2-r2-memory-lokyr-180` | 23:44:54 | 38 | done | 1.44 → 1.36 | Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 16 %, WindowServer 16 % |
| `c2-r2-memory-lokyr-100` | 23:45:34 | 38 | done | 1.41 → 1.29 | MenuBarAgent 16 %, WindowServer 12 %, Code Helper (Renderer) 12 % |
| `c3-r1-startup-lokyr-161` | 23:46:14 | 40 | done | 1.26 → 1.23 | netext 16 % |
| `c3-r1-startup-lokyr-180` | 23:46:56 | 40 | done | 1.23 → 1.42 | netext 17 % |
| `c3-r1-startup-lokyr-100` | 23:47:38 | 43 | done | 1.42 → 4.08 | netext 32 %, Code Helper 19 % |
| `c3-r1-startup-lokyr-140` | 23:48:23 | 40 | done | 4.08 → 2.81 |  |
| `c3-r2-memory-lokyr-161` | 23:49:05 | 38 | done | 2.75 → 2.00 | Code Helper (Renderer) 96 %, WindowServer 18 %, BiomeAgent 17 % |
| `c3-r2-memory-lokyr-180` | 23:49:45 | 38 | done | 1.84 → 1.69 | wdavdaemon_unprivileged 13 %, netext 13 % |
| `c3-r2-memory-lokyr-100` | 23:50:24 | 38 | done | 1.69 → 1.59 | wdavdaemon_unprivileged 20 %, Code Helper (Renderer) 20 %, MenuBarAgent 16 % |
| `c3-r2-memory-lokyr-140` | 23:51:04 | 38 | done | 1.59 → 1.53 | Code Helper (Renderer) 93 %, wdavdaemon_unprivileged 24 %, WindowServer 18 % |
| `c4-r1-startup-lokyr-180` | 23:51:44 | 40 | done | 1.53 → 1.37 |  |
| `c4-r1-startup-lokyr-100` | 23:52:26 | 40 | done | 1.34 → 2.57 |  |
| `c4-r1-startup-lokyr-140` | 23:53:08 | 40 | done | 2.60 → 2.11 |  |
| `c4-r1-startup-lokyr-161` | 23:53:51 | 40 | done | 2.11 → 1.78 |  |
| `c4-r2-memory-lokyr-180` | 23:54:33 | 38 | done | 1.63 → 1.37 | Google Chrome Helper (Aperitif Renderer) 32 %, netext 20 %, BiomeAgent 18 % |
| `c4-r2-memory-lokyr-100` | 23:55:13 | 38 | done | 1.34 → 1.27 | netext 26 %, Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 18 % |
| `c4-r2-memory-lokyr-140` | 23:55:52 | 38 | done | 1.27 → 1.19 | wdavdaemon_enterprise 20 %, MenuBarAgent 13 %, Code Helper (Renderer) 12 % |
| `c4-r2-memory-lokyr-161` | 23:56:32 | 38 | done | 1.19 → 1.02 | wdavdaemon_enterprise 35 %, WindowServer 19 %, BiomeAgent 18 % |
