# ttybench session scenarios-animations

Measured from 2026-12-05 17:41 to 17:52 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-b-animations-off | 1.7.1 (202612051524) |
| lokyr-b-animations-on | 1.7.1 (202612051524) |

## A/B: lokyr-b-animations-on against lokyr-b-animations-off

Each metric's median of A, lokyr-b-animations-off, and of B, lokyr-b-animations-on, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| frames · A frame's GPU time (ms) | 0.837 | 0.882 | +0.045 (+5.4 %) | -0.387 … +0.202 | within the noise |
| frames · Frames a second on the GPU (frames/s) | 10.87 | 47.48 | +36.61 (+336.9 %) | +36.17 … +37.69 | higher |
| frames · The gap between two frames (ms) | 38.89 | 16.16 | -22.73 (-58.5 %) | -28.95 … -20.45 | lower |
| frames · Refreshes of a new frame (%) | 18.11 | 78.93 | +60.81 (+335.7 %) | +60.23 … +62.55 | higher |
| frames · Frames shown a second (frames/s) | 10.87 | 47.36 | +36.49 (+335.7 %) | +36.14 … +37.53 | higher |
| frames · Frames dropped (frames) | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Its CPU (%) | 5.59 | 8.71 | +3.12 (+55.7 %) | +2.40 … +4.05 | **worse** |
| idle · Package idle wakeups a second (/s), its mean | 0.5789 | 1.2315 | +0.6526 (+112.7 %) | +0.0117 … +1.3883 | **worse** |
| idle · Interrupt wakeups a second (/s), its mean | 129.1 | 170.6 | +41.4 (+32.1 %) | +28.1 … +55.7 | **worse** |
| idle · The power that the kernel bills it (mW) | 39.10 | 69.57 | +30.46 (+77.9 %) | +19.14 … +39.81 | **worse** |
| gpu · Its GPU time a second (ms/s) | 18.17 | 79.47 | +61.30 (+337.3 %) | +60.52 … +62.91 | **worse** |
| gpu · WindowServer's GPU time a second (ms/s) | 9.88 | 28.35 | +18.47 (+187.0 %) | +17.68 … +19.99 | **worse** |

## frames

### A frame's GPU time (ms)

`frame_gpu_ms`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 0.837 | 0.831 … 1.306 | 1.694 | 0.978 ± 0.663 | 0.141 … 1.883 | 524 (4) | 0.856, 0.835, 0.838, 0.833 |
| lokyr-b-animations-on | 0.882 | 0.875 … 1.041 | 1.866 | 1.091 ± 0.639 | 0.176 … 3.491 | 2289 (4) | 0.897, 0.881, 0.876, 0.882 |

### Frames a second on the GPU (frames/s)

`frames_per_s`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 10.87 | 10.83 … 11.07 | 11.05 | 10.91 ± 0.12 | 10.83 … 11.07 | 4 (4) | 10.83, 10.83, 10.91, 11.07 |
| lokyr-b-animations-on | 47.48 | 47.13 … 48.56 | 48.44 | 47.66 ± 0.65 | 47.13 … 48.56 | 4 (4) | 47.73, 48.56, 47.23, 47.13 |

### The gap between two frames (ms)

`frame_gap_ms`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 38.89 | 36.53 … 44.96 | 304.66 | 90.44 ± 98.19 | 0.49 … 325.37 | 520 (4) | 40.77, 39.54, 37.95, 38.25 |
| lokyr-b-animations-on | 16.16 | 16.09 … 16.20 | 79.26 | 20.82 ± 19.90 | 0.05 … 120.62 | 2285 (4) | 16.15, 16.10, 16.17, 16.18 |

### Refreshes of a new frame (%)

`refreshes_with_frame`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 18.11 | 18.05 … 18.46 | 18.42 | 18.18 ± 0.19 | 18.05 … 18.46 | 4 (4) | 18.05, 18.05, 18.18, 18.46 |
| lokyr-b-animations-on | 78.93 | 78.41 … 80.66 | 80.43 | 79.23 ± 1.00 | 78.41 … 80.66 | 4 (4) | 79.13, 80.66, 78.72, 78.41 |

### Frames shown a second (frames/s)

