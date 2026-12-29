# ttybench session sixel-F5c-03-images-2026-12-22-1201

Measured from 2026-12-22 12:02 to 12:17 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped; 1 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612200821) |
| lokyr-b | 1.9.1 (202612221009) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 352.6 | 185.1 | -167.5 (-47.5 %) | -176.9 … -147.4 | **worse** |
| throughput · Its rate to the quiet (MiB/s) | 351.9 | 181.0 | -170.9 (-48.6 %) | -180.0 … -150.8 | **worse** |
| memory · Its memory's footprint (MiB) | 61.42 | 85.18 | +23.77 (+38.7 %) | +23.55 … +25.51 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 32.28 | 41.96 | +9.69 (+30.0 %) | +9.48 … +11.45 | **worse** |
| memory · Its memory's peak footprint (MiB) | 223.2 | 255.4 | +32.2 (+14.4 %) | +31.8 … +33.8 | **worse** |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 352.6 | 332.5 … 361.8 | 361.3 | 349.9 ± 13.2 | 332.5 … 361.8 | 4 (4) | 332.5, 358.3, 361.8, 346.9 |
| lokyr-b | 185.1 | 183.1 … 185.9 | 185.8 | 184.8 ± 1.2 | 183.1 … 185.9 | 4 (4) | 185.9, 183.1, 184.9, 185.3 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 351.9 | 331.8 … 361.1 | 360.5 | 349.2 ± 13.2 | 331.8 … 361.1 | 4 (4) | 331.8, 357.5, 361.1, 346.2 |
| lokyr-b | 181.0 | 179.8 … 182.4 | 182.2 | 181.0 ± 1.1 | 179.8 … 182.4 | 4 (4) | 182.4, 179.8, 180.8, 181.2 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 61.42 | 61.31 … 61.63 | 61.60 | 61.44 ± 0.13 | 61.31 … 61.63 | 4 (4) | 61.41, 61.31, 61.42, 61.63 |
| lokyr-b | 85.18 | 85.08 … 86.92 | 86.67 | 85.59 ± 0.89 | 85.08 … 86.92 | 4 (4) | 86.92, 85.08, 85.20, 85.16 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 32.28 | 32.17 … 32.49 | 32.46 | 32.30 ± 0.13 | 32.17 … 32.49 | 4 (4) | 32.27, 32.17, 32.28, 32.49 |
| lokyr-b | 41.96 | 41.88 … 43.72 | 43.46 | 42.38 ± 0.89 | 41.88 … 43.72 | 4 (4) | 43.72, 41.88, 41.97, 41.95 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 223.2 | 223.1 … 223.5 | 223.4 | 223.3 ± 0.1 | 223.1 … 223.5 | 4 (4) | 223.1, 223.1, 223.3, 223.5 |
| lokyr-b | 255.4 | 255.2 … 257.0 | 256.8 | 255.7 ± 0.9 | 255.2 … 257.0 | 4 (4) | 257.0, 255.2, 255.6, 255.2 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 12:02:55 | 2 | done | 1 min 4 s | 1.42 → 1.62 | Code Helper (Renderer) 16 %, security agent 15 %, WindowServer 14 % |  |
| `c1-r1-throughput-lokyr-b` | 12:03:27 | 3 | done | 21 s | 1.27 → 1.89 | Code Helper (Renderer) 22 %, WindowServer 20 %, BiomeAgent 15 % |  |
| `c1-r2-memory-lokyr-a` | 12:04:20 | 18 | done | 43 s | 1.54 → 1.48 |  |  |
| `c1-r2-memory-lokyr-b` | 12:05:06 | 19 | done | 21 s | 1.53 → 1.44 | Code Helper (Renderer) 17 %, WindowServer 12 % |  |
| `c2-r1-throughput-lokyr-b` | 12:05:54 | 3 | done | 21 s | 1.58 → 1.77 | WindowServer 17 % |  |
| `c2-r1-throughput-lokyr-a` | 12:07:20 | 2 | done | 1 min 14 s | 1.57 → 1.61 | Code Helper (Renderer) 72 %, WindowServer 19 %, BiomeAgent 17 % |  |
| `c2-r2-memory-lokyr-b` | 12:07:50 | 18 | done | 21 s | 1.67 → 1.92 | Code Helper (Renderer) 20 %, security agent 18 %, WindowServer 15 % |  |
| `c2-r2-memory-lokyr-a` | 12:08:37 | 18 | done | 21 s | 2.07 → 1.77 | backgroundtaskmanagementd 11 % |  |
| `c3-r1-throughput-lokyr-a` | 12:09:24 | 2 | done | 21 s | 1.59 → 1.59 | Code Helper (Renderer) 19 %, WindowServer 17 %, security agent 14 % |  |
| `c3-r1-throughput-lokyr-b` | 12:09:55 | 2 | done | 21 s | 1.35 → 1.35 | Google Chrome Helper (Aperitif Renderer) 12 %, WindowServer 12 %, Google Chrome Helper (Aperitif Renderer) 11 % |  |
| `c3-r2-memory-lokyr-a` | 12:10:26 | 18 | done | 21 s | 1.42 → 1.36 |  |  |
| `c3-r2-memory-lokyr-b` | 12:11:23 | 18 | disturbed, run again | 32 s | 1.25 → 1.10 |  | Google Chrome Helper (Aperitif Renderer) 58 % for 4 s |
| `c3-r2-memory-lokyr-b` | 12:12:21 | 18 | done | 32 s | 1.16 → 1.26 | Code Helper (Renderer) 19 %, WindowServer 12 %, security agent 12 % |  |
| `c4-r1-throughput-lokyr-b` | 12:13:40 | 3 | done | 53 s | 1.89 → 1.90 | Code Helper (Renderer) 23 %, WindowServer 20 %, security agent 19 % |  |
| `c4-r1-throughput-lokyr-a` | 12:14:22 | 2 | done | 32 s | 1.96 → 1.96 | Code Helper (Renderer) 22 %, WindowServer 19 %, security agent 17 % |  |
| `c4-r2-memory-lokyr-b` | 12:15:14 | 18 | done | 43 s | 1.67 → 1.59 | jetbrains-toolbox 18 %, Code Helper (Renderer) 12 %, WindowServer 11 % |  |
| `c4-r2-memory-lokyr-a` | 12:16:54 | 18 | done | 1 min 14 s | 1.55 → 1.41 | security agent 19 %, BiomeAgent 18 %, WindowServer 16 % |  |
