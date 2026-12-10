# The VT core's throughput, the head, the first pass

| Input | Bytes timed | VT core | alacritty_terminal | Ratio |
|---|---|---|---|---|
| cursor_motion | 8.5 MiB | 478.2 MiB/s | 393.0 MiB/s | 1.22 |
| dense_cells | 25.7 MiB | 565.9 MiB/s | 432.9 MiB/s | 1.31 |
| light_cells | 8.6 MiB | 4625.0 MiB/s | 331.7 MiB/s | 13.94 |
| medium_cells | 8.2 MiB | 352.1 MiB/s | 270.1 MiB/s | 1.30 |
| scrolling | 12.0 MiB | 247.4 MiB/s | 102.5 MiB/s | 2.41 |
| scrolling_bottom_region | 12.0 MiB | 234.3 MiB/s | 246.6 MiB/s | 0.95 |
| scrolling_bottom_small_region | 12.0 MiB | 161.1 MiB/s | 78.3 MiB/s | 2.06 |
| scrolling_fullscreen | 8.1 MiB | 4767.4 MiB/s | 307.9 MiB/s | 15.48 |
| scrolling_top_region | 12.0 MiB | 201.3 MiB/s | 45.5 MiB/s | 4.42 |
| scrolling_top_small_region | 12.0 MiB | 163.3 MiB/s | 81.1 MiB/s | 2.01 |
| sync_medium_cells | 8.5 MiB | 367.2 MiB/s | 298.4 MiB/s | 1.23 |
| unicode | 8.4 MiB | 405.4 MiB/s | 403.2 MiB/s | 1.01 |
| cat.txt | 1024.0 MiB | 1083.1 MiB/s | 225.4 MiB/s | 4.81 |
