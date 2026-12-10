# ttybench session check

Measured from 2026-12-09 18:25 to 18:31 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612042241) |
| lokyr-b | 1.7.1 (202612091320) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3481 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3976 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 12.55 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 12.58 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0601 | 0.0576 | -0.0026 (-4.3 %) | -0.0069 … +0.0028 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3481 | 0.3976 | +0.0495 (+14.2 %) | -0.2987 … +0.4471 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0640 | 0.0633 | -0.0007 (-1.1 %) | -0.0053 … +0.0055 | within the noise |
| memory · Its memory's footprint (MiB) | 59.83 | 60.42 | +0.59 (+1.0 %) | +0.22 … +0.95 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 30.69 | 31.28 | +0.59 (+1.9 %) | +0.22 … +0.95 | **worse** |
| memory · Its memory's peak footprint (MiB) | 225.8 | 226.6 | +0.8 (+0.3 %) | +0.6 … +1.0 | **worse** |
| latency · A key to its echo (ms) | 12.55 | 12.58 | +0.03 (+0.2 %) | -0.73 … +0.75 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.40 | 50.18 | +0.78 (+1.6 %) | -3.73 … +3.35 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.68 | 2.74 | +0.07 (+2.5 %) | -0.09 … +0.22 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 307.0 | 303.7 | -3.3 (-1.1 %) | -5.4 … -1.3 | **worse** |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 212.7 | 212.8 | +0.2 (+0.1 %) | -10.5 … +10.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 306.5 | 303.2 | -3.3 (-1.1 %) | -5.4 … -1.2 | **worse** |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 211.9 | 212.1 | +0.2 (+0.1 %) | -10.4 … +10.8 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0601 | 0.0547 … 0.0624 | 0.0674 | 0.0579 ± 0.0113 | 0.0289 … 0.0788 | 20 (2) | 0.0606, 0.0582 |
| lokyr-b | 0.0576 | 0.0537 … 0.0619 | 0.0665 | 0.0561 ± 0.0124 | 0.0302 … 0.0888 | 20 (2) | 0.0560, 0.0580 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.9936 | 0.9960 | 0.3481 ± 0.4867 | 0.0000 … 0.9968 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9935 | 1.0457 | 0.3976 ± 0.5947 | 0.0000 … 1.9882 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0640 | 0.0605 … 0.0687 | 0.0929 | 0.0674 ± 0.0242 | 0.0303 … 0.1538 | 20 (2) | 0.0660, 0.0626 |
| lokyr-b | 0.0633 | 0.0620 … 0.0695 | 0.0861 | 0.0629 ± 0.0159 | 0.0308 … 0.0921 | 20 (2) | 0.0645, 0.0629 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 59.83 | 59.71 … 59.96 | 59.94 | 59.83 ± 0.18 | 59.71 … 59.96 | 2 (2) | 59.71, 59.96 |
| lokyr-b | 60.42 | 60.17 … 60.66 | 60.63 | 60.42 ± 0.34 | 60.17 … 60.66 | 2 (2) | 60.66, 60.17 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 30.69 | 30.56 … 30.81 | 30.80 | 30.69 ± 0.18 | 30.56 … 30.81 | 2 (2) | 30.56, 30.81 |
| lokyr-b | 31.28 | 31.03 … 31.52 | 31.49 | 31.28 ± 0.34 | 31.03 … 31.52 | 2 (2) | 31.52, 31.03 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 225.8 | 225.7 … 226.0 | 226.0 | 225.8 ± 0.2 | 225.7 … 226.0 | 2 (2) | 225.7, 226.0 |
| lokyr-b | 226.6 | 226.6 … 226.6 | 226.6 | 226.6 ± 0.0 | 226.6 … 226.6 | 2 (2) | 226.6, 226.6 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.55 | 12.01 … 12.87 | 15.81 | 12.96 ± 2.70 | 6.92 … 30.36 | 100 (2) | 12.76, 12.19 |
| lokyr-b | 12.58 | 11.89 … 13.03 | 21.91 | 13.28 ± 3.78 | 7.88 … 29.43 | 100 (2) | 12.26, 12.73 |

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
| lokyr-a | 49.40 | 47.27 … 52.20 | 64.26 | 49.93 ± 8.89 | 29.40 … 66.94 | 238 (2) | 50.56, 48.40 |
| lokyr-b | 50.18 | 47.15 … 51.40 | 62.22 | 49.92 ± 8.75 | 24.18 … 67.58 | 238 (2) | 48.15, 50.74 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.68 | 2.63 … 2.73 | 2.72 | 2.68 ± 0.07 | 2.63 … 2.73 | 2 (2) | 2.73, 2.63 |
| lokyr-b | 2.74 | 2.64 … 2.85 | 2.84 | 2.74 ± 0.15 | 2.64 … 2.85 | 2 (2) | 2.64, 2.85 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 307.0 | 305.4 … 308.6 | 308.4 | 307.0 ± 2.2 | 305.4 … 308.6 | 2 (2) | 305.4, 308.6 |
| lokyr-b | 303.7 | 303.2 … 304.1 | 304.1 | 303.7 ± 0.7 | 303.2 … 304.1 | 2 (2) | 304.1, 303.2 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 212.7 | 206.5 … 218.8 | 218.2 | 212.7 ± 8.7 | 206.5 … 218.8 | 2 (2) | 206.5, 218.8 |
| lokyr-b | 212.8 | 208.3 … 217.4 | 216.9 | 212.8 ± 6.4 | 208.3 … 217.4 | 2 (2) | 208.3, 217.4 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 306.5 | 305.0 … 308.0 | 307.9 | 306.5 ± 2.2 | 305.0 … 308.0 | 2 (2) | 305.0, 308.0 |
| lokyr-b | 303.2 | 302.6 … 303.8 | 303.7 | 303.2 ± 0.8 | 302.6 … 303.8 | 2 (2) | 303.8, 302.6 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 211.9 | 205.9 … 218.0 | 217.4 | 211.9 ± 8.6 | 205.9 … 218.0 | 2 (2) | 205.9, 218.0 |
| lokyr-b | 212.1 | 207.6 … 216.6 | 216.2 | 212.1 ± 6.4 | 207.6 … 216.6 | 2 (2) | 207.6, 216.6 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 18:25:27 | 31 | done | 9.04 → 6.29 | BiomeAgent 21 %, WindowServer 20 %, wdavdaemon_unprivileged 20 % |
| `c1-r1-idle-lokyr-b` | 18:25:59 | 31 | done | 6.29 → 4.49 | mds 22 %, BiomeAgent 21 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-memory-lokyr-a` | 18:26:32 | 18 | done | 4.21 → 3.83 | wdavdaemon_unprivileged 21 %, BiomeAgent 18 %, mdworker_shared 13 % |
| `c1-r2-memory-lokyr-b` | 18:26:52 | 18 | done | 3.60 → 3.55 | mds 18 %, MenuBarAgent 13 %, CursorUIViewService 10 % |
| `c1-r3-latency-lokyr-a` | 18:27:12 | 14 | done | 3.42 → 3.34 | mds 29 %, WindowServer 27 %, wdavdaemon_unprivileged 18 % |
| `c1-r3-latency-lokyr-b` | 18:27:29 | 14 | done | 3.15 → 2.74 | WindowServer 24 %, wdavdaemon_unprivileged 21 %, BiomeAgent 20 % |
| `c1-r4-scroll-lokyr-a` | 18:27:45 | 10 | done | 2.74 → 2.55 | WindowServer 26 %, coreaudiod 16 %, BiomeAgent 16 % |
| `c1-r4-scroll-lokyr-b` | 18:27:58 | 11 | done | 2.34 → 2.44 | mds 31 %, WindowServer 25 %, wdavdaemon_unprivileged 23 % |
| `c1-r5-throughput-lokyr-a` | 18:28:10 | 2 | done | 2.44 → 2.44 | CGPDFService 57 %, WindowServer 49 %, CGPDFService 29 % |
| `c1-r5-throughput-lokyr-b` | 18:28:14 | 2 | done | 2.56 → 2.56 | WindowServer 50 %, mdworker_shared 17 %, MenuBarAgent 13 % |
| `c1-r6-throughput-lokyr-a` | 18:28:18 | 1 | done | 2.52 → 2.52 | WindowServer 44 %, mds 40 %, wdavdaemon_unprivileged 32 % |
| `c1-r6-throughput-lokyr-b` | 18:28:21 | 1 | done | 2.52 → 8.24 | mds 44 %, WindowServer 43 %, wdavdaemon_unprivileged 22 % |
| `c2-r1-idle-lokyr-b` | 18:28:25 | 31 | done | 8.24 → 5.55 | WindowServer 19 %, BiomeAgent 16 % |
| `c2-r1-idle-lokyr-a` | 18:28:57 | 31 | done | 5.55 → 4.11 | duetexpertd 66 %, wdavdaemon_unprivileged 31 %, WindowServer 20 % |
| `c2-r2-memory-lokyr-b` | 18:29:30 | 18 | done | 4.11 → 4.69 | BackgroundShortcutRunner 63 %, mds 45 %, siriactionsd 27 % |
| `c2-r2-memory-lokyr-a` | 18:29:50 | 18 | done | 4.69 → 5.40 | mds 57 %, WindowServer 22 %, MenuBarAgent 20 % |
| `c2-r3-latency-lokyr-b` | 18:30:10 | 14 | done | 5.40 → 4.92 | WindowServer 26 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 13 % |
| `c2-r3-latency-lokyr-a` | 18:30:27 | 14 | done | 4.92 → 4.32 | mds 32 %, WindowServer 27 %, MenuBarAgent 16 % |
| `c2-r4-scroll-lokyr-b` | 18:30:43 | 11 | done | 4.06 → 3.99 | mds 30 %, WindowServer 25 %, BiomeAgent 21 % |
| `c2-r4-scroll-lokyr-a` | 18:30:56 | 11 | done | 3.99 → 3.59 | WindowServer 25 %, wdavdaemon_unprivileged 22 %, BiomeAgent 20 % |
| `c2-r5-throughput-lokyr-b` | 18:31:08 | 2 | done | 3.71 → 3.71 | WindowServer 46 %, wdavdaemon_unprivileged 21 %, BiomeAgent 21 % |
| `c2-r5-throughput-lokyr-a` | 18:31:12 | 2 | done | 3.71 → 3.65 | WindowServer 45 %, BiomeAgent 18 %, wdavdaemon_unprivileged 15 % |
| `c2-r6-throughput-lokyr-b` | 18:31:16 | 1 | done | 3.65 → 3.65 | WindowServer 40 %, wdavdaemon_unprivileged 23 %, BiomeAgent 17 % |
| `c2-r6-throughput-lokyr-a` | 18:31:19 | 1 | done | 3.44 → 3.44 | WindowServer 43 %, wdavdaemon_unprivileged 20 %, BiomeAgent 20 % |
