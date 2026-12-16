# ttybench session ab-2-idle

Measured from 2026-12-16 16:47 to 16:51 on Mac17,8 (Apple M5 Pro), macOS 27.3, the main display at 60 Hz. 4 runs: 4 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.1 (202612121604) |
| lokyr-b | 1.8.1 (202612161419) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3304 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3301 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0536 | 0.0535 | -0.0001 (-0.3 %) | -0.0044 … +0.0036 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3304 | 0.3301 | -0.0002 (-0.1 %) | -0.1654 … +0.1647 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0615 | 0.0599 | -0.0016 (-2.6 %) | -0.0055 … +0.0037 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0536 | 0.0510 … 0.0566 | 0.0677 | 0.0515 ± 0.0125 | 0.0262 … 0.0754 | 60 (2) | 0.0511, 0.0546 |
| lokyr-b | 0.0535 | 0.0504 … 0.0550 | 0.0663 | 0.0496 ± 0.0137 | 0.0244 … 0.0848 | 60 (2) | 0.0526, 0.0540 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9941 | 0.3304 ± 0.4711 | 0.0000 … 0.9957 | 60 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9943 | 0.3301 ± 0.4708 | 0.0000 … 0.9967 | 60 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0615 | 0.0583 … 0.0649 | 0.0852 | 0.0602 ± 0.0166 | 0.0288 … 0.1065 | 60 (2) | 0.0615, 0.0621 |
| lokyr-b | 0.0599 | 0.0577 … 0.0638 | 0.0767 | 0.0572 ± 0.0161 | 0.0275 … 0.0914 | 60 (2) | 0.0608, 0.0599 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 16:47:36 | 51 | done | 0.94 → 1.37 | WindowServer 16 %, wdavdaemon_unprivileged 16 %, BiomeAgent 15 % |
| `c1-r1-idle-lokyr-b` | 16:48:29 | 51 | done | 1.34 → 2.33 | wdavdaemon_enterprise 28 %, WindowServer 14 %, BiomeAgent 13 % |
| `c2-r1-idle-lokyr-b` | 16:49:22 | 51 | done | 2.33 → 1.84 | BiomeAgent 18 %, wdavdaemon_unprivileged 17 %, WindowServer 14 % |
| `c2-r1-idle-lokyr-a` | 16:50:16 | 51 | done | 1.69 → 1.56 | WindowServer 17 %, BiomeAgent 15 %, wdavdaemon_unprivileged 14 % |
