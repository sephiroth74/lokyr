# ttybench session fixes-scroll-2026-12-11-0941

Measured from 2026-12-11 09:41 to 09:54 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 48 runs: 48 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| b-h0 | 1.8.0 (202612110742) |
| b-h1 | 1.8.0 (202612110742) |
| b-h2 | 1.8.0 (202612110742) |
| b-h3 | 1.8.0 (202612110742) |

## A/B: b-h3 against b-h0

Each metric's median of A, b-h0, and of B, b-h3, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), text plain | 50.41 | 50.51 | +0.09 (+0.2 %) | -0.86 … +0.86 | within the noise |
| scroll · The gap between two frames (ms), text wide | 50.45 | 50.52 | +0.08 (+0.1 %) | -0.79 … +1.05 | within the noise |
| scroll · A frame's time on the CPU (ms), text plain | 2.52 | 2.38 | -0.14 (-5.5 %) | -0.26 … -0.10 | better |
| scroll · A frame's time on the CPU (ms), text wide | 2.48 | 2.31 | -0.17 (-6.8 %) | -0.24 … -0.14 | better |

## scroll

### Frames a second that moved the text (frames/s), text plain

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| b-h1 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| b-h2 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| b-h3 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |

### Frames a second that moved the text (frames/s), text wide

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| b-h1 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| b-h2 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |
| b-h3 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 6 (6) | 20, 20, 20, 20, 20, 20 |

### The gap between two frames (ms), text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 50.41 | 50.00 … 51.05 | 64.93 | 50.03 ± 10.09 | 15.68 … 85.17 | 1194 (6) | 50.33, 50.17, 51.06, 50.27, 50.78, 50.31 |
| b-h1 | 50.77 | 50.17 … 51.28 | 65.24 | 50.01 ± 9.95 | 24.08 … 79.75 | 1194 (6) | 50.45, 50.96, 50.51, 50.69, 51.13, 50.62 |
| b-h2 | 50.64 | 49.80 … 51.35 | 63.85 | 49.99 ± 9.74 | 16.91 … 75.77 | 1194 (6) | 50.39, 50.83, 50.64, 50.97, 50.38, 50.35 |
| b-h3 | 50.51 | 49.71 … 51.12 | 64.12 | 49.97 ± 9.61 | 16.85 … 74.77 | 1194 (6) | 50.75, 50.55, 49.74, 50.22, 50.62, 50.58 |

### The gap between two frames (ms), text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 50.45 | 49.83 … 51.02 | 63.46 | 49.95 ± 9.54 | 25.42 … 76.72 | 1194 (6) | 50.51, 50.24, 50.15, 50.29, 50.89, 50.89 |
| b-h1 | 50.51 | 49.92 … 51.23 | 63.63 | 50.00 ± 9.47 | 14.88 … 76.81 | 1194 (6) | 50.86, 49.92, 50.51, 50.25, 50.69, 50.88 |
| b-h2 | 50.58 | 49.95 … 51.24 | 65.36 | 49.96 ± 10.15 | 15.47 … 82.56 | 1194 (6) | 50.38, 50.29, 50.51, 51.59, 50.57, 50.54 |
| b-h3 | 50.52 | 50.04 … 51.28 | 64.35 | 50.00 ± 9.67 | 21.24 … 78.77 | 1194 (6) | 50.57, 50.74, 51.07, 50.09, 50.57, 50.20 |

### A frame's time on the CPU (ms), text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 2.52 | 2.49 … 2.64 | 2.70 | 2.55 ± 0.10 | 2.48 … 2.76 | 6 (6) | 2.76, 2.48, 2.53, 2.52, 2.50, 2.53 |
| b-h1 | 2.44 | 2.33 … 2.46 | 2.46 | 2.41 ± 0.09 | 2.23 … 2.46 | 6 (6) | 2.42, 2.23, 2.46, 2.44, 2.45, 2.44 |
| b-h2 | 2.43 | 2.33 … 2.45 | 2.45 | 2.40 ± 0.07 | 2.28 … 2.45 | 6 (6) | 2.38, 2.28, 2.44, 2.43, 2.44, 2.45 |
| b-h3 | 2.38 | 2.37 … 2.41 | 2.42 | 2.39 ± 0.02 | 2.37 … 2.43 | 6 (6) | 2.37, 2.39, 2.43, 2.38, 2.38, 2.37 |

