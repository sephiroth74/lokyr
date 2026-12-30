# ttybench session check

Measured from 2026-12-30 15:56 to 16:34 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 24 runs: 24 done, 0 failed, 0 skipped; 9 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| lokyr-a | 1.10.0 (202612291631) |
| lokyr-b | 1.10.0 (202612301353) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.2986 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.2984 /s | ≤ 0.5 /s | ✔ held |
| latency · A key to its echo, its median | lokyr-a | 12.28 ms | ≤ 33.3 ms | ✔ held |
| latency · A key to its echo, its median | lokyr-b | 13.14 ms | ≤ 33.3 ms | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0499 | 0.0515 | +0.0015 (+3.1 %) | -0.0085 … +0.0050 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.2986 | 0.2984 | -0.0002 (-0.1 %) | -0.2985 … +0.2981 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0619 | 0.0578 | -0.0041 (-6.7 %) | -0.0100 … +0.0057 | within the noise |
| memory · Its memory's footprint (MiB) | 60.47 | 60.51 | +0.04 (+0.1 %) | -0.19 … +0.27 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB) | 31.33 | 31.37 | +0.04 (+0.1 %) | -0.19 … +0.27 | within the noise |
| memory · Its memory's peak footprint (MiB) | 222.4 | 222.5 | +0.1 (+0.0 %) | -0.1 … +0.2 | within the noise |
| latency · A key to its echo (ms) | 12.28 | 13.14 | +0.86 (+7.0 %) | -5.38 … +6.66 | within the noise |
| latency · Keys of no echo seen (keys) | 0 | 0 | +0 | +0 … +0 | within the noise |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 51.52 | 50.50 | -1.03 (-2.0 %) | -5.12 … +3.04 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.48 | 2.51 | +0.03 (+1.1 %) | -0.08 … +0.14 | within the noise |
| throughput · Its rate to the last write (MiB/s), mib 256, text plain | 324.5 | 329.4 | +4.9 (+1.5 %) | +0.2 … +9.6 | better |
| throughput · Its rate to the last write (MiB/s), count 10000000, text numbers | 231.0 | 227.5 | -3.5 (-1.5 %) | -6.4 … -0.5 | **worse** |
| throughput · Its rate to the quiet (MiB/s), mib 256, text plain | 323.9 | 328.7 | +4.9 (+1.5 %) | +0.2 … +9.5 | better |
| throughput · Its rate to the quiet (MiB/s), count 10000000, text numbers | 229.9 | 226.4 | -3.5 (-1.5 %) | -6.3 … -0.6 | **worse** |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0499 | 0.0476 … 0.0591 | 0.0612 | 0.0485 ± 0.0125 | 0.0252 … 0.0640 | 20 (2) | 0.0510, 0.0491 |
| lokyr-b | 0.0515 | 0.0466 … 0.0539 | 0.0640 | 0.0481 ± 0.0130 | 0.0208 … 0.0659 | 20 (2) | 0.0507, 0.0515 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.4969 | 0.9977 | 0.2986 ± 0.4680 | 0.0000 … 0.9982 | 20 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.4968 | 0.9955 | 0.2984 ± 0.4677 | 0.0000 … 0.9975 | 20 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 10.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0619 | 0.0550 … 0.0670 | 0.0708 | 0.0564 ± 0.0151 | 0.0282 … 0.0732 | 20 (2) | 0.0622, 0.0592 |
| lokyr-b | 0.0578 | 0.0545 … 0.0620 | 0.0752 | 0.0552 ± 0.0150 | 0.0242 … 0.0771 | 20 (2) | 0.0578, 0.0591 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.47 | 60.39 … 60.55 | 60.54 | 60.47 ± 0.11 | 60.39 … 60.55 | 2 (2) | 60.55, 60.39 |
| lokyr-b | 60.51 | 60.36 … 60.66 | 60.64 | 60.51 ± 0.21 | 60.36 … 60.66 | 2 (2) | 60.66, 60.36 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.33 | 31.25 … 31.41 | 31.40 | 31.33 ± 0.11 | 31.25 … 31.41 | 2 (2) | 31.41, 31.25 |
| lokyr-b | 31.37 | 31.22 … 31.52 | 31.50 | 31.37 ± 0.21 | 31.22 … 31.52 | 2 (2) | 31.52, 31.22 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 222.4 | 222.4 … 222.5 | 222.5 | 222.4 ± 0.1 | 222.4 … 222.5 | 2 (2) | 222.5, 222.4 |
| lokyr-b | 222.5 | 222.5 … 222.6 | 222.6 | 222.5 ± 0.1 | 222.5 … 222.6 | 2 (2) | 222.6, 222.5 |

