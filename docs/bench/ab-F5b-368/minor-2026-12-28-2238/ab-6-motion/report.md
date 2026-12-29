# ttybench session ab-6-motion

Measured from 2026-12-29 09:09 to 09:39 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 20 runs: 20 done, 0 failed, 0 skipped; 7 run again, disturbed by another process, 20 ran beside a tolerated process.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612201005) |
| lokyr-b | 1.9.1 (202612281812) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| motion · Frames a second of the motion (frames/s), kind drag | 57.97 | 58.61 | +0.64 (+1.1 %) | +0.00 … +1.27 | better |
| motion · Frames a second of the motion (frames/s), kind resize | 56.00 | 56.05 | +0.05 (+0.1 %) | -0.32 … +0.43 | within the noise |
| motion · Frames a second of the motion (frames/s), of `blur`, kind drag | 58.02 | 57.65 | -0.37 (-0.6 %) | -1.28 … +0.53 | within the noise |
| motion · Frames a second of the motion (frames/s), of `blur`, kind resize | 56.80 | 56.22 | -0.58 (-1.0 %) | -1.17 … +0.01 | within the noise |
| motion · Frames missed (frames), kind drag | 19 | 13.5 | -5.5 (-28.9 %) | -12 … +1 | within the noise |
| motion · Frames missed (frames), kind resize | 37.5 | 37 | -0.5 (-1.3 %) | -4 … +3 | within the noise |
| motion · Frames missed (frames), of `blur`, kind drag | 18.5 | 22 | +3.5 (+18.9 %) | -5 … +12 | within the noise |
| motion · Frames missed (frames), of `blur`, kind resize | 30 | 35.5 | +5.5 (+18.3 %) | +0 … +11 | within the noise |
| motion · The compositor's delay (ms), kind drag | 13.10 | 13.08 | -0.02 (-0.2 %) | -0.06 … +0.02 | within the noise |
| motion · The compositor's delay (ms), kind resize | 11.72 | 11.79 | +0.07 (+0.6 %) | -0.07 … +0.21 | within the noise |
| motion · The compositor's delay (ms), of `blur`, kind drag | 12.76 | 13.11 | +0.35 (+2.8 %) | +0.02 … +0.73 | **worse** |
| motion · The compositor's delay (ms), of `blur`, kind resize | 11.50 | 11.50 | +0.01 (+0.0 %) | -0.23 … +0.15 | within the noise |
| motion · Its CPU (%), kind drag | 3.85 | 3.76 | -0.09 (-2.3 %) | -0.18 … +0.00 | within the noise |
| motion · Its CPU (%), kind resize | 30.28 | 30.29 | +0.02 (+0.1 %) | -0.66 … +0.69 | within the noise |
| motion · Its CPU (%), of `blur`, kind drag | 3.96 | 3.44 | -0.52 (-13.2 %) | -1.00 … -0.05 | better |
| motion · Its CPU (%), of `blur`, kind resize | 30.19 | 30.69 | +0.50 (+1.7 %) | +0.26 … +0.75 | **worse** |
| motion · WindowServer's CPU (%), kind drag | 28.88 | 28.19 | -0.69 (-2.4 %) | -2.02 … +0.63 | within the noise |
| motion · WindowServer's CPU (%), kind resize | 38.24 | 37.87 | -0.37 (-1.0 %) | -2.44 … +1.69 | within the noise |
| motion · WindowServer's CPU (%), of `blur`, kind drag | 31.75 | 27.82 | -3.93 (-12.4 %) | -7.44 … -0.42 | better |
| motion · WindowServer's CPU (%), of `blur`, kind resize | 40.43 | 40.16 | -0.27 (-0.7 %) | -2.13 … +1.60 | within the noise |
| frames · A frame's GPU time (ms), of `smooth-scroll` | 0.274 | 0.274 | +0.000 (+0.0 %) | -0.001 … +0.001 | within the noise |
| frames · Frames a second on the GPU (frames/s), of `smooth-scroll` | 60.45 | 60.45 | -0.00 (-0.0 %) | -0.00 … -0.00 | lower |
| frames · The gap between two frames (ms), of `smooth-scroll` | 16.43 | 16.41 | -0.02 (-0.1 %) | -0.07 … +0.02 | within the noise |
| frames · Refreshes of a new frame (%), of `smooth-scroll` | 100 | 100 | +0 (+0.0 %) | +0 … +0 | within the noise |
| frames · Frames shown a second (frames/s), of `smooth-scroll` | 60.35 | 60.35 | -0.00 (-0.0 %) | -0.00 … -0.00 | lower |
| frames · Frames dropped (frames), of `smooth-scroll` | 0 | 0 | +0 | +0 … +0 | within the noise |

