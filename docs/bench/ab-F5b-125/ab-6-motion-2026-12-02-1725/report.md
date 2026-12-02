# ttybench session ab-6-motion-2026-12-02-1725

Measured from 2026-12-02 17:25 to 18:40 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 20 runs: 20 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.2 (202612010909) |
| lokyr-b | 1.6.2 (202612021602) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| motion · Frames a second of the motion (frames/s), kind drag | 31.80 | 30.31 | -1.49 (-4.7 %) | -6.70 … +3.72 | within the noise |
| motion · Frames a second of the motion (frames/s), kind resize | 30.53 | 32.81 | +2.29 (+7.5 %) | -4.36 … +8.93 | within the noise |
| motion · Frames a second of the motion (frames/s), of `blur`, kind drag | 37.92 | 32.44 | -5.48 (-14.4 %) | -13.61 … +2.66 | within the noise |
| motion · Frames a second of the motion (frames/s), of `blur`, kind resize | 20.53 | 34.25 | +13.72 (+66.8 %) | +10.53 … +16.91 | better |
| motion · Frames missed (frames), kind drag | 265 | 279 | +14 (+5.3 %) | -35 … +63 | within the noise |
| motion · Frames missed (frames), kind resize | 268.5 | 220.5 | -48 (-17.9 %) | -116 … +20 | within the noise |
| motion · Frames missed (frames), of `blur`, kind drag | 203.5 | 207 | +3.5 (+1.7 %) | -71 … +78 | within the noise |
| motion · Frames missed (frames), of `blur`, kind resize | 343.5 | 211.5 | -132 (-38.4 %) | -156 … -108 | better |
| motion · The compositor's delay (ms), kind drag | 13.09 | 12.96 | -0.13 (-1.0 %) | -0.36 … +0.17 | within the noise |
| motion · The compositor's delay (ms), kind resize | 12.30 | 12.36 | +0.06 (+0.5 %) | -0.01 … +0.19 | within the noise |
| motion · The compositor's delay (ms), of `blur`, kind drag | 12.76 | 12.79 | +0.03 (+0.2 %) | -0.04 … +0.11 | within the noise |
| motion · The compositor's delay (ms), of `blur`, kind resize | 11.85 | 12.04 | +0.18 (+1.5 %) | +0.13 … +0.25 | **worse** |
| motion · Its CPU (%), kind drag | 2.40 | 2.63 | +0.22 (+9.3 %) | -0.21 … +0.66 | within the noise |
| motion · Its CPU (%), kind resize | 21.17 | 20.08 | -1.09 (-5.1 %) | -4.63 … +2.45 | within the noise |
| motion · Its CPU (%), of `blur`, kind drag | 2.70 | 2.51 | -0.19 (-7.1 %) | -0.72 … +0.34 | within the noise |
| motion · Its CPU (%), of `blur`, kind resize | 17.57 | 22.09 | +4.52 (+25.7 %) | +2.60 … +6.45 | **worse** |
| motion · WindowServer's CPU (%), kind drag | 20.88 | 22.49 | +1.61 (+7.7 %) | -1.58 … +4.81 | within the noise |
| motion · WindowServer's CPU (%), kind resize | 26.10 | 23.29 | -2.80 (-10.7 %) | -7.49 … +1.88 | within the noise |
| motion · WindowServer's CPU (%), of `blur`, kind drag | 25.59 | 23.16 | -2.43 (-9.5 %) | -6.78 … +1.93 | within the noise |
| motion · WindowServer's CPU (%), of `blur`, kind resize | 21.52 | 27.32 | +5.80 (+27.0 %) | +4.00 … +7.60 | **worse** |
| frames · A frame's GPU time (ms), of `smooth-scroll` | 0.273 | 0.274 | +0.001 (+0.3 %) | -0.000 … +0.002 | within the noise |
| frames · Frames a second on the GPU (frames/s), of `smooth-scroll` | 60.00 | 59.95 | -0.05 (-0.1 %) | -0.30 … +0.20 | within the noise |
| frames · The gap between two frames (ms), of `smooth-scroll` | 16.42 | 16.41 | -0.00 (-0.0 %) | -0.07 … +0.06 | within the noise |
| frames · Refreshes of a new frame (%), of `smooth-scroll` | 99.79 | 99.75 | -0.04 (-0.0 %) | -0.41 … +0.33 | within the noise |
| frames · Frames shown a second (frames/s), of `smooth-scroll` | 59.90 | 59.85 | -0.05 (-0.1 %) | -0.30 … +0.20 | within the noise |
| frames · Frames dropped (frames), of `smooth-scroll` | 0 | 0 | +0 | +0 … +0 | within the noise |

