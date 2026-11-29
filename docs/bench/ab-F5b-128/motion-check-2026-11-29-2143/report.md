# ttybench session motion-check-2026-11-29-2143

Measured from 2026-11-29 21:43 to 22:10 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| motion · Frames a second of the motion (frames/s) | 57.28 | 57.17 | -0.11 (-0.2 %) | -0.90 … +1.07 | within the noise |
| motion · Frames missed (frames) | 25.5 | 26.5 | +1 (+3.9 %) | -10 … +8.5 | within the noise |
| motion · The compositor's delay (ms) | 11.85 | 11.85 | -0.00 (-0.0 %) | -0.28 … +0.32 | within the noise |
| motion · Its CPU (%) | 30.81 | 29.68 | -1.13 (-3.7 %) | -2.06 … +1.13 | within the noise |
| motion · WindowServer's CPU (%) | 40.63 | 39.05 | -1.58 (-3.9 %) | -2.71 … +0.47 | within the noise |
| frames · A frame's GPU time (ms), of `smooth-scroll` | 0.273 | 0.273 | +0.000 (+0.0 %) | -0.000 … +0.000 | within the noise |
| frames · Frames a second on the GPU (frames/s), of `smooth-scroll` | 59.50 | 59.60 | +0.10 (+0.2 %) | -0.00 … +0.20 | within the noise |
| frames · The gap between two frames (ms), of `smooth-scroll` | 16.42 | 16.42 | -0.00 (-0.0 %) | -0.04 … +0.03 | within the noise |
| frames · Refreshes of a new frame (%), of `smooth-scroll` | 99.01 | 99.09 | +0.08 (+0.1 %) | -0.17 … +0.49 | within the noise |
| frames · Frames shown a second (frames/s), of `smooth-scroll` | 59.40 | 59.45 | +0.05 (+0.1 %) | -0.10 … +0.30 | within the noise |
| frames · Frames dropped (frames), of `smooth-scroll` | 0 | 0 | +0 | +0 … +1 | within the noise |

## motion

### Frames a second of the motion (frames/s)

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 57.28 | 56.05 … 57.97 | 58.29 | 57.10 ± 0.96 | 55.95 … 58.61 | 6 (6) | 58.61, 57.34, 56.16, 55.95, 57.32, 57.23 |
| lokyr-b | 57.17 | 56.75 … 57.28 | 57.30 | 57.06 ± 0.31 | 56.48 … 57.33 | 6 (6) | 57.33, 56.48, 57.01, 57.22, 57.23, 57.12 |

### Frames missed (frames)

`missed_frames`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 25.5 | 19 … 37 | 37.5 | 27.2 ± 9.0 | 13 … 38 | 6 (6) | 13, 25, 36, 38, 25, 26 |
| lokyr-b | 26.5 | 25.5 … 30.5 | 31.8 | 27.5 ± 2.9 | 25 … 33 | 6 (6) | 25, 33, 28, 26, 26, 27 |

### The compositor's delay (ms)

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.85 | 11.68 … 12.08 | 13.14 | 12.16 ± 2.41 | 7.83 … 30.87 | 3221 (6) | 12.12, 11.74, 11.66, 11.73, 12.24, 11.68 |
| lokyr-b | 11.85 | 11.70 … 12.14 | 13.93 | 12.45 ± 3.12 | 5.19 … 30.71 | 3219 (6) | 12.39, 11.68, 11.84, 11.64, 11.90, 11.77 |

### Its CPU (%)

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.81 | 29.66 … 31.37 | 31.43 | 30.61 ± 0.80 | 29.40 … 31.49 | 6 (6) | 30.78, 31.49, 29.91, 30.83, 31.26, 29.40 |
| lokyr-b | 29.68 | 29.09 … 31.74 | 31.88 | 30.17 ± 1.29 | 29.05 … 32.02 | 6 (6) | 32.02, 30.10, 29.05, 31.47, 29.25, 29.13 |

