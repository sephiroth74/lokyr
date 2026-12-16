# ttybench session ttybench-2026-12-16-2131

Measured from 2026-12-16 21:34 to 21:39 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| a | 1.8.1 (202612121520) |
| b | 1.9.0 (202612161854) |

## Budgets

0 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 81.03 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | b | 79.51 ms | ≤ 70 ms | ✘ not held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 312.5 | 307.1 | -5.4 (-1.7 %) | -11.6 … +3.1 | within the noise |
| startup · From the launch to running the payload (ms) | 791.2 | 740.0 | -51.2 (-6.5 %) | -75.6 … +17.5 | within the noise |
| startup · From the launch to the floor app's window (ms) | 229.0 | 225.9 | -3.1 (-1.3 %) | -8.8 … +5.9 | within the noise |
| startup · Its window after the floor app's (ms) | 81.03 | 79.51 | -1.53 (-1.9 %) | -13.25 … +9.38 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 312.5 | 307.3 … 316.6 | 327.1 | 311.4 ± 11.7 | 279.0 … 338.6 | 32 (4) | 307.3, 314.8, 308.6, 314.8 |
| b | 307.1 | 303.2 … 312.6 | 325.5 | 307.8 ± 11.2 | 287.6 … 336.6 | 32 (4) | 307.3, 306.9, 304.8, 311.7 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 791.2 | 746.0 … 808.7 | 850.6 | 781.5 ± 47.3 | 690.2 … 873.4 | 32 (4) | 750.8, 768.0, 788.8, 804.0 |
| b | 740.0 | 720.8 … 791.1 | 929.1 | 763.2 ± 68.1 | 692.5 … 944.2 | 32 (4) | 728.8, 722.9, 776.0, 772.4 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 229.0 | 223.2 … 232.5 | 242.2 | 228.6 ± 8.2 | 216.2 … 246.2 | 32 (4) | 224.2, 232.3, 229.0, 225.9 |
| b | 225.9 | 221.2 … 231.4 | 239.8 | 225.2 ± 10.9 | 187.0 … 246.0 | 32 (4) | 226.6, 221.6, 228.6, 230.0 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 81.03 | 78.49 … 87.56 | 102.11 | 82.76 ± 13.34 | 41.94 … 115.25 | 32 (4) | 82.85, 81.84, 80.17, 84.90 |
| b | 79.51 | 70.40 … 89.99 | 108.91 | 82.62 ± 17.38 | 60.52 … 134.62 | 32 (4) | 72.04, 85.78, 73.52, 82.01 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-a` | 21:34:13 | 40 | done | 1.91 → 1.65 | WindowServer 52 % |
| `c1-r1-startup-b` | 21:34:56 | 40 | done | 1.65 → 1.21 | WindowServer 38 % |
| `c2-r1-startup-b` | 21:35:38 | 40 | done | 1.51 → 1.39 | WindowServer 42 % |
| `c2-r1-startup-a` | 21:36:20 | 41 | done | 1.39 → 1.86 | WindowServer 55 % |
| `c3-r1-startup-a` | 21:37:03 | 41 | done | 1.86 → 2.16 | WindowServer 52 % |
| `c3-r1-startup-b` | 21:37:46 | 41 | done | 2.16 → 3.55 | WindowServer 51 % |
| `c4-r1-startup-b` | 21:38:28 | 41 | done | 3.55 → 2.85 | WindowServer 40 % |
| `c4-r1-startup-a` | 21:39:11 | 41 | done | 2.85 → 3.12 | WindowServer 42 % |
