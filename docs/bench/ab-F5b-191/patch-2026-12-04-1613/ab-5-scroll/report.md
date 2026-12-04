# ttybench session ab-5-scroll

Measured from 2026-12-04 16:29 to 16:38 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.0 (202612022108) |
| lokyr-b | 1.7.0 (202612041340) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 60.69 | 60.69 | +0.00 (+0.0 %) | -0.10 … +0.10 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 45.96 | 46.42 | +0.46 (+1.0 %) | -4.50 … +4.95 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 16.34 | 16.30 | -0.04 (-0.3 %) | -0.20 … +0.15 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text plain | 50.57 | 50.57 | -0.01 (-0.0 %) | -1.14 … +1.17 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text wide | 50.54 | 50.59 | +0.05 (+0.1 %) | -1.11 … +1.09 | within the noise |
| scroll · A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 3.78 | 3.71 | -0.07 (-1.8 %) | -0.17 … +0.09 | within the noise |
| scroll · A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 1.90 | 1.88 | -0.03 (-1.5 %) | -0.05 … -0.00 | better |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text plain | 2.47 | 2.45 | -0.02 (-0.7 %) | -0.04 … +0.08 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text wide | 2.39 | 2.38 | -0.01 (-0.6 %) | -0.10 … +0.06 | within the noise |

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
| lokyr-a | 60.69 | 60.60 … 60.69 | 60.69 | 60.67 ± 0.05 | 60.60 … 60.69 | 4 (4) | 60.69, 60.69, 60.69, 60.60 |
| lokyr-b | 60.69 | 60.60 … 60.79 | 60.78 | 60.69 ± 0.08 | 60.60 … 60.79 | 4 (4) | 60.69, 60.69, 60.60, 60.79 |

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
| lokyr-a | 45.96 | 43.47 … 49.39 | 137.11 | 62.51 ± 35.15 | 9.19 … 157.25 | 636 (4) | 46.16, 48.20, 47.01, 43.63 |
| lokyr-b | 46.42 | 43.68 … 49.64 | 135.31 | 62.41 ± 35.14 | 11.44 … 166.46 | 636 (4) | 44.78, 48.02, 48.61, 44.25 |

### The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.34 | 16.22 … 16.43 | 25.55 | 16.47 ± 4.82 | 5.33 … 39.24 | 2443 (4) | 16.36, 16.38, 16.28, 16.36 |
| lokyr-b | 16.30 | 16.18 … 16.46 | 25.53 | 16.46 ± 4.91 | 5.07 … 35.02 | 2444 (4) | 16.26, 16.26, 16.40, 16.29 |

### The gap between two frames (ms), by lines, rate 20.0, text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 50.57 | 49.68 … 51.26 | 66.37 | 49.95 ± 10.44 | 23.37 … 85.61 | 796 (4) | 50.69, 50.69, 50.72, 50.11 |
| lokyr-b | 50.57 | 49.76 … 51.28 | 65.12 | 49.99 ± 9.84 | 17.10 … 81.91 | 796 (4) | 50.04, 50.71, 50.95, 50.67 |

### The gap between two frames (ms), by lines, rate 20.0, text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 50.54 | 49.70 … 51.16 | 66.27 | 50.01 ± 10.42 | 24.17 … 77.06 | 796 (4) | 50.86, 50.43, 50.35, 50.93 |
| lokyr-b | 50.59 | 49.76 … 51.32 | 64.68 | 49.98 ± 9.76 | 17.18 … 77.60 | 796 (4) | 50.02, 50.93, 50.65, 50.78 |

### A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.78 | 3.62 … 3.88 | 3.87 | 3.76 ± 0.11 | 3.62 … 3.88 | 4 (4) | 3.79, 3.76, 3.62, 3.88 |
| lokyr-b | 3.71 | 3.67 … 3.78 | 3.77 | 3.72 ± 0.05 | 3.67 … 3.78 | 4 (4) | 3.72, 3.70, 3.67, 3.78 |

