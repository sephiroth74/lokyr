# ttybench session ab-4-output-large

Measured from 2026-12-29 00:15 to 00:20 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a-large | 1.9.1 (202612201005) |
| lokyr-b-large | 1.9.1 (202612281812) |

## A/B: lokyr-b-large against lokyr-a-large

Each metric's median of A, lokyr-a-large, and of B, lokyr-b-large, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 337.5 | 338.2 | +0.7 (+0.2 %) | -5.1 … +7.6 | within the noise |
| throughput · Its rate to the quiet (MiB/s) | 337.4 | 338.1 | +0.7 (+0.2 %) | -5.1 … +7.6 | within the noise |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a-large | 337.5 | 330.7 … 339.6 | 339.4 | 336.3 ± 4.0 | 330.7 … 339.6 | 4 (4) | 339.6, 330.7, 336.7, 338.3 |
| lokyr-b-large | 338.2 | 332.4 … 339.9 | 339.9 | 337.2 ± 3.5 | 332.4 … 339.9 | 4 (4) | 332.4, 339.9, 339.9, 336.6 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a-large | 337.4 | 330.5 … 339.5 | 339.3 | 336.2 ± 4.0 | 330.5 … 339.5 | 4 (4) | 339.5, 330.5, 336.6, 338.2 |
| lokyr-b-large | 338.1 | 332.3 … 339.7 | 339.7 | 337.0 ± 3.5 | 332.3 … 339.7 | 4 (4) | 332.3, 339.7, 339.7, 336.4 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a-large` | 00:15:37 | 5 | done | 21 s | 2.22 → 2.12 | Google Chrome Helper (Aperitif Renderer) 26 %, WindowServer 22 % |  |
| `c1-r1-throughput-lokyr-b-large` | 00:16:11 | 4 | done | 21 s | 2.00 → 2.08 | Code Helper (Renderer) 43 %, WindowServer 24 %, Code Helper (Renderer) 16 % |  |
| `c2-r1-throughput-lokyr-b-large` | 00:17:05 | 4 | done | 43 s | 1.37 → 1.26 | WindowServer 24 %, Code Helper (Renderer) 11 % |  |
| `c2-r1-throughput-lokyr-a-large` | 00:17:49 | 5 | done | 32 s | 1.16 → 1.14 | WindowServer 24 %, BiomeAgent 16 %, Code Helper (Renderer) 12 % |  |
| `c3-r1-throughput-lokyr-a-large` | 00:18:22 | 4 | done | 21 s | 1.22 → 1.29 | WindowServer 24 %, Code Helper (Renderer) 11 % |  |
| `c3-r1-throughput-lokyr-b-large` | 00:18:55 | 4 | done | 21 s | 1.19 → 1.34 | Code Helper (Renderer) 23 %, WindowServer 22 %, mdworker_shared 20 % |  |
| `c4-r1-throughput-lokyr-b-large` | 00:19:39 | 4 | done | 32 s | 1.73 → 1.99 | WindowServer 25 %, Code Helper (Renderer) 23 %, BiomeAgent 16 % |  |
| `c4-r1-throughput-lokyr-a-large` | 00:20:12 | 4 | done | 21 s | 2.16 → 2.16 | Code Helper (Renderer) 83 %, WindowServer 26 %, BiomeAgent 16 % |  |
