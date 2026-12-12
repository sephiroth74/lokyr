# ttybench session ab-2-idle

Measured from 2026-12-12 11:50 to 11:53 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 4 runs: 4 done, 0 failed, 0 skipped. It ran 2 cycles of 4: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612120931) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3481 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3315 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0560 | 0.0568 | +0.0007 (+1.3 %) | -0.0018 … +0.0054 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3481 | 0.3315 | -0.0166 (-4.8 %) | -0.1991 … +0.1656 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0656 | 0.0641 | -0.0015 (-2.3 %) | -0.0093 … +0.0065 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0560 | 0.0521 … 0.0582 | 0.0708 | 0.0549 ± 0.0241 | 0.0243 … 0.2126 | 60 (2) | 0.0573, 0.0529 |
| lokyr-b | 0.0568 | 0.0554 … 0.0582 | 0.0674 | 0.0526 ± 0.0124 | 0.0269 … 0.0735 | 60 (2) | 0.0565, 0.0574 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9967 | 0.3481 ± 0.5123 | 0.0000 … 1.9908 | 60 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9950 | 0.3315 ± 0.4728 | 0.0000 … 0.9981 | 60 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0656 | 0.0615 … 0.0715 | 0.0891 | 0.0693 ± 0.0350 | 0.0278 … 0.3015 | 60 (2) | 0.0684, 0.0626 |
| lokyr-b | 0.0641 | 0.0607 … 0.0692 | 0.1351 | 0.0706 ± 0.0265 | 0.0302 … 0.1495 | 60 (2) | 0.0684, 0.0615 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 11:50:16 | 51 | done | 1.69 → 2.44 | wdavdaemon_unprivileged 148 %, wdavdaemon 29 %, Code Helper (Renderer) 28 % |
| `c1-r1-idle-lokyr-b` | 11:51:09 | 51 | done | 2.41 → 1.99 | wdavdaemon_unprivileged 25 %, netext 22 %, WindowServer 18 % |
| `c2-r1-idle-lokyr-b` | 11:52:02 | 51 | done | 1.99 → 5.35 | netext 32 %, Code Helper (Renderer) 26 %, WindowServer 22 % |
| `c2-r1-idle-lokyr-a` | 11:52:55 | 51 | done | 5.35 → 2.79 | Code Helper (Renderer) 24 %, netext 22 %, WindowServer 22 % |
