# The VT core's throughput, `d9ad8429`, the first pass

| Input | Bytes timed | VT core | alacritty_terminal | Ratio |
|---|---|---|---|---|
| cursor_motion | 8.5 MiB | 487.3 MiB/s | 418.6 MiB/s | 1.16 |
| dense_cells | 25.7 MiB | 556.2 MiB/s | 461.5 MiB/s | 1.21 |
| light_cells | 8.6 MiB | 4376.3 MiB/s | 331.4 MiB/s | 13.21 |
| medium_cells | 8.2 MiB | 334.2 MiB/s | 272.8 MiB/s | 1.23 |
| scrolling | 12.0 MiB | 174.0 MiB/s | 100.1 MiB/s | 1.74 |
| scrolling_bottom_region | 12.0 MiB | 156.8 MiB/s | 246.4 MiB/s | 0.64 |
| scrolling_bottom_small_region | 12.0 MiB | 124.5 MiB/s | 78.1 MiB/s | 1.59 |
| scrolling_fullscreen | 8.1 MiB | 3949.0 MiB/s | 303.8 MiB/s | 13.00 |
| scrolling_top_region | 12.0 MiB | 147.1 MiB/s | 45.9 MiB/s | 3.21 |
| scrolling_top_small_region | 12.0 MiB | 128.6 MiB/s | 81.7 MiB/s | 1.57 |
| sync_medium_cells | 8.5 MiB | 352.5 MiB/s | 297.2 MiB/s | 1.19 |
| unicode | 8.4 MiB | 403.0 MiB/s | 397.5 MiB/s | 1.01 |
| cat.txt | 1024.0 MiB | 934.5 MiB/s | 225.6 MiB/s | 4.14 |
