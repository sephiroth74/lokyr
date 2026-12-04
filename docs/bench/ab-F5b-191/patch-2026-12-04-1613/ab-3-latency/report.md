# ttybench session ab-3-latency

Measured from 2026-12-04 16:24 to 16:28 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped. It ran 4 cycles of 8: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.0 (202612022108) |
| lokyr-b | 1.7.0 (202612041340) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 11.71 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.79 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 29.78 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 30.01 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 11.71 | 11.79 | +0.08 (+0.7 %) | -0.43 … +0.61 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.71 | 11.26 … 12.13 | 24.97 | 13.27 ± 4.92 | 6.70 … 37.97 | 400 (4) | 11.82, 12.15, 11.55, 11.23 |
| lokyr-b | 11.79 | 11.57 … 12.04 | 26.21 | 13.51 ± 5.12 | 6.30 … 37.59 | 400 (4) | 11.88, 11.77, 11.95, 11.67 |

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
| `c1-r1-latency-lokyr-a` | 16:24:51 | 23 | done | 2.59 → 2.06 | studio 57 %, wdavdaemon_unprivileged 30 %, WindowServer 28 % |
| `c1-r1-latency-lokyr-b` | 16:25:16 | 22 | done | 2.06 → 1.82 | studio 50 %, WindowServer 29 %, BiomeAgent 20 % |
| `c2-r1-latency-lokyr-b` | 16:25:40 | 22 | done | 1.82 → 3.66 | studio 48 %, WindowServer 30 %, BiomeAgent 24 % |
| `c2-r1-latency-lokyr-a` | 16:26:05 | 22 | done | 3.66 → 4.12 | studio 55 %, WindowServer 36 %, MenuBarAgent 20 % |
| `c3-r1-latency-lokyr-a` | 16:26:29 | 22 | done | 4.12 → 4.47 | studio 54 %, WindowServer 36 %, MenuBarAgent 20 % |
| `c3-r1-latency-lokyr-b` | 16:26:54 | 22 | done | 4.19 → 3.78 | studio 58 %, WindowServer 28 %, MenuBarAgent 18 % |
| `c4-r1-latency-lokyr-b` | 16:27:18 | 22 | done | 3.56 → 3.56 | studio 50 %, WindowServer 29 %, wdavdaemon_unprivileged 27 % |
| `c4-r1-latency-lokyr-a` | 16:27:43 | 22 | done | 3.44 → 3.69 | studio 54 %, WindowServer 37 %, netext 22 % |