## motion

### Frames a second of the motion (frames/s), kind drag

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 57.97 | 57.33 … 58.60 | 58.54 | 57.97 ± 0.90 | 57.33 … 58.60 | 2 (2) | 58.60, 57.33 |
| lokyr-b | 58.61 | 58.61 … 58.61 | 58.61 | 58.61 ± 0.00 | 58.61 … 58.61 | 2 (2) | 58.61, 58.61 |

### Frames a second of the motion (frames/s), kind resize

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 56.00 | 55.95 … 56.05 | 56.05 | 56.00 ± 0.07 | 55.95 … 56.05 | 2 (2) | 55.95, 56.05 |
| lokyr-b | 56.05 | 55.73 … 56.37 | 56.34 | 56.05 ± 0.45 | 55.73 … 56.37 | 2 (2) | 55.73, 56.37 |

### Frames a second of the motion (frames/s), of `blur`, kind drag

`frames_per_s`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 58.02 | 57.33 … 58.71 | 58.64 | 58.02 ± 0.98 | 57.33 … 58.71 | 2 (2) | 58.71, 57.33 |
| lokyr-b | 57.65 | 57.44 … 57.86 | 57.84 | 57.65 ± 0.30 | 57.44 … 57.86 | 2 (2) | 57.86, 57.44 |

### Frames a second of the motion (frames/s), of `blur`, kind resize

`frames_per_s`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 56.80 | 56.27 … 57.33 | 57.28 | 56.80 ± 0.75 | 56.27 … 57.33 | 2 (2) | 57.33, 56.27 |
| lokyr-b | 56.22 | 56.16 … 56.27 | 56.27 | 56.22 ± 0.08 | 56.16 … 56.27 | 2 (2) | 56.16, 56.27 |

### Frames missed (frames), kind drag

`missed_frames`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 19 | 13 … 25 | 24.4 | 19 ± 8.5 | 13 … 25 | 2 (2) | 13, 25 |
| lokyr-b | 13.5 | 13 … 14 | 13.9 | 13.5 ± 0.7 | 13 … 14 | 2 (2) | 14, 13 |

### Frames missed (frames), kind resize

`missed_frames`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 37.5 | 37 … 38 | 38.0 | 37.5 ± 0.7 | 37 … 38 | 2 (2) | 38, 37 |
| lokyr-b | 37 | 34 … 40 | 39.7 | 37 ± 4.2 | 34 … 40 | 2 (2) | 40, 34 |

### Frames missed (frames), of `blur`, kind drag

`missed_frames`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 18.5 | 12 … 25 | 24.4 | 18.5 ± 9.2 | 12 … 25 | 2 (2) | 12, 25 |
| lokyr-b | 22 | 20 … 24 | 23.8 | 22 ± 2.8 | 20 … 24 | 2 (2) | 20, 24 |

### Frames missed (frames), of `blur`, kind resize

`missed_frames`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30 | 25 … 35 | 34.5 | 30 ± 7.1 | 25 … 35 | 2 (2) | 25, 35 |
| lokyr-b | 35.5 | 35 … 36 | 36.0 | 35.5 ± 0.7 | 35 … 36 | 2 (2) | 36, 35 |

### The compositor's delay (ms), kind drag

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 13.10 | 13.07 … 13.13 | 14.31 | 13.77 ± 2.93 | 10.91 … 29.26 | 1090 (2) | 13.08, 13.12 |
| lokyr-b | 13.08 | 13.06 … 13.10 | 14.07 | 13.40 ± 1.94 | 5.25 … 28.97 | 1102 (2) | 13.08, 13.08 |

### The compositor's delay (ms), kind resize

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.72 | 11.63 … 11.80 | 13.06 | 12.15 ± 2.68 | 5.51 … 29.06 | 1053 (2) | 11.67, 11.78 |
| lokyr-b | 11.79 | 11.68 … 11.89 | 13.53 | 12.50 ± 3.51 | 5.20 … 29.59 | 1054 (2) | 11.74, 11.86 |