### WindowServer's CPU (%)

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 40.63 | 39.89 … 41.38 | 41.64 | 40.63 ± 0.82 | 39.37 … 41.90 | 6 (6) | 40.41, 41.90, 39.37, 40.85, 40.74, 40.52 |
| lokyr-b | 39.05 | 38.17 … 41.15 | 41.29 | 39.46 ± 1.41 | 38.00 … 41.43 | 6 (6) | 39.49, 41.43, 38.33, 40.88, 38.61, 38.00 |

## frames

### A frame's GPU time (ms), of `smooth-scroll`

`frame_gpu_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.273 | 0.273 … 0.274 | 0.276 | 0.273 ± 0.004 | 0.266 … 0.501 | 3597 (6) | 0.273, 0.273, 0.274, 0.273, 0.273, 0.274 |
| lokyr-b | 0.273 | 0.273 … 0.274 | 0.276 | 0.274 ± 0.034 | 0.266 … 2.271 | 3603 (6) | 0.273, 0.273, 0.274, 0.273, 0.274, 0.273 |

### Frames a second on the GPU (frames/s), of `smooth-scroll`

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.50 | 59.45 … 59.55 | 59.55 | 59.50 ± 0.05 | 59.45 … 59.55 | 6 (6) | 59.45, 59.55, 59.45, 59.55, 59.45, 59.55 |
| lokyr-b | 59.60 | 59.50 … 59.70 | 59.73 | 59.60 ± 0.10 | 59.45 … 59.75 | 6 (6) | 59.55, 59.55, 59.65, 59.75, 59.65, 59.45 |

### The gap between two frames (ms), of `smooth-scroll`

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.42 | 16.40 … 16.45 | 17.36 | 16.50 ± 1.04 | 7.19 … 32.11 | 3591 (6) | 16.42, 16.40, 16.42, 16.43, 16.44, 16.43 |
| lokyr-b | 16.42 | 16.40 … 16.44 | 17.37 | 16.49 ± 1.05 | 8.03 … 33.35 | 3597 (6) | 16.44, 16.43, 16.43, 16.42, 16.42, 16.39 |

### Refreshes of a new frame (%), of `smooth-scroll`

`refreshes_with_frame`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 99.01 | 98.92 … 99.09 | 99.09 | 99.01 ± 0.09 | 98.92 … 99.09 | 6 (6) | 98.92, 99.09, 98.92, 99.09, 98.92, 99.09 |
| lokyr-b | 99.09 | 98.84 … 99.42 | 99.42 | 99.12 ± 0.27 | 98.76 … 99.42 | 6 (6) | 98.76, 99.09, 99.09, 99.42, 99.42, 98.92 |

### Frames shown a second (frames/s), of `smooth-scroll`

`frames_shown_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.40 | 59.35 … 59.45 | 59.45 | 59.40 ± 0.05 | 59.35 … 59.45 | 6 (6) | 59.35, 59.45, 59.35, 59.45, 59.35, 59.45 |
| lokyr-b | 59.45 | 59.30 … 59.65 | 59.65 | 59.47 ± 0.16 | 59.25 … 59.65 | 6 (6) | 59.25, 59.45, 59.45, 59.65, 59.65, 59.35 |

### Frames dropped (frames), of `smooth-scroll`

