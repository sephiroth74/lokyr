# ttybench session ab-3-latency-2026-11-29-2103

Measured from 2026-11-29 21:03 to 21:10 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 17.32 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 16.90 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 29.03 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 28.60 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 17.32 | 16.90 | -0.42 (-2.5 %) | -1.71 … +0.77 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 17.32 | 16.55 … 18.22 | 27.26 | 17.84 ± 5.67 | 7.09 … 34.93 | 800 (8) | 17.48, 16.76, 16.56, 18.57, 17.77, 16.98, 17.30, 17.75 |
| lokyr-b | 16.90 | 16.13 … 17.92 | 27.01 | 17.76 ± 5.52 | 6.45 … 33.64 | 800 (8) | 17.30, 16.35, 18.02, 15.44, 18.34, 16.18, 16.15, 17.14 |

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
| `c1-r1-latency-lokyr-a` | 21:03:42 | 22 | done | 2.30 → 2.09 | Code Helper (Renderer) 38 %, BiomeAgent 25 %, WindowServer 24 % |
| `c1-r1-latency-lokyr-b` | 21:04:06 | 22 | done | 1.92 → 2.03 | Code Helper (Renderer) 25 %, WindowServer 24 %, wdavdaemon_unprivileged 24 % |
| `c2-r1-latency-lokyr-b` | 21:04:30 | 22 | done | 1.95 → 1.67 | Code Helper (Renderer) 25 %, WindowServer 20 %, BiomeAgent 18 % |
| `c2-r1-latency-lokyr-a` | 21:04:54 | 22 | done | 1.67 → 1.40 | WindowServer 21 %, MenuBarAgent 17 %, Code Helper (Renderer) 14 % |
| `c3-r1-latency-lokyr-a` | 21:05:17 | 22 | done | 1.40 → 1.58 | Code Helper (Renderer) 24 %, WindowServer 21 %, MenuBarAgent 17 % |
| `c3-r1-latency-lokyr-b` | 21:05:41 | 22 | done | 1.46 → 1.67 | WindowServer 21 %, BiomeAgent 17 %, MenuBarAgent 13 % |
| `c4-r1-latency-lokyr-b` | 21:06:05 | 22 | done | 1.67 → 1.40 | Code Helper (Renderer) 25 %, WindowServer 22 %, MenuBarAgent 17 % |
| `c4-r1-latency-lokyr-a` | 21:06:29 | 22 | done | 1.40 → 1.27 | Code Helper (Renderer) 25 %, WindowServer 22 %, MenuBarAgent 18 % |
| `c5-r1-latency-lokyr-a` | 21:06:53 | 22 | done | 1.25 → 1.24 | WindowServer 22 %, Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 18 % |
| `c5-r1-latency-lokyr-b` | 21:07:16 | 22 | done | 1.24 → 2.11 | Code Helper (Renderer) 27 %, WindowServer 20 %, wdavdaemon_unprivileged 19 % |
| `c6-r1-latency-lokyr-b` | 21:07:40 | 22 | done | 2.11 → 1.81 | WindowServer 22 %, MenuBarAgent 18 %, wdavdaemon_unprivileged 14 % |
| `c6-r1-latency-lokyr-a` | 21:08:03 | 22 | done | 1.83 → 1.58 | Code Helper (Renderer) 60 %, WindowServer 23 %, MenuBarAgent 20 % |
| `c7-r1-latency-lokyr-a` | 21:08:27 | 22 | done | 1.69 → 1.62 | Code Helper (Renderer) 24 %, WindowServer 21 %, BiomeAgent 16 % |
| `c7-r1-latency-lokyr-b` | 21:08:51 | 22 | done | 1.62 → 1.62 | Code Helper (Renderer) 25 %, WindowServer 24 %, MenuBarAgent 19 % |
| `c8-r1-latency-lokyr-b` | 21:09:15 | 22 | done | 1.62 → 1.76 | Code Helper (Renderer) 25 %, WindowServer 21 %, BiomeAgent 16 % |
| `c8-r1-latency-lokyr-a` | 21:09:38 | 22 | done | 1.62 → 1.31 | WindowServer 22 %, MenuBarAgent 18 %, Code Helper (Renderer) 13 % |
