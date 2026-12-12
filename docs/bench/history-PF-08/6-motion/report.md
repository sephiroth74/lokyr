# ttybench session 6-motion

Measured from 2026-12-11 00:39 to 00:54 on Mac17,8 (Apple M5 Pro), macOS 27.2.1, the main display at 60 Hz. 32 runs: 32 done, 0 failed, 0 skipped.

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
| motion · Frames a second of the motion (frames/s), kind drag | 57.49 | 58.02 | +0.53 (+0.9 %) | -0.96 … +1.22 | within the noise |
| motion · Frames a second of the motion (frames/s), kind resize | 56.69 | 56.85 | +0.16 (+0.3 %) | -1.06 … +0.64 | within the noise |
| motion · Frames missed (frames), kind drag | 23.5 | 18.5 | -5 (-21.3 %) | -11.5 … +9 | within the noise |
| motion · Frames missed (frames), kind resize | 31 | 29.5 | -1.5 (-4.8 %) | -6 … +11 | within the noise |
| motion · The compositor's delay (ms), kind drag | 12.48 | 12.71 | +0.23 (+1.8 %) | -0.31 … +0.87 | within the noise |
| motion · The compositor's delay (ms), kind resize | 11.25 | 11.16 | -0.09 (-0.8 %) | -0.27 … +0.11 | within the noise |
| motion · Its CPU (%), kind drag | 3.76 | 3.72 | -0.04 (-1.0 %) | -0.78 … +0.39 | within the noise |
| motion · Its CPU (%), kind resize | 30.26 | 30.92 | +0.65 (+2.2 %) | -0.86 … +2.28 | within the noise |
| motion · WindowServer's CPU (%), kind drag | 34.73 | 34.52 | -0.21 (-0.6 %) | -8.14 … +4.00 | within the noise |
| motion · WindowServer's CPU (%), kind resize | 42.07 | 42.02 | -0.05 (-0.1 %) | -2.29 … +1.64 | within the noise |

## motion

### Frames a second of the motion (frames/s), kind drag

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 57.49 | 57.02 … 58.82 | 58.64 | 57.71 ± 0.79 | 57.02 … 58.82 | 4 (4) | 57.02, 57.66, 58.82, 57.33 |
| lokyr-140 | 57.54 | 57.12 … 58.61 | 58.48 | 57.70 ± 0.66 | 57.12 … 58.61 | 4 (4) | 57.33, 58.61, 57.12, 57.76 |
| lokyr-161 | 57.38 | 57.13 … 58.07 | 57.98 | 57.49 ± 0.41 | 57.13 … 58.07 | 4 (4) | 57.33, 57.13, 57.44, 58.07 |
| lokyr-180 | 58.02 | 57.12 … 58.39 | 58.39 | 57.89 ± 0.62 | 57.12 … 58.39 | 4 (4) | 58.39, 58.39, 57.12, 57.65 |

### Frames a second of the motion (frames/s), kind resize

`frames_per_s`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 56.69 | 56.69 … 57.22 | 57.14 | 56.83 ± 0.27 | 56.69 … 57.22 | 4 (4) | 56.69, 56.69, 57.22, 56.69 |
| lokyr-140 | 56.27 | 55.20 … 57.22 | 57.14 | 56.24 ± 0.90 | 55.20 … 57.22 | 4 (4) | 55.84, 55.20, 57.22, 56.69 |
| lokyr-161 | 56.32 | 55.20 … 56.80 | 56.80 | 56.16 ± 0.78 | 55.20 … 56.80 | 4 (4) | 56.80, 55.20, 56.80, 55.84 |
| lokyr-180 | 56.85 | 55.63 … 57.33 | 57.27 | 56.67 ± 0.73 | 55.63 … 57.33 | 4 (4) | 56.91, 56.79, 57.33, 55.63 |

### Frames missed (frames), kind drag

`missed_frames`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 23.5 | 11 … 28 | 27.5 | 21.5 ± 7.4 | 11 … 28 | 4 (4) | 28, 22, 11, 25 |
| lokyr-140 | 23 | 13 … 27 | 26.7 | 21.5 ± 6.2 | 13 … 27 | 4 (4) | 25, 13, 27, 21 |
| lokyr-161 | 24.5 | 18 … 27 | 26.7 | 23.5 ± 3.9 | 18 … 27 | 4 (4) | 25, 27, 24, 18 |
| lokyr-180 | 18.5 | 15 … 27 | 26.2 | 19.8 ± 5.9 | 15 … 27 | 4 (4) | 15, 15, 27, 22 |

