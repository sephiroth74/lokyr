# ttybench session check

Measured from 2026-12-05 17:35 to 17:41 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612041948) |
| lokyr-b | 1.7.1 (202612051524) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2981 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3482 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 11.76 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 12.16 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0536 | 0.0545 | +0.0009 (+1.7 %) | -0.0034 … +0.0083 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2981 | 0.3482 | +0.0501 (+16.8 %) | -0.2482 … +0.3485 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0629 | 0.0603 | -0.0025 (-4.0 %) | -0.0057 … +0.0044 | within the noise |
| memory · Its memory's footprint (MiB) | 60.10 | 60.31 | +0.22 (+0.4 %) | -0.14 … +0.58 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 30.96 | 31.17 | +0.22 (+0.7 %) | -0.14 … +0.58 | within the noise |
| memory · Its memory's peak footprint (MiB) | 226.0 | 226.2 | +0.2 (+0.1 %) | -0.2 … +0.6 | within the noise |
| latency · A key to its echo (ms) | 11.76 | 12.16 | +0.41 (+3.5 %) | -0.04 … +0.91 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.37 | 49.04 | -0.32 (-0.7 %) | -1.98 … +3.17 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.48 | 2.50 | +0.02 (+0.8 %) | -0.02 … +0.06 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 292.5 | 295.7 | +3.2 (+1.1 %) | -24.9 … +31.2 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 226.2 | 225.6 | -0.6 (-0.3 %) | -3.2 … +1.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 292.2 | 295.2 | +3.0 (+1.0 %) | -25.0 … +31.0 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 225.1 | 224.9 | -0.2 (-0.1 %) | -2.4 … +2.0 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0536 | 0.0480 … 0.0573 | 0.0601 | 0.0484 ± 0.0138 | 0.0137 … 0.0603 | 20 (2) | 0.0539, 0.0536 |
| lokyr-b | 0.0545 | 0.0532 … 0.0576 | 0.0598 | 0.0521 ± 0.0109 | 0.0167 … 0.0654 | 20 (2) | 0.0555, 0.0540 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4968 | 0.9936 | 0.2981 ± 0.4671 | 0.0000 … 0.9936 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9936 | 0.9975 | 0.3482 ± 0.4869 | 0.0000 … 0.9986 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0629 | 0.0586 … 0.0658 | 0.0705 | 0.0594 ± 0.0169 | 0.0287 … 0.1064 | 20 (2) | 0.0629, 0.0628 |
| lokyr-b | 0.0603 | 0.0588 … 0.0667 | 0.0754 | 0.0638 ± 0.0191 | 0.0363 … 0.1350 | 20 (2) | 0.0612, 0.0594 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.10 | 59.99 … 60.21 | 60.19 | 60.10 ± 0.15 | 59.99 … 60.21 | 2 (2) | 59.99, 60.21 |
| lokyr-b | 60.31 | 60.06 … 60.56 | 60.54 | 60.31 ± 0.35 | 60.06 … 60.56 | 2 (2) | 60.06, 60.56 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.96 | 30.85 … 31.06 | 31.05 | 30.96 ± 0.15 | 30.85 … 31.06 | 2 (2) | 30.85, 31.06 |
| lokyr-b | 31.17 | 30.92 … 31.42 | 31.40 | 31.17 ± 0.35 | 30.92 … 31.42 | 2 (2) | 30.92, 31.42 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.0 | 225.9 … 226.2 | 226.2 | 226.0 ± 0.2 | 225.9 … 226.2 | 2 (2) | 225.9, 226.2 |
| lokyr-b | 226.2 | 226.0 … 226.5 | 226.5 | 226.2 ± 0.4 | 226.0 … 226.5 | 2 (2) | 226.0, 226.5 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.76 | 11.48 … 12.09 | 14.62 | 12.29 ± 2.94 | 7.14 … 28.77 | 100 (2) | 11.89, 11.69 |
| lokyr-b | 12.16 | 11.82 … 12.54 | 16.08 | 12.64 ± 2.42 | 9.78 … 30.25 | 100 (2) | 12.28, 12.14 |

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
| lokyr-a | 49.37 | 48.34 … 50.59 | 62.27 | 49.99 ± 8.25 | 17.52 … 79.25 | 238 (2) | 49.32, 49.37 |
| lokyr-b | 49.04 | 47.86 … 52.73 | 61.71 | 49.95 ± 7.77 | 32.38 … 71.01 | 238 (2) | 49.20, 48.78 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.48 | 2.46 … 2.49 | 2.49 | 2.48 ± 0.02 | 2.46 … 2.49 | 2 (2) | 2.46, 2.49 |
| lokyr-b | 2.50 | 2.48 … 2.52 | 2.52 | 2.50 ± 0.03 | 2.48 … 2.52 | 2 (2) | 2.52, 2.48 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 292.5 | 277.6 … 307.4 | 305.9 | 292.5 ± 21.1 | 277.6 … 307.4 | 2 (2) | 307.4, 277.6 |
| lokyr-b | 295.7 | 282.5 … 308.8 | 307.5 | 295.7 ± 18.6 | 282.5 … 308.8 | 2 (2) | 282.5, 308.8 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.2 | 225.8 … 226.7 | 226.7 | 226.2 ± 0.6 | 225.8 … 226.7 | 2 (2) | 225.8, 226.7 |
| lokyr-b | 225.6 | 223.5 … 227.7 | 227.5 | 225.6 ± 3.0 | 223.5 … 227.7 | 2 (2) | 227.7, 223.5 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 292.2 | 277.3 … 307.0 | 305.6 | 292.2 ± 21.1 | 277.3 … 307.0 | 2 (2) | 307.0, 277.3 |
| lokyr-b | 295.2 | 282.1 … 308.2 | 306.9 | 295.2 ± 18.5 | 282.1 … 308.2 | 2 (2) | 282.1, 308.2 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 225.1 | 224.7 … 225.5 | 225.5 | 225.1 ± 0.6 | 224.7 … 225.5 | 2 (2) | 224.7, 225.5 |
| lokyr-b | 224.9 | 223.1 … 226.7 | 226.5 | 224.9 ± 2.5 | 223.1 … 226.7 | 2 (2) | 226.7, 223.1 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 17:35:18 | 31 | done | 2.38 → 1.80 | Code Helper (Renderer) 26 %, WindowServer 19 %, wdavdaemon_unprivileged 18 % |
| `c1-r1-idle-lokyr-b` | 17:35:50 | 31 | done | 1.80 → 2.00 | Code Helper (Renderer) 26 %, WindowServer 20 %, BiomeAgent 16 % |
| `c1-r2-memory-lokyr-a` | 17:36:23 | 18 | done | 1.92 → 1.64 | wdavdaemon 28 %, wdavdaemon_unprivileged 26 %, Code Helper (Renderer) 21 % |
| `c1-r2-memory-lokyr-b` | 17:36:43 | 18 | done | 1.58 → 1.61 | MenuBarAgent 12 %, WindowServer 11 % |
| `c1-r3-latency-lokyr-a` | 17:37:03 | 14 | done | 1.56 → 1.55 | Code Helper (Renderer) 83 %, WindowServer 27 %, wdavdaemon_unprivileged 17 % |
| `c1-r3-latency-lokyr-b` | 17:37:20 | 14 | done | 1.42 → 1.31 | WindowServer 12 % |
| `c1-r4-scroll-lokyr-a` | 17:37:36 | 10 | done | 1.31 → 1.26 | WindowServer 24 %, MenuBarAgent 18 %, Code Helper (Renderer) 18 % |
| `c1-r4-scroll-lokyr-b` | 17:37:49 | 10 | done | 1.26 → 1.50 | Code Helper (Renderer) 111 %, WindowServer 25 %, MenuBarAgent 18 % |
| `c1-r5-throughput-lokyr-a` | 17:38:01 | 2 | done | 1.50 → 1.50 | WindowServer 40 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c1-r5-throughput-lokyr-b` | 17:38:05 | 2 | done | 1.54 → 1.54 | WindowServer 40 %, Code Helper (Renderer) 24 %, BiomeAgent 16 % |
| `c1-r6-throughput-lokyr-a` | 17:38:09 | 1 | done | 1.50 → 1.50 | WindowServer 32 % |
| `c1-r6-throughput-lokyr-b` | 17:38:12 | 1 | done | 1.50 → 1.50 | WindowServer 37 %, Code Helper (Renderer) 19 %, MenuBarAgent 15 % |
| `c2-r1-idle-lokyr-b` | 17:38:15 | 31 | done | 1.46 → 1.20 | Code Helper (Renderer) 19 %, WindowServer 17 %, MenuBarAgent 17 % |
| `c2-r1-idle-lokyr-a` | 17:38:48 | 31 | done | 1.20 → 1.04 | MenuBarAgent 16 %, Code Helper (Renderer) 16 %, WindowServer 15 % |
| `c2-r2-memory-lokyr-b` | 17:39:21 | 18 | done | 1.12 → 1.25 | wdavdaemon_unprivileged 30 %, Code Helper (Renderer) 23 %, wdavdaemon 22 % |
| `c2-r2-memory-lokyr-a` | 17:39:41 | 18 | done | 1.31 → 1.39 | MenuBarAgent 16 %, Code Helper (Renderer) 15 %, wdavdaemon_unprivileged 14 % |
| `c2-r3-latency-lokyr-b` | 17:40:01 | 14 | done | 1.44 → 2.15 | WindowServer 25 %, Code Helper (Renderer) 22 %, BiomeAgent 17 % |
| `c2-r3-latency-lokyr-a` | 17:40:17 | 14 | done | 2.15 → 2.03 | Code Helper (Renderer) 114 %, WindowServer 26 %, wdavdaemon_unprivileged 20 % |
| `c2-r4-scroll-lokyr-b` | 17:40:34 | 10 | done | 2.03 → 2.25 | netext 24 %, WindowServer 14 % |
| `c2-r4-scroll-lokyr-a` | 17:40:46 | 11 | done | 2.15 → 2.13 | wdavdaemon_unprivileged 81 %, WindowServer 27 %, Code Helper (Renderer) 20 % |
| `c2-r5-throughput-lokyr-b` | 17:40:59 | 2 | done | 2.13 → 1.96 | WindowServer 42 %, MenuBarAgent 17 %, Code Helper (Renderer) 15 % |
| `c2-r5-throughput-lokyr-a` | 17:41:03 | 2 | done | 1.96 → 1.96 | Google Chrome Helper (Aperitif Renderer) 70 %, WindowServer 45 %, Code Helper (Renderer) 24 % |
| `c2-r6-throughput-lokyr-b` | 17:41:07 | 1 | done | 1.96 → 1.96 | WindowServer 38 %, Code Helper (Renderer) 21 %, wdavdaemon_unprivileged 19 % |
| `c2-r6-throughput-lokyr-a` | 17:41:10 | 1 | done | 1.96 → 1.81 | WindowServer 42 %, netext 17 %, MenuBarAgent 16 % |
