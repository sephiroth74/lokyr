# ttybench session ab-5-scroll

Measured from 2026-12-29 00:20 to 09:09 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped; 9 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612201005) |
| lokyr-b | 1.9.1 (202612281812) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s), amplitude 200.0, by pixels, rate 120.0, text plain | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 60.74 | 60.69 | -0.05 (-0.1 %) | -0.25 … +0.15 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text plain | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s), by lines, rate 20.0, text wide | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 46.83 | 47.03 | +0.20 (+0.4 %) | -2.83 … +3.05 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 16.43 | 16.48 | +0.05 (+0.3 %) | -0.03 … +0.12 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text plain | 49.03 | 50.03 | +1.00 (+2.0 %) | -0.68 … +2.54 | within the noise |
| scroll · The gap between two frames (ms), by lines, rate 20.0, text wide | 50.08 | 49.80 | -0.28 (-0.6 %) | -2.71 … +1.62 | within the noise |
| scroll · A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain | 3.73 | 3.75 | +0.03 (+0.7 %) | -0.06 … +0.08 | within the noise |
| scroll · A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain | 1.98 | 1.99 | +0.01 (+0.6 %) | -0.07 … +0.10 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text plain | 2.66 | 2.64 | -0.02 (-0.6 %) | -0.16 … +0.05 | within the noise |
| scroll · A frame's time on the CPU (ms), by lines, rate 20.0, text wide | 2.51 | 2.60 | +0.09 (+3.4 %) | -0.10 … +0.10 | within the noise |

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
| lokyr-a | 60.74 | 60.60 … 60.79 | 60.79 | 60.72 ± 0.09 | 60.60 … 60.79 | 4 (4) | 60.60, 60.69, 60.79, 60.79 |
| lokyr-b | 60.69 | 60.50 … 60.79 | 60.79 | 60.67 ± 0.15 | 60.50 … 60.79 | 4 (4) | 60.50, 60.79, 60.60, 60.79 |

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
| lokyr-a | 46.83 | 45.48 … 48.89 | 137.90 | 62.50 ± 34.84 | 16.18 … 162.52 | 636 (4) | 47.35, 46.34, 45.89, 47.51 |
| lokyr-b | 47.03 | 44.73 … 49.36 | 134.48 | 62.53 ± 34.63 | 24.82 … 158.05 | 636 (4) | 45.86, 47.75, 46.73, 47.58 |

### The gap between two frames (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.43 | 16.39 … 16.48 | 18.94 | 16.46 ± 2.19 | 4.71 … 35.03 | 2445 (4) | 16.42, 16.42, 16.48, 16.44 |
| lokyr-b | 16.48 | 16.43 … 16.54 | 18.61 | 16.46 ± 2.10 | 4.14 … 37.20 | 2443 (4) | 16.46, 16.49, 16.51, 16.46 |

### The gap between two frames (ms), by lines, rate 20.0, text plain

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.03 | 47.93 … 50.14 | 61.74 | 49.95 ± 7.94 | 24.77 … 69.34 | 796 (4) | 48.30, 49.47, 48.15, 50.15 |
| lokyr-b | 50.03 | 48.65 … 51.04 | 61.90 | 49.99 ± 8.21 | 25.05 … 71.98 | 796 (4) | 48.25, 50.97, 50.15, 50.77 |

### The gap between two frames (ms), by lines, rate 20.0, text wide

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 50.08 | 48.56 … 52.29 | 61.88 | 49.96 ± 7.98 | 29.45 … 71.79 | 796 (4) | 53.04, 48.37, 49.11, 50.12 |
| lokyr-b | 49.80 | 47.95 … 50.85 | 62.44 | 49.96 ± 8.33 | 16.67 … 80.46 | 796 (4) | 49.95, 49.76, 50.85, 47.61 |

