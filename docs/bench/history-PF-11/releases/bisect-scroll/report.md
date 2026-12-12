# ttybench session bisect-scroll

Measured from 2026-12-11 07:17 to 07:50 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 120 runs: 120 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-100 | 1.0.0 (202611131033) |
| lokyr-110 | 1.1.0 (202611142210) |
| lokyr-120 | 1.2.0 (202611161031) |
| lokyr-130 | 1.3.0 (202611181532) |
| lokyr-140 | 1.4.0 (202611220721) |
| lokyr-161 | 1.6.1 (202611300738) |
| lokyr-162 | 1.6.2 (202612010821) |
| lokyr-170 | 1.7.0 (202612021959) |
| lokyr-171 | 1.7.1 (202612041948) |
| lokyr-180 | 1.8.0 (202612100630) |

## A/B: lokyr-180 against lokyr-100

Each metric's median of A, lokyr-100, and of B, lokyr-180, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), text plain | 49.39 | 49.82 | +0.44 (+0.9 %) | -0.84 … +2.07 | within the noise |
| scroll · The gap between two frames (ms), text wide | 50.00 | 49.35 | -0.65 (-1.3 %) | -1.70 … +0.26 | within the noise |
| scroll · A frame's time on the CPU (ms), text plain | 2.36 | 2.66 | +0.30 (+12.7 %) | +0.25 … +0.35 | **worse** |
| scroll · A frame's time on the CPU (ms), text wide | 2.29 | 2.58 | +0.29 (+12.7 %) | +0.25 … +0.33 | **worse** |

## scroll

### Frames a second that moved the text (frames/s), text plain

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-110 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-120 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-130 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-140 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-161 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-162 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-170 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-171 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-180 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |

### Frames a second that moved the text (frames/s), text wide

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-110 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-120 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-130 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-140 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-161 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-162 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-170 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-171 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| lokyr-180 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |

### The gap between two frames (ms), text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 49.39 | 48.28 … 50.16 | 62.29 | 49.99 ± 8.07 | 18.26 … 70.23 | 1194 (6) | 48.92, 48.92, 48.99, 49.19, 50.55, 48.49 |
| lokyr-110 | 49.45 | 48.23 … 50.51 | 62.71 | 49.93 ± 8.36 | 16.88 … 80.63 | 1194 (6) | 49.85, 50.15, 47.85, 48.60, 48.43, 51.04 |
| lokyr-120 | 49.71 | 48.56 … 50.79 | 62.58 | 49.94 ± 8.38 | 24.91 … 73.00 | 1194 (6) | 49.27, 49.84, 50.71, 50.93, 50.42, 47.26 |
| lokyr-130 | 49.42 | 48.89 … 50.09 | 62.75 | 49.97 ± 8.32 | 20.39 … 83.52 | 1194 (6) | 50.45, 49.27, 48.96, 49.32, 49.56, 49.34 |
| lokyr-140 | 49.73 | 48.48 … 50.63 | 62.07 | 49.96 ± 8.11 | 25.30 … 75.42 | 1194 (6) | 49.57, 49.74, 47.44, 49.82, 50.62, 50.84 |
| lokyr-161 | 49.45 | 48.73 … 50.22 | 62.34 | 49.98 ± 8.44 | 15.75 … 84.08 | 1194 (6) | 50.25, 49.24, 50.02, 48.06, 49.58, 49.65 |
| lokyr-162 | 49.40 | 48.69 … 50.33 | 62.48 | 49.98 ± 8.35 | 24.86 … 70.16 | 1194 (6) | 50.90, 48.82, 49.35, 49.71, 49.17, 49.06 |
| lokyr-170 | 49.25 | 48.46 … 49.96 | 62.83 | 49.97 ± 8.35 | 17.41 … 76.92 | 1194 (6) | 49.14, 50.43, 49.36, 49.03, 49.14, 48.17 |
| lokyr-171 | 48.92 | 48.31 … 50.07 | 63.07 | 49.93 ± 8.15 | 19.65 … 71.22 | 1194 (6) | 48.90, 48.73, 48.02, 50.40, 50.44, 48.63 |
| lokyr-180 | 49.82 | 48.75 … 50.88 | 62.18 | 49.97 ± 8.35 | 14.42 … 71.86 | 1194 (6) | 50.70, 48.53, 51.33, 50.72, 48.95, 48.96 |

