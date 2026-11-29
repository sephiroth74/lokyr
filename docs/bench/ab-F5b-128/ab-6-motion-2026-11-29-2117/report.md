# ttybench session ab-6-motion-2026-11-29-2117

Measured from 2026-11-29 21:17 to 21:33 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 12 runs: 12 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| motion · Frames a second of the motion (frames/s), kind drag | 58.02 | 57.81 | -0.21 (-0.4 %) | -1.28 … +0.85 | within the noise |
| motion · Frames a second of the motion (frames/s), kind resize | 56.70 | 56.21 | -0.48 (-0.8 %) | -1.07 … +0.10 | within the noise |
| motion · Frames missed (frames), kind drag | 18.5 | 20.5 | +2 (+10.8 %) | -8 … +12 | within the noise |
| motion · Frames missed (frames), kind resize | 31 | 35.5 | +4.5 (+14.5 %) | -1 … +10 | within the noise |
| motion · The compositor's delay (ms), kind drag | 13.05 | 13.09 | +0.04 (+0.3 %) | -0.20 … +0.24 | within the noise |
| motion · The compositor's delay (ms), kind resize | 12.36 | 12.30 | -0.06 (-0.5 %) | -0.26 … +0.23 | within the noise |
| motion · Its CPU (%), kind drag | 4.11 | 4.35 | +0.24 (+6.0 %) | -0.17 … +0.66 | within the noise |
| motion · Its CPU (%), kind resize | 30.51 | 30.27 | -0.24 (-0.8 %) | -0.95 … +0.48 | within the noise |
| motion · WindowServer's CPU (%), kind drag | 34.08 | 34.10 | +0.02 (+0.0 %) | -2.29 … +2.32 | within the noise |
| motion · WindowServer's CPU (%), kind resize | 37.59 | 38.69 | +1.10 (+2.9 %) | +0.72 … +1.48 | **worse** |
| frames · A frame's GPU time (ms), of `smooth-scroll` | 0.273 | 0.273 | -0.000 (-0.0 %) | -0.000 … +0.000 | within the noise |
| frames · Frames a second on the GPU (frames/s), of `smooth-scroll` | 59.75 | 59.55 | -0.20 (-0.3 %) | -0.30 … -0.10 | lower |
| frames · The gap between two frames (ms), of `smooth-scroll` | 16.42 | 16.43 | +0.01 (+0.1 %) | -0.04 … +0.05 | within the noise |
| frames · Refreshes of a new frame (%), of `smooth-scroll` | 99.25 | 98.92 | -0.33 (-0.3 %) | -0.49 … -0.16 | lower |
| frames · Frames shown a second (frames/s), of `smooth-scroll` | 59.55 | 59.35 | -0.20 (-0.3 %) | -0.30 … -0.10 | lower |
| frames · Frames dropped (frames), of `smooth-scroll` | 1 | 1 | +0 (+0.0 %) | -2 … +2 | within the noise |

## motion

### Frames a second of the motion (frames/s), kind drag

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 58.02 | 57.33 … 58.71 | 58.64 | 58.02 ± 0.98 | 57.33 … 58.71 | 2 (2) | 57.33, 58.71 |
| lokyr-b | 57.81 | 57.44 … 58.18 | 58.14 | 57.81 ± 0.53 | 57.44 … 58.18 | 2 (2) | 57.44, 58.18 |

### Frames a second of the motion (frames/s), kind resize

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 56.70 | 56.27 … 57.12 | 57.08 | 56.70 ± 0.60 | 56.27 … 57.12 | 2 (2) | 57.12, 56.27 |
| lokyr-b | 56.21 | 56.05 … 56.38 | 56.36 | 56.21 ± 0.23 | 56.05 … 56.38 | 2 (2) | 56.38, 56.05 |

### Frames missed (frames), kind drag

`missed_frames`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 18.5 | 12 … 25 | 24.4 | 18.5 ± 9.2 | 12 … 25 | 2 (2) | 25, 12 |
| lokyr-b | 20.5 | 17 … 24 | 23.6 | 20.5 ± 4.9 | 17 … 24 | 2 (2) | 24, 17 |

