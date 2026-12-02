# ttybench session ab-5-scroll-2026-12-02-1716

Measured from 2026-12-02 17:16 to 17:25 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.2 (202612010909) |
| lokyr-b | 1.6.2 (202612021602) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 60.74 | 60.69 | -0.05 (-0.1 %) | -0.25 … +0.05 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 47.01 | 47.72 | +0.70 (+1.5 %) | -1.76 … +2.63 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 16.39 | 16.39 | +0.00 (+0.0 %) | -0.10 … +0.09 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text plain | 49.74 | 49.99 | +0.25 (+0.5 %) | -1.25 … +1.88 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text wide | 49.75 | 49.88 | +0.13 (+0.3 %) | -1.35 … +1.39 | within the noise |
| scroll · A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 3.55 | 3.65 | +0.11 (+3.0 %) | +0.01 … +0.30 | **worse** |
| scroll · A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 1.89 | 1.90 | +0.01 (+0.5 %) | -0.02 … +0.07 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text plain | 2.39 | 2.44 | +0.05 (+2.2 %) | -0.03 … +0.13 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text wide | 2.36 | 2.44 | +0.08 (+3.3 %) | -0.01 … +0.18 | within the noise |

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
| lokyr-a | 60.74 | 60.69 … 60.79 | 60.79 | 60.74 ± 0.06 | 60.69 … 60.79 | 4 (4) | 60.79, 60.79, 60.69, 60.69 |
| lokyr-b | 60.69 | 60.50 … 60.79 | 60.78 | 60.67 ± 0.12 | 60.50 … 60.79 | 4 (4) | 60.69, 60.69, 60.50, 60.79 |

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
| lokyr-a | 47.01 | 45.81 … 49.20 | 140.41 | 62.49 ± 34.97 | 20.56 … 153.18 | 636 (4) | 49.49, 46.89, 47.01, 46.48 |
| lokyr-b | 47.72 | 46.35 … 49.34 | 136.76 | 62.50 ± 34.81 | 18.73 … 154.44 | 636 (4) | 48.04, 47.42, 49.03, 47.80 |

### The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.39 | 16.32 … 16.46 | 21.21 | 16.46 ± 2.85 | 5.88 … 37.43 | 2446 (4) | 16.32, 16.44, 16.39, 16.40 |
| lokyr-b | 16.39 | 16.32 … 16.45 | 22.08 | 16.47 ± 3.07 | 5.42 … 34.51 | 2443 (4) | 16.41, 16.35, 16.42, 16.39 |

### The gap between two frames (ms), by lines, rate 20.0, text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.74 | 48.39 … 50.74 | 62.68 | 49.98 ± 8.15 | 26.42 … 70.17 | 796 (4) | 48.49, 50.93, 49.62, 50.06 |
| lokyr-b | 49.99 | 48.81 … 50.82 | 63.77 | 49.99 ± 8.72 | 17.75 … 72.21 | 796 (4) | 50.44, 50.40, 49.59, 49.60 |

### The gap between two frames (ms), by lines, rate 20.0, text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.75 | 48.90 … 50.40 | 63.14 | 49.95 ± 8.56 | 24.19 … 78.18 | 796 (4) | 49.37, 49.68, 50.23, 49.68 |
| lokyr-b | 49.88 | 48.59 … 50.92 | 63.57 | 49.94 ± 8.78 | 25.55 … 69.41 | 796 (4) | 50.54, 50.36, 49.91, 48.59 |

### A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.55 | 3.42 … 3.64 | 3.63 | 3.54 ± 0.09 | 3.42 … 3.64 | 4 (4) | 3.42, 3.54, 3.55, 3.64 |
| lokyr-b | 3.65 | 3.62 … 3.79 | 3.77 | 3.68 ± 0.08 | 3.62 … 3.79 | 4 (4) | 3.66, 3.64, 3.62, 3.79 |

