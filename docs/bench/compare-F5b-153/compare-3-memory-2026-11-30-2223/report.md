# ttybench session compare-3-memory-2026-11-30-2223

Measured from 2026-11-30 22:23 to 22:27 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 12 runs: 12 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 | 3.7.9 |
| warp | 0.2026.11.18.08.17.06 |
| terminal | 2.15 (488.9) |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 49.1 | 49.0 … 49.2 | 49.2 | 49.1 ± 0.2 | 49.0 … 49.2 | 2 (2) | 49.2, 49.0 |
| ghostty | 166.3 | 166.2 … 166.4 | 166.4 | 166.3 ± 0.1 | 166.2 … 166.4 | 2 (2) | 166.4, 166.2 |
| kitty | 138.9 | 138.1 … 139.7 | 139.6 | 138.9 ± 1.1 | 138.1 … 139.7 | 2 (2) | 139.7, 138.1 |
| iterm2 | 255.9 | 255.6 … 256.3 | 256.2 | 255.9 ± 0.4 | 255.6 … 256.3 | 2 (2) | 256.3, 255.6 |
| warp | 522.3 | 516.8 … 527.8 | 527.2 | 522.3 ± 7.8 | 516.8 … 527.8 | 2 (2) | 527.8, 516.8 |
| terminal | 54.0 | 54.0 … 54.1 | 54.1 | 54.0 ± 0.1 | 54.0 … 54.1 | 2 (2) | 54.0, 54.1 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 30.3 | 30.2 … 30.5 | 30.5 | 30.3 ± 0.2 | 30.2 … 30.5 | 2 (2) | 30.5, 30.2 |
| ghostty | 39.6 | 39.4 … 39.7 | 39.7 | 39.6 ± 0.2 | 39.4 … 39.7 | 2 (2) | 39.7, 39.4 |
| kitty | 98.2 | 97.4 … 99.0 | 98.9 | 98.2 ± 1.1 | 97.4 … 99.0 | 2 (2) | 99.0, 97.4 |
| iterm2 | 90.0 | 89.2 … 90.7 | 90.6 | 90.0 ± 1.0 | 89.2 … 90.7 | 2 (2) | 89.2, 90.7 |
| warp | 389.9 | 385.5 … 394.3 | 393.9 | 389.9 ± 6.3 | 385.5 … 394.3 | 2 (2) | 394.3, 385.5 |
| terminal | 39.9 | 39.9 … 40.0 | 40.0 | 39.9 ± 0.1 | 39.9 … 40.0 | 2 (2) | 39.9, 40.0 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr | 211.5 | 211.4 … 211.6 | 211.6 | 211.5 ± 0.1 | 211.4 … 211.6 | 2 (2) | 211.6, 211.4 |
| ghostty | 173.1 | 172.1 … 174.1 | 174.0 | 173.1 ± 1.5 | 172.1 … 174.1 | 2 (2) | 172.1, 174.1 |
| kitty | 250.2 | 249.4 … 251.0 | 251.0 | 250.2 ± 1.1 | 249.4 … 251.0 | 2 (2) | 251.0, 249.4 |
| iterm2 | 282.0 | 276.2 … 287.7 | 287.2 | 282.0 ± 8.2 | 276.2 … 287.7 | 2 (2) | 276.2, 287.7 |
| warp | 542.8 | 535.1 … 550.5 | 549.7 | 542.8 ± 10.9 | 535.1 … 550.5 | 2 (2) | 535.1, 550.5 |
| terminal | 179.3 | 179.0 … 179.7 | 179.6 | 179.3 ± 0.5 | 179.0 … 179.7 | 2 (2) | 179.7, 179.0 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-memory-lokyr` | 22:23:39 | 18 | done | 2.56 → 3.11 | WindowServer 27 %, Google Chrome Helper (Aperitif Renderer) 23 %, wdavdaemon_unprivileged 21 % |
| `c1-r1-memory-ghostty` | 22:23:59 | 18 | done | 3.11 → 3.63 | WindowServer 28 %, backupd 26 %, Google Chrome Helper (Aperitif Renderer) 21 % |
| `c1-r1-memory-kitty` | 22:24:19 | 19 | done | 3.63 → 3.04 | backupd 85 %, WindowServer 34 %, Google Chrome Helper (Aperitif Renderer) 22 % |
| `c1-r1-memory-iterm2` | 22:24:40 | 19 | done | 3.12 → 2.87 | backupd 59 %, backgroundtaskmanagementd 33 %, WindowServer 25 % |
| `c1-r1-memory-warp` | 22:25:01 | 19 | done | 3.52 → 3.47 | backupd 28 %, WindowServer 27 %, backgroundtaskmanagementd 23 % |
| `c1-r1-memory-terminal` | 22:25:22 | 19 | done | 3.47 → 3.61 | backupd 132 %, wdavdaemon_unprivileged 40 %, WindowServer 28 % |
| `c2-r1-memory-ghostty` | 22:25:43 | 18 | done | 3.61 → 4.24 | WindowServer 28 %, Google Chrome Helper (Aperitif Renderer) 21 %, wdavdaemon_unprivileged 14 % |
| `c2-r1-memory-kitty` | 22:26:02 | 18 | done | 4.24 → 4.91 | backupd 76 %, WindowServer 25 %, Google Chrome Helper (Aperitif Renderer) 19 % |
| `c2-r1-memory-iterm2` | 22:26:23 | 19 | done | 4.91 → 4.29 | backupd 59 %, backgroundtaskmanagementd 34 %, WindowServer 31 % |
| `c2-r1-memory-warp` | 22:26:43 | 19 | done | 4.29 → 4.27 | backupd 41 %, WindowServer 26 %, Google Chrome Helper (Aperitif Renderer) 20 % |
| `c2-r1-memory-terminal` | 22:27:04 | 19 | done | 4.27 → 4.12 | backupd 74 %, WindowServer 31 %, Google Chrome Helper (Aperitif Renderer) 20 % |
| `c2-r1-memory-lokyr` | 22:27:25 | 18 | done | 4.12 → 3.94 | backupd 97 %, WindowServer 25 %, Google Chrome Helper (Aperitif Renderer) 22 % |
