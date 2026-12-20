# ttybench session ab-5-scroll

Measured from 2026-12-19 13:43 to 13:52 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.0 (202612170551) |
| lokyr-b | 1.9.0 (202612190847) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 60.79 | 60.69 | -0.10 (-0.2 %) | -0.20 … +0.10 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 46.74 | 47.00 | +0.27 (+0.6 %) | -2.50 … +2.56 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 16.42 | 16.43 | +0.00 (+0.0 %) | -0.08 … +0.09 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text plain | 49.65 | 50.48 | +0.83 (+1.7 %) | -0.56 … +2.16 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text wide | 49.84 | 51.21 | +1.38 (+2.8 %) | -0.84 … +2.91 | within the noise |
| scroll · A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 3.48 | 3.47 | -0.01 (-0.2 %) | -0.13 … +0.11 | within the noise |
| scroll · A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 1.81 | 1.83 | +0.02 (+1.1 %) | -0.02 … +0.04 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text plain | 2.47 | 2.47 | +0.00 (+0.0 %) | -0.08 … +0.09 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text wide | 2.39 | 2.37 | -0.02 (-0.7 %) | -0.06 … +0.01 | within the noise |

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
| lokyr-a | 60.79 | 60.60 … 60.89 | 60.88 | 60.77 ± 0.12 | 60.60 … 60.89 | 4 (4) | 60.79, 60.60, 60.89, 60.79 |
| lokyr-b | 60.69 | 60.60 … 60.69 | 60.69 | 60.67 ± 0.05 | 60.60 … 60.69 | 4 (4) | 60.60, 60.69, 60.69, 60.69 |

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
| lokyr-a | 46.74 | 44.91 … 48.55 | 136.76 | 62.55 ± 34.73 | 23.70 … 159.99 | 636 (4) | 46.85, 46.31, 46.67, 47.58 |
| lokyr-b | 47.00 | 44.84 … 49.09 | 138.28 | 62.52 ± 35.16 | 16.39 … 160.79 | 636 (4) | 46.12, 47.51, 47.16, 47.05 |

### The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.42 | 16.37 … 16.49 | 19.07 | 16.45 ± 2.38 | 4.36 … 52.85 | 2447 (4) | 16.44, 16.42, 16.40, 16.49 |
| lokyr-b | 16.43 | 16.38 … 16.49 | 18.77 | 16.47 ± 2.22 | 4.21 … 33.73 | 2443 (4) | 16.39, 16.42, 16.49, 16.43 |

### The gap between two frames (ms), by lines, rate 20.0, text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.65 | 48.80 … 50.59 | 62.06 | 49.97 ± 8.02 | 30.46 … 73.71 | 796 (4) | 49.29, 49.57, 49.40, 50.11 |
| lokyr-b | 50.48 | 49.45 … 51.65 | 61.64 | 49.94 ± 7.94 | 24.70 … 70.61 | 796 (4) | 50.85, 50.26, 49.30, 51.54 |

### The gap between two frames (ms), by lines, rate 20.0, text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.84 | 48.87 … 50.62 | 62.66 | 49.97 ± 8.25 | 29.01 … 74.63 | 796 (4) | 49.51, 49.48, 50.62, 49.41 |
| lokyr-b | 51.21 | 49.20 … 52.42 | 62.01 | 49.96 ± 8.55 | 22.42 … 70.00 | 796 (4) | 51.63, 47.77, 52.42, 51.59 |

### A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.48 | 3.39 … 3.56 | 3.55 | 3.47 ± 0.07 | 3.39 … 3.56 | 4 (4) | 3.47, 3.49, 3.39, 3.56 |
| lokyr-b | 3.47 | 3.38 … 3.54 | 3.54 | 3.46 ± 0.09 | 3.38 … 3.54 | 4 (4) | 3.54, 3.54, 3.38, 3.40 |

