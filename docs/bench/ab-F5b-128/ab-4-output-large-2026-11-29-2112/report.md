# ttybench session ab-4-output-large-2026-11-29-2112

Measured from 2026-11-29 21:12 to 21:13 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a-large | 1.6.0 (202611281431) |
| lokyr-b-large | 1.6.0 (202611291936) |

## A/B: lokyr-b-large against lokyr-a-large

Each metric's median of A, lokyr-a-large, and of B, lokyr-b-large, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| throughput · Its rate to the last write (MiB/s) | 317.1 | 323.5 | +6.4 (+2.0 %) | -14.7 … +29.8 | within the noise |
| throughput · Its rate to the quiet (MiB/s) | 316.9 | 323.2 | +6.4 (+2.0 %) | -14.6 … +29.7 | within the noise |

## throughput

### Its rate to the last write (MiB/s)

`written_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a-large | 317.1 | 293.7 … 319.6 | 319.2 | 311.9 ± 12.2 | 293.7 … 319.6 | 4 (4) | 293.7, 317.0, 319.6, 317.2 |
| lokyr-b-large | 323.5 | 302.4 … 325.5 | 325.4 | 318.7 ± 11.0 | 302.4 … 325.5 | 4 (4) | 302.4, 321.9, 325.1, 325.5 |

### Its rate to the quiet (MiB/s)

`quiet_mib_s`. Conditions: mib 1024, rounds 1, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a-large | 316.9 | 293.5 … 319.3 | 319.0 | 311.6 ± 12.1 | 293.5 … 319.3 | 4 (4) | 293.5, 316.8, 319.3, 317.0 |
| lokyr-b-large | 323.2 | 302.2 … 325.2 | 325.1 | 318.5 ± 10.9 | 302.2 … 325.2 | 4 (4) | 302.2, 321.6, 324.8, 325.2 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-throughput-lokyr-a-large` | 21:12:37 | 4 | done | 2.90 → 3.95 | backupd-helper 62 %, mds 50 %, WindowServer 22 % |
| `c1-r1-throughput-lokyr-b-large` | 21:12:44 | 4 | done | 3.79 → 3.81 | backupd-helper 56 %, Code Helper (Renderer) 23 %, WindowServer 20 % |
| `c2-r1-throughput-lokyr-b-large` | 21:12:50 | 4 | done | 3.81 → 3.74 | Code Helper (Renderer) 25 %, WindowServer 24 %, wdavdaemon_unprivileged 17 % |
| `c2-r1-throughput-lokyr-a-large` | 21:12:57 | 4 | done | 3.74 → 3.84 | WindowServer 25 %, BiomeAgent 15 %, MenuBarAgent 12 % |
| `c3-r1-throughput-lokyr-a-large` | 21:13:03 | 4 | done | 3.54 → 3.54 | Code Helper (Renderer) 26 %, WindowServer 20 %, wdavdaemon_unprivileged 17 % |
| `c3-r1-throughput-lokyr-b-large` | 21:13:09 | 4 | done | 3.33 → 3.31 | WindowServer 18 % |
| `c4-r1-throughput-lokyr-b-large` | 21:13:15 | 4 | done | 3.31 → 3.28 | Code Helper (Renderer) 25 %, WindowServer 25 %, BiomeAgent 17 % |
| `c4-r1-throughput-lokyr-a-large` | 21:13:22 | 4 | done | 3.28 → 3.26 | WindowServer 24 %, UsageTrackingAgent 22 %, Code Helper (Renderer) 19 % |
