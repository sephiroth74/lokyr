# ttybench session compare-9-scroll-2026-12-01-0550

Measured from 2026-12-01 05:50 to 05:54 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 14 done, 0 failed, 10 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 | 3.7.9 |
| warp | 0.2026.11.18.08.17.06 |
| terminal | 2.15 (488.9) |

## scroll

### Frames a second that moved the text (frames/s)

`frames_per_s`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 15.87 | 15.87 … 15.87 | 15.87 | 15.87 ± 0.00 | 15.87 … 15.87 | 2 (2) | 15.87, 15.87 |
| ghostty | 14.78 | 14.78 … 14.78 | 14.78 | 14.78 ± 0.00 | 14.78 … 14.78 | 2 (2) | 14.78, 14.78 |
| kitty | 59.90 | 59.90 … 59.90 | 59.90 | 59.90 ± 0.00 | 59.90 … 59.90 | 2 (2) | 59.90, 59.90 |
| iterm2 | 55.39 | 55.34 … 55.44 | 55.43 | 55.39 ± 0.07 | 55.34 … 55.44 | 2 (2) | 55.44, 55.34 |
| warp | 59.36 | 58.91 … 59.80 | 59.76 | 59.36 ± 0.63 | 58.91 … 59.80 | 2 (2) | 58.91, 59.80 |
| terminal | 59.16 | 59.11 … 59.21 | 59.20 | 59.16 ± 0.07 | 59.11 … 59.21 | 2 (2) | 59.11, 59.21 |

### Frames a second that moved the text (frames/s), of `smooth-scroll`

`frames_per_s`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 60.64 | 60.60 … 60.69 | 60.69 | 60.64 ± 0.07 | 60.60 … 60.69 | 2 (2) | 60.69, 60.60 |
| ghostty | skipped: ghostty has no feature `smooth-scroll` in the terminals' file | | | | | | |
| kitty | skipped: kitty has no feature `smooth-scroll` in the terminals' file | | | | | | |
| iterm2 | skipped: iterm2 has no feature `smooth-scroll` in the terminals' file | | | | | | |
| warp | skipped: warp has no feature `smooth-scroll` in the terminals' file | | | | | | |
| terminal | skipped: terminal has no feature `smooth-scroll` in the terminals' file | | | | | | |

### The gap between two frames (ms)

`frame_gap_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 46.29 | 42.71 … 48.83 | 139.78 | 62.48 ± 34.82 | 24.75 … 148.19 | 318 (2) | 45.00, 46.61 |
| ghostty | 50.24 | 49.76 … 52.37 | 134.31 | 66.89 ± 34.44 | 30.90 … 169.21 | 296 (2) | 50.89, 49.97 |
| kitty | 16.42 | 16.29 … 16.52 | 19.61 | 16.66 ± 1.73 | 13.01 … 21.39 | 1206 (2) | 16.40, 16.44 |
| iterm2 | 16.68 | 16.66 … 16.69 | 33.37 | 18.02 ± 4.60 | 13.67 … 34.96 | 1115 (2) | 16.68, 16.67 |
| warp | 16.67 | 16.62 … 16.71 | 17.70 | 16.80 ± 4.11 | 13.21 … 155.17 | 1195 (2) | 16.67, 16.65 |
| terminal | 16.36 | 16.25 … 16.49 | 20.02 | 16.89 ± 3.39 | 12.39 … 54.11 | 1191 (2) | 16.38, 16.33 |

### The gap between two frames (ms), of `smooth-scroll`

`frame_gap_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 16.48 | 16.41 … 16.53 | 18.39 | 16.49 ± 2.02 | 6.86 … 33.85 | 1221 (2) | 16.48, 16.48 |
| ghostty | skipped: ghostty has no feature `smooth-scroll` in the terminals' file | | | | | | |
| kitty | skipped: kitty has no feature `smooth-scroll` in the terminals' file | | | | | | |
| iterm2 | skipped: iterm2 has no feature `smooth-scroll` in the terminals' file | | | | | | |
| warp | skipped: warp has no feature `smooth-scroll` in the terminals' file | | | | | | |
| terminal | skipped: terminal has no feature `smooth-scroll` in the terminals' file | | | | | | |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 3.77 | 3.71 … 3.83 | 3.83 | 3.77 ± 0.09 | 3.71 … 3.83 | 2 (2) | 3.83, 3.71 |
| ghostty | 7.05 | 6.98 … 7.11 | 7.11 | 7.05 ± 0.10 | 6.98 … 7.11 | 2 (2) | 6.98, 7.11 |
| kitty | 2.83 | 2.82 … 2.84 | 2.84 | 2.83 ± 0.01 | 2.82 … 2.84 | 2 (2) | 2.84, 2.82 |
| iterm2 | 3.30 | 3.15 … 3.45 | 3.44 | 3.30 ± 0.21 | 3.15 … 3.45 | 2 (2) | 3.45, 3.15 |
| warp | 4.41 | 3.90 … 4.93 | 4.88 | 4.41 ± 0.73 | 3.90 … 4.93 | 2 (2) | 4.93, 3.90 |
| terminal | 2.66 | 2.64 … 2.67 | 2.67 | 2.66 ± 0.02 | 2.64 … 2.67 | 2 (2) | 2.64, 2.67 |