## latency

### A key to its echo (ms)

`latency_ms`. Conditions: awake true, beside rest, cols 120, echo tty, jitter_ms 16.666667, keys 50, phase random, refresh_hz 60.0, rounds 1, rows 40, source window, spacing_ms 150.0, to process.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 12.28 | 10.97 … 17.52 | 27.08 | 14.88 ± 5.57 | 8.61 … 28.29 | 100 (2) | 16.11, 11.02 |
| lokyr-b | 13.14 | 11.28 … 18.45 | 24.91 | 15.16 ± 4.98 | 7.11 … 26.75 | 100 (2) | 17.44, 11.47 |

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
| lokyr-a | 51.52 | 48.08 … 53.52 | 63.74 | 50.16 ± 9.02 | 29.85 … 74.09 | 238 (2) | 49.06, 52.86 |
| lokyr-b | 50.50 | 47.10 … 52.38 | 63.42 | 49.94 ± 9.20 | 23.79 … 69.67 | 238 (2) | 49.96, 51.40 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 6.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 2.48 | 2.47 … 2.50 | 2.50 | 2.48 ± 0.02 | 2.47 … 2.50 | 2 (2) | 2.47, 2.50 |
| lokyr-b | 2.51 | 2.42 … 2.60 | 2.59 | 2.51 ± 0.13 | 2.42 … 2.60 | 2 (2) | 2.60, 2.42 |

## throughput

### Its rate to the last write (MiB/s), mib 256, text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 324.5 | 322.2 … 326.8 | 326.6 | 324.5 ± 3.2 | 322.2 … 326.8 | 2 (2) | 322.2, 326.8 |
| lokyr-b | 329.4 | 327.0 … 331.9 | 331.6 | 329.4 ± 3.4 | 327.0 … 331.9 | 2 (2) | 331.9, 327.0 |

### Its rate to the last write (MiB/s), count 10000000, text numbers

