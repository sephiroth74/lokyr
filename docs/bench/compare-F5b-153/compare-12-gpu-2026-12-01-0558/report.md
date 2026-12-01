# ttybench session compare-12-gpu-2026-12-01-0558

Measured from 2026-12-01 06:05 to 06:08 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 12 runs: 12 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 | 3.7.9 |
| warp | 0.2026.11.18.08.17.06 |
| terminal | 2.15 (488.9) |

## gpu

### Its GPU time a second (ms/s), workload rest

`terminal_gpu_ms_per_s`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 10.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.00 | 0.00 … 0.00 | 0.00 | 0.00 ± 0.00 | 0.00 … 0.00 | 1 (1) |
| ghostty | 2.17 | 2.17 … 2.17 | 2.17 | 2.17 ± 0.00 | 2.17 … 2.17 | 1 (1) |
| kitty | 0.00 | 0.00 … 0.00 | 0.00 | 0.00 ± 0.00 | 0.00 … 0.00 | 1 (1) |
| iterm2 | 1.24 | 1.24 … 1.24 | 1.24 | 1.24 ± 0.00 | 1.24 … 1.24 | 1 (1) |
| warp | 3.79 | 3.79 … 3.79 | 3.79 | 3.79 ± 0.00 | 3.79 … 3.79 | 1 (1) |
| terminal | 0.00 | 0.00 … 0.00 | 0.00 | 0.00 ± 0.00 | 0.00 … 0.00 | 1 (1) |

### Its GPU time a second (ms/s), by lines, workload scroll

`terminal_gpu_ms_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 19.46 | 19.46 … 19.46 | 19.46 | 19.46 ± 0.00 | 19.46 … 19.46 | 1 (1) |
| ghostty | 25.49 | 25.49 … 25.49 | 25.49 | 25.49 ± 0.00 | 25.49 … 25.49 | 1 (1) |
| kitty | 34.62 | 34.62 … 34.62 | 34.62 | 34.62 ± 0.00 | 34.62 … 34.62 | 1 (1) |
| iterm2 | 25.24 | 25.24 … 25.24 | 25.24 | 25.24 ± 0.00 | 25.24 … 25.24 | 1 (1) |
| warp | 66.57 | 66.57 … 66.57 | 66.57 | 66.57 ± 0.00 | 66.57 … 66.57 | 1 (1) |
| terminal | 25.03 | 25.03 … 25.03 | 25.03 | 25.03 ± 0.00 | 25.03 … 25.03 | 1 (1) |

### WindowServer's GPU time a second (ms/s), workload rest

`window_server_gpu_ms_per_s`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 10.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.63 | 0.63 … 0.63 | 0.63 | 0.63 ± 0.00 | 0.63 … 0.63 | 1 (1) |
| ghostty | 3.30 | 3.30 … 3.30 | 3.30 | 3.30 ± 0.00 | 3.30 … 3.30 | 1 (1) |
| kitty | 0.94 | 0.94 … 0.94 | 0.94 | 0.94 ± 0.00 | 0.94 … 0.94 | 1 (1) |
| iterm2 | 1.79 | 1.79 … 1.79 | 1.79 | 1.79 ± 0.00 | 1.79 … 1.79 | 1 (1) |
| warp | 3.27 | 3.27 … 3.27 | 3.27 | 3.27 ± 0.00 | 3.27 … 3.27 | 1 (1) |
| terminal | 1.29 | 1.29 … 1.29 | 1.29 | 1.29 ± 0.00 | 1.29 … 1.29 | 1 (1) |

### WindowServer's GPU time a second (ms/s), by lines, workload scroll

`window_server_gpu_ms_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 27.03 | 27.03 … 27.03 | 27.03 | 27.03 ± 0.00 | 27.03 … 27.03 | 1 (1) |
| ghostty | 33.94 | 33.94 … 33.94 | 33.94 | 33.94 ± 0.00 | 33.94 … 33.94 | 1 (1) |
| kitty | 30.63 | 30.63 … 30.63 | 30.63 | 30.63 ± 0.00 | 30.63 … 30.63 | 1 (1) |
| iterm2 | 21.45 | 21.45 … 21.45 | 21.45 | 21.45 ± 0.00 | 21.45 … 21.45 | 1 (1) |
| warp | 55.34 | 55.34 … 55.34 | 55.34 | 55.34 ± 0.00 | 55.34 … 55.34 | 1 (1) |
| terminal | 30.91 | 30.91 … 30.91 | 30.91 | 30.91 ± 0.00 | 30.91 … 30.91 | 1 (1) |

