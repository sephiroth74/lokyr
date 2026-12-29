# ttybench session ab-3-latency

Measured from 2026-12-28 23:53 to 2026-12-29 00:03 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped; 1 run again, disturbed by another process. It ran 4 cycles of 8: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612201005) |
| lokyr-b | 1.9.1 (202612281812) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 10.76 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 10.90 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 26.84 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 26.96 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 10.76 | 10.90 | +0.14 (+1.3 %) | -0.13 … +0.37 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 10.76 | 10.60 … 10.90 | 19.95 | 11.79 ± 3.58 | 5.72 … 34.11 | 400 (4) | 10.88, 10.73, 10.73, 10.75 |
| lokyr-b | 10.90 | 10.69 … 11.09 | 18.17 | 11.77 ± 3.26 | 7.95 … 29.07 | 400 (4) | 11.11, 10.86, 10.98, 10.64 |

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
| `c1-r1-latency-lokyr-a` | 23:53:40 | 23 | done | 43 s | 1.24 → 1.24 | WindowServer 15 % |  |
| `c1-r1-latency-lokyr-b` | 23:54:32 | 23 | done | 21 s | 1.20 → 1.02 | WindowServer 28 %, Code Helper (Renderer) 21 %, BiomeAgent 16 % |  |
| `c2-r1-latency-lokyr-b` | 23:57:00 | 23 | done | 1 min 57 s | 1.38 → 1.48 | WindowServer 24 %, Code Helper (Renderer) 14 %, MenuBarAgent 12 % |  |
| `c2-r1-latency-lokyr-a` | 23:57:51 | 23 | done | 21 s | 1.23 → 1.23 | WindowServer 26 %, Code Helper (Renderer) 21 %, a security agent 19 % |  |
| `c3-r1-latency-lokyr-a` | 23:58:43 | 23 | done | 21 s | 1.23 → 1.34 | Code Helper (Renderer) 86 %, WindowServer 25 %, a security agent 16 % |  |
| `c3-r1-latency-lokyr-b` | 00:00:28 | 23 | done | 1 min 14 s | 0.96 → 1.11 | WindowServer 25 %, BiomeAgent 20 %, coreaudiod 13 % |  |
| `c4-r1-latency-lokyr-b` | 00:01:20 | 23 | done | 21 s | 1.12 → 1.09 | WindowServer 25 %, Code Helper (Renderer) 22 %, BiomeAgent 20 % |  |
| `c4-r1-latency-lokyr-a` | 00:02:12 | 23 | disturbed, run again | 21 s | 1.43 → 1.50 | Code Helper (Renderer) 82 %, WindowServer 24 %, a security agent 14 % | Google Chrome Helper (Aperitif Renderer) 46 % for 4 s |
| `c4-r1-latency-lokyr-a` | 00:03:03 | 23 | done | 21 s | 1.38 → 1.49 | WindowServer 22 %, Code Helper (Renderer) 17 %, coreaudiod 11 % |  |