`written_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 231.0 | 230.7 … 231.3 | 231.2 | 231.0 ± 0.4 | 230.7 … 231.3 | 2 (2) | 230.7, 231.3 |
| lokyr-b | 227.5 | 224.8 … 230.1 | 229.9 | 227.5 ± 3.8 | 224.8 … 230.1 | 2 (2) | 230.1, 224.8 |

### Its rate to the quiet (MiB/s), mib 256, text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 323.9 | 321.6 … 326.1 | 325.9 | 323.9 ± 3.2 | 321.6 … 326.1 | 2 (2) | 321.6, 326.1 |
| lokyr-b | 328.7 | 326.3 … 331.1 | 330.9 | 328.7 ± 3.4 | 326.3 … 331.1 | 2 (2) | 331.1, 326.3 |

### Its rate to the quiet (MiB/s), count 10000000, text numbers

`quiet_mib_s`. Conditions: count 10000000, rounds 1, text numbers.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 229.9 | 229.6 … 230.2 | 230.2 | 229.9 ± 0.4 | 229.6 … 230.2 | 2 (2) | 229.6, 230.2 |
| lokyr-b | 226.4 | 223.9 … 228.9 | 228.7 | 226.4 ± 3.6 | 223.9 … 228.9 | 2 (2) | 228.9, 223.9 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 15:56:39 | 31 | disturbed, run again | 0 s | 2.61 → 2.08 | WindowServer 18 %, Code Helper (Renderer) 15 % | BackgroundShortcutRunner 64 % for 4 s, siriactionsd 42 % for 4 s |
| `c1-r1-idle-lokyr-a` | 15:57:39 | 31 | done | 21 s | 1.74 → 1.61 | Code Helper (Renderer) 18 %, WindowServer 17 %, BiomeAgent 11 % |  |
| `c1-r1-idle-lokyr-b` | 15:58:49 | 31 | disturbed, run again | 32 s | 1.46 → 1.36 | WindowServer 18 %, a security agent 13 % | Google Chrome Helper (Aperitif Renderer) 62 % for 4 s |
| `c1-r1-idle-lokyr-b` | 15:59:49 | 31 | done | 21 s | 1.18 → 1.27 | Code Helper (Renderer) 20 %, WindowServer 15 %, a security agent 11 % |  |
| `c1-r2-memory-lokyr-a` | 16:00:49 | 18 | disturbed, run again | 21 s | 1.07 → 9.39 | BackgroundShortcutRunner 88 %, duetexpertd 79 %, Vorssaint 30 % | duetexpertd 65 % for 4 s |
| `c1-r2-memory-lokyr-a` | 16:08:33 | 18 | disturbed, run again | 7 min 18 s | 1.25 → 1.38 |  | duetexpertd 70 % for 6 s, Google Chrome Helper (Aperitif Renderer) 63 % for 4 s |
| `c1-r2-memory-lokyr-a` | 16:09:20 | 18 | done | 21 s | 1.95 → 1.66 | a security agent 23 %, BiomeAgent 22 %, Code Helper (Renderer) 20 % |  |
| `c1-r2-memory-lokyr-b` | 16:11:00 | 18 | done | 1 min 15 s | 1.54 → 1.42 | Google Chrome Helper (Aperitif Renderer) 97 %, Code Helper (Renderer) 28 %, a security agent 27 % |  |
| `c1-r3-latency-lokyr-a` | 16:11:47 | 15 | disturbed, run again | 21 s | 1.57 → 1.51 | a security agent 39 %, a security agent 26 %, WindowServer 26 % | a security agent 29 % for 6 s |
| `c1-r3-latency-lokyr-a` | 16:15:11 | 15 | done | 3 min 1 s | 2.46 → 5.45 | Code Helper (Renderer) 56 %, WindowServer 21 %, a security agent 18 % |  |
| `c1-r3-latency-lokyr-b` | 16:17:09 | 15 | disturbed, run again | 1 min 36 s | 2.20 → 2.22 | a security agent 31 %, WindowServer 21 %, Code Helper (Renderer) 20 % | a security agent 33 % for 10 s, python 53 % for 8 s, a security agent 34 % for 8 s, duetexpertd 65 % for 4 s |
| `c1-r3-latency-lokyr-b` | 16:18:25 | 15 | disturbed, run again | 53 s | 1.63 → 1.62 | WindowServer 20 %, Code Helper (Renderer) 15 %, MenuBarAgent 11 % | Google Chrome Helper (Aperitif Renderer) 57 % for 4 s |
| `c1-r3-latency-lokyr-b` | 16:19:19 | 14 | done | 32 s | 1.52 → 1.56 | WindowServer 18 % |  |
| `c1-r4-scroll-lokyr-a` | 16:21:07 | 11 | done | 1 min 25 s | 1.46 → 1.68 | WindowServer 11 % |  |
| `c1-r4-scroll-lokyr-b` | 16:22:08 | 11 | done | 43 s | 1.14 → 1.36 | WindowServer 28 %, Code Helper (Renderer) 22 %, a security agent 16 % |  |
| `c1-r5-throughput-lokyr-a` | 16:22:47 | 2 | done | 21 s | 1.60 → 1.60 | WindowServer 26 %, BiomeAgent 17 %, Code Helper (Renderer) 15 % |  |
| `c1-r5-throughput-lokyr-b` | 16:23:18 | 2 | done | 21 s | 1.73 → 1.73 | WindowServer 24 %, Code Helper (Renderer) 12 % |  |
| `c1-r6-throughput-lokyr-a` | 16:23:49 | 1 | done | 21 s | 1.48 → 1.48 | WindowServer 27 % |  |
| `c1-r6-throughput-lokyr-b` | 16:24:20 | 1 | done | 21 s | 1.50 → 1.50 | WindowServer 20 % |  |
| `c2-r1-idle-lokyr-b` | 16:24:50 | 31 | done | 21 s | 1.58 → 1.79 | Code Helper (Renderer) 17 %, WindowServer 15 % |  |
| `c2-r1-idle-lokyr-a` | 16:25:50 | 31 | done | 21 s | 1.54 → 1.88 | WindowServer 16 %, Code Helper (Renderer) 16 % |  |
| `c2-r2-memory-lokyr-b` | 16:26:50 | 19 | disturbed, run again | 21 s | 2.34 → 2.11 | launchd 28 %, a security agent 21 %, BiomeAgent 18 % | Google Chrome Helper (Aperitif Renderer) 59 % for 4 s |
| `c2-r2-memory-lokyr-b` | 16:27:38 | 18 | done | 21 s | 1.66 → 1.52 | Code Helper (Renderer) 15 %, WindowServer 12 % |  |
| `c2-r2-memory-lokyr-a` | 16:28:46 | 18 | done | 43 s | 1.41 → 1.40 | Code Helper (Renderer) 89 %, a security agent 80 %, WindowServer 16 % |  |
| `c2-r3-latency-lokyr-b` | 16:29:34 | 14 | done | 21 s | 1.19 → 1.35 | Code Helper (Renderer) 96 %, WindowServer 28 %, coreaudiod 14 % |  |
| `c2-r3-latency-lokyr-a` | 16:30:28 | 14 | done | 32 s | 1.26 → 1.43 | WindowServer 25 %, Code Helper (Renderer) 19 %, BiomeAgent 18 % |  |
| `c2-r4-scroll-lokyr-b` | 16:31:11 | 10 | disturbed, run again | 21 s | 1.44 → 1.41 | Code Helper (Renderer) 99 %, WindowServer 24 %, BiomeAgent 17 % | Google Chrome Helper (Aperitif Renderer) 57 % for 4 s |
| `c2-r4-scroll-lokyr-b` | 16:31:51 | 11 | done | 21 s | 1.05 → 1.11 | WindowServer 26 %, Code Helper (Renderer) 20 %, BiomeAgent 17 % |  |
| `c2-r4-scroll-lokyr-a` | 16:32:30 | 10 | done | 21 s | 1.07 → 1.35 | BiomeAgent 28 %, WindowServer 26 %, coreaudiod 15 % |  |
| `c2-r5-throughput-lokyr-b` | 16:33:10 | 2 | done | 21 s | 1.28 → 1.28 | Code Helper (Renderer) 25 %, WindowServer 24 %, a security agent 16 % |  |
| `c2-r5-throughput-lokyr-a` | 16:33:41 | 2 | done | 21 s | 1.43 → 1.43 | WindowServer 25 %, Code Helper (Renderer) 14 % |  |
| `c2-r6-throughput-lokyr-b` | 16:34:12 | 1 | done | 21 s | 1.53 → 1.65 | Code Helper (Renderer) 93 %, WindowServer 27 %, a security agent 13 % |  |
| `c2-r6-throughput-lokyr-a` | 16:34:42 | 1 | done | 21 s | 1.48 → 3.04 | Code Helper (Renderer) 41 %, WindowServer 27 %, BiomeAgent 15 % |  |
