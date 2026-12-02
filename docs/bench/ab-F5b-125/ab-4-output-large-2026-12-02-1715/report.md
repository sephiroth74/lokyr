# ttybench session ab-4-output-large-2026-12-02-1715

Measured from 2026-12-02 17:16 to 17:16 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a-large | 1.6.2 (202612010909) |
| lokyr-b-large | 1.6.2 (202612021602) |

## A/B: lokyr-b-large against lokyr-a-large

Each metric's median of A, lokyr-a-large, and of B, lokyr-b-large, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 308.8 | 305.9 | -2.9 (-0.9 %) | -10.0 … +3.5 | within the noise |
| throughput · Its rate to the quiet (MiB/s) | 308.6 | 305.7 | -2.9 (-0.9 %) | -9.9 … +3.5 | within the noise |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a-large | 308.8 | 302.4 … 315.9 | 315.0 | 309.0 ± 5.6 | 302.4 … 315.9 | 4 (4) | 302.4, 315.9, 307.9, 309.7 |
| lokyr-b-large | 305.9 | 303.5 … 306.8 | 306.8 | 305.5 ± 1.5 | 303.5 … 306.8 | 4 (4) | 306.6, 306.8, 305.2, 303.5 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a-large | 308.6 | 302.2 … 315.6 | 314.7 | 308.8 ± 5.5 | 302.2 … 315.6 | 4 (4) | 302.2, 315.6, 307.7, 309.5 |
| lokyr-b-large | 305.7 | 303.3 … 306.6 | 306.5 | 305.3 ± 1.5 | 303.3 … 306.6 | 4 (4) | 306.5, 306.6, 304.9, 303.3 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a-large` | 17:16:01 | 4 | done | 4.67 → 4.53 | WindowServer 35 %, Code Helper (Renderer) 17 %, MenuBarAgent 17 % |
| `c1-r1-throughput-lokyr-b-large` | 17:16:08 | 4 | done | 4.53 → 4.41 | WindowServer 40 %, MenuBarAgent 17 %, BiomeAgent 14 % |
| `c2-r1-throughput-lokyr-b-large` | 17:16:14 | 4 | done | 4.41 → 4.38 | Storage 52 %, WindowServer 41 %, launchd 31 % |
| `c2-r1-throughput-lokyr-a-large` | 17:16:20 | 4 | done | 4.19 → 4.17 | WindowServer 28 %, Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 % |
| `c3-r1-throughput-lokyr-a-large` | 17:16:27 | 4 | done | 4.17 → 4.32 | WindowServer 29 %, Code Helper (Renderer) 25 %, wdavdaemon_unprivileged 19 % |
| `c3-r1-throughput-lokyr-b-large` | 17:16:33 | 4 | done | 4.32 → 4.53 | WindowServer 45 %, Code Helper (Renderer) 24 %, claude 20 % |
| `c4-r1-throughput-lokyr-b-large` | 17:16:39 | 4 | done | 4.25 → 4.25 | WindowServer 48 %, Storage 21 %, netext 19 % |
| `c4-r1-throughput-lokyr-a-large` | 17:16:46 | 4 | done | 4.15 → 4.06 | WindowServer 29 %, Code Helper (Renderer) 24 %, BiomeAgent 18 % |