### A frame's time on the CPU (ms), text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| b-h0 | 2.48 | 2.45 … 2.56 | 2.58 | 2.50 ± 0.06 | 2.44 … 2.61 | 6 (6) | 2.61, 2.47, 2.51, 2.47, 2.44, 2.48 |
| b-h1 | 2.38 | 2.37 … 2.41 | 2.42 | 2.39 ± 0.02 | 2.36 … 2.42 | 6 (6) | 2.38, 2.39, 2.38, 2.40, 2.36, 2.42 |
| b-h2 | 2.38 | 2.24 … 2.41 | 2.42 | 2.35 ± 0.08 | 2.22 … 2.42 | 6 (6) | 2.22, 2.40, 2.41, 2.26, 2.42, 2.36 |
| b-h3 | 2.31 | 2.30 … 2.34 | 2.34 | 2.31 ± 0.02 | 2.30 … 2.34 | 6 (6) | 2.30, 2.33, 2.31, 2.31, 2.34, 2.31 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-b-h0` | 09:41:34 | 15 | done | 5.55 → 4.55 | WindowServer 31 %, MenuBarAgent 16 %, Microsoft Teams WebView Helper (Aperitif Renderer) 13 % |
| `c1-r1-scroll-b-h1` | 09:41:51 | 15 | done | 4.42 → 4.04 | netext 41 %, WindowServer 29 %, BiomeAgent 20 % |
| `c1-r1-scroll-b-h2` | 09:42:07 | 15 | done | 3.88 → 3.45 | WindowServer 32 %, wdavdaemon_unprivileged 20 %, BiomeAgent 18 % |
| `c1-r1-scroll-b-h3` | 09:42:24 | 15 | done | 3.45 → 3.13 | netext 37 %, WindowServer 33 %, MenuBarAgent 18 % |
| `c1-r2-scroll-b-h0` | 09:42:41 | 15 | done | 3.13 → 3.01 | BiomeAgent 32 %, WindowServer 30 %, wdavdaemon 17 % |
| `c1-r2-scroll-b-h1` | 09:42:57 | 15 | done | 3.01 → 2.94 | WindowServer 31 %, wdavdaemon_unprivileged 20 %, coreaudiod 18 % |
| `c1-r2-scroll-b-h2` | 09:43:14 | 15 | done | 2.94 → 2.82 | BiomeAgent 34 %, WindowServer 26 %, coreaudiod 15 % |
| `c1-r2-scroll-b-h3` | 09:43:31 | 15 | done | 2.82 → 2.87 | WindowServer 31 %, BiomeAgent 26 %, wdavdaemon_unprivileged 23 % |
| `c2-r1-scroll-b-h1` | 09:43:47 | 14 | done | 2.64 → 2.28 | wdavdaemon_enterprise 101 %, netext 38 %, WindowServer 30 % |
| `c2-r1-scroll-b-h2` | 09:44:04 | 14 | done | 2.28 → 2.06 | netext 52 %, WindowServer 26 %, wdavdaemon_unprivileged 18 % |
| `c2-r1-scroll-b-h3` | 09:44:20 | 15 | done | 2.06 → 1.95 | WindowServer 28 %, BiomeAgent 16 %, coreaudiod 16 % |
| `c2-r1-scroll-b-h0` | 09:44:37 | 15 | done | 1.88 → 3.03 | WindowServer 30 %, BiomeAgent 16 %, coreaudiod 16 % |
| `c2-r2-scroll-b-h1` | 09:44:53 | 14 | done | 3.03 → 2.79 | WindowServer 34 %, MenuBarAgent 17 %, Microsoft Teams WebView Helper (Aperitif Renderer) 11 % |
| `c2-r2-scroll-b-h2` | 09:45:10 | 15 | done | 2.79 → 2.60 | WindowServer 29 %, netext 24 %, wdavdaemon_unprivileged 20 % |
| `c2-r2-scroll-b-h3` | 09:45:27 | 15 | done | 2.56 → 2.48 | WindowServer 32 %, netext 25 %, wdavdaemon_unprivileged 18 % |
| `c2-r2-scroll-b-h0` | 09:45:43 | 15 | done | 2.36 → 1.99 | WindowServer 30 %, BiomeAgent 19 %, coreaudiod 16 % |
| `c3-r1-scroll-b-h2` | 09:46:00 | 15 | done | 1.99 → 1.83 | WindowServer 31 %, wdavdaemon_unprivileged 20 %, BiomeAgent 19 % |
| `c3-r1-scroll-b-h3` | 09:46:16 | 15 | done | 1.83 → 2.06 | netext 33 %, WindowServer 30 %, MenuBarAgent 15 % |
| `c3-r1-scroll-b-h0` | 09:46:33 | 15 | done | 1.90 → 1.92 | WindowServer 31 %, BiomeAgent 18 %, coreaudiod 17 % |
| `c3-r1-scroll-b-h1` | 09:46:50 | 15 | done | 1.92 → 1.72 | WindowServer 30 %, BiomeAgent 26 %, wdavdaemon_unprivileged 21 % |
| `c3-r2-scroll-b-h2` | 09:47:06 | 15 | done | 1.72 → 1.89 | WindowServer 32 %, MenuBarAgent 18 %, wdavdaemon_unprivileged 11 % |
| `c3-r2-scroll-b-h3` | 09:47:23 | 14 | done | 1.82 → 1.57 | netext 39 %, WindowServer 31 %, coreaudiod 15 % |
| `c3-r2-scroll-b-h0` | 09:47:39 | 15 | done | 1.57 → 1.91 | WindowServer 33 %, wdavdaemon_unprivileged 28 %, MenuBarAgent 16 % |
| `c3-r2-scroll-b-h1` | 09:47:56 | 14 | done | 1.91 → 1.85 | WindowServer 32 %, wdavdaemon_unprivileged 20 %, BiomeAgent 17 % |
| `c4-r1-scroll-b-h3` | 09:48:12 | 15 | done | 1.79 → 1.74 | WindowServer 28 %, wdavdaemon_unprivileged 22 %, BiomeAgent 18 % |
| `c4-r1-scroll-b-h0` | 09:48:29 | 14 | done | 1.60 → 1.63 | netext 38 %, WindowServer 30 %, BiomeAgent 18 % |
| `c4-r1-scroll-b-h1` | 09:48:46 | 15 | done | 1.63 → 1.35 | wdavdaemon_unprivileged 37 %, WindowServer 30 %, BiomeAgent 20 % |
| `c4-r1-scroll-b-h2` | 09:49:02 | 15 | done | 1.35 → 1.73 | WindowServer 32 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 13 % |
| `c4-r2-scroll-b-h3` | 09:49:19 | 15 | done | 1.67 → 1.60 | Microsoft Teams WebView Helper (Aperitif Renderer) 65 %, WindowServer 32 %, BiomeAgent 30 % |
| `c4-r2-scroll-b-h0` | 09:49:35 | 14 | done | 1.60 → 1.69 | studio 147 %, WindowServer 21 %, netext 17 % |
| `c4-r2-scroll-b-h1` | 09:49:52 | 15 | done | 1.69 → 1.81 | netext 36 %, WindowServer 28 %, wdavdaemon_unprivileged 18 % |
| `c4-r2-scroll-b-h2` | 09:50:09 | 15 | done | 1.75 → 1.65 | WindowServer 30 %, wdavdaemon_unprivileged 18 %, MenuBarAgent 17 % |
| `c5-r1-scroll-b-h0` | 09:50:25 | 15 | done | 1.65 → 1.73 | WindowServer 35 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 13 % |
| `c5-r1-scroll-b-h1` | 09:50:42 | 15 | done | 1.73 → 1.63 | WindowServer 33 %, launchd 27 %, coreaudiod 17 % |
| `c5-r1-scroll-b-h2` | 09:50:58 | 14 | done | 1.82 → 1.81 | WindowServer 18 %, BambuStudio 12 % |
| `c5-r1-scroll-b-h3` | 09:51:15 | 14 | done | 1.81 → 1.70 | WindowServer 22 % |
| `c5-r2-scroll-b-h0` | 09:51:31 | 15 | done | 1.70 → 1.91 | netext 45 %, WindowServer 30 %, wdavdaemon_unprivileged 21 % |
| `c5-r2-scroll-b-h1` | 09:51:48 | 14 | done | 1.75 → 1.71 | WindowServer 31 %, netext 21 %, wdavdaemon_unprivileged 19 % |
| `c5-r2-scroll-b-h2` | 09:52:05 | 15 | done | 1.81 → 2.11 | WindowServer 34 %, wdavdaemon_unprivileged 19 %, BiomeAgent 17 % |
| `c5-r2-scroll-b-h3` | 09:52:21 | 14 | done | 2.11 → 1.94 | WindowServer 30 %, BiomeAgent 19 %, wdavdaemon_unprivileged 19 % |
| `c6-r1-scroll-b-h1` | 09:52:38 | 15 | done | 1.94 → 1.95 | WindowServer 33 %, wdavdaemon_unprivileged 19 %, MenuBarAgent 16 % |
| `c6-r1-scroll-b-h2` | 09:52:54 | 15 | done | 1.87 → 1.99 | netext 44 %, WindowServer 33 %, MenuBarAgent 15 % |
| `c6-r1-scroll-b-h3` | 09:53:11 | 15 | done | 1.99 → 1.61 | WindowServer 29 %, wdavdaemon_enterprise 18 %, coreaudiod 15 % |
| `c6-r1-scroll-b-h0` | 09:53:27 | 15 | done | 1.61 → 1.84 | WindowServer 29 %, MenuBarAgent 18 %, wdavdaemon_unprivileged 16 % |
| `c6-r2-scroll-b-h1` | 09:53:44 | 15 | done | 1.85 → 1.65 | WindowServer 32 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 16 % |
| `c6-r2-scroll-b-h2` | 09:54:01 | 15 | done | 1.65 → 1.50 | netext 38 %, WindowServer 31 %, Vorssaint 18 % |
| `c6-r2-scroll-b-h3` | 09:54:17 | 14 | done | 1.50 → 1.38 | WindowServer 27 %, BiomeAgent 19 %, coreaudiod 19 % |
| `c6-r2-scroll-b-h0` | 09:54:34 | 15 | done | 1.35 → 1.37 | Microsoft Teams WebView Helper (Aperitif Renderer) 123 %, WindowServer 33 %, wdavdaemon_unprivileged 18 % |
