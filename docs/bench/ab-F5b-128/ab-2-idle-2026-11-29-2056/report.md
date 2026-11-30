# ttybench session ab-2-idle-2026-11-29-2056

Measured from 2026-11-29 20:56 to 21:03 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 8 runs: 8 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-a | 1.6.0 (202611281431) |
| lokyr-b | 1.6.0 (202611291936) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3301 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3300 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0518 | 0.0510 | -0.0008 (-1.5 %) | -0.0028 … +0.0018 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3301 | 0.3300 | -0.0001 (-0.0 %) | -0.1238 … +0.1163 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0578 | 0.0573 | -0.0005 (-0.9 %) | -0.0026 … +0.0008 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0518 | 0.0504 … 0.0534 | 0.0629 | 0.0473 ± 0.0130 | 0.0202 … 0.0739 | 120 (4) | 0.0517, 0.0516, 0.0505, 0.0535 |
| lokyr-b | 0.0510 | 0.0498 … 0.0531 | 0.0638 | 0.0471 ± 0.0132 | 0.0203 … 0.0824 | 120 (4) | 0.0501, 0.0514, 0.0501, 0.0533 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9944 | 0.3301 ± 0.4688 | 0.0000 … 0.9972 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9941 | 0.3300 ± 0.4687 | 0.0000 … 0.9968 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0578 | 0.0571 … 0.0594 | 0.0763 | 0.0543 ± 0.0147 | 0.0254 … 0.0820 | 120 (4) | 0.0582, 0.0574, 0.0576, 0.0588 |
| lokyr-b | 0.0573 | 0.0560 … 0.0583 | 0.0757 | 0.0534 ± 0.0154 | 0.0263 … 0.0909 | 120 (4) | 0.0573, 0.0572, 0.0560, 0.0582 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 20:56:21 | 51 | done | 1.98 → 1.57 | Google Chrome Helper (Aperitif Renderer) 55 %, WindowServer 16 %, BiomeAgent 14 % |
| `c1-r1-idle-lokyr-b` | 20:57:15 | 51 | done | 1.52 → 1.33 | WindowServer 18 %, BiomeAgent 14 %, MenuBarAgent 11 % |
| `c2-r1-idle-lokyr-b` | 20:58:08 | 51 | done | 1.33 → 1.09 | Code Helper (Renderer) 25 %, launchd 19 %, wdavdaemon_unprivileged 17 % |
| `c2-r1-idle-lokyr-a` | 20:59:01 | 51 | done | 1.00 → 1.06 | Code Helper (Renderer) 18 %, wdavdaemon_unprivileged 17 %, MenuBarAgent 17 % |
| `c3-r1-idle-lokyr-a` | 20:59:55 | 51 | done | 1.06 → 0.76 | wdavdaemon_unprivileged 105 %, Code Helper (Renderer) 90 %, wdavdaemon 32 % |
| `c3-r1-idle-lokyr-b` | 21:00:48 | 51 | done | 0.78 → 0.97 | epsext 21 %, wdavdaemon_unprivileged 17 %, WindowServer 17 % |
| `c4-r1-idle-lokyr-b` | 21:01:41 | 51 | done | 0.97 → 1.58 | Code Helper (Renderer) 18 %, MenuBarAgent 16 %, WindowServer 16 % |
| `c4-r1-idle-lokyr-a` | 21:02:34 | 51 | done | 1.61 → 1.55 | mdworker_shared 16 %, mdworker_shared 12 %, mdworker_shared 12 % |
