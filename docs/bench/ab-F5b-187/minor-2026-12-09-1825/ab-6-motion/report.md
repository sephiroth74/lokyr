# ttybench session ab-6-motion

Measured from 2026-12-09 19:02 to 19:12 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 20 runs: 20 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612042241) |
| lokyr-b | 1.7.1 (202612091320) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| motion · Frames a second of the motion (frames/s), kind drag | 57.49 | 58.08 | +0.59 (+1.0 %) | +0.11 … +1.07 | better |
| motion · Frames a second of the motion (frames/s), kind resize | 56.48 | 56.27 | -0.21 (-0.4 %) | -1.49 … +1.06 | within the noise |
| motion · Frames a second of the motion (frames/s), of `blur`, kind drag | 58.18 | 57.44 | -0.74 (-1.3 %) | -1.60 … +0.11 | within the noise |
| motion · Frames a second of the motion (frames/s), of `blur`, kind resize | 56.43 | 56.16 | -0.27 (-0.5 %) | -1.38 … +0.84 | within the noise |
| motion · Frames missed (frames), kind drag | 23.5 | 18 | -5.5 (-23.4 %) | -10 … -1 | better |
| motion · Frames missed (frames), kind resize | 33 | 35 | +2 (+6.1 %) | -10 … +14 | within the noise |
| motion · Frames missed (frames), of `blur`, kind drag | 17.5 | 24 | +6.5 (+37.1 %) | -1 … +14 | within the noise |
| motion · Frames missed (frames), of `blur`, kind resize | 33.5 | 36 | +2.5 (+7.5 %) | -8 … +13 | within the noise |
| motion · The compositor's delay (ms), kind drag | 12.68 | 12.80 | +0.12 (+0.9 %) | -0.41 … +0.61 | within the noise |
| motion · The compositor's delay (ms), kind resize | 10.99 | 11.06 | +0.07 (+0.7 %) | -0.05 … +0.20 | within the noise |
| motion · The compositor's delay (ms), of `blur`, kind drag | 12.21 | 12.03 | -0.18 (-1.5 %) | -0.83 … +0.45 | within the noise |
| motion · The compositor's delay (ms), of `blur`, kind resize | 10.74 | 11.52 | +0.78 (+7.3 %) | -0.32 … +1.47 | within the noise |
| motion · Its CPU (%), kind drag | 3.93 | 3.67 | -0.25 (-6.5 %) | -0.62 … +0.12 | within the noise |
| motion · Its CPU (%), kind resize | 31.50 | 31.45 | -0.05 (-0.2 %) | -0.87 … +0.77 | within the noise |
| motion · Its CPU (%), of `blur`, kind drag | 4.09 | 4.21 | +0.12 (+2.9 %) | -0.40 … +0.64 | within the noise |
| motion · Its CPU (%), of `blur`, kind resize | 30.24 | 26.65 | -3.59 (-11.9 %) | -9.02 … +1.84 | within the noise |
| motion · WindowServer's CPU (%), kind drag | 34.09 | 32.44 | -1.65 (-4.8 %) | -4.79 … +1.49 | within the noise |
| motion · WindowServer's CPU (%), kind resize | 43.57 | 43.25 | -0.32 (-0.7 %) | -1.18 … +0.55 | within the noise |
| motion · WindowServer's CPU (%), of `blur`, kind drag | 35.89 | 36.77 | +0.87 (+2.4 %) | -3.38 … +5.13 | within the noise |
| motion · WindowServer's CPU (%), of `blur`, kind resize | 44.53 | 39.26 | -5.27 (-11.8 %) | -13.43 … +2.89 | within the noise |
| frames · A frame's GPU time (ms), of `smooth-scroll` | 0.274 | 0.273 | -0.001 (-0.2 %) | -0.001 … -0.000 | better |
| frames · Frames a second on the GPU (frames/s), of `smooth-scroll` | 60.50 | 60.40 | -0.10 (-0.2 %) | -0.20 … -0.00 | lower |
| frames · The gap between two frames (ms), of `smooth-scroll` | 16.43 | 16.43 | +0.00 (+0.0 %) | -0.06 … +0.04 | within the noise |
| frames · Refreshes of a new frame (%), of `smooth-scroll` | 100 | 100 | +0 (+0.0 %) | +0 … +0 | within the noise |
| frames · Frames shown a second (frames/s), of `smooth-scroll` | 60.45 | 60.30 | -0.15 (-0.2 %) | -0.20 … -0.10 | lower |
| frames · Frames dropped (frames), of `smooth-scroll` | 0 | 0 | +0 | +0 … +0 | within the noise |

## motion