## motion

### Frames a second of the motion (frames/s), kind drag

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.80 | 31.06 … 32.55 | 32.47 | 31.80 ± 1.05 | 31.06 … 32.55 | 2 (2) | 32.55, 31.06 |
| lokyr-b | 30.31 | 25.85 … 34.78 | 34.33 | 30.31 ± 6.32 | 25.85 … 34.78 | 2 (2) | 25.85, 34.78 |

### Frames a second of the motion (frames/s), kind resize

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.53 | 24.89 … 36.16 | 35.60 | 30.53 ± 7.97 | 24.89 … 36.16 | 2 (2) | 36.16, 24.89 |
| lokyr-b | 32.81 | 31.80 … 33.82 | 33.72 | 32.81 ± 1.43 | 31.80 … 33.82 | 2 (2) | 31.80, 33.82 |

### Frames a second of the motion (frames/s), of `blur`, kind drag

`frames_per_s`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 37.92 | 34.99 … 40.84 | 40.55 | 37.92 ± 4.14 | 34.99 … 40.84 | 2 (2) | 40.84, 34.99 |
| lokyr-b | 32.44 | 27.23 … 37.65 | 37.13 | 32.44 ± 7.37 | 27.23 … 37.65 | 2 (2) | 37.65, 27.23 |

### Frames a second of the motion (frames/s), of `blur`, kind resize

`frames_per_s`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 20.53 | 17.98 … 23.08 | 22.83 | 20.53 ± 3.61 | 17.98 … 23.08 | 2 (2) | 23.08, 17.98 |
| lokyr-b | 34.25 | 33.61 … 34.89 | 34.82 | 34.25 ± 0.90 | 33.61 … 34.89 | 2 (2) | 33.61, 34.89 |

### Frames missed (frames), kind drag

`missed_frames`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 265 | 258 … 272 | 271.3 | 265 ± 9.9 | 258 … 272 | 2 (2) | 258, 272 |
| lokyr-b | 279 | 237 … 321 | 316.8 | 279 ± 59.4 | 237 … 321 | 2 (2) | 321, 237 |

### Frames missed (frames), kind resize

`missed_frames`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 268.5 | 226 … 311 | 306.8 | 268.5 ± 60.1 | 226 … 311 | 2 (2) | 226, 311 |
| lokyr-b | 220.5 | 195 … 246 | 243.4 | 220.5 ± 36.1 | 195 … 246 | 2 (2) | 195, 246 |

### Frames missed (frames), of `blur`, kind drag

`missed_frames`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 203.5 | 180 … 227 | 224.7 | 203.5 ± 33.2 | 180 … 227 | 2 (2) | 180, 227 |
| lokyr-b | 207 | 156 … 258 | 252.9 | 207 ± 72.1 | 156 … 258 | 2 (2) | 156, 258 |

### Frames missed (frames), of `blur`, kind resize

`missed_frames`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 343.5 | 340 … 347 | 346.6 | 343.5 ± 4.9 | 340 … 347 | 2 (2) | 347, 340 |
| lokyr-b | 211.5 | 191 … 232 | 229.9 | 211.5 ± 29.0 | 191 … 232 | 2 (2) | 232, 191 |

