# A patch's measures

From 2026-12-10 17:45 to 18:07: 22 minutes of steps, within a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.1 | 2 held, 0 past | all ended well |
| ab/2-idle | what runs at rest: timers, watches, threads, plugins | 3 of 4, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 5.3 | 2 held, 0 past | all ended well |
| ab/4-output | the VT core and the session's output | 2 of 4, stopped: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one | 1.6 | 1 held, 0 past | all ended well |
| ab/5-scroll | the renderer and a frame's work | 4 of 4 | 9.1 | none | all ended well |

The quick check found these, and the steps ran on:

- worse: wakeups-interrupt, 0.298 /s then 0.398 /s, +0.1 /s, past its tolerance of 0.05 /s

The quick check told these, which stop nothing:

- worse beyond the noise: throughput written_mib_s, 312 MiB/s then 303 MiB/s
- worse beyond the noise (within its release measure's tolerance): throughput quiet_mib_s, 311 MiB/s then 302 MiB/s