`frames_dropped`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 6 (6) | 0, 0, 0, 0, 0, 0 |
| lokyr-b | 0 | 0 … 1 | 1.5 | 0.3 ± 0.8 | 0 … 2 | 6 (6) | 2, 0, 0, 0, 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-motion-lokyr-a` | 21:43:17 | 116 | done | 2.09 → 5.73 | wdavdaemon_enterprise 24 %, wdavdaemon 16 %, epsext 15 % |
| `c1-r1-motion-lokyr-b` | 21:45:15 | 95 | done | 5.73 → 13.88 | duetexpertd 96 %, wdavdaemon_unprivileged 47 %, linkd 45 % |
| `c1-r2-frames-lokyr-a` | 21:46:52 | 35 | done | 13.88 → 9.28 | Google Chrome Helper (Aperitif Renderer) 37 %, wdavdaemon 26 %, wdavdaemon_enterprise 22 % |
| `c1-r2-frames-lokyr-b` | 21:47:29 | 35 | done | 8.69 → 6.11 | wdavdaemon_enterprise 24 %, wdavdaemon 22 %, epsext 18 % |
| `c2-r1-motion-lokyr-b` | 21:48:06 | 94 | done | 6.11 → 5.71 | wdavdaemon 20 %, epsext 16 %, wdavdaemon_enterprise 14 % |
| `c2-r1-motion-lokyr-a` | 21:49:43 | 96 | done | 5.71 → 5.74 | wdavdaemon 17 %, epsext 14 %, wdavdaemon_enterprise 13 % |
| `c2-r2-frames-lokyr-b` | 21:51:21 | 35 | done | 5.74 → 4.65 | wdavdaemon_enterprise 28 %, wdavdaemon 27 %, epsext 21 % |
| `c2-r2-frames-lokyr-a` | 21:51:58 | 34 | done | 4.65 → 3.68 | wdavdaemon_enterprise 30 %, wdavdaemon 25 %, epsext 21 % |
| `c3-r1-motion-lokyr-a` | 21:52:34 | 89 | done | 3.46 → 4.19 | wdavdaemon 24 %, epsext 19 %, wdavdaemon_enterprise 17 % |
| `c3-r1-motion-lokyr-b` | 21:54:05 | 91 | done | 3.94 → 4.45 | wdavdaemon 21 %, epsext 16 %, wdavdaemon_enterprise 15 % |
| `c3-r2-frames-lokyr-a` | 21:55:38 | 35 | done | 4.45 → 6.21 | wdavdaemon_enterprise 22 %, wdavdaemon 21 %, epsext 16 % |
| `c3-r2-frames-lokyr-b` | 21:56:15 | 34 | done | 5.79 → 4.36 | wdavdaemon_enterprise 23 %, wdavdaemon 21 %, epsext 17 % |
| `c4-r1-motion-lokyr-b` | 21:56:52 | 94 | done | 4.36 → 6.68 | wdavdaemon 24 %, epsext 18 %, wdavdaemon_enterprise 17 % |
| `c4-r1-motion-lokyr-a` | 21:58:27 | 94 | done | 6.68 → 8.17 | wdavdaemon 18 %, epsext 14 %, wdavdaemon_enterprise 13 % |
| `c4-r2-frames-lokyr-b` | 22:00:04 | 35 | done | 8.17 → 43.36 | wdavdaemon_enterprise 24 %, wdavdaemon 24 %, epsext 20 % |
| `c4-r2-frames-lokyr-a` | 22:00:40 | 34 | done | 40.13 → 26.03 | wdavdaemon 22 %, wdavdaemon_enterprise 21 %, epsext 18 % |
| `c5-r1-motion-lokyr-a` | 22:01:17 | 93 | done | 24.19 → 9.68 | wdavdaemon 17 %, epsext 14 %, wdavdaemon_enterprise 12 % |
| `c5-r1-motion-lokyr-b` | 22:02:52 | 102 | done | 9.06 → 5.23 | wdavdaemon 22 %, epsext 20 %, wdavdaemon_enterprise 16 % |
| `c5-r2-frames-lokyr-a` | 22:04:36 | 35 | done | 4.81 → 49.04 | wdavdaemon_enterprise 24 %, wdavdaemon 24 %, epsext 19 % |
| `c5-r2-frames-lokyr-b` | 22:05:12 | 35 | done | 45.19 → 26.48 | duetexpertd 27 %, wdavdaemon_enterprise 24 %, wdavdaemon 21 % |
| `c6-r1-motion-lokyr-b` | 22:05:49 | 98 | done | 26.48 → 8.85 | wdavdaemon 17 %, epsext 14 %, wdavdaemon_enterprise 13 % |
| `c6-r1-motion-lokyr-a` | 22:07:29 | 92 | done | 8.85 → 8.35 | wdavdaemon 22 %, epsext 18 %, wdavdaemon_enterprise 16 % |
| `c6-r2-frames-lokyr-b` | 22:09:03 | 34 | done | 7.76 → 5.04 | wdavdaemon_enterprise 24 %, wdavdaemon 20 %, epsext 17 % |
| `c6-r2-frames-lokyr-a` | 22:09:40 | 35 | done | 5.04 → 3.78 | wdavdaemon 30 %, wdavdaemon_enterprise 29 %, epsext 24 % |
