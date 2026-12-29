# What a background image costs

Measured on 24 December 2026. Lokyr 1.10 shows an image in the windows' background, behind the text. This report measures what it costs: the branch's bundle of no image against the same bundle of a photo that covers the window.

In short: a photo costs nothing at rest and nothing on the CPU as the text scrolls. It takes 24 MiB of memory in a window of 120 × 40 cells, and the GPU a quarter of a millisecond more for each frame. The window opens as soon as without it, within the measure's noise.

The photo is the system's `iMac Blue.heic`, 6016 × 6016 pixels in a file of 26 MB, at the default opacity, 0.3. Every figure is of four cycles in turned orders, and lower is better in every table. An interval that holds 0 is within the noise.

## At rest

30 seconds of a window that shows nothing new, 20 seconds after the launch.

| Measure | No image | The photo | Change |
|---|---|---|---|
| Interrupt wakeups a second, the mean | 0.33 | 0.42 | +0.09, of −0.04 … +0.22: within the noise |
| Package idle wakeups a second, the mean | 0 | 0 | 0 |
| Its CPU | 0.056 % | 0.057 % | +0.001, of −0.001 … +0.003: within the noise |

The image adds no timer and draws no frame of its own. The watch of its file sleeps until the file changes.

## Memory

17 seconds after the launch, in a window of 120 × 40 cells on a display at a scale of 2.

| Measure | No image | The photo | Change |
|---|---|---|---|
| The memory's footprint | 61.0 MiB | 85.2 MiB | +24.2, of +23.6 … +25.0 |
| Without the GPU's | 31.8 MiB | 34.6 MiB | +2.7, of +2.1 … +3.5 |
| Its peak | 223.0 MiB | 311.4 MiB | +88.5, of +87.8 … +89.2 |

- **The GPU keeps one picture for all the windows**, some 5 bytes for each pixel, at the size that the largest window shows it: 21 MiB here, some 40 MB for a window that fills a MacBook's screen.
- **The peak is the photo's decoding**, on a thread of its own as the app starts. That memory goes back to the system as soon as the picture is made.
- **A file read again leaves nothing behind.** A first version left up to 32 MB at each reading: the system's allocator kept the freed blocks of the file's bytes, and the system's decoder took one of them each time for the bitmap that it holds. The file's bytes and the pixels now lie in pages of their own, and the footprint stays the same after ten readings.

## A scroll

10 seconds of a wheel's scroll of plain text by lines, 20 frames a second.

| Measure | No image | The photo | Change |
|---|---|---|---|
| A frame's time on the CPU | 2.33 ms | 2.34 ms | +0.02, of −0.08 … +0.05: within the noise |
| Lokyr's GPU time a second | 19.3 ms | 23.8 ms | +4.5, of +4.3 … +4.7 |
| The window server's GPU time a second | 19.2 ms | 21.2 ms | +2.1, of +1.4 … +2.7 |

The GPU draws the photo's pixels over the whole window in each frame: 0.23 ms more a frame of Lokyr's own, where a refresh at 60 Hz lasts 16.7 ms.

## The start

Six launches of each in each cycle.

| Measure | No image | The photo | Change |
|---|---|---|---|
| From the launch to its window | 285.5 ms | 291.0 ms | +5.5, of −2.2 … +16.7: within the noise |

No window waits for the image: it opens with the theme's background, and shows the image as soon as it is decoded. The interval is wide, so a cost of some milliseconds is not ruled out: a photo of 36 million pixels is decoded beside the start.

## How it was measured

- **The bundle** is the branch's, signed and not notarized, 202612240854, of [ttybench](https://github.com/sephiroth74/ttybench) 0.5.2, on a MacBook Pro of an M5 Pro, macOS 27.3.1, its display at 60 Hz, left alone. 40 runs, none failed; 9 more were disturbed by another program and ran again.
- **The configs** are the releases' of the least work, of [no image](../../tools/bench/sessions/configs/background-image-off/lokyr/config.toml) and of [the photo](../../tools/bench/sessions/configs/background-image-on/lokyr/config.toml).
- **To run it again**: `just bench-session scenarios/background-image`, of [`background-image.toml`](../../tools/bench/sessions/scenarios/background-image.toml).

The session's report is [2026-12-24-1116](background-image-F5c-13/2026-12-24-1116/report.md).
