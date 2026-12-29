# ttybench session scenario-background-image-2026-12-24-1116

Measured from 2026-12-24 11:16 to 12:14 on Mac17,8 (Apple M5 Pro), macOS 27.3.1, the main display at 60 Hz. 40 runs: 40 done, 0 failed, 0 skipped; 9 run again, disturbed by another process.

| Terminal | Version |
|---|---|
| lokyr-b-background-image-off | 1.9.1 (202612240854) |
| lokyr-b-background-image-on | 1.9.1 (202612240854) |

## Budgets

7 held, 0 not held.

| Budget | Of | Value | Limit | |
|---|---|---|---|---|
| idle · Interrupt wakeups a second, its mean | lokyr-b-background-image-off | 0.3310 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b-background-image-on | 0.4220 /s | ≤ 0.5 /s | ✔ held |
| idle · Interrupt wakeups a second, its mean | lokyr-b-background-image-on against lokyr-b-background-image-off | +0.0910 /s (+27.5 %), 95 % -0.0416 … +0.2235 | ≤ +0.1 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b-background-image-off | 0 /s | ≤ 0 /s | ✔ held |
| idle · Package idle wakeups a second, its mean | lokyr-b-background-image-on | 0 /s | ≤ 0 /s | ✔ held |
| startup · From the launch to its window, its median | lokyr-b-background-image-on against lokyr-b-background-image-off | +5.5 ms (+1.9 %), 95 % -2.2 … +16.7 | ≤ +5 % | ✔ held |
| scroll · A frame's time on the CPU, its median | lokyr-b-background-image-on against lokyr-b-background-image-off | +0.02 ms (+0.7 %), 95 % -0.08 … +0.05 | ≤ +5 % | ✔ held |

## A/B: lokyr-b-background-image-on against lokyr-b-background-image-off

Each metric's median of A, lokyr-b-background-image-off, and of B, lokyr-b-background-image-on, or the statistic that the metric names, as the style chooses; the change, B's less A's, and its 95 % bootstrap interval, of the runs resampled, then their samples, as a run moves as a whole of the machine's state: a change whose interval holds 0 is within the noise, and a copy of fewer than two runs tells too few.

| Metric | A | B | Change | 95 % interval | |
|---|---|---|---|---|---|
| startup · From the launch to its window (ms) | 285.5 | 291.0 | +5.5 (+1.9 %) | -2.2 … +16.7 | within the noise |
| startup · From the launch to running the payload (ms) | 676.2 | 707.4 | +31.2 (+4.6 %) | -13.8 … +102.9 | within the noise |
| startup · From the launch to the floor app's window (ms) | 262.0 | 255.5 | -6.4 (-2.5 %) | -15.3 … +11.7 | within the noise |
| startup · Its window after the floor app's (ms) | 24.42 | 39.74 | +15.32 (+62.7 %) | -8.78 … +28.06 | within the noise |
| idle · Its CPU (%) | 0.0562 | 0.0567 | +0.0006 (+1.0 %) | -0.0011 … +0.0034 | within the noise |
| idle · Package idle wakeups a second (/s), its mean | 0 | 0 | +0 | +0 … +0 | within the noise |
| idle · Interrupt wakeups a second (/s), its mean | 0.3310 | 0.4220 | +0.0910 (+27.5 %) | -0.0416 … +0.2235 | within the noise |
| idle · The power that the kernel bills it (mW) | 0.0614 | 0.0638 | +0.0024 (+3.9 %) | -0.0025 … +0.0075 | within the noise |
| memory · Its memory's footprint (MiB) | 60.98 | 85.21 | +24.23 (+39.7 %) | +23.57 … +24.99 | **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | 31.84 | 34.56 | +2.72 (+8.5 %) | +2.05 … +3.48 | **worse** |
| memory · Its memory's peak footprint (MiB) | 223.0 | 311.4 | +88.5 (+39.7 %) | +87.8 … +89.2 | **worse** |
| scroll · Frames a second that moved the text (frames/s) | 20 | 20 | +0 (+0.0 %) | +0 … +0 | within the noise |
| scroll · The gap between two frames (ms) | 49.55 | 49.29 | -0.26 (-0.5 %) | -1.63 … +0.98 | within the noise |
| scroll · A frame's time on the CPU (ms) | 2.33 | 2.34 | +0.02 (+0.7 %) | -0.08 … +0.05 | within the noise |
| gpu · Its GPU time a second (ms/s) | 19.25 | 23.76 | +4.50 (+23.4 %) | +4.29 … +4.74 | **worse** |
| gpu · WindowServer's GPU time a second (ms/s) | 19.19 | 21.24 | +2.05 (+10.7 %) | +1.36 … +2.68 | **worse** |