### A frame's time on the CPU (ms), of `smooth-scroll`

`frame_cpu_ms`. Of the feature `smooth-scroll`. Conditions: amplitude 200.0, awake true, by pixels, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 2.02 | 2.02 … 2.03 | 2.03 | 2.02 ± 0.01 | 2.02 … 2.03 | 2 (2) | 2.03, 2.02 |
| ghostty | skipped: ghostty has no feature `smooth-scroll` in the terminals' file | | | | | | |
| kitty | skipped: kitty has no feature `smooth-scroll` in the terminals' file | | | | | | |
| iterm2 | skipped: iterm2 has no feature `smooth-scroll` in the terminals' file | | | | | | |
| warp | skipped: warp has no feature `smooth-scroll` in the terminals' file | | | | | | |
| terminal | skipped: terminal has no feature `smooth-scroll` in the terminals' file | | | | | | |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-scroll-lokyr` | 05:50:12 | 15 | done | 1.38 → 1.46 | WindowServer 25 %, wdavdaemon_unprivileged 19 %, BiomeAgent 18 % |
| `c1-r1-scroll-ghostty` | 05:50:29 | 14 | done | 1.34 → 1.66 | WindowServer 34 %, wdavdaemon_unprivileged 21 %, coreaudiod 15 % |
| `c1-r1-scroll-kitty` | 05:50:46 | 16 | done | 1.76 → 1.67 | WindowServer 31 %, MenuBarAgent 20 %, wdavdaemon_unprivileged 15 % |
| `c1-r1-scroll-iterm2` | 05:51:04 | 16 | done | 1.67 → 2.68 | WindowServer 31 %, backgroundtaskmanagementd 29 %, BiomeAgent 16 % |
| `c1-r1-scroll-warp` | 05:51:22 | 16 | done | 2.68 → 3.27 | WindowServer 33 %, wdavdaemon_unprivileged 20 %, BiomeAgent 14 % |
| `c1-r1-scroll-terminal` | 05:51:40 | 18 | done | 3.09 → 2.87 | WindowServer 31 %, wdavdaemon_unprivileged 18 %, MenuBarAgent 14 % |
| `c1-r2-scroll-lokyr` | 05:52:00 | 14 | done | 2.64 → 2.77 | WindowServer 38 %, wdavdaemon_unprivileged 18 %, BiomeAgent 16 % |
| `c1-r2-scroll-ghostty` | 05:52:14 | 0 | skipped |  |  |
| `c1-r2-scroll-kitty` | 05:52:14 | 0 | skipped |  |  |
| `c1-r2-scroll-iterm2` | 05:52:14 | 0 | skipped |  |  |
| `c1-r2-scroll-warp` | 05:52:14 | 0 | skipped |  |  |
| `c1-r2-scroll-terminal` | 05:52:14 | 0 | skipped |  |  |
| `c2-r1-scroll-ghostty` | 05:52:17 | 15 | done | 3.19 → 3.21 | WindowServer 31 %, coreaudiod 13 %, wdavdaemon_unprivileged 11 % |
| `c2-r1-scroll-kitty` | 05:52:34 | 15 | done | 3.21 → 3.10 | WindowServer 33 %, BiomeAgent 17 %, MenuBarAgent 16 % |
| `c2-r1-scroll-iterm2` | 05:52:50 | 16 | done | 2.94 → 2.80 | WindowServer 35 %, Mac SSO Extension 24 %, backgroundtaskmanagementd 22 % |
| `c2-r1-scroll-warp` | 05:53:08 | 15 | done | 2.80 → 3.39 | WindowServer 35 %, BiomeAgent 20 %, wdavdaemon_unprivileged 19 % |
| `c2-r1-scroll-terminal` | 05:53:25 | 15 | done | 3.19 → 3.66 | WindowServer 31 %, coreaudiod 19 %, wdavdaemon_unprivileged 14 % |
| `c2-r1-scroll-lokyr` | 05:53:43 | 15 | done | 3.66 → 3.14 | WindowServer 20 %, wdavdaemon_unprivileged 20 %, BiomeAgent 15 % |
| `c2-r2-scroll-ghostty` | 05:53:57 | 0 | skipped |  |  |
| `c2-r2-scroll-kitty` | 05:53:57 | 0 | skipped |  |  |
| `c2-r2-scroll-iterm2` | 05:53:57 | 0 | skipped |  |  |
| `c2-r2-scroll-warp` | 05:53:57 | 0 | skipped |  |  |
| `c2-r2-scroll-terminal` | 05:53:57 | 0 | skipped |  |  |
| `c2-r2-scroll-lokyr` | 05:53:59 | 15 | done | 3.14 → 2.97 | WindowServer 36 %, BiomeAgent 18 %, wdavdaemon_unprivileged 16 % |