### The compositor's delay (ms), kind drag

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 13.09 | 12.81 … 13.26 | 13.98 | 12.97 ± 0.71 | 8.18 … 14.38 | 598 (2) | 12.84, 13.24 |
| lokyr-b | 12.96 | 12.87 … 13.00 | 13.53 | 13.05 ± 2.09 | 4.76 … 29.46 | 570 (2) | 12.89, 12.99 |

### The compositor's delay (ms), kind resize

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.30 | 12.18 … 12.35 | 28.58 | 15.27 ± 6.61 | 1.88 … 29.06 | 574 (2) | 12.23, 12.33 |
| lokyr-b | 12.36 | 12.33 … 12.39 | 28.58 | 13.72 ± 4.73 | 4.35 … 29.53 | 617 (2) | 12.37, 12.34 |

### The compositor's delay (ms), of `blur`, kind drag

`compositor_delay_ms`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.76 | 12.69 … 12.79 | 13.15 | 12.66 ± 0.60 | 4.81 … 14.29 | 713 (2) | 12.72, 12.78 |
| lokyr-b | 12.79 | 12.73 … 12.84 | 13.18 | 12.92 ± 2.06 | 8.78 … 30.78 | 610 (2) | 12.76, 12.81 |

### The compositor's delay (ms), of `blur`, kind resize

`compositor_delay_ms`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.85 | 11.80 … 11.89 | 12.33 | 11.72 ± 0.62 | 7.68 … 14.14 | 386 (2) | 11.87, 11.83 |
| lokyr-b | 12.04 | 12.01 … 12.08 | 28.28 | 13.30 ± 4.51 | 7.88 … 28.89 | 644 (2) | 12.03, 12.06 |

### Its CPU (%), kind drag

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.40 | 2.14 … 2.67 | 2.64 | 2.40 ± 0.38 | 2.14 … 2.67 | 2 (2) | 2.67, 2.14 |
| lokyr-b | 2.63 | 2.46 … 2.80 | 2.78 | 2.63 ± 0.24 | 2.46 … 2.80 | 2 (2) | 2.46, 2.80 |

### Its CPU (%), kind resize

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 21.17 | 18.24 … 24.10 | 23.81 | 21.17 ± 4.14 | 18.24 … 24.10 | 2 (2) | 24.10, 18.24 |
| lokyr-b | 20.08 | 19.48 … 20.69 | 20.63 | 20.08 ± 0.86 | 19.48 … 20.69 | 2 (2) | 19.48, 20.69 |

### Its CPU (%), of `blur`, kind drag

`terminal_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.70 | 2.45 … 2.96 | 2.93 | 2.70 ± 0.36 | 2.45 … 2.96 | 2 (2) | 2.45, 2.96 |
| lokyr-b | 2.51 | 2.23 … 2.79 | 2.76 | 2.51 ± 0.39 | 2.23 … 2.79 | 2 (2) | 2.79, 2.23 |

### Its CPU (%), of `blur`, kind resize

`terminal_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 17.57 | 16.34 … 18.81 | 18.68 | 17.57 ± 1.74 | 16.34 … 18.81 | 2 (2) | 16.34, 18.81 |
| lokyr-b | 22.09 | 21.40 … 22.78 | 22.71 | 22.09 ± 0.98 | 21.40 … 22.78 | 2 (2) | 21.40, 22.78 |

### WindowServer's CPU (%), kind drag

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 20.88 | 18.32 … 23.44 | 23.19 | 20.88 ± 3.63 | 18.32 … 23.44 | 2 (2) | 23.44, 18.32 |
| lokyr-b | 22.49 | 21.86 … 23.12 | 23.06 | 22.49 ± 0.89 | 21.86 … 23.12 | 2 (2) | 21.86, 23.12 |

