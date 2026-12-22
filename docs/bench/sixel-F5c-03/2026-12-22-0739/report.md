# ttybench session sixel-F5c-03-2026-12-22-0739

Measured from 2026-12-22 07:40 to 08:13 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped; 5 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612200821) |
| lokyr-b | 1.9.1 (202612220617) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), text sixel | 349.7 | 213.7 | -136.1 (-38.9 %) | -141.3 … -132.5 | **worse** |
| throughput · Its rate to the last write (MiB/s), text plain | 330.5 | 326.2 | -4.3 (-1.3 %) | -15.0 … +6.4 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text sixel | 349.1 | 208.7 | -140.4 (-40.2 %) | -147.8 … -136.7 | **worse** |
| throughput · Its rate to the quiet (MiB/s), text plain | 329.9 | 325.6 | -4.3 (-1.3 %) | -14.9 … +6.3 | within the noise |
| memory · Its memory's footprint (MiB), workload rest | 60.95 | 61.01 | +0.06 (+0.1 %) | -0.16 … +0.41 | within the noise |
| memory · Its memory's footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six | 61.43 | 93.02 | +31.59 (+51.4 %) | +31.41 … +35.66 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB), workload rest | 31.81 | 31.87 | +0.06 (+0.2 %) | -0.16 … +0.41 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six | 32.29 | 49.81 | +17.52 (+54.3 %) | +17.34 … +21.60 | **worse** |
| memory · Its memory's peak footprint (MiB), workload rest | 224.9 | 223.0 | -1.9 (-0.9 %) | -4.0 … +2.4 | within the noise |
| memory · Its memory's peak footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six | 223.3 | 263.1 | +39.8 (+17.8 %) | +35.7 … +43.8 | **worse** |

## throughput

### Its rate to the last write (MiB/s), text sixel

`written_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 349.7 | 346.4 … 354.2 | 353.8 | 350.0 ± 3.5 | 346.4 … 354.2 | 4 (4) | 351.3, 348.2, 354.2, 346.4 |
| lokyr-b | 213.7 | 211.4 … 214.8 | 214.8 | 213.4 ± 1.6 | 211.4 … 214.8 | 4 (4) | 211.4, 212.9, 214.5, 214.8 |

### Its rate to the last write (MiB/s), text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 330.5 | 328.4 … 339.2 | 338.1 | 332.1 ± 5.0 | 328.4 … 339.2 | 4 (4) | 332.3, 328.7, 339.2, 328.4 |
| lokyr-b | 326.2 | 319.1 … 336.9 | 335.7 | 327.1 ± 7.7 | 319.1 … 336.9 | 4 (4) | 319.1, 329.2, 336.9, 323.3 |

### Its rate to the quiet (MiB/s), text sixel

`quiet_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 349.1 | 345.7 … 353.5 | 353.1 | 349.3 ± 3.5 | 345.7 … 353.5 | 4 (4) | 350.6, 347.5, 353.5, 345.7 |
| lokyr-b | 208.7 | 202.8 … 209.9 | 209.8 | 207.5 ± 3.2 | 202.8 … 209.9 | 4 (4) | 202.8, 208.0, 209.9, 209.3 |

### Its rate to the quiet (MiB/s), text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 329.9 | 327.7 … 338.5 | 337.4 | 331.5 ± 5.0 | 327.7 … 338.5 | 4 (4) | 331.7, 328.2, 338.5, 327.7 |
| lokyr-b | 325.6 | 318.4 … 336.2 | 335.1 | 326.5 ± 7.7 | 318.4 … 336.2 | 4 (4) | 318.4, 328.6, 336.2, 322.6 |

## memory

### Its memory's footprint (MiB), workload rest

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 60.95 | 60.83 … 61.11 | 61.10 | 60.96 ± 0.14 | 60.83 … 61.11 | 4 (4) | 61.11, 60.83, 61.03, 60.86 |
| lokyr-b | 61.01 | 60.91 … 61.36 | 61.32 | 61.07 ± 0.22 | 60.91 … 61.36 | 4 (4) | 60.91, 61.36, 61.11, 60.91 |

### Its memory's footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 61.43 | 61.39 … 61.52 | 61.51 | 61.44 ± 0.05 | 61.39 … 61.52 | 4 (4) | 61.39, 61.42, 61.44, 61.52 |
| lokyr-b | 93.02 | 92.86 … 97.10 | 96.50 | 94.00 ± 2.07 | 92.86 … 97.10 | 4 (4) | 92.86, 92.92, 93.11, 97.10 |