### Frames missed (frames), kind resize

`missed_frames`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 31 | 26 … 31 | 31 | 29.8 ± 2.5 | 26 … 31 | 4 (4) | 31, 31, 26, 31 |
| lokyr-140 | 35 | 26 … 45 | 44.1 | 35.2 ± 8.4 | 26 … 45 | 4 (4) | 39, 45, 26, 31 |
| lokyr-161 | 34.5 | 30 … 45 | 44.1 | 36 ± 7.3 | 30 … 45 | 4 (4) | 30, 45, 30, 39 |
| lokyr-180 | 29.5 | 25 … 42 | 40.2 | 31.5 ± 7.3 | 25 … 42 | 4 (4) | 29, 30, 25, 42 |

### The compositor's delay (ms), kind drag

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 12.48 | 12.33 … 12.78 | 26.57 | 13.29 ± 3.61 | 4.31 … 31.00 | 2170 (4) | 12.33, 12.90, 12.35, 12.41 |
| lokyr-140 | 12.47 | 12.25 … 12.79 | 13.84 | 12.88 ± 2.59 | 4.25 … 29.49 | 2170 (4) | 12.41, 12.25, 12.28, 12.93 |
| lokyr-161 | 13.26 | 12.76 … 13.45 | 27.48 | 14.66 ± 4.78 | 4.96 … 30.68 | 2162 (4) | 13.23, 12.51, 13.29, 13.55 |
| lokyr-180 | 12.71 | 12.32 … 13.34 | 26.46 | 13.80 ± 4.06 | 4.72 … 30.51 | 2177 (4) | 12.34, 12.44, 12.32, 13.43 |

### The compositor's delay (ms), kind resize

`compositor_delay_ms`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 11.25 | 11.19 … 11.35 | 27.90 | 13.24 ± 5.48 | 4.47 … 29.45 | 2137 (4) | 11.22, 11.27, 11.35, 11.21 |
| lokyr-140 | 11.29 | 11.16 … 11.60 | 27.95 | 12.86 ± 5.00 | 5.41 … 30.11 | 2115 (4) | 11.70, 11.30, 11.13, 11.23 |
| lokyr-161 | 11.31 | 11.09 … 11.82 | 26.94 | 12.90 ± 4.91 | 5.13 … 29.65 | 2112 (4) | 11.19, 11.11, 12.12, 11.14 |
| lokyr-180 | 11.16 | 11.01 … 11.35 | 28.05 | 13.08 ± 5.39 | 4.39 … 30.27 | 2131 (4) | 11.38, 10.98, 11.18, 11.17 |

### Its CPU (%), kind drag

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 3.76 | 3.33 … 3.88 | 3.86 | 3.68 ± 0.24 | 3.33 … 3.88 | 4 (4) | 3.75, 3.33, 3.77, 3.88 |
| lokyr-140 | 3.79 | 3.50 … 3.91 | 3.90 | 3.75 ± 0.18 | 3.50 … 3.91 | 4 (4) | 3.80, 3.91, 3.78, 3.50 |
| lokyr-161 | 3.07 | 2.97 … 3.70 | 3.61 | 3.20 ± 0.33 | 2.97 … 3.70 | 4 (4) | 3.04, 3.70, 3.10, 2.97 |
| lokyr-180 | 3.72 | 2.98 … 3.93 | 3.90 | 3.59 ± 0.42 | 2.98 … 3.93 | 4 (4) | 3.71, 3.74, 3.93, 2.98 |

### Its CPU (%), kind resize

