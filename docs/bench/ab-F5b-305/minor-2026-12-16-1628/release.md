# A minor's measures

From 2026-12-16 16:28 to 16:56: 28 minutes of steps, within a minor's aim of 60.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.1 | 2 held, 0 past | all ended well |
| ab/1-start | the start, the bundle and the dependencies; the memory | 4 of 4 | 13.3 | 1 held, 0 past | all ended well |
| ab/2-idle | what runs at rest: timers, watches, threads, plugins | 2 of 4, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 3.6 | 2 held, 0 past | all ended well |
| ab/3-latency | the keys, the input and a key's frame | 4 of 8, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 3.5 | 2 held, 0 past | all ended well |
| ab/4-output | the VT core and the session's output | 2 of 4, stopped: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one | 1.5 | 1 held, 0 past | all ended well |

The quick check told these, which stop nothing:

- worse beyond the noise: memory footprint_mib, 59.9 MiB then 60.1 MiB
- worse beyond the noise (within its release measure's tolerance): memory footprint_without_gpu_mib, 30.7 MiB then 31 MiB
- worse beyond the noise: memory peak_mib, 222 MiB then 222 MiB
- worse beyond the noise: throughput written_mib_s, 237 MiB/s then 226 MiB/s
- worse beyond the noise (within its release measure's tolerance): throughput quiet_mib_s, 236 MiB/s then 225 MiB/s
