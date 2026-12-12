# ttybench session 5-scroll

Measured from 2026-12-11 00:31 to 00:39 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-100 | 1.0.0 (202611131033) |
| lokyr-140 | 1.4.0 (202611220721) |
| lokyr-161 | 1.6.1 (202611300738) |
| lokyr-180 | 1.8.0 (202612100630) |

## A/B: lokyr-180 against lokyr-100

Each metric's median of A, lokyr-100, and of B, lokyr-180, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), text plain | 50.15 | 49.40 | -0.75 (-1.5 %) | -2.47 … +1.57 | within the noise |
| scroll · The gap between two frames (ms), text wide | 51.05 | 49.59 | -1.45 (-2.8 %) | -3.47 … +1.18 | within the noise |
| scroll · A frame's time on the CPU (ms), text plain | 2.15 | 2.46 | +0.31 (+14.5 %) | +0.26 … +0.41 | **worse** |
| scroll · A frame's time on the CPU (ms), text wide | 2.13 | 2.38 | +0.26 (+12.1 %) | +0.22 … +0.30 | **worse** |

## scroll

### Frames a second that moved the text (frames/s), text plain

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-140 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-161 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-180 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |

### Frames a second that moved the text (frames/s), text wide

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-140 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-161 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-180 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |

### The gap between two frames (ms), text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 50.15 | 48.41 … 51.31 | 63.29 | 49.92 ± 9.08 | 22.33 … 76.82 | 796 (4) | 47.83, 50.98, 50.55, 50.79 |
| lokyr-140 | 49.85 | 48.79 … 50.77 | 63.62 | 49.96 ± 9.31 | 19.45 … 78.79 | 796 (4) | 49.49, 48.93, 49.98, 50.32 |
| lokyr-161 | 49.93 | 48.41 … 51.32 | 63.79 | 49.92 ± 9.07 | 15.67 … 73.93 | 796 (4) | 51.27, 48.91, 50.27, 48.64 |
| lokyr-180 | 49.40 | 48.17 … 51.28 | 63.35 | 49.94 ± 9.26 | 20.48 … 75.28 | 796 (4) | 48.57, 48.94, 50.75, 50.26 |

### The gap between two frames (ms), text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 51.05 | 48.86 … 52.29 | 62.25 | 49.96 ± 8.94 | 21.46 … 73.15 | 796 (4) | 50.44, 48.62, 51.85, 51.67 |
| lokyr-140 | 50.31 | 49.24 … 51.14 | 63.90 | 49.97 ± 9.37 | 23.16 … 82.27 | 796 (4) | 50.01, 50.03, 50.59, 50.51 |
| lokyr-161 | 50.36 | 49.73 … 51.74 | 62.79 | 49.95 ± 8.92 | 20.49 … 72.46 | 796 (4) | 51.25, 49.92, 50.00, 51.18 |
| lokyr-180 | 49.59 | 47.90 … 51.03 | 63.35 | 49.94 ± 9.03 | 15.33 … 75.68 | 796 (4) | 50.67, 46.84, 49.66, 50.27 |

### A frame's time on the CPU (ms), text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 2.15 | 2.15 … 2.20 | 2.20 | 2.16 ± 0.03 | 2.15 … 2.20 | 4 (4) | 2.15, 2.16, 2.20, 2.15 |
| lokyr-140 | 2.30 | 2.14 … 2.31 | 2.31 | 2.26 ± 0.08 | 2.14 … 2.31 | 4 (4) | 2.30, 2.30, 2.14, 2.31 |
| lokyr-161 | 2.29 | 2.26 … 2.31 | 2.31 | 2.29 ± 0.02 | 2.26 … 2.31 | 4 (4) | 2.31, 2.28, 2.26, 2.29 |
| lokyr-180 | 2.46 | 2.46 … 2.56 | 2.54 | 2.49 ± 0.05 | 2.46 … 2.56 | 4 (4) | 2.46, 2.46, 2.56, 2.47 |