### Frames a second of the motion (frames/s), kind drag

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 57.49 | 57.22 … 57.76 | 57.73 | 57.49 ± 0.38 | 57.22 … 57.76 | 2 (2) | 57.76, 57.22 |
| lokyr-b | 58.08 | 57.86 … 58.30 | 58.28 | 58.08 ± 0.31 | 57.86 … 58.30 | 2 (2) | 58.30, 57.86 |

### Frames a second of the motion (frames/s), kind resize

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 56.48 | 55.84 … 57.12 | 57.05 | 56.48 ± 0.90 | 55.84 … 57.12 | 2 (2) | 57.12, 55.84 |
| lokyr-b | 56.27 | 55.63 … 56.90 | 56.84 | 56.27 ± 0.90 | 55.63 … 56.90 | 2 (2) | 56.90, 55.63 |

### Frames a second of the motion (frames/s), of `blur`, kind drag

`frames_per_s`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 58.18 | 57.44 … 58.93 | 58.85 | 58.18 ± 1.05 | 57.44 … 58.93 | 2 (2) | 57.44, 58.93 |
| lokyr-b | 57.44 | 57.33 … 57.54 | 57.53 | 57.44 ± 0.15 | 57.33 … 57.54 | 2 (2) | 57.54, 57.33 |

### Frames a second of the motion (frames/s), of `blur`, kind resize

`frames_per_s`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 56.43 | 56.17 … 56.69 | 56.67 | 56.43 ± 0.37 | 56.17 … 56.69 | 2 (2) | 56.17, 56.69 |
| lokyr-b | 56.16 | 55.31 … 57.01 | 56.93 | 56.16 ± 1.20 | 55.31 … 57.01 | 2 (2) | 57.01, 55.31 |

### Frames missed (frames), kind drag

`missed_frames`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 23.5 | 21 … 26 | 25.8 | 23.5 ± 3.5 | 21 … 26 | 2 (2) | 21, 26 |
| lokyr-b | 18 | 16 … 20 | 19.8 | 18 ± 2.8 | 16 … 20 | 2 (2) | 16, 20 |

### Frames missed (frames), kind resize

`missed_frames`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 33 | 27 … 39 | 38.4 | 33 ± 8.5 | 27 … 39 | 2 (2) | 27, 39 |
| lokyr-b | 35 | 29 … 41 | 40.4 | 35 ± 8.5 | 29 … 41 | 2 (2) | 29, 41 |

### Frames missed (frames), of `blur`, kind drag

`missed_frames`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 17.5 | 11 … 24 | 23.4 | 17.5 ± 9.2 | 11 … 24 | 2 (2) | 24, 11 |
| lokyr-b | 24 | 23 … 25 | 24.9 | 24 ± 1.4 | 23 … 25 | 2 (2) | 23, 25 |

### Frames missed (frames), of `blur`, kind resize

`missed_frames`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 33.5 | 31 … 36 | 35.8 | 33.5 ± 3.5 | 31 … 36 | 2 (2) | 36, 31 |
| lokyr-b | 36 | 28 … 44 | 43.2 | 36 ± 11.3 | 28 … 44 | 2 (2) | 28, 44 |

### The compositor's delay (ms), kind drag

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.68 | 12.49 … 12.87 | 26.42 | 13.84 ± 4.25 | 5.26 … 29.21 | 1081 (2) | 12.84, 12.55 |
| lokyr-b | 12.80 | 12.41 … 13.17 | 14.05 | 13.15 ± 2.92 | 5.04 … 30.07 | 1092 (2) | 13.14, 12.44 |

### The compositor's delay (ms), kind resize

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 10.99 | 10.89 … 11.10 | 25.69 | 11.92 ± 3.58 | 6.38 … 27.84 | 1062 (2) | 11.06, 10.94 |
| lokyr-b | 11.06 | 10.99 … 11.14 | 25.26 | 11.93 ± 3.58 | 4.59 … 29.26 | 1058 (2) | 11.06, 11.07 |

### The compositor's delay (ms), of `blur`, kind drag

`compositor_delay_ms`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.21 | 11.81 … 12.71 | 13.26 | 12.21 ± 0.82 | 7.90 … 14.59 | 1094 (2) | 12.67, 11.84 |
| lokyr-b | 12.03 | 11.81 … 12.38 | 13.21 | 12.24 ± 1.89 | 7.73 … 28.70 | 1080 (2) | 11.83, 12.26 |

### The compositor's delay (ms), of `blur`, kind resize

`compositor_delay_ms`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 10.74 | 10.59 … 10.97 | 12.19 | 10.92 ± 0.84 | 5.57 … 15.56 | 1061 (2) | 10.91, 10.62 |
| lokyr-b | 11.52 | 10.60 … 12.12 | 12.99 | 11.59 ± 2.11 | 5.38 … 29.43 | 1056 (2) | 10.62, 12.07 |

