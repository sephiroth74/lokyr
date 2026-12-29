# ttybench session session-f368-2026-12-29-0939

Measured from 2026-12-29 09:39 to 10:01 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped; 5 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| off | 1.9.1 (202612281812) |
| on | 1.9.1 (202612281812) |

## A/B: on against off

Each metric's median of A, off, and of B, on, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 10.70 | 10.97 | +0.27 (+2.5 %) | -0.10 … +0.67 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 80, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| off | 10.70 | 10.35 … 10.99 | 14.82 | 11.37 ± 3.13 | 6.29 … 34.65 | 320 (4) | 10.35, 10.70, 11.11, 10.66 |
| on | 10.97 | 10.77 … 11.22 | 16.95 | 11.70 ± 2.91 | 8.35 … 28.23 | 320 (4) | 10.82, 11.12, 11.16, 10.84 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 80, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| off | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |
| on | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 4 (4) | 0, 0, 0, 0 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-latency-off` | 09:39:59 | 19 | done | 32 s | 1.76 → 1.95 | WindowServer 24 %, BiomeAgent 18 %, coreaudiod 15 % |  |
| `c1-r1-latency-on` | 09:40:47 | 21 | disturbed, run again | 21 s | 1.77 → 1.92 | XProtectRemediatorPirrit 72 %, WindowServer 25 %, Code Helper (Renderer) 24 % | XProtectRemediatorPirrit 90 % for 16 s |
| `c1-r1-latency-on` | 09:45:09 | 20 | disturbed, run again | 3 min 54 s | 2.16 → 2.38 | Code Helper (Renderer) 85 %, XProtectRemediatorAdload 68 %, a security agent 29 % | XProtectRemediatorAdload 97 % for 16 s, duetexpertd 92 % for 4 s, a security agent 42 % for 4 s |
| `c1-r1-latency-on` | 09:53:15 | 20 | done | 7 min 38 s | 1.64 → 1.63 | WindowServer 24 %, Code Helper (Renderer) 12 % |  |
| `c2-r1-latency-on` | 09:54:14 | 19 | disturbed, run again | 32 s | 1.24 → 1.44 | WindowServer 24 %, Code Helper (Renderer) 16 %, MenuBarAgent 10 % | Google Chrome Helper (Aperitif Renderer) 33 % for 4 s |
| `c2-r1-latency-on` | 09:55:13 | 20 | done | 32 s | 1.40 → 1.37 | WindowServer 23 %, Code Helper (Renderer) 16 % |  |
| `c2-r1-latency-off` | 09:56:23 | 20 | done | 43 s | 1.38 → 1.14 | WindowServer 26 %, Code Helper (Renderer) 23 %, a security agent 20 % |  |
| `c3-r1-latency-off` | 09:57:23 | 20 | done | 32 s | 1.20 → 1.21 | WindowServer 25 %, Code Helper (Renderer) 20 %, BiomeAgent 16 % |  |
| `c3-r1-latency-on` | 09:58:12 | 19 | done | 21 s | 1.18 → 1.18 | Code Helper (Renderer) 90 %, WindowServer 27 %, a security agent 17 % |  |
| `c4-r1-latency-on` | 09:58:39 | 19 | done | 0 s | 1.25 → 1.40 | Code Helper (Renderer) 79 %, WindowServer 28 %, Code Helper (Renderer) 27 % |  |
| `c4-r1-latency-off` | 09:59:06 | 20 | disturbed, run again | 0 s | 1.41 → 1.50 | a security agent 80 %, Code Helper (Renderer) 24 %, WindowServer 23 % | a security agent 65 % for 10 s, Google Chrome Helper (Aperitif Renderer) 42 % for 4 s |
| `c4-r1-latency-off` | 10:00:26 | 19 | disturbed, run again | 53 s | 1.54 → 1.77 | WindowServer 26 %, BiomeAgent 16 %, coreaudiod 13 % | duetexpertd 67 % for 6 s |
| `c4-r1-latency-off` | 10:00:53 | 20 | done | 0 s | 1.71 → 1.51 | WindowServer 24 %, Code Helper (Renderer) 14 % |  |
