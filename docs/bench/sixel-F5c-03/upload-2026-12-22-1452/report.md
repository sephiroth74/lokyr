# ttybench session sixel-F5c-03-upload-2026-12-22-1452

Measured from 2026-12-22 14:52 to 15:03 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 12 runs: 12 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612220832) |
| lokyr-b | 1.9.1 (202612221243) |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 213.3 | 212.6 | -0.6 (-0.3 %) | -2.8 … +2.9 | within the noise |
| throughput · Its rate to the quiet (MiB/s) | 207.9 | 210.0 | +2.2 (+1.0 %) | -0.8 … +6.3 | within the noise |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 213.3 | 209.8 … 214.1 | 214.3 | 212.4 ± 2.2 | 209.0 … 214.5 | 6 (6) | 213.7, 212.9, 214.5, 210.5, 213.7, 209.0 |
| lokyr-b | 212.6 | 210.4 … 214.2 | 214.3 | 212.4 ± 1.7 | 210.0 … 214.4 | 6 (6) | 214.0, 212.6, 214.4, 210.0, 210.9, 212.7 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 256, rounds 1, text sixel.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 207.9 | 205.1 … 209.6 | 209.9 | 207.5 ± 2.1 | 205.0 … 210.2 | 6 (6) | 209.1, 207.5, 210.2, 205.3, 208.3, 205.0 |
| lokyr-b | 210.0 | 207.4 … 213.3 | 213.7 | 210.3 ± 2.9 | 206.0 … 214.1 | 6 (6) | 209.4, 208.8, 214.1, 206.0, 210.7, 212.4 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a` | 14:52:26 | 3 | done | 0 s | 1.55 → 1.55 | siriknowledged 50 %, WindowServer 17 %, telemetryd_v2 14 % |  |
| `c1-r1-throughput-lokyr-b` | 14:54:33 | 3 | done | 1 min 57 s | 1.53 → 1.53 | WindowServer 14 % |  |
| `c2-r1-throughput-lokyr-b` | 14:56:51 | 2 | done | 2 min 7 s | 1.53 → 1.64 | WindowServer 20 % |  |
| `c2-r1-throughput-lokyr-a` | 14:57:54 | 2 | done | 53 s | 1.36 → 1.36 | Code Helper (Renderer) 49 %, launchd 34 %, WindowServer 16 % |  |
| `c3-r1-throughput-lokyr-a` | 14:58:25 | 2 | done | 21 s | 1.16 → 1.16 | Code Helper (Renderer) 19 %, WindowServer 16 %, security agent 13 % |  |
| `c3-r1-throughput-lokyr-b` | 14:59:17 | 2 | done | 42 s | 1.28 → 1.41 | WindowServer 20 % |  |
| `c4-r1-throughput-lokyr-b` | 14:59:48 | 2 | done | 21 s | 1.33 → 1.47 | Code Helper (Renderer) 29 %, WindowServer 22 %, Code Helper (Renderer) 18 % |  |
| `c4-r1-throughput-lokyr-a` | 15:00:30 | 2 | done | 32 s | 2.08 → 2.08 |  |  |
| `c5-r1-throughput-lokyr-a` | 15:01:33 | 2 | done | 53 s | 1.74 → 1.74 | Code Helper (Renderer) 19 %, WindowServer 19 %, security agent 16 % |  |
| `c5-r1-throughput-lokyr-b` | 15:02:04 | 2 | done | 21 s | 1.66 → 1.77 | WindowServer 21 % |  |
| `c6-r1-throughput-lokyr-b` | 15:03:18 | 2 | done | 1 min 4 s | 1.84 → 1.84 | jetbrains-toolbox 21 %, WindowServer 16 % |  |
| `c6-r1-throughput-lokyr-a` | 15:03:49 | 2 | done | 21 s | 1.50 → 1.50 | Code Helper (Renderer) 20 %, BiomeAgent 19 %, security agent 18 % |  |
