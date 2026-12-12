# ttybench session ttybench-2026-12-12-1458

Measured from 2026-12-12 15:00 to 15:06 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| a | 1.8.0 (202612100630) |
| b | 1.8.1 (202612121228) |

## Budgets

2 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| startup · Its window after the floor app's, its median | a | 52.68 ms | ≤ 70 ms | ✔ held |
| startup · Its window after the floor app's, its median | b | 52.96 ms | ≤ 70 ms | ✔ held |

## A/B: b against a

Each metric's median of A, a, and of B, b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 300.5 | 297.0 | -3.5 (-1.2 %) | -15.9 … +3.2 | within the noise |
| startup · From the launch to running the payload (ms) | 656.0 | 650.1 | -5.9 (-0.9 %) | -12.5 … +6.0 | within the noise |
| startup · From the launch to the floor app's window (ms) | 247.0 | 243.9 | -3.1 (-1.3 %) | -10.1 … +4.0 | within the noise |
| startup · Its window after the floor app's (ms) | 52.68 | 52.96 | +0.28 (+0.5 %) | -11.13 … +10.52 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 300.5 | 296.5 … 307.0 | 318.8 | 301.4 ± 11.0 | 279.1 … 325.1 | 32 (4) | 298.4, 306.8, 299.4, 299.8 |
| b | 297.0 | 288.9 … 302.7 | 312.1 | 296.0 ± 10.7 | 271.3 … 316.6 | 32 (4) | 293.1, 293.5, 298.9, 302.2 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 656.0 | 648.1 … 660.8 | 677.1 | 656.7 ± 14.5 | 632.6 … 704.8 | 32 (4) | 651.0, 657.6, 652.4, 654.5 |
| b | 650.1 | 645.6 … 658.9 | 669.8 | 650.1 ± 13.1 | 620.0 … 675.1 | 32 (4) | 656.0, 647.3, 652.1, 651.5 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 247.0 | 242.0 … 252.6 | 261.1 | 245.7 ± 12.6 | 198.2 … 264.3 | 32 (4) | 248.8, 251.0, 244.1, 245.0 |
| b | 243.9 | 241.0 … 249.5 | 257.3 | 243.2 ± 10.6 | 206.0 … 261.9 | 32 (4) | 243.2, 247.2, 242.5, 242.7 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 8, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| a | 52.68 | 45.04 … 61.18 | 80.18 | 55.70 ± 19.02 | 14.80 … 123.45 | 32 (4) | 48.98, 57.74, 47.85, 52.94 |
| b | 52.96 | 47.66 … 59.55 | 81.36 | 52.86 ± 14.28 | 28.48 … 86.92 | 32 (4) | 52.49, 48.14, 56.13, 59.55 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-a` | 15:00:27 | 40 | done | 1.85 → 1.31 | netext 21 % |
| `c1-r1-startup-b` | 15:01:09 | 40 | done | 1.36 → 4.97 |  |
| `c2-r1-startup-b` | 15:01:51 | 40 | done | 4.66 → 3.10 |  |
| `c2-r1-startup-a` | 15:02:32 | 40 | done | 3.10 → 4.10 | netext 12 % |
| `c3-r1-startup-a` | 15:03:14 | 40 | done | 3.85 → 4.80 |  |
| `c3-r1-startup-b` | 15:03:56 | 40 | done | 4.57 → 2.94 | netext 12 % |
| `c4-r1-startup-b` | 15:04:38 | 40 | done | 2.94 → 1.79 |  |
| `c4-r1-startup-a` | 15:05:20 | 40 | done | 1.79 → 2.92 |  |
