# ttybench session ab-3-latency

Measured from 2026-12-19 13:39 to 13:42 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped. It ran 4 cycles of 8: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.0 (202612170551) |
| lokyr-b | 1.9.0 (202612190847) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 12.26 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 12.12 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 28.50 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 28.30 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 12.26 | 12.12 | -0.13 (-1.1 %) | -0.43 … +0.26 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.26 | 12.17 … 12.38 | 19.40 | 13.13 ± 3.26 | 8.94 … 33.19 | 400 (4) | 12.27, 12.30, 12.26, 12.21 |
| lokyr-b | 12.12 | 11.85 … 12.53 | 20.96 | 13.03 ± 3.56 | 7.82 … 36.05 | 400 (4) | 12.30, 12.71, 11.92, 11.84 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-latency-lokyr-a` | 13:39:03 | 23 | done | 2.37 → 2.02 | WindowServer 29 %, Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 15 % |
| `c1-r1-latency-lokyr-b` | 13:39:28 | 23 | done | 2.02 → 1.88 | WindowServer 30 %, Code Helper (Renderer) 18 %, BiomeAgent 15 % |
| `c2-r1-latency-lokyr-b` | 13:39:52 | 23 | done | 1.88 → 1.63 | WindowServer 31 %, Code Helper (Renderer) 21 %, BiomeAgent 18 % |
| `c2-r1-latency-lokyr-a` | 13:40:17 | 23 | done | 1.63 → 1.55 | WindowServer 26 %, coreaudiod 15 %, donotdisturbd 13 % |
| `c3-r1-latency-lokyr-a` | 13:40:42 | 23 | done | 1.55 → 1.29 | WindowServer 29 %, Code Helper (Renderer) 14 % |
| `c3-r1-latency-lokyr-b` | 13:41:06 | 23 | done | 1.29 → 1.28 | WindowServer 32 %, BiomeAgent 23 %, Code Helper (Renderer) 20 % |
| `c4-r1-latency-lokyr-b` | 13:41:31 | 23 | done | 1.26 → 1.48 | WindowServer 27 %, Code Helper (Renderer) 17 %, backgroundtaskmanagementd 13 % |
| `c4-r1-latency-lokyr-a` | 13:41:55 | 23 | done | 1.36 → 1.33 | WindowServer 31 %, Code Helper (Renderer) 19 %, BiomeAgent 15 % |
