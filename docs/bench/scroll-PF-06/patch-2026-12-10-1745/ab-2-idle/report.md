# ttybench session ab-2-idle

Measured from 2026-12-10 17:51 to 17:57 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 6 runs: 6 done, 0 failed, 0 skipped. It ran 3 cycles of 4: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.8.0 (202612100630) |
| lokyr-b | 1.8.0 (202612101450) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3646 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3310 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0518 | 0.0518 | +0.0000 (+0.1 %) | -0.0027 … +0.0012 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3646 | 0.3310 | -0.0336 (-9.2 %) | -0.1875 … +0.1098 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0607 | 0.0595 | -0.0011 (-1.9 %) | -0.0036 … +0.0021 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0518 | 0.0511 … 0.0540 | 0.0637 | 0.0516 ± 0.0199 | 0.0217 … 0.2057 | 90 (3) | 0.0530, 0.0517, 0.0514 |
| lokyr-b | 0.0518 | 0.0498 … 0.0528 | 0.0619 | 0.0485 ± 0.0118 | 0.0213 … 0.0769 | 90 (3) | 0.0519, 0.0519, 0.0511 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9972 | 0.3646 ± 0.5259 | 0.0000 … 1.9888 | 90 (3) | 0.0000, 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9959 | 0.3310 ± 0.4708 | 0.0000 … 0.9967 | 90 (3) | 0.0000, 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0607 | 0.0586 … 0.0628 | 0.0825 | 0.0618 ± 0.0282 | 0.0272 … 0.2824 | 90 (3) | 0.0621, 0.0587, 0.0588 |
| lokyr-b | 0.0595 | 0.0581 … 0.0612 | 0.0790 | 0.0574 ± 0.0141 | 0.0272 … 0.0885 | 90 (3) | 0.0599, 0.0600, 0.0589 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 17:51:43 | 51 | done | 2.22 → 1.85 | Code Helper (Renderer) 98 %, WindowServer 19 %, netext 17 % |
| `c1-r1-idle-lokyr-b` | 17:52:36 | 51 | done | 1.79 → 1.45 | WindowServer 18 %, MenuBarAgent 17 %, Code Helper (Renderer) 13 % |
| `c2-r1-idle-lokyr-b` | 17:53:30 | 51 | done | 1.45 → 1.55 | Code Helper (Renderer) 24 %, wdavdaemon_unprivileged 20 %, WindowServer 18 % |
| `c2-r1-idle-lokyr-a` | 17:54:23 | 51 | done | 1.51 → 1.44 | Code Helper (Renderer) 30 %, netext 25 %, WindowServer 19 % |
| `c3-r1-idle-lokyr-a` | 17:55:16 | 51 | done | 1.44 → 1.53 | Code Helper (Renderer) 19 %, WindowServer 17 %, MenuBarAgent 17 % |
| `c3-r1-idle-lokyr-b` | 17:56:09 | 52 | done | 1.41 → 1.36 | Code Helper (Renderer) 23 %, WindowServer 18 %, MenuBarAgent 18 % |
