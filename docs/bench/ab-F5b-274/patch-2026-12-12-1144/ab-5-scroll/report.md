# ttybench session ab-5-scroll

Measured from 2026-12-12 11:55 to 12:04 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612120931) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 60.84 | 60.69 | -0.15 (-0.2 %) | -0.25 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 46.63 | 46.57 | -0.07 (-0.1 %) | -2.09 … +2.27 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 16.35 | 16.35 | +0.00 (+0.0 %) | -0.11 … +0.10 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text plain | 50.39 | 49.85 | -0.54 (-1.1 %) | -2.02 … +1.08 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text wide | 50.32 | 49.77 | -0.55 (-1.1 %) | -2.37 … +1.66 | within the noise |
| scroll · A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 3.51 | 3.33 | -0.18 (-5.1 %) | -0.30 … +0.02 | within the noise |
| scroll · A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 1.91 | 1.83 | -0.08 (-4.0 %) | -0.13 … -0.04 | better |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text plain | 2.52 | 2.42 | -0.10 (-3.8 %) | -0.15 … -0.00 | better |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text wide | 2.48 | 2.42 | -0.06 (-2.5 %) | -0.11 … -0.03 | better |

## scroll

### Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain

`frames_per_s`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 15.87 | 15.87 … 15.87 | 15.87 | 15.87 ± 0.00 | 15.87 … 15.87 | 4 (4) | 15.87, 15.87, 15.87, 15.87 |
| lokyr-b | 15.87 | 15.87 … 15.87 | 15.87 | 15.87 ± 0.00 | 15.87 … 15.87 | 4 (4) | 15.87, 15.87, 15.87, 15.87 |

### Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.84 | 60.69 … 60.89 | 60.89 | 60.82 ± 0.09 | 60.69 … 60.89 | 4 (4) | 60.89, 60.89, 60.79, 60.69 |
| lokyr-b | 60.69 | 60.60 … 60.79 | 60.78 | 60.69 ± 0.08 | 60.60 … 60.79 | 4 (4) | 60.79, 60.69, 60.69, 60.60 |

### Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-b | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |

### Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-b | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |

### The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 46.63 | 45.03 … 48.26 | 137.16 | 62.48 ± 35.53 | 22.39 … 161.46 | 636 (4) | 47.02, 46.53, 46.38, 46.80 |
| lokyr-b | 46.57 | 45.35 … 48.56 | 137.58 | 62.49 ± 35.24 | 12.67 … 156.61 | 636 (4) | 45.49, 47.16, 47.83, 45.79 |

### The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.35 | 16.28 … 16.42 | 21.22 | 16.42 ± 2.84 | 6.28 … 34.92 | 2449 (4) | 16.35, 16.31, 16.35, 16.36 |
| lokyr-b | 16.35 | 16.26 … 16.41 | 21.47 | 16.46 ± 2.92 | 6.31 … 39.29 | 2444 (4) | 16.27, 16.33, 16.38, 16.36 |

### The gap between two frames (ms), by lines, rate 20.0, text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 50.39 | 49.41 … 51.44 | 63.76 | 49.99 ± 9.10 | 14.47 … 73.42 | 796 (4) | 50.13, 50.95, 50.04, 51.26 |
| lokyr-b | 49.85 | 48.78 … 51.32 | 63.26 | 49.92 ± 8.91 | 10.75 … 71.58 | 796 (4) | 49.13, 48.84, 50.98, 50.78 |

### The gap between two frames (ms), by lines, rate 20.0, text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 50.32 | 48.76 … 51.61 | 62.98 | 49.93 ± 8.99 | 16.93 … 78.06 | 796 (4) | 51.49, 48.93, 49.38, 51.00 |
| lokyr-b | 49.77 | 48.48 … 51.35 | 63.89 | 49.99 ± 8.83 | 25.33 … 72.59 | 796 (4) | 50.83, 49.29, 51.07, 47.92 |

