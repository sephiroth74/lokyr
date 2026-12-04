# ttybench session check

Measured from 2026-12-04 16:06 to 16:12 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.0 (202612022108) |
| lokyr-b | 1.7.0 (202612041340) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2982 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3979 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 13.33 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 13.97 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0549 | 0.0559 | +0.0010 (+1.7 %) | -0.0042 … +0.0079 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2982 | 0.3979 | +0.0997 (+33.4 %) | -0.2006 … +0.4474 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0621 | 0.0673 | +0.0052 (+8.4 %) | -0.0035 … +0.0089 | within the noise |
| memory · Its memory's footprint (MiB) | 60.25 | 60.31 | +0.06 (+0.1 %) | -0.14 … +0.27 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 31.11 | 31.17 | +0.06 (+0.2 %) | -0.14 … +0.27 | within the noise |
| memory · Its memory's peak footprint (MiB) | 226.5 | 226.3 | -0.2 (-0.1 %) | -0.6 … +0.2 | within the noise |
| latency · A key to its echo (ms) | 13.33 | 13.97 | +0.63 (+4.8 %) | -5.60 … +5.76 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 51.81 | 50.71 | -1.10 (-2.1 %) | -3.16 … +2.22 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.52 | 2.48 | -0.03 (-1.3 %) | -0.08 … +0.01 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 289.8 | 283.2 | -6.6 (-2.3 %) | -11.3 … -2.0 | **worse** |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 204.8 | 206.4 | +1.6 (+0.8 %) | -0.7 … +3.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 289.4 | 282.8 | -6.6 (-2.3 %) | -11.3 … -2.0 | **worse** |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 204.1 | 205.6 | +1.5 (+0.7 %) | -0.8 … +3.8 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0549 | 0.0498 … 0.0574 | 0.0625 | 0.0507 ± 0.0117 | 0.0277 … 0.0637 | 20 (2) | 0.0555, 0.0516 |
| lokyr-b | 0.0559 | 0.0522 … 0.0607 | 0.0692 | 0.0537 ± 0.0124 | 0.0284 … 0.0739 | 20 (2) | 0.0543, 0.0563 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4969 | 0.9939 | 0.2982 ± 0.4674 | 0.0000 … 0.9962 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9940 | 0.9961 | 0.3979 ± 0.5000 | 0.0000 … 0.9980 | 20 (2) | 0.0000, 0.4968 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0621 | 0.0590 … 0.0653 | 0.0727 | 0.0591 ± 0.0135 | 0.0300 … 0.0791 | 20 (2) | 0.0626, 0.0610 |
| lokyr-b | 0.0673 | 0.0592 … 0.0694 | 0.0771 | 0.0618 ± 0.0143 | 0.0307 … 0.0786 | 20 (2) | 0.0674, 0.0642 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.25 | 60.17 … 60.33 | 60.32 | 60.25 ± 0.11 | 60.17 … 60.33 | 2 (2) | 60.17, 60.33 |
| lokyr-b | 60.31 | 60.19 … 60.44 | 60.43 | 60.31 ± 0.18 | 60.19 … 60.44 | 2 (2) | 60.44, 60.19 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.11 | 31.03 … 31.19 | 31.18 | 31.11 ± 0.11 | 31.03 … 31.19 | 2 (2) | 31.03, 31.19 |
| lokyr-b | 31.17 | 31.05 … 31.30 | 31.29 | 31.17 ± 0.18 | 31.05 … 31.30 | 2 (2) | 31.30, 31.05 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.5 | 226.3 … 226.8 | 226.7 | 226.5 ± 0.4 | 226.3 … 226.8 | 2 (2) | 226.8, 226.3 |
| lokyr-b | 226.3 | 226.2 … 226.4 | 226.4 | 226.3 ± 0.2 | 226.2 … 226.4 | 2 (2) | 226.4, 226.2 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 13.33 | 11.93 … 19.18 | 28.81 | 16.44 ± 6.82 | 7.75 … 43.41 | 100 (2) | 16.82, 12.18 |
| lokyr-b | 13.97 | 11.39 … 18.53 | 25.23 | 15.77 ± 5.52 | 6.94 … 32.56 | 100 (2) | 17.42, 11.57 |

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
| lokyr-a | 51.81 | 49.36 … 53.18 | 63.24 | 49.94 ± 9.91 | 26.04 … 74.09 | 238 (2) | 51.99, 51.63 |
| lokyr-b | 50.71 | 49.30 … 53.03 | 61.49 | 49.90 ± 9.58 | 15.78 … 72.71 | 238 (2) | 51.27, 50.47 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.52 | 2.51 … 2.52 | 2.52 | 2.52 ± 0.00 | 2.51 … 2.52 | 2 (2) | 2.52, 2.51 |
| lokyr-b | 2.48 | 2.44 … 2.53 | 2.52 | 2.48 ± 0.06 | 2.44 … 2.53 | 2 (2) | 2.44, 2.53 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 289.8 | 286.9 … 292.7 | 292.4 | 289.8 ± 4.1 | 286.9 … 292.7 | 2 (2) | 286.9, 292.7 |
| lokyr-b | 283.2 | 281.4 … 284.9 | 284.7 | 283.2 ± 2.5 | 281.4 … 284.9 | 2 (2) | 284.9, 281.4 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 204.8 | 204.0 … 205.5 | 205.4 | 204.8 ± 1.1 | 204.0 … 205.5 | 2 (2) | 204.0, 205.5 |
| lokyr-b | 206.4 | 204.8 … 207.9 | 207.7 | 206.4 ± 2.2 | 204.8 … 207.9 | 2 (2) | 207.9, 204.8 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 289.4 | 286.5 … 292.3 | 292.1 | 289.4 ± 4.1 | 286.5 … 292.3 | 2 (2) | 286.5, 292.3 |
| lokyr-b | 282.8 | 281.0 … 284.5 | 284.4 | 282.8 ± 2.5 | 281.0 … 284.5 | 2 (2) | 284.5, 281.0 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 204.1 | 203.3 … 204.9 | 204.8 | 204.1 ± 1.1 | 203.3 … 204.9 | 2 (2) | 203.3, 204.9 |
| lokyr-b | 205.6 | 204.1 … 207.1 | 207.0 | 205.6 ± 2.2 | 204.1 … 207.1 | 2 (2) | 207.1, 204.1 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 16:06:39 | 31 | done | 3.03 → 3.42 | Code Helper (Renderer) 77 %, studio 62 %, WindowServer 23 % |
| `c1-r1-idle-lokyr-b` | 16:07:12 | 31 | done | 3.42 → 2.50 | studio 63 %, WindowServer 19 %, MenuBarAgent 13 % |
| `c1-r2-memory-lokyr-a` | 16:07:44 | 18 | done | 2.30 → 2.14 | studio 60 %, WindowServer 20 %, wdavdaemon_unprivileged 19 % |
| `c1-r2-memory-lokyr-b` | 16:08:04 | 18 | done | 2.12 → 2.02 | studio 57 %, WindowServer 21 %, wdavdaemon_unprivileged 19 % |
| `c1-r3-latency-lokyr-a` | 16:08:24 | 14 | done | 2.01 → 1.87 | studio 61 %, WindowServer 26 %, MenuBarAgent 20 % |
| `c1-r3-latency-lokyr-b` | 16:08:41 | 14 | done | 1.87 → 1.98 | Code Helper (Renderer) 91 %, studio 52 %, WindowServer 37 % |
| `c1-r4-scroll-lokyr-a` | 16:08:57 | 11 | done | 1.98 → 5.86 | studio 52 %, WindowServer 35 %, MenuBarAgent 20 % |
| `c1-r4-scroll-lokyr-b` | 16:09:10 | 11 | done | 5.86 → 5.18 | studio 53 %, WindowServer 34 %, MenuBarAgent 16 % |
| `c1-r5-throughput-lokyr-a` | 16:09:23 | 2 | done | 5.18 → 5.97 | studio 56 %, WindowServer 46 %, BambuStudio 18 % |
| `c1-r5-throughput-lokyr-b` | 16:09:26 | 2 | done | 5.97 → 6.85 | studio 48 %, WindowServer 46 %, BambuStudio 20 % |
| `c1-r6-throughput-lokyr-a` | 16:09:30 | 1 | done | 6.85 → 6.85 | studio 51 %, WindowServer 43 %, BiomeAgent 19 % |
| `c1-r6-throughput-lokyr-b` | 16:09:34 | 1 | done | 6.54 → 6.54 | studio 58 %, WindowServer 42 %, BambuStudio 19 % |
| `c2-r1-idle-lokyr-b` | 16:09:37 | 31 | done | 6.54 → 4.93 | studio 66 %, netext 23 %, WindowServer 20 % |
| `c2-r1-idle-lokyr-a` | 16:10:10 | 31 | done | 4.54 → 4.03 | studio 65 %, WindowServer 24 %, wdavdaemon_unprivileged 22 % |
| `c2-r2-memory-lokyr-b` | 16:10:43 | 18 | done | 4.03 → 4.26 | wdavdaemon_unprivileged 103 %, studio 60 %, wdavdaemon 18 % |
| `c2-r2-memory-lokyr-a` | 16:11:03 | 18 | done | 4.26 → 4.20 | studio 71 %, BambuStudio 12 % |
| `c2-r3-latency-lokyr-b` | 16:11:23 | 14 | done | 4.20 → 4.34 | studio 54 %, WindowServer 31 %, wdavdaemon_unprivileged 20 % |
| `c2-r3-latency-lokyr-a` | 16:11:39 | 14 | done | 4.07 → 3.74 | studio 54 %, WindowServer 32 %, BiomeAgent 20 % |
| `c2-r4-scroll-lokyr-b` | 16:11:55 | 11 | done | 4.00 → 3.85 | Code Helper (Renderer) 71 %, studio 55 %, WindowServer 30 % |
| `c2-r4-scroll-lokyr-a` | 16:12:08 | 11 | done | 3.85 → 3.96 | studio 45 %, WindowServer 37 %, MenuBarAgent 21 % |
| `c2-r5-throughput-lokyr-b` | 16:12:21 | 2 | done | 3.89 → 3.89 | studio 60 %, WindowServer 45 %, MenuBarAgent 16 % |
| `c2-r5-throughput-lokyr-a` | 16:12:24 | 2 | done | 4.13 → 4.13 | studio 56 %, WindowServer 40 %, BiomeAgent 20 % |
| `c2-r6-throughput-lokyr-b` | 16:12:28 | 1 | done | 4.13 → 4.52 | studio 51 %, WindowServer 44 %, BiomeAgent 19 % |
| `c2-r6-throughput-lokyr-a` | 16:12:32 | 1 | done | 4.52 → 4.52 | studio 54 %, WindowServer 44 %, MenuBarAgent 18 % |