### Its CPU (%), kind drag

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.93 | 3.88 … 3.98 | 3.97 | 3.93 ± 0.07 | 3.88 … 3.98 | 2 (2) | 3.98, 3.88 |
| lokyr-b | 3.67 | 3.35 … 3.99 | 3.96 | 3.67 ± 0.45 | 3.35 … 3.99 | 2 (2) | 3.35, 3.99 |

### Its CPU (%), kind resize

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.50 | 30.91 … 32.09 | 32.03 | 31.50 ± 0.84 | 30.91 … 32.09 | 2 (2) | 32.09, 30.91 |
| lokyr-b | 31.45 | 31.22 … 31.67 | 31.65 | 31.45 ± 0.32 | 31.22 … 31.67 | 2 (2) | 31.67, 31.22 |

### Its CPU (%), of `blur`, kind drag

`terminal_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 4.09 | 3.81 … 4.36 | 4.33 | 4.09 ± 0.39 | 3.81 … 4.36 | 2 (2) | 3.81, 4.36 |
| lokyr-b | 4.21 | 3.96 … 4.45 | 4.42 | 4.21 ± 0.34 | 3.96 … 4.45 | 2 (2) | 4.45, 3.96 |

### Its CPU (%), of `blur`, kind resize

`terminal_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.24 | 29.35 … 31.12 | 31.03 | 30.24 ± 1.25 | 29.35 … 31.12 | 2 (2) | 29.35, 31.12 |
| lokyr-b | 26.65 | 22.10 … 31.19 | 30.74 | 26.65 ± 6.43 | 22.10 … 31.19 | 2 (2) | 31.19, 22.10 |

### WindowServer's CPU (%), kind drag

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 34.09 | 33.61 … 34.57 | 34.52 | 34.09 ± 0.68 | 33.61 … 34.57 | 2 (2) | 34.57, 33.61 |
| lokyr-b | 32.44 | 29.78 … 35.10 | 34.83 | 32.44 ± 3.76 | 29.78 … 35.10 | 2 (2) | 29.78, 35.10 |

### WindowServer's CPU (%), kind resize

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 43.57 | 42.97 … 44.17 | 44.11 | 43.57 ± 0.85 | 42.97 … 44.17 | 2 (2) | 44.17, 42.97 |
| lokyr-b | 43.25 | 42.98 … 43.52 | 43.49 | 43.25 ± 0.38 | 42.98 … 43.52 | 2 (2) | 43.52, 42.98 |

### WindowServer's CPU (%), of `blur`, kind drag

`window_server_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 35.89 | 33.50 … 38.29 | 38.05 | 35.89 ± 3.39 | 33.50 … 38.29 | 2 (2) | 33.50, 38.29 |
| lokyr-b | 36.77 | 34.91 … 38.63 | 38.44 | 36.77 ± 2.63 | 34.91 … 38.63 | 2 (2) | 38.63, 34.91 |

### WindowServer's CPU (%), of `blur`, kind resize

`window_server_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 44.53 | 43.20 … 45.87 | 45.73 | 44.53 ± 1.89 | 43.20 … 45.87 | 2 (2) | 43.20, 45.87 |
| lokyr-b | 39.26 | 32.43 … 46.09 | 45.40 | 39.26 ± 9.65 | 32.43 … 46.09 | 2 (2) | 46.09, 32.43 |

## frames

### A frame's GPU time (ms), of `smooth-scroll`

`frame_gpu_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.274 | 0.274 … 0.274 | 0.277 | 0.274 ± 0.009 | 0.268 … 0.493 | 1219 (2) | 0.274, 0.274 |
| lokyr-b | 0.273 | 0.273 … 0.274 | 0.277 | 0.274 ± 0.010 | 0.267 … 0.532 | 1217 (2) | 0.274, 0.273 |

### Frames a second on the GPU (frames/s), of `smooth-scroll`

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.50 | 60.45 … 60.55 | 60.54 | 60.50 ± 0.07 | 60.45 … 60.55 | 2 (2) | 60.45, 60.55 |
| lokyr-b | 60.40 | 60.35 … 60.44 | 60.44 | 60.40 ± 0.07 | 60.35 … 60.44 | 2 (2) | 60.35, 60.44 |

### The gap between two frames (ms), of `smooth-scroll`

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.43 | 16.40 … 16.47 | 17.40 | 16.50 ± 1.05 | 9.75 … 29.51 | 1217 (2) | 16.43, 16.44 |
| lokyr-b | 16.43 | 16.40 … 16.46 | 17.39 | 16.51 ± 1.03 | 11.40 … 27.73 | 1215 (2) | 16.43, 16.43 |

### Refreshes of a new frame (%), of `smooth-scroll`

`refreshes_with_frame`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 100 | 100 … 100 | 100 | 100 ± 0 | 100 … 100 | 2 (2) | 100, 100 |
| lokyr-b | 100 | 100 … 100 | 100 | 100 ± 0 | 100 … 100 | 2 (2) | 100, 100 |

### Frames shown a second (frames/s), of `smooth-scroll`

`frames_shown_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.45 | 60.45 … 60.45 | 60.45 | 60.45 ± 0.00 | 60.45 … 60.45 | 2 (2) | 60.45, 60.45 |
| lokyr-b | 60.30 | 60.25 … 60.35 | 60.34 | 60.30 ± 0.07 | 60.25 … 60.35 | 2 (2) | 60.25, 60.35 |

