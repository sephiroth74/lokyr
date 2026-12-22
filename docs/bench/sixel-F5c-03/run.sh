#!/usr/bin/env bash
# Sixel's measures of session.toml: the release installed in /Applications
# as A, which reads a sixel image and shows none, and target/Lokyr.app,
# `just bundle`'s, as B. It makes the screen of images first, four rows of
# a photograph's noise of ImageMagick's plasma, of a seed each so that
# every run prints the same, as `img2sixel` encodes them, each row followed
# by a new line as a program prints images one under the other.
#
#     bash docs/bench/sixel-F5c-03/run.sh [session]
#
# `session` is `session`, the whole of it, by default, or `images`, the
# images' runs alone; or `upload`, two builds of the branch, whose first is
# the bundle that `LOKYR_A` names.
#
# It takes ttybench 0.5.2 or later, of `throughput --text sixel`, and
# ImageMagick's `magick` and libsixel's `img2sixel` (`brew install
# imagemagick libsixel`). The session's folder is under
# /tmp/lokyr/ttybench/sessions. Leave the Mac alone meanwhile.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
ttybench=${TTYBENCH:-ttybench}

images=/tmp/lokyr/ttybench/sixel
mkdir -p "$images"
: >"$images/screen.six"
for seed in 1 2 3 4; do
    magick -seed "$seed" -size 1840x270 plasma:fractal "$images/row-$seed.png"
    img2sixel "$images/row-$seed.png" >>"$images/screen.six" 2>/dev/null
    printf '\n' >>"$images/screen.six"
done

just bench-prepare "${LOKYR_A:-/Applications/Lokyr.app}" target/Lokyr.app
python3 tools/bench/sessions/apart.py save
trap 'python3 tools/bench/sessions/apart.py restore' EXIT
"$ttybench" run "docs/bench/sixel-F5c-03/${1:-session}.toml"
