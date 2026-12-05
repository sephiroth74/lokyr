# A minor's measures

From 2026-12-05 17:35 to 18:05: 30 minutes of steps, within a minor's aim of 60.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.0 | 2 held, 0 past | all ended well |
| scenarios/animations | the feature's scenario, animations | 4 of 4 | 11.4 | none | all ended well |
| scenarios/animations-rest | the feature's scenario, animations-rest | 4 of 4 | 10.5 | 3 held, 0 past | all ended well |
| scenarios/animations-keys | the feature's scenario, animations-keys | 2 of 8, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 2.5 | 2 held, 0 past | all ended well |

The quick check found these, and the steps ran on:

- worse: wakeups-interrupt, 0.298 /s then 0.348 /s, +0.0501 /s, past its tolerance of 0.05 /s