### Frames dropped (frames), of `smooth-scroll`

`frames_dropped`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-motion-lokyr-a` | 19:02:49 | 26 | done | 1.53 → 1.75 | wdavdaemon_enterprise 66 % |
| `c1-r1-motion-lokyr-b` | 19:03:17 | 25 | done | 1.61 → 1.87 | wdavdaemon_enterprise 59 % |
| `c1-r2-motion-lokyr-a` | 19:03:44 | 26 | done | 1.87 → 2.18 | wdavdaemon_enterprise 94 %, Google Chrome Helper (Aperitif Renderer) 19 % |
| `c1-r2-motion-lokyr-b` | 19:04:11 | 25 | done | 2.08 → 3.31 | wdavdaemon_enterprise 90 % |
| `c1-r3-frames-lokyr-a` | 19:04:39 | 36 | done | 3.31 → 3.46 | wdavdaemon_enterprise 70 %, fseventsd 20 %, wdavdaemon 20 % |
| `c1-r3-frames-lokyr-b` | 19:05:17 | 32 | done | 3.27 → 3.25 | mds_stores 132 %, wdavdaemon_enterprise 109 %, mds 32 % |
| `c1-r4-motion-lokyr-a` | 19:05:51 | 25 | done | 3.47 → 3.14 | wdavdaemon_enterprise 66 % |
| `c1-r4-motion-lokyr-b` | 19:06:18 | 25 | done | 3.14 → 2.93 | wdavdaemon_enterprise 64 % |
| `c1-r5-motion-lokyr-a` | 19:06:45 | 26 | done | 2.93 → 2.73 | wdavdaemon_enterprise 104 % |
| `c1-r5-motion-lokyr-b` | 19:07:14 | 26 | done | 2.73 → 2.93 | wdavdaemon_enterprise 107 %, Creative Cloud Content Manager.node 11 % |
| `c2-r1-motion-lokyr-b` | 19:07:41 | 25 | done | 2.78 → 2.49 | wdavdaemon_enterprise 52 % |
| `c2-r1-motion-lokyr-a` | 19:08:08 | 25 | done | 2.49 → 2.92 | wdavdaemon_enterprise 50 % |
| `c2-r2-motion-lokyr-b` | 19:08:35 | 27 | done | 2.92 → 3.00 | wdavdaemon_enterprise 108 %, wdavdaemon 10 % |
| `c2-r2-motion-lokyr-a` | 19:09:04 | 25 | done | 3.00 → 3.62 | wdavdaemon_enterprise 52 %, Vorssaint 12 %, WindowServer 10 % |
| `c2-r3-frames-lokyr-b` | 19:09:31 | 31 | done | 3.62 → 4.41 | mds_stores 146 %, mds 59 %, wdavdaemon_enterprise 56 % |
| `c2-r3-frames-lokyr-a` | 19:10:05 | 31 | done | 4.41 → 3.36 | wdavdaemon_enterprise 72 %, wdavdaemon 19 %, fseventsd 17 % |
| `c2-r4-motion-lokyr-b` | 19:10:38 | 25 | done | 3.09 → 3.12 | wdavdaemon_enterprise 67 % |
| `c2-r4-motion-lokyr-a` | 19:11:06 | 26 | done | 3.12 → 2.82 | wdavdaemon_enterprise 71 % |
| `c2-r5-motion-lokyr-b` | 19:11:33 | 25 | done | 2.60 → 2.42 | jetbrains-toolbox 105 %, wdavdaemon_enterprise 81 % |
| `c2-r5-motion-lokyr-a` | 19:12:01 | 26 | done | 2.42 → 3.20 | wdavdaemon_enterprise 108 %, wdavdaemon 10 % |
