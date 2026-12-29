# ttybench session ab-2-idle

Measured from 2026-12-28 23:29 to 23:52 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 4 runs: 4 done, 0 failed, 0 skipped; 3 run again, disturbed by another process, 1 started not quiet. It ran 2 cycles of 4: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one.

| Terminal | Version |
|---|---|
| lokyr-a | 1.9.1 (202612201005) |
| lokyr-b | 1.9.1 (202612281812) |

## Budgets

4 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-a | 0.3302 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b | 0.3303 /s | ≤ 0.5 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-a | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b | 0 /s | ≤ 0 /s | ✔ held |

## A/B: lokyr-b against lokyr-a

Each metric's median of A, lokyr-a, and of B, lokyr-b, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0501 | 0.0504 | +0.0003 (+0.5 %) | -0.0047 … +0.0027 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3302 | 0.3303 | +0.0001 (+0.0 %) | -0.1652 … +0.1651 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0574 | 0.0575 | +0.0002 (+0.3 %) | -0.0049 … +0.0046 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0501 | 0.0488 … 0.0521 | 0.0700 | 0.0477 ± 0.0132 | 0.0236 … 0.0830 | 60 (2) | 0.0502, 0.0498 |
| lokyr-b | 0.0504 | 0.0460 … 0.0523 | 0.0708 | 0.0468 ± 0.0147 | 0.0209 … 0.0883 | 60 (2) | 0.0496, 0.0510 |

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
| lokyr-a | 0.0000 | 0.0000 … 0.0000 | 0.9939 | 0.3302 ± 0.4710 | 0.0000 … 0.9964 | 60 (2) | 0.0000, 0.0000 |
| lokyr-b | 0.0000 | 0.0000 … 0.0000 | 0.9960 | 0.3303 ± 0.4711 | 0.0000 … 0.9980 | 60 (2) | 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-a | 0.0574 | 0.0563 … 0.0608 | 0.0810 | 0.0562 ± 0.0162 | 0.0290 … 0.1031 | 60 (2) | 0.0570, 0.0597 |
| lokyr-b | 0.0575 | 0.0546 … 0.0618 | 0.0779 | 0.0547 ± 0.0175 | 0.0265 … 0.1016 | 60 (2) | 0.0599, 0.0567 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-a` | 23:29:52 | 51 | disturbed, run again | 1 min 14 s | 1.25 → 1.34 | mds 55 %, backupd-helper 51 %, Code Helper (Renderer) 24 % | backupd-helper 62 % for 14 s, mds 51 % for 14 s |
| `c1-r1-idle-lokyr-a` | 23:31:12 | 51 | done | 21 s | 1.16 → 1.67 | Code Helper (Renderer) 19 %, WindowServer 16 %, a security agent 12 % |  |
| `c1-r1-idle-lokyr-b` | 23:32:43 | 51 | done | 32 s | 1.20 → 1.49 | WindowServer 22 %, Code Helper (Renderer) 20 %, a security agent 14 % |  |
| `c2-r1-idle-lokyr-b` | 23:34:14 | 51 | done | 32 s | 1.51 → 1.32 | jetbrains-toolbox 23 %, WindowServer 17 %, BiomeAgent 15 % |  |
| `c2-r1-idle-lokyr-a` | 23:36:06 | 51 | disturbed, run again | 53 s | 1.02 → 1.91 | epsext 22 %, Code Helper (Renderer) 22 %, Python 21 % | duetexpertd 65 % for 6 s, Google Chrome Helper (Aperitif Renderer) 53 % for 4 s |
| `c2-r1-idle-lokyr-a` | 23:47:00 | 52 | disturbed, run again | 9 min 55 s, not quiet | 2.21 → 2.22 | Python 39 %, epsext 15 % | epsext 43 % for 52 s |
| `c2-r1-idle-lokyr-a` | 23:51:42 | 51 | done | 3 min 43 s | 1.60 → 1.47 | Code Helper (Renderer) 74 %, a security agent 18 %, WindowServer 17 % |  |