### Its memory's footprint without the GPU's (MiB), workload rest

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.81 | 31.69 … 31.97 | 31.96 | 31.82 ± 0.14 | 31.69 … 31.97 | 4 (4) | 31.97, 31.69, 31.89, 31.72 |
| lokyr-b | 31.87 | 31.77 … 32.22 | 32.18 | 31.93 ± 0.22 | 31.77 … 32.22 | 4 (4) | 31.77, 32.22, 31.97, 31.77 |

### Its memory's footprint without the GPU's (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 32.29 | 32.25 … 32.38 | 32.37 | 32.30 ± 0.05 | 32.25 … 32.38 | 4 (4) | 32.25, 32.28, 32.30, 32.38 |
| lokyr-b | 49.81 | 49.66 … 53.89 | 53.29 | 50.79 ± 2.07 | 49.66 … 53.89 | 4 (4) | 49.66, 49.72, 49.91, 53.89 |

### Its memory's peak footprint (MiB), workload rest

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 224.9 | 222.8 … 227.0 | 226.9 | 224.9 ± 2.3 | 222.8 … 227.0 | 4 (4) | 223.0, 222.8, 227.0, 226.8 |
| lokyr-b | 223.0 | 222.9 … 227.3 | 226.7 | 224.1 ± 2.2 | 222.9 … 227.3 | 4 (4) | 223.0, 227.3, 223.1, 222.9 |

