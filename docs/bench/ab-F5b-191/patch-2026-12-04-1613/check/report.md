# ttybench session check

Measured from 2026-12-04 16:13 to 16:19 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.0 (202612022108) |
| lokyr-b | 1.7.0 (202612041340) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2988 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3483 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 11.76 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.65 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0550 | 0.0583 | +0.0034 (+6.1 %) | -0.0031 … +0.0072 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2988 | 0.3483 | +0.0495 (+16.6 %) | -0.2492 … +0.3483 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0666 | 0.0619 | -0.0046 (-6.9 %) | -0.0100 … +0.0032 | within the noise |
| memory · Its memory's footprint (MiB) | 60.21 | 60.48 | +0.27 (+0.4 %) | -0.25 … +0.78 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 31.07 | 31.34 | +0.27 (+0.9 %) | -0.25 … +0.78 | within the noise |
| memory · Its memory's peak footprint (MiB) | 226.1 | 226.4 | +0.3 (+0.1 %) | -0.2 … +0.8 | within the noise |
| latency · A key to its echo (ms) | 11.76 | 11.65 | -0.12 (-1.0 %) | -1.33 … +0.81 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 50.54 | 50.97 | +0.43 (+0.8 %) | -2.32 … +3.08 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.48 | 2.24 | -0.24 (-9.7 %) | -0.49 … +0.01 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 291.7 | 289.0 | -2.7 (-0.9 %) | -5.3 … -0.1 | **worse** |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 207.1 | 205.9 | -1.2 (-0.6 %) | -3.6 … +1.1 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 291.3 | 288.6 | -2.7 (-0.9 %) | -5.2 … -0.1 | **worse** |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 206.5 | 205.1 | -1.3 (-0.6 %) | -3.5 … +0.9 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0550 | 0.0512 … 0.0609 | 0.0647 | 0.0532 ± 0.0116 | 0.0268 … 0.0668 | 20 (2) | 0.0561, 0.0535 |
| lokyr-b | 0.0583 | 0.0541 … 0.0597 | 0.0616 | 0.0545 ± 0.0092 | 0.0306 … 0.0648 | 20 (2) | 0.0586, 0.0579 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4976 | 0.9976 | 0.2988 ± 0.4682 | 0.0000 … 0.9977 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9935 | 0.9974 | 0.3483 ± 0.4869 | 0.0000 … 0.9984 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0666 | 0.0598 … 0.0719 | 0.0820 | 0.0630 ± 0.0161 | 0.0296 … 0.0851 | 20 (2) | 0.0659, 0.0673 |
| lokyr-b | 0.0619 | 0.0604 … 0.0646 | 0.0769 | 0.0617 ± 0.0105 | 0.0331 … 0.0855 | 20 (2) | 0.0619, 0.0628 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.21 | 60.05 … 60.38 | 60.36 | 60.21 ± 0.23 | 60.05 … 60.38 | 2 (2) | 60.38, 60.05 |
| lokyr-b | 60.48 | 60.13 … 60.83 | 60.79 | 60.48 ± 0.50 | 60.13 … 60.83 | 2 (2) | 60.13, 60.83 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.07 | 30.91 … 31.24 | 31.22 | 31.07 ± 0.23 | 30.91 … 31.24 | 2 (2) | 31.24, 30.91 |
| lokyr-b | 31.34 | 30.99 … 31.69 | 31.65 | 31.34 ± 0.50 | 30.99 … 31.69 | 2 (2) | 30.99, 31.69 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.1 | 226.0 … 226.3 | 226.3 | 226.1 ± 0.3 | 226.0 … 226.3 | 2 (2) | 226.3, 226.0 |
| lokyr-b | 226.4 | 226.1 … 226.8 | 226.7 | 226.4 ± 0.5 | 226.1 … 226.8 | 2 (2) | 226.1, 226.8 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.76 | 11.33 … 12.87 | 24.07 | 13.82 ± 5.01 | 6.78 … 29.54 | 100 (2) | 11.69, 12.07 |
| lokyr-b | 11.65 | 11.21 … 12.44 | 25.49 | 13.75 ± 4.95 | 7.77 … 30.14 | 100 (2) | 12.07, 11.43 |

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
| lokyr-a | 50.54 | 48.97 … 52.41 | 65.35 | 50.08 ± 10.01 | 24.12 … 76.48 | 238 (2) | 49.82, 51.26 |
| lokyr-b | 50.97 | 48.80 … 52.82 | 65.36 | 49.81 ± 9.79 | 21.76 … 78.80 | 238 (2) | 50.61, 51.84 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.48 | 2.47 … 2.48 | 2.48 | 2.48 ± 0.01 | 2.47 … 2.48 | 2 (2) | 2.47, 2.48 |
| lokyr-b | 2.24 | 1.99 … 2.49 | 2.46 | 2.24 ± 0.35 | 1.99 … 2.49 | 2 (2) | 2.49, 1.99 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 291.7 | 291.1 … 292.3 | 292.2 | 291.7 ± 0.8 | 291.1 … 292.3 | 2 (2) | 291.1, 292.3 |
| lokyr-b | 289.0 | 287.0 … 291.0 | 290.8 | 289.0 ± 2.8 | 287.0 … 291.0 | 2 (2) | 291.0, 287.0 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 207.1 | 205.5 … 208.8 | 208.7 | 207.1 ± 2.4 | 205.5 … 208.8 | 2 (2) | 205.5, 208.8 |
| lokyr-b | 205.9 | 205.3 … 206.6 | 206.5 | 205.9 ± 0.9 | 205.3 … 206.6 | 2 (2) | 205.3, 206.6 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 291.3 | 290.7 … 291.8 | 291.8 | 291.3 ± 0.8 | 290.7 … 291.8 | 2 (2) | 290.7, 291.8 |
| lokyr-b | 288.6 | 286.6 … 290.6 | 290.4 | 288.6 ± 2.8 | 286.6 … 290.6 | 2 (2) | 290.6, 286.6 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 206.5 | 204.9 … 208.1 | 207.9 | 206.5 ± 2.3 | 204.9 … 208.1 | 2 (2) | 204.9, 208.1 |
| lokyr-b | 205.1 | 204.6 … 205.7 | 205.7 | 205.1 ± 0.8 | 204.6 … 205.7 | 2 (2) | 204.6, 205.7 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 16:13:24 | 31 | done | 3.15 → 2.53 | studio 62 %, WindowServer 21 %, MenuBarAgent 16 % |
| `c1-r1-idle-lokyr-b` | 16:13:57 | 31 | done | 2.53 → 2.09 | studio 58 %, netext 22 %, WindowServer 20 % |
| `c1-r2-memory-lokyr-a` | 16:14:30 | 18 | done | 2.17 → 2.42 | studio 65 %, WindowServer 20 %, wdavdaemon_unprivileged 19 % |
| `c1-r2-memory-lokyr-b` | 16:14:50 | 18 | done | 2.31 → 1.87 | studio 61 %, WindowServer 20 %, MenuBarAgent 17 % |
| `c1-r3-latency-lokyr-a` | 16:15:10 | 14 | done | 1.72 → 2.08 | studio 59 %, Code Helper (Renderer) 57 %, WindowServer 33 % |
| `c1-r3-latency-lokyr-b` | 16:15:26 | 14 | done | 2.47 → 2.21 | studio 51 %, WindowServer 34 %, BiomeAgent 18 % |
| `c1-r4-scroll-lokyr-a` | 16:15:42 | 11 | done | 2.21 → 2.67 | studio 55 %, WindowServer 33 %, MenuBarAgent 18 % |
| `c1-r4-scroll-lokyr-b` | 16:15:55 | 11 | done | 2.45 → 3.74 | studio 51 %, WindowServer 28 %, wdavdaemon 18 % |
| `c1-r5-throughput-lokyr-a` | 16:16:08 | 2 | done | 3.74 → 3.74 | studio 63 %, WindowServer 42 %, wdavdaemon_unprivileged 22 % |
| `c1-r5-throughput-lokyr-b` | 16:16:11 | 2 | done | 3.76 → 3.76 | studio 56 %, WindowServer 49 %, MenuBarAgent 15 % |
| `c1-r6-throughput-lokyr-a` | 16:16:15 | 1 | done | 3.54 → 3.54 | studio 53 %, WindowServer 44 %, BambuStudio 17 % |
| `c1-r6-throughput-lokyr-b` | 16:16:18 | 1 | done | 3.54 → 4.62 | studio 61 %, WindowServer 38 %, BambuStudio 18 % |
| `c2-r1-idle-lokyr-b` | 16:16:22 | 31 | done | 4.62 → 3.98 | studio 66 %, WindowServer 20 %, netext 15 % |
| `c2-r1-idle-lokyr-a` | 16:16:55 | 31 | done | 3.98 → 2.77 | studio 61 %, WindowServer 21 %, wdavdaemon_unprivileged 20 % |
| `c2-r2-memory-lokyr-b` | 16:17:28 | 18 | done | 2.77 → 2.33 | studio 62 %, BiomeAgent 20 %, WindowServer 20 % |
| `c2-r2-memory-lokyr-a` | 16:17:48 | 18 | done | 2.33 → 4.64 | studio 62 %, WindowServer 20 %, wdavdaemon_enterprise 12 % |
| `c2-r3-latency-lokyr-b` | 16:18:07 | 14 | done | 4.64 → 4.18 | studio 57 %, WindowServer 29 %, Code Helper (Renderer) 20 % |
| `c2-r3-latency-lokyr-a` | 16:18:24 | 14 | done | 4.18 → 3.72 | studio 52 %, WindowServer 34 %, MenuBarAgent 18 % |
| `c2-r4-scroll-lokyr-b` | 16:18:40 | 11 | done | 3.72 → 3.20 | wdavdaemon_enterprise 101 %, studio 60 %, WindowServer 25 % |
| `c2-r4-scroll-lokyr-a` | 16:18:53 | 11 | done | 3.20 → 3.11 | studio 46 %, WindowServer 36 %, MenuBarAgent 17 % |
| `c2-r5-throughput-lokyr-b` | 16:19:05 | 2 | done | 3.02 → 3.02 | studio 56 %, WindowServer 44 %, wdavdaemon_unprivileged 19 % |
| `c2-r5-throughput-lokyr-a` | 16:19:09 | 2 | done | 3.02 → 3.18 | duetexpertd 65 %, studio 59 %, WindowServer 38 % |
| `c2-r6-throughput-lokyr-b` | 16:19:13 | 1 | done | 3.18 → 3.18 | studio 56 %, WindowServer 39 %, BiomeAgent 19 % |
| `c2-r6-throughput-lokyr-a` | 16:19:16 | 1 | done | 3.32 → 3.32 | studio 61 %, WindowServer 44 %, wdavdaemon_unprivileged 20 % |