### The GPU's power (mW), workload rest

`gpu_power_mw`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 10.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.03 | 0.03 … 0.03 | 0.03 | 0.03 ± 0.00 | 0.03 … 0.03 | 1 (1) |
| ghostty | 3.13 | 3.13 … 3.13 | 3.13 | 3.13 ± 0.00 | 3.13 … 3.13 | 1 (1) |
| kitty | 0.50 | 0.50 … 0.50 | 0.50 | 0.50 ± 0.00 | 0.50 … 0.50 | 1 (1) |
| iterm2 | 1.13 | 1.13 … 1.13 | 1.13 | 1.13 ± 0.00 | 1.13 … 1.13 | 1 (1) |
| warp | 10.10 | 10.10 … 10.10 | 10.10 | 10.10 ± 0.00 | 10.10 … 10.10 | 1 (1) |
| terminal | 1.00 | 1.00 … 1.00 | 1.00 | 1.00 ± 0.00 | 1.00 … 1.00 | 1 (1) |

### The GPU's power (mW), by lines, workload scroll

`gpu_power_mw`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 21.2 | 21.2 … 21.2 | 21.2 | 21.2 ± 0.0 | 21.2 … 21.2 | 1 (1) |
| ghostty | 35.0 | 35.0 … 35.0 | 35.0 | 35.0 ± 0.0 | 35.0 … 35.0 | 1 (1) |
| kitty | 43.2 | 43.2 … 43.2 | 43.2 | 43.2 ± 0.0 | 43.2 … 43.2 | 1 (1) |
| iterm2 | 31.4 | 31.4 … 31.4 | 31.4 | 31.4 ± 0.0 | 31.4 … 31.4 | 1 (1) |
| warp | 176.7 | 176.7 … 176.7 | 176.7 | 176.7 ± 0.0 | 176.7 … 176.7 | 1 (1) |
| terminal | 29.4 | 29.4 … 29.4 | 29.4 | 29.4 ± 0.0 | 29.4 … 29.4 | 1 (1) |

### The GPU's share of the time at work (%), workload rest

`gpu_active_percent`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 10.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.26 | 0.26 … 0.26 | 0.26 | 0.26 ± 0.00 | 0.26 … 0.26 | 1 (1) |
| ghostty | 1.05 | 1.05 … 1.05 | 1.05 | 1.05 ± 0.00 | 1.05 … 1.05 | 1 (1) |
| kitty | 0.40 | 0.40 … 0.40 | 0.40 | 0.40 ± 0.00 | 0.40 … 0.40 | 1 (1) |
| iterm2 | 0.62 | 0.62 … 0.62 | 0.62 | 0.62 ± 0.00 | 0.62 … 0.62 | 1 (1) |
| warp | 1.07 | 1.07 … 1.07 | 1.07 | 1.07 ± 0.00 | 1.07 … 1.07 | 1 (1) |
| terminal | 0.57 | 0.57 … 0.57 | 0.57 | 0.57 ± 0.00 | 0.57 … 0.57 | 1 (1) |

### The GPU's share of the time at work (%), by lines, workload scroll

`gpu_active_percent`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 3.92 | 3.92 … 3.92 | 3.92 | 3.92 ± 0.00 | 3.92 … 3.92 | 1 (1) |
| ghostty | 4.95 | 4.95 … 4.95 | 4.95 | 4.95 ± 0.00 | 4.95 … 4.95 | 1 (1) |
| kitty | 5.66 | 5.66 … 5.66 | 5.66 | 5.66 ± 0.00 | 5.66 … 5.66 | 1 (1) |
| iterm2 | 3.67 | 3.67 … 3.67 | 3.67 | 3.67 ± 0.00 | 3.67 … 3.67 | 1 (1) |
| warp | 11.08 | 11.08 … 11.08 | 11.08 | 11.08 ± 0.00 | 11.08 … 11.08 | 1 (1) |
| terminal | 4.71 | 4.71 … 4.71 | 4.71 | 4.71 ± 0.00 | 4.71 … 4.71 | 1 (1) |

### The GPU's frequency at work (MHz), workload rest