### WindowServer's CPU (%), kind resize

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 26.10 | 22.24 … 29.95 | 29.57 | 26.10 ± 5.45 | 22.24 … 29.95 | 2 (2) | 29.95, 22.24 |
| lokyr-b | 23.29 | 22.46 … 24.12 | 24.04 | 23.29 ± 1.17 | 22.46 … 24.12 | 2 (2) | 22.46, 24.12 |

### WindowServer's CPU (%), of `blur`, kind drag

`window_server_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 25.59 | 24.34 … 26.84 | 26.71 | 25.59 ± 1.77 | 24.34 … 26.84 | 2 (2) | 26.84, 24.34 |
| lokyr-b | 23.16 | 20.06 … 26.26 | 25.95 | 23.16 ± 4.38 | 20.06 … 26.26 | 2 (2) | 26.26, 20.06 |

### WindowServer's CPU (%), of `blur`, kind resize

`window_server_cpu_percent`. Of the feature `blur`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 21.52 | 20.02 … 23.03 | 22.88 | 21.52 ± 2.13 | 20.02 … 23.03 | 2 (2) | 20.02, 23.03 |
| lokyr-b | 27.32 | 27.03 … 27.62 | 27.59 | 27.32 ± 0.42 | 27.03 … 27.62 | 2 (2) | 27.03, 27.62 |

## frames

### A frame's GPU time (ms), of `smooth-scroll`

`frame_gpu_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.273 | 0.272 … 0.274 | 0.276 | 0.273 ± 0.007 | 0.265 … 0.490 | 1209 (2) | 0.272, 0.274 |
| lokyr-b | 0.274 | 0.274 … 0.274 | 0.277 | 0.274 ± 0.011 | 0.268 … 0.564 | 1208 (2) | 0.274, 0.274 |

### Frames a second on the GPU (frames/s), of `smooth-scroll`

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.00 | 59.85 … 60.15 | 60.13 | 60.00 ± 0.21 | 59.85 … 60.15 | 2 (2) | 60.15, 59.85 |
| lokyr-b | 59.95 | 59.85 … 60.05 | 60.04 | 59.95 ± 0.14 | 59.85 … 60.05 | 2 (2) | 60.05, 59.85 |

### The gap between two frames (ms), of `smooth-scroll`

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.42 | 16.37 … 16.46 | 17.38 | 16.49 ± 0.95 | 14.54 … 26.76 | 1207 (2) | 16.44, 16.41 |
| lokyr-b | 16.41 | 16.38 … 16.45 | 17.41 | 16.47 ± 1.00 | 7.17 … 27.91 | 1206 (2) | 16.41, 16.41 |

### Refreshes of a new frame (%), of `smooth-scroll`

`refreshes_with_frame`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 99.79 | 99.58 … 100.00 | 99.98 | 99.79 ± 0.29 | 99.58 … 100.00 | 2 (2) | 100.00, 99.58 |
| lokyr-b | 99.75 | 99.59 … 99.92 | 99.90 | 99.75 ± 0.23 | 99.59 … 99.92 | 2 (2) | 99.92, 99.59 |

### Frames shown a second (frames/s), of `smooth-scroll`