### A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 1.90 | 1.89 … 1.92 | 1.92 | 1.90 ± 0.01 | 1.89 … 1.92 | 4 (4) | 1.89, 1.90, 1.92, 1.91 |
| lokyr-b | 1.88 | 1.87 … 1.90 | 1.90 | 1.88 ± 0.01 | 1.87 … 1.90 | 4 (4) | 1.87, 1.90, 1.87, 1.88 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.47 | 2.41 … 2.49 | 2.49 | 2.46 ± 0.04 | 2.41 … 2.49 | 4 (4) | 2.41, 2.49, 2.46, 2.47 |
| lokyr-b | 2.45 | 2.43 … 2.53 | 2.52 | 2.46 ± 0.04 | 2.43 … 2.53 | 4 (4) | 2.43, 2.44, 2.46, 2.53 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.39 | 2.33 … 2.41 | 2.41 | 2.38 ± 0.04 | 2.33 … 2.41 | 4 (4) | 2.40, 2.39, 2.41, 2.33 |
| lokyr-b | 2.38 | 2.30 … 2.43 | 2.42 | 2.37 ± 0.06 | 2.30 … 2.43 | 4 (4) | 2.39, 2.37, 2.43, 2.30 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 16:29:42 | 15 | done | 4.84 → 4.59 | studio 53 %, WindowServer 26 %, BiomeAgent 18 % |
| `c1-r1-scroll-lokyr-b` | 16:29:58 | 15 | done | 4.46 → 3.85 | studio 52 %, WindowServer 32 %, MenuBarAgent 19 % |
| `c1-r2-scroll-lokyr-a` | 16:30:15 | 15 | done | 3.85 → 3.56 | Google Chrome Helper (Aperitif Renderer) 54 %, studio 45 %, WindowServer 41 % |
| `c1-r2-scroll-lokyr-b` | 16:30:32 | 15 | done | 3.56 → 3.35 | wdavdaemon_unprivileged 206 %, Code Helper (Renderer) 97 %, WindowServer 39 % |
| `c1-r3-scroll-lokyr-a` | 16:30:49 | 15 | done | 3.24 → 3.74 | wdavdaemon_unprivileged 120 %, studio 45 %, WindowServer 34 % |
| `c1-r3-scroll-lokyr-b` | 16:31:05 | 15 | done | 3.74 → 3.12 | studio 43 %, WindowServer 34 %, MenuBarAgent 18 % |
| `c1-r4-scroll-lokyr-a` | 16:31:22 | 15 | done | 3.12 → 2.93 | studio 54 %, WindowServer 28 %, donotdisturbd 16 % |
| `c1-r4-scroll-lokyr-b` | 16:31:38 | 15 | done | 2.78 → 2.38 | studio 49 %, WindowServer 34 %, wdavdaemon_unprivileged 18 % |
| `c2-r1-scroll-lokyr-b` | 16:31:55 | 15 | done | 2.38 → 4.51 | studio 49 %, WindowServer 30 %, MenuBarAgent 17 % |
| `c2-r1-scroll-lokyr-a` | 16:32:12 | 15 | done | 4.51 → 3.81 | Code Helper (Renderer) 92 %, studio 48 %, WindowServer 27 % |
| `c2-r2-scroll-lokyr-b` | 16:32:29 | 15 | done | 3.58 → 3.39 | WindowServer 45 %, studio 40 %, wdavdaemon_unprivileged 23 % |
| `c2-r2-scroll-lokyr-a` | 16:32:45 | 15 | done | 3.39 → 3.27 | studio 45 %, WindowServer 39 %, wdavdaemon_unprivileged 22 % |
| `c2-r3-scroll-lokyr-b` | 16:33:02 | 15 | done | 3.27 → 2.70 | studio 58 %, WindowServer 28 %, BiomeAgent 20 % |
| `c2-r3-scroll-lokyr-a` | 16:33:19 | 15 | done | 2.48 → 2.52 | studio 51 %, WindowServer 34 %, MenuBarAgent 22 % |
| `c2-r4-scroll-lokyr-b` | 16:33:35 | 15 | done | 2.52 → 2.24 | studio 46 %, wdavdaemon_unprivileged 35 %, WindowServer 33 % |
| `c2-r4-scroll-lokyr-a` | 16:33:52 | 15 | done | 2.24 → 3.44 | Code Helper (Renderer) 91 %, studio 47 %, WindowServer 30 % |
| `c3-r1-scroll-lokyr-a` | 16:34:08 | 15 | done | 3.24 → 4.66 | studio 49 %, WindowServer 33 %, MenuBarAgent 18 % |
| `c3-r1-scroll-lokyr-b` | 16:34:25 | 15 | done | 4.45 → 3.94 | studio 50 %, WindowServer 28 %, donotdisturbd 18 % |
| `c3-r2-scroll-lokyr-a` | 16:34:42 | 15 | done | 3.94 → 4.19 | studio 48 %, WindowServer 44 %, wdavdaemon_unprivileged 23 % |
| `c3-r2-scroll-lokyr-b` | 16:34:59 | 15 | done | 3.94 → 3.63 | studio 46 %, WindowServer 38 %, donotdisturbd 20 % |
| `c3-r3-scroll-lokyr-a` | 16:35:15 | 14 | done | 3.66 → 5.53 | studio 49 %, WindowServer 35 %, BiomeAgent 19 % |
| `c3-r3-scroll-lokyr-b` | 16:35:32 | 15 | done | 5.53 → 5.87 | studio 46 %, WindowServer 34 %, wdavdaemon_unprivileged 32 % |
| `c3-r4-scroll-lokyr-a` | 16:35:48 | 15 | done | 5.40 → 5.45 | Code Helper (Renderer) 66 %, studio 47 %, WindowServer 29 % |
| `c3-r4-scroll-lokyr-b` | 16:36:05 | 15 | done | 5.65 → 4.62 | studio 56 %, WindowServer 37 %, MenuBarAgent 19 % |
| `c4-r1-scroll-lokyr-b` | 16:36:22 | 15 | done | 4.62 → 4.03 | studio 52 %, WindowServer 31 %, BiomeAgent 20 % |
| `c4-r1-scroll-lokyr-a` | 16:36:38 | 15 | done | 4.03 → 3.35 | studio 54 %, WindowServer 33 %, MenuBarAgent 17 % |
| `c4-r2-scroll-lokyr-b` | 16:36:55 | 15 | done | 3.48 → 2.99 | studio 45 %, WindowServer 38 %, wdavdaemon_unprivileged 20 % |
| `c4-r2-scroll-lokyr-a` | 16:37:12 | 15 | done | 2.99 → 2.85 | studio 50 %, WindowServer 40 %, wdavdaemon_unprivileged 29 % |
| `c4-r3-scroll-lokyr-b` | 16:37:28 | 15 | done | 2.85 → 3.21 | studio 56 %, WindowServer 36 %, MenuBarAgent 21 % |
| `c4-r3-scroll-lokyr-a` | 16:37:45 | 15 | done | 3.35 → 3.86 | studio 54 %, WindowServer 27 %, wdavdaemon_unprivileged 13 % |
| `c4-r4-scroll-lokyr-b` | 16:38:02 | 15 | done | 3.86 → 3.51 | studio 51 %, WindowServer 25 %, wdavdaemon_unprivileged 25 % |
| `c4-r4-scroll-lokyr-a` | 16:38:18 | 14 | done | 3.51 → 4.21 | studio 48 %, WindowServer 34 %, netext 22 % |