## startup

### From the launch to its window (ms)

`window_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 285.5 | 275.3 … 290.3 | 298.3 | 284.3 ± 10.9 | 260.9 … 302.5 | 24 (4) | 283.6, 284.6, 287.7, 282.6 |
| lokyr-b-background-image-on | 291.0 | 286.1 … 298.4 | 303.8 | 291.7 ± 8.2 | 276.1 … 305.9 | 24 (4) | 289.4, 289.9, 295.1, 290.0 |

### From the launch to running the payload (ms)

`ready_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 676.2 | 664.3 … 727.8 | 858.6 | 700.7 ± 63.4 | 650.9 … 871.1 | 24 (4) | 664.6, 675.7, 679.4, 737.9 |
| lokyr-b-background-image-on | 707.4 | 679.2 … 778.1 | 878.9 | 737.8 ± 78.8 | 658.5 … 981.8 | 24 (4) | 735.8, 685.1, 730.0, 763.5 |

### From the launch to the floor app's window (ms)

`floor_window_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 262.0 | 251.7 … 267.1 | 280.5 | 256.8 ± 20.1 | 209.9 … 294.8 | 24 (4) | 262.9, 264.3, 266.8, 254.7 |
| lokyr-b-background-image-on | 255.5 | 249.5 … 269.1 | 278.4 | 254.7 ± 18.0 | 214.9 … 280.3 | 24 (4) | 267.1, 252.4, 251.7, 259.7 |

### Its window after the floor app's (ms)

`window_gap_ms`. Conditions: cols 120, pause_s 2.0, rounds 6, rows 40, season 0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 24.42 | 16.14 … 39.61 | 63.49 | 27.51 ± 22.01 | -10.77 … 65.84 | 24 (4) | 23.19, 19.68, 21.74, 30.84 |
| lokyr-b-background-image-on | 39.74 | 21.00 … 48.45 | 66.54 | 37.01 ± 18.17 | 4.69 … 67.85 | 24 (4) | 21.00, 39.15, 44.31, 40.67 |

## idle

### Its CPU (%)

`cpu_percent`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 0.0562 | 0.0539 … 0.0572 | 0.0727 | 0.0522 ± 0.0143 | 0.0214 … 0.0927 | 120 (4) | 0.0561, 0.0548, 0.0568, 0.0551 |
| lokyr-b-background-image-on | 0.0567 | 0.0554 … 0.0582 | 0.0877 | 0.0581 ± 0.0251 | 0.0243 … 0.1833 | 120 (4) | 0.0571, 0.0561, 0.0568, 0.0569 |

### Package idle wakeups a second (/s)

`package_idle_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |
| lokyr-b-background-image-on | 0 | 0 … 0 | 0 | 0 ± 0 | 0 … 0 | 120 (4) | 0, 0, 0, 0 |

### Interrupt wakeups a second (/s)

`interrupt_wakeups_per_s`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 0.0000 | 0.0000 … 0.0000 | 0.9951 | 0.3310 ± 0.4700 | 0.0000 … 0.9981 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |
| lokyr-b-background-image-on | 0.0000 | 0.0000 … 0.0000 | 0.9973 | 0.4220 ± 0.5852 | 0.0000 … 2.9852 | 120 (4) | 0.0000, 0.0000, 0.0000, 0.0000 |

### The power that the kernel bills it (mW)

