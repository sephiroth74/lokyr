# ttybench session check

Measured from 2026-12-10 17:45 to 17:51 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612101450) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2979 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3980 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 11.61 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.82 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0519 | 0.0518 | -0.0001 (-0.2 %) | -0.0091 … +0.0053 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2979 | 0.3980 | +0.1001 (+33.6 %) | -0.2482 … +0.4503 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0592 | 0.0591 | -0.0001 (-0.1 %) | -0.0085 … +0.0050 | within the noise |
| memory · Its memory's footprint (MiB) | 60.65 | 60.75 | +0.10 (+0.2 %) | -0.14 … +0.34 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 31.51 | 31.61 | +0.10 (+0.3 %) | -0.14 … +0.34 | within the noise |
| memory · Its memory's peak footprint (MiB) | 224.6 | 226.7 | +2.1 (+0.9 %) | -0.2 … +4.3 | within the noise |
| latency · A key to its echo (ms) | 11.61 | 11.82 | +0.20 (+1.8 %) | -0.29 … +0.52 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 47.61 | 48.84 | +1.23 (+2.6 %) | -0.73 … +2.81 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.67 | 2.64 | -0.03 (-1.1 %) | -0.07 … +0.01 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 311.8 | 302.8 | -9.0 (-2.9 %) | -11.0 … -7.0 | **worse** |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 219.3 | 219.8 | +0.4 (+0.2 %) | -2.9 … +3.7 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 311.2 | 302.2 | -8.9 (-2.9 %) | -10.9 … -7.0 | **worse** |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 218.5 | 218.8 | +0.3 (+0.1 %) | -3.0 … +3.6 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0519 | 0.0495 … 0.0570 | 0.0574 | 0.0474 ± 0.0119 | 0.0256 … 0.0593 | 20 (2) | 0.0513, 0.0526 |
| lokyr-b | 0.0518 | 0.0444 … 0.0557 | 0.0640 | 0.0485 ± 0.0131 | 0.0266 … 0.0782 | 20 (2) | 0.0477, 0.0537 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4968 | 0.9944 | 0.2979 ± 0.4669 | 0.0000 … 0.9952 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.9937 | 1.0484 | 0.3980 ± 0.5959 | 0.0000 … 1.9965 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0592 | 0.0579 … 0.0638 | 0.0743 | 0.0558 ± 0.0147 | 0.0293 … 0.0750 | 20 (2) | 0.0588, 0.0623 |
| lokyr-b | 0.0591 | 0.0534 … 0.0632 | 0.0855 | 0.0573 ± 0.0178 | 0.0293 … 0.0894 | 20 (2) | 0.0570, 0.0594 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.65 | 60.60 … 60.71 | 60.70 | 60.65 ± 0.08 | 60.60 … 60.71 | 2 (2) | 60.60, 60.71 |
| lokyr-b | 60.75 | 60.56 … 60.94 | 60.92 | 60.75 ± 0.27 | 60.56 … 60.94 | 2 (2) | 60.94, 60.56 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.51 | 31.46 … 31.56 | 31.56 | 31.51 ± 0.08 | 31.46 … 31.56 | 2 (2) | 31.46, 31.56 |
| lokyr-b | 31.61 | 31.42 … 31.80 | 31.78 | 31.61 ± 0.27 | 31.42 … 31.80 | 2 (2) | 31.80, 31.42 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 224.6 | 222.5 … 226.7 | 226.5 | 224.6 ± 3.0 | 222.5 … 226.7 | 2 (2) | 222.5, 226.7 |
| lokyr-b | 226.7 | 226.5 … 226.8 | 226.8 | 226.7 ± 0.2 | 226.5 … 226.8 | 2 (2) | 226.8, 226.5 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 11.61 | 11.39 … 11.93 | 15.43 | 12.26 ± 3.03 | 8.63 … 36.19 | 100 (2) | 11.80, 11.60 |
| lokyr-b | 11.82 | 11.47 … 12.09 | 17.62 | 12.58 ± 3.20 | 9.63 … 30.46 | 100 (2) | 11.95, 11.68 |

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
| lokyr-a | 47.61 | 46.83 … 49.11 | 63.68 | 49.88 ± 8.44 | 30.38 … 71.34 | 238 (2) | 48.39, 47.33 |
| lokyr-b | 48.84 | 47.59 … 50.22 | 62.46 | 50.09 ± 8.76 | 19.93 … 76.68 | 238 (2) | 48.61, 49.17 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.67 | 2.66 … 2.68 | 2.68 | 2.67 ± 0.01 | 2.66 … 2.68 | 2 (2) | 2.66, 2.68 |
| lokyr-b | 2.64 | 2.60 … 2.67 | 2.67 | 2.64 ± 0.05 | 2.60 … 2.67 | 2 (2) | 2.67, 2.60 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 311.8 | 309.8 … 313.7 | 313.5 | 311.8 ± 2.7 | 309.8 … 313.7 | 2 (2) | 313.7, 309.8 |
| lokyr-b | 302.8 | 302.7 … 302.8 | 302.8 | 302.8 ± 0.1 | 302.7 … 302.8 | 2 (2) | 302.8, 302.7 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 219.3 | 217.4 … 221.3 | 221.1 | 219.3 ± 2.8 | 217.4 … 221.3 | 2 (2) | 217.4, 221.3 |
| lokyr-b | 219.8 | 218.5 … 221.1 | 221.0 | 219.8 ± 1.9 | 218.5 … 221.1 | 2 (2) | 221.1, 218.5 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 311.2 | 309.2 … 313.1 | 312.9 | 311.2 ± 2.7 | 309.2 … 313.1 | 2 (2) | 313.1, 309.2 |
| lokyr-b | 302.2 | 302.2 … 302.3 | 302.3 | 302.2 ± 0.1 | 302.2 … 302.3 | 2 (2) | 302.3, 302.2 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 218.5 | 216.6 … 220.4 | 220.3 | 218.5 ± 2.7 | 216.6 … 220.4 | 2 (2) | 216.6, 220.4 |
| lokyr-b | 218.8 | 217.5 … 220.1 | 220.0 | 218.8 ± 1.9 | 217.5 … 220.1 | 2 (2) | 220.1, 217.5 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 17:45:45 | 31 | done | 1.51 → 1.46 |  |
| `c1-r1-idle-lokyr-b` | 17:46:18 | 31 | done | 1.46 → 1.67 | wdavdaemon_unprivileged 16 %, WindowServer 12 %, MenuBarAgent 12 % |
| `c1-r2-memory-lokyr-a` | 17:46:51 | 18 | done | 1.69 → 1.47 | Code Helper (Renderer) 97 %, BiomeAgent 16 %, WindowServer 16 % |
| `c1-r2-memory-lokyr-b` | 17:47:12 | 18 | done | 1.43 → 1.42 | wdavdaemon_unprivileged 25 %, BiomeAgent 20 %, Code Helper (Renderer) 20 % |
| `c1-r3-latency-lokyr-a` | 17:47:32 | 15 | done | 1.38 → 1.32 | Code Helper (Renderer) 92 %, WindowServer 26 %, MenuBarAgent 18 % |
| `c1-r3-latency-lokyr-b` | 17:47:49 | 14 | done | 1.54 → 1.55 | WindowServer 25 %, MenuBarAgent 18 %, netext 14 % |
| `c1-r4-scroll-lokyr-a` | 17:48:05 | 11 | done | 1.55 → 1.47 | WindowServer 27 %, MenuBarAgent 17 %, Code Helper (Renderer) 12 % |
| `c1-r4-scroll-lokyr-b` | 17:48:17 | 11 | done | 1.43 → 1.29 | netext 27 %, WindowServer 24 %, BiomeAgent 15 % |
| `c1-r5-throughput-lokyr-a` | 17:48:30 | 2 | done | 1.29 → 1.29 | WindowServer 44 %, MenuBarAgent 14 %, Code Helper (Renderer) 12 % |
| `c1-r5-throughput-lokyr-b` | 17:48:34 | 3 | done | 1.27 → 1.27 | WindowServer 39 %, Code Helper (Renderer) 23 %, BiomeAgent 20 % |
| `c1-r6-throughput-lokyr-a` | 17:48:38 | 1 | done | 1.24 → 1.24 | Code Helper (Renderer) 100 %, WindowServer 38 %, Vorssaint 22 % |
| `c1-r6-throughput-lokyr-b` | 17:48:42 | 1 | done | 1.24 → 1.46 | WindowServer 36 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 17 % |
| `c2-r1-idle-lokyr-b` | 17:48:45 | 31 | done | 1.46 → 1.72 | MenuBarAgent 14 %, WindowServer 14 % |
| `c2-r1-idle-lokyr-a` | 17:49:18 | 31 | done | 1.66 → 1.52 | Code Helper (Renderer) 34 %, MenuBarAgent 14 %, WindowServer 12 % |
| `c2-r2-memory-lokyr-b` | 17:49:51 | 18 | done | 1.52 → 1.61 | Code Helper (Renderer) 21 %, MenuBarAgent 16 %, wdavdaemon_unprivileged 16 % |
| `c2-r2-memory-lokyr-a` | 17:50:11 | 18 | done | 1.61 → 1.77 | wdavdaemon_unprivileged 148 %, Code Helper (Renderer) 102 %, wdavdaemon 28 % |
| `c2-r3-latency-lokyr-b` | 17:50:30 | 15 | done | 1.95 → 1.90 | wdavdaemon_unprivileged 60 %, Code Helper (Renderer) 42 %, WindowServer 30 % |
| `c2-r3-latency-lokyr-a` | 17:50:47 | 14 | done | 1.90 → 1.70 | WindowServer 26 %, Code Helper (Renderer) 23 %, MenuBarAgent 19 % |
| `c2-r4-scroll-lokyr-b` | 17:51:04 | 11 | done | 1.70 → 1.75 | WindowServer 26 %, Code Helper (Renderer) 23 %, MenuBarAgent 19 % |
| `c2-r4-scroll-lokyr-a` | 17:51:16 | 11 | done | 1.75 → 1.70 | WindowServer 24 %, MenuBarAgent 18 %, Code Helper (Renderer) 12 % |
| `c2-r5-throughput-lokyr-b` | 17:51:29 | 2 | done | 1.70 → 2.37 | WindowServer 45 % |
| `c2-r5-throughput-lokyr-a` | 17:51:33 | 2 | done | 2.37 → 2.42 | WindowServer 43 %, MenuBarAgent 17 %, wdavdaemon_unprivileged 13 % |
| `c2-r6-throughput-lokyr-b` | 17:51:37 | 1 | done | 2.42 → 2.42 | Code Helper (Renderer) 41 %, WindowServer 39 %, MenuBarAgent 19 % |
| `c2-r6-throughput-lokyr-a` | 17:51:40 | 1 | done | 2.22 → 2.22 | WindowServer 40 %, sysmond 26 %, Code Helper (Renderer) 25 % |
