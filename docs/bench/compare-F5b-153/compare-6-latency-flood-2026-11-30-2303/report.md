# ttybench session compare-6-latency-flood-2026-11-30-2303

Measured from 2026-11-30 23:03 to 23:06 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 |  |
| warp |  |
| terminal |  |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside flood, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 16.8 | 14.9 … 19.6 | 29.0 | 18.0 ± 6.3 | 8.2 … 34.5 | 200 (2) | 18.2, 16.1 |
| ghostty | 29.6 | 27.2 … 31.3 | 39.6 | 27.4 ± 9.0 | 8.2 … 41.9 | 200 (2) | 29.5, 29.6 |
| kitty | 100.8 | 87.5 … 131.5 | 231.0 | 117.5 ± 59.5 | 10.9 … 287.9 | 200 (2) | 97.2, 112.2 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside flood, cols 120, echo tty, jitter_ms 16.666667, keys 100, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| ghostty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| kitty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-latency-lokyr` | 23:03:47 | 27 | done | 2.96 → 3.20 | WindowServer 34 %, wdavdaemon_unprivileged 21 %, BiomeAgent 20 % |
| `c1-r1-latency-ghostty` | 23:04:16 | 26 | done | 3.20 → 3.20 | WindowServer 41 %, backupd 24 %, wdavdaemon_unprivileged 22 % |
| `c1-r1-latency-kitty` | 23:04:44 | 30 | done | 3.34 → 3.15 | WindowServer 19 %, wdavdaemon_unprivileged 18 %, MenuBarAgent 16 % |
| `c2-r1-latency-ghostty` | 23:05:16 | 26 | done | 3.15 → 3.33 | WindowServer 44 %, wdavdaemon_unprivileged 26 %, BiomeAgent 19 % |
| `c2-r1-latency-kitty` | 23:05:44 | 29 | done | 3.30 → 3.28 | WindowServer 22 %, BiomeAgent 17 %, coreaudiod 13 % |
| `c2-r1-latency-lokyr` | 23:06:16 | 27 | done | 3.18 → 2.93 | WindowServer 30 %, BiomeAgent 16 %, wdavdaemon_unprivileged 16 % |