`power_mw`. Conditions: duration_s 30.0, interval_s 1.0, rounds 1, settle_s 20.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 0.0614 | 0.0585 … 0.0643 | 0.0847 | 0.0593 ± 0.0181 | 0.0250 … 0.1468 | 120 (4) | 0.0616, 0.0585, 0.0640, 0.0603 |
| lokyr-b-background-image-on | 0.0638 | 0.0598 … 0.0681 | 0.1017 | 0.0690 ± 0.0399 | 0.0278 … 0.2856 | 120 (4) | 0.0682, 0.0647, 0.0616, 0.0604 |

## memory

### Its memory's footprint (MiB)

`footprint_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 60.98 | 60.91 … 61.02 | 61.02 | 60.97 ± 0.05 | 60.91 … 61.02 | 4 (4) | 60.95, 60.91, 61.00, 61.02 |
| lokyr-b-background-image-on | 85.21 | 84.55 … 85.97 | 85.91 | 85.24 ± 0.65 | 84.55 … 85.97 | 4 (4) | 85.58, 84.55, 85.97, 84.85 |

### Its memory's footprint without the GPU's (MiB)

`footprint_without_gpu_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 31.84 | 31.77 … 31.88 | 31.87 | 31.83 ± 0.05 | 31.77 … 31.88 | 4 (4) | 31.81, 31.77, 31.86, 31.88 |
| lokyr-b-background-image-on | 34.56 | 33.89 … 35.31 | 35.26 | 34.58 ± 0.65 | 33.89 … 35.31 | 4 (4) | 34.92, 33.89, 35.31, 34.19 |

### Its memory's peak footprint (MiB)

`peak_mib`. Conditions: rounds 1, settle_s 17.0, workload rest.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 223.0 | 222.9 … 223.0 | 223.0 | 223.0 ± 0.0 | 222.9 … 223.0 | 4 (4) | 222.9, 222.9, 223.0, 223.0 |
| lokyr-b-background-image-on | 311.4 | 310.7 … 312.2 | 312.1 | 311.4 ± 0.7 | 310.7 … 312.2 | 4 (4) | 311.7, 310.7, 312.2, 311.1 |

## scroll

### Frames a second that moved the text (frames/s)

`frames_per_s`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |
| lokyr-b-background-image-on | 20 | 20 … 20 | 20 | 20 ± 0 | 20 … 20 | 4 (4) | 20, 20, 20, 20 |

### The gap between two frames (ms)

`frame_gap_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 49.55 | 48.85 … 50.58 | 62.41 | 49.95 ± 8.07 | 20.41 … 69.95 | 796 (4) | 49.63, 48.89, 50.24, 49.82 |
| lokyr-b-background-image-on | 49.29 | 48.42 … 50.22 | 63.37 | 49.96 ± 8.60 | 29.63 … 77.42 | 796 (4) | 48.58, 49.83, 50.11, 48.89 |

### A frame's time on the CPU (ms)

`frame_cpu_ms`. Conditions: awake true, by lines, rate 20.0, refresh_hz 60.0, rounds 1, seconds 10.0, source window, text plain.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 2.33 | 2.31 … 2.42 | 2.41 | 2.35 ± 0.05 | 2.31 … 2.42 | 4 (4) | 2.42, 2.31, 2.34, 2.31 |
| lokyr-b-background-image-on | 2.34 | 2.34 … 2.37 | 2.37 | 2.35 ± 0.02 | 2.34 … 2.37 | 4 (4) | 2.34, 2.37, 2.34, 2.35 |

## gpu

### Its GPU time a second (ms/s)

`terminal_gpu_ms_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 19.25 | 19.06 … 19.40 | 19.38 | 19.24 ± 0.14 | 19.06 … 19.40 | 4 (4) | 19.28, 19.06, 19.23, 19.40 |
| lokyr-b-background-image-on | 23.76 | 23.62 … 23.89 | 23.89 | 23.76 ± 0.14 | 23.62 … 23.89 | 4 (4) | 23.65, 23.89, 23.87, 23.62 |

### WindowServer's GPU time a second (ms/s)