### Frames missed (frames), kind resize

`missed_frames`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31 | 27 … 35 | 34.6 | 31 ± 5.7 | 27 … 35 | 2 (2) | 27, 35 |
| lokyr-b | 35.5 | 34 … 37 | 36.9 | 35.5 ± 2.1 | 34 … 37 | 2 (2) | 34, 37 |

### The compositor's delay (ms), kind drag

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 13.05 | 12.93 … 13.15 | 23.45 | 13.68 ± 3.64 | 8.50 … 30.69 | 1091 (2) | 12.99, 13.11 |
| lokyr-b | 13.09 | 12.88 … 13.24 | 13.74 | 12.92 ± 0.72 | 6.52 … 18.74 | 1087 (2) | 12.94, 13.21 |

### The compositor's delay (ms), kind resize

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.36 | 12.10 … 12.49 | 13.36 | 12.59 ± 3.14 | 4.33 … 30.75 | 1066 (2) | 12.46, 12.20 |
| lokyr-b | 12.30 | 12.18 … 12.39 | 13.25 | 12.56 ± 3.13 | 6.73 … 30.67 | 1057 (2) | 12.31, 12.27 |

### Its CPU (%), kind drag

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 4.11 | 3.82 … 4.39 | 4.36 | 4.11 ± 0.41 | 3.82 … 4.39 | 2 (2) | 4.39, 3.82 |
| lokyr-b | 4.35 | 4.22 … 4.48 | 4.47 | 4.35 ± 0.18 | 4.22 … 4.48 | 2 (2) | 4.48, 4.22 |

### Its CPU (%), kind resize

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.51 | 30.12 … 30.89 | 30.85 | 30.51 ± 0.54 | 30.12 … 30.89 | 2 (2) | 30.89, 30.12 |
| lokyr-b | 30.27 | 29.94 … 30.60 | 30.57 | 30.27 ± 0.47 | 29.94 … 30.60 | 2 (2) | 30.60, 29.94 |

### WindowServer's CPU (%), kind drag

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 34.08 | 33.18 … 34.99 | 34.90 | 34.08 ± 1.29 | 33.18 … 34.99 | 2 (2) | 34.99, 33.18 |
| lokyr-b | 34.10 | 32.71 … 35.49 | 35.35 | 34.10 ± 1.97 | 32.71 … 35.49 | 2 (2) | 35.49, 32.71 |

### WindowServer's CPU (%), kind resize

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 37.59 | 37.41 … 37.76 | 37.74 | 37.59 ± 0.25 | 37.41 … 37.76 | 2 (2) | 37.41, 37.76 |
| lokyr-b | 38.69 | 38.48 … 38.89 | 38.87 | 38.69 ± 0.28 | 38.48 … 38.89 | 2 (2) | 38.48, 38.89 |

## frames

### A frame's GPU time (ms), of `smooth-scroll`

