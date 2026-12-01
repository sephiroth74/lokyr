#!/bin/sh
# Draws the charts and the page of every session of the comparison, of its
# style: `sh docs/bench/compare-F5b-153/charts.sh`, of ttybench 0.3.2 or
# later, or of `TTYBENCH`'s. The reports stay as the sessions wrote them;
# `ttybench report <folder>` writes them again, the same, of the records.
set -eu
here=$(cd "$(dirname "$0")" && pwd)
ttybench=${TTYBENCH:-ttybench}
for session in "$here"/compare-*/; do
    style="$here/style.toml"
    case "$session" in
        *latency-flood*) style="$here/style-flood.toml" ;;
    esac
    "$ttybench" charts "${session%/}" --style "$style"
done
