# ttybench session ab-5-scroll-2026-11-29-2113

Measured from 2026-11-29 21:13 to 21:17 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| scroll · Frames a second that moved the text (frames/s) | 15.87 | 15.87 | +0.00 (+0.0 %) | +0.00 … +0.00 | within the noise |
| scroll · Frames a second that moved the text (frames/s), of `smooth-scroll` | 60.74 | 60.69 | -0.05 (-0.1 %) | -0.15 … +0.10 | within the noise |
| scroll · The gap between two frames (ms) | 46.69 | 47.69 | +1.00 (+2.1 %) | -2.09 … +3.15 | within the noise |
| scroll · The gap between two frames (ms), of `smooth-scroll` | 16.49 | 16.47 | -0.02 (-0.1 %) | -0.10 … +0.05 | within the noise |

## scroll

### Frames a second that moved the text (frames/s)

`frames_per_s`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 15.87 | 15.87 … 15.87 | 15.87 | 15.87 ± 0.00 | 15.87 … 15.87 | 4 (4) | 15.87, 15.87, 15.87, 15.87 |
| lokyr-b | 15.87 | 15.87 … 15.87 | 15.87 | 15.87 ± 0.00 | 15.87 … 15.87 | 4 (4) | 15.87, 15.87, 15.87, 15.87 |

### Frames a second that moved the text (frames/s), of `smooth-scroll`

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.74 | 60.60 … 60.79 | 60.79 | 60.72 ± 0.09 | 60.60 … 60.79 | 4 (4) | 60.69, 60.79, 60.79, 60.60 |
| lokyr-b | 60.69 | 60.60 … 60.69 | 60.69 | 60.67 ± 0.05 | 60.60 … 60.69 | 4 (4) | 60.69, 60.69, 60.69, 60.60 |

### The gap between two frames (ms)

`frame_gap_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 46.69 | 45.59 … 49.04 | 137.22 | 62.49 ± 34.70 | 23.65 … 155.96 | 636 (4) | 46.46, 47.04, 47.73, 46.50 |
| lokyr-b | 47.69 | 45.43 … 49.69 | 136.40 | 62.51 ± 34.60 | 16.69 … 156.23 | 636 (4) | 48.12, 47.48, 48.76, 47.18 |

### The gap between two frames (ms), of `smooth-scroll`

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 16.49 | 16.43 … 16.54 | 18.55 | 16.47 ± 2.07 | 6.38 … 34.16 | 2445 (4) | 16.52, 16.49, 16.45, 16.48 |
| lokyr-b | 16.47 | 16.41 … 16.51 | 19.43 | 16.47 ± 2.61 | 5.01 … 41.42 | 2443 (4) | 16.43, 16.46, 16.47, 16.48 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr-a` | 21:13:28 | 15 | done | 3.26 → 3.03 | Code Helper (Renderer) 26 %, WindowServer 23 %, wdavdaemon_unprivileged 17 % |
| `c1-r1-scroll-lokyr-b` | 21:13:45 | 15 | done | 2.87 → 2.61 | Code Helper (Renderer) 22 %, WindowServer 22 %, wdavdaemon_unprivileged 22 % |
| `c1-r2-scroll-lokyr-a` | 21:14:02 | 15 | done | 2.61 → 2.40 | WindowServer 42 %, Code Helper (Renderer) 25 %, MenuBarAgent 19 % |
| `c1-r2-scroll-lokyr-b` | 21:14:18 | 15 | done | 2.29 → 2.38 | WindowServer 42 %, Code Helper (Renderer) 25 %, BiomeAgent 20 % |
| `c2-r1-scroll-lokyr-b` | 21:14:35 | 15 | done | 2.19 → 1.93 | Code Helper (Renderer) 79 %, WindowServer 24 %, wdavdaemon_unprivileged 18 % |
| `c2-r1-scroll-lokyr-a` | 21:14:52 | 15 | done | 1.93 → 2.04 | Code Helper (Renderer) 26 %, WindowServer 22 %, BiomeAgent 18 % |
| `c2-r2-scroll-lokyr-b` | 21:15:09 | 15 | done | 1.95 → 2.62 | Google Chrome Helper (Aperitif Renderer) 43 %, WindowServer 42 %, Code Helper (Renderer) 26 % |
| `c2-r2-scroll-lokyr-a` | 21:15:26 | 15 | done | 2.62 → 2.49 | WindowServer 36 %, Code Helper (Renderer) 27 %, BiomeAgent 21 % |
| `c3-r1-scroll-lokyr-a` | 21:15:43 | 15 | done | 2.49 → 2.67 | Code Helper (Renderer) 25 %, WindowServer 22 %, wdavdaemon_unprivileged 19 % |
| `c3-r1-scroll-lokyr-b` | 21:16:00 | 15 | done | 2.54 → 2.34 | Code Helper (Renderer) 98 %, WindowServer 20 %, wdavdaemon_unprivileged 18 % |
| `c3-r2-scroll-lokyr-a` | 21:16:17 | 15 | done | 2.34 → 2.27 | WindowServer 36 %, BiomeAgent 28 %, Code Helper (Renderer) 26 % |
| `c3-r2-scroll-lokyr-b` | 21:16:34 | 15 | done | 2.27 → 2.42 | Google Chrome Helper (Aperitif Renderer) 43 %, WindowServer 35 %, wdavdaemon_unprivileged 25 % |
| `c4-r1-scroll-lokyr-b` | 21:16:51 | 15 | done | 2.47 → 2.49 | WindowServer 24 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 22 % |
| `c4-r1-scroll-lokyr-a` | 21:17:08 | 15 | done | 2.49 → 2.46 | WindowServer 21 %, Code Helper (Renderer) 19 %, MenuBarAgent 18 % |
| `c4-r2-scroll-lokyr-b` | 21:17:25 | 15 | done | 2.35 → 2.76 | Code Helper (Renderer) 98 %, WindowServer 37 %, BiomeAgent 30 % |
| `c4-r2-scroll-lokyr-a` | 21:17:42 | 15 | done | 2.76 → 2.59 | WindowServer 43 %, Code Helper (Renderer) 24 %, MenuBarAgent 20 % |