### A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 1.81 | 1.80 … 1.85 | 1.85 | 1.82 ± 0.02 | 1.80 … 1.85 | 4 (4) | 1.85, 1.80, 1.80, 1.82 |
| lokyr-b | 1.83 | 1.81 … 1.85 | 1.85 | 1.83 ± 0.02 | 1.81 … 1.85 | 4 (4) | 1.84, 1.85, 1.81, 1.83 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.47 | 2.38 … 2.52 | 2.51 | 2.46 ± 0.06 | 2.38 … 2.52 | 4 (4) | 2.47, 2.47, 2.38, 2.52 |
| lokyr-b | 2.47 | 2.40 … 2.51 | 2.51 | 2.46 ± 0.05 | 2.40 … 2.51 | 4 (4) | 2.40, 2.46, 2.51, 2.48 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.39 | 2.36 … 2.43 | 2.43 | 2.39 ± 0.03 | 2.36 … 2.43 | 4 (4) | 2.36, 2.38, 2.43, 2.40 |
| lokyr-b | 2.37 | 2.37 … 2.38 | 2.38 | 2.37 ± 0.01 | 2.37 … 2.38 | 4 (4) | 2.38, 2.37, 2.38, 2.37 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 13:43:49 | 15 | done | 2.08 → 1.98 | WindowServer 23 %, coreaudiod 14 %, Code Helper (Renderer) 13 % |
| `c1-r1-scroll-lokyr-b` | 13:44:06 | 15 | done | 1.91 → 1.78 | wdavdaemon_unprivileged 34 %, WindowServer 27 %, BiomeAgent 25 % |
| `c1-r2-scroll-lokyr-a` | 13:44:22 | 15 | done | 1.78 → 1.69 | WindowServer 40 %, Code Helper (Renderer) 18 %, coreaudiod 17 % |
| `c1-r2-scroll-lokyr-b` | 13:44:39 | 15 | done | 1.69 → 1.53 | Code Helper (Renderer) 89 %, WindowServer 42 %, BiomeAgent 18 % |
| `c1-r3-scroll-lokyr-a` | 13:44:56 | 15 | done | 1.41 → 1.45 | BiomeAgent 25 %, WindowServer 24 %, Code Helper (Renderer) 19 % |
| `c1-r3-scroll-lokyr-b` | 13:45:13 | 15 | done | 1.45 → 1.21 | Code Helper (Renderer) 66 %, WindowServer 26 %, coreaudiod 16 % |
| `c1-r4-scroll-lokyr-a` | 13:45:29 | 15 | done | 1.21 → 1.24 | WindowServer 26 %, Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 13 % |
| `c1-r4-scroll-lokyr-b` | 13:45:46 | 15 | done | 1.22 → 4.63 | Code Helper (Renderer) 89 %, WindowServer 30 %, coreaudiod 16 % |
| `c2-r1-scroll-lokyr-b` | 13:46:02 | 15 | done | 4.63 → 3.90 | Code Helper (Renderer) 40 %, BiomeAgent 30 %, WindowServer 24 % |
| `c2-r1-scroll-lokyr-a` | 13:46:19 | 15 | done | 3.90 → 3.55 | WindowServer 26 %, Code Helper (Renderer) 17 %, wdavdaemon_unprivileged 14 % |
| `c2-r2-scroll-lokyr-b` | 13:46:36 | 15 | done | 3.34 → 3.23 | WindowServer 46 %, Code Helper (Renderer) 19 %, wdavdaemon_unprivileged 15 % |
| `c2-r2-scroll-lokyr-a` | 13:46:53 | 15 | done | 3.23 → 2.73 | WindowServer 45 %, wdavdaemon_unprivileged 22 %, Code Helper (Renderer) 19 % |
| `c2-r3-scroll-lokyr-b` | 13:47:09 | 15 | done | 2.73 → 2.41 | WindowServer 27 %, Code Helper (Renderer) 12 %, MenuBarAgent 11 % |
| `c2-r3-scroll-lokyr-a` | 13:47:26 | 15 | done | 2.38 → 2.20 | WindowServer 26 %, Code Helper (Renderer) 20 %, BiomeAgent 16 % |
| `c2-r4-scroll-lokyr-b` | 13:47:43 | 15 | done | 2.20 → 1.86 | WindowServer 25 %, BiomeAgent 24 %, Code Helper (Renderer) 20 % |
| `c2-r4-scroll-lokyr-a` | 13:48:00 | 15 | done | 1.86 → 1.94 | wdavdaemon_unprivileged 122 %, Code Helper (Renderer) 80 %, wdavdaemon 27 % |
| `c3-r1-scroll-lokyr-a` | 13:48:16 | 15 | done | 1.87 → 2.59 | WindowServer 23 %, Code Helper (Renderer) 15 %, jetbrains-toolbox 14 % |
| `c3-r1-scroll-lokyr-b` | 13:48:33 | 15 | done | 2.59 → 2.18 | WindowServer 23 %, Code Helper (Renderer) 17 %, logioptionsplus_agent 10 % |
| `c3-r2-scroll-lokyr-a` | 13:48:50 | 15 | done | 2.18 → 1.84 | WindowServer 37 %, BiomeAgent 24 %, Code Helper (Renderer) 17 % |
| `c3-r2-scroll-lokyr-b` | 13:49:07 | 15 | done | 1.77 → 2.06 | WindowServer 40 %, coreaudiod 17 %, Code Helper (Renderer) 16 % |
| `c3-r3-scroll-lokyr-a` | 13:49:23 | 15 | done | 2.06 → 2.12 | WindowServer 27 %, Code Helper (Renderer) 17 %, wdavdaemon_unprivileged 13 % |
| `c3-r3-scroll-lokyr-b` | 13:49:40 | 15 | done | 2.12 → 2.31 | WindowServer 29 %, Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 13 % |
| `c3-r4-scroll-lokyr-a` | 13:49:57 | 15 | done | 2.12 → 3.33 | WindowServer 27 %, Code Helper (Renderer) 19 %, wdavdaemon_unprivileged 11 % |
| `c3-r4-scroll-lokyr-b` | 13:50:13 | 15 | done | 3.33 → 2.86 | Google Chrome Helper (Aperitif Renderer) 65 %, WindowServer 28 %, Code Helper (Renderer) 19 % |
| `c4-r1-scroll-lokyr-b` | 13:50:30 | 15 | done | 2.86 → 2.76 | WindowServer 22 %, Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 14 % |
| `c4-r1-scroll-lokyr-a` | 13:50:47 | 15 | done | 2.54 → 2.90 | WindowServer 26 %, BiomeAgent 21 %, Code Helper (Renderer) 20 % |
| `c4-r2-scroll-lokyr-b` | 13:51:03 | 15 | done | 2.90 → 2.71 | WindowServer 38 %, Code Helper (Renderer) 19 %, coreaudiod 15 % |
| `c4-r2-scroll-lokyr-a` | 13:51:20 | 15 | done | 2.71 → 2.33 | Code Helper (Renderer) 92 %, WindowServer 41 %, coreaudiod 16 % |
| `c4-r3-scroll-lokyr-b` | 13:51:37 | 15 | done | 2.14 → 2.52 | WindowServer 29 %, Code Helper (Renderer) 20 %, coreaudiod 18 % |
| `c4-r3-scroll-lokyr-a` | 13:51:54 | 15 | done | 2.52 → 2.32 | WindowServer 31 %, Code Helper (Renderer) 20 %, BiomeAgent 16 % |
| `c4-r4-scroll-lokyr-b` | 13:52:10 | 15 | done | 2.32 → 2.10 | WindowServer 25 %, wdavdaemon_unprivileged 18 %, Code Helper (Renderer) 14 % |
| `c4-r4-scroll-lokyr-a` | 13:52:27 | 15 | done | 2.02 → 1.86 | WindowServer 26 %, Code Helper (Renderer) 21 %, BiomeAgent 15 % |