`frames_shown_per_s`. Of the feature `smooth-scroll`. Conditions: awake true, by pixels, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.90 | 59.75 … 60.05 | 60.03 | 59.90 ± 0.21 | 59.75 … 60.05 | 2 (2) | 60.05, 59.75 |
| lokyr-b | 59.85 | 59.75 … 59.95 | 59.94 | 59.85 ± 0.14 | 59.75 … 59.95 | 2 (2) | 59.95, 59.75 |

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
| `c1-r1-motion-lokyr-a` | 17:25:53 | 289 | done | 2.09 → 6.29 | wdavdaemon_enterprise 31 %, wdavdaemon 25 %, epsext 20 % |
| `c1-r1-motion-lokyr-b` | 17:30:44 | 252 | done | 6.29 → 7.99 | wdavdaemon_enterprise 26 %, wdavdaemon 18 %, epsext 15 % |
| `c1-r2-motion-lokyr-a` | 17:34:58 | 280 | done | 7.51 → 5.11 | wdavdaemon_enterprise 26 %, wdavdaemon 17 %, epsext 15 % |
| `c1-r2-motion-lokyr-b` | 17:39:40 | 268 | done | 5.11 → 4.82 | wdavdaemon_enterprise 29 %, wdavdaemon 19 %, epsext 16 % |
| `c1-r3-frames-lokyr-a` | 17:44:10 | 36 | done | 4.52 → 3.84 | wdavdaemon_enterprise 64 %, Code Helper (Renderer) 46 %, Storage 37 % |
| `c1-r3-frames-lokyr-b` | 17:44:48 | 35 | done | 3.69 → 3.24 | wdavdaemon_enterprise 68 %, wdavdaemon 17 %, epsext 16 % |
| `c1-r4-motion-lokyr-a` | 17:45:25 | 260 | done | 3.24 → 6.85 | wdavdaemon_enterprise 23 %, wdavdaemon 13 %, epsext 13 % |
| `c1-r4-motion-lokyr-b` | 17:49:47 | 263 | done | 6.85 → 4.47 | wdavdaemon_enterprise 39 %, wdavdaemon 15 %, epsext 14 % |
| `c1-r5-motion-lokyr-a` | 17:54:12 | 258 | done | 4.47 → 6.26 | wdavdaemon_enterprise 37 %, wdavdaemon 15 %, epsext 14 % |
| `c1-r5-motion-lokyr-b` | 17:58:32 | 248 | done | 6.26 → 6.81 | wdavdaemon_enterprise 35 %, wdavdaemon 24 %, epsext 21 % |
| `c2-r1-motion-lokyr-b` | 18:02:42 | 259 | done | 6.81 → 22.90 | wdavdaemon_enterprise 37 %, wdavdaemon 23 %, epsext 20 % |
| `c2-r1-motion-lokyr-a` | 18:07:03 | 305 | done | 22.90 → 6.32 | wdavdaemon_enterprise 39 %, netext 21 %, epsext 20 % |
| `c2-r2-motion-lokyr-b` | 18:12:10 | 261 | done | 5.89 → 5.00 | wdavdaemon_enterprise 42 %, wdavdaemon 16 %, epsext 16 % |
| `c2-r2-motion-lokyr-a` | 18:16:34 | 280 | done | 5.00 → 7.40 | netext 31 %, Storage 28 %, wdavdaemon_enterprise 24 % |
| `c2-r3-frames-lokyr-b` | 18:21:16 | 38 | done | 7.40 → 6.44 | wdavdaemon_enterprise 51 %, netext 31 %, epsext 19 % |
| `c2-r3-frames-lokyr-a` | 18:21:56 | 35 | done | 6.44 → 9.00 | wdavdaemon_enterprise 52 %, netext 33 %, wdavdaemon 17 % |
| `c2-r4-motion-lokyr-b` | 18:22:33 | 223 | done | 8.36 → 6.96 | wdavdaemon_enterprise 50 %, wdavdaemon 22 %, epsext 20 % |
| `c2-r4-motion-lokyr-a` | 18:26:18 | 280 | done | 6.48 → 7.27 | wdavdaemon_enterprise 27 %, wdavdaemon 17 %, epsext 15 % |
| `c2-r5-motion-lokyr-b` | 18:31:00 | 272 | done | 7.27 → 5.40 | wdavdaemon 17 %, epsext 15 %, wdavdaemon_enterprise 13 % |
| `c2-r5-motion-lokyr-a` | 18:35:35 | 304 | done | 4.96 → 5.78 | wdavdaemon_enterprise 27 %, wdavdaemon 15 %, epsext 14 % |
