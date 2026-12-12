# A patch's measures

From 2026-12-12 11:37 to 11:43: 6 minutes of steps, within a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.1 | 2 held, 0 past | all ended well |

The quick check stopped the session:

- worse: wakeups-interrupt, 0.348 /s then 0.498 /s, +0.149 /s, past its tolerance of 0.05 /s
