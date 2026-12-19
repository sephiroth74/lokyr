# ttybench session check

Measured from 2026-12-19 13:32 to 13:38 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.0 (202612170551) |
| lokyr-b | 1.9.0 (202612190847) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3979 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3977 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 11.82 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 12.19 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0552 | 0.0553 | +0.0000 (+0.1 %) | -0.0066 … +0.0039 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3979 | 0.3977 | -0.0002 (-0.1 %) | -0.4475 … +0.3976 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0611 | 0.0636 | +0.0024 (+4.0 %) | -0.0055 … +0.0082 | within the noise |
| memory · Its memory's footprint (MiB) | 60.90 | 60.78 | -0.12 (-0.2 %) | -0.20 … -0.05 | better |
| memory · Its memory's footprint without the GPU's (MiB) | 31.76 | 31.63 | -0.12 (-0.4 %) | -0.20 … -0.05 | better |
| memory · Its memory's peak footprint (MiB) | 222.9 | 222.7 | -0.2 (-0.1 %) | -0.3 … -0.1 | better |
| latency · A key to its echo (ms) | 11.82 | 12.19 | +0.37 (+3.1 %) | -0.30 … +1.02 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.74 | 49.93 | +0.19 (+0.4 %) | -2.20 … +2.54 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.55 | 2.38 | -0.17 (-6.8 %) | -0.27 … -0.07 | better |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 317.0 | 318.6 | +1.6 (+0.5 %) | -0.4 … +3.6 | within the noise |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 227.4 | 224.2 | -3.2 (-1.4 %) | -8.3 … +1.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 316.2 | 317.8 | +1.6 (+0.5 %) | -0.4 … +3.6 | within the noise |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 226.0 | 223.2 | -2.8 (-1.3 %) | -8.0 … +2.3 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0552 | 0.0538 … 0.0592 | 0.0668 | 0.0534 ± 0.0148 | 0.0211 … 0.0884 | 20 (2) | 0.0567, 0.0552 |
| lokyr-b | 0.0553 | 0.0506 … 0.0589 | 0.0664 | 0.0535 ± 0.0149 | 0.0284 … 0.0977 | 20 (2) | 0.0537, 0.0558 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.9930 | 1.0460 | 0.3979 ± 0.5956 | 0.0000 … 1.9949 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9931 | 1.0467 | 0.3977 ± 0.5946 | 0.0000 … 1.9869 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0611 | 0.0586 … 0.0676 | 0.0772 | 0.0611 ± 0.0148 | 0.0308 … 0.1004 | 20 (2) | 0.0643, 0.0597 |
| lokyr-b | 0.0636 | 0.0608 … 0.0683 | 0.0744 | 0.0633 ± 0.0152 | 0.0360 … 0.1089 | 20 (2) | 0.0628, 0.0650 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.90 | 60.83 … 60.97 | 60.96 | 60.90 ± 0.10 | 60.83 … 60.97 | 2 (2) | 60.97, 60.83 |
| lokyr-b | 60.78 | 60.77 … 60.78 | 60.78 | 60.78 ± 0.01 | 60.77 … 60.78 | 2 (2) | 60.77, 60.78 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.76 | 31.69 … 31.83 | 31.82 | 31.76 ± 0.10 | 31.69 … 31.83 | 2 (2) | 31.83, 31.69 |
| lokyr-b | 31.63 | 31.63 … 31.64 | 31.64 | 31.63 ± 0.01 | 31.63 … 31.64 | 2 (2) | 31.63, 31.64 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 222.9 | 222.8 … 223.0 | 223.0 | 222.9 ± 0.1 | 222.8 … 223.0 | 2 (2) | 223.0, 222.8 |
| lokyr-b | 222.7 | 222.7 … 222.7 | 222.7 | 222.7 ± 0.0 | 222.7 … 222.7 | 2 (2) | 222.7, 222.7 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.82 | 11.17 … 12.33 | 21.60 | 12.57 ± 3.77 | 7.82 … 29.80 | 100 (2) | 11.48, 12.12 |
| lokyr-b | 12.19 | 11.75 … 12.38 | 16.80 | 12.70 ± 2.82 | 8.19 … 28.85 | 100 (2) | 12.28, 11.93 |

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
| lokyr-a | 49.74 | 48.56 … 50.86 | 61.32 | 49.91 ± 8.38 | 20.07 … 80.21 | 238 (2) | 50.36, 49.27 |
| lokyr-b | 49.93 | 47.92 … 51.77 | 62.94 | 49.94 ± 8.55 | 29.88 … 75.15 | 238 (2) | 49.13, 50.31 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.55 | 2.55 … 2.56 | 2.56 | 2.55 ± 0.00 | 2.55 … 2.56 | 2 (2) | 2.55, 2.56 |
| lokyr-b | 2.38 | 2.28 … 2.48 | 2.47 | 2.38 ± 0.14 | 2.28 … 2.48 | 2 (2) | 2.48, 2.28 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 317.0 | 315.3 … 318.7 | 318.6 | 317.0 ± 2.4 | 315.3 … 318.7 | 2 (2) | 315.3, 318.7 |
| lokyr-b | 318.6 | 318.4 … 318.9 | 318.9 | 318.6 ± 0.4 | 318.4 … 318.9 | 2 (2) | 318.4, 318.9 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 227.4 | 223.0 … 231.7 | 231.3 | 227.4 ± 6.1 | 223.0 … 231.7 | 2 (2) | 231.7, 223.0 |
| lokyr-b | 224.2 | 223.4 … 224.9 | 224.9 | 224.2 ± 1.1 | 223.4 … 224.9 | 2 (2) | 224.9, 223.4 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 316.2 | 314.5 … 318.0 | 317.8 | 316.2 ± 2.4 | 314.5 … 318.0 | 2 (2) | 314.5, 318.0 |
| lokyr-b | 317.8 | 317.6 … 318.1 | 318.1 | 317.8 ± 0.4 | 317.6 … 318.1 | 2 (2) | 317.6, 318.1 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 226.0 | 221.6 … 230.4 | 230.0 | 226.0 ± 6.2 | 221.6 … 230.4 | 2 (2) | 230.4, 221.6 |
| lokyr-b | 223.2 | 222.4 … 223.9 | 223.9 | 223.2 ± 1.1 | 222.4 … 223.9 | 2 (2) | 223.9, 222.4 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 13:32:50 | 31 | done | 1.96 → 1.69 | Code Helper (Renderer) 21 %, WindowServer 20 %, BiomeAgent 15 % |
| `c1-r1-idle-lokyr-b` | 13:33:23 | 31 | done | 1.69 → 1.75 | WindowServer 17 %, Code Helper (Renderer) 16 % |
| `c1-r2-memory-lokyr-a` | 13:33:56 | 18 | done | 1.85 → 1.58 | WindowServer 17 %, Code Helper (Renderer) 17 %, wdavdaemon_unprivileged 16 % |
| `c1-r2-memory-lokyr-b` | 13:34:16 | 18 | done | 1.54 → 1.56 | WindowServer 17 %, Code Helper (Renderer) 17 %, BiomeAgent 15 % |
| `c1-r3-latency-lokyr-a` | 13:34:37 | 14 | done | 1.76 → 1.65 | WindowServer 25 %, donotdisturbd 15 %, BiomeAgent 14 % |
| `c1-r3-latency-lokyr-b` | 13:34:53 | 15 | done | 1.65 → 1.58 | WindowServer 27 %, Code Helper (Renderer) 20 %, coreaudiod 15 % |
| `c1-r4-scroll-lokyr-a` | 13:35:10 | 11 | done | 1.58 → 1.73 | WindowServer 30 %, Code Helper (Renderer) 14 %, MenuBarAgent 12 % |
| `c1-r4-scroll-lokyr-b` | 13:35:22 | 11 | done | 1.67 → 1.63 | WindowServer 29 %, Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 16 % |
| `c1-r5-throughput-lokyr-a` | 13:35:35 | 2 | done | 1.63 → 2.22 | WindowServer 31 %, Code Helper (Renderer) 19 %, BiomeAgent 13 % |
| `c1-r5-throughput-lokyr-b` | 13:35:39 | 2 | done | 2.22 → 2.22 | WindowServer 33 %, Code Helper (Renderer) 20 %, BiomeAgent 17 % |
| `c1-r6-throughput-lokyr-a` | 13:35:43 | 1 | done | 2.12 → 2.12 | WindowServer 30 %, Code Helper (Renderer) 12 % |
| `c1-r6-throughput-lokyr-b` | 13:35:46 | 1 | done | 1.95 → 1.95 | WindowServer 34 %, Mac SSO Extension 23 %, Code Helper (Renderer) 21 % |
| `c2-r1-idle-lokyr-b` | 13:35:50 | 31 | done | 1.95 → 1.66 | WindowServer 18 %, BiomeAgent 13 %, Code Helper (Renderer) 11 % |
| `c2-r1-idle-lokyr-a` | 13:36:23 | 31 | done | 1.69 → 1.37 | WindowServer 21 %, Code Helper (Renderer) 19 %, BiomeAgent 14 % |
| `c2-r2-memory-lokyr-b` | 13:36:56 | 18 | done | 1.37 → 1.56 |  |
| `c2-r2-memory-lokyr-a` | 13:37:16 | 18 | done | 1.56 → 1.96 | sysmond 35 %, Code Helper (Renderer) 16 %, WindowServer 15 % |
| `c2-r3-latency-lokyr-b` | 13:37:36 | 15 | done | 1.96 → 1.89 | WindowServer 28 %, BiomeAgent 27 %, wdavdaemon_unprivileged 22 % |
| `c2-r3-latency-lokyr-a` | 13:37:53 | 14 | done | 1.89 → 1.68 | wdavdaemon_unprivileged 175 %, Code Helper (Renderer) 77 %, wdavdaemon 38 % |
| `c2-r4-scroll-lokyr-b` | 13:38:09 | 11 | done | 1.70 → 1.59 | wdavdaemon_unprivileged 93 %, WindowServer 29 %, Code Helper (Renderer) 21 % |
| `c2-r4-scroll-lokyr-a` | 13:38:22 | 11 | done | 1.59 → 1.58 | WindowServer 29 %, Code Helper (Renderer) 19 %, wdavdaemon_unprivileged 15 % |
| `c2-r5-throughput-lokyr-b` | 13:38:34 | 2 | done | 1.54 → 1.54 | WindowServer 28 %, runningboardd 12 % |
| `c2-r5-throughput-lokyr-a` | 13:38:38 | 2 | done | 1.49 → 1.49 | WindowServer 32 %, Code Helper (Renderer) 17 %, wdavdaemon_unprivileged 13 % |
| `c2-r6-throughput-lokyr-b` | 13:38:42 | 1 | done | 1.49 → 1.77 | WindowServer 36 %, Code Helper (Renderer) 16 % |
| `c2-r6-throughput-lokyr-a` | 13:38:45 | 1 | done | 1.77 → 1.77 | WindowServer 29 % |
