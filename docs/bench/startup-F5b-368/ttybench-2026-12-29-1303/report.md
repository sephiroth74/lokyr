# ttybench session ttybench-2026-12-29-1303

Measured from 2026-12-29 13:06 to 13:16 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped; 2 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| a | 1.9.1 (202612200821) |
| b | 1.10.0 (202612290950) |

## Budgets

0 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 81.92 ms | ≤ 70 ms | ✘ not held |
| startup · Its window after the floor app's, its median | b | 82.36 ms | ≤ 70 ms | ✘ not held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 309.4 | 312.5 | +3.1 (+1.0 %) | -4.8 … +11.0 | within the noise |
| startup · From the launch to running the payload (ms) | 839.1 | 829.1 | -10.0 (-1.2 %) | -157.7 … +120.3 | within the noise |
| startup · From the launch to the floor app's window (ms) | 230.7 | 232.4 | +1.7 (+0.7 %) | -4.8 … +11.6 | within the noise |
| startup · Its window after the floor app's (ms) | 81.92 | 82.36 | +0.44 (+0.5 %) | -10.86 … +12.11 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 309.4 | 302.4 … 317.3 | 325.4 | 309.4 ± 11.0 | 281.2 … 329.0 | 32 (4) | 314.0, 308.2, 317.3, 300.6 |
| b | 312.5 | 309.1 … 317.3 | 327.5 | 312.5 ± 10.3 | 281.3 … 329.9 | 32 (4) | 315.8, 312.0, 313.6, 311.3 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 839.1 | 774.9 … 1001.0 | 1477.5 | 957.4 ± 267.0 | 722.7 … 1624.1 | 32 (4) | 817.5, 832.2, 794.6, 1001.0 |
| b | 829.1 | 782.9 … 954.5 | 1405.7 | 935.9 ± 243.9 | 711.7 … 1572.5 | 32 (4) | 787.8, 882.0, 811.3, 892.4 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 230.7 | 222.9 … 235.4 | 241.5 | 227.0 ± 13.4 | 187.8 … 245.0 | 32 (4) | 227.9, 232.2, 234.7, 222.2 |
| b | 232.4 | 228.1 … 237.4 | 245.6 | 230.6 ± 11.8 | 199.8 … 250.0 | 32 (4) | 233.4, 235.7, 233.2, 231.0 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 81.92 | 75.41 … 89.84 | 104.34 | 82.34 ± 15.08 | 43.82 … 121.39 | 32 (4) | 88.28, 76.80, 86.54, 74.36 |
| b | 82.36 | 72.76 … 90.15 | 102.22 | 81.94 ± 14.41 | 45.63 … 103.19 | 32 (4) | 85.02, 78.10, 78.92, 80.91 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-startup-a` | 13:06:51 | 42 | done | 42 s | 2.71 → 2.79 |  |  |
| `c1-r1-startup-b` | 13:07:41 | 41 | done | 0 s | 2.66 → 3.48 |  |  |
| `c2-r1-startup-b` | 13:09:22 | 43 | done | 53 s | 2.22 → 1.95 |  |  |
| `c2-r1-startup-a` | 13:10:12 | 41 | done | 0 s | 1.96 → 1.55 |  |  |
| `c3-r1-startup-a` | 13:11:22 | 42 | disturbed, run again | 21 s | 1.28 → 1.40 |  | duetexpertd 66 % for 6 s |
| `c3-r1-startup-a` | 13:12:12 | 42 | disturbed, run again | 0 s | 1.36 → 2.26 |  | Google Chrome Helper (Aperitif Renderer) 64 % for 4 s |
| `c3-r1-startup-a` | 13:13:01 | 42 | done | 0 s | 2.08 → 1.77 |  |  |
| `c3-r1-startup-b` | 13:14:11 | 42 | done | 21 s | 1.68 → 2.18 |  |  |
| `c4-r1-startup-b` | 13:15:01 | 42 | done | 0 s | 2.06 → 1.81 |  |  |
| `c4-r1-startup-a` | 13:15:51 | 43 | done | 0 s | 1.84 → 1.88 |  |  |
