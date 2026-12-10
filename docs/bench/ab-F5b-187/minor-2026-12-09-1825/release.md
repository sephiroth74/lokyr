# A minor's measures

From 2026-12-09 18:25 to 18:34: 10 minutes of steps, within a minor's aim of 60.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.0 | 2 held, 0 past | all ended well |
| ab/2-idle | what runs at rest: timers, watches, threads, plugins | 2 of 4, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 3.5 | 2 held, 0 past | all ended well |

The quick check told these, which stop nothing:

- worse beyond the noise: memory footprint_mib, 59.8 MiB then 60.4 MiB
- worse beyond the noise (within its release measure's tolerance): memory footprint_without_gpu_mib, 30.7 MiB then 31.3 MiB
- worse beyond the noise: memory peak_mib, 226 MiB then 227 MiB
- worse beyond the noise: throughput written_mib_s, 307 MiB/s then 304 MiB/s
- worse beyond the noise (within its release measure's tolerance): throughput quiet_mib_s, 306 MiB/s then 303 MiB/s