### A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 1.89 | 1.83 … 1.92 | 1.92 | 1.89 ± 0.04 | 1.83 … 1.92 | 4 (4) | 1.89, 1.89, 1.83, 1.92 |
| lokyr-b | 1.90 | 1.89 … 1.91 | 1.91 | 1.90 ± 0.01 | 1.89 … 1.91 | 4 (4) | 1.89, 1.90, 1.90, 1.91 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.39 | 2.32 … 2.47 | 2.46 | 2.39 ± 0.06 | 2.32 … 2.47 | 4 (4) | 2.40, 2.37, 2.32, 2.47 |
| lokyr-b | 2.44 | 2.42 … 2.50 | 2.49 | 2.45 ± 0.03 | 2.42 … 2.50 | 4 (4) | 2.50, 2.44, 2.42, 2.44 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.36 | 2.29 … 2.43 | 2.43 | 2.36 ± 0.07 | 2.29 … 2.43 | 4 (4) | 2.43, 2.30, 2.29, 2.42 |
| lokyr-b | 2.44 | 2.41 … 2.50 | 2.49 | 2.45 ± 0.04 | 2.41 … 2.50 | 4 (4) | 2.41, 2.42, 2.46, 2.50 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 17:16:53 | 15 | done | 4.06 → 3.65 | netext 31 %, claude 26 %, WindowServer 25 % |
| `c1-r1-scroll-lokyr-b` | 17:17:09 | 15 | done | 3.52 → 3.14 | WindowServer 30 %, BiomeAgent 30 %, wdavdaemon 17 % |
| `c1-r2-scroll-lokyr-a` | 17:17:26 | 15 | done | 3.21 → 3.02 | WindowServer 37 %, Code Helper (Renderer) 23 %, BiomeAgent 18 % |
| `c1-r2-scroll-lokyr-b` | 17:17:43 | 15 | done | 3.02 → 2.67 | Code Helper (Renderer) 98 %, WindowServer 39 %, wdavdaemon_unprivileged 22 % |
| `c1-r3-scroll-lokyr-a` | 17:18:00 | 15 | done | 2.45 → 2.14 | WindowServer 27 %, Code Helper (Renderer) 26 %, BiomeAgent 20 % |
| `c1-r3-scroll-lokyr-b` | 17:18:17 | 15 | done | 2.14 → 1.89 | Storage 54 %, Code Helper (Renderer) 54 %, WindowServer 32 % |
| `c1-r4-scroll-lokyr-a` | 17:18:34 | 15 | done | 1.89 → 1.83 | launchd 31 %, WindowServer 28 %, Code Helper (Renderer) 20 % |
| `c1-r4-scroll-lokyr-b` | 17:18:50 | 15 | done | 1.76 → 1.75 | Code Helper (Renderer) 90 %, WindowServer 30 %, wdavdaemon_unprivileged 21 % |
| `c2-r1-scroll-lokyr-b` | 17:19:07 | 15 | done | 1.75 → 1.74 | netext 42 %, WindowServer 24 %, Code Helper (Renderer) 24 % |
| `c2-r1-scroll-lokyr-a` | 17:19:24 | 15 | done | 1.74 → 1.79 | WindowServer 24 %, MenuBarAgent 18 %, Code Helper (Renderer) 15 % |
| `c2-r2-scroll-lokyr-b` | 17:19:41 | 15 | done | 1.97 → 1.73 | WindowServer 37 %, Code Helper (Renderer) 24 %, MenuBarAgent 18 % |
| `c2-r2-scroll-lokyr-a` | 17:19:58 | 15 | done | 1.73 → 1.84 | Code Helper (Renderer) 86 %, WindowServer 42 %, wdavdaemon_unprivileged 25 % |
| `c2-r3-scroll-lokyr-b` | 17:20:15 | 15 | done | 1.69 → 1.90 | WindowServer 30 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 20 % |
| `c2-r3-scroll-lokyr-a` | 17:20:32 | 15 | done | 1.83 → 1.87 | wdavdaemon_unprivileged 113 %, Code Helper (Renderer) 113 %, WindowServer 34 % |
| `c2-r4-scroll-lokyr-b` | 17:20:49 | 15 | done | 1.87 → 1.86 | Code Helper (Renderer) 97 %, wdavdaemon_unprivileged 55 %, WindowServer 29 % |
| `c2-r4-scroll-lokyr-a` | 17:21:06 | 15 | done | 2.20 → 2.22 | WindowServer 28 %, wdavdaemon_unprivileged 27 %, Code Helper (Renderer) 27 % |
| `c3-r1-scroll-lokyr-a` | 17:21:23 | 15 | done | 2.22 → 2.11 | Storage 59 %, WindowServer 27 %, Code Helper (Renderer) 18 % |
| `c3-r1-scroll-lokyr-b` | 17:21:39 | 15 | done | 2.11 → 2.14 | netext 39 %, WindowServer 27 %, Code Helper (Renderer) 25 % |
| `c3-r2-scroll-lokyr-a` | 17:21:56 | 15 | done | 3.01 → 2.81 | WindowServer 46 %, Code Helper (Renderer) 24 %, MenuBarAgent 20 % |
| `c3-r2-scroll-lokyr-b` | 17:22:13 | 15 | done | 2.81 → 2.47 | Creative Cloud 74 %, WindowServer 37 %, BiomeAgent 25 % |
| `c3-r3-scroll-lokyr-a` | 17:22:30 | 15 | done | 2.47 → 3.24 | Creative Cloud 52 %, netext 24 %, WindowServer 23 % |
| `c3-r3-scroll-lokyr-b` | 17:22:47 | 15 | done | 3.14 → 2.74 | Code Helper (Renderer) 102 %, WindowServer 29 %, wdavdaemon_unprivileged 21 % |
| `c3-r4-scroll-lokyr-a` | 17:23:04 | 15 | done | 2.74 → 2.20 | WindowServer 30 %, launchd 28 %, MenuBarAgent 20 % |
| `c3-r4-scroll-lokyr-b` | 17:23:20 | 15 | done | 2.20 → 2.59 | Code Helper (Renderer) 88 %, WindowServer 30 %, wdavdaemon_unprivileged 18 % |
| `c4-r1-scroll-lokyr-b` | 17:23:37 | 15 | done | 2.54 → 2.80 | Code Helper (Renderer) 29 %, WindowServer 27 %, netext 20 % |
| `c4-r1-scroll-lokyr-a` | 17:23:54 | 15 | done | 2.80 → 2.55 | WindowServer 26 %, Code Helper (Renderer) 21 %, BiomeAgent 18 % |
| `c4-r2-scroll-lokyr-b` | 17:24:11 | 15 | done | 2.34 → 2.50 | WindowServer 43 %, Code Helper (Renderer) 25 %, MenuBarAgent 18 % |
| `c4-r2-scroll-lokyr-a` | 17:24:28 | 15 | done | 2.50 → 2.41 | WindowServer 38 %, Code Helper (Renderer) 20 %, coreaudiod 16 % |
| `c4-r3-scroll-lokyr-b` | 17:24:45 | 15 | done | 2.41 → 2.11 | WindowServer 23 %, netext 22 %, Code Helper (Renderer) 19 % |
| `c4-r3-scroll-lokyr-a` | 17:25:01 | 15 | done | 2.02 → 2.05 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c4-r4-scroll-lokyr-b` | 17:25:18 | 15 | done | 2.05 → 2.08 | WindowServer 28 %, Code Helper (Renderer) 21 %, MenuBarAgent 20 % |
| `c4-r4-scroll-lokyr-a` | 17:25:35 | 15 | done | 2.08 → 2.18 | Storage 41 %, WindowServer 28 %, Code Helper (Renderer) 25 % |
