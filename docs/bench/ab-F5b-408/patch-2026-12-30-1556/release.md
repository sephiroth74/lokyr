# A patch's measures

From 2026-12-30 15:56 to 16:56: 61 minutes of steps, past a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 38.3 | 2 held, 0 past | all ended well |
| ab/3-latency | the keys, the input and a key's frame | 4 of 8, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 12.6 | 2 held, 0 past | all ended well |
| ab/4-output | the VT core and the session's output | 2 of 4, stopped: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one | 9.6 | 1 held, 0 past | all ended well |

The quick check told these, which stop nothing:

- worse beyond the noise: throughput written_mib_s, 231 MiB/s then 227 MiB/s
- worse beyond the noise (within its release measure's tolerance): throughput quiet_mib_s, 230 MiB/s then 226 MiB/s
