# ttybench session compare-4-idle-2026-11-30-2227

Measured from 2026-11-30 22:27 to 22:34 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr | 1.6.1 (202611300738) |
| ghostty | 1.4.0 (18457) |
| kitty | 0.51.1 |
| iterm2 | 3.7.9 |
| warp | 0.2026.11.18.08.17.06 |
| terminal | 2.15 (488.9) |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 40.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.062 | 0.059 … 0.064 | 0.075 | 0.058 ± 0.013 | 0.027 … 0.082 | 40 (1) |
| ghostty | 0.419 | 0.366 … 0.431 | 0.476 | 0.381 ± 0.103 | 0.209 … 0.700 | 40 (1) |
| kitty | 0.154 | 0.150 … 0.159 | 0.207 | 0.163 ± 0.046 | 0.108 … 0.413 | 40 (1) |
| iterm2 | 0.889 | 0.837 … 0.928 | 1.499 | 0.975 ± 0.250 | 0.735 … 1.650 | 40 (1) |
| warp | 0.577 | 0.556 … 0.591 | 1.409 | 0.745 ± 0.345 | 0.501 … 1.728 | 40 (1) |
| terminal | 0.065 | 0.062 … 0.070 | 0.080 | 0.063 ± 0.014 | 0.029 … 0.090 | 40 (1) |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 40.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 40 (1) |
| ghostty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 40 (1) |
| kitty | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 40 (1) |
| iterm2 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 40 (1) |
| warp | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 40 (1) |
| terminal | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 40 (1) |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 40.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.00 | 0.00 … 0.49 | 1.00 | 0.37 ± 0.54 | 0.00 … 1.98 | 40 (1) |
| ghostty | 15.80 | 14.83 … 15.90 | 41.02 | 17.31 ± 7.84 | 12.84 … 45.53 | 40 (1) |
| kitty | 19.88 | 19.78 … 20.78 | 78.18 | 28.76 ± 20.90 | 17.89 … 78.33 | 40 (1) |
| iterm2 | 4.95 | 4.94 … 4.96 | 5.98 | 5.17 ± 0.48 | 4.94 … 6.91 | 40 (1) |
| warp | 57.52 | 56.78 … 59.23 | 79.53 | 60.95 ± 7.75 | 54.27 … 86.45 | 40 (1) |
| terminal | 0.00 | 0.00 … 0.49 | 1.00 | 0.35 ± 0.48 | 0.00 … 1.00 | 40 (1) |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 40.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) |
|---|---|---|---|---|---|---|
| lokyr | 0.07 | 0.07 … 0.07 | 0.09 | 0.07 ± 0.02 | 0.03 … 0.11 | 40 (1) |
| ghostty | 0.52 | 0.43 … 0.54 | 0.62 | 0.49 ± 0.21 | 0.25 … 1.52 | 40 (1) |
| kitty | 0.18 | 0.17 … 0.18 | 0.26 | 0.22 ± 0.21 | 0.12 … 1.52 | 40 (1) |
| iterm2 | 2.46 | 1.97 … 2.65 | 3.80 | 2.48 ± 0.71 | 1.60 … 4.13 | 40 (1) |
| warp | 0.67 | 0.65 … 0.75 | 2.33 | 1.04 ± 0.66 | 0.61 … 2.71 | 40 (1) |
| terminal | 0.07 | 0.07 … 0.08 | 0.09 | 0.07 ± 0.01 | 0.03 … 0.10 | 40 (1) |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr` | 22:27:47 | 61 | done | 4.02 → 3.88 | backupd 76 %, WindowServer 35 %, Google Chrome Helper (Aperitif Renderer) 23 % |
| `c1-r1-idle-ghostty` | 22:28:50 | 61 | done | 3.81 → 4.14 | backupd 111 %, WindowServer 33 %, Google Chrome Helper (Aperitif Renderer) 20 % |
| `c1-r1-idle-kitty` | 22:29:53 | 61 | done | 4.14 → 3.96 | backupd 95 %, WindowServer 33 %, Google Chrome Helper (Aperitif Renderer) 22 % |
| `c1-r1-idle-iterm2` | 22:30:57 | 64 | done | 3.80 → 3.41 | backupd 141 %, WindowServer 32 %, Google Chrome Helper (Aperitif Renderer) 22 % |
| `c1-r1-idle-warp` | 22:32:03 | 62 | done | 3.41 → 3.96 | backupd 142 %, backgroundtaskmanagementd 36 %, WindowServer 30 % |
| `c1-r1-idle-terminal` | 22:33:07 | 64 | done | 3.96 → 4.00 | WindowServer 27 %, Google Chrome Helper (Aperitif Renderer) 22 %, Google Chrome Helper (Aperitif) 15 % |
