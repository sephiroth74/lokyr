# ttybench session ab-1-start

Measured from 2026-12-28 23:05 to 23:28 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped; 4 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612201005) |
| lokyr-b | 1.9.1 (202612281812) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | lokyr-a | 67.27 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | lokyr-b | 68.98 ms | ≤ 70 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 313.2 | 315.5 | +2.3 (+0.7 %) | -8.0 … +12.2 | within the noise |
| startup · From the launch to running the payload (ms) | 730.5 | 765.8 | +35.3 (+4.8 %) | -42.3 … +95.4 | within the noise |
| startup · From the launch to the floor app's window (ms) | 242.2 | 246.7 | +4.5 (+1.9 %) | -4.0 … +12.3 | within the noise |
| startup · Its window after the floor app's (ms) | 67.27 | 68.98 | +1.70 (+2.5 %) | -15.61 … +12.38 | within the noise |
| memory · Its memory's footprint (MiB) | 60.69 | 60.67 | -0.02 (-0.0 %) | -0.22 … +0.12 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 31.55 | 31.53 | -0.02 (-0.0 %) | -0.22 … +0.12 | within the noise |
| memory · Its memory's peak footprint (MiB) | 222.8 | 222.6 | -0.2 (-0.1 %) | -3.9 … +0.2 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 313.2 | 306.7 … 322.9 | 328.1 | 313.1 ± 11.4 | 291.4 … 337.4 | 32 (4) | 313.9, 312.7, 318.7, 309.5 |
| lokyr-b | 315.5 | 308.0 … 323.1 | 333.6 | 312.6 ± 16.9 | 269.6 … 338.4 | 32 (4) | 322.7, 312.4, 311.2, 317.2 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 730.5 | 704.5 … 791.6 | 934.5 | 778.4 ± 145.7 | 672.1 … 1475.9 | 32 (4) | 783.5, 753.9, 721.8, 701.7 |
| lokyr-b | 765.8 | 733.4 … 806.2 | 1368.5 | 831.2 ± 208.6 | 645.9 … 1495.7 | 32 (4) | 782.0, 768.7, 801.1, 725.8 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 242.2 | 235.6 … 248.1 | 263.9 | 241.8 ± 15.1 | 203.4 … 267.0 | 32 (4) | 242.2, 240.4, 240.8, 243.6 |
| lokyr-b | 246.7 | 241.2 … 252.5 | 265.4 | 245.5 ± 14.0 | 213.6 … 266.6 | 32 (4) | 248.8, 247.7, 245.4, 244.0 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 67.27 | 62.63 … 82.94 | 109.55 | 71.26 ± 21.45 | 33.06 … 114.74 | 32 (4) | 73.77, 77.81, 69.01, 64.08 |
| lokyr-b | 68.98 | 62.21 … 79.36 | 98.83 | 67.02 ± 23.33 | 4.18 … 102.06 | 32 (4) | 69.34, 69.68, 68.07, 73.92 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.69 | 60.58 … 60.88 | 60.90 | 60.70 ± 0.15 | 60.49 … 60.91 | 8 (4) | 60.63, 60.63, 60.89, 60.65 |
| lokyr-b | 60.67 | 60.63 … 60.74 | 60.77 | 60.68 ± 0.06 | 60.61 … 60.78 | 8 (4) | 60.73, 60.65, 60.67, 60.66 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.55 | 31.44 … 31.74 | 31.76 | 31.56 ± 0.15 | 31.35 … 31.77 | 8 (4) | 31.49, 31.49, 31.75, 31.51 |
| lokyr-b | 31.53 | 31.49 … 31.60 | 31.63 | 31.54 ± 0.06 | 31.47 … 31.64 | 8 (4) | 31.59, 31.51, 31.53, 31.52 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 2, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 222.8 | 222.6 … 226.5 | 226.7 | 223.7 ± 1.8 | 222.4 … 226.7 | 8 (4) | 222.6, 222.7, 222.9, 226.6 |
| lokyr-b | 222.6 | 222.6 … 224.7 | 225.4 | 223.2 ± 1.5 | 222.6 … 226.8 | 8 (4) | 224.7, 222.6, 222.7, 222.6 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-a` | 23:05:10 | 42 | disturbed, run again | 1 min 4 s | 2.89 → 3.44 |  | a management agent 36 % for 4 s, a security agent 50 % for 4 s, a security agent 50 % for 4 s, a security agent 90 % for 4 s |
| `c1-r1-startup-lokyr-a` | 23:06:20 | 41 | disturbed, run again | 21 s | 2.27 → 1.54 |  | jetbrains-toolbox 81 % for 4 s |
| `c1-r1-startup-lokyr-a` | 23:07:30 | 41 | done | 21 s | 1.45 → 3.17 | Code Helper (Renderer) 36 %, Code Helper (Plugin) 20 %, WindowServer 17 % |  |
| `c1-r1-startup-lokyr-b` | 23:08:19 | 42 | done | 0 s | 2.84 → 2.29 |  |  |
| `c1-r2-memory-lokyr-a` | 23:09:08 | 38 | done | 0 s | 2.16 → 1.72 |  |  |
| `c1-r2-memory-lokyr-b` | 23:10:57 | 38 | done | 1 min 4 s | 1.48 → 1.73 | Code Helper (Renderer) 20 %, a security agent 19 %, BiomeAgent 16 % |  |
| `c2-r1-startup-lokyr-b` | 23:12:05 | 42 | done | 21 s | 1.62 → 2.36 |  |  |
| `c2-r1-startup-lokyr-a` | 23:12:54 | 41 | done | 0 s | 2.33 → 3.11 | Code Helper 18 % |  |
| `c2-r2-memory-lokyr-b` | 23:13:42 | 38 | done | 0 s | 2.86 → 2.10 | Code Helper (Renderer) 16 %, a security agent 14 %, WindowServer 13 % |  |
| `c2-r2-memory-lokyr-a` | 23:14:49 | 38 | done | 21 s | 1.94 → 1.65 | Code Helper (Renderer) 18 %, BiomeAgent 16 %, a security agent 15 % |  |
| `c3-r1-startup-lokyr-a` | 23:16:17 | 41 | disturbed, run again | 43 s | 1.40 → 1.43 | spotlightknowledged.updater 85 %, a security agent 15 %, cfprefsd 14 % | spotlightknowledged.updater 78 % for 4 s |
| `c3-r1-startup-lokyr-a` | 23:18:10 | 42 | disturbed, run again | 1 min 4 s | 1.74 → 2.71 |  | duetexpertd 61 % for 6 s |
| `c3-r1-startup-lokyr-a` | 23:18:59 | 41 | done | 0 s | 2.60 → 2.10 |  |  |
| `c3-r1-startup-lokyr-b` | 23:20:09 | 41 | done | 21 s | 1.55 → 1.46 | duetexpertd 90 %, a security agent 64 %, linkd 55 % |  |
| `c3-r2-memory-lokyr-a` | 23:21:51 | 38 | done | 53 s | 1.47 → 1.67 | spotlightknowledged.updater 72 %, a security agent 18 %, Code Helper (Renderer) 14 % |  |
| `c3-r2-memory-lokyr-b` | 23:23:40 | 38 | done | 1 min 4 s | 1.50 → 1.30 | Code Helper (Renderer) 75 %, a security agent 18 %, BiomeAgent 17 % |  |
| `c4-r1-startup-lokyr-b` | 23:24:47 | 40 | done | 21 s | 1.26 → 2.58 | launchd 32 %, jetbrains-toolbox 16 %, Code Helper 15 % |  |
| `c4-r1-startup-lokyr-a` | 23:25:57 | 40 | done | 21 s | 2.14 → 1.54 |  |  |
| `c4-r2-memory-lokyr-b` | 23:26:45 | 38 | done | 0 s | 1.45 → 1.29 | Code Helper (Renderer) 14 %, WindowServer 11 % |  |
| `c4-r2-memory-lokyr-a` | 23:27:51 | 38 | done | 21 s | 1.46 → 1.53 | Code Helper (Renderer) 15 %, WindowServer 11 % |  |
