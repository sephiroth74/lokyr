# ttybench session scenarios-animations-keys

Measured from 2026-12-05 18:03 to 18:19 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-b-animations-beside-off | 1.7.1 (202612051524) |
| lokyr-b-animations-beside-on | 1.7.1 (202612051524) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-b-animations-beside-off | 20.79 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b-animations-beside-on | 24.04 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b-animations-beside-off | 50.00 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b-animations-beside-on | 53.75 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b-animations-beside-on against lokyr-b-animations-beside-off

Each metric's median of A, lokyr-b-animations-beside-off, and of B, lokyr-b-animations-beside-on, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 20.79 | 24.04 | +3.25 (+15.6 %) | +0.88 … +6.25 | **worse** |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 70, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 37, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-beside-off | 20.79 | 18.85 … 22.01 | 42.63 | 21.77 ± 9.83 | 5.31 … 59.25 | 800 (8) | 16.98, 16.19, 22.80, 21.45, 21.89, 21.14, 20.71, 22.02 |
| lokyr-b-animations-beside-on | 24.04 | 22.06 … 26.24 | 43.16 | 25.29 ± 9.79 | 5.66 … 64.85 | 800 (8) | 20.78, 18.67, 26.85, 24.94, 24.78, 26.84, 25.44, 25.62 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 70, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 37, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-beside-off | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |
| lokyr-b-animations-beside-on | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 8 (8) | 0, 0, 0, 0, 0, 0, 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-latency-lokyr-b-animations-beside-off` | 18:03:22 | 31 | done | 1.77 → 1.79 | WindowServer 28 %, wdavdaemon_unprivileged 23 %, MenuBarAgent 17 % |
| `c1-r1-latency-lokyr-b-animations-beside-on` | 18:03:56 | 31 | done | 1.80 → 1.97 | Code Helper (Renderer) 64 %, WindowServer 39 %, MenuBarAgent 17 % |
| `c2-r1-latency-lokyr-b-animations-beside-on` | 18:04:29 | 31 | done | 1.97 → 4.94 | WindowServer 42 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 19 % |
| `c2-r1-latency-lokyr-b-animations-beside-off` | 18:05:03 | 31 | done | 4.94 → 3.56 | Code Helper (Renderer) 106 %, WindowServer 28 %, wdavdaemon_unprivileged 19 % |
| `c3-r1-latency-lokyr-b-animations-beside-off` | 18:13:05 | 31 | done | 1.20 → 2.04 | WindowServer 46 %, wdavdaemon_unprivileged 25 %, Code Helper (Renderer) 19 % |
| `c3-r1-latency-lokyr-b-animations-beside-on` | 18:13:38 | 31 | done | 2.04 → 3.79 | WindowServer 53 %, MenuBarAgent 21 %, netext 20 % |
| `c4-r1-latency-lokyr-b-animations-beside-on` | 18:14:12 | 31 | done | 3.79 → 3.67 | WindowServer 42 %, Code Helper (Renderer) 23 %, BiomeAgent 22 % |
| `c4-r1-latency-lokyr-b-animations-beside-off` | 18:14:45 | 31 | done | 3.46 → 2.86 | WindowServer 38 %, BiomeAgent 25 %, MenuBarAgent 14 % |
| `c5-r1-latency-lokyr-b-animations-beside-off` | 18:15:18 | 31 | done | 2.86 → 2.71 | WindowServer 49 %, MenuBarAgent 18 %, Code Helper (Renderer) 15 % |
| `c5-r1-latency-lokyr-b-animations-beside-on` | 18:15:52 | 31 | done | 2.57 → 3.16 | WindowServer 50 %, MenuBarAgent 18 %, wdavdaemon_unprivileged 14 % |
| `c6-r1-latency-lokyr-b-animations-beside-on` | 18:16:25 | 31 | done | 3.16 → 2.97 | WindowServer 52 %, MenuBarAgent 15 %, Code Helper (Renderer) 12 % |
| `c6-r1-latency-lokyr-b-animations-beside-off` | 18:16:58 | 31 | done | 2.97 → 2.83 | WindowServer 47 %, MenuBarAgent 20 %, Code Helper (Renderer) 16 % |
| `c7-r1-latency-lokyr-b-animations-beside-off` | 18:17:32 | 31 | done | 3.81 → 3.08 | Code Helper (Renderer) 43 %, WindowServer 42 %, wdavdaemon_unprivileged 24 % |
| `c7-r1-latency-lokyr-b-animations-beside-on` | 18:18:05 | 31 | done | 3.08 → 3.48 | Code Helper (Renderer) 77 %, WindowServer 44 %, wdavdaemon_unprivileged 19 % |
| `c8-r1-latency-lokyr-b-animations-beside-on` | 18:18:38 | 31 | done | 3.48 → 3.78 | WindowServer 51 %, netext 18 %, MenuBarAgent 15 % |
| `c8-r1-latency-lokyr-b-animations-beside-off` | 18:19:11 | 31 | done | 3.48 → 3.35 | WindowServer 46 %, wdavdaemon_unprivileged 23 %, Code Helper (Renderer) 19 % |