### The compositor's delay (ms), of `blur`, kind drag

`compositor_delay_ms`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.76 | 12.61 … 12.87 | 13.59 | 12.92 ± 1.80 | 7.11 … 29.15 | 1091 (2) | 12.84, 12.62 |
| lokyr-b | 13.11 | 12.84 … 13.38 | 13.97 | 13.49 ± 2.70 | 10.49 … 30.61 | 1084 (2) | 13.35, 12.86 |

### The compositor's delay (ms), of `blur`, kind resize

`compositor_delay_ms`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.50 | 11.43 … 11.59 | 27.24 | 12.88 ± 4.62 | 8.46 … 29.39 | 1068 (2) | 11.55, 11.47 |
| lokyr-b | 11.50 | 11.30 … 11.61 | 28.32 | 13.18 ± 5.20 | 8.33 … 29.62 | 1057 (2) | 11.33, 11.59 |

### Its CPU (%), kind drag

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.85 | 3.77 … 3.92 | 3.91 | 3.85 ± 0.11 | 3.77 … 3.92 | 2 (2) | 3.92, 3.77 |
| lokyr-b | 3.76 | 3.74 … 3.77 | 3.77 | 3.76 ± 0.02 | 3.74 … 3.77 | 2 (2) | 3.74, 3.77 |

### Its CPU (%), kind resize

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.28 | 29.65 … 30.90 | 30.84 | 30.28 ± 0.88 | 29.65 … 30.90 | 2 (2) | 30.90, 29.65 |
| lokyr-b | 30.29 | 30.24 … 30.35 | 30.34 | 30.29 ± 0.08 | 30.24 … 30.35 | 2 (2) | 30.24, 30.35 |

### Its CPU (%), of `blur`, kind drag

`terminal_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.96 | 3.86 … 4.07 | 4.06 | 3.96 ± 0.15 | 3.86 … 4.07 | 2 (2) | 3.86, 4.07 |
| lokyr-b | 3.44 | 3.07 … 3.81 | 3.78 | 3.44 ± 0.53 | 3.07 … 3.81 | 2 (2) | 3.07, 3.81 |

### Its CPU (%), of `blur`, kind resize

`terminal_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.19 | 30.13 … 30.25 | 30.24 | 30.19 ± 0.08 | 30.13 … 30.25 | 2 (2) | 30.25, 30.13 |
| lokyr-b | 30.69 | 30.50 … 30.88 | 30.86 | 30.69 ± 0.27 | 30.50 … 30.88 | 2 (2) | 30.50, 30.88 |

### WindowServer's CPU (%), kind drag

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 28.88 | 27.98 … 29.79 | 29.70 | 28.88 ± 1.28 | 27.98 … 29.79 | 2 (2) | 29.79, 27.98 |
| lokyr-b | 28.19 | 27.77 … 28.61 | 28.57 | 28.19 ± 0.59 | 27.77 … 28.61 | 2 (2) | 27.77, 28.61 |

### WindowServer's CPU (%), kind resize

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 38.24 | 37.57 … 38.92 | 38.85 | 38.24 ± 0.96 | 37.57 … 38.92 | 2 (2) | 38.92, 37.57 |
| lokyr-b | 37.87 | 36.48 … 39.26 | 39.12 | 37.87 ± 1.97 | 36.48 … 39.26 | 2 (2) | 39.26, 36.48 |

### WindowServer's CPU (%), of `blur`, kind drag

`window_server_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.75 | 30.85 … 32.65 | 32.56 | 31.75 ± 1.27 | 30.85 … 32.65 | 2 (2) | 30.85, 32.65 |
| lokyr-b | 27.82 | 25.21 … 30.43 | 30.17 | 27.82 ± 3.69 | 25.21 … 30.43 | 2 (2) | 25.21, 30.43 |

### WindowServer's CPU (%), of `blur`, kind resize

`window_server_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 40.43 | 39.78 … 41.07 | 41.01 | 40.43 ± 0.91 | 39.78 … 41.07 | 2 (2) | 41.07, 39.78 |
| lokyr-b | 40.16 | 38.94 … 41.38 | 41.26 | 40.16 ± 1.73 | 38.94 … 41.38 | 2 (2) | 41.38, 38.94 |

## frames

### A frame's GPU time (ms), of `smooth-scroll`

