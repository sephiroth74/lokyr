# ttybench session scenario-four-panes-2026-12-02-1842

Measured from 2026-12-02 18:42 to 18:56 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-b-plain | 1.6.2 (202612021602) |
| lokyr-b-cards | 1.6.2 (202612021602) |

## Budgets

4 held, 2 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-b-plain | 3.38 /s | ≤ 0.5 /s | ✘ not held |
| idle · Interrupt wakeups a second, its mean | lokyr-b-cards | 3.38 /s | ≤ 0.5 /s | ✘ not held |
| idle · Interrupt wakeups a second, its mean | lokyr-b-cards against lokyr-b-plain | +0.01 /s (+0.2 %), 95 % -0.17 … +0.18 | ≤ +0.1 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b-plain | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b-cards | 0 /s | ≤ 0 /s | ✔ held |
| scroll · A frame's time on the CPU, its median | lokyr-b-cards against lokyr-b-plain | +0.13 ms (+4.9 %), 95 % +0.04 … +0.18 | ≤ +5 % | ✔ held |

## A/B: lokyr-b-cards against lokyr-b-plain

Each metric's median of A, lokyr-b-plain, and of B, lokyr-b-cards, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.258 | 0.260 | +0.002 (+0.9 %) | -0.008 … +0.013 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 3.38 | 3.38 | +0.01 (+0.2 %) | -0.17 … +0.18 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.519 | 0.525 | +0.006 (+1.1 %) | -0.005 … +0.016 | within the noise |
| memory · Its memory's footprint (MiB) | 87.82 | 88.10 | +0.28 (+0.3 %) | -0.10 … +0.38 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 58.68 | 58.96 | +0.28 (+0.5 %) | -0.10 … +0.38 | within the noise |
| memory · Its memory's peak footprint (MiB) | 249.9 | 254.1 | +4.2 (+1.7 %) | +4.0 … +4.4 | **worse** |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.76 | 48.84 | -0.92 (-1.9 %) | -2.24 … +1.32 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.72 | 2.85 | +0.13 (+4.9 %) | +0.04 … +0.18 | **worse** |
| gpu · Its GPU time a second (ms/s) | 19.41 | 48.17 | +28.76 (+148.2 %) | +26.24 … +29.27 | **worse** |
| gpu · WindowServer's GPU time a second (ms/s) | 18.77 | 7.52 | -11.25 (-59.9 %) | -12.56 … -3.08 | better |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 0.258 | 0.251 … 0.262 | 0.312 | 0.258 ± 0.034 | 0.185 … 0.510 | 120 (4) | 0.258, 0.260, 0.261, 0.251 |
| lokyr-b-cards | 0.260 | 0.250 … 0.268 | 0.291 | 0.260 ± 0.030 | 0.213 … 0.440 | 120 (4) | 0.249, 0.263, 0.267, 0.263 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |
| lokyr-b-cards | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 2.99 | 2.98 … 2.99 | 3.99 | 3.38 ± 0.61 | 1.99 … 5.95 | 120 (4) | 2.98, 2.99, 2.98, 2.99 |
| lokyr-b-cards | 2.98 | 2.98 … 2.99 | 3.99 | 3.38 ± 0.58 | 2.96 … 5.96 | 120 (4) | 2.98, 2.98, 2.99, 2.98 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 0.519 | 0.512 … 0.525 | 0.658 | 0.536 ± 0.076 | 0.355 … 1.012 | 120 (4) | 0.523, 0.521, 0.513, 0.521 |
| lokyr-b-cards | 0.525 | 0.517 … 0.534 | 0.643 | 0.539 ± 0.052 | 0.473 … 0.757 | 120 (4) | 0.522, 0.524, 0.522, 0.535 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 87.82 | 87.72 … 88.07 | 88.03 | 87.86 ± 0.15 | 87.72 … 88.07 | 4 (4) | 88.07, 87.72, 87.83, 87.80 |
| lokyr-b-cards | 88.10 | 87.79 … 88.15 | 88.14 | 88.03 ± 0.17 | 87.79 … 88.15 | 4 (4) | 88.08, 88.11, 87.79, 88.15 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 58.68 | 58.58 … 58.93 | 58.89 | 58.72 ± 0.15 | 58.58 … 58.93 | 4 (4) | 58.93, 58.58, 58.69, 58.66 |
| lokyr-b-cards | 58.96 | 58.65 … 59.00 | 59.00 | 58.89 ± 0.17 | 58.65 … 59.00 | 4 (4) | 58.94, 58.97, 58.65, 59.00 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 249.9 | 249.7 … 250.0 | 250.0 | 249.9 ± 0.1 | 249.7 … 250.0 | 4 (4) | 250.0, 249.7, 249.9, 249.8 |
| lokyr-b-cards | 254.1 | 253.9 … 254.2 | 254.2 | 254.1 ± 0.1 | 253.9 … 254.2 | 4 (4) | 254.1, 254.1, 253.9, 254.2 |

