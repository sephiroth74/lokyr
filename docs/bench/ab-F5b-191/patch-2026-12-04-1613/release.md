# A patch's measures

From 2026-12-04 16:13 to 16:38: 25 minutes of steps, within a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.0 | 2 held, 0 past | all ended well |
| ab/2-idle | what runs at rest: timers, watches, threads, plugins | 3 of 4, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 5.3 | 2 held, 0 past | all ended well |
| ab/3-latency | the keys, the input and a key's frame | 4 of 8, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 3.5 | 2 held, 0 past | all ended well |
| ab/4-output | the VT core and the session's output | 2 of 4, stopped: every budget was decided, 0 intervals wholly within their limits and 2 wholly past one | 1.6 | 0 held, 1 past | all ended well |
| ab/5-scroll | the renderer and a frame's work | 4 of 4 | 8.9 | none | all ended well |

The quick check told these, which stop nothing:

- worse beyond the noise: throughput written_mib_s, 292 MiB/s then 289 MiB/s
- worse beyond the noise (within its release measure's tolerance): throughput quiet_mib_s, 291 MiB/s then 289 MiB/s
