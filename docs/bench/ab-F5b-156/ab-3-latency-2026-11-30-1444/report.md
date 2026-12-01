# ttybench session ab-3-latency-2026-11-30-1444

Measured from 2026-11-30 14:44 to 14:50 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.1 (202611300831) |
| lokyr-b | 1.6.1 (202611301055) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| latency · A key to its echo, its median | lokyr-a | 15.49 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 16.55 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-a | 30.60 ms | ≤ 75 ms | ✔ held |
| latency · A key to its echo, its p99 | lokyr-b | 32.60 ms | ≤ 75 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| latency · A key to its echo (ms) | 15.49 | 16.55 | +1.06 (+6.8 %) | -0.70 … +3.52 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 15.49 | 13.27 … 16.89 | 27.54 | 16.66 ± 5.76 | 6.67 … 37.27 | 800 (8) | 16.61, 16.49, 16.99, 15.67, 16.45, 14.60, 17.03, 11.84 |
| lokyr-b | 16.55 | 15.64 … 17.30 | 28.89 | 17.92 ± 6.25 | 5.32 … 39.95 | 800 (8) | 16.90, 17.18, 16.89, 17.12, 16.09, 16.89, 16.17, 14.11 |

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
| `c1-r1-latency-lokyr-a` | 14:44:33 | 22 | done | 1.41 → 1.09 | WindowServer 23 %, wdavdaemon_unprivileged 14 %, coreaudiod 13 % |
| `c1-r1-latency-lokyr-b` | 14:44:57 | 22 | done | 1.08 → 1.29 | WindowServer 31 %, wdavdaemon_unprivileged 18 %, BiomeAgent 17 % |
| `c2-r1-latency-lokyr-b` | 14:45:21 | 22 | done | 1.29 → 1.64 | WindowServer 24 %, MenuBarAgent 15 %, coreaudiod 13 % |
| `c2-r1-latency-lokyr-a` | 14:45:45 | 22 | done | 1.64 → 2.12 | WindowServer 20 % |
| `c3-r1-latency-lokyr-a` | 14:46:08 | 22 | done | 2.27 → 1.98 | WindowServer 28 %, BiomeAgent 18 %, coreaudiod 14 % |
| `c3-r1-latency-lokyr-b` | 14:46:32 | 22 | done | 1.98 → 2.00 | WindowServer 26 %, BiomeAgent 22 %, wdavdaemon_unprivileged 20 % |
| `c4-r1-latency-lokyr-b` | 14:46:56 | 22 | done | 2.00 → 2.02 | WindowServer 29 %, wdavdaemon_unprivileged 16 %, BiomeAgent 14 % |
| `c4-r1-latency-lokyr-a` | 14:47:19 | 21 | done | 2.02 → 1.51 | WindowServer 27 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 15 % |
| `c5-r1-latency-lokyr-a` | 14:47:43 | 22 | done | 1.47 → 1.59 | WindowServer 31 %, MenuBarAgent 17 %, coreaudiod 14 % |
| `c5-r1-latency-lokyr-b` | 14:48:06 | 22 | done | 1.59 → 1.43 | BiomeAgent 25 %, WindowServer 25 %, wdavdaemon_unprivileged 23 % |
| `c6-r1-latency-lokyr-b` | 14:48:30 | 22 | done | 1.43 → 1.37 | duetexpertd 73 %, WindowServer 24 %, BiomeAgent 19 % |
| `c6-r1-latency-lokyr-a` | 14:48:54 | 22 | done | 1.42 → 2.27 | WindowServer 26 %, MenuBarAgent 17 %, jetbrains-toolbox 15 % |
| `c7-r1-latency-lokyr-a` | 14:49:17 | 22 | done | 2.27 → 2.25 | mds_stores 72 %, WindowServer 26 %, wdavdaemon_unprivileged 20 % |
| `c7-r1-latency-lokyr-b` | 14:49:41 | 22 | done | 2.25 → 2.26 | logioptionsplus_updater 101 %, mds_stores 75 %, Google Chrome Helper (Aperitif Renderer) 73 % |
| `c8-r1-latency-lokyr-b` | 14:50:05 | 21 | done | 2.56 → 3.73 | mds_stores 74 %, WindowServer 28 %, wdavdaemon_unprivileged 17 % |
| `c8-r1-latency-lokyr-a` | 14:50:28 | 22 | done | 3.59 → 3.31 | mds_stores 76 %, WindowServer 24 %, backgroundtaskmanagementd 16 % |
