# What sixel images cost

Measured on 22 December 2026. Lokyr 1.10 shows sixel images, which 1.9.1 reads and leaves out. This report measures what showing them costs: 1.9.1's notarized app against the branch's bundle, a video of sixel and a screen of images, beside plain text and a window at rest, which must cost what they did.

In short: a video of sixel goes at 211 MiB/s, some 240 images of 1280 × 720 pixels a second, four for each refresh of the display; a screen of four images takes 24 MiB more; and plain text and a window without images cost what they did. A first version was 13 % slower at the video once its copies were cut, which the last section tells.

## A video of sixel

256 MiB of images of 1280 × 720 pixels, some 0.9 MB each, every one at the screen's top left over the one before, as a program that plays a video of sixel sends them. Four cycles in turned orders. Higher is better.

| Measure | 1.9.1, which shows none | The branch | Change |
|---|---|---|---|
| To the last write | 349.6 MiB/s | 211.3 MiB/s | −138.3 (−39.6 %), of −149.1 … −117.7 |
| To the quiet, once it has drawn what it took | 348.9 MiB/s | 208.9 MiB/s | −140.0 (−40.1 %), of −150.7 … −119.5 |

- **The two do not do the same work**: 1.9.1 reads each image to its end and throws its bytes away; the branch decodes every one of its pixels, places it in the grid, takes the one before out, and draws those that a frame shows.
- **Plain text costs what it did**: 332.7 MiB/s against 335.0, −0.7 %, of −8.8 … +3.3, within the noise, in the session of 10:35, whose text goes through the same code as the last bundle's.

## A screen of images

Four images of 1840 × 270 pixels, a row of the screen's width each, as `img2sixel` encodes a photograph, measured 17 seconds after the launch, in each of four cycles. Lower is better.

| Measure | 1.9.1, which shows none | The branch | Change |
|---|---|---|---|
| The memory's footprint | 61.56 MiB | 85.30 MiB | +23.73, of +23.45 … +25.20 |
| Without the GPU's | 32.42 MiB | 42.08 MiB | +9.66, of +9.39 … +11.14 |
| Its peak | 223.5 MiB | 255.6 MiB | +32.0, of +28.4 … +33.2 |
| The footprint at rest, of no image | 61.03 MiB | 60.96 MiB | −0.07, of −0.17 … +0.11: within the noise |

The footprint at rest is the session's of 10:35.

- **The terminal keeps each image's pixels**, 7.8 MiB of the four, so that it draws them again after a scroll, a resize or a text that cuts them. [`[terminal] image-memory`](../CONFIGURATION.md#image-memory) bounds them for each pane.
- **The GPU keeps a texture of each**, 14.1 MiB of the four. Some 5 of them are the texture's smaller copies, its mipmaps, which draw an image smaller than its pixels.

## How the cost was cut

Each step against 1.9.1, of a session of its own, four cycles each. The rate, to the last write: higher is better. The memory of the screen of images past 1.9.1's: lower is better.

| Step | Session | The video's rate | The screen's memory |
|---|---|---|---|
| The first version, its pixels copied three times on their way to the GPU: premultiplied, cut to what shows, their channels swapped | 07:39 | 213.7 MiB/s | +31.6 MiB |
| Cut and premultiplied in one copy, the only one | 10:35 | 215.6 MiB/s | +30.5 MiB |
| An opaque image uploaded from the terminal's own pixels | 12:01 | 185.1 MiB/s | +23.8 MiB |
| Drawn in the frame that first shows it | 15:04 | 211.3 MiB/s | +23.7 MiB |

- **The copies' memory stayed after they went**: the system's allocator keeps freed blocks of that size, some 7 MiB of the four images, until the app asks for more. Only a picture made without the copies takes them out of the footprint.
- **The upload without copies made the video slower**: two bundles in one session of six cycles, the one of 10:35 against the one of 12:01, 209.9 against 182.7 MiB/s, −13.0 %, of −31.2 … −25.4. A new image was made into a picture on another thread, and drew nothing in the frame that asked for it. In a video of more images than frames, the picture came back once its image had gone: it was uploaded, and never drawn. With the copies, most of the pictures seem to have come too late for a frame to upload them, which hid it.
- **A frame makes an image's picture itself now**, up to 2.5 million pixels a frame, some 3 ms of the main thread, and a picture whose image went meanwhile is not uploaded. The bundle of 10:35 against the last one, in one session of six cycles: 213.3 against 212.6 MiB/s, −0.3 %, of −2.8 … +2.9, and to the quiet 207.9 against 210.0, +1.0 %, of −0.8 … +6.3, both within the noise.
- **An animation shows each image in the frame that it comes in**, sixel's or the graphics protocol's of plain pixels, and an image that text cuts leaves no frame without it.

## How it was measured

- **The bundles** are 1.9.1's notarized app, 202612200821, and the branch's, signed and not notarized: 202612221243 the last, of [ttybench](https://github.com/sephiroth74/ttybench) 0.5.2, on a MacBook Pro of an M5 Pro, macOS 27.3.1, its display at 60 Hz, left alone.
- **The config** is the releases' of the least work, [`configs/base`](../../tools/bench/sessions/configs/base/lokyr/config.toml).
- **To run it again**: [`run.sh`](sixel-F5c-03/run.sh) measures the app in `/Applications` against `target/Lokyr.app`; `images` after it the images alone, and `upload` two bundles, the first named by `LOKYR_A`.

## The sessions' reports

- [2026-12-22-0739](sixel-F5c-03/2026-12-22-0739/report.md): the first version, with plain text and the window at rest;
- [2026-12-22-1035](sixel-F5c-03/2026-12-22-1035/report.md): one copy in place of three, of the same runs;
- [images-2026-12-22-1201](sixel-F5c-03/images-2026-12-22-1201/report.md): the upload of the terminal's own pixels, the images alone;
- [upload-2026-12-22-1331](sixel-F5c-03/upload-2026-12-22-1331/report.md): the bundles of the two sessions before, against each other;
- [upload-2026-12-22-1452](sixel-F5c-03/upload-2026-12-22-1452/report.md): the bundle of 10:35 against the last;
- [images-2026-12-22-1504](sixel-F5c-03/images-2026-12-22-1504/report.md): the last, the images alone.
