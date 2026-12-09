# ttybench session ab-5-scroll

Measured from 2026-12-09 18:53 to 19:02 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612042241) |
| lokyr-b | 1.7.1 (202612091320) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 60.84 | 60.74 | -0.10 (-0.2 %) | -0.20 … +0.25 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 47.26 | 46.59 | -0.67 (-1.4 %) | -2.42 … +1.80 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 16.42 | 16.45 | +0.03 (+0.2 %) | -0.04 … +0.11 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text plain | 49.56 | 48.77 | -0.79 (-1.6 %) | -1.92 … +0.72 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text wide | 50.14 | 49.86 | -0.28 (-0.6 %) | -2.14 … +1.81 | within the noise |
| scroll · A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 3.95 | 3.91 | -0.05 (-1.2 %) | -0.24 … +0.22 | within the noise |
| scroll · A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 2.01 | 2.05 | +0.04 (+1.9 %) | +0.01 … +0.08 | **worse** |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text plain | 2.60 | 2.66 | +0.06 (+2.3 %) | -0.06 … +0.29 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text wide | 2.54 | 2.61 | +0.07 (+2.8 %) | -0.11 … +0.15 | within the noise |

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
| lokyr-a | 60.84 | 60.50 … 60.89 | 60.89 | 60.77 ± 0.19 | 60.50 … 60.89 | 4 (4) | 60.79, 60.89, 60.89, 60.50 |
| lokyr-b | 60.74 | 60.69 … 60.89 | 60.88 | 60.77 ± 0.09 | 60.69 … 60.89 | 4 (4) | 60.79, 60.69, 60.89, 60.69 |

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
| lokyr-a | 47.26 | 45.14 … 48.95 | 137.02 | 62.52 ± 34.85 | 22.57 … 154.43 | 636 (4) | 45.98, 47.32, 47.86, 46.78 |
| lokyr-b | 46.59 | 45.54 … 48.28 | 135.90 | 62.51 ± 35.06 | 17.41 … 154.63 | 636 (4) | 46.60, 45.89, 46.92, 46.48 |

### The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.42 | 16.36 … 16.47 | 19.56 | 16.44 ± 2.50 | 5.42 … 35.33 | 2447 (4) | 16.40, 16.40, 16.43, 16.43 |
| lokyr-b | 16.45 | 16.40 … 16.51 | 19.62 | 16.44 ± 2.62 | 5.53 … 34.55 | 2447 (4) | 16.49, 16.42, 16.43, 16.44 |

### The gap between two frames (ms), by lines, rate 20.0, text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.56 | 48.57 … 50.27 | 62.77 | 49.97 ± 8.74 | 14.30 … 84.29 | 796 (4) | 49.67, 49.77, 48.86, 49.43 |
| lokyr-b | 48.77 | 47.87 … 49.94 | 62.97 | 50.00 ± 8.55 | 25.81 … 73.70 | 796 (4) | 49.71, 48.76, 48.82, 48.53 |

### The gap between two frames (ms), by lines, rate 20.0, text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 50.14 | 48.69 … 51.35 | 62.63 | 49.95 ± 8.60 | 19.97 … 78.20 | 796 (4) | 49.99, 49.24, 49.04, 51.24 |
| lokyr-b | 49.86 | 48.49 … 51.31 | 62.22 | 49.97 ± 8.78 | 19.00 … 80.30 | 796 (4) | 51.36, 47.40, 50.74, 49.88 |

### A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.95 | 3.69 … 4.12 | 4.11 | 3.93 ± 0.20 | 3.69 … 4.12 | 4 (4) | 3.85, 4.06, 4.12, 3.69 |
| lokyr-b | 3.91 | 3.83 … 3.96 | 3.96 | 3.90 ± 0.06 | 3.83 … 3.96 | 4 (4) | 3.95, 3.96, 3.86, 3.83 |