`terminal_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 30.26 | 29.28 … 31.12 | 31.11 | 30.23 ± 1.00 | 29.28 … 31.12 | 4 (4) | 29.46, 31.07, 31.12, 29.28 |
| lokyr-140 | 31.20 | 30.38 … 31.80 | 31.73 | 31.14 ± 0.60 | 30.38 … 31.80 | 4 (4) | 31.36, 30.38, 31.80, 31.04 |
| lokyr-161 | 30.69 | 27.69 … 31.46 | 31.40 | 30.14 ± 1.69 | 27.69 … 31.46 | 4 (4) | 31.46, 30.35, 27.69, 31.04 |
| lokyr-180 | 30.92 | 29.87 … 32.06 | 31.94 | 30.94 ± 0.93 | 29.87 … 32.06 | 4 (4) | 32.06, 31.25, 30.59, 29.87 |

### WindowServer's CPU (%), kind drag

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind drag, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 34.73 | 30.52 … 35.00 | 34.97 | 33.74 ± 2.16 | 30.52 … 35.00 | 4 (4) | 35.00, 30.52, 34.77, 34.68 |
| lokyr-140 | 34.36 | 32.24 … 35.64 | 35.46 | 34.15 ± 1.41 | 32.24 … 35.64 | 4 (4) | 34.25, 35.64, 34.47, 32.24 |
| lokyr-161 | 28.62 | 25.96 … 34.47 | 33.61 | 29.42 ± 3.60 | 25.96 … 34.47 | 4 (4) | 28.51, 34.47, 28.73, 25.96 |
| lokyr-180 | 34.52 | 26.59 … 35.53 | 35.40 | 32.79 ± 4.16 | 26.59 … 35.53 | 4 (4) | 34.37, 34.67, 35.53, 26.59 |

### WindowServer's CPU (%), kind resize

`window_server_cpu_percent`. Conditions: amplitude 200.0, awake true, kind resize, rate 120.0, refresh_hz 60.0, rounds 1, seconds 10.0.

| Terminal | Median | 95 % interval of the median | p95 | Mean ± sd | Min … max | Samples (runs) | Each cycle's median |
|---|---|---|---|---|---|---|---|
| lokyr-100 | 42.07 | 40.86 … 43.95 | 43.79 | 42.24 ± 1.43 | 40.86 … 43.95 | 4 (4) | 41.27, 42.87, 43.95, 40.86 |
| lokyr-140 | 41.39 | 40.11 … 42.98 | 42.84 | 41.47 ± 1.29 | 40.11 … 42.98 | 4 (4) | 40.11, 40.75, 42.98, 42.03 |
| lokyr-161 | 41.71 | 38.60 … 42.67 | 42.56 | 41.17 ± 1.78 | 38.60 … 42.67 | 4 (4) | 42.67, 41.49, 38.60, 41.93 |
| lokyr-180 | 42.02 | 40.75 … 42.86 | 42.81 | 41.91 ± 0.97 | 40.75 … 42.86 | 4 (4) | 42.55, 42.86, 41.48, 40.75 |

## Runs

Each run's end, the load average of a minute as it started and as it ended, and the busiest processes as it ended, of their share of a core over about the last minute: a run beside another program's work, as a scan of the files, may measure otherwise.

| Run | Started | Seconds | | Load | Busiest as it ended |
|---|---|---|---|---|---|
| `c1-r1-motion-lokyr-100` | 00:39:55 | 27 | done | 1.84 → 1.73 | wdavdaemon_enterprise 56 %, netext 30 %, wdavdaemon 11 % |
| `c1-r1-motion-lokyr-140` | 00:40:25 | 25 | done | 1.68 → 1.76 | mds_stores 95 %, wdavdaemon_enterprise 50 %, mds 17 % |
| `c1-r1-motion-lokyr-161` | 00:40:52 | 25 | done | 1.76 → 1.56 | wdavdaemon_enterprise 42 %, Code Helper 13 % |
| `c1-r1-motion-lokyr-180` | 00:41:19 | 25 | done | 1.56 → 2.88 | wdavdaemon_enterprise 56 %, netext 11 % |
| `c1-r2-motion-lokyr-100` | 00:41:46 | 25 | done | 2.73 → 2.89 | wdavdaemon_enterprise 52 %, netext 31 %, backgroundtaskmanagementd 12 % |
| `c1-r2-motion-lokyr-140` | 00:42:13 | 25 | done | 2.89 → 2.75 | wdavdaemon_enterprise 67 %, wdavdaemon 11 % |
| `c1-r2-motion-lokyr-161` | 00:42:41 | 26 | done | 2.53 → 2.29 | wdavdaemon_enterprise 93 %, wdavdaemon 11 % |
| `c1-r2-motion-lokyr-180` | 00:43:08 | 26 | done | 2.29 → 3.21 | wdavdaemon_enterprise 94 %, netext 17 %, wdavdaemon 11 % |
| `c2-r1-motion-lokyr-140` | 00:43:36 | 25 | done | 3.04 → 2.90 | mds_stores 86 %, wdavdaemon_enterprise 54 %, mds 39 % |
| `c2-r1-motion-lokyr-161` | 00:44:03 | 25 | done | 2.90 → 6.60 | mds_stores 92 %, wdavdaemon_enterprise 50 %, mds 41 % |
| `c2-r1-motion-lokyr-180` | 00:44:30 | 25 | done | 6.23 → 4.65 | wdavdaemon_enterprise 55 %, wdavdaemon 11 % |
| `c2-r1-motion-lokyr-100` | 00:44:57 | 25 | done | 4.65 → 3.87 | wdavdaemon_enterprise 45 % |
| `c2-r2-motion-lokyr-140` | 00:45:24 | 25 | done | 3.87 → 3.84 | wdavdaemon_enterprise 67 %, wdavdaemon 10 % |
| `c2-r2-motion-lokyr-161` | 00:45:52 | 26 | done | 3.53 → 3.20 | wdavdaemon_enterprise 59 % |
| `c2-r2-motion-lokyr-180` | 00:46:19 | 26 | done | 3.20 → 2.83 | wdavdaemon_enterprise 98 %, wdavdaemon 12 % |
| `c2-r2-motion-lokyr-100` | 00:46:47 | 25 | done | 2.83 → 2.33 | wdavdaemon_enterprise 105 %, Python 40 %, epsext 25 % |
| `c3-r1-motion-lokyr-161` | 00:47:15 | 25 | done | 2.33 → 3.20 | wdavdaemon_enterprise 44 % |
| `c3-r1-motion-lokyr-180` | 00:47:42 | 25 | done | 3.02 → 2.99 | mds_stores 117 %, wdavdaemon_enterprise 50 %, mds 47 % |
| `c3-r1-motion-lokyr-100` | 00:48:09 | 25 | done | 2.99 → 2.71 | mds_stores 89 %, wdavdaemon_enterprise 56 %, mds 40 % |
| `c3-r1-motion-lokyr-140` | 00:48:36 | 25 | done | 2.57 → 3.23 | wdavdaemon_enterprise 80 %, wdavdaemon 11 % |
| `c3-r2-motion-lokyr-161` | 00:49:03 | 25 | done | 3.23 → 2.67 | wdavdaemon_enterprise 71 %, wdavdaemon 11 % |
| `c3-r2-motion-lokyr-180` | 00:49:31 | 26 | done | 2.54 → 2.89 | wdavdaemon_enterprise 79 %, wdavdaemon 10 % |
| `c3-r2-motion-lokyr-100` | 00:49:58 | 26 | done | 2.89 → 2.93 | wdavdaemon_enterprise 82 % |
| `c3-r2-motion-lokyr-140` | 00:50:26 | 25 | done | 2.78 → 2.57 | wdavdaemon_enterprise 63 % |
| `c4-r1-motion-lokyr-180` | 00:50:53 | 27 | done | 2.57 → 2.71 | duetexpertd 96 %, wdavdaemon_enterprise 51 %, siriknowledged 26 % |
| `c4-r1-motion-lokyr-100` | 00:51:22 | 26 | done | 2.81 → 2.93 | wdavdaemon_enterprise 43 % |
| `c4-r1-motion-lokyr-140` | 00:51:51 | 25 | done | 2.93 → 2.87 | mds_stores 139 %, wdavdaemon_enterprise 64 %, Google Chrome Helper (Aperitif Renderer) 62 % |
| `c4-r1-motion-lokyr-161` | 00:52:18 | 25 | done | 2.88 → 2.90 | wdavdaemon_enterprise 60 %, Code Helper 15 %, wdavdaemon 10 % |
| `c4-r2-motion-lokyr-180` | 00:52:45 | 25 | done | 2.90 → 3.01 | wdavdaemon_enterprise 45 % |
| `c4-r2-motion-lokyr-100` | 00:53:12 | 25 | done | 2.77 → 3.43 | mds_stores 120 %, wdavdaemon_enterprise 54 %, mds 48 % |
| `c4-r2-motion-lokyr-140` | 00:53:40 | 26 | done | 3.43 → 3.50 | mds_stores 133 %, wdavdaemon_enterprise 72 %, mds 53 % |
| `c4-r2-motion-lokyr-161` | 00:54:08 | 25 | done | 3.38 → 3.38 | wdavdaemon_enterprise 69 %, wdavdaemon 12 % |