### Its memory's peak footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 223.3 | 223.3 … 227.4 | 226.8 | 224.3 ± 2.1 | 223.3 … 227.4 | 4 (4) | 223.3, 223.3, 223.3, 227.4 |
| lokyr-b | 263.1 | 262.9 … 267.1 | 266.5 | 264.1 ± 2.0 | 262.9 … 267.1 | 4 (4) | 262.9, 263.0, 263.2, 267.1 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 07:40:05 | 3 | done | 0 s | 1.85 → 1.95 | Code Helper (Renderer) 59 %, WindowServer 18 %, BiomeAgent 16 % |  |
| `c1-r1-throughput-lokyr-b` | 07:40:37 | 3 | done | 21 s | 2.56 → 2.76 | WindowServer 16 %, Code Helper (Renderer) 12 % |  |
| `c1-r2-throughput-lokyr-a` | 07:41:30 | 2 | done | 43 s | 1.77 → 1.77 | WindowServer 26 % |  |
| `c1-r2-throughput-lokyr-b` | 07:42:44 | 2 | done | 1 min 4 s | 1.64 → 1.91 | WindowServer 25 %, Code Helper (Renderer) 21 %, security agent 17 % |  |
| `c1-r3-memory-lokyr-a` | 07:43:14 | 18 | done | 21 s | 1.52 → 1.57 |  |  |
| `c1-r3-memory-lokyr-b` | 07:44:01 | 18 | done | 21 s | 1.63 → 1.49 |  |  |
| `c1-r4-memory-lokyr-a` | 07:44:48 | 18 | done | 21 s | 1.61 → 1.85 |  |  |
| `c1-r4-memory-lokyr-b` | 07:46:49 | 18 | disturbed, run again | 1 min 36 s | 1.32 → 1.17 |  | Google Chrome Helper (Aperitif Renderer) 53 % for 4 s |
| `c1-r4-memory-lokyr-b` | 07:48:19 | 18 | disturbed, run again | 1 min 4 s | 1.37 → 1.47 |  | duetexpertd 72 % for 6 s |
| `c1-r4-memory-lokyr-b` | 07:49:06 | 18 | done | 21 s | 1.52 → 1.33 | security agent 17 %, BiomeAgent 16 %, Code Helper (Renderer) 16 % |  |
| `c2-r1-throughput-lokyr-b` | 07:49:53 | 2 | done | 21 s | 1.19 → 1.19 | WindowServer 21 %, Code Helper (Renderer) 17 %, BiomeAgent 16 % |  |
| `c2-r1-throughput-lokyr-a` | 07:50:24 | 2 | done | 21 s | 1.45 → 1.57 |  |  |
| `c2-r2-throughput-lokyr-b` | 07:50:54 | 2 | done | 21 s | 1.45 → 1.57 | Code Helper (Renderer) 68 %, WindowServer 27 %, launchd 24 % |  |
| `c2-r2-throughput-lokyr-a` | 07:51:36 | 2 | done | 32 s | 1.72 → 1.67 | WindowServer 24 % |  |
| `c2-r3-memory-lokyr-b` | 07:52:06 | 18 | done | 21 s | 1.81 → 1.77 | Code Helper (Renderer) 12 % |  |
| `c2-r3-memory-lokyr-a` | 07:52:53 | 18 | done | 21 s | 1.65 → 1.44 | Code Helper (Renderer) 16 %, BiomeAgent 16 %, WindowServer 15 % |  |
| `c2-r4-memory-lokyr-b` | 07:53:40 | 18 | done | 21 s | 1.61 → 1.99 | Code Helper (Renderer) 16 %, security agent 14 %, BiomeAgent 14 % |  |
| `c2-r4-memory-lokyr-a` | 07:55:31 | 18 | done | 1 min 25 s | 1.44 → 1.50 | security agent 16 %, Code Helper (Renderer) 15 %, WindowServer 12 % |  |
| `c3-r1-throughput-lokyr-a` | 07:57:22 | 2 | done | 1 min 25 s | 1.29 → 1.29 | WindowServer 21 %, Code Helper (Renderer) 20 %, security agent 17 % |  |
| `c3-r1-throughput-lokyr-b` | 07:57:53 | 2 | done | 21 s | 1.32 → 1.32 |  |  |
| `c3-r2-throughput-lokyr-a` | 07:58:24 | 2 | done | 21 s | 1.18 → 1.18 | WindowServer 30 %, launchd 27 %, Code Helper (Renderer) 21 % |  |
| `c3-r2-throughput-lokyr-b` | 07:58:55 | 2 | done | 21 s | 1.18 → 1.18 | WindowServer 26 % |  |
| `c3-r3-memory-lokyr-a` | 07:59:47 | 18 | done | 43 s | 2.12 → 2.33 | Code Helper (Renderer) 54 %, WindowServer 12 %, security agent 11 % |  |
| `c3-r3-memory-lokyr-b` | 08:00:55 | 18 | done | 43 s | 1.80 → 1.72 | Code Helper (Renderer) 67 %, WindowServer 17 %, BiomeAgent 16 % |  |
| `c3-r4-memory-lokyr-a` | 08:01:42 | 18 | disturbed, run again | 21 s | 1.58 → 1.35 | DisplaysExt 15 %, runningboardd 10 % | duetexpertd 70 % for 6 s |
| `c3-r4-memory-lokyr-a` | 08:02:29 | 18 | done | 21 s | 1.65 → 1.77 | WindowServer 11 % |  |
| `c3-r4-memory-lokyr-b` | 08:03:37 | 18 | done | 43 s | 1.36 → 1.43 |  |  |
| `c4-r1-throughput-lokyr-b` | 08:04:24 | 2 | done | 21 s | 1.39 → 1.44 | Code Helper (Renderer) 68 %, launchd 33 %, WindowServer 20 % |  |
| `c4-r1-throughput-lokyr-a` | 08:04:55 | 2 | done | 21 s | 1.16 → 1.22 | Code Helper (Renderer) 21 %, WindowServer 20 %, BiomeAgent 19 % |  |
| `c4-r2-throughput-lokyr-b` | 08:05:47 | 2 | done | 43 s | 1.24 → 1.24 | WindowServer 28 %, Code Helper (Renderer) 20 %, security agent 14 % |  |
| `c4-r2-throughput-lokyr-a` | 08:07:22 | 2 | done | 1 min 25 s | 1.35 → 1.48 | Code Helper (Renderer) 65 %, WindowServer 28 %, BiomeAgent 16 % |  |
| `c4-r3-memory-lokyr-b` | 08:07:53 | 18 | done | 21 s | 1.70 → 1.50 | BiomeAgent 18 %, security agent 18 %, Code Helper (Renderer) 17 % |  |
| `c4-r3-memory-lokyr-a` | 08:08:40 | 18 | done | 21 s | 1.43 → 1.41 | Code Helper (Renderer) 16 %, WindowServer 16 %, BiomeAgent 16 % |  |
| `c4-r4-memory-lokyr-b` | 08:09:37 | 18 | disturbed, run again | 32 s | 1.33 → 1.26 | Code Helper (Renderer) 17 %, BiomeAgent 15 %, security agent 13 % | duetexpertd 72 % for 6 s |
| `c4-r4-memory-lokyr-b` | 08:10:24 | 18 | done | 21 s | 1.24 → 1.09 | security agent 11 % |  |
| `c4-r4-memory-lokyr-a` | 08:11:22 | 18 | disturbed, run again | 32 s | 1.33 → 1.18 | BiomeAgent 17 %, Code Helper (Renderer) 16 %, WindowServer 15 % | Google Chrome Helper (Aperitif Renderer) 59 % for 4 s |
| `c4-r4-memory-lokyr-a` | 08:12:51 | 18 | done | 1 min 4 s | 1.59 → 1.42 | BiomeAgent 18 %, Code Helper (Renderer) 18 %, security agent 15 % |  |
