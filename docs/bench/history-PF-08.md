# The app from 1.0.0 to 1.8.0, one session

Measured on the night of 10 to 11 December 2026: the notarized disk images of four releases, 1.0.0 (202611131033), 1.4.0 (202611220721), 1.6.1 (202611300738) and 1.8.0 (202612100630), each downloaded from its GitHub release and accepted by Gatekeeper, in one session of [ttybench](https://github.com/sephiroth74/ttybench) 0.4.1, the Mac left alone. A session of one machine and one night compares the releases as no table of releases measured on different days can: each release's own A/B told it against the one before, on that day's display and load.

The VT core's faster scroll, measured on 10 December in [scroll-PF-06](scroll-PF-06.md), came after 1.8.0 and is not in these copies.

Each step's report and records are in [history-PF-08](history-PF-08/), the sessions and the config in [tools/bench/sessions](../../tools/bench/sessions), `history/` and `configs/history/`.

## Method

- **The copies**: each image's app copied to a folder of its own, of no quarantine. Each was launched 30 times before the startup's rounds, as a new copy starts slower for a while.
- **Each copy's state apart**: each copy ran of a home of its own and a data folder of its own, so that none read another's state, plugins or scrollback, nor the Mac's own; the releases before 1.6.1 keep their state under the home's `Library/Application Support`, which the home moves. The sessions' dry run checked it: each copy wrote its log in its own home, and the Mac's own state was left as it was.
- **The config**: the releases' config of the least work, which all four read alike, as each one's `lokyr +validate-config` tells of no warning: Menlo at 13 points, 120 × 40 cells, no ligatures, an opaque window of no blur, no blinking, a cursor that moves at once, no bell's flash nor bounce, no quick tip, no windows restored and no check for updates. The features that came after 1.0.0 are at their defaults: smooth scrolling and Blocks off.
- **The session**: six steps, each its own balanced orders, the four copies in a turned order at each cycle and the same pause of 2 s before each run:
  - `1-start`: the launch to the window and to the payload that the shell runs, of 8 rounds against ttybench's floor app, a minimal app of a Metal window; then the memory at rest, 17 s after the launch;
  - `2-idle`: the CPU, the wakeups and the power at rest, of 30 s, 20 s after the launch;
  - `3-latency`: a key to its echo, 100 keys a run at random phases of the refresh, 8 cycles;
  - `4-output`: `cat` of 1 GiB of plain text, of colored text and of wide characters, and 10 000 000 lines of numbers;
  - `5-scroll`: a wheel's scroll by lines of 10 s, of plain text and of wide characters;
  - `6-motion`: a drag by the titlebar and a live resize along a sine, of 10 s each.

  Each step's cycles: 4, and 8 of the latency; 208 runs in all, none failed.
- **The tables** tell each measure's median and, under it, the 95 % interval of the median; the change of 1.8.0 against 1.0.0 is ttybench's bootstrap of the runs, a change whose interval holds 0 within the noise. The changes from a release to the next are the same bootstrap of each pair of the session.

## What the session found

- **The startup is 1.0.0's**: the window 309.0 ms after the launch in 1.8.0 against 315.4 in 1.0.0, and 50.9 to 69.2 ms after the floor app's in all four, within the noise.
- **A key's echo is 9 ms quicker since 1.4.0**: 20.9 ms in 1.0.0, 11.8 in 1.4.0 and 1.6.1, 12.0 in 1.8.0, alike in each of the 8 cycles. 1.0.0 showed a key's echo within one refresh of 16.7 ms for 27 % of the keys, the three later releases for 90 to 91 %.
- **The memory at rest grew 11.2 MiB in 1.8.0**: 60.8 MiB against 1.6.1's 49.6, of which 10.4 MiB are the GPU's; its peak 10.7 MiB more. Without the GPU's, 1.8.0 takes 1.8 MiB more than 1.0.0, in two steps: 0.9 MiB in 1.4.0 and 0.8 in 1.8.0.
- **The output of 1.8.0 is 2 % slower than 1.6.1's**: plain text 312.6 MiB/s against 320.4, −2.4 %; colored text 277.4 against 283.0, −2.0 %; the lines of numbers 220.7 against 225.4, −2.1 %, within the noise of that pair alone and beyond it against 1.0.0's 226.2. Wide characters are alike in all four. 1.0.0, 1.4.0 and 1.6.1 print alike.
- **A wheel's scroll takes the CPU 14.5 % longer a frame than in 1.0.0**: 2.15 ms of plain text in 1.0.0, 2.30 in 1.4.0, 2.29 in 1.6.1, 2.46 in 1.8.0; of wide characters 2.13, 2.28, 2.28 and 2.38 ms. Two steps: 7 % in 1.4.0, beyond the noise of wide characters alone, and 5 to 8 % in 1.8.0. The frames come as the wheel's events do, 20 a second, in all four.
- **At rest nothing changed**: 0.054 % of a core, no package idle wakeup, some 0.33 interrupt wakeups a second and 0.06 mW, in all four.
- **The window's motion is 1.0.0's**: a drag and a live resize at 56 to 58 frames a second, the app's CPU 3.1 to 3.8 % of a drag and 30.3 to 31.2 % of a live resize, the window server's 42 % of it. The releases' table tells 17 % of a live resize for 1.4.0, of the measure before ttybench; ttybench told 32 % of 1.4.0 in 1.5.0's session, and 31.2 % here: a live resize costs the app what it cost in 1.0.0.
- **1.6.1's drag alone** took the compositor 0.8 ms longer than 1.4.0's, of less CPU of the app and of the window server, in three cycles of four; 1.8.0's is 1.0.0's.

## What is left to find

- The 10.4 MiB of the GPU's memory that 1.8.0 holds at rest, by region.
- The output's 2 % in 1.8.0, of plain and colored text and of the lines of numbers.
- A scroll frame's CPU, of its two steps in 1.4.0 and 1.8.0.

## Machine

- Apple M5 Pro, macOS 27.2.1, on AC power; a Dell P2721Q at 60 Hz, at a scale of 2, looking like 2560 × 1440 points.
- ttybench 0.4.1; the display kept on, no activity declared to the system; the tools' temporary files in a folder of their own.
- The load average 1.0 to 8.3 through the session, of the system's work, an editor and an IDE open: 8.3 after one latency run of 1.8.0, of an editor's renderer and the antivirus, and a drag's cycle of 1.6.1 beside the system's indexing, as each step's runs' table tells. From 23:31 to 00:54, the copies' 30 launches first.

## Results

### Every measure

The median of each release and, under it, the 95 % interval of its median; wakeups at rest, the mean of the runs and its interval. The column Better tells which way a measure is better.

| Measure | Better | 1.0.0 | 1.4.0 | 1.6.1 | 1.8.0 | 1.8.0 against 1.0.0 |
|---|---|---:|---:|---:|---:|---|
| startup · From the launch to its window (ms) | lower | 315.4 <sub>309.7 … 323.7</sub> | 323.8 <sub>312.9 … 331.3</sub> | 312.1 <sub>306.5 … 317.4</sub> | 309.0 <sub>305.7 … 316.4</sub> | −2.0 %, within noise |
| startup · From the launch to running the payload (ms) | lower | 684.2 <sub>675.4 … 691.5</sub> | 688.8 <sub>671.7 … 705.2</sub> | 675.2 <sub>665.2 … 683.1</sub> | 671.1 <sub>659.1 … 680.6</sub> | −1.9 %, within noise |
| startup · From the launch to the floor app's window (ms) | lower | 256.1 <sub>241.7 … 259.5</sub> | 254.2 <sub>243.8 … 265.5</sub> | 255.0 <sub>245.2 … 266.9</sub> | 254.6 <sub>238.8 … 262.3</sub> | −0.6 %, within noise |
| startup · Its window after the floor app's (ms) | lower | 64.4 <sub>50.5 … 79.7</sub> | 69.2 <sub>48.7 … 76.1</sub> | 50.9 <sub>46.6 … 65.7</sub> | 58.5 <sub>44.1 … 70.5</sub> | −9.2 %, within noise |
| memory · Its memory's footprint (MiB) | lower | 48.6 <sub>48.4 … 48.7</sub> | 49.5 <sub>49.5 … 49.7</sub> | 49.6 <sub>49.4 … 49.7</sub> | 60.8 <sub>60.7 … 60.9</sub> | +25.1 %, **worse** |
| memory · Its memory's footprint without the GPU's (MiB) | lower | 29.8 <sub>29.6 … 30.0</sub> | 30.7 <sub>30.7 … 30.9</sub> | 30.9 <sub>30.7 … 30.9</sub> | 31.6 <sub>31.5 … 31.8</sub> | +6.1 %, **worse** |
| memory · Its memory's peak footprint (MiB) | lower | 211.0 <sub>210.8 … 211.2</sub> | 211.9 <sub>211.8 … 212.1</sub> | 212.0 <sub>211.8 … 212.1</sub> | 222.7 <sub>222.6 … 222.9</sub> | +5.6 %, **worse** |
| idle · Its CPU (%) | lower | 0.054 <sub>0.053 … 0.055</sub> | 0.054 <sub>0.051 … 0.056</sub> | 0.054 <sub>0.052 … 0.056</sub> | 0.054 <sub>0.049 … 0.057</sub> | +0.6 %, within noise |
| idle · Package idle wakeups a second, its mean (/s) | lower | 0 <sub>0 … 0</sub> | 0 <sub>0 … 0</sub> | 0 <sub>0 … 0</sub> | 0 <sub>0 … 0</sub> | +0, within noise |
| idle · Interrupt wakeups a second, its mean (/s) | lower | 0.32 <sub>0.31 … 0.33</sub> | 0.33 <sub>0.33 … 0.33</sub> | 0.33 <sub>0.33 … 0.33</sub> | 0.33 <sub>0.33 … 0.33</sub> | +2.7 %, within noise |
| idle · The power that the kernel bills it (mW) | lower | 0.059 <sub>0.059 … 0.063</sub> | 0.060 <sub>0.059 … 0.063</sub> | 0.060 <sub>0.059 … 0.062</sub> | 0.060 <sub>0.059 … 0.063</sub> | +1.1 %, within noise |
| latency · A key to its echo (ms) | lower | 20.9 <sub>20.1 … 21.7</sub> | 11.78 <sub>11.66 … 11.88</sub> | 11.80 <sub>11.64 … 11.94</sub> | 11.96 <sub>11.86 … 12.08</sub> | −42.9 %, **better** |
| latency · Keys of no echo seen (keys) | lower | 0 <sub>0 … 0</sub> | 0 <sub>0 … 0</sub> | 0 <sub>0 … 0</sub> | 0 <sub>0 … 0</sub> | +0, within noise |
| throughput · Its rate to the last write, plain text (MiB/s) | higher | 318.1 <sub>312.8 … 322.4</sub> | 318.2 <sub>314.4 … 321.9</sub> | 320.4 <sub>316.3 … 321.6</sub> | 312.6 <sub>310.1 … 316.9</sub> | −1.7 %, **worse** |
| throughput · Its rate to the last write, colored text (MiB/s) | higher | 282.0 <sub>278.0 … 286.1</sub> | 282.8 <sub>281.9 … 284.1</sub> | 283.0 <sub>280.5 … 287.3</sub> | 277.4 <sub>273.4 … 280.9</sub> | −1.7 %, within noise |
| throughput · Its rate to the last write, wide characters (MiB/s) | higher | 328.0 <sub>326.0 … 330.1</sub> | 329.3 <sub>324.9 … 332.7</sub> | 326.1 <sub>314.1 … 330.2</sub> | 326.8 <sub>322.3 … 329.8</sub> | −0.4 %, within noise |
| throughput · Its rate to the last write, lines of numbers (MiB/s) | higher | 226.2 <sub>223.2 … 226.8</sub> | 223.5 <sub>216.5 … 225.4</sub> | 225.4 <sub>220.3 … 227.0</sub> | 220.7 <sub>213.5 … 221.3</sub> | −2.4 %, **worse** |
| throughput · Its rate to the quiet, plain text (MiB/s) | higher | 317.9 <sub>312.6 … 322.2</sub> | 318.0 <sub>314.2 … 321.7</sub> | 320.2 <sub>316.2 … 321.5</sub> | 312.4 <sub>309.9 … 316.8</sub> | −1.7 %, **worse** |
| throughput · Its rate to the quiet, colored text (MiB/s) | higher | 281.9 <sub>277.9 … 286.0</sub> | 282.7 <sub>281.8 … 284.0</sub> | 282.8 <sub>280.4 … 287.1</sub> | 277.3 <sub>273.3 … 280.7</sub> | −1.6 %, within noise |
| throughput · Its rate to the quiet, wide characters (MiB/s) | higher | 327.8 <sub>325.9 … 329.9</sub> | 329.1 <sub>324.7 … 332.5</sub> | 326.0 <sub>314.0 … 330.1</sub> | 326.6 <sub>322.0 … 329.7</sub> | −0.4 %, within noise |
| throughput · Its rate to the quiet, lines of numbers (MiB/s) | higher | 225.1 <sub>222.2 … 225.7</sub> | 222.5 <sub>215.5 … 224.3</sub> | 224.3 <sub>219.2 … 225.9</sub> | 219.7 <sub>212.6 … 220.2</sub> | −2.4 %, **worse** |
| scroll · Frames a second that moved the text, plain text (frames/s) | higher | 20.0 <sub>20.0 … 20.0</sub> | 20.0 <sub>20.0 … 20.0</sub> | 20.0 <sub>20.0 … 20.0</sub> | 20.0 <sub>20.0 … 20.0</sub> | +0.0 %, within noise |
| scroll · Frames a second that moved the text, wide characters (frames/s) | higher | 20.0 <sub>20.0 … 20.0</sub> | 20.0 <sub>20.0 … 20.0</sub> | 20.0 <sub>20.0 … 20.0</sub> | 20.0 <sub>20.0 … 20.0</sub> | +0.0 %, within noise |
| scroll · The gap between two frames, plain text (ms) | lower | 50.2 <sub>48.4 … 51.3</sub> | 49.8 <sub>48.8 … 50.8</sub> | 49.9 <sub>48.4 … 51.3</sub> | 49.4 <sub>48.2 … 51.3</sub> | −1.5 %, within noise |
| scroll · The gap between two frames, wide characters (ms) | lower | 51.0 <sub>48.9 … 52.3</sub> | 50.3 <sub>49.2 … 51.1</sub> | 50.4 <sub>49.7 … 51.7</sub> | 49.6 <sub>47.9 … 51.0</sub> | −2.8 %, within noise |
| scroll · A frame's time on the CPU, plain text (ms) | lower | 2.15 <sub>2.15 … 2.20</sub> | 2.30 <sub>2.14 … 2.31</sub> | 2.29 <sub>2.26 … 2.31</sub> | 2.46 <sub>2.46 … 2.56</sub> | +14.5 %, **worse** |
| scroll · A frame's time on the CPU, wide characters (ms) | lower | 2.13 <sub>2.09 … 2.14</sub> | 2.28 <sub>2.21 … 2.31</sub> | 2.28 <sub>2.27 … 2.29</sub> | 2.38 <sub>2.35 … 2.40</sub> | +12.1 %, **worse** |
| motion · Frames a second of the motion, a drag (frames/s) | higher | 57.5 <sub>57.0 … 58.8</sub> | 57.5 <sub>57.1 … 58.6</sub> | 57.4 <sub>57.1 … 58.1</sub> | 58.0 <sub>57.1 … 58.4</sub> | +0.9 %, within noise |
| motion · Frames a second of the motion, a live resize (frames/s) | higher | 56.7 <sub>56.7 … 57.2</sub> | 56.3 <sub>55.2 … 57.2</sub> | 56.3 <sub>55.2 … 56.8</sub> | 56.9 <sub>55.6 … 57.3</sub> | +0.3 %, within noise |
| motion · Frames missed, a drag (frames) | lower | 23.5 <sub>11 … 28</sub> | 23 <sub>13 … 27</sub> | 24.5 <sub>18 … 27</sub> | 18.5 <sub>15 … 27</sub> | −21.3 %, within noise |
| motion · Frames missed, a live resize (frames) | lower | 31 <sub>26 … 31</sub> | 35 <sub>26 … 45</sub> | 34.5 <sub>30 … 45</sub> | 29.5 <sub>25 … 42</sub> | −4.8 %, within noise |
| motion · The compositor's delay, a drag (ms) | lower | 12.48 <sub>12.33 … 12.78</sub> | 12.47 <sub>12.25 … 12.79</sub> | 13.26 <sub>12.76 … 13.45</sub> | 12.71 <sub>12.32 … 13.34</sub> | +1.8 %, within noise |
| motion · The compositor's delay, a live resize (ms) | lower | 11.25 <sub>11.19 … 11.35</sub> | 11.29 <sub>11.16 … 11.60</sub> | 11.31 <sub>11.09 … 11.82</sub> | 11.16 <sub>11.01 … 11.35</sub> | −0.8 %, within noise |
| motion · Its CPU, a drag (%) | lower | 3.76 <sub>3.33 … 3.88</sub> | 3.79 <sub>3.50 … 3.91</sub> | 3.07 <sub>2.97 … 3.70</sub> | 3.72 <sub>2.98 … 3.93</sub> | −1.0 %, within noise |
| motion · Its CPU, a live resize (%) | lower | 30.3 <sub>29.3 … 31.1</sub> | 31.2 <sub>30.4 … 31.8</sub> | 30.7 <sub>27.7 … 31.5</sub> | 30.9 <sub>29.9 … 32.1</sub> | +2.2 %, within noise |
| motion · WindowServer's CPU, a drag (%) | lower | 34.7 <sub>30.5 … 35.0</sub> | 34.4 <sub>32.2 … 35.6</sub> | 28.6 <sub>26.0 … 34.5</sub> | 34.5 <sub>26.6 … 35.5</sub> | −0.6 %, within noise |
| motion · WindowServer's CPU, a live resize (%) | lower | 42.1 <sub>40.9 … 44.0</sub> | 41.4 <sub>40.1 … 43.0</sub> | 41.7 <sub>38.6 … 42.7</sub> | 42.0 <sub>40.7 … 42.9</sub> | −0.1 %, within noise |

### The changes from a release to the next, beyond the noise

Each pair of releases next to each other in the session, of ttybench's bootstrap of the runs. The rates to the quiet move as the rates to the last write, and are left out.

| Measure | Better | Between | From | To | Change | 95 % interval of the change |
|---|---|---|---:|---:|---|---|
| memory · Its memory's footprint (MiB) | lower | 1.0.0 → 1.4.0 | 48.6 | 49.5 | +1.9 %, worse | +0.72 … +1.22 |
| memory · Its memory's footprint without the GPU's (MiB) | lower | 1.0.0 → 1.4.0 | 29.8 | 30.7 | +3.1 %, worse | +0.72 … +1.22 |
| memory · Its memory's peak footprint (MiB) | lower | 1.0.0 → 1.4.0 | 211.0 | 211.9 | +0.4 %, worse | +0.70 … +1.19 |
| latency · A key to its echo (ms) | lower | 1.0.0 → 1.4.0 | 20.9 | 11.78 | −43.7 %, better | −10.1 … −8.25 |
| scroll · A frame's time on the CPU, wide characters (ms) | lower | 1.0.0 → 1.4.0 | 2.13 | 2.28 | +7.4 %, worse | +0.08 … +0.20 |
| motion · The compositor's delay, a drag (ms) | lower | 1.4.0 → 1.6.1 | 12.47 | 13.26 | +6.3 %, worse | +0.26 … +1.12 |
| motion · Its CPU, a drag (%) | lower | 1.4.0 → 1.6.1 | 3.79 | 3.07 | −18.9 %, better | −0.87 … −0.09 |
| memory · Its memory's footprint (MiB) | lower | 1.6.1 → 1.8.0 | 49.6 | 60.8 | +22.4 %, worse | +11.0 … +11.4 |
| memory · Its memory's footprint without the GPU's (MiB) | lower | 1.6.1 → 1.8.0 | 30.9 | 31.6 | +2.5 %, worse | +0.66 … +1.01 |
| memory · Its memory's peak footprint (MiB) | lower | 1.6.1 → 1.8.0 | 212.0 | 222.7 | +5.0 %, worse | +10.6 … +10.9 |
| throughput · Its rate to the last write, plain text (MiB/s) | higher | 1.6.1 → 1.8.0 | 320.4 | 312.6 | −2.4 %, worse | −10.3 … −2.07 |
| throughput · Its rate to the last write, colored text (MiB/s) | higher | 1.6.1 → 1.8.0 | 283.0 | 277.4 | −2.0 %, worse | −10.9 … −1.37 |
| scroll · A frame's time on the CPU, plain text (ms) | lower | 1.6.1 → 1.8.0 | 2.29 | 2.46 | +7.8 %, worse | +0.15 … +0.27 |
| scroll · A frame's time on the CPU, wide characters (ms) | lower | 1.6.1 → 1.8.0 | 2.28 | 2.38 | +4.6 %, worse | +0.06 … +0.13 |

## The files

- [times.txt](history-PF-08/times.txt): each step's start, end and load.
- Each step's folder, of ttybench's report, [1-start](history-PF-08/1-start/report.md), [2-idle](history-PF-08/2-idle/report.md), [3-latency](history-PF-08/3-latency/report.md), [4-output](history-PF-08/4-output/report.md), [5-scroll](history-PF-08/5-scroll/report.md) and [6-motion](history-PF-08/6-motion/report.md), and its `report.json`, the records, the runs, the session and the terminals as ttybench ran them.
