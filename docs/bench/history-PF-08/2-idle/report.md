# ttybench session 2-idle

Measured from 2026-12-10 23:57 to 2026-12-11 00:11 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 16 runs: 16 done, 0 failed, 0 skipped.

| Terminal | Version |
|---|---|
| lokyr-100 | 1.0.0 (202611131033) |
| lokyr-140 | 1.4.0 (202611220721) |
| lokyr-161 | 1.6.1 (202611300738) |
| lokyr-180 | 1.8.0 (202612100630) |

## A/B: lokyr-180 against lokyr-100

Each metric's median of A, lokyr-100, and of B, lokyr-180, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| idle · Its CPU (%) | 0.0541 | 0.0544 | +0.0003 (+0.6 %) | -0.0050 … +0.0029 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3221 | 0.3308 | +0.0087 (+2.7 %) | -0.1155 … +0.1324 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0594 | 0.0601 | +0.0007 (+1.1 %) | -0.0033 … +0.0034 | within the noise |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 0.0541 | 0.0529 … 0.0553 | 0.0624 | 0.0492 ± 0.0128 | 0.0153 … 0.0792 | 120 (4) | 0.0543, 0.0534, 0.0550, 0.0537 |
| lokyr-140 | 0.0542 | 0.0508 … 0.0558 | 0.0632 | 0.0494 ± 0.0140 | 0.0212 … 0.0995 | 120 (4) | 0.0532, 0.0535, 0.0548, 0.0553 |
| lokyr-161 | 0.0542 | 0.0518 … 0.0557 | 0.0613 | 0.0495 ± 0.0128 | 0.0219 … 0.0932 | 120 (4) | 0.0530, 0.0547, 0.0543, 0.0548 |
| lokyr-180 | 0.0544 | 0.0488 … 0.0567 | 0.0657 | 0.0489 ± 0.0145 | 0.0194 … 0.0846 | 120 (4) | 0.0525, 0.0559, 0.0497, 0.0559 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |
| lokyr-140 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |
| lokyr-161 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |
| lokyr-180 | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 0.0000 | 0.0000 … 0.0000 | 0.9953 | 0.3221 ± 0.4662 | 0.0000 … 0.9984 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-140 | 0.0000 | 0.0000 … 0.0000 | 0.9953 | 0.3305 ± 0.4694 | 0.0000 … 0.9976 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-161 | 0.0000 | 0.0000 … 0.0000 | 0.9951 | 0.3304 ± 0.4692 | 0.0000 … 0.9985 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-180 | 0.0000 | 0.0000 … 0.0000 | 0.9965 | 0.3308 ± 0.4698 | 0.0000 … 0.9986 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 0.0594 | 0.0585 … 0.0633 | 0.0758 | 0.0573 ± 0.0146 | 0.0286 … 0.1008 | 120 (4) | 0.0600, 0.0639, 0.0595, 0.0585 |
| lokyr-140 | 0.0600 | 0.0585 … 0.0633 | 0.0793 | 0.0565 ± 0.0164 | 0.0280 … 0.0991 | 120 (4) | 0.0595, 0.0638, 0.0596, 0.0603 |
| lokyr-161 | 0.0600 | 0.0587 … 0.0621 | 0.0824 | 0.0573 ± 0.0159 | 0.0276 … 0.1006 | 120 (4) | 0.0610, 0.0590, 0.0600, 0.0599 |
| lokyr-180 | 0.0601 | 0.0585 … 0.0627 | 0.1018 | 0.0594 ± 0.0196 | 0.0283 … 0.1162 | 120 (4) | 0.0596, 0.0600, 0.0612, 0.0601 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-idle-lokyr-100` | 23:57:12 | 51 | done | 1.02 → 1.16 | netext 12 % |
| `c1-r1-idle-lokyr-140` | 23:58:05 | 51 | done | 1.07 → 1.26 | launchd 23 %, netext 23 %, Code Helper (Renderer) 19 % |
| `c1-r1-idle-lokyr-161` | 23:58:58 | 51 | done | 1.26 → 1.15 | Code Helper (Renderer) 44 %, WindowServer 16 %, MenuBarAgent 13 % |
| `c1-r1-idle-lokyr-180` | 23:59:51 | 51 | done | 1.14 → 1.37 | wdavdaemon_unprivileged 18 %, WindowServer 17 %, netext 10 % |
| `c2-r1-idle-lokyr-140` | 00:00:45 | 51 | done | 1.37 → 1.57 | wdavdaemon_unprivileged 59 %, netext 27 %, Code Helper (Renderer) 25 % |
| `c2-r1-idle-lokyr-161` | 00:01:38 | 51 | done | 1.61 → 1.69 | Code Helper (Renderer) 24 %, WindowServer 19 %, MenuBarAgent 16 % |
| `c2-r1-idle-lokyr-180` | 00:02:31 | 51 | done | 1.69 → 1.20 | MenuBarAgent 16 %, WindowServer 16 %, Code Helper (Renderer) 12 % |
| `c2-r1-idle-lokyr-100` | 00:03:24 | 51 | done | 1.18 → 1.26 | Code Helper (Renderer) 36 %, Code Helper (Renderer) 19 %, WindowServer 18 % |
| `c3-r1-idle-lokyr-161` | 00:04:17 | 51 | done | 1.26 → 1.30 | dasd 36 %, netext 20 %, WindowServer 19 % |
| `c3-r1-idle-lokyr-180` | 00:05:11 | 51 | done | 1.28 → 1.57 | wdavdaemon_enterprise 38 %, MenuBarAgent 14 %, Code Helper (Renderer) 12 % |
| `c3-r1-idle-lokyr-100` | 00:06:04 | 51 | done | 1.57 → 1.39 | MenuBarAgent 18 %, WindowServer 16 %, Code Helper (Renderer) 16 % |
| `c3-r1-idle-lokyr-140` | 00:06:57 | 51 | done | 1.28 → 1.03 | Code Helper (Renderer) 24 %, WindowServer 19 %, MenuBarAgent 16 % |
| `c4-r1-idle-lokyr-180` | 00:07:50 | 51 | done | 1.03 → 1.39 | Code Helper (Renderer) 23 %, WindowServer 20 %, BiomeAgent 18 % |
| `c4-r1-idle-lokyr-100` | 00:08:43 | 51 | done | 1.91 → 2.20 | Code Helper (Renderer) 24 %, WindowServer 21 %, MenuBarAgent 17 % |
| `c4-r1-idle-lokyr-140` | 00:09:37 | 51 | done | 2.20 → 1.24 |  |
| `c4-r1-idle-lokyr-161` | 00:10:30 | 51 | done | 1.54 → 1.56 | wdavdaemon_unprivileged 43 %, Code Helper (Renderer) 19 %, WindowServer 18 % |
