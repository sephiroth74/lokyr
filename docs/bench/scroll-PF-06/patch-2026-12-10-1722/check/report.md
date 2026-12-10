# ttybench session check

Measured from 2026-12-10 17:22 to 17:28 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612101450) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2987 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3974 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 11.62 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.65 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0505 | 0.0532 | +0.0027 (+5.3 %) | -0.0013 … +0.0219 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2987 | 0.3974 | +0.0987 (+33.0 %) | -0.2034 … +0.4465 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0592 | 0.0610 | +0.0018 (+3.1 %) | -0.0057 … +0.0241 | within the noise |
| memory · Its memory's footprint (MiB) | 60.88 | 60.75 | -0.13 (-0.2 %) | -0.25 … -0.02 | better |
| memory · Its memory's footprint without the GPU's (MiB) | 31.74 | 31.61 | -0.13 (-0.4 %) | -0.25 … -0.02 | better |
| memory · Its memory's peak footprint (MiB) | 224.8 | 224.7 | -0.2 (-0.1 %) | -4.1 … +3.8 | within the noise |
| latency · A key to its echo (ms) | 11.62 | 11.65 | +0.03 (+0.2 %) | -0.30 … +0.48 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 48.71 | 49.52 | +0.81 (+1.7 %) | -2.60 … +2.93 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.67 | 2.70 | +0.03 (+1.1 %) | +0.02 … +0.04 | **worse** |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 310.6 | 308.9 | -1.8 (-0.6 %) | -5.2 … +1.7 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 219.2 | 221.1 | +1.9 (+0.9 %) | -2.0 … +5.8 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 310.1 | 308.3 | -1.8 (-0.6 %) | -5.2 … +1.6 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 218.4 | 220.2 | +1.8 (+0.8 %) | -2.0 … +5.5 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0505 | 0.0308 … 0.0533 | 0.0593 | 0.0448 ± 0.0129 | 0.0215 … 0.0597 | 20 (2) | 0.0513, 0.0488 |
| lokyr-b | 0.0532 | 0.0511 … 0.0575 | 0.0613 | 0.0495 ± 0.0127 | 0.0223 … 0.0661 | 20 (2) | 0.0532, 0.0543 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4976 | 0.9975 | 0.2987 ± 0.4681 | 0.0000 … 0.9984 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9937 | 0.9973 | 0.3974 ± 0.4994 | 0.0000 … 0.9985 | 20 (2) | 0.0000, 0.4968 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0592 | 0.0363 … 0.0660 | 0.0667 | 0.0530 ± 0.0146 | 0.0267 … 0.0670 | 20 (2) | 0.0578, 0.0630 |
| lokyr-b | 0.0610 | 0.0579 … 0.0677 | 0.0769 | 0.0576 ± 0.0149 | 0.0277 … 0.0783 | 20 (2) | 0.0602, 0.0659 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.88 | 60.77 … 61.00 | 60.99 | 60.88 ± 0.17 | 60.77 … 61.00 | 2 (2) | 61.00, 60.77 |
| lokyr-b | 60.75 | 60.75 … 60.75 | 60.75 | 60.75 ± 0.00 | 60.75 … 60.75 | 2 (2) | 60.75, 60.75 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.74 | 31.63 … 31.86 | 31.85 | 31.74 ± 0.17 | 31.63 … 31.86 | 2 (2) | 31.86, 31.63 |
| lokyr-b | 31.61 | 31.61 … 31.61 | 31.61 | 31.61 ± 0.00 | 31.61 … 31.61 | 2 (2) | 31.61, 31.61 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 224.8 | 222.9 … 226.8 | 226.6 | 224.8 ± 2.7 | 222.9 … 226.8 | 2 (2) | 222.9, 226.8 |
| lokyr-b | 224.7 | 222.7 … 226.7 | 226.5 | 224.7 ± 2.9 | 222.7 … 226.7 | 2 (2) | 226.7, 222.7 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.62 | 11.45 … 11.88 | 14.91 | 12.49 ± 3.71 | 8.13 … 35.54 | 100 (2) | 11.71, 11.56 |
| lokyr-b | 11.65 | 11.48 … 12.05 | 15.03 | 12.31 ± 2.54 | 8.30 … 26.40 | 100 (2) | 11.71, 11.57 |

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
| lokyr-a | 48.71 | 47.62 … 50.83 | 63.14 | 49.98 ± 8.32 | 27.38 … 66.88 | 238 (2) | 48.11, 49.82 |
| lokyr-b | 49.52 | 47.19 … 51.16 | 62.80 | 49.81 ± 8.26 | 30.17 … 67.70 | 238 (2) | 49.47, 49.57 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.67 | 2.67 … 2.67 | 2.67 | 2.67 ± 0.00 | 2.67 … 2.67 | 2 (2) | 2.67, 2.67 |
| lokyr-b | 2.70 | 2.68 … 2.71 | 2.71 | 2.70 ± 0.02 | 2.68 … 2.71 | 2 (2) | 2.68, 2.71 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 310.6 | 309.0 … 312.3 | 312.1 | 310.6 ± 2.4 | 309.0 … 312.3 | 2 (2) | 309.0, 312.3 |
| lokyr-b | 308.9 | 307.1 … 310.7 | 310.5 | 308.9 ± 2.5 | 307.1 … 310.7 | 2 (2) | 307.1, 310.7 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 219.2 | 217.4 … 221.1 | 220.9 | 219.2 ± 2.6 | 217.4 … 221.1 | 2 (2) | 217.4, 221.1 |
| lokyr-b | 221.1 | 219.1 … 223.1 | 222.9 | 221.1 ± 2.9 | 219.1 … 223.1 | 2 (2) | 219.1, 223.1 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 310.1 | 308.4 … 311.8 | 311.6 | 310.1 ± 2.4 | 308.4 … 311.8 | 2 (2) | 308.4, 311.8 |
| lokyr-b | 308.3 | 306.6 … 310.1 | 309.9 | 308.3 ± 2.4 | 306.6 … 310.1 | 2 (2) | 306.6, 310.1 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 218.4 | 216.7 … 220.0 | 219.9 | 218.4 ± 2.4 | 216.7 … 220.0 | 2 (2) | 216.7, 220.0 |
| lokyr-b | 220.2 | 218.1 … 222.2 | 222.0 | 220.2 ± 2.9 | 218.1 … 222.2 | 2 (2) | 218.1, 222.2 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 17:22:27 | 31 | done | 0.99 → 1.15 |  |
| `c1-r1-idle-lokyr-b` | 17:23:00 | 31 | done | 1.14 → 1.22 | Code Helper (Renderer) 25 %, WindowServer 18 %, MenuBarAgent 17 % |
| `c1-r2-memory-lokyr-a` | 17:23:33 | 18 | done | 1.22 → 1.15 | Code Helper (Renderer) 20 %, BiomeAgent 19 %, wdavdaemon_unprivileged 18 % |
| `c1-r2-memory-lokyr-b` | 17:23:53 | 18 | done | 1.15 → 1.31 | Code Helper (Renderer) 92 %, netext 22 %, BiomeAgent 18 % |
| `c1-r3-latency-lokyr-a` | 17:24:13 | 14 | done | 1.31 → 1.18 | Code Helper (Renderer) 27 %, WindowServer 26 %, netext 23 % |
| `c1-r3-latency-lokyr-b` | 17:24:29 | 14 | done | 1.18 → 1.68 | Code Helper (Renderer) 109 %, WindowServer 29 %, netext 24 % |
| `c1-r4-scroll-lokyr-a` | 17:24:46 | 11 | done | 1.62 → 1.60 | WindowServer 26 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
| `c1-r4-scroll-lokyr-b` | 17:24:58 | 11 | done | 1.60 → 1.66 | BiomeAgent 30 %, WindowServer 27 %, netext 22 % |
| `c1-r5-throughput-lokyr-a` | 17:25:11 | 2 | done | 1.60 → 1.60 | WindowServer 36 %, MenuBarAgent 15 %, BiomeAgent 15 % |
| `c1-r5-throughput-lokyr-b` | 17:25:14 | 2 | done | 1.60 → 1.72 | WindowServer 42 %, netext 28 %, MenuBarAgent 17 % |
| `c1-r6-throughput-lokyr-a` | 17:25:18 | 1 | done | 1.72 → 1.72 | WindowServer 39 %, netext 24 %, MenuBarAgent 17 % |
| `c1-r6-throughput-lokyr-b` | 17:25:22 | 1 | done | 1.82 → 1.82 | WindowServer 39 %, MenuBarAgent 16 % |
| `c2-r1-idle-lokyr-b` | 17:25:25 | 31 | done | 1.82 → 1.58 | Code Helper (Renderer) 24 %, WindowServer 19 %, BiomeAgent 18 % |
| `c2-r1-idle-lokyr-a` | 17:25:58 | 31 | done | 1.58 → 1.52 | Code Helper (Renderer) 41 %, wdavdaemon_unprivileged 25 %, netext 13 % |
| `c2-r2-memory-lokyr-b` | 17:26:30 | 18 | done | 1.52 → 1.48 | netext 18 %, MenuBarAgent 16 %, Code Helper (Renderer) 15 % |
| `c2-r2-memory-lokyr-a` | 17:26:51 | 18 | done | 1.48 → 1.47 | Code Helper (Renderer) 84 %, MenuBarAgent 18 %, BiomeAgent 14 % |
| `c2-r3-latency-lokyr-b` | 17:27:10 | 14 | done | 1.47 → 1.29 | WindowServer 26 %, BiomeAgent 21 %, MenuBarAgent 15 % |
| `c2-r3-latency-lokyr-a` | 17:27:27 | 14 | done | 1.19 → 1.00 | WindowServer 27 %, Code Helper (Renderer) 20 %, MenuBarAgent 19 % |
| `c2-r4-scroll-lokyr-b` | 17:27:43 | 11 | done | 1.00 → 1.16 | Code Helper (Renderer) 81 %, WindowServer 26 %, MenuBarAgent 18 % |
| `c2-r4-scroll-lokyr-a` | 17:27:56 | 11 | done | 1.16 → 1.29 | WindowServer 25 %, Code Helper (Renderer) 23 %, MenuBarAgent 20 % |
| `c2-r5-throughput-lokyr-b` | 17:28:08 | 2 | done | 1.35 → 1.35 | WindowServer 37 % |
| `c2-r5-throughput-lokyr-a` | 17:28:12 | 2 | done | 1.35 → 1.48 | WindowServer 42 % |
| `c2-r6-throughput-lokyr-b` | 17:28:16 | 1 | done | 1.48 → 1.48 | WindowServer 38 %, MenuBarAgent 15 %, Code Helper (Renderer) 10 % |
| `c2-r6-throughput-lokyr-a` | 17:28:19 | 1 | done | 1.36 → 1.36 | WindowServer 39 %, MenuBarAgent 18 %, Code Helper (Renderer) 13 % |