`frame_gpu_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.273 | 0.273 … 0.273 | 0.276 | 0.273 ± 0.007 | 0.266 … 0.497 | 1204 (2) | 0.273, 0.273 |
| lokyr-b | 0.273 | 0.272 … 0.273 | 0.276 | 0.273 ± 0.009 | 0.266 … 0.566 | 1200 (2) | 0.273, 0.273 |

### Frames a second on the GPU (frames/s), of `smooth-scroll`

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.75 | 59.65 … 59.85 | 59.84 | 59.75 ± 0.14 | 59.65 … 59.85 | 2 (2) | 59.85, 59.65 |
| lokyr-b | 59.55 | 59.55 … 59.55 | 59.55 | 59.55 ± 0.00 | 59.55 … 59.55 | 2 (2) | 59.55, 59.55 |

### The gap between two frames (ms), of `smooth-scroll`

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.42 | 16.40 … 16.46 | 17.39 | 16.53 ± 1.22 | 7.07 … 33.44 | 1202 (2) | 16.42, 16.42 |
| lokyr-b | 16.43 | 16.40 … 16.47 | 17.37 | 16.50 ± 1.03 | 8.64 … 33.10 | 1198 (2) | 16.42, 16.44 |

### Refreshes of a new frame (%), of `smooth-scroll`

`refreshes_with_frame`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 99.25 | 99.25 … 99.25 | 99.25 | 99.25 ± 0.00 | 99.25 … 99.25 | 2 (2) | 99.25, 99.25 |
| lokyr-b | 98.92 | 98.76 … 99.09 | 99.07 | 98.92 ± 0.23 | 98.76 … 99.09 | 2 (2) | 99.09, 98.76 |

### Frames shown a second (frames/s), of `smooth-scroll`

`frames_shown_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.55 | 59.55 … 59.55 | 59.55 | 59.55 ± 0.00 | 59.55 … 59.55 | 2 (2) | 59.55, 59.55 |
| lokyr-b | 59.35 | 59.26 … 59.45 | 59.44 | 59.35 ± 0.14 | 59.26 … 59.45 | 2 (2) | 59.45, 59.26 |

### Frames dropped (frames), of `smooth-scroll`

`frames_dropped`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 1 | 0 … 2 | 1.9 | 1 ± 1.4 | 0 … 2 | 2 (2) | 2, 0 |
| lokyr-b | 1 | 0 … 2 | 1.9 | 1 ± 1.4 | 0 … 2 | 2 (2) | 0, 2 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-motion-lokyr-a` | 21:17:59 | 107 | done | 2.59 → 5.76 | wdavdaemon_enterprise 33 %, wdavdaemon 22 %, epsext 18 % |
| `c1-r1-motion-lokyr-b` | 21:19:48 | 103 | done | 5.76 → 6.85 | wdavdaemon 19 %, wdavdaemon_enterprise 17 %, epsext 16 % |
| `c1-r2-motion-lokyr-a` | 21:21:34 | 103 | done | 6.85 → 6.84 | wdavdaemon_enterprise 24 %, wdavdaemon 18 %, epsext 15 % |
| `c1-r2-motion-lokyr-b` | 21:23:19 | 94 | done | 6.84 → 6.18 | wdavdaemon_enterprise 24 %, wdavdaemon 19 %, epsext 15 % |
| `c1-r3-frames-lokyr-a` | 21:24:55 | 35 | done | 6.18 → 6.39 | wdavdaemon_enterprise 63 %, wdavdaemon 19 %, epsext 16 % |
| `c1-r3-frames-lokyr-b` | 21:25:32 | 34 | done | 5.95 → 4.23 | wdavdaemon_enterprise 61 %, wdavdaemon 23 %, epsext 19 % |
| `c2-r1-motion-lokyr-b` | 21:26:08 | 88 | done | 4.23 → 3.31 | wdavdaemon_enterprise 22 %, wdavdaemon 15 %, epsext 12 % |
| `c2-r1-motion-lokyr-a` | 21:27:38 | 94 | done | 3.31 → 7.04 | wdavdaemon 23 %, wdavdaemon_enterprise 20 %, epsext 19 % |
| `c2-r2-motion-lokyr-b` | 21:29:15 | 94 | done | 7.04 → 6.46 | wdavdaemon_enterprise 30 %, wdavdaemon 21 %, epsext 18 % |
| `c2-r2-motion-lokyr-a` | 21:30:51 | 91 | done | 6.46 → 4.75 | wdavdaemon_enterprise 24 %, wdavdaemon 22 %, epsext 18 % |
| `c2-r3-frames-lokyr-b` | 21:32:25 | 35 | done | 4.75 → 5.05 | wdavdaemon_enterprise 92 %, wdavdaemon 26 %, epsext 21 % |
| `c2-r3-frames-lokyr-a` | 21:33:01 | 34 | done | 5.05 → 4.04 | wdavdaemon_enterprise 72 %, wdavdaemon 23 %, epsext 18 % |
