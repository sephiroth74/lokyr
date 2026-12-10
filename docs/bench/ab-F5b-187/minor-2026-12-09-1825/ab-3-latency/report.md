# ttybench session ab-3-latency

Measured from 2026-12-09 18:45 to 18:49 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped. It ran 4 cycles of 8: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612042241) |
| lokyr-b | 1.7.1 (202612091320) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 12.97 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 13.03 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 30.65 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 30.58 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 12.97 | 13.03 | +0.06 (+0.5 %) | -0.47 … +0.57 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.97 | 12.69 … 13.19 | 25.15 | 14.12 ± 4.44 | 7.28 … 35.38 | 400 (4) | 12.70, 13.03, 13.22, 12.79 |
| lokyr-b | 13.03 | 12.57 … 13.46 | 26.27 | 14.18 ± 4.48 | 7.13 … 31.87 | 400 (4) | 12.60, 13.47, 13.35, 12.49 |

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
| `c1-r1-latency-lokyr-a` | 18:45:47 | 22 | done | 6.61 → 7.06 | mds 38 %, WindowServer 27 %, wdavdaemon_unprivileged 23 % |
| `c1-r1-latency-lokyr-b` | 18:46:11 | 23 | done | 7.06 → 5.13 | WindowServer 22 %, MenuBarAgent 14 % |
| `c2-r1-latency-lokyr-b` | 18:46:36 | 23 | done | 5.13 → 3.77 | mds 90 %, WindowServer 26 %, coreaudiod 17 % |
| `c2-r1-latency-lokyr-a` | 18:47:00 | 22 | done | 3.77 → 4.84 | mds 32 %, WindowServer 26 %, MenuBarAgent 16 % |
| `c3-r1-latency-lokyr-a` | 18:47:25 | 22 | done | 4.84 → 4.65 | WindowServer 28 %, mds 28 %, MenuBarAgent 16 % |
| `c3-r1-latency-lokyr-b` | 18:47:49 | 22 | done | 4.65 → 4.50 | mds 76 %, WindowServer 24 %, coreaudiod 15 % |
| `c4-r1-latency-lokyr-b` | 18:48:14 | 23 | done | 4.38 → 3.88 | WindowServer 23 %, MenuBarAgent 17 %, mdworker_shared 16 % |
| `c4-r1-latency-lokyr-a` | 18:48:39 | 23 | done | 3.65 → 3.64 | WindowServer 26 %, MenuBarAgent 14 %, mds 14 % |