### A frame's time on the CPU (ms), text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 2.13 | 2.09 … 2.14 | 2.14 | 2.12 ± 0.02 | 2.09 … 2.14 | 4 (4) | 2.13, 2.14, 2.09, 2.13 |
| lokyr-140 | 2.28 | 2.21 … 2.31 | 2.30 | 2.27 ± 0.04 | 2.21 … 2.31 | 4 (4) | 2.28, 2.29, 2.21, 2.31 |
| lokyr-161 | 2.28 | 2.27 … 2.29 | 2.29 | 2.28 ± 0.01 | 2.27 … 2.29 | 4 (4) | 2.29, 2.28, 2.27, 2.28 |
| lokyr-180 | 2.38 | 2.35 … 2.40 | 2.40 | 2.38 ± 0.03 | 2.35 … 2.40 | 4 (4) | 2.40, 2.35, 2.37, 2.40 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-100` | 00:31:02 | 15 | done | 4.44 → 4.03 | Code Helper (Renderer) 23 %, WindowServer 23 %, BiomeAgent 15 % |
| `c1-r1-scroll-lokyr-140` | 00:31:19 | 15 | done | 4.03 → 3.79 | WindowServer 26 %, BiomeAgent 18 %, MenuBarAgent 15 % |
| `c1-r1-scroll-lokyr-161` | 00:31:36 | 15 | done | 3.79 → 3.49 | Code Helper (Renderer) 102 %, WindowServer 24 %, MenuBarAgent 16 % |
| `c1-r1-scroll-lokyr-180` | 00:31:52 | 15 | done | 3.37 → 2.85 | Code Helper (Renderer) 24 %, WindowServer 24 %, MenuBarAgent 18 % |
| `c1-r2-scroll-lokyr-100` | 00:32:09 | 15 | done | 2.85 → 2.68 | Code Helper (Renderer) 106 %, WindowServer 25 %, MenuBarAgent 18 % |
| `c1-r2-scroll-lokyr-140` | 00:32:25 | 15 | done | 2.68 → 2.32 | Code Helper (Renderer) 24 %, WindowServer 24 %, BiomeAgent 20 % |
| `c1-r2-scroll-lokyr-161` | 00:32:42 | 15 | done | 2.21 → 2.02 | Code Helper (Renderer) 92 %, launchd 29 %, WindowServer 26 % |
| `c1-r2-scroll-lokyr-180` | 00:32:59 | 15 | done | 1.86 → 2.02 | BiomeAgent 28 %, WindowServer 26 %, Code Helper (Renderer) 25 % |
| `c2-r1-scroll-lokyr-140` | 00:33:15 | 15 | done | 2.02 → 2.16 | Code Helper (Renderer) 101 %, WindowServer 28 %, wdavdaemon_unprivileged 21 % |
| `c2-r1-scroll-lokyr-161` | 00:33:32 | 15 | done | 2.16 → 2.11 | WindowServer 25 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
| `c2-r1-scroll-lokyr-180` | 00:33:48 | 15 | done | 2.34 → 1.96 | WindowServer 23 %, MenuBarAgent 21 %, netext 13 % |
| `c2-r1-scroll-lokyr-100` | 00:34:05 | 15 | done | 1.96 → 1.97 | WindowServer 28 %, Code Helper (Renderer) 23 %, MenuBarAgent 20 % |
| `c2-r2-scroll-lokyr-140` | 00:34:22 | 15 | done | 1.97 → 1.89 | Code Helper (Renderer) 103 %, WindowServer 22 %, BiomeAgent 18 % |
| `c2-r2-scroll-lokyr-161` | 00:34:39 | 15 | done | 1.74 → 1.58 | WindowServer 27 %, Code Helper (Renderer) 24 %, BiomeAgent 19 % |
| `c2-r2-scroll-lokyr-180` | 00:34:55 | 15 | done | 1.58 → 1.74 | Code Helper (Renderer) 101 %, WindowServer 24 %, MenuBarAgent 16 % |
| `c2-r2-scroll-lokyr-100` | 00:35:12 | 15 | done | 1.74 → 2.67 | Code Helper (Renderer) 23 %, WindowServer 22 %, BiomeAgent 21 % |
| `c3-r1-scroll-lokyr-161` | 00:35:29 | 15 | done | 2.46 → 2.22 | Code Helper (Renderer) 33 %, WindowServer 27 %, MenuBarAgent 21 % |
| `c3-r1-scroll-lokyr-180` | 00:35:45 | 15 | done | 2.22 → 1.81 | WindowServer 26 %, BiomeAgent 21 %, Code Helper (Renderer) 21 % |
| `c3-r1-scroll-lokyr-100` | 00:36:02 | 15 | done | 1.81 → 2.50 | Code Helper (Renderer) 104 %, WindowServer 21 %, MenuBarAgent 18 % |
| `c3-r1-scroll-lokyr-140` | 00:36:18 | 15 | done | 2.38 → 2.25 | WindowServer 27 %, Code Helper (Renderer) 24 %, BiomeAgent 22 % |
| `c3-r2-scroll-lokyr-161` | 00:36:35 | 15 | done | 2.25 → 2.61 | WindowServer 32 %, com.apple.weather.menu 20 %, MenuBarAgent 19 % |
| `c3-r2-scroll-lokyr-180` | 00:36:52 | 15 | done | 2.61 → 2.42 | Code Helper (Renderer) 25 %, WindowServer 23 %, wdavdaemon_unprivileged 18 % |
| `c3-r2-scroll-lokyr-100` | 00:37:08 | 15 | done | 2.31 → 4.07 | WindowServer 26 %, Code Helper (Renderer) 24 %, BiomeAgent 18 % |
| `c3-r2-scroll-lokyr-140` | 00:37:25 | 15 | done | 4.07 → 3.39 | Code Helper (Renderer) 42 %, WindowServer 26 %, MenuBarAgent 22 % |
| `c4-r1-scroll-lokyr-180` | 00:37:42 | 15 | done | 3.39 → 3.22 | launchd 42 %, Code Helper (Renderer) 24 %, WindowServer 23 % |
| `c4-r1-scroll-lokyr-100` | 00:37:58 | 15 | done | 3.04 → 2.73 | Code Helper (Renderer) 102 %, WindowServer 27 %, MenuBarAgent 19 % |
| `c4-r1-scroll-lokyr-140` | 00:38:15 | 15 | done | 2.59 → 2.31 | WindowServer 28 %, Code Helper (Renderer) 19 %, MenuBarAgent 19 % |
| `c4-r1-scroll-lokyr-161` | 00:38:32 | 15 | done | 2.31 → 2.03 | WindowServer 27 %, Code Helper (Renderer) 24 %, MenuBarAgent 19 % |
| `c4-r2-scroll-lokyr-180` | 00:38:48 | 15 | done | 2.03 → 2.12 | WindowServer 21 %, MenuBarAgent 19 %, Code Helper (Renderer) 15 % |
| `c4-r2-scroll-lokyr-100` | 00:39:05 | 15 | done | 2.11 → 1.80 | WindowServer 25 %, Code Helper (Renderer) 23 %, BiomeAgent 18 % |
| `c4-r2-scroll-lokyr-140` | 00:39:21 | 15 | done | 1.80 → 1.90 | netext 26 %, WindowServer 25 %, MenuBarAgent 17 % |
| `c4-r2-scroll-lokyr-161` | 00:39:38 | 15 | done | 1.90 → 1.83 | MenuBarAgent 20 %, WindowServer 20 %, Code Helper (Renderer) 20 % |
