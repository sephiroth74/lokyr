# ttybench session ab-2-idle

Measured from 2026-12-09 18:31 to 18:34 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 4 runs: 4 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.7.1 (202612042241) |
| lokyr-b | 1.7.1 (202612091320) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3645 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3316 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0565 | 0.0587 | +0.0022 (+3.8 %) | -0.0008 … +0.0050 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3645 | 0.3316 | -0.0329 (-9.0 %) | -0.2153 … +0.1491 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0629 | 0.0655 | +0.0026 (+4.2 %) | -0.0028 … +0.0067 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0565 | 0.0548 … 0.0581 | 0.0744 | 0.0572 ± 0.0235 | 0.0262 … 0.2158 | 60 (2) | 0.0560, 0.0567 |
| lokyr-b | 0.0587 | 0.0565 … 0.0607 | 0.0694 | 0.0565 ± 0.0106 | 0.0267 … 0.0735 | 60 (2) | 0.0592, 0.0583 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 60 (2) | 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 60 (2) | 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9966 | 0.3645 ± 0.5166 | 0.0000 … 1.9869 | 60 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9965 | 0.3316 ± 0.4729 | 0.0000 … 0.9981 | 60 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0629 | 0.0607 … 0.0671 | 0.0899 | 0.0690 ± 0.0333 | 0.0303 … 0.2919 | 60 (2) | 0.0635, 0.0615 |
| lokyr-b | 0.0655 | 0.0618 … 0.0683 | 0.0892 | 0.0661 ± 0.0157 | 0.0288 … 0.1025 | 60 (2) | 0.0668, 0.0644 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 18:31:22 | 51 | done | 3.44 → 2.21 | WindowServer 20 %, mdworker_shared 16 %, mdworker_shared 16 % |
| `c1-r1-idle-lokyr-b` | 18:32:16 | 51 | done | 2.21 → 3.75 | wdavdaemon_unprivileged 22 %, mds 18 %, WindowServer 17 % |
| `c2-r1-idle-lokyr-b` | 18:33:09 | 51 | done | 3.53 → 3.47 | wdavdaemon_unprivileged 32 %, WindowServer 19 %, BiomeAgent 15 % |
| `c2-r1-idle-lokyr-a` | 18:34:02 | 51 | done | 3.47 → 1.99 | WindowServer 17 %, BiomeAgent 16 %, wdavdaemon_unprivileged 13 % |
