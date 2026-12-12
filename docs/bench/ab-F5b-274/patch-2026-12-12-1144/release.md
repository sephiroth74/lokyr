# A patch's measures

From 2026-12-12 11:44 to 12:04: 20 minutes of steps, within a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.1 | 2 held, 0 past | all ended well |
| ab/2-idle | what runs at rest: timers, watches, threads, plugins | 2 of 4, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 3.5 | 2 held, 0 past | all ended well |
| ab/4-output | the VT core and the session's output | 2 of 4, stopped: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one | 1.5 | 1 held, 0 past | all ended well |
| ab/5-scroll | the renderer and a frame's work | 4 of 4 | 8.9 | none | all ended well |
