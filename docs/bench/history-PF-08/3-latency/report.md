# ttybench session 3-latency

Measured from 2026-12-11 00:11 to 00:25 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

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
| latency · A key to its echo (ms) | 20.93 | 11.96 | -8.97 (-42.9 %) | -9.86 … -8.07 | better |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 20.93 | 20.10 … 21.70 | 32.54 | 21.41 ± 6.32 | 8.10 … 44.04 | 800 (8) | 21.30, 20.58, 21.92, 21.13, 20.55, 20.45, 21.48, 19.90 |
| lokyr-140 | 11.78 | 11.66 … 11.88 | 23.85 | 12.72 ± 4.28 | 5.50 … 56.04 | 800 (8) | 11.78, 11.90, 11.71, 11.77, 11.81, 11.93, 11.68, 11.66 |
| lokyr-161 | 11.80 | 11.64 … 11.94 | 23.54 | 12.58 ± 3.82 | 6.29 … 40.74 | 800 (8) | 11.78, 11.88, 11.92, 11.69, 11.68, 12.07, 11.73, 11.45 |
| lokyr-180 | 11.96 | 11.86 … 12.08 | 23.52 | 12.80 ± 3.94 | 5.10 … 31.14 | 800 (8) | 11.87, 11.74, 11.95, 12.06, 12.09, 11.95, 12.10, 11.89 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |
| lokyr-140 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |
| lokyr-161 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |
| lokyr-180 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-latency-lokyr-100` | 00:11:52 | 23 | done | 3.09 → 2.79 | netext 28 %, WindowServer 25 %, MenuBarAgent 18 % |
| `c1-r1-latency-lokyr-140` | 00:12:16 | 23 | done | 2.89 → 2.28 | Code Helper (Renderer) 45 %, WindowServer 25 %, MenuBarAgent 16 % |
| `c1-r1-latency-lokyr-161` | 00:12:41 | 22 | done | 2.34 → 2.01 | WindowServer 26 %, wdavdaemon_enterprise 16 %, BiomeAgent 16 % |
| `c1-r1-latency-lokyr-180` | 00:13:05 | 23 | done | 1.85 → 1.83 | Google Chrome Helper (Aperitif Renderer) 42 %, WindowServer 28 %, MenuBarAgent 18 % |
| `c2-r1-latency-lokyr-140` | 00:13:30 | 24 | done | 1.83 → 1.80 | netext 29 %, WindowServer 28 %, Code Helper (Renderer) 22 % |
| `c2-r1-latency-lokyr-161` | 00:13:56 | 23 | done | 1.89 → 1.59 | WindowServer 28 %, Code Helper (Renderer) 19 %, MenuBarAgent 19 % |
| `c2-r1-latency-lokyr-180` | 00:14:21 | 23 | done | 1.54 → 1.39 | Code Helper (Renderer) 96 %, Google Chrome Helper (Aperitif Renderer) 67 %, netext 34 % |
| `c2-r1-latency-lokyr-100` | 00:14:46 | 23 | done | 1.39 → 1.81 | WindowServer 26 %, MenuBarAgent 14 % |
| `c3-r1-latency-lokyr-161` | 00:15:11 | 23 | done | 1.91 → 1.66 | WindowServer 27 %, wdavdaemon_enterprise 21 %, MenuBarAgent 20 % |
| `c3-r1-latency-lokyr-180` | 00:15:36 | 23 | done | 1.66 → 1.70 | WindowServer 26 %, Code Helper (Renderer) 24 %, MenuBarAgent 15 % |
| `c3-r1-latency-lokyr-100` | 00:16:00 | 23 | done | 1.70 → 1.57 | WindowServer 26 %, Code Helper (Renderer) 26 %, BiomeAgent 19 % |
| `c3-r1-latency-lokyr-140` | 00:16:25 | 23 | done | 1.57 → 1.29 | WindowServer 26 %, netext 16 %, MenuBarAgent 15 % |
| `c4-r1-latency-lokyr-180` | 00:16:49 | 23 | done | 1.29 → 8.34 | Code Helper (Renderer) 106 %, wdavdaemon_unprivileged 68 %, WindowServer 27 % |
| `c4-r1-latency-lokyr-100` | 00:17:14 | 24 | done | 8.34 → 5.83 | wdavdaemon_unprivileged 58 %, netext 28 %, WindowServer 27 % |
| `c4-r1-latency-lokyr-140` | 00:17:40 | 23 | done | 5.83 → 4.13 | WindowServer 24 %, MenuBarAgent 15 %, jetbrains-toolbox 14 % |
| `c4-r1-latency-lokyr-161` | 00:18:05 | 23 | done | 4.13 → 3.17 | WindowServer 27 %, Code Helper (Renderer) 26 %, netext 21 % |
| `c5-r1-latency-lokyr-100` | 00:18:30 | 23 | done | 3.17 → 2.76 | netext 30 %, WindowServer 27 %, Code Helper (Renderer) 24 % |
| `c5-r1-latency-lokyr-140` | 00:18:55 | 23 | done | 2.76 → 2.49 | Code Helper (Renderer) 97 %, netext 28 %, WindowServer 27 % |
| `c5-r1-latency-lokyr-161` | 00:19:20 | 23 | done | 2.45 → 4.39 | WindowServer 28 %, Code Helper (Renderer) 24 %, BiomeAgent 18 % |
| `c5-r1-latency-lokyr-180` | 00:19:45 | 23 | done | 4.39 → 3.43 | Code Helper (Renderer) 51 %, WindowServer 29 %, MenuBarAgent 19 % |
| `c6-r1-latency-lokyr-140` | 00:20:10 | 23 | done | 3.87 → 3.28 | wdavdaemon_unprivileged 75 %, WindowServer 27 %, MenuBarAgent 19 % |
| `c6-r1-latency-lokyr-161` | 00:20:34 | 23 | done | 3.18 → 2.93 | siriactionsd 90 %, wdavdaemon_unprivileged 53 %, WindowServer 28 % |
| `c6-r1-latency-lokyr-180` | 00:20:59 | 22 | done | 2.78 → 2.48 | WindowServer 29 %, Code Helper (Renderer) 20 %, MenuBarAgent 19 % |
| `c6-r1-latency-lokyr-100` | 00:21:23 | 22 | done | 2.48 → 2.67 | Code Helper (Renderer) 95 %, WindowServer 27 %, wdavdaemon_unprivileged 18 % |
| `c7-r1-latency-lokyr-161` | 00:21:48 | 22 | done | 2.67 → 2.12 | WindowServer 24 %, BiomeAgent 18 %, MenuBarAgent 15 % |
| `c7-r1-latency-lokyr-180` | 00:22:12 | 22 | done | 2.12 → 1.81 | Code Helper (Renderer) 25 %, WindowServer 18 %, wdavdaemon_enterprise 13 % |
| `c7-r1-latency-lokyr-100` | 00:22:37 | 23 | done | 1.81 → 1.73 | WindowServer 27 %, MenuBarAgent 21 %, Code Helper (Renderer) 12 % |
| `c7-r1-latency-lokyr-140` | 00:23:01 | 24 | done | 1.73 → 1.96 | netext 30 %, WindowServer 24 %, Code Helper (Renderer) 24 % |
| `c8-r1-latency-lokyr-180` | 00:23:27 | 22 | done | 1.96 → 1.82 | netext 31 %, WindowServer 23 %, MenuBarAgent 14 % |
| `c8-r1-latency-lokyr-100` | 00:23:52 | 23 | done | 2.24 → 2.55 | wdavdaemon_enterprise 32 %, WindowServer 23 %, Code Helper (Renderer) 18 % |
| `c8-r1-latency-lokyr-140` | 00:24:17 | 23 | done | 2.55 → 2.27 | WindowServer 25 %, netext 20 %, BiomeAgent 18 % |
| `c8-r1-latency-lokyr-161` | 00:24:42 | 23 | done | 2.33 → 1.94 | wdavdaemon_enterprise 39 %, netext 29 %, WindowServer 24 % |
