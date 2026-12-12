# The VT core's throughput, the head, the second pass

| Input | Bytes timed | VT core | alacritty_terminal | Ratio |
|---|---|---|---|---|
| cursor_motion | 8.5 MiB | 491.0 MiB/s | 408.0 MiB/s | 1.20 |
| dense_cells | 25.7 MiB | 569.1 MiB/s | 416.9 MiB/s | 1.37 |
| light_cells | 8.6 MiB | 4572.2 MiB/s | 325.9 MiB/s | 14.03 |
| medium_cells | 8.2 MiB | 351.0 MiB/s | 271.1 MiB/s | 1.29 |
| scrolling | 12.0 MiB | 244.5 MiB/s | 102.0 MiB/s | 2.40 |
| scrolling_bottom_region | 12.0 MiB | 232.2 MiB/s | 245.6 MiB/s | 0.95 |
| scrolling_bottom_small_region | 12.0 MiB | 160.5 MiB/s | 78.6 MiB/s | 2.04 |
| scrolling_fullscreen | 8.1 MiB | 4280.2 MiB/s | 304.6 MiB/s | 14.05 |
| scrolling_top_region | 12.0 MiB | 202.9 MiB/s | 45.5 MiB/s | 4.46 |
| scrolling_top_small_region | 12.0 MiB | 163.8 MiB/s | 81.0 MiB/s | 2.02 |
| sync_medium_cells | 8.5 MiB | 367.9 MiB/s | 298.0 MiB/s | 1.23 |
| unicode | 8.4 MiB | 407.8 MiB/s | 400.2 MiB/s | 1.02 |
| cat.txt | 1024.0 MiB | 1074.8 MiB/s | 224.9 MiB/s | 4.78 |