### A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.01 | 1.98 … 2.03 | 2.03 | 2.01 ± 0.02 | 1.98 … 2.03 | 4 (4) | 2.03, 1.98, 2.02, 2.00 |
| lokyr-b | 2.05 | 2.03 … 2.08 | 2.07 | 2.05 ± 0.02 | 2.03 … 2.08 | 4 (4) | 2.06, 2.03, 2.08, 2.04 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.60 | 2.54 … 2.72 | 2.70 | 2.61 ± 0.07 | 2.54 … 2.72 | 4 (4) | 2.60, 2.60, 2.72, 2.54 |
| lokyr-b | 2.66 | 2.62 … 2.89 | 2.86 | 2.71 ± 0.12 | 2.62 … 2.89 | 4 (4) | 2.63, 2.69, 2.89, 2.62 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.54 | 2.46 … 2.72 | 2.70 | 2.56 ± 0.12 | 2.46 … 2.72 | 4 (4) | 2.59, 2.46, 2.72, 2.48 |
| lokyr-b | 2.61 | 2.54 … 2.63 | 2.63 | 2.60 ± 0.04 | 2.54 … 2.63 | 4 (4) | 2.62, 2.63, 2.60, 2.54 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 18:53:57 | 15 | done | 3.19 → 3.46 | mds 34 %, WindowServer 27 %, BiomeAgent 20 % |
| `c1-r1-scroll-lokyr-b` | 18:54:14 | 15 | done | 3.27 → 3.37 | mds 43 %, WindowServer 22 %, BiomeAgent 20 % |
| `c1-r2-scroll-lokyr-a` | 18:54:30 | 15 | done | 3.74 → 3.54 | WindowServer 45 %, wdavdaemon_unprivileged 19 %, BiomeAgent 19 % |
| `c1-r2-scroll-lokyr-b` | 18:54:47 | 15 | done | 3.54 → 3.68 | WindowServer 44 %, mds 32 %, MenuBarAgent 15 % |
| `c1-r3-scroll-lokyr-a` | 18:55:04 | 14 | done | 3.47 → 3.32 | mdworker_shared 20 %, mdworker_shared 20 %, WindowServer 11 % |
| `c1-r3-scroll-lokyr-b` | 18:55:20 | 15 | done | 4.65 → 3.98 | WindowServer 28 %, wdavdaemon_unprivileged 18 %, BiomeAgent 15 % |
| `c1-r4-scroll-lokyr-a` | 18:55:37 | 14 | done | 3.98 → 3.55 | WindowServer 31 %, Google Chrome Helper (Aperitif Renderer) 21 %, BiomeAgent 20 % |
| `c1-r4-scroll-lokyr-b` | 18:55:53 | 14 | done | 3.55 → 3.20 | mds 25 %, WindowServer 25 %, wdavdaemon_unprivileged 17 % |
| `c2-r1-scroll-lokyr-b` | 18:56:10 | 15 | done | 3.10 → 3.01 | WindowServer 26 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 16 % |
| `c2-r1-scroll-lokyr-a` | 18:56:27 | 15 | done | 3.01 → 3.75 | WindowServer 25 %, BiomeAgent 17 %, coreaudiod 16 % |
| `c2-r2-scroll-lokyr-b` | 18:56:43 | 15 | done | 3.75 → 4.15 | WindowServer 45 %, mds 23 %, MenuBarAgent 16 % |
| `c2-r2-scroll-lokyr-a` | 18:57:00 | 15 | done | 3.90 → 3.41 | WindowServer 46 %, wdavdaemon_unprivileged 18 %, mdworker_shared 18 % |
| `c2-r3-scroll-lokyr-b` | 18:57:17 | 15 | done | 3.41 → 3.18 | WindowServer 28 %, BiomeAgent 20 %, coreaudiod 14 % |
| `c2-r3-scroll-lokyr-a` | 18:57:33 | 15 | done | 3.18 → 2.91 | WindowServer 29 %, jetbrains-toolbox 16 %, MenuBarAgent 14 % |
| `c2-r4-scroll-lokyr-b` | 18:57:50 | 14 | done | 2.76 → 2.65 | WindowServer 25 %, mds 21 %, MenuBarAgent 16 % |
| `c2-r4-scroll-lokyr-a` | 18:58:06 | 15 | done | 2.59 → 2.73 | WindowServer 27 %, mds 23 %, MenuBarAgent 18 % |
| `c3-r1-scroll-lokyr-a` | 18:58:23 | 15 | done | 2.73 → 2.42 | WindowServer 31 %, wdavdaemon_unprivileged 15 %, MenuBarAgent 13 % |
| `c3-r1-scroll-lokyr-b` | 18:58:39 | 15 | done | 2.30 → 2.50 | WindowServer 24 %, BiomeAgent 20 %, coreaudiod 16 % |
| `c3-r2-scroll-lokyr-a` | 18:58:56 | 15 | done | 2.70 → 2.92 | WindowServer 43 %, wdavdaemon_unprivileged 18 %, mdworker_shared 15 % |
| `c3-r2-scroll-lokyr-b` | 18:59:13 | 15 | done | 2.92 → 2.81 | WindowServer 38 %, mds 27 %, wdavdaemon_unprivileged 22 % |
| `c3-r3-scroll-lokyr-a` | 18:59:29 | 14 | done | 2.81 → 2.53 | mds 35 %, WindowServer 23 %, wdavdaemon_unprivileged 21 % |
| `c3-r3-scroll-lokyr-b` | 18:59:46 | 14 | done | 2.48 → 2.52 | mds 30 %, WindowServer 28 %, wdavdaemon_unprivileged 17 % |
| `c3-r4-scroll-lokyr-a` | 19:00:02 | 14 | done | 2.52 → 2.12 | WindowServer 24 %, wdavdaemon_unprivileged 24 %, wdavdaemon 20 % |
| `c3-r4-scroll-lokyr-b` | 19:00:19 | 14 | done | 2.12 → 2.10 | WindowServer 32 %, mds 16 %, MenuBarAgent 14 % |
| `c4-r1-scroll-lokyr-b` | 19:00:35 | 15 | done | 2.02 → 2.25 | WindowServer 26 %, mds 25 %, MenuBarAgent 17 % |
| `c4-r1-scroll-lokyr-a` | 19:00:52 | 15 | done | 2.25 → 1.99 | WindowServer 22 %, MenuBarAgent 16 %, coreaudiod 14 % |
| `c4-r2-scroll-lokyr-b` | 19:01:09 | 15 | done | 1.99 → 2.05 | WindowServer 42 %, BiomeAgent 20 %, wdavdaemon_unprivileged 18 % |
| `c4-r2-scroll-lokyr-a` | 19:01:25 | 15 | done | 2.20 → 2.10 | WindowServer 44 %, wdavdaemon_unprivileged 19 %, BiomeAgent 18 % |
| `c4-r3-scroll-lokyr-b` | 19:01:42 | 14 | done | 2.10 → 2.08 | WindowServer 18 %, launchd 17 % |
| `c4-r3-scroll-lokyr-a` | 19:01:59 | 14 | done | 2.08 → 1.90 | WindowServer 29 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c4-r4-scroll-lokyr-b` | 19:02:15 | 14 | done | 1.75 → 1.55 | WindowServer 28 %, BiomeAgent 16 %, coreaudiod 14 % |
| `c4-r4-scroll-lokyr-a` | 19:02:32 | 14 | done | 1.67 → 1.53 | WindowServer 27 %, BiomeAgent 18 %, wdavdaemon_unprivileged 17 % |
