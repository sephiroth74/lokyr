# ttybench session check-ghostty-latency-2026-12-01-0647

Measured from 2026-12-01 06:47 to 06:49 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 12.34 | 12.17 … 12.63 | 19.08 | 13.23 ± 3.88 | 7.52 … 33.24 | 200 (2) | 12.31, 12.45 |
| ghostty | 39.75 | 39.08 … 40.89 | 46.75 | 39.41 ± 5.19 | 19.94 … 48.51 | 200 (2) | 39.51, 40.02 |
| kitty | 23.35 | 19.69 … 25.00 | 29.58 | 22.54 ± 5.01 | 13.02 … 42.29 | 200 (2) | 20.77, 24.67 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| ghostty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| kitty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-latency-lokyr` | 06:47:38 | 22 | done | 1.20 → 1.15 | WindowServer 34 %, wdavdaemon_unprivileged 22 %, BiomeAgent 19 % |
| `c1-r1-latency-ghostty` | 06:48:02 | 21 | done | 1.15 → 1.13 | WindowServer 22 %, BiomeAgent 16 %, coreaudiod 15 % |
| `c1-r1-latency-kitty` | 06:48:25 | 23 | done | 1.13 → 1.65 | WindowServer 24 %, BiomeAgent 17 %, MenuBarAgent 17 % |
| `c2-r1-latency-ghostty` | 06:48:50 | 21 | done | 1.65 → 1.47 | WindowServer 25 %, wdavdaemon_unprivileged 20 %, BiomeAgent 17 % |
| `c2-r1-latency-kitty` | 06:49:13 | 22 | done | 1.43 → 1.17 | WindowServer 26 %, wdavdaemon_unprivileged 20 %, BiomeAgent 17 % |
| `c2-r1-latency-lokyr` | 06:49:37 | 22 | done | 1.17 → 1.05 | WindowServer 28 %, backgroundtaskmanagementd 16 %, MenuBarAgent 14 % |
