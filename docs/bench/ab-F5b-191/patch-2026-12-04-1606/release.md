# A patch's measures

From 2026-12-04 16:06 to 16:12: 6 minutes of steps, within a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.1 | 2 held, 0 past | all ended well |

The quick check stopped the session:

- worse: wakeups-interrupt, 0.298 /s then 0.398 /s, +0.0997 /s, past its tolerance of 0.05 /s

The quick check told these, which stop nothing:

- worse beyond the noise: throughput written_mib_s, 290 MiB/s then 283 MiB/s
- worse beyond the noise (within its release measure's tolerance): throughput quiet_mib_s, 289 MiB/s then 283 MiB/s
