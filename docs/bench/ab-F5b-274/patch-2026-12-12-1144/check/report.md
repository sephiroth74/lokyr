# ttybench session check

Measured from 2026-12-12 11:44 to 11:50 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612120931) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2984 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3479 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 12.63 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 12.82 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0559 | 0.0573 | +0.0014 (+2.6 %) | -0.0081 … +0.0047 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2984 | 0.3479 | +0.0494 (+16.6 %) | -0.2492 … +0.3972 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0669 | 0.0627 | -0.0042 (-6.3 %) | -0.0127 … +0.0099 | within the noise |
| memory · Its memory's footprint (MiB) | 60.81 | 60.67 | -0.14 (-0.2 %) | -0.30 … +0.02 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 31.67 | 31.53 | -0.14 (-0.4 %) | -0.30 … +0.02 | within the noise |
| memory · Its memory's peak footprint (MiB) | 226.7 | 226.6 | -0.1 (-0.1 %) | -0.3 … +0.0 | within the noise |
| latency · A key to its echo (ms) | 12.63 | 12.82 | +0.19 (+1.5 %) | -1.02 … +1.32 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.40 | 50.26 | +0.87 (+1.8 %) | -1.22 … +3.43 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.49 | 2.54 | +0.05 (+1.8 %) | -0.04 … +0.13 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 304.6 | 312.0 | +7.4 (+2.4 %) | +4.8 … +10.0 | better |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 221.8 | 219.2 | -2.6 (-1.2 %) | -7.5 … +2.3 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 304.1 | 311.5 | +7.4 (+2.4 %) | +4.8 … +10.0 | better |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 220.8 | 218.3 | -2.5 (-1.1 %) | -7.4 … +2.5 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0559 | 0.0541 … 0.0590 | 0.0635 | 0.0520 ± 0.0124 | 0.0252 … 0.0695 | 20 (2) | 0.0558, 0.0559 |
| lokyr-b | 0.0573 | 0.0486 … 0.0592 | 0.0699 | 0.0531 ± 0.0133 | 0.0182 … 0.0776 | 20 (2) | 0.0518, 0.0580 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4970 | 0.9963 | 0.2984 ± 0.4677 | 0.0000 … 0.9967 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.4966 | 1.0460 | 0.3479 ± 0.5835 | 0.0000 … 1.9866 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0669 | 0.0599 … 0.0754 | 0.0831 | 0.0627 ± 0.0172 | 0.0292 … 0.0867 | 20 (2) | 0.0694, 0.0658 |
| lokyr-b | 0.0627 | 0.0608 … 0.0746 | 0.0875 | 0.0669 ± 0.0155 | 0.0379 … 0.0995 | 20 (2) | 0.0614, 0.0657 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.81 | 60.67 … 60.94 | 60.93 | 60.81 ± 0.19 | 60.67 … 60.94 | 2 (2) | 60.94, 60.67 |
| lokyr-b | 60.67 | 60.64 … 60.69 | 60.69 | 60.67 ± 0.03 | 60.64 … 60.69 | 2 (2) | 60.64, 60.69 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.67 | 31.53 … 31.80 | 31.79 | 31.67 ± 0.19 | 31.53 … 31.80 | 2 (2) | 31.80, 31.53 |
| lokyr-b | 31.53 | 31.50 … 31.55 | 31.55 | 31.53 ± 0.03 | 31.50 … 31.55 | 2 (2) | 31.50, 31.55 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.7 | 226.6 … 226.9 | 226.9 | 226.7 ± 0.2 | 226.6 … 226.9 | 2 (2) | 226.9, 226.6 |
| lokyr-b | 226.6 | 226.6 … 226.6 | 226.6 | 226.6 ± 0.0 | 226.6 … 226.6 | 2 (2) | 226.6, 226.6 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.63 | 11.75 … 13.74 | 28.14 | 14.43 ± 7.50 | 5.23 … 50.82 | 100 (2) | 13.43, 12.05 |
| lokyr-b | 12.82 | 12.40 … 13.35 | 26.40 | 13.83 ± 5.14 | 5.19 … 33.77 | 100 (2) | 12.50, 12.95 |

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
| lokyr-a | 49.40 | 47.12 … 50.57 | 63.55 | 49.91 ± 8.66 | 27.94 … 72.14 | 238 (2) | 48.34, 49.49 |
| lokyr-b | 50.26 | 48.43 … 51.55 | 63.33 | 49.81 ± 8.97 | 24.60 … 69.66 | 238 (2) | 50.65, 50.00 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.49 | 2.42 … 2.56 | 2.56 | 2.49 ± 0.10 | 2.42 … 2.56 | 2 (2) | 2.42, 2.56 |
| lokyr-b | 2.54 | 2.53 … 2.55 | 2.55 | 2.54 ± 0.02 | 2.53 … 2.55 | 2 (2) | 2.53, 2.55 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 304.6 | 302.6 … 306.7 | 306.5 | 304.6 ± 2.9 | 302.6 … 306.7 | 2 (2) | 302.6, 306.7 |
| lokyr-b | 312.0 | 311.5 … 312.6 | 312.5 | 312.0 ± 0.8 | 311.5 … 312.6 | 2 (2) | 312.6, 311.5 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 221.8 | 219.3 … 224.4 | 224.1 | 221.8 ± 3.6 | 219.3 … 224.4 | 2 (2) | 224.4, 219.3 |
| lokyr-b | 219.2 | 216.9 … 221.6 | 221.3 | 219.2 ± 3.3 | 216.9 … 221.6 | 2 (2) | 216.9, 221.6 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 304.1 | 302.0 … 306.2 | 306.0 | 304.1 ± 2.9 | 302.0 … 306.2 | 2 (2) | 302.0, 306.2 |
| lokyr-b | 311.5 | 311.0 … 312.0 | 312.0 | 311.5 ± 0.7 | 311.0 … 312.0 | 2 (2) | 312.0, 311.0 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 220.8 | 218.2 … 223.3 | 223.1 | 220.8 ± 3.6 | 218.2 … 223.3 | 2 (2) | 223.3, 218.2 |
| lokyr-b | 218.3 | 215.9 … 220.7 | 220.5 | 218.3 ± 3.4 | 215.9 … 220.7 | 2 (2) | 215.9, 220.7 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 11:44:18 | 31 | done | 2.82 → 2.45 | WindowServer 18 %, MenuBarAgent 16 %, Code Helper (Renderer) 16 % |
| `c1-r1-idle-lokyr-b` | 11:44:51 | 31 | done | 2.66 → 2.18 | WindowServer 18 %, MenuBarAgent 17 %, Code Helper (Renderer) 13 % |
| `c1-r2-memory-lokyr-a` | 11:45:24 | 18 | done | 2.18 → 2.00 | netext 15 %, MenuBarAgent 14 %, Code Helper (Renderer) 13 % |
| `c1-r2-memory-lokyr-b` | 11:45:44 | 18 | done | 2.00 → 2.15 | MenuBarAgent 16 %, Code Helper (Renderer) 16 %, WindowServer 15 % |
| `c1-r3-latency-lokyr-a` | 11:46:04 | 14 | done | 2.15 → 2.03 | netext 35 %, WindowServer 25 %, MenuBarAgent 18 % |
| `c1-r3-latency-lokyr-b` | 11:46:20 | 14 | done | 2.03 → 2.03 | WindowServer 28 %, Code Helper (Renderer) 21 %, MenuBarAgent 18 % |
| `c1-r4-scroll-lokyr-a` | 11:46:37 | 11 | done | 1.86 → 1.66 | wdavdaemon_enterprise 56 %, WindowServer 24 %, Code Helper (Renderer) 23 % |
| `c1-r4-scroll-lokyr-b` | 11:46:49 | 11 | done | 1.66 → 1.56 | WindowServer 29 %, Code Helper (Renderer) 26 %, BiomeAgent 18 % |
| `c1-r5-throughput-lokyr-a` | 11:47:02 | 2 | done | 2.87 → 2.87 | WindowServer 45 %, Code Helper (Renderer) 21 %, MenuBarAgent 18 % |
| `c1-r5-throughput-lokyr-b` | 11:47:06 | 2 | done | 2.87 → 3.20 | netext 35 %, WindowServer 28 %, Code Helper (Renderer) 22 % |
| `c1-r6-throughput-lokyr-a` | 11:47:09 | 1 | done | 3.20 → 3.20 | WindowServer 40 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 25 % |
| `c1-r6-throughput-lokyr-b` | 11:47:13 | 1 | done | 3.35 → 3.35 | WindowServer 35 %, Code Helper (Renderer) 18 %, MenuBarAgent 18 % |
| `c2-r1-idle-lokyr-b` | 11:47:16 | 31 | done | 3.24 → 3.11 | Code Helper (Renderer) 28 %, WindowServer 25 %, wdavdaemon_unprivileged 17 % |
| `c2-r1-idle-lokyr-a` | 11:47:49 | 31 | done | 3.11 → 2.38 | Code Helper (Renderer) 27 %, WindowServer 21 %, BiomeAgent 17 % |
| `c2-r2-memory-lokyr-b` | 11:48:22 | 18 | done | 2.35 → 2.05 | Code Helper (Renderer) 21 %, WindowServer 20 %, wdavdaemon_unprivileged 17 % |
| `c2-r2-memory-lokyr-a` | 11:48:42 | 18 | done | 1.88 → 1.92 | WindowServer 10 % |
| `c2-r3-latency-lokyr-b` | 11:49:02 | 16 | done | 1.93 → 1.57 | WindowServer 28 %, MenuBarAgent 16 %, coreaudiod 14 % |
| `c2-r3-latency-lokyr-a` | 11:49:20 | 14 | done | 1.57 → 1.59 | Code Helper (Renderer) 28 %, WindowServer 26 %, MenuBarAgent 18 % |
| `c2-r4-scroll-lokyr-b` | 11:49:36 | 11 | done | 1.59 → 1.62 | duetexpertd 72 %, WindowServer 26 %, MenuBarAgent 20 % |
| `c2-r4-scroll-lokyr-a` | 11:49:49 | 11 | done | 1.62 → 1.60 | WindowServer 32 %, Code Helper (Renderer) 26 %, siriactionsd 22 % |
| `c2-r5-throughput-lokyr-b` | 11:50:02 | 2 | done | 1.55 → 1.55 | BackgroundShortcutRunner 65 %, siriactionsd 29 %, WindowServer 29 % |
| `c2-r5-throughput-lokyr-a` | 11:50:05 | 2 | done | 1.55 → 1.75 | BackgroundShortcutRunner 62 %, WindowServer 42 %, Creative Cloud UI Helper (Renderer) 41 % |
| `c2-r6-throughput-lokyr-b` | 11:50:09 | 1 | done | 1.75 → 1.75 | WindowServer 32 %, Code Helper (Renderer) 25 %, netext 25 % |
| `c2-r6-throughput-lokyr-a` | 11:50:12 | 1 | done | 1.69 → 1.69 | WindowServer 42 %, netext 22 %, Code Helper (Renderer) 18 % |
