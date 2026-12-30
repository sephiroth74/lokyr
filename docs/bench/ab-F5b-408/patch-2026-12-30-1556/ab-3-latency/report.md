# ttybench session ab-3-latency

Measured from 2026-12-30 16:35 to 16:47 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped; 2 run again, disturbed by another process. It ran 4 cycles of 8: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.10.0 (202612291631) |
| lokyr-b | 1.10.0 (202612301353) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 11.15 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.32 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 24.73 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 27.05 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 11.15 | 11.32 | +0.17 (+1.5 %) | -0.04 … +0.50 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.15 | 10.91 … 11.31 | 16.31 | 11.78 ± 2.64 | 6.66 … 28.78 | 400 (4) | 11.16, 10.85, 11.23, 11.26 |
| lokyr-b | 11.32 | 11.20 … 11.54 | 20.12 | 12.28 ± 3.46 | 7.17 … 33.54 | 400 (4) | 11.42, 11.64, 11.43, 11.18 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-latency-lokyr-a` | 16:35:38 | 23 | disturbed, run again | 32 s | 1.93 → 1.91 | duetexpertd 73 %, siriknowledged 36 %, linkd 35 % | duetexpertd 65 % for 6 s |
| `c1-r1-latency-lokyr-a` | 16:36:41 | 23 | done | 32 s | 1.67 → 1.55 | WindowServer 28 %, Code Helper (Renderer) 25 %, a security agent 17 % |  |
| `c1-r1-latency-lokyr-b` | 16:37:54 | 23 | done | 43 s | 1.28 → 1.30 | WindowServer 26 %, a security agent 23 %, Code Helper (Renderer) 21 % |  |
| `c2-r1-latency-lokyr-b` | 16:38:46 | 23 | done | 21 s | 1.29 → 1.13 | a security agent 132 %, Code Helper (Renderer) 93 %, launchd 31 % |  |
| `c2-r1-latency-lokyr-a` | 16:39:38 | 23 | done | 21 s | 1.33 → 1.36 | Code Helper (Renderer) 74 %, WindowServer 25 % |  |
| `c3-r1-latency-lokyr-a` | 16:44:03 | 23 | disturbed, run again | 3 min 55 s | 1.56 → 1.41 | WindowServer 29 %, a security agent 17 %, coreaudiod 15 % | duetexpertd 64 % for 6 s |
| `c3-r1-latency-lokyr-a` | 16:44:34 | 23 | done | 0 s | 1.27 → 1.38 | WindowServer 24 %, a security agent 18 %, BiomeAgent 13 % |  |
| `c3-r1-latency-lokyr-b` | 16:45:36 | 23 | done | 32 s | 1.21 → 1.31 | WindowServer 26 %, BiomeAgent 20 %, donotdisturbd 16 % |  |
| `c4-r1-latency-lokyr-b` | 16:46:07 | 23 | done | 0 s | 1.28 → 1.20 | WindowServer 22 %, BiomeAgent 17 %, coreaudiod 16 % |  |
| `c4-r1-latency-lokyr-a` | 16:46:58 | 23 | done | 21 s | 1.05 → 1.35 | WindowServer 25 %, a security agent 19 %, coreaudiod 17 % |  |
