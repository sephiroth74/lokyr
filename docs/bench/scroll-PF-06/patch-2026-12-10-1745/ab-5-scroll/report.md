# ttybench session ab-5-scroll

Measured from 2026-12-10 17:58 to 18:07 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612101450) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 60.69 | 60.69 | +0.00 (+0.0 %) | -0.10 … +0.10 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 46.32 | 46.57 | +0.25 (+0.5 %) | -1.46 … +2.05 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 16.47 | 16.45 | -0.02 (-0.1 %) | -0.09 … +0.05 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text plain | 49.75 | 49.68 | -0.07 (-0.1 %) | -1.24 … +1.00 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text wide | 48.62 | 49.65 | +1.02 (+2.1 %) | -0.54 … +2.47 | within the noise |
| scroll · A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 3.88 | 3.85 | -0.03 (-0.7 %) | -0.09 … +0.06 | within the noise |
| scroll · A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 2.04 | 2.06 | +0.02 (+0.9 %) | -0.02 … +0.03 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text plain | 2.63 | 2.68 | +0.04 (+1.6 %) | -0.08 … +0.08 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text wide | 2.57 | 2.58 | +0.01 (+0.3 %) | -0.03 … +0.13 | within the noise |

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
| lokyr-a | 60.69 | 60.60 … 60.79 | 60.78 | 60.69 ± 0.08 | 60.60 … 60.79 | 4 (4) | 60.69, 60.60, 60.69, 60.79 |
| lokyr-b | 60.69 | 60.69 … 60.79 | 60.78 | 60.72 ± 0.05 | 60.69 … 60.79 | 4 (4) | 60.69, 60.69, 60.69, 60.79 |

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
| lokyr-a | 46.32 | 45.60 … 47.39 | 135.88 | 62.49 ± 34.99 | 23.14 … 155.88 | 636 (4) | 46.92, 46.04, 46.75, 46.08 |
| lokyr-b | 46.57 | 45.28 … 48.46 | 135.53 | 62.49 ± 34.73 | 19.50 … 159.25 | 636 (4) | 46.84, 46.52, 46.53, 46.60 |

### The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.47 | 16.41 … 16.51 | 18.50 | 16.47 ± 1.98 | 5.36 … 32.46 | 2444 (4) | 16.43, 16.51, 16.49, 16.44 |
| lokyr-b | 16.45 | 16.40 … 16.48 | 18.25 | 16.46 ± 1.87 | 7.55 … 33.67 | 2445 (4) | 16.45, 16.44, 16.46, 16.44 |

### The gap between two frames (ms), by lines, rate 20.0, text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.75 | 48.98 … 50.42 | 63.19 | 49.95 ± 8.21 | 28.64 … 68.38 | 796 (4) | 49.71, 49.78, 49.84, 49.32 |
| lokyr-b | 49.68 | 48.62 … 50.37 | 62.28 | 49.97 ± 8.18 | 21.85 … 75.03 | 796 (4) | 49.81, 48.89, 49.91, 50.02 |

### The gap between two frames (ms), by lines, rate 20.0, text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 48.62 | 47.48 … 49.81 | 62.43 | 49.98 ± 8.10 | 16.35 … 75.98 | 796 (4) | 47.20, 49.53, 48.70, 49.52 |
| lokyr-b | 49.65 | 48.95 … 50.46 | 62.53 | 50.00 ± 8.41 | 29.50 … 72.02 | 796 (4) | 49.26, 49.18, 50.05, 49.77 |

### A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.88 | 3.85 … 3.92 | 3.92 | 3.88 ± 0.03 | 3.85 … 3.92 | 4 (4) | 3.92, 3.90, 3.86, 3.85 |
| lokyr-b | 3.85 | 3.81 … 3.94 | 3.93 | 3.86 ± 0.05 | 3.81 … 3.94 | 4 (4) | 3.86, 3.94, 3.81, 3.85 |

