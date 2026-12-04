# ttybench session ab-2-idle

Measured from 2026-12-04 16:19 to 16:24 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped. It ran 3 cycles of 4: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.0 (202612022108) |
| lokyr-b | 1.7.0 (202612041340) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3648 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3314 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0569 | 0.0560 | -0.0008 (-1.5 %) | -0.0036 … +0.0037 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3648 | 0.3314 | -0.0334 (-9.2 %) | -0.1768 … +0.1101 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0618 | 0.0626 | +0.0007 (+1.2 %) | -0.0046 … +0.0041 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0569 | 0.0524 … 0.0584 | 0.0736 | 0.0548 ± 0.0206 | 0.0226 … 0.2018 | 90 (3) | 0.0582, 0.0527, 0.0574 |
| lokyr-b | 0.0560 | 0.0542 … 0.0574 | 0.0637 | 0.0523 ± 0.0126 | 0.0218 … 0.0800 | 90 (3) | 0.0565, 0.0558, 0.0549 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 90 (3) | 0, 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 90 (3) | 0, 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9970 | 0.3648 ± 0.5046 | 0.0000 … 1.9880 | 90 (3) | 0.0000, 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9967 | 0.3314 ± 0.4713 | 0.0000 … 0.9981 | 90 (3) | 0.0000, 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0618 | 0.0602 … 0.0654 | 0.0887 | 0.0658 ± 0.0341 | 0.0277 … 0.3368 | 90 (3) | 0.0609, 0.0653, 0.0609 |
| lokyr-b | 0.0626 | 0.0601 … 0.0656 | 0.0789 | 0.0601 ± 0.0145 | 0.0281 … 0.1011 | 90 (3) | 0.0641, 0.0607, 0.0614 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 16:19:20 | 51 | done | 3.32 → 3.29 | studio 61 %, WindowServer 23 %, wdavdaemon_unprivileged 18 % |
| `c1-r1-idle-lokyr-b` | 16:20:13 | 51 | done | 3.29 → 2.27 | wdavdaemon_unprivileged 170 %, studio 54 %, Code Helper (Renderer) 47 % |
| `c2-r1-idle-lokyr-b` | 16:21:06 | 51 | done | 2.57 → 2.18 | wdavdaemon_unprivileged 58 %, studio 55 %, WindowServer 22 % |
| `c2-r1-idle-lokyr-a` | 16:21:59 | 51 | done | 2.18 → 2.20 | studio 63 %, WindowServer 22 %, BiomeAgent 18 % |
| `c3-r1-idle-lokyr-a` | 16:22:52 | 51 | done | 2.27 → 1.98 | Code Helper (Renderer) 95 %, studio 52 %, WindowServer 21 % |
| `c3-r1-idle-lokyr-b` | 16:23:45 | 51 | done | 1.98 → 2.33 | studio 58 %, WindowServer 19 %, MenuBarAgent 17 % |
