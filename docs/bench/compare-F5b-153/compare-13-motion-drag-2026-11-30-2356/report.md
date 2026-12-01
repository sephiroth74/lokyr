# ttybench session compare-13-motion-drag-2026-11-30-2356

Measured from 2026-11-30 23:56 to 2026-12-01 00:07 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 | 3.7.9 |
| warp | 0.2026.11.18.08.17.06 |
| terminal | 2.15 (488.9) |

## motion

### Frames a second of the motion (frames/s)

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 57.54 | 57.54 … 57.54 | 57.54 | 57.54 ± 0.00 | 57.54 … 57.54 | 1 (1) |
| ghostty | 57.65 | 57.65 … 57.65 | 57.65 | 57.65 ± 0.00 | 57.65 … 57.65 | 1 (1) |
| kitty | 59.03 | 59.03 … 59.03 | 59.03 | 59.03 ± 0.00 | 59.03 … 59.03 | 1 (1) |
| iterm2 | 57.86 | 57.86 … 57.86 | 57.86 | 57.86 ± 0.00 | 57.86 … 57.86 | 1 (1) |
| warp | 59.77 | 59.77 … 59.77 | 59.77 | 59.77 ± 0.00 | 59.77 … 59.77 | 1 (1) |
| terminal | 57.86 | 57.86 … 57.86 | 57.86 | 57.86 ± 0.00 | 57.86 … 57.86 | 1 (1) |

### Frames missed (frames)

`missed_frames`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 23 | 23 … 23 | 23 | 23 ± 0 | 23 … 23 | 1 (1) |
| ghostty | 22 | 22 … 22 | 22 | 22 ± 0 | 22 … 22 | 1 (1) |
| kitty | 10 | 10 … 10 | 10 | 10 ± 0 | 10 … 10 | 1 (1) |
| iterm2 | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 1 (1) |
| warp | 2 | 2 … 2 | 2 | 2 ± 0 | 2 … 2 | 1 (1) |
| terminal | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 1 (1) |

### The compositor's delay (ms)

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 12.35 | 12.30 … 12.40 | 13.44 | 12.21 ± 0.76 | 8.83 … 13.94 | 541 (1) |
| ghostty | 12.19 | 12.12 … 12.25 | 13.50 | 12.19 ± 0.76 | 10.17 … 18.04 | 542 (1) |
| kitty | 11.90 | 11.83 … 11.97 | 13.43 | 11.91 ± 0.87 | 7.79 … 15.26 | 555 (1) |
| iterm2 | 11.89 | 11.80 … 11.97 | 12.89 | 11.72 ± 0.94 | 6.64 … 18.54 | 544 (1) |
| warp | 11.59 | 11.45 … 11.70 | 13.38 | 11.55 ± 1.08 | 7.23 … 17.06 | 562 (1) |
| terminal | 12.14 | 12.09 … 12.22 | 27.11 | 13.62 ± 4.68 | 9.00 … 29.42 | 544 (1) |

### Its CPU (%)

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 3.39 | 3.39 … 3.39 | 3.39 | 3.39 ± 0.00 | 3.39 … 3.39 | 1 (1) |
| ghostty | 4.51 | 4.51 … 4.51 | 4.51 | 4.51 ± 0.00 | 4.51 … 4.51 | 1 (1) |
| kitty | 4.32 | 4.32 … 4.32 | 4.32 | 4.32 ± 0.00 | 4.32 … 4.32 | 1 (1) |
| iterm2 | 5.87 | 5.87 … 5.87 | 5.87 | 5.87 ± 0.00 | 5.87 … 5.87 | 1 (1) |
| warp | 25.79 | 25.79 … 25.79 | 25.79 | 25.79 ± 0.00 | 25.79 … 25.79 | 1 (1) |
| terminal | 4.04 | 4.04 … 4.04 | 4.04 | 4.04 ± 0.00 | 4.04 … 4.04 | 1 (1) |

### WindowServer's CPU (%)

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 33.19 | 33.19 … 33.19 | 33.19 | 33.19 ± 0.00 | 33.19 … 33.19 | 1 (1) |
| ghostty | 35.64 | 35.64 … 35.64 | 35.64 | 35.64 ± 0.00 | 35.64 … 35.64 | 1 (1) |
| kitty | 36.41 | 36.41 … 36.41 | 36.41 | 36.41 ± 0.00 | 36.41 … 36.41 | 1 (1) |
| iterm2 | 38.53 | 38.53 … 38.53 | 38.53 | 38.53 ± 0.00 | 38.53 … 38.53 | 1 (1) |
| warp | 39.39 | 39.39 … 39.39 | 39.39 | 39.39 ± 0.00 | 39.39 … 39.39 | 1 (1) |
| terminal | 33.60 | 33.60 … 33.60 | 33.60 | 33.60 ± 0.00 | 33.60 … 33.60 | 1 (1) |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-motion-lokyr` | 23:56:58 | 89 | done | 1.33 → 2.73 | wdavdaemon 26 %, epsext 20 %, wdavdaemon_enterprise 20 % |
| `c1-r1-motion-ghostty` | 23:58:29 | 88 | done | 2.59 → 3.09 | wdavdaemon 25 %, epsext 20 %, wdavdaemon_enterprise 18 % |
| `c1-r1-motion-kitty` | 00:00:00 | 104 | done | 2.92 → 4.05 | wdavdaemon_enterprise 26 %, wdavdaemon 16 %, epsext 14 % |
| `c1-r1-motion-iterm2` | 00:01:46 | 114 | done | 4.05 → 6.59 | wdavdaemon 22 %, epsext 19 %, wdavdaemon_enterprise 18 % |
| `c1-r1-motion-warp` | 00:03:42 | 112 | done | 6.59 → 7.53 | wdavdaemon 25 %, epsext 20 %, wdavdaemon_enterprise 18 % |
| `c1-r1-motion-terminal` | 00:05:36 | 96 | done | 7.65 → 8.30 | wdavdaemon 23 %, epsext 19 %, wdavdaemon_enterprise 16 % |
