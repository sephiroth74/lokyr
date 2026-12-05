# ttybench session scenarios-animations-rest

Measured from 2026-12-05 17:52 to 18:03 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-b-animations-once-off | 1.7.1 (202612051524) |
| lokyr-b-animations-once-on | 1.7.1 (202612051524) |

## Budgets

5 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-b-animations-once-off | 0.3634 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b-animations-once-on | 0.3637 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b-animations-once-on against lokyr-b-animations-once-off | +0.0003 /s (+0.1 %), 95 % -0.1236 … +0.1240 | ≤ +0.1 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b-animations-once-off | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b-animations-once-on | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b-animations-once-on against lokyr-b-animations-once-off

Each metric's median of A, lokyr-b-animations-once-off, and of B, lokyr-b-animations-once-on, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0533 | 0.0526 | -0.0007 (-1.2 %) | -0.0034 … +0.0018 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3634 | 0.3637 | +0.0003 (+0.1 %) | -0.1236 … +0.1240 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0601 | 0.0607 | +0.0006 (+1.0 %) | -0.0026 … +0.0044 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 45.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-once-off | 0.0533 | 0.0515 … 0.0543 | 0.0618 | 0.0476 ± 0.0140 | 0.0142 … 0.0880 | 120 (4) | 0.0523, 0.0531, 0.0529, 0.0539 |
| lokyr-b-animations-once-on | 0.0526 | 0.0499 … 0.0540 | 0.0610 | 0.0477 ± 0.0132 | 0.0139 … 0.0885 | 120 (4) | 0.0540, 0.0531, 0.0535, 0.0509 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 45.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-once-off | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |
| lokyr-b-animations-once-on | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 45.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-once-off | 0.0000 | 0.0000 … 0.0000 | 0.9947 | 0.3634 ± 0.4796 | 0.0000 … 0.9983 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-b-animations-once-on | 0.0000 | 0.0000 … 0.0000 | 0.9961 | 0.3637 ± 0.4800 | 0.0000 … 0.9982 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 45.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-animations-once-off | 0.0601 | 0.0587 … 0.0635 | 0.0886 | 0.0593 ± 0.0209 | 0.0275 … 0.1518 | 120 (4) | 0.0597, 0.0591, 0.0633, 0.0605 |
| lokyr-b-animations-once-on | 0.0607 | 0.0591 … 0.0640 | 0.0894 | 0.0587 ± 0.0182 | 0.0266 … 0.1340 | 120 (4) | 0.0597, 0.0603, 0.0633, 0.0607 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-b-animations-once-off` | 17:52:43 | 76 | done | 2.02 → 1.34 | wdavdaemon_unprivileged 59 %, Code Helper (Renderer) 27 %, runningboardd 20 % |
| `c1-r1-idle-lokyr-b-animations-once-on` | 17:54:01 | 76 | done | 1.31 → 1.19 | Code Helper (Renderer) 24 %, WindowServer 21 %, wdavdaemon_unprivileged 16 % |
| `c2-r1-idle-lokyr-b-animations-once-on` | 17:55:20 | 76 | done | 1.19 → 1.21 | Code Helper (Renderer) 27 %, Google Chrome Helper (Aperitif Renderer) 25 %, wdavdaemon_unprivileged 20 % |
| `c2-r1-idle-lokyr-b-animations-once-off` | 17:56:38 | 76 | done | 1.35 → 1.20 | wdavdaemon_unprivileged 63 %, Code Helper (Renderer) 57 %, WindowServer 18 % |
| `c3-r1-idle-lokyr-b-animations-once-off` | 17:57:56 | 76 | done | 1.20 → 1.22 | Code Helper (Renderer) 102 %, Code Helper (Renderer) 42 %, WindowServer 17 % |
| `c3-r1-idle-lokyr-b-animations-once-on` | 17:59:14 | 76 | done | 1.20 → 1.20 | MenuBarAgent 16 %, WindowServer 16 %, Code Helper (Renderer) 16 % |
| `c4-r1-idle-lokyr-b-animations-once-on` | 18:00:33 | 76 | done | 1.20 → 1.24 | wdavdaemon_unprivileged 137 %, Code Helper (Renderer) 118 %, wdavdaemon 35 % |
| `c4-r1-idle-lokyr-b-animations-once-off` | 18:01:51 | 76 | done | 1.22 → 1.72 | netext 22 % |