`frame_gpu_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.274 | 0.273 … 0.274 | 0.277 | 0.274 ± 0.002 | 0.266 … 0.290 | 1218 (2) | 0.274, 0.274 |
| lokyr-b | 0.274 | 0.273 … 0.274 | 0.277 | 0.274 ± 0.011 | 0.268 … 0.511 | 1218 (2) | 0.274, 0.273 |

### Frames a second on the GPU (frames/s), of `smooth-scroll`

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.45 | 60.45 … 60.45 | 60.45 | 60.45 ± 0.00 | 60.45 … 60.45 | 2 (2) | 60.45, 60.45 |
| lokyr-b | 60.45 | 60.44 … 60.45 | 60.45 | 60.45 ± 0.00 | 60.44 … 60.45 | 2 (2) | 60.44, 60.45 |

### The gap between two frames (ms), of `smooth-scroll`

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.43 | 16.40 … 16.47 | 17.37 | 16.50 ± 1.05 | 7.46 … 26.03 | 1216 (2) | 16.43, 16.43 |
| lokyr-b | 16.41 | 16.38 … 16.44 | 17.41 | 16.49 ± 0.96 | 12.14 … 26.38 | 1216 (2) | 16.42, 16.40 |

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
| lokyr-a | 60.35 | 60.35 … 60.35 | 60.35 | 60.35 ± 0.00 | 60.35 … 60.35 | 2 (2) | 60.35, 60.35 |
| lokyr-b | 60.35 | 60.35 … 60.35 | 60.35 | 60.35 ± 0.00 | 60.35 … 60.35 | 2 (2) | 60.35, 60.35 |

### Frames dropped (frames), of `smooth-scroll`

`frames_dropped`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-motion-lokyr-a` | 09:09:40 | 45 | disturbed, run again | 0 s | 1.04 → 1.77 | a security agent 32 %, a security agent 12 % | BackgroundShortcutRunner 58 % for 6 s; a security agent 89 % for 12 s, a security agent 49 % for 8 s, tolerated |
| `c1-r1-motion-lokyr-a` | 09:10:32 | 25 | done | 0 s | 1.73 → 1.55 | a security agent 31 %, a security agent 13 % | a security agent 70 % for 8 s, tolerated |
| `c1-r1-motion-lokyr-b` | 09:11:05 | 25 | disturbed, run again | 0 s | 1.43 → 1.67 | a security agent 47 %, a security agent 11 % | Google Chrome Helper (Aperitif Renderer) 39 % for 4 s; a security agent 88 % for 6 s, tolerated |
| `c1-r1-motion-lokyr-b` | 09:11:37 | 25 | done | 0 s | 1.56 → 2.75 | a security agent 38 %, a security agent 15 % | a security agent 70 % for 8 s, tolerated |
| `c1-r2-motion-lokyr-a` | 09:12:10 | 25 | done | 0 s | 2.55 → 2.42 | a security agent 40 %, a security agent 14 % | a security agent 78 % for 8 s, tolerated |
| `c1-r2-motion-lokyr-b` | 09:12:42 | 27 | done | 0 s | 2.30 → 6.74 | a security agent 37 %, a security agent 12 % | a security agent 90 % for 8 s, tolerated |
| `c1-r3-frames-lokyr-a` | 09:15:24 | 39 | disturbed, run again | 2 min 8 s | 2.15 → 1.84 | a security agent 95 %, a security agent 16 %, fseventsd 13 % | duetexpertd 87 % for 4 s; a security agent 85 % for 10 s, a security agent 66 % for 6 s, tolerated |
| `c1-r3-frames-lokyr-a` | 09:16:43 | 32 | done | 32 s | 1.83 → 1.82 | a security agent 117 %, a security agent 23 %, fseventsd 19 % | a security agent 88 % for 10 s, tolerated |
| `c1-r3-frames-lokyr-b` | 09:17:44 | 34 | done | 21 s | 2.24 → 2.30 | a security agent 82 %, a security agent 23 %, fseventsd 19 % | a security agent 90 % for 10 s, tolerated |
| `c1-r4-motion-lokyr-a` | 09:18:25 | 25 | done | 0 s | 2.11 → 2.67 | a security agent 34 %, a security agent 20 %, Google Chrome Helper (Aperitif Renderer) 12 % | a security agent 73 % for 8 s, tolerated |
| `c1-r4-motion-lokyr-b` | 09:20:44 | 25 | done | 1 min 46 s | 1.63 → 2.66 | a security agent 43 %, a security agent 16 % | a security agent 88 % for 6 s, tolerated |
| `c1-r5-motion-lokyr-a` | 09:21:37 | 26 | done | 21 s | 2.18 → 3.03 | a security agent 54 %, Code Helper 12 % | a security agent 75 % for 8 s, tolerated |
| `c1-r5-motion-lokyr-b` | 09:22:11 | 26 | done | 0 s | 2.86 → 2.64 | a security agent 52 %, mds_stores 48 %, mds 17 % | a security agent 77 % for 8 s, a security agent 193 % for 4 s, tolerated |
| `c2-r1-motion-lokyr-b` | 09:24:10 | 27 | disturbed, run again | 1 min 25 s | 1.55 → 3.60 | backupd-helper 66 %, mds 58 %, a security agent 30 % | backupd-helper 56 % for 10 s, mds 47 % for 10 s; a security agent 79 % for 10 s, tolerated |
| `c2-r1-motion-lokyr-b` | 09:25:16 | 25 | done | 32 s | 2.61 → 2.19 | a security agent 40 %, a security agent 23 %, Code Helper 10 % | a security agent 86 % for 6 s, tolerated |
| `c2-r1-motion-lokyr-a` | 09:26:42 | 25 | disturbed, run again | 53 s | 1.50 → 1.64 | a security agent 38 %, a security agent 14 % | duetexpertd 50 % for 6 s; a security agent 88 % for 6 s, tolerated |
| `c2-r1-motion-lokyr-a` | 09:27:36 | 25 | done | 21 s | 1.44 → 2.42 | a security agent 44 %, a security agent 18 % | a security agent 87 % for 6 s, tolerated |
| `c2-r2-motion-lokyr-b` | 09:28:51 | 25 | done | 43 s | 2.04 → 2.51 | backupd-helper 82 %, mobileassetd 78 %, a security agent 36 % | a security agent 91 % for 6 s, tolerated |
| `c2-r2-motion-lokyr-a` | 09:31:11 | 25 | done | 1 min 46 s | 1.68 → 1.76 | a security agent 52 %, a security agent 20 % | a security agent 90 % for 6 s, tolerated |
| `c2-r3-frames-lokyr-b` | 09:32:58 | 35 | done | 1 min 14 s | 1.43 → 2.34 | a security agent 63 %, a security agent 16 %, fseventsd 13 % | a security agent 91 % for 10 s, a security agent 32 % for 4 s, tolerated |
| `c2-r3-frames-lokyr-a` | 09:33:40 | 31 | done | 0 s | 2.29 → 2.82 | a security agent 99 %, a security agent 18 %, fseventsd 15 % | a security agent 88 % for 10 s, tolerated |
| `c2-r4-motion-lokyr-b` | 09:34:19 | 25 | disturbed, run again | 0 s | 2.77 → 2.47 | a security agent 49 %, a security agent 20 % | duetexpertd 64 % for 4 s; a security agent 73 % for 8 s, tolerated |
| `c2-r4-motion-lokyr-b` | 09:35:13 | 25 | done | 21 s | 1.98 → 2.21 | duetexpertd 90 %, linkd 54 %, a security agent 46 % | a security agent 74 % for 8 s, tolerated |
| `c2-r4-motion-lokyr-a` | 09:35:45 | 25 | disturbed, run again | 0 s | 2.24 → 2.86 | a security agent 50 %, a security agent 19 % | BackgroundShortcutRunner 57 % for 8 s, siriactionsd 43 % for 4 s; a security agent 76 % for 8 s, tolerated |
| `c2-r4-motion-lokyr-a` | 09:36:39 | 26 | done | 21 s | 2.43 → 2.14 | a security agent 49 %, a security agent 24 %, Code Helper 10 % | a security agent 92 % for 6 s, tolerated |
| `c2-r5-motion-lokyr-b` | 09:37:44 | 26 | done | 32 s | 1.56 → 1.52 | a security agent 53 %, a security agent 18 % | a security agent 90 % for 6 s, tolerated |
| `c2-r5-motion-lokyr-a` | 09:38:50 | 26 | done | 32 s | 1.39 → 1.73 | a security agent 43 %, a security agent 19 %, Code Helper 16 % | a security agent 64 % for 6 s, tolerated |