`gpu_freq_mhz`. Conditions: awake true, refresh_hz 60.0, rounds 1, seconds 10.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 338 | 338 … 338 | 338 | 338 ± 0 | 338 … 338 | 1 (1) |
| ghostty | 338 | 338 … 338 | 338 | 338 ± 0 | 338 … 338 | 1 (1) |
| kitty | 338 | 338 … 338 | 338 | 338 ± 0 | 338 … 338 | 1 (1) |
| iterm2 | 338 | 338 … 338 | 338 | 338 ± 0 | 338 … 338 | 1 (1) |
| warp | 338 | 338 … 338 | 338 | 338 ± 0 | 338 … 338 | 1 (1) |
| terminal | 338 | 338 … 338 | 338 | 338 ± 0 | 338 … 338 | 1 (1) |

### The GPU's frequency at work (MHz), by lines, workload scroll

`gpu_freq_mhz`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 338.0 | 338.0 … 338.0 | 338.0 | 338.0 ± 0.0 | 338.0 … 338.0 | 1 (1) |
| ghostty | 338.0 | 338.0 … 338.0 | 338.0 | 338.0 ± 0.0 | 338.0 … 338.0 | 1 (1) |
| kitty | 338.0 | 338.0 … 338.0 | 338.0 | 338.0 ± 0.0 | 338.0 … 338.0 | 1 (1) |
| iterm2 | 338.0 | 338.0 … 338.0 | 338.0 | 338.0 ± 0.0 | 338.0 … 338.0 | 1 (1) |
| warp | 338.0 | 338.0 … 338.0 | 338.0 | 338.0 ± 0.0 | 338.0 … 338.0 | 1 (1) |
| terminal | 338.0 | 338.0 … 338.0 | 338.0 | 338.0 ± 0.0 | 338.0 … 338.0 | 1 (1) |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-gpu-lokyr` | 06:05:16 | 15 | done | 1.83 → 1.56 | Creative Cloud 71 %, wdavdaemon_unprivileged 31 %, BiomeAgent 16 % |
| `c1-r1-gpu-ghostty` | 06:05:33 | 14 | done | 1.51 → 1.43 | wdavdaemon_unprivileged 63 %, Creative Cloud 48 %, helpd 26 % |
| `c1-r1-gpu-kitty` | 06:05:48 | 15 | done | 1.32 → 1.25 | wdavdaemon_unprivileged 16 %, Creative Cloud 15 %, BiomeAgent 15 % |
| `c1-r1-gpu-iterm2` | 06:06:05 | 15 | done | 1.25 → 1.27 | backgroundtaskmanagementd 31 %, wdavdaemon_unprivileged 19 %, BiomeAgent 18 % |
| `c1-r1-gpu-warp` | 06:06:22 | 15 | done | 1.27 → 1.56 | backgroundtaskmanagementd 44 %, wdavdaemon_unprivileged 19 %, BiomeAgent 17 % |
| `c1-r1-gpu-terminal` | 06:06:39 | 15 | done | 1.67 → 1.67 | wdavdaemon_unprivileged 18 %, WindowServer 16 % |
| `c1-r2-gpu-lokyr` | 06:06:56 | 15 | done | 1.67 → 1.59 | WindowServer 17 %, wdavdaemon_unprivileged 17 %, BiomeAgent 14 % |
| `c1-r2-gpu-ghostty` | 06:07:14 | 18 | done | 1.70 → 1.55 | wdavdaemon_unprivileged 21 %, WindowServer 17 %, MenuBarAgent 13 % |
| `c1-r2-gpu-kitty` | 06:07:34 | 15 | done | 1.55 → 2.14 | BiomeAgent 22 %, WindowServer 16 %, wdavdaemon 15 % |
| `c1-r2-gpu-iterm2` | 06:07:51 | 16 | done | 2.14 → 2.10 | backgroundtaskmanagementd 26 %, WindowServer 24 %, wdavdaemon_unprivileged 20 % |
| `c1-r2-gpu-warp` | 06:08:09 | 16 | done | 2.10 → 2.18 | wdavdaemon_unprivileged 21 %, BiomeAgent 20 %, WindowServer 18 % |
| `c1-r2-gpu-terminal` | 06:08:27 | 16 | done | 2.18 → 2.15 | wdavdaemon_unprivileged 19 %, WindowServer 17 % |
