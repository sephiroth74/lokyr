# ttybench session compare-14-motion-resize-2026-12-01-0007

Measured from 2026-12-01 00:07 to 00:16 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped.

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

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 56.70 | 56.70 … 56.70 | 56.70 | 56.70 ± 0.00 | 56.70 … 56.70 | 1 (1) |
| ghostty | 57.86 | 57.86 … 57.86 | 57.86 | 57.86 ± 0.00 | 57.86 … 57.86 | 1 (1) |
| kitty | 55.73 | 55.73 … 55.73 | 55.73 | 55.73 ± 0.00 | 55.73 … 55.73 | 1 (1) |
| iterm2 | 57.12 | 57.12 … 57.12 | 57.12 | 57.12 ± 0.00 | 57.12 … 57.12 | 1 (1) |
| warp | 56.37 | 56.37 … 56.37 | 56.37 | 56.37 ± 0.00 | 56.37 … 56.37 | 1 (1) |
| terminal | 26.48 | 26.48 … 26.48 | 26.48 | 26.48 ± 0.00 | 26.48 … 26.48 | 1 (1) |

### Frames missed (frames)

`missed_frames`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 31 | 31 … 31 | 31 | 31 ± 0 | 31 … 31 | 1 (1) |
| ghostty | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 1 (1) |
| kitty | 40 | 40 … 40 | 40 | 40 ± 0 | 40 … 40 | 1 (1) |
| iterm2 | 27 | 27 … 27 | 27 | 27 ± 0 | 27 … 27 | 1 (1) |
| warp | 34 | 34 … 34 | 34 | 34 ± 0 | 34 … 34 | 1 (1) |
| terminal | 84 | 84 … 84 | 84 | 84 ± 0 | 84 … 84 | 1 (1) |

### The compositor's delay (ms)

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 10.67 | 10.50 … 10.80 | 11.99 | 11.05 ± 2.86 | 8.21 … 28.98 | 533 (1) |
| ghostty | 10.48 | 10.38 … 10.57 | 11.65 | 10.44 ± 0.80 | 6.68 … 14.58 | 544 (1) |
| kitty | 12.99 | 12.94 … 13.02 | 13.53 | 12.84 ± 0.75 | 9.25 … 15.64 | 524 (1) |
| iterm2 | 12.51 | 12.34 … 12.62 | 13.44 | 12.37 ± 0.82 | 5.63 … 14.45 | 537 (1) |
| warp | 10.47 | 10.32 … 10.64 | 11.85 | 10.45 ± 1.07 | 5.84 … 20.65 | 530 (1) |
| terminal | 10.98 | 10.65 … 11.16 | 12.66 | 10.84 ± 1.25 | 8.05 … 19.36 | 249 (1) |

### Its CPU (%)

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 31.51 | 31.51 … 31.51 | 31.51 | 31.51 ± 0.00 | 31.51 … 31.51 | 1 (1) |
| ghostty | 27.22 | 27.22 … 27.22 | 27.22 | 27.22 ± 0.00 | 27.22 … 27.22 | 1 (1) |
| kitty | 20.36 | 20.36 … 20.36 | 20.36 | 20.36 ± 0.00 | 20.36 … 20.36 | 1 (1) |
| iterm2 | 1.16 | 1.16 … 1.16 | 1.16 | 1.16 ± 0.00 | 1.16 … 1.16 | 1 (1) |
| warp | 38.91 | 38.91 … 38.91 | 38.91 | 38.91 ± 0.00 | 38.91 … 38.91 | 1 (1) |
| terminal | 15.16 | 15.16 … 15.16 | 15.16 | 15.16 ± 0.00 | 15.16 … 15.16 | 1 (1) |

### WindowServer's CPU (%)

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 46.01 | 46.01 … 46.01 | 46.01 | 46.01 ± 0.00 | 46.01 … 46.01 | 1 (1) |
| ghostty | 46.39 | 46.39 … 46.39 | 46.39 | 46.39 ± 0.00 | 46.39 … 46.39 | 1 (1) |
| kitty | 26.07 | 26.07 … 26.07 | 26.07 | 26.07 ± 0.00 | 26.07 … 26.07 | 1 (1) |
| iterm2 | 37.80 | 37.80 … 37.80 | 37.80 | 37.80 ± 0.00 | 37.80 … 37.80 | 1 (1) |
| warp | 46.65 | 46.65 … 46.65 | 46.65 | 46.65 ± 0.00 | 46.65 … 46.65 | 1 (1) |
| terminal | 25.21 | 25.21 … 25.21 | 25.21 | 25.21 ± 0.00 | 25.21 … 25.21 | 1 (1) |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-motion-lokyr` | 00:07:16 | 92 | done | 7.72 → 6.36 | wdavdaemon 22 %, epsext 18 %, wdavdaemon_enterprise 16 % |
| `c1-r1-motion-ghostty` | 00:08:50 | 92 | done | 5.93 → 9.56 | wdavdaemon 19 %, epsext 16 %, wdavdaemon_enterprise 14 % |
| `c1-r1-motion-kitty` | 00:10:24 | 103 | done | 9.56 → 8.56 | wdavdaemon 17 %, wdavdaemon_enterprise 14 %, epsext 13 % |
| `c1-r1-motion-iterm2` | 00:12:09 | 90 | done | 8.56 → 4.99 | wdavdaemon 18 %, epsext 15 %, wdavdaemon_enterprise 13 % |
| `c1-r1-motion-warp` | 00:13:42 | 97 | done | 4.67 → 10.15 | wdavdaemon 20 %, epsext 15 %, wdavdaemon_enterprise 14 % |
| `c1-r1-motion-terminal` | 00:15:20 | 85 | done | 10.15 → 7.01 | wdavdaemon 17 %, epsext 14 %, wdavdaemon_enterprise 13 % |
