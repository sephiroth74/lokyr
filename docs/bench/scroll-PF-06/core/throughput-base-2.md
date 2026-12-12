# The VT core's throughput, `d9ad8429`, the second pass

| Input | Bytes timed | VT core | alacritty_terminal | Ratio |
|---|---|---|---|---|
| cursor_motion | 8.5 MiB | 488.4 MiB/s | 414.7 MiB/s | 1.18 |
| dense_cells | 25.7 MiB | 556.7 MiB/s | 435.6 MiB/s | 1.28 |
| light_cells | 8.6 MiB | 4446.6 MiB/s | 329.2 MiB/s | 13.51 |
| medium_cells | 8.2 MiB | 336.2 MiB/s | 269.1 MiB/s | 1.25 |
| scrolling | 12.0 MiB | 171.1 MiB/s | 100.0 MiB/s | 1.71 |
| scrolling_bottom_region | 12.0 MiB | 156.6 MiB/s | 241.6 MiB/s | 0.65 |
| scrolling_bottom_small_region | 12.0 MiB | 123.6 MiB/s | 77.9 MiB/s | 1.59 |
| scrolling_fullscreen | 8.1 MiB | 3971.8 MiB/s | 303.2 MiB/s | 13.10 |
| scrolling_top_region | 12.0 MiB | 145.9 MiB/s | 45.9 MiB/s | 3.18 |
| scrolling_top_small_region | 12.0 MiB | 127.9 MiB/s | 78.6 MiB/s | 1.63 |
| sync_medium_cells | 8.5 MiB | 330.9 MiB/s | 293.5 MiB/s | 1.13 |
| unicode | 8.4 MiB | 404.8 MiB/s | 396.8 MiB/s | 1.02 |
| cat.txt | 1024.0 MiB | 934.5 MiB/s | 223.9 MiB/s | 4.17 |