### A frame's time on the CPU (ms), amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 3.73 | 3.67 … 3.81 | 3.80 | 3.73 ± 0.06 | 3.67 … 3.81 | 4 (4) | 3.74, 3.67, 3.71, 3.81 |
| lokyr-b | 3.75 | 3.71 … 3.77 | 3.77 | 3.75 ± 0.03 | 3.71 … 3.77 | 4 (4) | 3.75, 3.71, 3.77, 3.76 |

### A frame's time on the CPU (ms), of `smooth-scroll`, amplitude 200.0, by pixels, rate 120.0, text plain

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 1.98 | 1.89 … 2.04 | 2.03 | 1.97 ± 0.06 | 1.89 … 2.04 | 4 (4) | 1.98, 1.98, 2.04, 1.89 |
| lokyr-b | 1.99 | 1.92 … 2.00 | 2.00 | 1.97 ± 0.04 | 1.92 … 2.00 | 4 (4) | 1.99, 1.99, 2.00, 1.92 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text plain

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.66 | 2.59 … 2.69 | 2.69 | 2.65 ± 0.04 | 2.59 … 2.69 | 4 (4) | 2.69, 2.59, 2.66, 2.65 |
| lokyr-b | 2.64 | 2.49 … 2.68 | 2.68 | 2.61 ± 0.08 | 2.49 … 2.68 | 4 (4) | 2.64, 2.49, 2.68, 2.64 |