`frames_shown_per_s`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 10.87 | 10.83 … 11.07 | 11.05 | 10.91 ± 0.12 | 10.83 … 11.07 | 4 (4) | 10.83, 10.83, 10.91, 11.07 |
| lokyr-b-animations-on | 47.36 | 47.04 … 48.40 | 48.26 | 47.54 ± 0.60 | 47.04 … 48.40 | 4 (4) | 47.48, 48.40, 47.23, 47.04 |

### Frames dropped (frames)

`frames_dropped`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |
| lokyr-b-animations-on | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 24.0, interval_s 1.0, rounds 1, settle_s 5.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 5.59 | 5.18 … 6.09 | 13.51 | 6.47 ± 3.02 | 3.57 … 15.36 | 96 (4) | 5.52, 5.70, 5.80, 5.57 |
| lokyr-b-animations-on | 8.71 | 8.34 … 9.65 | 17.57 | 10.00 ± 3.20 | 6.54 … 17.92 | 96 (4) | 8.88, 8.35, 8.61, 8.90 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 24.0, interval_s 1.0, rounds 1, settle_s 5.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 0.0000 | 0.0000 … 0.0000 | 2.9709 | 0.5789 ± 1.6142 | 0.0000 … 9.9091 | 96 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-b-animations-on | 0.0000 | 0.0000 … 0.9932 | 5.2274 | 1.2315 ± 2.3280 | 0.0000 … 14.9181 | 96 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 24.0, interval_s 1.0, rounds 1, settle_s 5.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 112.7 | 105.8 … 125.2 | 239.7 | 129.1 ± 45.5 | 78.4 … 267.5 | 96 (4) | 113.9, 115.8, 122.4, 110.0 |
| lokyr-b-animations-on | 155.5 | 147.8 … 165.0 | 271.3 | 170.6 ± 48.6 | 111.7 … 333.7 | 96 (4) | 152.2, 151.6, 157.7, 161.9 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 24.0, interval_s 1.0, rounds 1, settle_s 5.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 39.10 | 37.32 … 48.29 | 419.87 | 92.44 ± 121.05 | 21.92 … 486.85 | 96 (4) | 37.93, 38.92, 46.18, 40.50 |
| lokyr-b-animations-on | 69.57 | 65.41 … 77.50 | 445.26 | 122.74 ± 123.15 | 35.69 … 522.86 | 96 (4) | 71.77, 66.88, 67.39, 73.26 |

## gpu

### Its GPU time a second (ms/s)

`terminal_gpu_ms_per_s`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 18.17 | 17.95 … 18.20 | 18.20 | 18.12 ± 0.12 | 17.95 … 18.20 | 4 (4) | 18.16, 18.20, 17.95, 18.19 |
| lokyr-b-animations-on | 79.47 | 78.69 … 81.08 | 80.92 | 79.68 ± 1.10 | 78.69 … 81.08 | 4 (4) | 80.01, 78.94, 78.69, 81.08 |

### WindowServer's GPU time a second (ms/s)

