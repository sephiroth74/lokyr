# A patch's measures

From 2026-12-10 17:22 to 17:28: 6 minutes of steps, within a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.0 | 2 held, 0 past | all ended well |

The quick check stopped the session:

- worse: wakeups-interrupt, 0.299 /s then 0.397 /s, +0.0987 /s, past its tolerance of 0.05 /s

The quick check told these, which stop nothing:

- worse beyond the noise (within its release measure's tolerance): scroll frame_cpu_ms, 2.67 ms then 2.7 ms
