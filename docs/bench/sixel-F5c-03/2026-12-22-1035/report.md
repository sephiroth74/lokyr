# ttybench session sixel-F5c-03-2026-12-22-1035

Measured from 2026-12-22 10:35 to 11:05 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped; 1 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612200821) |
| lokyr-b | 1.9.1 (202612220832) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s), text sixel | 353.4 | 215.6 | -137.8 (-39.0 %) | -146.8 … -120.4 | **worse** |
| throughput · Its rate to the last write (MiB/s), text plain | 335.0 | 332.7 | -2.3 (-0.7 %) | -8.8 … +3.3 | within the noise |
| throughput · Its rate to the quiet (MiB/s), text sixel | 352.7 | 210.8 | -141.9 (-40.2 %) | -151.0 … -124.5 | **worse** |
| throughput · Its rate to the quiet (MiB/s), text plain | 334.4 | 332.1 | -2.3 (-0.7 %) | -8.8 … +3.2 | within the noise |
| memory · Its memory's footprint (MiB), workload rest | 61.03 | 60.96 | -0.07 (-0.1 %) | -0.17 … +0.11 | within the noise |
| memory · Its memory's footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six | 61.38 | 91.85 | +30.46 (+49.6 %) | +29.41 … +31.74 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB), workload rest | 31.89 | 31.82 | -0.07 (-0.2 %) | -0.17 … +0.11 | within the noise |
| memory · Its memory's footprint without the GPU's (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six | 32.24 | 48.64 | +16.40 (+50.9 %) | +15.31 … +17.68 | **worse** |
| memory · Its memory's peak footprint (MiB), workload rest | 223.0 | 222.9 | -0.1 (-0.0 %) | -4.1 … +0.2 | within the noise |
| memory · Its memory's peak footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six | 223.3 | 262.1 | +38.8 (+17.4 %) | +34.9 … +39.8 | **worse** |

## throughput

### Its rate to the last write (MiB/s), text sixel

`written_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 353.4 | 336.0 … 362.4 | 361.5 | 351.3 ± 11.3 | 336.0 … 362.4 | 4 (4) | 336.0, 356.1, 350.8, 362.4 |
| lokyr-b | 215.6 | 213.1 … 216.6 | 216.6 | 215.2 ± 1.6 | 213.1 … 216.6 | 4 (4) | 213.1, 216.4, 214.8, 216.6 |

### Its rate to the last write (MiB/s), text plain

`written_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 335.0 | 331.7 … 340.0 | 339.3 | 335.4 ± 3.5 | 331.7 … 340.0 | 4 (4) | 334.5, 340.0, 331.7, 335.6 |
| lokyr-b | 332.7 | 327.4 … 337.8 | 337.4 | 332.7 ± 4.6 | 327.4 … 337.8 | 4 (4) | 330.5, 337.8, 327.4, 335.0 |

### Its rate to the quiet (MiB/s), text sixel

`quiet_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 352.7 | 335.3 … 361.8 | 360.8 | 350.6 ± 11.3 | 335.3 … 361.8 | 4 (4) | 335.3, 355.3, 350.1, 361.8 |
| lokyr-b | 210.8 | 208.5 … 212.0 | 211.9 | 210.5 ± 1.5 | 208.5 … 212.0 | 4 (4) | 208.5, 212.0, 210.3, 211.4 |

### Its rate to the quiet (MiB/s), text plain

`quiet_mib_s`. Conditions: mib 256, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 334.4 | 331.0 … 339.3 | 338.6 | 334.8 ± 3.4 | 331.0 … 339.3 | 4 (4) | 333.9, 339.3, 331.0, 335.0 |
| lokyr-b | 332.1 | 326.7 … 337.1 | 336.6 | 332.0 ± 4.6 | 326.7 … 337.1 | 4 (4) | 329.9, 337.1, 326.7, 334.3 |

## memory

### Its memory's footprint (MiB), workload rest

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 61.03 | 60.91 … 61.10 | 61.09 | 61.02 ± 0.08 | 60.91 … 61.10 | 4 (4) | 61.03, 61.10, 60.91, 61.03 |
| lokyr-b | 60.96 | 60.88 … 61.14 | 61.12 | 60.99 ± 0.12 | 60.88 … 61.14 | 4 (4) | 60.88, 61.02, 60.91, 61.14 |

### Its memory's footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 61.38 | 61.36 … 61.53 | 61.51 | 61.42 ± 0.08 | 61.36 … 61.53 | 4 (4) | 61.36, 61.39, 61.38, 61.53 |
| lokyr-b | 91.85 | 90.86 … 93.13 | 93.08 | 91.92 ± 1.21 | 90.86 … 93.13 | 4 (4) | 93.13, 90.89, 92.80, 90.86 |

### Its memory's footprint without the GPU's (MiB), workload rest

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 31.89 | 31.77 … 31.95 | 31.95 | 31.88 ± 0.08 | 31.77 … 31.95 | 4 (4) | 31.89, 31.95, 31.77, 31.89 |
| lokyr-b | 31.82 | 31.74 … 32.00 | 31.98 | 31.85 ± 0.12 | 31.74 … 32.00 | 4 (4) | 31.74, 31.88, 31.77, 32.00 |

### Its memory's footprint without the GPU's (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 32.24 | 32.22 … 32.39 | 32.37 | 32.28 ± 0.08 | 32.22 … 32.39 | 4 (4) | 32.22, 32.25, 32.24, 32.39 |
| lokyr-b | 48.64 | 47.63 … 49.92 | 49.87 | 48.71 ± 1.22 | 47.63 … 49.92 | 4 (4) | 49.92, 47.69, 49.60, 47.63 |

### Its memory's peak footprint (MiB), workload rest

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 223.0 | 222.8 … 227.0 | 226.4 | 224.0 ± 2.1 | 222.8 … 227.0 | 4 (4) | 223.0, 227.0, 222.8, 223.0 |
| lokyr-b | 222.9 | 222.8 … 223.1 | 223.1 | 223.0 ± 0.1 | 222.8 … 223.1 | 4 (4) | 222.9, 223.0, 222.8, 223.1 |

### Its memory's peak footprint (MiB), workload cat --file /tmp/lokyr/ttybench/sixel/screen.six

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 223.3 | 223.3 … 227.2 | 226.7 | 224.3 ± 2.0 | 223.3 … 227.2 | 4 (4) | 227.2, 223.3, 223.3, 223.4 |
| lokyr-b | 262.1 | 261.0 … 263.1 | 263.1 | 262.1 ± 1.1 | 261.0 … 263.1 | 4 (4) | 263.1, 261.0, 262.8, 261.3 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 10:35:21 | 2 | done | 0 s | 1.42 → 1.42 | WindowServer 12 % |  |
| `c1-r1-throughput-lokyr-b` | 10:36:46 | 3 | done | 1 min 14 s | 1.57 → 2.01 | Code Helper (Renderer) 68 %, WindowServer 17 % |  |
| `c1-r2-throughput-lokyr-a` | 10:37:28 | 2 | done | 32 s | 1.63 → 1.63 | WindowServer 26 %, Code Helper (Renderer) 22 %, BiomeAgent 17 % |  |
| `c1-r2-throughput-lokyr-b` | 10:38:31 | 2 | done | 53 s | 1.43 → 1.43 | WindowServer 26 %, DisplaysExt 22 %, Code Helper (Renderer) 17 % |  |
| `c1-r3-memory-lokyr-a` | 10:40:26 | 18 | done | 1 min 46 s | 1.62 → 1.70 | security agent 18 %, WindowServer 14 % |  |
| `c1-r3-memory-lokyr-b` | 10:41:13 | 18 | done | 21 s | 1.47 → 1.32 | Code Helper (Renderer) 17 %, WindowServer 12 %, security agent 11 % |  |
| `c1-r4-memory-lokyr-a` | 10:42:22 | 18 | done | 43 s | 1.34 → 1.12 | security agent 20 %, BiomeAgent 20 %, Code Helper (Renderer) 18 % |  |
| `c1-r4-memory-lokyr-b` | 10:43:19 | 18 | disturbed, run again | 32 s | 0.92 → 0.94 | Code Helper (Renderer) 15 %, WindowServer 12 % | duetexpertd 73 % for 6 s |
| `c1-r4-memory-lokyr-b` | 10:44:06 | 18 | done | 21 s | 1.61 → 1.62 |  |  |
| `c2-r1-throughput-lokyr-b` | 10:44:53 | 2 | done | 21 s | 1.87 → 1.87 | Code Helper (Renderer) 77 %, WindowServer 17 %, BiomeAgent 15 % |  |
| `c2-r1-throughput-lokyr-a` | 10:45:24 | 2 | done | 21 s | 2.20 → 2.20 | WindowServer 13 % |  |
| `c2-r2-throughput-lokyr-b` | 10:45:55 | 2 | done | 21 s | 1.94 → 1.94 | launchd 40 %, WindowServer 24 %, Code Helper (Renderer) 14 % |  |
| `c2-r2-throughput-lokyr-a` | 10:46:46 | 2 | done | 43 s | 1.73 → 1.73 | WindowServer 18 % |  |
| `c2-r3-memory-lokyr-b` | 10:47:28 | 18 | done | 32 s | 1.48 → 1.42 | BiomeAgent 16 %, security agent 15 %, WindowServer 13 % |  |
| `c2-r3-memory-lokyr-a` | 10:48:15 | 18 | done | 21 s | 1.34 → 1.17 | DisplaysExt 29 %, WindowServer 16 % |  |
| `c2-r4-memory-lokyr-b` | 10:49:23 | 18 | done | 43 s | 1.68 → 1.60 | WindowServer 16 %, BiomeAgent 15 %, security agent 15 % |  |
| `c2-r4-memory-lokyr-a` | 10:50:31 | 18 | done | 43 s | 1.92 → 1.79 | Code Helper (Renderer) 59 %, WindowServer 11 % |  |
| `c3-r1-throughput-lokyr-a` | 10:52:54 | 2 | done | 1 min 57 s | 1.48 → 1.76 | Code Helper (Renderer) 35 %, WindowServer 20 %, security agent 18 % |  |
| `c3-r1-throughput-lokyr-b` | 10:53:25 | 2 | done | 21 s | 1.56 → 1.56 |  |  |
| `c3-r2-throughput-lokyr-a` | 10:53:56 | 2 | done | 21 s | 1.32 → 1.32 | WindowServer 29 %, Code Helper (Renderer) 22 %, security agent 19 % |  |
| `c3-r2-throughput-lokyr-b` | 10:54:26 | 2 | done | 21 s | 1.58 → 1.58 | WindowServer 29 % |  |
| `c3-r3-memory-lokyr-a` | 10:55:18 | 18 | done | 43 s | 1.50 → 1.39 | security agent 23 %, Code Helper (Renderer) 18 %, BiomeAgent 16 % |  |
| `c3-r3-memory-lokyr-b` | 10:56:05 | 18 | done | 21 s | 1.23 → 1.32 | security agent 146 %, Code Helper (Renderer) 78 %, security agent 33 % |  |
| `c3-r4-memory-lokyr-a` | 10:57:14 | 18 | done | 43 s | 1.35 → 1.34 | security agent 23 %, BiomeAgent 21 %, Code Helper (Renderer) 18 % |  |
| `c3-r4-memory-lokyr-b` | 10:58:33 | 18 | done | 53 s | 1.81 → 1.73 | Vorssaint 15 % |  |
| `c4-r1-throughput-lokyr-b` | 10:59:20 | 2 | done | 21 s | 1.69 → 1.96 |  |  |
| `c4-r1-throughput-lokyr-a` | 10:59:51 | 2 | done | 21 s | 1.80 → 1.80 | Code Helper (Renderer) 23 %, security agent 20 %, WindowServer 20 % |  |
| `c4-r2-throughput-lokyr-b` | 11:00:21 | 2 | done | 21 s | 1.72 → 1.72 | Code Helper (Renderer) 26 %, WindowServer 24 %, security agent 16 % |  |
| `c4-r2-throughput-lokyr-a` | 11:01:02 | 2 | done | 32 s | 1.82 → 1.82 | WindowServer 23 %, Code Helper (Renderer) 11 % |  |
| `c4-r3-memory-lokyr-b` | 11:01:44 | 18 | done | 32 s | 2.01 → 2.17 | security agent 16 %, BiomeAgent 16 %, WindowServer 15 % |  |
| `c4-r3-memory-lokyr-a` | 11:02:52 | 18 | done | 43 s | 1.66 → 1.64 | Code Helper (Renderer) 14 %, WindowServer 12 % |  |
| `c4-r4-memory-lokyr-b` | 11:03:39 | 18 | done | 21 s | 1.51 → 1.47 | Code Helper (Renderer) 73 %, security agent 16 %, WindowServer 16 % |  |
| `c4-r4-memory-lokyr-a` | 11:04:47 | 18 | done | 43 s | 1.22 → 1.10 | Code Helper (Renderer) 19 %, WindowServer 16 %, security agent 13 % |  |
