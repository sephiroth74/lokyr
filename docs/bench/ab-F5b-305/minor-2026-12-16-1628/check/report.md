# ttybench session check

Measured from 2026-12-16 16:28 to 16:34 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.1 (202612121604) |
| lokyr-b | 1.8.1 (202612161419) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3977 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3979 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 11.61 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.61 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0533 | 0.0529 | -0.0004 (-0.8 %) | -0.0051 … +0.0033 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3977 | 0.3979 | +0.0003 (+0.1 %) | -0.4464 … +0.3985 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0621 | 0.0609 | -0.0012 (-1.9 %) | -0.0078 … +0.0096 | within the noise |
| memory · Its memory's footprint (MiB) | 59.86 | 60.14 | +0.28 (+0.5 %) | +0.16 … +0.41 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 30.72 | 31.00 | +0.28 (+0.9 %) | +0.16 … +0.41 | **worse** |
| memory · Its memory's peak footprint (MiB) | 221.8 | 222.1 | +0.3 (+0.2 %) | +0.2 … +0.5 | **worse** |
| latency · A key to its echo (ms) | 11.61 | 11.61 | +0.00 (+0.0 %) | -0.72 … +0.57 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.67 | 48.94 | -0.73 (-1.5 %) | -2.61 … +1.83 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.49 | 2.49 | +0.01 (+0.2 %) | -0.04 … +0.05 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 320.8 | 330.0 | +9.2 (+2.9 %) | +7.2 … +11.1 | better |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 236.9 | 226.4 | -10.5 (-4.5 %) | -18.0 … -3.1 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 320.1 | 329.2 | +9.1 (+2.8 %) | +7.2 … +11.1 | better |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 235.7 | 225.3 | -10.4 (-4.4 %) | -17.7 … -3.1 | **worse** |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0533 | 0.0514 … 0.0575 | 0.0676 | 0.0528 ± 0.0107 | 0.0252 … 0.0702 | 20 (2) | 0.0527, 0.0543 |
| lokyr-b | 0.0529 | 0.0517 … 0.0559 | 0.0688 | 0.0525 ± 0.0121 | 0.0212 … 0.0713 | 20 (2) | 0.0526, 0.0534 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 20 (2) | 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 20 (2) | 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0000 | 0.0000 … 0.9931 | 1.0458 | 0.3977 ± 0.5946 | 0.0000 … 1.9863 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9931 | 1.0465 | 0.3979 ± 0.5954 | 0.0000 … 1.9928 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0621 | 0.0596 … 0.0687 | 0.0796 | 0.0628 ± 0.0125 | 0.0309 … 0.0807 | 20 (2) | 0.0617, 0.0621 |
| lokyr-b | 0.0609 | 0.0587 … 0.0716 | 0.0804 | 0.0633 ± 0.0124 | 0.0275 … 0.0847 | 20 (2) | 0.0603, 0.0617 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.86 | 59.74 … 59.99 | 59.97 | 59.86 ± 0.18 | 59.74 … 59.99 | 2 (2) | 59.99, 59.74 |
| lokyr-b | 60.14 | 60.14 … 60.14 | 60.14 | 60.14 ± 0.00 | 60.14 … 60.14 | 2 (2) | 60.14, 60.14 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.72 | 30.60 … 30.85 | 30.83 | 30.72 ± 0.18 | 30.60 … 30.85 | 2 (2) | 30.85, 30.60 |
| lokyr-b | 31.00 | 31.00 … 31.00 | 31.00 | 31.00 ± 0.00 | 31.00 … 31.00 | 2 (2) | 31.00, 31.00 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 221.8 | 221.7 … 221.9 | 221.9 | 221.8 ± 0.2 | 221.7 … 221.9 | 2 (2) | 221.9, 221.7 |
| lokyr-b | 222.1 | 222.1 … 222.2 | 222.2 | 222.1 ± 0.1 | 222.1 … 222.2 | 2 (2) | 222.2, 222.1 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.61 | 11.25 … 12.26 | 20.18 | 12.83 ± 4.17 | 7.91 … 33.62 | 100 (2) | 11.33, 11.97 |
| lokyr-b | 11.61 | 11.38 … 11.97 | 21.18 | 12.76 ± 3.95 | 7.75 … 30.34 | 100 (2) | 11.81, 11.53 |