## scroll

### Frames a second that moved the text (frames/s)

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-b-cards | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |

### The gap between two frames (ms)

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 49.76 | 48.39 … 50.60 | 63.87 | 49.89 ± 8.77 | 9.74 … 70.40 | 796 (4) | 50.50, 48.80, 49.86, 48.93 |
| lokyr-b-cards | 48.84 | 47.83 … 50.66 | 62.46 | 49.97 ± 8.60 | 26.78 … 72.81 | 796 (4) | 50.66, 48.64, 50.45, 47.75 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 2.72 | 2.67 … 2.82 | 2.80 | 2.73 ± 0.06 | 2.67 … 2.82 | 4 (4) | 2.71, 2.73, 2.67, 2.82 |
| lokyr-b-cards | 2.85 | 2.82 … 2.86 | 2.86 | 2.85 ± 0.02 | 2.82 … 2.86 | 4 (4) | 2.85, 2.86, 2.82, 2.86 |

## gpu

### Its GPU time a second (ms/s)

`terminal_gpu_ms_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 19.41 | 19.19 … 19.49 | 19.49 | 19.37 ± 0.14 | 19.19 … 19.49 | 4 (4) | 19.49, 19.46, 19.36, 19.19 |
| lokyr-b-cards | 48.17 | 45.64 … 48.63 | 48.60 | 47.65 ± 1.37 | 45.64 … 48.63 | 4 (4) | 48.63, 47.89, 48.44, 45.64 |

### WindowServer's GPU time a second (ms/s)

`window_server_gpu_ms_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-plain | 18.77 | 18.70 … 20.13 | 19.93 | 19.09 ± 0.69 | 18.70 … 20.13 | 4 (4) | 18.80, 20.13, 18.70, 18.74 |
| lokyr-b-cards | 7.52 | 6.91 … 15.69 | 14.50 | 9.41 ± 4.20 | 6.91 … 15.69 | 4 (4) | 7.32, 7.73, 6.91, 15.69 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-b-plain` | 18:42:27 | 51 | done | 4.82 → 2.78 | Code Helper (Renderer) 23 %, WindowServer 20 %, BiomeAgent 20 % |
| `c1-r1-idle-lokyr-b-cards` | 18:43:20 | 51 | done | 2.72 → 2.30 | Storage 34 %, WindowServer 23 %, Code Helper (Renderer) 18 % |
| `c1-r2-memory-lokyr-b-plain` | 18:44:14 | 18 | done | 2.30 → 2.49 | wdavdaemon_unprivileged 30 %, Storage 25 %, WindowServer 22 % |
| `c1-r2-memory-lokyr-b-cards` | 18:44:34 | 18 | done | 2.49 → 2.68 | Code Helper (Renderer) 53 %, Storage 47 %, WindowServer 23 % |
| `c1-r3-scroll-lokyr-b-plain` | 18:44:54 | 15 | done | 2.68 → 3.06 | WindowServer 26 %, Code Helper (Renderer) 20 %, wdavdaemon_unprivileged 18 % |
| `c1-r3-scroll-lokyr-b-cards` | 18:45:11 | 15 | done | 2.90 → 2.63 | Code Helper (Renderer) 60 %, WindowServer 24 %, netext 20 % |
| `c1-r4-gpu-lokyr-b-plain` | 18:45:28 | 16 | done | 2.63 → 2.61 | Storage 70 %, WindowServer 24 %, Code Helper (Renderer) 21 % |
| `c1-r4-gpu-lokyr-b-cards` | 18:45:46 | 14 | done | 2.48 → 2.24 | netext 38 %, WindowServer 25 %, BiomeAgent 17 % |
| `c2-r1-idle-lokyr-b-cards` | 18:46:02 | 51 | done | 2.24 → 2.05 | WindowServer 23 %, wdavdaemon_unprivileged 18 %, MenuBarAgent 15 % |
| `c2-r1-idle-lokyr-b-plain` | 18:46:55 | 51 | done | 1.97 → 1.48 | netext 39 %, WindowServer 20 %, Code Helper (Renderer) 18 % |
| `c2-r2-memory-lokyr-b-cards` | 18:47:49 | 18 | done | 1.48 → 1.41 | Code Helper (Renderer) 59 %, WindowServer 24 %, wdavdaemon_unprivileged 13 % |
| `c2-r2-memory-lokyr-b-plain` | 18:48:09 | 18 | done | 1.41 → 1.35 | wdavdaemon_unprivileged 22 %, WindowServer 21 %, Code Helper (Renderer) 13 % |
| `c2-r3-scroll-lokyr-b-cards` | 18:48:29 | 15 | done | 1.35 → 1.34 | Code Helper (Renderer) 62 %, Storage 36 %, WindowServer 28 % |
| `c2-r3-scroll-lokyr-b-plain` | 18:48:46 | 15 | done | 1.31 → 1.41 | WindowServer 28 %, wdavdaemon_unprivileged 18 %, Code Helper (Renderer) 17 % |
| `c2-r4-gpu-lokyr-b-cards` | 18:49:03 | 15 | done | 1.38 → 1.80 | Code Helper (Renderer) 60 %, WindowServer 26 %, netext 21 % |
| `c2-r4-gpu-lokyr-b-plain` | 18:49:19 | 14 | done | 1.80 → 1.86 | WindowServer 23 %, Code Helper (Renderer) 16 %, wdavdaemon_unprivileged 14 % |
| `c3-r1-idle-lokyr-b-plain` | 18:49:36 | 51 | done | 1.95 → 2.14 | Code Helper (Renderer) 106 %, Storage 62 %, wdavdaemon_unprivileged 20 % |
| `c3-r1-idle-lokyr-b-cards` | 18:50:29 | 51 | done | 2.14 → 1.50 | wdavdaemon_unprivileged 127 %, Code Helper (Renderer) 74 %, wdavdaemon 30 % |
| `c3-r2-memory-lokyr-b-plain` | 18:51:22 | 18 | done | 1.46 → 1.29 |  |
| `c3-r2-memory-lokyr-b-cards` | 18:51:42 | 18 | done | 1.27 → 1.21 | BiomeAgent 22 %, wdavdaemon_unprivileged 20 %, WindowServer 19 % |
| `c3-r3-scroll-lokyr-b-plain` | 18:52:03 | 15 | done | 1.19 → 1.29 | WindowServer 27 %, Code Helper (Renderer) 18 %, coreaudiod 16 % |
| `c3-r3-scroll-lokyr-b-cards` | 18:52:19 | 15 | done | 1.29 → 1.15 | netext 30 %, WindowServer 27 %, Code Helper (Renderer) 26 % |
| `c3-r4-gpu-lokyr-b-plain` | 18:52:36 | 15 | done | 1.15 → 1.61 | Storage 31 %, WindowServer 27 %, wdavdaemon_unprivileged 21 % |
| `c3-r4-gpu-lokyr-b-cards` | 18:52:53 | 14 | done | 1.56 → 1.44 | netext 37 %, WindowServer 22 %, wdavdaemon_unprivileged 19 % |
| `c4-r1-idle-lokyr-b-cards` | 18:53:09 | 51 | done | 1.44 → 1.26 | Code Helper (Renderer) 20 %, WindowServer 19 %, wdavdaemon_unprivileged 19 % |
| `c4-r1-idle-lokyr-b-plain` | 18:54:03 | 51 | done | 1.32 → 1.26 | Code Helper (Renderer) 32 %, WindowServer 24 %, Code Helper (Renderer) 18 % |
| `c4-r2-memory-lokyr-b-cards` | 18:54:56 | 18 | done | 1.26 → 1.34 | Figma Helper (Renderer) 21 %, WindowServer 19 %, BiomeAgent 18 % |
| `c4-r2-memory-lokyr-b-plain` | 18:55:16 | 18 | done | 1.34 → 1.24 | duetexpertd 90 %, siriknowledged 45 %, linkd 42 % |
| `c4-r3-scroll-lokyr-b-cards` | 18:55:36 | 15 | done | 1.24 → 1.34 | siriactionsd 79 %, Storage 28 %, WindowServer 28 % |
| `c4-r3-scroll-lokyr-b-plain` | 18:55:53 | 15 | done | 1.39 → 1.66 | WindowServer 33 %, MenuBarAgent 23 %, coreaudiod 17 % |
| `c4-r4-gpu-lokyr-b-cards` | 18:56:10 | 15 | done | 1.66 → 1.44 | Code Helper (Renderer) 45 %, WindowServer 29 %, wdavdaemon_unprivileged 15 % |
| `c4-r4-gpu-lokyr-b-plain` | 18:56:27 | 14 | done | 1.44 → 1.65 | netext 32 %, WindowServer 23 %, wdavdaemon_unprivileged 20 % |