### The gap between two frames (ms), text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 50.00 | 49.40 … 50.82 | 62.02 | 49.99 ± 8.25 | 16.97 … 76.70 | 1194 (6) | 50.37, 49.42, 49.69, 49.89, 51.21, 50.04 |
| lokyr-110 | 49.72 | 48.61 … 50.94 | 62.73 | 50.00 ± 8.22 | 24.73 … 70.74 | 1194 (6) | 48.60, 51.07, 50.78, 52.03, 48.36, 48.99 |
| lokyr-120 | 49.07 | 48.30 … 50.09 | 62.97 | 49.91 ± 8.33 | 25.59 … 70.02 | 1194 (6) | 49.15, 48.28, 48.67, 48.51, 50.54, 50.72 |
| lokyr-130 | 49.42 | 48.30 … 50.48 | 62.35 | 50.01 ± 8.35 | 17.62 … 84.53 | 1194 (6) | 47.30, 49.02, 49.83, 49.23, 50.77, 50.90 |
| lokyr-140 | 49.52 | 48.85 … 50.26 | 62.81 | 50.02 ± 8.35 | 15.93 … 75.94 | 1194 (6) | 49.18, 50.68, 50.06, 48.49, 49.48, 49.82 |
| lokyr-161 | 49.52 | 48.61 … 50.33 | 62.42 | 49.99 ± 8.29 | 20.40 … 71.43 | 1194 (6) | 49.01, 49.78, 49.64, 49.29, 50.36, 49.01 |
| lokyr-162 | 49.17 | 48.44 … 50.00 | 63.21 | 49.96 ± 8.31 | 26.29 … 76.06 | 1194 (6) | 48.73, 49.54, 48.96, 50.15, 48.03, 49.41 |
| lokyr-170 | 49.25 | 48.57 … 50.12 | 63.52 | 49.98 ± 8.39 | 29.25 … 76.64 | 1194 (6) | 49.62, 50.69, 48.65, 48.95, 48.88, 50.11 |
| lokyr-171 | 48.98 | 48.37 … 49.65 | 62.46 | 49.95 ± 8.33 | 16.98 … 82.75 | 1194 (6) | 49.77, 48.89, 49.27, 48.27, 48.94, 49.43 |
| lokyr-180 | 49.35 | 48.79 … 50.07 | 62.36 | 49.96 ± 8.04 | 21.24 … 68.98 | 1194 (6) | 49.12, 49.74, 50.10, 49.03, 49.05, 49.35 |

### A frame's time on the CPU (ms), text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 2.36 | 2.32 … 2.39 | 2.40 | 2.36 ± 0.04 | 2.29 … 2.41 | 6 (6) | 2.36, 2.41, 2.34, 2.36, 2.37, 2.29 |
| lokyr-110 | 2.39 | 2.34 … 2.43 | 2.43 | 2.39 ± 0.04 | 2.32 … 2.44 | 6 (6) | 2.44, 2.39, 2.42, 2.39, 2.32, 2.37 |
| lokyr-120 | 2.43 | 2.39 … 2.44 | 2.44 | 2.42 ± 0.03 | 2.38 … 2.45 | 6 (6) | 2.40, 2.44, 2.44, 2.38, 2.41, 2.45 |
| lokyr-130 | 2.45 | 2.40 … 2.47 | 2.47 | 2.44 ± 0.04 | 2.37 … 2.47 | 6 (6) | 2.47, 2.44, 2.44, 2.37, 2.46, 2.47 |
| lokyr-140 | 2.48 | 2.41 … 2.53 | 2.55 | 2.47 ± 0.07 | 2.37 … 2.57 | 6 (6) | 2.47, 2.49, 2.57, 2.49, 2.45, 2.37 |
| lokyr-161 | 2.53 | 2.47 … 2.56 | 2.56 | 2.52 ± 0.04 | 2.45 … 2.56 | 6 (6) | 2.56, 2.55, 2.45, 2.48, 2.54, 2.52 |
| lokyr-162 | 2.50 | 2.48 … 2.53 | 2.54 | 2.50 ± 0.03 | 2.47 … 2.55 | 6 (6) | 2.55, 2.51, 2.50, 2.49, 2.47, 2.49 |
| lokyr-170 | 2.61 | 2.55 … 2.63 | 2.63 | 2.60 ± 0.04 | 2.54 … 2.64 | 6 (6) | 2.61, 2.55, 2.64, 2.60, 2.54, 2.63 |
| lokyr-171 | 2.59 | 2.56 … 2.60 | 2.60 | 2.58 ± 0.02 | 2.55 … 2.60 | 6 (6) | 2.59, 2.60, 2.55, 2.57, 2.59, 2.60 |
| lokyr-180 | 2.66 | 2.61 … 2.69 | 2.69 | 2.66 ± 0.04 | 2.60 … 2.70 | 6 (6) | 2.70, 2.69, 2.62, 2.66, 2.60, 2.66 |