`window_server_gpu_ms_per_s`. Conditions: awake true, by lines, refresh_hz 60.0, rounds 1, seconds 10.0, workload scroll.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-b-background-image-off | 19.19 | 18.74 … 19.38 | 19.36 | 19.12 ± 0.29 | 18.74 … 19.38 | 4 (4) | 18.74, 19.30, 19.38, 19.08 |
| lokyr-b-background-image-on | 21.24 | 20.55 … 21.70 | 21.63 | 21.18 ± 0.48 | 20.55 … 21.70 | 4 (4) | 21.22, 20.55, 21.26, 21.70 |

## Runs

Each run's end, in the order they ran: how long it waited for a quiet Mac before it started, past its first look, the load average of a minute as it started and as it ended, the busiest processes as it ended, of their share of a core over about the last minute, and the processes outside the measure that took the machine during it, which disturbed it. A disturbed run runs again, its records left out; one kept disturbed ran again as many times as it may. A process that the session tolerates is told too, followed by `tolerated`, and disturbs no run.

| Run | Started | Seconds | | Waited | Load | Busiest as it ended | Disturbed by |
|---|---|---|---|---|---|---|---|
| `c1-r1-startup-lokyr-b-background-image-off` | 11:16:55 | 30 | disturbed, run again | 0 s | 2.42 → 2.35 | DisplaysExt 18 % | a security agent 41 % for 8 s, duetexpertd 68 % for 6 s, BackgroundShortcutRunner 62 % for 6 s |
| `c1-r1-startup-lokyr-b-background-image-off` | 11:17:55 | 30 | done | 21 s | 2.03 → 2.17 | Code Helper 14 %, telemetryd_v2 10 % |  |
| `c1-r1-startup-lokyr-b-background-image-on` | 11:18:54 | 30 | done | 21 s | 2.08 → 1.77 | telemetryd_v2 11 % |  |
| `c1-r2-idle-lokyr-b-background-image-off` | 11:19:53 | 51 | done | 21 s | 1.60 → 1.25 |  |  |
| `c1-r2-idle-lokyr-b-background-image-on` | 11:21:45 | 51 | done | 53 s | 1.41 → 1.54 |  |  |
| `c1-r3-memory-lokyr-b-background-image-off` | 11:23:06 | 18 | done | 21 s | 1.46 → 1.43 | BiomeAgent 18 %, WindowServer 17 %, a security agent 13 % |  |
| `c1-r3-memory-lokyr-b-background-image-on` | 11:23:53 | 18 | done | 21 s | 1.33 → 1.23 | BiomeAgent 20 %, a security agent 19 %, WindowServer 18 % |  |
| `c1-r4-scroll-lokyr-b-background-image-off` | 11:24:40 | 15 | done | 21 s | 1.06 → 1.05 | WindowServer 25 %, coreaudiod 15 %, a security agent 11 % |  |
| `c1-r4-scroll-lokyr-b-background-image-on` | 11:25:24 | 14 | done | 21 s | 2.28 → 2.07 | BiomeAgent 28 %, WindowServer 28 %, a security agent 15 % |  |
| `c1-r5-gpu-lokyr-b-background-image-off` | 11:26:08 | 14 | disturbed, run again | 21 s | 1.75 → 2.17 | WindowServer 26 %, Code Helper (Renderer) 12 %, a security agent 12 % | Google Chrome Helper (Aperitif Renderer) 50 % for 4 s |
| `c1-r5-gpu-lokyr-b-background-image-off` | 11:27:02 | 14 | done | 32 s | 1.62 → 1.61 | Code Helper (Renderer) 44 %, WindowServer 27 %, BiomeAgent 17 % |  |
| `c1-r5-gpu-lokyr-b-background-image-on` | 11:28:07 | 14 | done | 43 s | 1.56 → 1.42 | Code Helper (Renderer) 87 %, WindowServer 29 %, BiomeAgent 14 % |  |
| `c2-r1-startup-lokyr-b-background-image-on` | 11:28:50 | 30 | done | 21 s | 1.55 → 2.92 | telemetryd_v2 12 % |  |
| `c2-r1-startup-lokyr-b-background-image-off` | 11:29:28 | 30 | done | 0 s | 2.77 → 4.31 | telemetryd_v2 13 % |  |
| `c2-r2-idle-lokyr-b-background-image-on` | 11:30:38 | 51 | disturbed, run again | 32 s | 2.73 → 1.74 |  | Google Chrome Helper (Aperitif Renderer) 53 % for 4 s |
| `c2-r2-idle-lokyr-b-background-image-on` | 11:31:58 | 51 | done | 21 s | 1.50 → 1.35 | WindowServer 20 %, a security agent 16 %, BiomeAgent 15 % |  |
| `c2-r2-idle-lokyr-b-background-image-off` | 11:33:40 | 51 | disturbed, run again | 43 s | 1.30 → 1.37 | a security agent 101 %, Code Helper (Renderer) 51 %, a security agent 25 % | BackgroundShortcutRunner 63 % for 6 s, duetexpertd 68 % for 6 s, a security agent 36 % for 4 s |
| `c2-r2-idle-lokyr-b-background-image-off` | 11:35:00 | 51 | done | 21 s | 1.35 → 1.31 |  |  |
| `c2-r3-memory-lokyr-b-background-image-on` | 11:36:31 | 18 | done | 32 s | 1.45 → 1.54 | WindowServer 14 %, Code Helper (Renderer) 11 %, logioptionsplus_agent 10 % |  |
| `c2-r3-memory-lokyr-b-background-image-off` | 11:37:19 | 18 | done | 21 s | 1.25 → 1.32 | WindowServer 18 %, BiomeAgent 16 %, a security agent 11 % |  |
| `c2-r4-scroll-lokyr-b-background-image-on` | 11:38:06 | 14 | done | 21 s | 1.85 → 1.65 | WindowServer 18 % |  |
| `c2-r4-scroll-lokyr-b-background-image-off` | 11:38:49 | 14 | done | 21 s | 1.57 → 1.30 | Code Helper (Renderer) 45 %, WindowServer 29 %, a security agent 12 % |  |
| `c2-r5-gpu-lokyr-b-background-image-on` | 11:45:06 | 15 | disturbed, run again | 5 min 54 s | 2.00 → 1.86 | WindowServer 14 % | duetexpertd 73 % for 6 s |
| `c2-r5-gpu-lokyr-b-background-image-on` | 11:46:11 | 14 | done | 43 s | 1.76 → 1.66 | WindowServer 28 %, a security agent 16 %, BiomeAgent 16 % |  |
| `c2-r5-gpu-lokyr-b-background-image-off` | 11:47:05 | 14 | done | 32 s | 1.46 → 4.01 | WindowServer 28 %, BiomeAgent 19 %, a security agent 19 % |  |
| `c3-r1-startup-lokyr-b-background-image-off` | 11:48:10 | 30 | done | 43 s | 2.53 → 2.36 |  |  |
| `c3-r1-startup-lokyr-b-background-image-on` | 11:48:48 | 30 | done | 0 s | 2.41 → 1.66 | jetbrains-toolbox 23 % |  |
| `c3-r2-idle-lokyr-b-background-image-off` | 11:49:47 | 51 | done | 21 s | 1.50 → 1.43 | DisplaysExt 17 %, WindowServer 15 % |  |
| `c3-r2-idle-lokyr-b-background-image-on` | 11:51:07 | 51 | done | 21 s | 1.65 → 1.24 | WindowServer 20 %, a security agent 17 %, Code Helper (Renderer) 12 % |  |
| `c3-r3-memory-lokyr-b-background-image-off` | 11:53:11 | 18 | disturbed, run again | 1 min 4 s | 1.36 → 2.48 | Code Helper (Renderer) 28 %, BiomeAgent 18 %, a security agent 17 % | duetexpertd 66 % for 6 s |
| `c3-r3-memory-lokyr-b-background-image-off` | 11:53:58 | 18 | done | 21 s | 2.26 → 1.90 | Code Helper (Renderer) 80 %, WindowServer 17 %, a security agent 11 % |  |
| `c3-r3-memory-lokyr-b-background-image-on` | 11:54:56 | 18 | done | 32 s | 1.63 → 1.65 |  |  |
| `c3-r4-scroll-lokyr-b-background-image-off` | 11:56:26 | 15 | done | 1 min 4 s | 1.58 → 1.57 | WindowServer 31 %, a security agent 18 %, coreaudiod 15 % |  |
| `c3-r4-scroll-lokyr-b-background-image-on` | 11:57:09 | 14 | done | 21 s | 1.27 → 1.19 | WindowServer 26 %, BiomeAgent 26 %, a security agent 20 % |  |
| `c3-r5-gpu-lokyr-b-background-image-off` | 11:57:53 | 14 | done | 21 s | 1.19 → 5.39 | WindowServer 16 % |  |
| `c3-r5-gpu-lokyr-b-background-image-on` | 11:59:19 | 15 | done | 1 min 4 s | 2.48 → 2.24 | WindowServer 30 %, a security agent 17 %, BiomeAgent 16 % |  |
| `c4-r1-startup-lokyr-b-background-image-on` | 12:00:56 | 30 | disturbed, run again | 1 min 15 s | 1.65 → 3.26 | DisplaysExt 26 %, telemetryd_v2 11 % | duetexpertd 68 % for 6 s |
| `c4-r1-startup-lokyr-b-background-image-on` | 12:01:35 | 31 | done | 0 s | 2.91 → 2.26 |  |  |
| `c4-r1-startup-lokyr-b-background-image-off` | 12:03:06 | 30 | done | 54 s | 1.63 → 1.59 | telemetryd_v2 11 % |  |
| `c4-r2-idle-lokyr-b-background-image-on` | 12:04:06 | 51 | done | 21 s | 1.17 → 1.29 | a security agent 106 %, Code Helper (Renderer) 100 %, WindowServer 23 % |  |
| `c4-r2-idle-lokyr-b-background-image-off` | 12:06:20 | 51 | done | 1 min 15 s | 0.97 → 1.18 | launchd 31 %, WindowServer 21 %, BiomeAgent 16 % |  |
| `c4-r3-memory-lokyr-b-background-image-on` | 12:07:40 | 18 | done | 21 s | 1.38 → 1.43 | DisplaysExt 17 %, WindowServer 14 %, a security agent 13 % |  |
| `c4-r3-memory-lokyr-b-background-image-off` | 12:08:49 | 18 | disturbed, run again | 43 s | 1.25 → 1.67 |  | duetexpertd 69 % for 6 s |
| `c4-r3-memory-lokyr-b-background-image-off` | 12:10:08 | 18 | disturbed, run again | 54 s | 1.74 → 1.80 | WindowServer 13 %, Code Helper (Renderer) 11 % | Google Chrome Helper (Aperitif Renderer) 45 % for 4 s |
| `c4-r3-memory-lokyr-b-background-image-off` | 12:10:55 | 18 | done | 21 s | 1.59 → 2.53 | a security agent 18 %, WindowServer 18 %, BiomeAgent 17 % |  |
| `c4-r4-scroll-lokyr-b-background-image-on` | 12:11:43 | 15 | done | 21 s | 1.86 → 1.52 | Code Helper (Renderer) 40 %, WindowServer 24 %, Code Helper (Renderer) 11 % |  |
| `c4-r4-scroll-lokyr-b-background-image-off` | 12:12:37 | 15 | done | 32 s | 1.48 → 2.35 | Code Helper (Renderer) 82 %, WindowServer 27 %, a security agent 16 % |  |
| `c4-r5-gpu-lokyr-b-background-image-on` | 12:13:21 | 14 | done | 21 s | 2.00 → 1.71 | WindowServer 30 %, BiomeAgent 17 %, a security agent 14 % |  |
| `c4-r5-gpu-lokyr-b-background-image-off` | 12:14:04 | 14 | done | 21 s | 1.45 → 1.34 | WindowServer 26 %, BiomeAgent 16 % |  |