### A frame's time on the CPU (ms), by lines, rate 20.0, text wide

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text wide.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.51 | 2.51 … 2.69 | 2.66 | 2.56 ± 0.09 | 2.51 … 2.69 | 4 (4) | 2.51, 2.51, 2.52, 2.69 |
| lokyr-b | 2.60 | 2.43 … 2.61 | 2.61 | 2.56 ± 0.09 | 2.43 … 2.61 | 4 (4) | 2.61, 2.43, 2.59, 2.61 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 00:20:45 | 15 | done | 21 s | 1.99 → 1.92 | a security agent 26 %, WindowServer 23 %, Code Helper (Renderer) 21 % |  |
| `c1-r1-scroll-lokyr-b` | 00:21:29 | 15 | done | 21 s | 1.91 → 1.84 | WindowServer 23 %, Code Helper (Renderer) 22 %, a security agent 17 % |  |
| `c1-r2-scroll-lokyr-a` | 00:22:55 | 15 | done | 1 min 4 s | 1.31 → 1.53 | Code Helper (Renderer) 84 %, WindowServer 41 %, a security agent 19 % |  |
| `c1-r2-scroll-lokyr-b` | 00:23:38 | 15 | done | 21 s | 1.54 → 2.61 | WindowServer 34 %, Code Helper (Renderer) 23 %, Code Helper (Plugin) 17 % |  |
| `c1-r3-scroll-lokyr-a` | 00:24:43 | 15 | done | 42 s | 2.05 → 2.16 | WindowServer 22 %, Code Helper (Renderer) 18 %, launchd 16 % |  |
| `c1-r3-scroll-lokyr-b` | 00:25:27 | 15 | done | 21 s | 1.81 → 1.78 | WindowServer 24 %, Code Helper (Renderer) 16 % |  |
| `c1-r4-scroll-lokyr-a` | 00:26:21 | 15 | disturbed, run again | 32 s | 1.55 → 1.49 | Google Chrome Helper (Aperitif Renderer) 43 %, WindowServer 24 %, Code Helper (Renderer) 22 % | Google Chrome Helper (Aperitif Renderer) 46 % for 4 s |
| `c1-r4-scroll-lokyr-a` | 00:27:04 | 15 | done | 21 s | 1.41 → 1.62 | WindowServer 26 %, Code Helper (Renderer) 20 %, a security agent 18 % |  |
| `c1-r4-scroll-lokyr-b` | 00:27:48 | 15 | disturbed, run again | 21 s | 1.61 → 1.92 | Code Helper (Renderer) 65 %, WindowServer 30 % | a security agent 38 % for 4 s, duetexpertd 82 % for 4 s |
| `c1-r4-scroll-lokyr-b` | 00:28:32 | 15 | done | 21 s | 2.02 → 1.79 | WindowServer 24 %, Code Helper (Renderer) 20 %, BiomeAgent 16 % |  |
| `c2-r1-scroll-lokyr-b` | 08:24:05 | 15 | disturbed, run again | 0 s | 2.50 → 3.09 | knowledgeconstructiond 69 %, Code Helper (Renderer) 66 %, WindowServer 26 % | knowledgeconstructiond 68 % for 12 s, contactsd 51 % for 8 s |
| `c2-r1-scroll-lokyr-b` | 08:31:44 | 15 | disturbed, run again | 7 min 16 s | 1.87 → 1.73 | Code Helper (Renderer) 70 %, WindowServer 24 %, signpost_reporter 16 % | signpost_reporter 37 % for 4 s |
| `c2-r1-scroll-lokyr-b` | 08:32:29 | 15 | done | 21 s | 1.60 → 1.39 | Code Helper (Renderer) 24 %, WindowServer 22 %, BiomeAgent 17 % |  |
| `c2-r1-scroll-lokyr-a` | 08:35:09 | 16 | disturbed, run again | 2 min 18 s | 1.62 → 1.55 | WindowServer 24 %, Code Helper (Renderer) 22 %, BiomeAgent 16 % | duetexpertd 58 % for 6 s |
| `c2-r1-scroll-lokyr-a` | 08:37:19 | 15 | done | 1 min 46 s | 2.25 → 2.19 | Code Helper (Renderer) 54 %, WindowServer 24 %, a security agent 18 % |  |
| `c2-r2-scroll-lokyr-b` | 08:38:14 | 15 | disturbed, run again | 32 s | 1.69 → 2.36 | WindowServer 36 %, BiomeAgent 27 %, Code Helper (Renderer) 21 % | Google Chrome Helper (Aperitif Renderer) 39 % for 4 s |
| `c2-r2-scroll-lokyr-b` | 08:38:58 | 15 | disturbed, run again | 21 s | 1.96 → 1.97 | signpost_reporter 73 %, WindowServer 41 %, Code Helper (Renderer) 21 % | signpost_reporter 66 % for 14 s |
| `c2-r2-scroll-lokyr-b` | 08:42:10 | 15 | done | 2 min 50 s | 1.67 → 1.60 | WindowServer 39 %, Code Helper (Renderer) 25 %, BiomeAgent 17 % |  |
| `c2-r2-scroll-lokyr-a` | 08:43:16 | 16 | done | 43 s | 1.67 → 1.60 | Code Helper (Renderer) 83 %, WindowServer 36 %, a security agent 18 % |  |
| `c2-r3-scroll-lokyr-b` | 08:45:57 | 16 | done | 2 min 18 s | 1.41 → 1.36 | WindowServer 28 %, BiomeAgent 14 %, MenuBarAgent 11 % |  |
| `c2-r3-scroll-lokyr-a` | 08:47:15 | 16 | done | 53 s | 1.30 → 1.24 | Code Helper (Renderer) 82 %, a security agent 38 %, WindowServer 25 % |  |
| `c2-r4-scroll-lokyr-b` | 08:48:00 | 16 | done | 21 s | 1.41 → 1.53 | a security agent 23 %, WindowServer 23 %, Code Helper (Renderer) 14 % |  |
| `c2-r4-scroll-lokyr-a` | 08:49:17 | 16 | disturbed, run again | 53 s | 1.45 → 1.41 | Code Helper (Renderer) 65 %, WindowServer 25 % | duetexpertd 81 % for 4 s |
| `c2-r4-scroll-lokyr-a` | 08:50:33 | 15 | done | 53 s | 1.35 → 1.83 | WindowServer 25 %, Code Helper (Renderer) 22 %, a security agent 16 % |  |
| `c3-r1-scroll-lokyr-a` | 08:52:31 | 15 | done | 1 min 36 s | 2.14 → 2.25 | WindowServer 25 %, Code Helper (Renderer) 12 %, MenuBarAgent 12 % |  |
| `c3-r1-scroll-lokyr-b` | 08:54:30 | 15 | done | 1 min 36 s | 1.49 → 1.45 | Code Helper (Renderer) 92 %, WindowServer 22 %, BiomeAgent 16 % |  |
| `c3-r2-scroll-lokyr-a` | 08:55:35 | 15 | done | 43 s | 1.41 → 1.31 | Code Helper (Renderer) 70 %, WindowServer 34 %, BiomeAgent 28 % |  |
| `c3-r2-scroll-lokyr-b` | 08:56:30 | 15 | done | 32 s | 1.07 → 1.60 | WindowServer 38 %, Code Helper (Renderer) 20 %, a security agent 20 % |  |
| `c3-r3-scroll-lokyr-a` | 08:57:56 | 16 | disturbed, run again | 1 min 4 s | 1.36 → 1.87 | contactsd 32 %, WindowServer 24 %, Code Helper (Renderer) 21 % | duetexpertd 63 % for 6 s |
| `c3-r3-scroll-lokyr-a` | 08:58:41 | 15 | done | 21 s | 2.36 → 2.07 | WindowServer 22 %, Code Helper (Renderer) 15 % |  |
| `c3-r3-scroll-lokyr-b` | 08:59:24 | 15 | done | 21 s | 1.96 → 1.66 | Code Helper (Renderer) 77 %, WindowServer 28 %, a security agent 12 % |  |
| `c3-r4-scroll-lokyr-a` | 09:02:37 | 15 | done | 2 min 50 s | 1.63 → 1.81 | WindowServer 26 %, Code Helper (Renderer) 15 %, MenuBarAgent 10 % |  |
| `c3-r4-scroll-lokyr-b` | 09:03:42 | 17 | done | 43 s | 1.31 → 1.76 | WindowServer 25 %, Code Helper (Renderer) 20 %, BiomeAgent 18 % |  |
| `c4-r1-scroll-lokyr-b` | 09:04:28 | 15 | done | 21 s | 1.59 → 1.93 | Code Helper (Renderer) 72 %, WindowServer 21 %, coreaudiod 16 % |  |
| `c4-r1-scroll-lokyr-a` | 09:05:12 | 15 | done | 21 s | 1.82 → 2.59 | WindowServer 25 %, Code Helper (Renderer) 22 %, launchd 15 % |  |
| `c4-r2-scroll-lokyr-b` | 09:06:06 | 17 | done | 32 s | 2.24 → 2.05 | Code Helper (Renderer) 75 %, WindowServer 36 %, BiomeAgent 16 % |  |
| `c4-r2-scroll-lokyr-a` | 09:06:30 | 15 | done | 0 s | 1.89 → 1.93 | a security agent 101 %, Code Helper (Renderer) 84 %, WindowServer 35 % |  |
| `c4-r3-scroll-lokyr-b` | 09:07:25 | 15 | done | 32 s | 1.96 → 1.67 | WindowServer 24 %, Code Helper (Renderer) 19 %, BiomeAgent 14 % |  |
| `c4-r3-scroll-lokyr-a` | 09:08:29 | 16 | done | 43 s | 1.55 → 1.51 | Code Helper (Renderer) 50 %, WindowServer 23 %, backgroundtaskmanagementd 14 % |  |
| `c4-r4-scroll-lokyr-b` | 09:08:53 | 15 | done | 0 s | 1.43 → 1.18 | WindowServer 22 %, Code Helper (Renderer) 13 % |  |
| `c4-r4-scroll-lokyr-a` | 09:09:16 | 15 | done | 0 s | 1.16 → 1.05 | WindowServer 27 %, Code Helper (Renderer) 25 %, BiomeAgent 16 % |  |
