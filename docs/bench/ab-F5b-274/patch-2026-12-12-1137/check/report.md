# ttybench session check

Measured from 2026-12-12 11:37 to 11:43 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612120931) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3480 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.4975 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 13.38 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 13.15 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0585 | 0.0580 | -0.0005 (-0.8 %) | -0.0076 … +0.0046 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3480 | 0.4975 | +0.1495 (+43.0 %) | -0.1989 … +0.5466 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0642 | 0.0657 | +0.0014 (+2.2 %) | -0.0089 … +0.0069 | within the noise |
| memory · Its memory's footprint (MiB) | 60.89 | 60.65 | -0.24 (-0.4 %) | -0.52 … +0.03 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 31.75 | 31.51 | -0.24 (-0.8 %) | -0.52 … +0.03 | within the noise |
| memory · Its memory's peak footprint (MiB) | 224.9 | 226.7 | +1.8 (+0.8 %) | -0.2 … +3.8 | within the noise |
| latency · A key to its echo (ms) | 13.38 | 13.15 | -0.23 (-1.7 %) | -6.64 … +5.67 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.37 | 48.91 | -0.46 (-0.9 %) | -2.86 … +1.83 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.49 | 2.39 | -0.10 (-3.9 %) | -0.16 … -0.04 | better |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 297.9 | 303.6 | +5.7 (+1.9 %) | +2.2 … +9.2 | better |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 218.3 | 221.4 | +3.1 (+1.4 %) | +1.0 … +5.1 | better |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 297.3 | 303.2 | +5.9 (+2.0 %) | +2.4 … +9.3 | better |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 217.3 | 219.9 | +2.6 (+1.2 %) | +1.0 … +4.1 | better |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0585 | 0.0555 … 0.0639 | 0.0669 | 0.0550 ± 0.0133 | 0.0273 … 0.0769 | 20 (2) | 0.0619, 0.0576 |
| lokyr-b | 0.0580 | 0.0530 … 0.0625 | 0.0920 | 0.0559 ± 0.0172 | 0.0256 … 0.0924 | 20 (2) | 0.0588, 0.0568 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.9933 | 0.9962 | 0.3480 ± 0.4866 | 0.0000 … 0.9962 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9939 | 1.9878 | 0.4975 ± 0.6847 | 0.0000 … 1.9911 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0642 | 0.0612 … 0.0729 | 0.0838 | 0.0642 ± 0.0152 | 0.0323 … 0.0943 | 20 (2) | 0.0665, 0.0628 |
| lokyr-b | 0.0657 | 0.0603 … 0.0710 | 0.0945 | 0.0656 ± 0.0168 | 0.0314 … 0.0999 | 20 (2) | 0.0607, 0.0686 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.89 | 60.77 … 61.02 | 61.01 | 60.89 ± 0.18 | 60.77 … 61.02 | 2 (2) | 61.02, 60.77 |
| lokyr-b | 60.65 | 60.50 … 60.80 | 60.78 | 60.65 ± 0.21 | 60.50 … 60.80 | 2 (2) | 60.80, 60.50 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.75 | 31.63 … 31.88 | 31.86 | 31.75 ± 0.18 | 31.63 … 31.88 | 2 (2) | 31.88, 31.63 |
| lokyr-b | 31.51 | 31.36 … 31.66 | 31.64 | 31.51 ± 0.21 | 31.36 … 31.66 | 2 (2) | 31.66, 31.36 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 224.9 | 223.0 … 226.7 | 226.5 | 224.9 ± 2.6 | 223.0 … 226.7 | 2 (2) | 223.0, 226.7 |
| lokyr-b | 226.7 | 226.5 … 226.8 | 226.8 | 226.7 ± 0.2 | 226.5 … 226.8 | 2 (2) | 226.8, 226.5 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 13.38 | 11.51 … 19.06 | 29.16 | 15.81 ± 6.81 | 4.99 … 29.80 | 100 (2) | 18.35, 11.81 |
| lokyr-b | 13.15 | 11.94 … 18.73 | 30.62 | 16.39 ± 7.74 | 5.63 … 51.63 | 100 (2) | 17.01, 12.03 |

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
| lokyr-a | 49.37 | 48.28 … 51.63 | 63.92 | 49.89 ± 9.25 | 22.99 … 74.19 | 238 (2) | 49.43, 49.37 |
| lokyr-b | 48.91 | 47.84 … 50.80 | 63.98 | 50.01 ± 8.36 | 22.63 … 73.68 | 238 (2) | 49.68, 48.91 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.49 | 2.48 … 2.50 | 2.50 | 2.49 ± 0.02 | 2.48 … 2.50 | 2 (2) | 2.50, 2.48 |
| lokyr-b | 2.39 | 2.35 … 2.44 | 2.44 | 2.39 ± 0.07 | 2.35 … 2.44 | 2 (2) | 2.35, 2.44 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 297.9 | 294.5 … 301.3 | 300.9 | 297.9 ± 4.8 | 294.5 … 301.3 | 2 (2) | 294.5, 301.3 |
| lokyr-b | 303.6 | 303.5 … 303.7 | 303.7 | 303.6 ± 0.1 | 303.5 … 303.7 | 2 (2) | 303.5, 303.7 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 218.3 | 217.7 … 218.9 | 218.8 | 218.3 ± 0.9 | 217.7 … 218.9 | 2 (2) | 218.9, 217.7 |
| lokyr-b | 221.4 | 219.9 … 222.8 | 222.6 | 221.4 ± 2.0 | 219.9 … 222.8 | 2 (2) | 219.9, 222.8 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 297.3 | 293.9 … 300.7 | 300.4 | 297.3 ± 4.8 | 293.9 … 300.7 | 2 (2) | 293.9, 300.7 |
| lokyr-b | 303.2 | 303.1 … 303.2 | 303.2 | 303.2 ± 0.1 | 303.1 … 303.2 | 2 (2) | 303.1, 303.2 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 217.3 | 216.8 … 217.9 | 217.8 | 217.3 ± 0.8 | 216.8 … 217.9 | 2 (2) | 217.9, 216.8 |
| lokyr-b | 219.9 | 218.8 … 220.9 | 220.8 | 219.9 ± 1.5 | 218.8 … 220.9 | 2 (2) | 218.8, 220.9 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 11:37:35 | 31 | done | 1.75 → 1.45 | netext 29 %, WindowServer 16 %, MenuBarAgent 14 % |
| `c1-r1-idle-lokyr-b` | 11:38:08 | 31 | done | 1.45 → 6.86 | Code Helper (Renderer) 25 %, WindowServer 21 %, BiomeAgent 15 % |
| `c1-r2-memory-lokyr-a` | 11:38:41 | 18 | done | 6.86 → 8.47 | Code Helper (Renderer) 22 %, wdavdaemon_unprivileged 22 %, WindowServer 21 % |
| `c1-r2-memory-lokyr-b` | 11:39:01 | 18 | done | 8.47 → 6.75 | netext 39 %, Code Helper (Renderer) 13 %, mds 13 % |
| `c1-r3-latency-lokyr-a` | 11:39:21 | 14 | done | 6.45 → 5.36 | WindowServer 25 %, MenuBarAgent 16 %, Code Helper (Renderer) 14 % |
| `c1-r3-latency-lokyr-b` | 11:39:38 | 16 | done | 5.36 → 4.40 | WindowServer 14 % |
| `c1-r4-scroll-lokyr-a` | 11:39:56 | 11 | done | 4.12 → 3.56 | WindowServer 29 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 20 % |
| `c1-r4-scroll-lokyr-b` | 11:40:08 | 11 | done | 3.56 → 3.31 | WindowServer 19 %, BambuStudio 11 % |
| `c1-r5-throughput-lokyr-a` | 11:40:21 | 2 | done | 3.21 → 3.21 | WindowServer 44 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 18 % |
| `c1-r5-throughput-lokyr-b` | 11:40:25 | 2 | done | 2.95 → 2.95 | Code Helper (Renderer) 42 %, WindowServer 34 %, netext 22 % |
| `c1-r6-throughput-lokyr-a` | 11:40:29 | 1 | done | 2.95 → 2.95 | WindowServer 38 %, Code Helper (Renderer) 26 %, netext 26 % |
| `c1-r6-throughput-lokyr-b` | 11:40:32 | 1 | done | 2.95 → 2.95 | WindowServer 34 %, MenuBarAgent 14 %, Code Helper (Renderer) 13 % |
| `c2-r1-idle-lokyr-b` | 11:40:35 | 31 | done | 2.72 → 2.22 |  |
| `c2-r1-idle-lokyr-a` | 11:41:08 | 31 | done | 2.22 → 1.79 |  |
| `c2-r2-memory-lokyr-b` | 11:41:41 | 18 | done | 1.96 → 2.27 | Code Helper (Renderer) 15 %, MenuBarAgent 15 %, WindowServer 14 % |
| `c2-r2-memory-lokyr-a` | 11:42:01 | 18 | done | 2.17 → 1.98 | Code Helper (Renderer) 21 %, WindowServer 17 %, wdavdaemon_unprivileged 16 % |
| `c2-r3-latency-lokyr-b` | 11:42:21 | 16 | done | 1.90 → 1.86 | WindowServer 28 %, Code Helper (Renderer) 22 %, PerfPowerServices 21 % |
| `c2-r3-latency-lokyr-a` | 11:42:39 | 14 | done | 1.86 → 1.75 | WindowServer 27 %, BiomeAgent 16 %, MenuBarAgent 14 % |
| `c2-r4-scroll-lokyr-b` | 11:42:55 | 11 | done | 1.77 → 1.81 | WindowServer 26 %, Code Helper (Renderer) 25 %, MenuBarAgent 19 % |
| `c2-r4-scroll-lokyr-a` | 11:43:08 | 11 | done | 1.81 → 1.90 | WindowServer 27 %, Code Helper (Renderer) 26 %, BiomeAgent 16 % |
| `c2-r5-throughput-lokyr-b` | 11:43:20 | 2 | done | 1.99 → 1.99 | netext 33 %, WindowServer 24 %, BambuStudio 10 % |
| `c2-r5-throughput-lokyr-a` | 11:43:24 | 2 | done | 1.99 → 2.23 | WindowServer 49 %, BambuStudio 13 %, MenuBarAgent 10 % |
| `c2-r6-throughput-lokyr-b` | 11:43:28 | 1 | done | 2.23 → 2.23 | WindowServer 35 %, Code Helper (Renderer) 32 %, wdavdaemon_unprivileged 18 % |
| `c2-r6-throughput-lokyr-a` | 11:43:31 | 1 | done | 2.05 → 2.05 | WindowServer 44 %, netext 22 %, Code Helper (Renderer) 18 % |
