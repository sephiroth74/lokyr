# ttybench session compare-5-latency-2026-11-30-2322

Measured from 2026-11-30 23:22 to 23:26 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 12 runs: 12 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 | 3.7.9 |
| warp | 0.2026.11.18.08.17.06 |
| terminal | 2.15 (488.9) |

## latency

### A key to its echo (ms), cols 120, rows 40

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 17.32 | 16.06 … 19.13 | 27.79 | 18.72 ± 5.56 | 10.82 … 33.41 | 200 (2) | 17.54, 16.83 |
| ghostty | 37.34 | 36.19 … 38.79 | 45.55 | 36.36 ± 7.44 | 11.41 … 46.65 | 200 (2) | 37.80, 36.95 |
| kitty | 22.06 | 20.61 … 23.43 | 30.33 | 22.21 ± 5.06 | 12.89 … 34.93 | 200 (2) | 21.85, 22.26 |
| iterm2 | 25.01 | 24.00 … 26.32 | 33.08 | 24.73 ± 5.63 | 14.66 … 52.13 | 200 (2) | 24.71, 25.41 |
| terminal | 37.70 | 35.91 … 39.24 | 45.66 | 37.78 ± 5.52 | 14.48 … 55.70 | 200 (2) | 38.89, 36.28 |

### A key to its echo (ms), cols 119, rows 37

`latency_ms`. Conditions: awake true, beside rest, cols 119, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 37, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| warp | 36.70 | 35.32 … 38.45 | 44.95 | 37.21 ± 4.90 | 28.98 … 47.08 | 200 (2) | 36.60, 37.36 |

### Keys of no echo seen (keys), cols 120, rows 40

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| ghostty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| kitty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| iterm2 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| terminal | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |

### Keys of no echo seen (keys), cols 119, rows 37

`missed_keys`. Conditions: awake true, beside rest, cols 119, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 37, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| warp | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-latency-lokyr` | 23:22:09 | 22 | done | 2.54 → 2.42 | WindowServer 20 %, wdavdaemon_unprivileged 20 %, BiomeAgent 14 % |
| `c1-r1-latency-ghostty` | 23:22:33 | 21 | done | 2.23 → 1.73 | BiomeAgent 28 %, WindowServer 23 %, wdavdaemon_unprivileged 22 % |
| `c1-r1-latency-kitty` | 23:22:56 | 22 | done | 1.73 → 5.35 | wdavdaemon_unprivileged 70 %, duetexpertd 30 %, siriknowledged 28 % |
| `c1-r1-latency-iterm2` | 23:23:19 | 22 | done | 5.35 → 4.05 | backgroundtaskmanagementd 34 %, wdavdaemon_unprivileged 23 %, BiomeAgent 19 % |
| `c1-r1-latency-warp` | 23:23:44 | 22 | done | 3.80 → 3.14 | WindowServer 24 %, BiomeAgent 16 %, wdavdaemon_unprivileged 16 % |
| `c1-r1-latency-terminal` | 23:24:08 | 24 | done | 2.96 → 2.54 | WindowServer 25 %, coreaudiod 19 %, wdavdaemon_unprivileged 19 % |
| `c2-r1-latency-ghostty` | 23:24:34 | 21 | done | 2.42 → 2.00 | WindowServer 23 %, wdavdaemon_unprivileged 16 %, coreaudiod 14 % |
| `c2-r1-latency-kitty` | 23:24:57 | 22 | done | 2.00 → 2.31 | WindowServer 20 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 14 % |
| `c2-r1-latency-iterm2` | 23:25:21 | 22 | done | 2.31 → 1.92 | backgroundtaskmanagementd 25 %, wdavdaemon_unprivileged 24 %, WindowServer 22 % |
| `c2-r1-latency-warp` | 23:25:45 | 22 | done | 1.85 → 1.66 | WindowServer 23 %, BiomeAgent 16 %, wdavdaemon_unprivileged 14 % |
| `c2-r1-latency-terminal` | 23:26:10 | 22 | done | 1.53 → 1.48 | sysmond 28 %, WindowServer 27 %, coreaudiod 20 % |
| `c2-r1-latency-lokyr` | 23:26:34 | 24 | done | 1.48 → 1.45 | WindowServer 23 %, BiomeAgent 17 %, coreaudiod 12 % |
