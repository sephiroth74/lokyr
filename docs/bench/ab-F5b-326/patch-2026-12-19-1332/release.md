# A patch's measures

From 2026-12-19 13:32 to 13:52: 20 minutes of steps, within a patch's aim of 30.

| Step | Its area | Cycles | Minutes | Budgets | Runs |
|---|---|---|---:|---|---|
| ab/check | the quick check: rest, memory, latency, a frame on the CPU, output | 2 of 2 | 6.1 | 2 held, 0 past | all ended well |
| ab/3-latency | the keys, the input and a key's frame | 4 of 8, stopped: every budget was decided, 4 intervals wholly within their limits and 0 wholly past one | 3.5 | 2 held, 0 past | all ended well |
| ab/4-output | the VT core and the session's output | 2 of 4, stopped: every budget was decided, 2 intervals wholly within their limits and 0 wholly past one | 1.5 | 1 held, 0 past | all ended well |
| ab/5-scroll | the renderer and a frame's work | 4 of 4 | 8.9 | none | all ended well |
