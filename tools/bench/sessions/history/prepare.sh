#!/bin/bash
# Puts the history's copies in /tmp/lokyr/ttybench/history: each release's
# notarized DMG downloaded from its GitHub release into
# target/bench/history/dl, unless there, its app copied out of it, unless
# there; each copy's own home and data folders; the sessions' configs.
# Run from Lokyr's checkout, of the releases as arguments, the four of the
# history's steps by default. To copy a release anew, remove its folder
# under /tmp/lokyr/ttybench/history first.
set -euo pipefail
place=/tmp/lokyr/ttybench/history
just bench-configs
for release in ${*:-1.0.0 1.4.0 1.6.1 1.8.0}; do
  name=v${release//./}
  dmg=target/bench/history/dl/v$release/Lokyr-$release.dmg
  if [ ! -f "$dmg" ]; then
    mkdir -p "$(dirname "$dmg")"
    gh release download "v$release" -p "Lokyr-$release.dmg" -D "$(dirname "$dmg")"
  fi
  spctl -a -t open --context context:primary-signature "$dmg"
  if [ ! -e "$place/$name/Lokyr.app" ]; then
    mkdir -p "$place/$name"
    mount=$(hdiutil attach -nobrowse -readonly -noautoopen "$dmg" | awk -F'\t' '/\/Volumes\// { print $NF }' | tail -1)
    ditto "$mount/Lokyr.app" "$place/$name/Lokyr.app"
    hdiutil detach -quiet "$mount"
  fi
  mkdir -p "$place/home/$name" "$place/data/$name/store"
  plist=$place/$name/Lokyr.app/Contents/Info.plist
  echo "$name: $(plutil -extract CFBundleShortVersionString raw "$plist") ($(plutil -extract CFBundleVersion raw "$plist")), $("$place/$name/Lokyr.app/Contents/MacOS/lokyr" +validate-config /tmp/lokyr/ttybench/configs/history/lokyr/config.toml)"
done