### A frame's time on the CPU (ms), text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 2.29 | 2.26 … 2.33 | 2.34 | 2.29 ± 0.03 | 2.24 … 2.35 | 6 (6) | 2.29, 2.35, 2.27, 2.30, 2.24, 2.29 |
| lokyr-110 | 2.36 | 2.31 … 2.38 | 2.38 | 2.35 ± 0.03 | 2.30 … 2.38 | 6 (6) | 2.38, 2.37, 2.30, 2.35, 2.37, 2.32 |
| lokyr-120 | 2.38 | 2.32 … 2.40 | 2.41 | 2.37 ± 0.05 | 2.28 … 2.41 | 6 (6) | 2.37, 2.41, 2.38, 2.38, 2.28, 2.39 |
| lokyr-130 | 2.36 | 2.30 … 2.38 | 2.38 | 2.35 ± 0.04 | 2.29 … 2.38 | 6 (6) | 2.38, 2.38, 2.34, 2.31, 2.38, 2.29 |
| lokyr-140 | 2.44 | 2.40 … 2.46 | 2.46 | 2.43 ± 0.03 | 2.39 … 2.46 | 6 (6) | 2.39, 2.45, 2.46, 2.41, 2.46, 2.44 |
| lokyr-161 | 2.44 | 2.41 … 2.48 | 2.49 | 2.45 ± 0.03 | 2.40 … 2.49 | 6 (6) | 2.40, 2.48, 2.43, 2.49, 2.42, 2.46 |
| lokyr-162 | 2.47 | 2.38 … 2.48 | 2.48 | 2.44 ± 0.05 | 2.37 … 2.49 | 6 (6) | 2.39, 2.49, 2.37, 2.47, 2.48, 2.46 |
| lokyr-170 | 2.51 | 2.42 … 2.55 | 2.55 | 2.49 ± 0.06 | 2.42 … 2.55 | 6 (6) | 2.42, 2.55, 2.49, 2.42, 2.53, 2.55 |
| lokyr-171 | 2.55 | 2.50 … 2.56 | 2.57 | 2.54 ± 0.03 | 2.49 … 2.58 | 6 (6) | 2.55, 2.49, 2.58, 2.55, 2.55, 2.50 |
| lokyr-180 | 2.58 | 2.56 … 2.61 | 2.62 | 2.58 ± 0.03 | 2.55 … 2.62 | 6 (6) | 2.62, 2.58, 2.57, 2.58, 2.55, 2.61 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-100` | 07:17:27 | 15 | done | 5.21 → 4.87 | wdavdaemon_unprivileged 52 %, WindowServer 27 %, Code Helper (Renderer) 24 % |
| `c1-r1-scroll-lokyr-110` | 07:17:44 | 15 | done | 4.64 → 4.08 | wdavdaemon_unprivileged 54 %, Code Helper (Renderer) 51 %, WindowServer 28 % |
| `c1-r1-scroll-lokyr-120` | 07:18:00 | 15 | done | 4.08 → 3.40 | WindowServer 27 %, netext 23 %, Code Helper (Renderer) 23 % |
| `c1-r1-scroll-lokyr-130` | 07:18:17 | 14 | done | 3.40 → 2.85 | netext 31 %, WindowServer 26 %, MenuBarAgent 19 % |
| `c1-r1-scroll-lokyr-140` | 07:18:34 | 15 | done | 2.70 → 2.36 | WindowServer 26 %, Code Helper (Renderer) 24 %, netext 24 % |
| `c1-r1-scroll-lokyr-161` | 07:18:50 | 15 | done | 2.17 → 2.36 | WindowServer 28 %, netext 25 %, MenuBarAgent 22 % |
| `c1-r1-scroll-lokyr-162` | 07:19:07 | 15 | done | 2.36 → 2.14 | netext 28 %, WindowServer 27 %, Code Helper (Renderer) 24 % |
| `c1-r1-scroll-lokyr-170` | 07:19:23 | 15 | done | 2.14 → 2.14 | netext 29 %, WindowServer 27 %, Code Helper (Renderer) 25 % |
| `c1-r1-scroll-lokyr-171` | 07:19:40 | 15 | done | 2.13 → 2.45 | netext 30 %, WindowServer 26 %, Code Helper (Renderer) 23 % |
| `c1-r1-scroll-lokyr-180` | 07:19:57 | 15 | done | 2.45 → 2.11 | netext 32 %, WindowServer 23 %, BiomeAgent 16 % |
| `c1-r2-scroll-lokyr-100` | 07:20:13 | 15 | done | 2.11 → 1.98 | wdavdaemon_unprivileged 85 %, Code Helper (Renderer) 56 %, WindowServer 28 % |
| `c1-r2-scroll-lokyr-110` | 07:20:30 | 15 | done | 1.98 → 1.62 | wdavdaemon_unprivileged 53 %, WindowServer 28 %, MenuBarAgent 22 % |
| `c1-r2-scroll-lokyr-120` | 07:20:46 | 15 | done | 1.62 → 1.49 | Code Helper (Renderer) 32 %, BiomeAgent 30 %, netext 27 % |
| `c1-r2-scroll-lokyr-130` | 07:21:03 | 15 | done | 1.49 → 1.31 | WindowServer 27 %, netext 22 %, BiomeAgent 16 % |
| `c1-r2-scroll-lokyr-140` | 07:21:20 | 15 | done | 1.28 → 1.23 | WindowServer 23 %, Code Helper (Renderer) 23 %, netext 21 % |
| `c1-r2-scroll-lokyr-161` | 07:21:36 | 15 | done | 1.21 → 1.47 | netext 27 %, WindowServer 26 %, wdavdaemon_unprivileged 23 % |
| `c1-r2-scroll-lokyr-162` | 07:21:53 | 15 | done | 1.47 → 1.43 | netext 34 %, WindowServer 23 %, MenuBarAgent 18 % |
| `c1-r2-scroll-lokyr-170` | 07:22:10 | 15 | done | 1.43 → 1.53 | netext 27 %, WindowServer 26 %, Code Helper (Renderer) 24 % |
| `c1-r2-scroll-lokyr-171` | 07:22:26 | 15 | done | 1.57 → 1.37 | netext 31 %, WindowServer 23 %, BiomeAgent 15 % |
| `c1-r2-scroll-lokyr-180` | 07:22:43 | 15 | done | 1.37 → 1.70 | wdavdaemon_unprivileged 52 %, netext 30 %, WindowServer 28 % |
| `c2-r1-scroll-lokyr-110` | 07:22:59 | 15 | done | 1.70 → 1.69 | Code Helper (Renderer) 71 %, WindowServer 29 %, netext 18 % |
| `c2-r1-scroll-lokyr-120` | 07:23:16 | 15 | done | 1.63 → 1.41 | WindowServer 26 %, Code Helper (Renderer) 25 %, BiomeAgent 19 % |
| `c2-r1-scroll-lokyr-130` | 07:23:33 | 15 | done | 1.41 → 1.48 | WindowServer 24 %, Code Helper (Renderer) 21 %, MenuBarAgent 20 % |
| `c2-r1-scroll-lokyr-140` | 07:23:49 | 15 | done | 1.48 → 1.58 | netext 31 %, BiomeAgent 28 %, WindowServer 25 % |
| `c2-r1-scroll-lokyr-161` | 07:24:06 | 15 | done | 1.53 → 2.71 | WindowServer 27 %, Code Helper (Renderer) 25 %, MenuBarAgent 21 % |
| `c2-r1-scroll-lokyr-162` | 07:24:23 | 15 | done | 2.71 → 2.47 | Google Chrome Helper (Aperitif Renderer) 68 %, WindowServer 26 %, Code Helper (Renderer) 24 % |
| `c2-r1-scroll-lokyr-170` | 07:24:39 | 15 | done | 2.47 → 2.31 | netext 28 %, WindowServer 24 %, Code Helper (Renderer) 24 % |
| `c2-r1-scroll-lokyr-171` | 07:24:56 | 15 | done | 2.36 → 2.15 | Code Helper (Renderer) 100 %, netext 27 %, WindowServer 27 % |
| `c2-r1-scroll-lokyr-180` | 07:25:12 | 15 | done | 2.14 → 2.25 | netext 27 %, Code Helper (Renderer) 24 %, BiomeAgent 24 % |
| `c2-r1-scroll-lokyr-100` | 07:25:29 | 15 | done | 2.25 → 2.11 | Code Helper (Renderer) 104 %, WindowServer 28 %, netext 24 % |
| `c2-r2-scroll-lokyr-110` | 07:25:46 | 15 | done | 2.11 → 2.98 | netext 26 %, WindowServer 25 %, Code Helper (Renderer) 24 % |
| `c2-r2-scroll-lokyr-120` | 07:26:02 | 15 | done | 2.74 → 2.34 | Code Helper (Renderer) 104 %, netext 30 %, WindowServer 27 % |
| `c2-r2-scroll-lokyr-130` | 07:26:19 | 15 | done | 2.34 → 2.20 | WindowServer 27 %, netext 26 %, Code Helper (Renderer) 23 % |
| `c2-r2-scroll-lokyr-140` | 07:26:35 | 15 | done | 2.20 → 2.20 | netext 26 %, WindowServer 24 %, Code Helper (Renderer) 24 % |
| `c2-r2-scroll-lokyr-161` | 07:26:52 | 14 | done | 2.27 → 1.91 | Code Helper (Renderer) 67 %, WindowServer 26 %, MenuBarAgent 20 % |
| `c2-r2-scroll-lokyr-162` | 07:27:09 | 15 | done | 1.91 → 1.78 | WindowServer 26 %, Code Helper (Renderer) 22 %, netext 19 % |
| `c2-r2-scroll-lokyr-170` | 07:27:25 | 15 | done | 1.78 → 1.67 | Code Helper (Renderer) 51 %, WindowServer 28 %, MenuBarAgent 20 % |
| `c2-r2-scroll-lokyr-171` | 07:27:42 | 15 | done | 1.70 → 1.66 | launchd 41 %, WindowServer 29 %, MenuBarAgent 20 % |
| `c2-r2-scroll-lokyr-180` | 07:27:58 | 15 | done | 1.61 → 1.54 | WindowServer 25 %, MenuBarAgent 20 %, Code Helper (Renderer) 12 % |
| `c2-r2-scroll-lokyr-100` | 07:28:15 | 15 | done | 1.54 → 1.42 | WindowServer 28 %, MenuBarAgent 20 %, Code Helper (Renderer) 18 % |
| `c3-r1-scroll-lokyr-120` | 07:28:32 | 15 | done | 1.42 → 2.61 | Code Helper (Renderer) 104 %, WindowServer 27 %, netext 24 % |
| `c3-r1-scroll-lokyr-130` | 07:28:48 | 15 | done | 2.56 → 2.21 | WindowServer 27 %, netext 27 %, Code Helper (Renderer) 24 % |
| `c3-r1-scroll-lokyr-140` | 07:29:05 | 15 | done | 2.21 → 2.09 | Code Helper (Renderer) 106 %, WindowServer 27 %, netext 27 % |
| `c3-r1-scroll-lokyr-161` | 07:29:21 | 15 | done | 2.09 → 2.37 | WindowServer 28 %, BiomeAgent 27 %, Code Helper (Renderer) 23 % |
| `c3-r1-scroll-lokyr-162` | 07:29:38 | 15 | done | 2.42 → 2.11 | Code Helper (Renderer) 104 %, WindowServer 25 %, MenuBarAgent 18 % |
| `c3-r1-scroll-lokyr-170` | 07:29:55 | 15 | done | 2.11 → 1.78 | WindowServer 28 %, Google Chrome Helper (Aperitif Renderer) 25 %, Code Helper (Renderer) 23 % |
| `c3-r1-scroll-lokyr-171` | 07:30:11 | 15 | done | 1.78 → 1.83 | wdavdaemon_unprivileged 150 %, wdavdaemon 33 %, WindowServer 28 % |
| `c3-r1-scroll-lokyr-180` | 07:30:28 | 15 | done | 1.68 → 1.66 | wdavdaemon_unprivileged 67 %, WindowServer 28 %, Code Helper (Renderer) 25 % |
| `c3-r1-scroll-lokyr-100` | 07:30:45 | 15 | done | 1.77 → 1.88 | WindowServer 25 %, Code Helper (Renderer) 25 %, BiomeAgent 19 % |
| `c3-r1-scroll-lokyr-110` | 07:31:01 | 15 | done | 1.88 → 2.00 | WindowServer 24 %, MenuBarAgent 19 %, Code Helper (Renderer) 18 % |
| `c3-r2-scroll-lokyr-120` | 07:31:18 | 15 | done | 2.00 → 1.77 | WindowServer 26 %, MenuBarAgent 20 %, Code Helper (Renderer) 15 % |
| `c3-r2-scroll-lokyr-130` | 07:31:34 | 15 | done | 1.71 → 1.33 | BiomeAgent 29 %, WindowServer 27 %, Code Helper (Renderer) 23 % |
| `c3-r2-scroll-lokyr-140` | 07:31:51 | 15 | done | 1.33 → 1.95 | Code Helper (Renderer) 78 %, Google Chrome Helper (Aperitif Renderer) 63 %, WindowServer 29 % |
| `c3-r2-scroll-lokyr-161` | 07:32:08 | 15 | done | 1.95 → 1.89 | WindowServer 28 %, Code Helper (Renderer) 24 %, MenuBarAgent 20 % |
| `c3-r2-scroll-lokyr-162` | 07:32:24 | 15 | done | 1.82 → 1.57 | WindowServer 25 %, coreaudiod 16 %, BiomeAgent 16 % |
| `c3-r2-scroll-lokyr-170` | 07:32:41 | 15 | done | 1.57 → 1.51 | WindowServer 30 %, MenuBarAgent 22 %, Code Helper (Renderer) 19 % |
| `c3-r2-scroll-lokyr-171` | 07:32:58 | 15 | done | 1.51 → 1.53 | WindowServer 25 %, Code Helper (Renderer) 20 %, MenuBarAgent 19 % |
| `c3-r2-scroll-lokyr-180` | 07:33:14 | 15 | done | 1.64 → 1.56 | WindowServer 25 %, MenuBarAgent 19 %, Code Helper (Renderer) 12 % |
| `c3-r2-scroll-lokyr-100` | 07:33:31 | 15 | done | 1.56 → 1.52 | Code Helper (Renderer) 65 %, WindowServer 28 %, MenuBarAgent 19 % |
| `c3-r2-scroll-lokyr-110` | 07:33:47 | 15 | done | 1.52 → 1.41 | WindowServer 25 %, Code Helper (Renderer) 23 %, BiomeAgent 23 % |
| `c4-r1-scroll-lokyr-130` | 07:34:04 | 15 | done | 1.46 → 1.30 | Code Helper (Renderer) 104 %, WindowServer 25 %, coreaudiod 16 % |
| `c4-r1-scroll-lokyr-140` | 07:34:21 | 15 | done | 1.20 → 1.28 | WindowServer 29 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 22 % |
| `c4-r1-scroll-lokyr-161` | 07:34:37 | 15 | done | 1.28 → 1.14 | Code Helper (Renderer) 103 %, WindowServer 25 %, MenuBarAgent 16 % |
| `c4-r1-scroll-lokyr-162` | 07:34:54 | 15 | done | 1.14 → 1.32 | WindowServer 26 %, Code Helper (Renderer) 23 %, MenuBarAgent 18 % |
| `c4-r1-scroll-lokyr-170` | 07:35:11 | 15 | done | 1.29 → 1.90 | Code Helper (Renderer) 41 %, WindowServer 32 %, MenuBarAgent 20 % |
| `c4-r1-scroll-lokyr-171` | 07:35:27 | 15 | done | 1.90 → 1.79 | WindowServer 26 %, Code Helper (Renderer) 25 %, MenuBarAgent 18 % |
| `c4-r1-scroll-lokyr-180` | 07:35:44 | 15 | done | 1.79 → 2.01 | WindowServer 30 %, MenuBarAgent 22 %, Code Helper (Renderer) 16 % |
| `c4-r1-scroll-lokyr-100` | 07:36:01 | 15 | done | 1.85 → 1.87 | WindowServer 29 %, netext 25 %, MenuBarAgent 20 % |
| `c4-r1-scroll-lokyr-110` | 07:36:17 | 14 | done | 1.87 → 1.75 | Code Helper (Renderer) 105 %, jetbrains-toolbox 43 %, netext 27 % |
| `c4-r1-scroll-lokyr-120` | 07:36:34 | 15 | done | 1.75 → 4.23 | WindowServer 27 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 21 % |
| `c4-r2-scroll-lokyr-130` | 07:36:51 | 15 | done | 3.89 → 3.40 | Code Helper (Renderer) 106 %, WindowServer 29 %, wdavdaemon_unprivileged 28 % |
| `c4-r2-scroll-lokyr-140` | 07:37:07 | 15 | done | 3.40 → 2.92 | jetbrains-toolbox 50 %, WindowServer 24 %, Code Helper (Renderer) 20 % |
| `c4-r2-scroll-lokyr-161` | 07:37:24 | 15 | done | 2.92 → 2.80 | WindowServer 28 %, MenuBarAgent 20 %, Code Helper (Renderer) 12 % |
| `c4-r2-scroll-lokyr-162` | 07:37:41 | 15 | done | 2.65 → 4.41 | duetexpertd 73 %, WindowServer 25 %, Code Helper (Renderer) 20 % |
| `c4-r2-scroll-lokyr-170` | 07:37:57 | 15 | done | 4.41 → 3.65 | BackgroundShortcutRunner 53 %, BiomeAgent 29 %, WindowServer 26 % |
| `c4-r2-scroll-lokyr-171` | 07:38:14 | 15 | done | 3.65 → 3.55 | Code Helper (Renderer) 80 %, WindowServer 26 %, MenuBarAgent 20 % |
| `c4-r2-scroll-lokyr-180` | 07:38:30 | 15 | done | 3.34 → 2.98 | WindowServer 27 %, MenuBarAgent 21 %, Code Helper (Renderer) 21 % |
| `c4-r2-scroll-lokyr-100` | 07:38:47 | 15 | done | 2.74 → 2.29 | WindowServer 27 %, BiomeAgent 19 %, coreaudiod 15 % |
| `c4-r2-scroll-lokyr-110` | 07:39:04 | 15 | done | 2.29 → 2.08 | WindowServer 25 %, Code Helper (Renderer) 24 %, netext 21 % |
| `c4-r2-scroll-lokyr-120` | 07:39:20 | 15 | done | 2.08 → 1.84 | WindowServer 28 %, MenuBarAgent 21 %, netext 20 % |
| `c5-r1-scroll-lokyr-140` | 07:39:37 | 15 | done | 1.77 → 1.97 | Code Helper (Renderer) 100 %, WindowServer 24 %, BiomeAgent 18 % |
| `c5-r1-scroll-lokyr-161` | 07:39:54 | 15 | done | 1.97 → 2.45 | WindowServer 27 %, Code Helper (Renderer) 25 %, BiomeAgent 19 % |
| `c5-r1-scroll-lokyr-162` | 07:40:10 | 14 | done | 2.45 → 1.98 | netext 26 %, WindowServer 13 % |
| `c5-r1-scroll-lokyr-170` | 07:40:27 | 14 | done | 2.14 → 2.12 | WindowServer 26 %, MenuBarAgent 14 %, netext 11 % |
| `c5-r1-scroll-lokyr-171` | 07:40:43 | 15 | done | 2.12 → 2.07 | WindowServer 22 %, Code Helper (Renderer) 18 %, MenuBarAgent 17 % |
| `c5-r1-scroll-lokyr-180` | 07:41:00 | 15 | done | 2.07 → 1.99 | Code Helper (Renderer) 37 %, WindowServer 29 %, netext 27 % |
| `c5-r1-scroll-lokyr-100` | 07:41:17 | 15 | done | 1.99 → 2.57 | Code Helper (Renderer) 83 %, WindowServer 28 %, netext 25 % |
| `c5-r1-scroll-lokyr-110` | 07:41:33 | 15 | done | 2.57 → 2.50 | netext 28 %, WindowServer 23 %, Code Helper (Renderer) 23 % |
| `c5-r1-scroll-lokyr-120` | 07:41:50 | 15 | done | 2.50 → 2.24 | Code Helper (Renderer) 89 %, WindowServer 27 %, MenuBarAgent 21 % |
| `c5-r1-scroll-lokyr-130` | 07:42:06 | 15 | done | 2.14 → 1.96 | WindowServer 26 %, MenuBarAgent 19 %, Code Helper (Renderer) 16 % |
| `c5-r2-scroll-lokyr-140` | 07:42:23 | 14 | done | 1.81 → 1.61 | WindowServer 22 %, MenuBarAgent 16 % |
| `c5-r2-scroll-lokyr-161` | 07:42:40 | 15 | done | 1.61 → 1.62 | WindowServer 30 %, MenuBarAgent 20 %, Code Helper (Renderer) 20 % |
| `c5-r2-scroll-lokyr-162` | 07:42:56 | 15 | done | 1.62 → 1.61 | WindowServer 26 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c5-r2-scroll-lokyr-170` | 07:43:13 | 15 | done | 1.56 → 1.52 | WindowServer 26 %, Code Helper (Renderer) 23 %, MenuBarAgent 20 % |
| `c5-r2-scroll-lokyr-171` | 07:43:30 | 15 | done | 1.52 → 1.33 | jetbrains-toolbox 46 %, WindowServer 25 %, netext 25 % |
| `c5-r2-scroll-lokyr-180` | 07:43:46 | 15 | done | 1.33 → 1.47 | netext 31 %, WindowServer 25 %, Code Helper (Renderer) 22 % |
| `c5-r2-scroll-lokyr-100` | 07:44:03 | 15 | done | 1.35 → 1.13 | netext 29 %, WindowServer 26 %, coreaudiod 15 % |
| `c5-r2-scroll-lokyr-110` | 07:44:20 | 15 | done | 1.13 → 1.03 | WindowServer 25 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 19 % |
| `c5-r2-scroll-lokyr-120` | 07:44:36 | 15 | done | 1.03 → 0.95 | WindowServer 25 %, MenuBarAgent 19 %, Code Helper (Renderer) 12 % |
| `c5-r2-scroll-lokyr-130` | 07:44:53 | 15 | done | 0.95 → 1.03 | WindowServer 32 %, MenuBarAgent 20 %, Code Helper (Renderer) 19 % |
| `c6-r1-scroll-lokyr-161` | 07:45:09 | 15 | done | 1.03 → 1.01 | Code Helper (Renderer) 67 %, WindowServer 25 %, MenuBarAgent 16 % |
| `c6-r1-scroll-lokyr-162` | 07:45:26 | 15 | done | 1.01 → 1.37 | WindowServer 26 %, Code Helper (Renderer) 25 %, BiomeAgent 21 % |
| `c6-r1-scroll-lokyr-170` | 07:45:43 | 15 | done | 1.34 → 1.29 | Code Helper (Renderer) 86 %, WindowServer 27 %, Vorssaint 22 % |
| `c6-r1-scroll-lokyr-171` | 07:45:59 | 15 | done | 1.34 → 1.55 | WindowServer 22 %, netext 17 %, MenuBarAgent 15 % |
| `c6-r1-scroll-lokyr-180` | 07:46:16 | 15 | done | 1.55 → 1.51 | Code Helper (Renderer) 89 %, netext 30 %, WindowServer 25 % |
| `c6-r1-scroll-lokyr-100` | 07:46:33 | 15 | done | 1.51 → 1.95 | netext 29 %, WindowServer 26 %, Code Helper (Renderer) 24 % |
| `c6-r1-scroll-lokyr-110` | 07:46:49 | 15 | done | 1.79 → 1.69 | Code Helper (Renderer) 28 %, WindowServer 26 %, netext 24 % |
| `c6-r1-scroll-lokyr-120` | 07:47:06 | 15 | done | 1.69 → 1.54 | WindowServer 26 %, netext 20 %, MenuBarAgent 16 % |
| `c6-r1-scroll-lokyr-130` | 07:47:22 | 15 | done | 1.54 → 1.63 | BiomeAgent 27 %, WindowServer 24 %, coreaudiod 15 % |
| `c6-r1-scroll-lokyr-140` | 07:47:39 | 15 | done | 1.66 → 1.44 | wdavdaemon_unprivileged 51 %, WindowServer 26 %, Code Helper (Renderer) 21 % |
| `c6-r2-scroll-lokyr-161` | 07:47:56 | 15 | done | 1.44 → 1.41 | WindowServer 28 %, MenuBarAgent 22 %, Code Helper (Renderer) 20 % |
| `c6-r2-scroll-lokyr-162` | 07:48:12 | 15 | done | 1.41 → 1.24 | Code Helper (Renderer) 71 %, WindowServer 27 %, MenuBarAgent 18 % |
| `c6-r2-scroll-lokyr-170` | 07:48:29 | 15 | done | 1.22 → 1.19 | WindowServer 25 %, Code Helper (Renderer) 23 %, BiomeAgent 18 % |
| `c6-r2-scroll-lokyr-171` | 07:48:46 | 15 | done | 1.73 → 1.69 | wdavdaemon_unprivileged 103 %, WindowServer 24 %, coreaudiod 15 % |
| `c6-r2-scroll-lokyr-180` | 07:49:02 | 15 | done | 1.69 → 1.39 | WindowServer 25 %, Code Helper (Renderer) 23 %, wdavdaemon_unprivileged 18 % |
| `c6-r2-scroll-lokyr-100` | 07:49:19 | 15 | done | 1.27 → 1.23 | WindowServer 27 %, MenuBarAgent 20 %, Code Helper (Renderer) 10 % |
| `c6-r2-scroll-lokyr-110` | 07:49:35 | 15 | done | 1.29 → 1.29 | WindowServer 27 %, Code Helper (Renderer) 25 %, BiomeAgent 20 % |
| `c6-r2-scroll-lokyr-120` | 07:49:52 | 15 | done | 1.29 → 1.31 | Code Helper (Renderer) 84 %, WindowServer 26 %, MenuBarAgent 20 % |
| `c6-r2-scroll-lokyr-130` | 07:50:09 | 15 | done | 1.31 → 1.47 | wdavdaemon_unprivileged 147 %, Code Helper (Renderer) 105 %, wdavdaemon 33 % |
| `c6-r2-scroll-lokyr-140` | 07:50:25 | 15 | done | 1.75 → 1.66 | wdavdaemon_unprivileged 68 %, WindowServer 26 %, Code Helper (Renderer) 25 % |
