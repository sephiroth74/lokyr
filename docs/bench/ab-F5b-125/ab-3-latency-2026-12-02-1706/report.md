# ttybench session ab-3-latency-2026-12-02-1706

Measured from 2026-12-02 17:06 to 17:12 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.2 (202612010909) |
| lokyr-b | 1.6.2 (202612021602) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 12.31 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 12.30 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 29.91 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 29.85 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 12.31 | 12.30 | -0.01 (-0.1 %) | -0.32 … +0.24 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.31 | 12.08 … 12.53 | 23.93 | 13.47 ± 4.75 | 4.91 … 78.35 | 800 (8) | 12.08, 12.38, 12.37, 12.19, 12.24, 12.71, 12.52, 12.04 |
| lokyr-b | 12.30 | 12.11 … 12.40 | 24.73 | 13.42 ± 4.38 | 6.20 … 35.37 | 800 (8) | 12.27, 12.20, 12.38, 12.17, 12.38, 12.23, 12.47, 12.08 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-latency-lokyr-a` | 17:06:17 | 23 | done | 2.35 → 4.23 | Code Helper (Renderer) 96 %, wdavdaemon_unprivileged 25 %, WindowServer 24 % |
| `c1-r1-latency-lokyr-b` | 17:06:42 | 23 | done | 4.23 → 3.47 | WindowServer 28 %, Code Helper (Renderer) 26 %, BiomeAgent 20 % |
| `c2-r1-latency-lokyr-b` | 17:07:06 | 23 | done | 3.47 → 3.40 | Code Helper (Renderer) 53 %, WindowServer 29 %, netext 24 % |
| `c2-r1-latency-lokyr-a` | 17:07:31 | 23 | done | 3.40 → 2.80 | Storage 45 %, WindowServer 28 %, Code Helper (Renderer) 25 % |
| `c3-r1-latency-lokyr-a` | 17:07:56 | 24 | done | 2.80 → 2.47 | Code Helper (Renderer) 104 %, WindowServer 31 %, BiomeAgent 20 % |
| `c3-r1-latency-lokyr-b` | 17:08:22 | 23 | done | 2.47 → 2.21 | WindowServer 28 %, MenuBarAgent 20 %, Code Helper (Renderer) 14 % |
| `c4-r1-latency-lokyr-b` | 17:08:46 | 23 | done | 2.21 → 1.95 | Code Helper (Renderer) 104 %, WindowServer 30 %, wdavdaemon_unprivileged 18 % |
| `c4-r1-latency-lokyr-a` | 17:09:11 | 23 | done | 1.95 → 1.93 | WindowServer 27 %, BiomeAgent 15 %, MenuBarAgent 14 % |
| `c5-r1-latency-lokyr-a` | 17:09:37 | 23 | done | 1.93 → 1.73 | Microsoft Teams WebView Helper (Aperitif Renderer) 171 %, Code Helper (Renderer) 80 %, WindowServer 28 % |
| `c5-r1-latency-lokyr-b` | 17:10:01 | 23 | done | 1.73 → 2.49 | Code Helper (Renderer) 26 %, WindowServer 24 %, BiomeAgent 24 % |
| `c6-r1-latency-lokyr-b` | 17:10:26 | 23 | done | 2.49 → 2.57 | wdavdaemon_unprivileged 88 %, WindowServer 33 %, Google Chrome Helper (Aperitif Renderer) 25 % |
| `c6-r1-latency-lokyr-a` | 17:10:51 | 23 | done | 2.57 → 2.61 | wdavdaemon_unprivileged 42 %, WindowServer 33 %, Google Chrome Helper (Aperitif Renderer) 23 % |
| `c7-r1-latency-lokyr-a` | 17:11:15 | 24 | done | 2.56 → 2.28 | WindowServer 28 %, Code Helper (Renderer) 27 %, wdavdaemon_unprivileged 20 % |
| `c7-r1-latency-lokyr-b` | 17:11:41 | 23 | done | 2.28 → 1.82 | WindowServer 31 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c8-r1-latency-lokyr-b` | 17:12:06 | 23 | done | 2.00 → 2.07 | netext 30 %, WindowServer 27 %, Code Helper (Renderer) 20 % |
| `c8-r1-latency-lokyr-a` | 17:12:31 | 23 | done | 1.99 → 2.03 | Code Helper (Renderer) 39 %, WindowServer 28 %, BiomeAgent 26 % |
