# ttybench session sixel-F5c-03-images-2026-12-22-1504

Measured from 2026-12-22 15:04 to 15:19 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612200821) |
| lokyr-b | 1.9.1 (202612221243) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 349.6 | 211.3 | -138.3 (-39.6 %) | -149.1 … -117.7 | **worse** |
| throughput · Its rate to the quiet (MiB/s) | 348.9 | 208.9 | -140.0 (-40.1 %) | -150.7 … -119.5 | **worse** |
| memory · Its memory's footprint (MiB) | 61.56 | 85.30 | +23.73 (+38.6 %) | +23.45 … +25.20 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 32.42 | 42.08 | +9.66 (+29.8 %) | +9.39 … +11.14 | **worse** |
| memory · Its memory's peak footprint (MiB) | 223.5 | 255.6 | +32.0 (+14.3 %) | +28.4 … +33.2 | **worse** |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 349.6 | 329.0 … 360.4 | 358.8 | 347.2 ± 13.1 | 329.0 … 360.4 | 4 (4) | 329.0, 360.4, 349.4, 349.9 |
| lokyr-b | 211.3 | 210.0 … 214.5 | 214.2 | 211.8 ± 2.1 | 210.0 … 214.5 | 4 (4) | 214.5, 212.4, 210.3, 210.0 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 348.9 | 328.4 … 359.6 | 358.1 | 346.4 ± 13.1 | 328.4 … 359.6 | 4 (4) | 328.4, 359.6, 348.6, 349.2 |
| lokyr-b | 208.9 | 205.5 … 210.1 | 210.1 | 208.4 ± 2.2 | 205.5 … 210.1 | 4 (4) | 210.0, 207.8, 210.1, 205.5 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 61.56 | 61.24 … 61.72 | 61.72 | 61.52 ± 0.23 | 61.24 … 61.72 | 4 (4) | 61.24, 61.72, 61.70, 61.42 |
| lokyr-b | 85.30 | 85.06 … 86.77 | 86.55 | 85.61 ± 0.78 | 85.06 … 86.77 | 4 (4) | 86.77, 85.33, 85.27, 85.06 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 32.42 | 32.10 … 32.58 | 32.58 | 32.38 ± 0.23 | 32.10 … 32.58 | 4 (4) | 32.10, 32.58, 32.56, 32.28 |
| lokyr-b | 42.08 | 41.86 … 43.56 | 43.34 | 42.40 ± 0.79 | 41.86 … 43.56 | 4 (4) | 43.56, 42.10, 42.06, 41.86 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload cat --file /tmp/lokyr/ttybench/sixel/screen.six.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 223.5 | 223.3 … 227.1 | 226.6 | 224.4 ± 1.8 | 223.3 … 227.1 | 4 (4) | 227.1, 223.6, 223.5, 223.3 |
| lokyr-b | 255.6 | 255.2 … 256.8 | 256.6 | 255.8 ± 0.7 | 255.2 … 256.8 | 4 (4) | 256.8, 255.8, 255.3, 255.2 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 15:04:09 | 2 | done | 0 s | 1.83 → 1.83 | WindowServer 14 %, security agent 13 % |  |
| `c1-r1-throughput-lokyr-b` | 15:05:22 | 3 | done | 1 min 4 s | 1.56 → 1.60 | Code Helper (Renderer) 64 %, WindowServer 25 %, telemetryd_v2 11 % |  |
| `c1-r2-memory-lokyr-a` | 15:06:47 | 18 | done | 1 min 14 s | 1.35 → 1.73 | security agent 101 %, Code Helper (Renderer) 79 %, security agent 20 % |  |
| `c1-r2-memory-lokyr-b` | 15:07:56 | 18 | done | 43 s | 1.52 → 1.75 | Code Helper (Renderer) 52 %, security agent 16 %, WindowServer 14 % |  |
| `c2-r1-throughput-lokyr-b` | 15:08:43 | 2 | done | 21 s | 1.41 → 1.41 | WindowServer 23 %, Code Helper (Renderer) 20 %, BiomeAgent 14 % |  |
| `c2-r1-throughput-lokyr-a` | 15:09:14 | 2 | done | 21 s | 1.84 → 1.84 | DisplaysExt 13 % |  |
| `c2-r2-memory-lokyr-b` | 15:09:44 | 18 | done | 21 s | 1.50 → 1.44 | WindowServer 11 % |  |
| `c2-r2-memory-lokyr-a` | 15:10:31 | 18 | done | 21 s | 1.21 → 1.59 | Code Helper (Renderer) 73 %, security agent 17 %, WindowServer 14 % |  |
| `c3-r1-throughput-lokyr-a` | 15:11:39 | 2 | done | 43 s | 1.76 → 1.76 | Code Helper (Renderer) 23 %, WindowServer 19 %, security agent 17 % |  |
| `c3-r1-throughput-lokyr-b` | 15:12:21 | 2 | done | 32 s | 1.62 → 1.62 | WindowServer 23 %, Code Helper (Renderer) 23 %, BiomeAgent 18 % |  |
| `c3-r2-memory-lokyr-a` | 15:13:35 | 18 | done | 1 min 4 s | 1.65 → 1.57 |  |  |
| `c3-r2-memory-lokyr-b` | 15:15:25 | 18 | done | 1 min 25 s | 1.49 → 1.74 | Code Helper (Renderer) 14 %, WindowServer 12 % |  |
| `c4-r1-throughput-lokyr-b` | 15:16:12 | 2 | done | 21 s | 2.00 → 2.00 | WindowServer 19 %, security agent 13 % |  |
| `c4-r1-throughput-lokyr-a` | 15:16:43 | 2 | done | 21 s | 2.03 → 2.03 | Code Helper (Renderer) 22 %, security agent 19 %, WindowServer 19 % |  |
| `c4-r2-memory-lokyr-b` | 15:18:28 | 18 | done | 1 min 36 s | 1.39 → 1.30 | DisplaysExt 23 %, Code Helper (Renderer) 19 %, WindowServer 12 % |  |
| `c4-r2-memory-lokyr-a` | 15:19:15 | 18 | done | 21 s | 1.27 → 1.13 | Code Helper (Renderer) 62 %, security agent 16 %, BiomeAgent 14 % |  |
