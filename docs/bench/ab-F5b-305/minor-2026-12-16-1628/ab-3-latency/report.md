# ttybench session ab-3-latency

Measured from 2026-12-16 16:51 to 16:54 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped. It ran 4 cycles of 8: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.1 (202612121604) |
| lokyr-b | 1.8.1 (202612161419) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 11.70 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.65 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 27.32 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 28.38 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 11.70 | 11.65 | -0.05 (-0.4 %) | -0.38 … +0.22 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.70 | 11.48 … 11.95 | 19.54 | 12.57 ± 3.26 | 6.69 … 32.82 | 400 (4) | 11.75, 12.02, 11.48, 11.59 |
| lokyr-b | 11.65 | 11.42 … 11.83 | 19.02 | 12.55 ± 3.25 | 6.94 … 35.26 | 400 (4) | 11.67, 11.85, 11.31, 11.62 |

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
| `c1-r1-latency-lokyr-a` | 16:51:23 | 23 | done | 1.89 → 2.14 | WindowServer 24 %, wdavdaemon_unprivileged 19 %, BiomeAgent 18 % |
| `c1-r1-latency-lokyr-b` | 16:51:48 | 23 | done | 2.21 → 1.93 | WindowServer 23 %, wdavdaemon_unprivileged 18 %, BiomeAgent 16 % |
| `c2-r1-latency-lokyr-b` | 16:52:13 | 23 | done | 1.93 → 1.72 | wdavdaemon_unprivileged 28 %, WindowServer 26 %, backgroundtaskmanagementd 15 % |
| `c2-r1-latency-lokyr-a` | 16:52:37 | 22 | done | 1.67 → 1.54 | BackgroundShortcutRunner 63 %, WindowServer 19 %, siriactionsd 18 % |
| `c3-r1-latency-lokyr-a` | 16:53:02 | 22 | done | 1.65 → 1.25 | WindowServer 24 %, BiomeAgent 18 %, coreaudiod 17 % |
| `c3-r1-latency-lokyr-b` | 16:53:26 | 23 | done | 1.25 → 1.53 | WindowServer 23 %, wdavdaemon_unprivileged 16 %, BiomeAgent 16 % |
| `c4-r1-latency-lokyr-b` | 16:53:51 | 23 | done | 1.53 → 1.49 | WindowServer 26 %, wdavdaemon_unprivileged 16 %, BiomeAgent 16 % |
| `c4-r1-latency-lokyr-a` | 16:54:15 | 23 | done | 1.49 → 1.32 | WindowServer 21 %, coreaudiod 14 %, BiomeAgent 14 % |
