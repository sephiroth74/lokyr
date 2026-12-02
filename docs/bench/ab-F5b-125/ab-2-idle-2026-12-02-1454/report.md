# ttybench session ab-2-idle-2026-12-02-1454

Measured from 2026-12-02 14:54 to 15:01 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.2 (202612010909) |
| lokyr-b | 1.6.2 (202612021321) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3299 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3302 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0537 | 0.0530 | -0.0008 (-1.5 %) | -0.0032 … +0.0023 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3299 | 0.3302 | +0.0004 (+0.1 %) | -0.1232 … +0.1164 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0622 | 0.0620 | -0.0002 (-0.3 %) | -0.0033 … +0.0033 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0537 | 0.0513 … 0.0553 | 0.0606 | 0.0485 ± 0.0127 | 0.0189 … 0.0787 | 120 (4) | 0.0539, 0.0518, 0.0552, 0.0530 |
| lokyr-b | 0.0530 | 0.0510 … 0.0546 | 0.0622 | 0.0481 ± 0.0137 | 0.0181 … 0.0804 | 120 (4) | 0.0532, 0.0545, 0.0521, 0.0527 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |
| lokyr-b | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9925 | 0.3299 ± 0.4684 | 0.0000 … 0.9958 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9947 | 0.3302 ± 0.4690 | 0.0000 … 0.9968 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0622 | 0.0600 … 0.0648 | 0.0894 | 0.0608 ± 0.0197 | 0.0281 … 0.1576 | 120 (4) | 0.0641, 0.0612, 0.0599, 0.0621 |
| lokyr-b | 0.0620 | 0.0601 … 0.0644 | 0.0819 | 0.0584 ± 0.0182 | 0.0263 … 0.1233 | 120 (4) | 0.0622, 0.0624, 0.0605, 0.0633 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 14:54:25 | 51 | done | 7.64 → 3.98 | Code Helper (Renderer) 55 %, WindowServer 23 %, wdavdaemon_unprivileged 22 % |
| `c1-r1-idle-lokyr-b` | 14:55:19 | 51 | done | 3.98 → 2.50 | WindowServer 23 %, Code Helper (Renderer) 20 %, MenuBarAgent 19 % |
| `c2-r1-idle-lokyr-b` | 14:56:12 | 51 | done | 2.50 → 1.69 | Code Helper (Renderer) 22 %, WindowServer 21 %, BiomeAgent 15 % |
| `c2-r1-idle-lokyr-a` | 14:57:05 | 51 | done | 1.55 → 1.36 | Code Helper (Renderer) 24 %, WindowServer 21 %, MenuBarAgent 17 % |
| `c3-r1-idle-lokyr-a` | 14:57:59 | 51 | done | 1.36 → 0.98 | Storage 39 %, Code Helper (Renderer) 26 %, wdavdaemon_unprivileged 22 % |
| `c3-r1-idle-lokyr-b` | 14:58:52 | 51 | done | 0.90 → 2.12 | Code Helper (Renderer) 44 %, WindowServer 19 %, MenuBarAgent 17 % |
| `c4-r1-idle-lokyr-b` | 14:59:45 | 51 | done | 2.12 → 2.49 | Code Helper (Renderer) 23 %, WindowServer 20 %, BiomeAgent 15 % |
| `c4-r1-idle-lokyr-a` | 15:00:39 | 51 | done | 2.49 → 1.23 | wdavdaemon_unprivileged 150 %, Code Helper (Renderer) 84 %, Storage 50 % |