### A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.51 | 3.31 … 3.59 | 3.58 | 3.48 ± 0.12 | 3.31 … 3.59 | 4 (4) | 3.59, 3.52, 3.51, 3.31 |
| lokyr-b | 3.33 | 3.24 … 3.37 | 3.36 | 3.32 ± 0.06 | 3.24 … 3.37 | 4 (4) | 3.32, 3.37, 3.35, 3.24 |

### A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 1.91 | 1.89 … 1.95 | 1.94 | 1.91 ± 0.02 | 1.89 … 1.95 | 4 (4) | 1.91, 1.95, 1.89, 1.91 |
| lokyr-b | 1.83 | 1.79 … 1.86 | 1.86 | 1.83 ± 0.04 | 1.79 … 1.86 | 4 (4) | 1.81, 1.85, 1.79, 1.86 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.52 | 2.49 … 2.54 | 2.54 | 2.52 ± 0.02 | 2.49 … 2.54 | 4 (4) | 2.49, 2.51, 2.52, 2.54 |
| lokyr-b | 2.42 | 2.38 … 2.52 | 2.51 | 2.43 ± 0.07 | 2.38 … 2.52 | 4 (4) | 2.38, 2.38, 2.46, 2.52 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.48 | 2.45 … 2.53 | 2.53 | 2.49 ± 0.03 | 2.45 … 2.53 | 4 (4) | 2.45, 2.47, 2.53, 2.50 |
| lokyr-b | 2.42 | 2.40 … 2.43 | 2.43 | 2.42 ± 0.02 | 2.40 … 2.43 | 4 (4) | 2.43, 2.43, 2.41, 2.40 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 11:55:18 | 15 | done | 3.01 → 2.86 | Code Helper (Renderer) 26 %, WindowServer 25 %, netext 22 % |
| `c1-r1-scroll-lokyr-b` | 11:55:35 | 15 | done | 2.88 → 3.04 | WindowServer 24 %, MenuBarAgent 18 %, Code Helper (Renderer) 15 % |
| `c1-r2-scroll-lokyr-a` | 11:55:51 | 15 | done | 3.04 → 2.79 | Code Helper (Renderer) 105 %, WindowServer 42 %, BiomeAgent 18 % |
| `c1-r2-scroll-lokyr-b` | 11:56:08 | 15 | done | 2.65 → 2.40 | WindowServer 42 %, Code Helper (Renderer) 26 %, BiomeAgent 15 % |
| `c1-r3-scroll-lokyr-a` | 11:56:25 | 15 | done | 2.69 → 2.53 | netext 31 %, WindowServer 25 %, Code Helper (Renderer) 20 % |
| `c1-r3-scroll-lokyr-b` | 11:56:41 | 15 | done | 2.53 → 2.13 | WindowServer 30 %, Code Helper (Renderer) 27 %, MenuBarAgent 20 % |
| `c1-r4-scroll-lokyr-a` | 11:56:58 | 14 | done | 2.13 → 1.88 | WindowServer 27 %, Code Helper (Renderer) 25 %, BiomeAgent 16 % |
| `c1-r4-scroll-lokyr-b` | 11:57:14 | 15 | done | 1.73 → 1.56 | Code Helper (Renderer) 48 %, WindowServer 32 %, MenuBarAgent 18 % |
| `c2-r1-scroll-lokyr-b` | 11:57:31 | 15 | done | 1.56 → 1.68 | Code Helper (Renderer) 26 %, WindowServer 26 %, wdavdaemon_unprivileged 20 % |
| `c2-r1-scroll-lokyr-a` | 11:57:48 | 15 | done | 1.68 → 2.62 | Code Helper (Renderer) 28 %, WindowServer 25 %, BiomeAgent 15 % |
| `c2-r2-scroll-lokyr-b` | 11:58:05 | 15 | done | 2.49 → 2.24 | WindowServer 41 %, BambuStudio 14 %, MenuBarAgent 10 % |
| `c2-r2-scroll-lokyr-a` | 11:58:21 | 15 | done | 2.24 → 2.81 | WindowServer 42 %, Code Helper (Renderer) 22 %, coreaudiod 15 % |
| `c2-r3-scroll-lokyr-b` | 11:58:38 | 15 | done | 2.81 → 2.87 | WindowServer 25 %, Code Helper (Renderer) 21 %, MenuBarAgent 20 % |
| `c2-r3-scroll-lokyr-a` | 11:58:54 | 15 | done | 2.88 → 2.75 | netext 32 %, WindowServer 26 %, Code Helper (Renderer) 21 % |
| `c2-r4-scroll-lokyr-b` | 11:59:11 | 15 | done | 2.75 → 2.46 | WindowServer 31 %, Code Helper (Renderer) 26 %, MenuBarAgent 19 % |
| `c2-r4-scroll-lokyr-a` | 11:59:28 | 15 | done | 2.46 → 2.14 | mds 55 %, mds_stores 24 %, WindowServer 24 % |
| `c3-r1-scroll-lokyr-a` | 11:59:44 | 15 | done | 2.13 → 1.94 | WindowServer 27 %, Code Helper (Renderer) 25 %, BiomeAgent 19 % |
| `c3-r1-scroll-lokyr-b` | 12:00:01 | 15 | done | 1.94 → 1.86 | WindowServer 28 %, Code Helper (Renderer) 23 %, MenuBarAgent 21 % |
| `c3-r2-scroll-lokyr-a` | 12:00:18 | 15 | done | 1.86 → 2.31 | wdavdaemon_unprivileged 116 %, Code Helper (Renderer) 97 %, WindowServer 46 % |
| `c3-r2-scroll-lokyr-b` | 12:00:35 | 15 | done | 2.21 → 2.11 | WindowServer 36 %, netext 33 %, Code Helper (Renderer) 20 % |
| `c3-r3-scroll-lokyr-a` | 12:00:51 | 15 | done | 2.11 → 1.91 | WindowServer 28 %, Code Helper (Renderer) 27 %, MenuBarAgent 18 % |
| `c3-r3-scroll-lokyr-b` | 12:01:08 | 15 | done | 1.91 → 1.97 | WindowServer 27 %, Code Helper (Renderer) 23 %, BiomeAgent 19 % |
| `c3-r4-scroll-lokyr-a` | 12:01:24 | 15 | done | 2.05 → 1.75 | WindowServer 28 %, MenuBarAgent 21 %, netext 21 % |
| `c3-r4-scroll-lokyr-b` | 12:01:41 | 15 | done | 1.75 → 2.08 | Code Helper (Renderer) 104 %, WindowServer 30 %, BiomeAgent 17 % |
| `c4-r1-scroll-lokyr-b` | 12:01:58 | 15 | done | 2.08 → 2.85 | WindowServer 24 %, MenuBarAgent 18 %, Code Helper (Renderer) 14 % |
| `c4-r1-scroll-lokyr-a` | 12:02:14 | 15 | done | 2.71 → 2.32 | WindowServer 24 %, Code Helper (Renderer) 24 %, MenuBarAgent 19 % |
| `c4-r2-scroll-lokyr-b` | 12:02:31 | 15 | done | 2.32 → 2.26 | mds 41 %, WindowServer 38 %, netext 32 % |
| `c4-r2-scroll-lokyr-a` | 12:02:48 | 15 | done | 2.26 → 2.05 | WindowServer 46 %, Code Helper (Renderer) 29 %, BiomeAgent 18 % |
| `c4-r3-scroll-lokyr-b` | 12:03:05 | 15 | done | 2.12 → 2.55 | WindowServer 27 %, Code Helper (Renderer) 26 %, BiomeAgent 18 % |
| `c4-r3-scroll-lokyr-a` | 12:03:21 | 15 | done | 2.55 → 2.50 | WindowServer 28 %, BiomeAgent 15 %, MenuBarAgent 14 % |
| `c4-r4-scroll-lokyr-b` | 12:03:38 | 15 | done | 2.50 → 2.24 | netext 31 %, WindowServer 25 %, Code Helper (Renderer) 24 % |
| `c4-r4-scroll-lokyr-a` | 12:03:54 | 15 | done | 2.14 → 1.96 | WindowServer 31 %, MenuBarAgent 17 %, Code Helper (Renderer) 14 % |