`window_server_gpu_ms_per_s`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 12.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-off | 9.88 | 9.52 … 10.66 | 10.56 | 9.99 ± 0.49 | 9.52 … 10.66 | 4 (4) | 10.66, 9.52, 10.00, 9.76 |
| lokyr-b-animations-on | 28.35 | 27.85 … 29.87 | 29.65 | 28.61 ± 0.88 | 27.85 … 29.87 | 4 (4) | 28.36, 27.85, 28.34, 29.87 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-frames-lokyr-b-animations-off` | 17:41:17 | 39 | done | 1.74 → 1.91 | wdavdaemon_enterprise 97 %, wdavdaemon 17 %, fseventsd 12 % |
| `c1-r1-frames-lokyr-b-animations-on` | 17:41:58 | 34 | done | 1.91 → 2.00 | wdavdaemon_enterprise 65 %, wdavdaemon 17 %, fseventsd 10 % |
| `c1-r2-idle-lokyr-b-animations-off` | 17:42:34 | 30 | done | 2.00 → 2.12 | WindowServer 15 %, MenuBarAgent 13 % |
| `c1-r2-idle-lokyr-b-animations-on` | 17:43:06 | 30 | done | 2.12 → 2.72 | WindowServer 31 %, MenuBarAgent 16 %, Code Helper (Renderer) 15 % |
| `c1-r3-gpu-lokyr-b-animations-off` | 17:43:38 | 15 | done | 2.66 → 2.44 | wdavdaemon 29 %, wdavdaemon_unprivileged 28 %, simctl 25 % |
| `c1-r3-gpu-lokyr-b-animations-on` | 17:43:55 | 15 | done | 2.44 → 2.20 | wdavdaemon 27 %, WindowServer 27 %, wdavdaemon_unprivileged 27 % |
| `c2-r1-frames-lokyr-b-animations-on` | 17:44:12 | 35 | done | 2.10 → 2.38 | wdavdaemon_enterprise 90 %, wdavdaemon 24 %, netext 12 % |
| `c2-r1-frames-lokyr-b-animations-off` | 17:44:49 | 32 | done | 2.38 → 2.97 | wdavdaemon_enterprise 115 %, wdavdaemon 24 %, fseventsd 13 % |
| `c2-r2-idle-lokyr-b-animations-on` | 17:45:23 | 30 | done | 2.98 → 2.54 | WindowServer 28 %, MenuBarAgent 16 %, Code Helper (Renderer) 16 % |
| `c2-r2-idle-lokyr-b-animations-off` | 17:45:55 | 30 | done | 2.54 → 2.23 | Code Helper (Renderer) 21 %, WindowServer 20 %, wdavdaemon_unprivileged 18 % |
| `c2-r3-gpu-lokyr-b-animations-on` | 17:46:27 | 15 | done | 2.21 → 1.94 | WindowServer 26 %, wdavdaemon_unprivileged 13 %, BiomeAgent 12 % |
| `c2-r3-gpu-lokyr-b-animations-off` | 17:46:44 | 15 | done | 2.35 → 2.19 | WindowServer 19 %, BiomeAgent 15 %, netext 14 % |
| `c3-r1-frames-lokyr-b-animations-off` | 17:47:01 | 32 | done | 2.19 → 2.52 | wdavdaemon_enterprise 118 %, wdavdaemon 30 %, epsext 17 % |
| `c3-r1-frames-lokyr-b-animations-on` | 17:47:35 | 35 | done | 2.52 → 3.27 | wdavdaemon_enterprise 85 %, wdavdaemon 24 %, epsext 11 % |
| `c3-r2-idle-lokyr-b-animations-off` | 17:48:12 | 30 | done | 3.27 → 2.70 | Code Helper (Renderer) 24 %, WindowServer 18 %, BiomeAgent 16 % |
| `c3-r2-idle-lokyr-b-animations-on` | 17:48:44 | 30 | done | 3.28 → 2.71 | WindowServer 25 %, wdavdaemon 19 %, epsext 19 % |
| `c3-r3-gpu-lokyr-b-animations-off` | 17:49:16 | 15 | done | 2.71 → 2.40 | Code Helper (Renderer) 107 %, wdavdaemon_unprivileged 29 %, WindowServer 23 % |
| `c3-r3-gpu-lokyr-b-animations-on` | 17:49:33 | 15 | done | 2.29 → 2.38 | WindowServer 26 %, wdavdaemon_unprivileged 24 %, Code Helper (Renderer) 22 % |
| `c4-r1-frames-lokyr-b-animations-on` | 17:49:50 | 34 | done | 2.38 → 3.44 | wdavdaemon_enterprise 78 %, wdavdaemon 22 %, fseventsd 12 % |
| `c4-r1-frames-lokyr-b-animations-off` | 17:50:27 | 33 | done | 3.44 → 2.91 | wdavdaemon_enterprise 98 %, wdavdaemon 18 %, jetbrains-toolbox 10 % |
| `c4-r2-idle-lokyr-b-animations-on` | 17:51:01 | 30 | done | 2.91 → 2.51 | WindowServer 26 %, MenuBarAgent 11 % |
| `c4-r2-idle-lokyr-b-animations-off` | 17:51:33 | 30 | done | 2.51 → 2.50 | WindowServer 15 %, MenuBarAgent 10 % |
| `c4-r3-gpu-lokyr-b-animations-on` | 17:52:05 | 15 | done | 2.46 → 2.29 | WindowServer 28 %, wdavdaemon_unprivileged 18 %, MenuBarAgent 15 % |
| `c4-r3-gpu-lokyr-b-animations-off` | 17:52:22 | 15 | done | 2.29 → 1.85 | WindowServer 20 %, BiomeAgent 16 %, wdavdaemon_unprivileged 14 % |