### Keys of no echo seen (keys)

`missed_keys`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 2 (2) | 0, 0 |

## scroll

### Frames a second that moved the text (frames/s)

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 2 (2) | 20, 20 |
| lokyr-b | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 2 (2) | 20, 20 |

### The gap between two frames (ms)

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 49.67 | 48.05 … 50.57 | 62.27 | 49.92 ± 8.25 | 30.07 … 68.87 | 238 (2) | 49.58, 50.17 |
| lokyr-b | 48.94 | 47.33 … 51.16 | 61.99 | 49.79 ± 8.37 | 19.96 … 72.49 | 238 (2) | 48.30, 50.33 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.49 | 2.48 … 2.49 | 2.49 | 2.49 ± 0.01 | 2.48 … 2.49 | 2 (2) | 2.49, 2.48 |
| lokyr-b | 2.49 | 2.46 … 2.52 | 2.52 | 2.49 ± 0.05 | 2.46 … 2.52 | 2 (2) | 2.46, 2.52 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 320.8 | 319.2 … 322.4 | 322.2 | 320.8 ± 2.3 | 319.2 … 322.4 | 2 (2) | 322.4, 319.2 |
| lokyr-b | 330.0 | 329.6 … 330.3 | 330.3 | 330.0 ± 0.5 | 329.6 … 330.3 | 2 (2) | 330.3, 329.6 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 236.9 | 235.5 … 238.4 | 238.2 | 236.9 ± 2.0 | 235.5 … 238.4 | 2 (2) | 235.5, 238.4 |
| lokyr-b | 226.4 | 220.4 … 232.4 | 231.8 | 226.4 ± 8.5 | 220.4 … 232.4 | 2 (2) | 220.4, 232.4 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 320.1 | 318.5 … 321.6 | 321.5 | 320.1 ± 2.2 | 318.5 … 321.6 | 2 (2) | 321.6, 318.5 |
| lokyr-b | 329.2 | 328.8 … 329.6 | 329.5 | 329.2 ± 0.5 | 328.8 … 329.6 | 2 (2) | 329.6, 328.8 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 235.7 | 234.3 … 237.0 | 236.8 | 235.7 ± 1.9 | 234.3 … 237.0 | 2 (2) | 234.3, 237.0 |
| lokyr-b | 225.3 | 219.3 … 231.3 | 230.7 | 225.3 ± 8.5 | 219.3 … 231.3 | 2 (2) | 219.3, 231.3 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 16:28:18 | 31 | done | 8.89 → 5.85 | wdavdaemon_unprivileged 24 %, BiomeAgent 15 %, WindowServer 14 % |
| `c1-r1-idle-lokyr-b` | 16:28:51 | 31 | done | 5.47 → 3.64 | wdavdaemon_unprivileged 18 %, WindowServer 14 %, osascript 14 % |
| `c1-r2-memory-lokyr-a` | 16:29:24 | 18 | done | 3.64 → 2.81 | BiomeAgent 16 %, WindowServer 12 % |
| `c1-r2-memory-lokyr-b` | 16:29:44 | 18 | done | 2.81 → 2.58 | WindowServer 27 %, wdavdaemon_unprivileged 17 %, BiomeAgent 15 % |
| `c1-r3-latency-lokyr-a` | 16:30:04 | 14 | done | 2.58 → 2.36 | WindowServer 26 %, wdavdaemon_unprivileged 14 %, coreaudiod 11 % |
| `c1-r3-latency-lokyr-b` | 16:30:20 | 15 | done | 2.36 → 1.99 | WindowServer 24 %, coreaudiod 16 %, BiomeAgent 16 % |
| `c1-r4-scroll-lokyr-a` | 16:30:37 | 11 | done | 1.83 → 1.77 | WindowServer 25 %, wdavdaemon_unprivileged 16 %, BiomeAgent 16 % |
| `c1-r4-scroll-lokyr-b` | 16:30:49 | 11 | done | 1.77 → 1.73 | WindowServer 30 %, Google Chrome Helper (Aperitif Renderer) 24 %, BiomeAgent 20 % |
| `c1-r5-throughput-lokyr-a` | 16:31:02 | 2 | done | 1.68 → 1.68 | WindowServer 25 % |
| `c1-r5-throughput-lokyr-b` | 16:31:06 | 2 | done | 1.62 → 1.62 | WindowServer 26 %, BiomeAgent 13 %, wdavdaemon_unprivileged 13 % |
| `c1-r6-throughput-lokyr-a` | 16:31:10 | 1 | done | 1.62 → 1.81 | WindowServer 27 %, BiomeAgent 18 %, wdavdaemon_unprivileged 17 % |
| `c1-r6-throughput-lokyr-b` | 16:31:14 | 1 | done | 1.81 → 1.81 | WindowServer 26 %, Vorssaint 22 %, wdavdaemon_unprivileged 16 % |
| `c2-r1-idle-lokyr-b` | 16:31:17 | 31 | done | 1.83 → 1.65 | wdavdaemon_unprivileged 18 %, WindowServer 16 %, BiomeAgent 16 % |
| `c2-r1-idle-lokyr-a` | 16:31:50 | 31 | done | 1.65 → 1.39 | WindowServer 14 %, BiomeAgent 14 % |
| `c2-r2-memory-lokyr-b` | 16:32:23 | 18 | done | 1.28 → 1.35 | wdavdaemon_unprivileged 17 %, BiomeAgent 16 %, WindowServer 11 % |
| `c2-r2-memory-lokyr-a` | 16:32:43 | 18 | done | 1.32 → 1.25 | wdavdaemon_unprivileged 15 %, BiomeAgent 14 %, WindowServer 11 % |
| `c2-r3-latency-lokyr-b` | 16:33:03 | 15 | done | 1.47 → 1.68 | Google Chrome Helper (Aperitif Renderer) 72 %, WindowServer 23 %, wdavdaemon_unprivileged 20 % |
| `c2-r3-latency-lokyr-a` | 16:33:20 | 15 | done | 1.68 → 1.38 | WindowServer 26 %, backgroundtaskmanagementd 15 %, wdavdaemon_unprivileged 15 % |
| `c2-r4-scroll-lokyr-b` | 16:33:36 | 11 | done | 1.38 → 1.24 | WindowServer 25 %, wdavdaemon_unprivileged 17 %, BiomeAgent 14 % |
| `c2-r4-scroll-lokyr-a` | 16:33:49 | 11 | done | 1.30 → 1.33 | WindowServer 24 %, wdavdaemon_unprivileged 18 %, wdavdaemon_enterprise 12 % |
| `c2-r5-throughput-lokyr-b` | 16:34:02 | 2 | done | 1.33 → 1.38 | WindowServer 30 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c2-r5-throughput-lokyr-a` | 16:34:05 | 2 | done | 1.38 → 1.38 | WindowServer 28 %, wdavdaemon_unprivileged 14 %, BiomeAgent 11 % |
| `c2-r6-throughput-lokyr-b` | 16:34:09 | 1 | done | 1.35 → 1.35 | WindowServer 26 %, wdavdaemon_unprivileged 20 %, BiomeAgent 17 % |
| `c2-r6-throughput-lokyr-a` | 16:34:13 | 1 | done | 1.35 → 1.64 | WindowServer 28 %, wdavdaemon_unprivileged 18 %, BiomeAgent 18 % |
