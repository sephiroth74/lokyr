# ttybench session compare-11-frames-2026-12-01-0554

Measured from 2026-12-01 05:54 to 05:58 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 | 3.7.9 |
| warp | 0.2026.11.18.08.17.06 |
| terminal | 2.15 (488.9) |

## frames

### A frame's GPU time (ms)

`frame_gpu_ms`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.27 | 0.27 … 0.27 | 0.27 | 0.27 ± 0.02 | 0.26 … 0.51 | 196 (1) |
| ghostty | 0.44 | 0.44 … 0.44 | 0.45 | 0.44 ± 0.00 | 0.44 … 0.45 | 212 (1) |
| kitty | 0.44 | 0.15 … 0.73 | 0.73 | 0.44 ± 0.29 | 0.14 … 0.74 | 390 (1) |
| iterm2 | 0.46 | 0.46 … 0.46 | 0.47 | 0.46 ± 0.00 | 0.45 … 0.48 | 195 (1) |
| warp | 2.44 | 2.44 … 2.44 | 2.45 | 2.46 ± 0.18 | 2.43 … 3.85 | 206 (1) |
| terminal | 0.46 | 0.40 … 0.47 | 0.51 | 0.44 ± 0.05 | 0.38 … 0.52 | 195 (1) |

### Frames a second on the GPU (frames/s)

`frames_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 19.69 | 19.69 … 19.69 | 19.69 | 19.69 ± 0.00 | 19.69 … 19.69 | 1 (1) |
| ghostty | 21.31 | 21.31 … 21.31 | 21.31 | 21.31 ± 0.00 | 21.31 … 21.31 | 1 (1) |
| kitty | 39.19 | 39.19 … 39.19 | 39.19 | 39.19 ± 0.00 | 39.19 … 39.19 | 1 (1) |
| iterm2 | 19.59 | 19.59 … 19.59 | 19.59 | 19.59 ± 0.00 | 19.59 … 19.59 | 1 (1) |
| warp | 20.70 | 20.70 … 20.70 | 20.70 | 20.70 ± 0.00 | 20.70 … 20.70 | 1 (1) |
| terminal | 19.60 | 19.60 … 19.60 | 19.60 | 19.60 ± 0.00 | 19.60 … 19.60 | 1 (1) |

### The gap between two frames (ms)

`frame_gap_ms`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 46.36 | 45.80 … 48.18 | 62.47 | 49.93 ± 8.10 | 30.81 … 68.84 | 195 (1) |
| ghostty | 49.96 | 49.93 … 49.99 | 50.18 | 46.21 ± 9.25 | 10.19 … 50.41 | 211 (1) |
| kitty | 0.29 | 0.20 … 46.92 | 52.49 | 24.94 ± 24.88 | 0.20 … 58.27 | 389 (1) |
| iterm2 | 50.01 | 49.78 … 50.30 | 53.75 | 50.01 ± 2.25 | 38.67 … 56.96 | 194 (1) |
| warp | 49.98 | 49.91 … 50.05 | 51.20 | 47.57 ± 7.60 | 16.48 … 51.72 | 205 (1) |
| terminal | 50.03 | 49.79 … 50.26 | 53.45 | 50.01 ± 3.29 | 25.40 … 74.80 | 194 (1) |

### Refreshes of a new frame (%)

`refreshes_with_frame`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 32.65 | 32.65 … 32.65 | 32.65 | 32.65 ± 0.00 | 32.65 … 32.65 | 1 (1) |
| ghostty | 35.18 | 35.18 … 35.18 | 35.18 | 35.18 ± 0.00 | 35.18 … 35.18 | 1 (1) |
| kitty | 32.66 | 32.66 … 32.66 | 32.66 | 32.66 ± 0.00 | 32.66 … 32.66 | 1 (1) |
| iterm2 | 15.91 | 15.91 … 15.91 | 15.91 | 15.91 ± 0.00 | 15.91 … 15.91 | 1 (1) |
| warp | 34.34 | 34.34 … 34.34 | 34.34 | 34.34 ± 0.00 | 34.34 … 34.34 | 1 (1) |
| terminal | 32.49 | 32.49 … 32.49 | 32.49 | 32.49 ± 0.00 | 32.49 … 32.49 | 1 (1) |

### Frames shown a second (frames/s)

`frames_shown_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 19.59 | 19.59 … 19.59 | 19.59 | 19.59 ± 0.00 | 19.59 … 19.59 | 1 (1) |
| ghostty | 21.11 | 21.11 … 21.11 | 21.11 | 21.11 ± 0.00 | 21.11 … 21.11 | 1 (1) |
| kitty | 19.60 | 19.60 … 19.60 | 19.60 | 19.60 ± 0.00 | 19.60 … 19.60 | 1 (1) |
| iterm2 | 9.54 | 9.54 … 9.54 | 9.54 | 9.54 ± 0.00 | 9.54 … 9.54 | 1 (1) |
| warp | 20.60 | 20.60 … 20.60 | 20.60 | 20.60 ± 0.00 | 20.60 … 20.60 | 1 (1) |
| terminal | 19.50 | 19.50 … 19.50 | 19.50 | 19.50 ± 0.00 | 19.50 … 19.50 | 1 (1) |

### Frames dropped (frames)

`frames_dropped`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 1 (1) |
| ghostty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 1 (1) |
| kitty | 194 | 194 … 194 | 194 | 194 ± 0 | 194 … 194 | 1 (1) |
| iterm2 | 100 | 100 … 100 | 100 | 100 ± 0 | 100 … 100 | 1 (1) |
| warp | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 1 (1) |
| terminal | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 1 (1) |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-frames-lokyr` | 05:54:18 | 49 | done | 2.81 → 3.24 | wdavdaemon_enterprise 68 %, wdavdaemon 35 %, epsext 28 % |
| `c1-r1-frames-ghostty` | 05:55:10 | 34 | done | 3.24 → 2.72 | wdavdaemon_enterprise 73 %, wdavdaemon 30 %, epsext 26 % |
| `c1-r1-frames-kitty` | 05:55:46 | 35 | done | 2.58 → 3.76 | wdavdaemon_enterprise 66 %, helpd 36 %, epsext 32 % |
| `c1-r1-frames-iterm2` | 05:56:23 | 35 | done | 3.76 → 3.35 | wdavdaemon_enterprise 55 %, wdavdaemon 32 %, epsext 27 % |
| `c1-r1-frames-warp` | 05:57:00 | 36 | done | 3.35 → 5.66 | wdavdaemon_enterprise 71 %, wdavdaemon 30 %, epsext 25 % |
| `c1-r1-frames-terminal` | 05:57:38 | 35 | done | 5.66 → 3.80 | wdavdaemon_enterprise 61 %, wdavdaemon 29 %, epsext 24 % |
