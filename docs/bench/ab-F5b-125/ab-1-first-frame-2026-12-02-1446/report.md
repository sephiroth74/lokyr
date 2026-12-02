# ttybench session ab-1-first-frame-2026-12-02-1446

Measured from 2026-12-02 14:47 to 14:54 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.2 (202612010909) |
| lokyr-b | 1.6.2 (202612021321) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 328.4 | 314.3 | -14.1 (-4.3 %) | -50.0 … +59.6 | within the noise |
| startup · From the launch to running the payload (ms) | 664.4 | 649.1 | -15.3 (-2.3 %) | -74.4 … +76.5 | within the noise |
| startup · From the launch to the floor app's window (ms) | 261.3 | 273.4 | +12.1 (+4.6 %) | -61.2 … +47.3 | within the noise |
| startup · Its window after the floor app's (ms) | 64.56 | 45.15 | -19.41 (-30.1 %) | -94.42 … +108.45 | within the noise |
| startup · From the launch to its first frame shown (ms) | 341.4 | 331.6 | -9.8 (-2.9 %) | -48.3 … +60.7 | within the noise |
| startup · From the launch to the floor app's first frame shown (ms) | 276.0 | 281.6 | +5.6 (+2.0 %) | -50.0 … +61.7 | within the noise |
| startup · Its first frame after the floor app's (ms) | 92.21 | 74.07 | -18.13 (-19.7 %) | -107.68 … +79.68 | within the noise |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, first_frame true, pause_s 2.0, rounds 2, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 328.4 | 297.6 … 357.9 | 367.1 | 328.9 ± 30.1 | 296.0 … 372.0 | 8 (4) | 327.8, 328.5, 338.2, 321.2 |
| lokyr-b | 314.3 | 304.0 … 373.8 | 374.1 | 329.4 ± 31.4 | 302.3 … 374.2 | 8 (4) | 314.3, 339.0, 324.9, 339.6 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, first_frame true, pause_s 2.0, rounds 2, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 664.4 | 629.5 … 700.9 | 726.1 | 669.8 ± 43.6 | 621.3 … 739.6 | 8 (4) | 661.1, 664.4, 685.1, 668.7 |
| lokyr-b | 649.1 | 624.0 … 728.4 | 731.7 | 665.4 ± 47.2 | 618.5 … 733.5 | 8 (4) | 643.9, 676.0, 660.4, 681.4 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, first_frame true, pause_s 2.0, rounds 2, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 261.3 | 242.7 … 314.3 | 325.8 | 275.0 ± 37.5 | 228.4 … 332.1 | 8 (4) | 267.5, 278.5, 297.4, 256.6 |
| lokyr-b | 273.4 | 245.4 … 295.1 | 314.1 | 272.5 ± 32.1 | 229.6 … 324.3 | 8 (4) | 269.1, 276.0, 284.9, 259.8 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, first_frame true, pause_s 2.0, rounds 2, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 64.56 | -9.03 … 116.71 | 122.47 | 53.92 ± 62.21 | -27.63 … 129.53 | 8 (4) | 60.25, 50.00, 40.86, 64.56 |
| lokyr-b | 45.15 | -3.11 … 116.95 | 134.93 | 56.97 ± 60.49 | -22.03 … 144.61 | 8 (4) | 45.15, 62.99, 39.97, 79.78 |

### From the launch to its first frame shown (ms)

`first_frame_ms`. Conditions: cols 120, first_frame true, pause_s 2.0, rounds 2, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 341.4 | 316.8 … 372.6 | 378.2 | 344.2 ± 28.2 | 306.3 … 381.2 | 8 (4) | 336.6, 341.4, 352.1, 346.6 |
| lokyr-b | 331.6 | 321.3 … 393.0 | 395.5 | 348.3 ± 33.6 | 318.8 … 396.8 | 8 (4) | 331.6, 359.1, 345.3, 357.2 |

### From the launch to the floor app's first frame shown (ms)

`floor_first_frame_ms`. Conditions: cols 120, first_frame true, pause_s 2.0, rounds 2, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 276.0 | 245.0 … 316.4 | 329.6 | 282.0 ± 33.5 | 245.0 … 342.9 | 6 (4) | 245.0, 262.3, 316.4, 276.0 |
| lokyr-b | 281.6 | 259.2 … 326.6 | 337.0 | 290.6 ± 33.7 | 251.0 … 346.3 | 7 (4) | 265.4, 291.4, 313.9, 279.0 |

### Its first frame after the floor app's (ms)

`first_frame_gap_ms`. Conditions: cols 120, first_frame true, pause_s 2.0, rounds 2, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 92.21 | 10.54 … 122.02 | 116.55 | 71.28 ± 52.00 | -19.93 … 122.02 | 6 (4) | 122.02, 93.13, 35.67, 70.59 |
| lokyr-b | 74.07 | -10.67 … 129.30 | 138.20 | 61.23 ± 64.90 | -27.50 … 142.01 | 7 (4) | 74.07, 67.72, 31.37, 78.18 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-a` | 14:47:16 | 52 | done | 2.59 → 4.67 | netext 23 % |
| `c1-r1-startup-lokyr-b` | 14:48:10 | 51 | done | 4.67 → 4.77 | netext 39 % |
| `c2-r1-startup-lokyr-b` | 14:49:04 | 51 | done | 4.38 → 3.96 |  |
| `c2-r1-startup-lokyr-a` | 14:49:57 | 52 | done | 3.96 → 21.77 |  |
| `c3-r1-startup-lokyr-a` | 14:50:51 | 51 | done | 21.77 → 14.21 |  |
| `c3-r1-startup-lokyr-b` | 14:51:44 | 52 | done | 13.23 → 8.69 | netext 10 % |
| `c4-r1-startup-lokyr-b` | 14:52:38 | 51 | done | 8.69 → 5.39 | netext 24 % |
| `c4-r1-startup-lokyr-a` | 14:53:32 | 51 | done | 5.39 → 7.87 |  |