### A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.04 | 2.03 … 2.07 | 2.07 | 2.04 ± 0.02 | 2.03 … 2.07 | 4 (4) | 2.07, 2.03, 2.04, 2.03 |
| lokyr-b | 2.06 | 2.04 … 2.06 | 2.06 | 2.05 ± 0.01 | 2.04 … 2.06 | 4 (4) | 2.06, 2.06, 2.05, 2.04 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.63 | 2.62 … 2.66 | 2.65 | 2.64 ± 0.01 | 2.62 … 2.66 | 4 (4) | 2.62, 2.64, 2.66, 2.63 |
| lokyr-b | 2.68 | 2.55 … 2.72 | 2.71 | 2.66 ± 0.07 | 2.55 … 2.72 | 4 (4) | 2.55, 2.72, 2.68, 2.67 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.57 | 2.45 … 2.60 | 2.60 | 2.55 ± 0.07 | 2.45 … 2.60 | 4 (4) | 2.60, 2.45, 2.57, 2.57 |
| lokyr-b | 2.58 | 2.54 … 2.64 | 2.63 | 2.58 ± 0.04 | 2.54 … 2.64 | 4 (4) | 2.57, 2.54, 2.58, 2.64 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 17:58:38 | 15 | done | 2.61 → 2.23 | WindowServer 24 %, BiomeAgent 15 %, MenuBarAgent 15 % |
| `c1-r1-scroll-lokyr-b` | 17:58:55 | 15 | done | 2.14 → 2.10 | Code Helper (Renderer) 24 %, netext 23 %, WindowServer 23 % |
| `c1-r2-scroll-lokyr-a` | 17:59:13 | 15 | done | 2.10 → 2.16 | Code Helper (Renderer) 50 %, WindowServer 37 %, MenuBarAgent 15 % |
| `c1-r2-scroll-lokyr-b` | 17:59:29 | 15 | done | 2.16 → 2.24 | WindowServer 37 %, Code Helper (Renderer) 15 %, coreaudiod 14 % |
| `c1-r3-scroll-lokyr-a` | 17:59:46 | 15 | done | 2.14 → 2.24 | WindowServer 25 %, Vorssaint 19 %, MenuBarAgent 15 % |
| `c1-r3-scroll-lokyr-b` | 18:00:04 | 15 | done | 2.24 → 2.10 | wdavdaemon_unprivileged 85 %, Code Helper (Renderer) 60 %, netext 28 % |
| `c1-r4-scroll-lokyr-a` | 18:00:21 | 15 | done | 2.09 → 2.33 | wdavdaemon_unprivileged 56 %, WindowServer 28 %, Code Helper (Renderer) 24 % |
| `c1-r4-scroll-lokyr-b` | 18:00:37 | 15 | done | 2.33 → 2.34 | Code Helper (Renderer) 25 %, WindowServer 24 %, MenuBarAgent 18 % |
| `c2-r1-scroll-lokyr-b` | 18:00:54 | 15 | done | 2.34 → 2.36 | WindowServer 26 %, MenuBarAgent 20 %, Code Helper (Renderer) 16 % |
| `c2-r1-scroll-lokyr-a` | 18:01:11 | 15 | done | 2.25 → 2.12 | Code Helper (Renderer) 24 %, WindowServer 21 %, wdavdaemon_unprivileged 19 % |
| `c2-r2-scroll-lokyr-b` | 18:01:28 | 15 | done | 2.12 → 2.20 | Code Helper (Renderer) 101 %, WindowServer 39 %, netext 20 % |
| `c2-r2-scroll-lokyr-a` | 18:01:45 | 15 | done | 2.20 → 2.82 | WindowServer 37 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 18 % |
| `c2-r3-scroll-lokyr-b` | 18:02:02 | 17 | done | 2.76 → 2.37 | Code Helper (Renderer) 110 %, WindowServer 28 %, wdavdaemon_enterprise 19 % |
| `c2-r3-scroll-lokyr-a` | 18:02:22 | 15 | done | 2.42 → 2.02 | WindowServer 25 %, Code Helper (Renderer) 24 %, MenuBarAgent 16 % |
| `c2-r4-scroll-lokyr-b` | 18:02:39 | 16 | done | 2.02 → 1.94 | duetexpertd 73 %, WindowServer 27 %, wdavdaemon_unprivileged 25 % |
| `c2-r4-scroll-lokyr-a` | 18:02:57 | 15 | done | 1.86 → 1.68 | BackgroundShortcutRunner 58 %, WindowServer 26 %, siriactionsd 24 % |
| `c3-r1-scroll-lokyr-a` | 18:03:14 | 15 | done | 1.68 → 1.69 | WindowServer 18 %, MenuBarAgent 16 %, Code Helper (Renderer) 14 % |
| `c3-r1-scroll-lokyr-b` | 18:03:31 | 15 | done | 1.69 → 2.86 | Code Helper (Renderer) 25 %, WindowServer 24 %, MenuBarAgent 21 % |
| `c3-r2-scroll-lokyr-a` | 18:03:47 | 15 | done | 2.71 → 2.72 | WindowServer 41 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 19 % |
| `c3-r2-scroll-lokyr-b` | 18:04:04 | 15 | done | 2.72 → 3.23 | WindowServer 38 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 20 % |
| `c3-r3-scroll-lokyr-a` | 18:04:21 | 17 | done | 3.23 → 3.17 | WindowServer 23 %, MenuBarAgent 17 %, Code Helper (Renderer) 14 % |
| `c3-r3-scroll-lokyr-b` | 18:04:40 | 15 | done | 3.17 → 2.61 | WindowServer 27 %, netext 22 %, Code Helper (Renderer) 20 % |
| `c3-r4-scroll-lokyr-a` | 18:04:56 | 15 | done | 2.48 → 2.33 | Code Helper (Renderer) 96 %, WindowServer 29 %, MenuBarAgent 22 % |
| `c3-r4-scroll-lokyr-b` | 18:05:13 | 15 | done | 2.30 → 1.94 | WindowServer 28 %, Code Helper (Renderer) 23 %, BiomeAgent 19 % |
| `c4-r1-scroll-lokyr-b` | 18:05:29 | 15 | done | 1.94 → 1.82 | WindowServer 23 %, MenuBarAgent 19 %, Code Helper (Renderer) 18 % |
| `c4-r1-scroll-lokyr-a` | 18:05:46 | 15 | done | 1.82 → 1.98 | WindowServer 25 %, MenuBarAgent 19 %, Code Helper (Renderer) 19 % |
| `c4-r2-scroll-lokyr-b` | 18:06:03 | 15 | done | 1.82 → 1.93 | WindowServer 42 %, Code Helper (Renderer) 26 %, BiomeAgent 20 % |
| `c4-r2-scroll-lokyr-a` | 18:06:21 | 15 | done | 1.93 → 2.43 | WindowServer 42 %, wdavdaemon_unprivileged 28 %, Code Helper (Renderer) 25 % |
| `c4-r3-scroll-lokyr-b` | 18:06:38 | 15 | done | 2.47 → 2.13 | Code Helper (Renderer) 46 %, WindowServer 27 %, MenuBarAgent 18 % |
| `c4-r3-scroll-lokyr-a` | 18:06:54 | 15 | done | 2.13 → 2.02 | WindowServer 27 %, Code Helper (Renderer) 24 %, netext 23 % |
| `c4-r4-scroll-lokyr-b` | 18:07:12 | 15 | done | 2.02 → 1.86 | launchd 36 %, WindowServer 11 % |
| `c4-r4-scroll-lokyr-a` | 18:07:28 | 15 | done | 1.95 → 1.67 | WindowServer 24 %, Code Helper (Renderer) 20 %, MenuBarAgent 20 % |
