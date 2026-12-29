# ttybench session check

Measured from 2026-12-28 22:38 to 23:01 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped; 4 run again, disturbed by another process, 1 kept disturbed.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612201005) |
| lokyr-b | 1.9.1 (202612281812) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2982 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.2982 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 12.14 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 11.88 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0496 | 0.0526 | +0.0030 (+6.0 %) | -0.0035 … +0.0072 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2982 | 0.2982 | +0.0000 (+0.0 %) | -0.2981 … +0.2981 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0568 | 0.0602 | +0.0034 (+5.9 %) | -0.0090 … +0.0090 | within the noise |
| memory · Its memory's footprint (MiB) | 60.41 | 60.71 | +0.30 (+0.5 %) | +0.22 … +0.39 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 31.27 | 31.57 | +0.30 (+1.0 %) | +0.22 … +0.39 | **worse** |
| memory · Its memory's peak footprint (MiB) | 222.4 | 224.7 | +2.3 (+1.0 %) | +0.3 … +4.3 | **worse** |
| latency · A key to its echo (ms) | 12.14 | 11.88 | -0.25 (-2.1 %) | -6.29 … +6.48 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.44 | 48.73 | -0.70 (-1.4 %) | -3.59 … +2.67 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.54 | 2.58 | +0.03 (+1.4 %) | -0.03 … +0.10 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 328.9 | 317.5 | -11.4 (-3.5 %) | -12.7 … -10.1 | **worse** |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 233.2 | 232.2 | -1.0 (-0.4 %) | -9.7 … +7.6 | within the noise |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 328.3 | 317.1 | -11.2 (-3.4 %) | -12.3 … -10.0 | **worse** |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 232.2 | 231.2 | -1.1 (-0.5 %) | -9.6 … +7.4 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0496 | 0.0459 … 0.0504 | 0.0667 | 0.0471 ± 0.0125 | 0.0254 … 0.0675 | 20 (2) | 0.0501, 0.0491 |
| lokyr-b | 0.0526 | 0.0466 … 0.0546 | 0.0643 | 0.0485 ± 0.0121 | 0.0216 … 0.0658 | 20 (2) | 0.0506, 0.0532 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4968 | 0.9939 | 0.2982 ± 0.4673 | 0.0000 … 0.9946 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.4968 | 0.9941 | 0.2982 ± 0.4673 | 0.0000 … 0.9947 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0568 | 0.0538 … 0.0677 | 0.0768 | 0.0569 ± 0.0161 | 0.0286 … 0.0795 | 20 (2) | 0.0643, 0.0548 |
| lokyr-b | 0.0602 | 0.0561 … 0.0649 | 0.0733 | 0.0575 ± 0.0143 | 0.0260 … 0.0739 | 20 (2) | 0.0602, 0.0601 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.41 | 60.38 … 60.44 | 60.44 | 60.41 ± 0.04 | 60.38 … 60.44 | 2 (2) | 60.38, 60.44 |
| lokyr-b | 60.71 | 60.66 … 60.77 | 60.76 | 60.71 ± 0.08 | 60.66 … 60.77 | 2 (2) | 60.77, 60.66 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.27 | 31.24 … 31.30 | 31.30 | 31.27 ± 0.04 | 31.24 … 31.30 | 2 (2) | 31.24, 31.30 |
| lokyr-b | 31.57 | 31.52 … 31.63 | 31.62 | 31.57 ± 0.08 | 31.52 … 31.63 | 2 (2) | 31.63, 31.52 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 222.4 | 222.3 … 222.5 | 222.5 | 222.4 ± 0.1 | 222.3 … 222.5 | 2 (2) | 222.3, 222.5 |
| lokyr-b | 224.7 | 222.8 … 226.7 | 226.5 | 224.7 ± 2.8 | 222.8 … 226.7 | 2 (2) | 222.8, 226.7 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.14 | 10.75 … 17.79 | 24.53 | 14.31 ± 4.96 | 9.11 … 28.35 | 100 (2) | 16.77, 10.82 |
| lokyr-b | 11.88 | 10.68 … 18.45 | 26.75 | 14.70 ± 5.84 | 8.73 … 29.87 | 100 (2) | 16.58, 10.88 |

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
| lokyr-a | 49.44 | 48.18 … 50.74 | 62.70 | 49.95 ± 7.96 | 31.12 … 65.99 | 238 (2) | 50.35, 49.10 |
| lokyr-b | 48.73 | 46.31 … 52.14 | 62.72 | 49.95 ± 8.43 | 24.97 … 67.42 | 238 (2) | 50.26, 47.83 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.54 | 2.54 … 2.55 | 2.55 | 2.54 ± 0.01 | 2.54 … 2.55 | 2 (2) | 2.55, 2.54 |
| lokyr-b | 2.58 | 2.52 … 2.63 | 2.63 | 2.58 ± 0.08 | 2.52 … 2.63 | 2 (2) | 2.63, 2.52 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 328.9 | 328.4 … 329.3 | 329.3 | 328.9 ± 0.6 | 328.4 … 329.3 | 2 (2) | 328.4, 329.3 |
| lokyr-b | 317.5 | 316.6 … 318.3 | 318.3 | 317.5 ± 1.2 | 316.6 … 318.3 | 2 (2) | 316.6, 318.3 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 233.2 | 230.4 … 236.1 | 235.8 | 233.2 ± 4.1 | 230.4 … 236.1 | 2 (2) | 236.1, 230.4 |
| lokyr-b | 232.2 | 226.5 … 238.0 | 237.4 | 232.2 ± 8.1 | 226.5 … 238.0 | 2 (2) | 238.0, 226.5 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 328.3 | 327.8 … 328.7 | 328.6 | 328.3 ± 0.6 | 327.8 … 328.7 | 2 (2) | 327.8, 328.7 |
| lokyr-b | 317.1 | 316.4 … 317.8 | 317.7 | 317.1 ± 1.0 | 316.4 … 317.8 | 2 (2) | 316.4, 317.8 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 232.2 | 229.4 … 235.0 | 234.8 | 232.2 ± 4.0 | 229.4 … 235.0 | 2 (2) | 235.0, 229.4 |
| lokyr-b | 231.2 | 225.5 … 236.8 | 236.3 | 231.2 ± 8.0 | 225.5 … 236.8 | 2 (2) | 236.8, 225.5 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 22:38:43 | 31 | done | 21 s | 1.49 → 1.53 | Code Helper (Renderer) 24 %, WindowServer 17 %, a security agent 13 % |  |
| `c1-r1-idle-lokyr-b` | 22:39:43 | 31 | done | 21 s | 1.35 → 1.11 | Code Helper (Renderer) 62 %, a security agent 45 %, WindowServer 21 % |  |
| `c1-r2-memory-lokyr-a` | 22:40:43 | 18 | done | 21 s | 1.05 → 1.12 | Code Helper (Renderer) 20 %, WindowServer 17 %, jetbrains-toolbox 17 % |  |
| `c1-r2-memory-lokyr-b` | 22:41:30 | 18 | done | 21 s | 1.07 → 1.38 | WindowServer 15 % |  |
| `c1-r3-latency-lokyr-a` | 22:42:17 | 14 | disturbed, run again | 21 s | 1.42 → 1.40 | Code Helper (Renderer) 84 %, a security agent 29 %, WindowServer 22 % | duetexpertd 70 % for 6 s |
| `c1-r3-latency-lokyr-a` | 22:43:00 | 14 | disturbed, run again | 21 s | 1.41 → 1.24 | WindowServer 18 % | Google Chrome Helper (Aperitif Renderer) 32 % for 4 s |
| `c1-r3-latency-lokyr-a` | 22:43:43 | 14 | kept disturbed | 21 s | 1.25 → 1.45 | mdbulkimport 54 %, launchd 24 %, WindowServer 23 % | duetexpertd 82 % for 4 s |
| `c1-r3-latency-lokyr-b` | 22:44:48 | 15 | done | 42 s | 1.66 → 1.44 | WindowServer 24 %, Code Helper (Renderer) 24 %, jetbrains-toolbox 18 % |  |
| `c1-r4-scroll-lokyr-a` | 22:45:31 | 11 | done | 21 s | 1.88 → 1.75 | Code Helper (Renderer) 87 %, WindowServer 25 %, a security agent 18 % |  |
| `c1-r4-scroll-lokyr-b` | 22:46:11 | 11 | done | 21 s | 1.78 → 1.58 | WindowServer 23 %, Code Helper (Renderer) 20 %, BiomeAgent 18 % |  |
| `c1-r5-throughput-lokyr-a` | 22:46:50 | 2 | done | 21 s | 1.33 → 1.33 | WindowServer 20 % |  |
| `c1-r5-throughput-lokyr-b` | 22:47:21 | 2 | done | 21 s | 1.20 → 1.34 | WindowServer 22 % |  |
| `c1-r6-throughput-lokyr-a` | 22:47:53 | 1 | done | 21 s | 1.08 → 1.32 | WindowServer 28 %, Code Helper (Renderer) 17 % |  |
| `c1-r6-throughput-lokyr-b` | 22:48:44 | 1 | done | 43 s | 1.70 → 1.64 | WindowServer 26 %, Code Helper (Renderer) 26 %, a security agent 18 % |  |
| `c2-r1-idle-lokyr-b` | 22:49:14 | 31 | done | 21 s | 1.50 → 1.62 | a security agent 95 %, Code Helper (Renderer) 22 %, a security agent 19 % |  |
| `c2-r1-idle-lokyr-a` | 22:50:14 | 31 | done | 21 s | 1.43 → 1.26 | Code Helper (Renderer) 27 %, WindowServer 21 %, BiomeAgent 21 % |  |
| `c2-r2-memory-lokyr-b` | 22:51:14 | 18 | disturbed, run again | 21 s | 1.30 → 1.36 |  | duetexpertd 66 % for 6 s |
| `c2-r2-memory-lokyr-b` | 22:52:01 | 18 | done | 21 s | 1.51 → 1.56 | a security agent 20 %, Code Helper (Renderer) 18 %, BiomeAgent 16 % |  |
| `c2-r2-memory-lokyr-a` | 22:53:31 | 18 | done | 1 min 4 s | 1.31 → 1.09 | Code Helper (Renderer) 10 %, WindowServer 10 % |  |
| `c2-r3-latency-lokyr-b` | 22:54:18 | 14 | disturbed, run again | 21 s | 0.93 → 0.94 | WindowServer 25 %, Code Helper (Renderer) 10 % | Google Chrome Helper (Aperitif Renderer) 45 % for 4 s |
| `c2-r3-latency-lokyr-b` | 22:55:01 | 14 | done | 21 s | 0.96 → 1.11 | WindowServer 24 %, Code Helper (Renderer) 20 %, a security agent 19 % |  |
| `c2-r3-latency-lokyr-a` | 22:55:55 | 15 | done | 32 s | 1.79 → 1.46 | WindowServer 24 % |  |
| `c2-r4-scroll-lokyr-b` | 22:56:39 | 10 | done | 21 s | 1.23 → 1.12 | WindowServer 23 %, Code Helper (Renderer) 20 %, BiomeAgent 17 % |  |
| `c2-r4-scroll-lokyr-a` | 22:57:18 | 11 | done | 21 s | 1.07 → 1.13 | a security agent 32 %, WindowServer 27 %, Code Helper (Renderer) 20 % |  |
| `c2-r5-throughput-lokyr-b` | 22:59:01 | 2 | done | 1 min 25 s | 1.16 → 1.16 | WindowServer 25 %, Code Helper (Renderer) 18 %, a security agent 14 % |  |
| `c2-r5-throughput-lokyr-a` | 22:59:43 | 2 | done | 32 s | 2.12 → 2.12 | WindowServer 22 %, Code Helper (Renderer) 13 % |  |
| `c2-r6-throughput-lokyr-b` | 23:00:57 | 1 | done | 1 min 4 s | 1.74 → 1.76 | WindowServer 27 %, Code Helper (Renderer) 25 %, a security agent 18 % |  |
| `c2-r6-throughput-lokyr-a` | 23:01:27 | 1 | done | 21 s | 1.43 → 1.56 | WindowServer 25 %, Code Helper (Renderer) 19 %, a security agent 11 % |  |
