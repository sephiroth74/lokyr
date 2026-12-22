# ttybench session sixel-F5c-03-upload-2026-12-22-1331

Measured from 2026-12-22 13:32 to 13:39 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 12 runs: 12 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612220832) |
| lokyr-b | 1.9.1 (202612221009) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 209.9 | 182.7 | -27.2 (-13.0 %) | -31.2 … -25.4 | **worse** |
| throughput · Its rate to the quiet (MiB/s) | 205.6 | 179.5 | -26.2 (-12.7 %) | -29.3 … -24.1 | **worse** |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 209.9 | 208.2 … 213.8 | 214.0 | 210.6 ± 2.7 | 207.2 … 214.3 | 6 (6) | 209.3, 210.6, 209.2, 213.2, 207.2, 214.3 |
| lokyr-b | 182.7 | 181.5 … 183.2 | 183.2 | 182.5 ± 0.8 | 181.4 … 183.3 | 6 (6) | 182.9, 183.3, 183.0, 182.5, 181.4, 181.5 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 205.6 | 203.6 … 208.6 | 209.0 | 205.9 ± 2.5 | 202.4 … 209.3 | 6 (6) | 205.1, 206.1, 204.8, 207.8, 202.4, 209.3 |
| lokyr-b | 179.5 | 177.6 … 180.0 | 180.1 | 179.0 ± 1.1 | 177.6 … 180.1 | 6 (6) | 179.5, 180.0, 180.1, 179.4, 177.6, 177.7 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 13:32:54 | 3 | done | 53 s | 1.91 → 1.99 | Code Helper (Renderer) 78 %, WindowServer 19 %, security agent 18 % |  |
| `c1-r1-throughput-lokyr-b` | 13:33:26 | 3 | done | 21 s | 1.84 → 1.77 | telemetryd_v2 11 % |  |
| `c2-r1-throughput-lokyr-b` | 13:34:19 | 2 | done | 43 s | 1.11 → 1.11 |  |  |
| `c2-r1-throughput-lokyr-a` | 13:34:50 | 2 | done | 21 s | 1.12 → 1.12 | Code Helper (Renderer) 76 %, WindowServer 20 %, security agent 16 % |  |
| `c3-r1-throughput-lokyr-a` | 13:35:21 | 2 | done | 21 s | 0.85 → 1.10 | Code Helper (Renderer) 21 %, WindowServer 20 %, BiomeAgent 15 % |  |
| `c3-r1-throughput-lokyr-b` | 13:35:52 | 2 | done | 21 s | 1.06 → 1.21 | Code Helper (Renderer) 20 %, WindowServer 18 %, security agent 15 % |  |
| `c4-r1-throughput-lokyr-b` | 13:36:24 | 2 | done | 21 s | 1.27 → 1.57 | Code Helper (Renderer) 40 %, launchd 21 %, WindowServer 11 % |  |
| `c4-r1-throughput-lokyr-a` | 13:37:06 | 2 | done | 32 s | 1.47 → 1.47 | Code Helper (Renderer) 22 %, WindowServer 21 %, security agent 17 % |  |
| `c5-r1-throughput-lokyr-a` | 13:37:47 | 2 | done | 32 s | 1.71 → 1.71 | WindowServer 18 %, security agent 11 % |  |
| `c5-r1-throughput-lokyr-b` | 13:38:18 | 2 | done | 21 s | 1.38 → 1.35 | Code Helper (Renderer) 81 %, WindowServer 22 %, BiomeAgent 17 % |  |
| `c6-r1-throughput-lokyr-b` | 13:38:50 | 2 | done | 21 s | 1.10 → 1.65 |  |  |
| `c6-r1-throughput-lokyr-a` | 13:39:21 | 2 | done | 21 s | 1.56 → 1.56 |  |  |
