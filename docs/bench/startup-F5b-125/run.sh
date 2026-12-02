#!/bin/sh
# 1.7.0's startup of its notarized DMG against 1.6.2's release DMG, both
# notarized and stapled, at rest, as a copy that is not notarized starts
# later than the same code notarized. The 1.7.0 copy is the release's
# candidate, of the same code as the release.
#
# ttybench: each copy and the floor app launched 30 times first, then
# four cycles of eight rounds of each copy, AB BA BA AB, the floor app
# launched beside each round: the launch to the window, and the window
# after the floor app's, the releases' startup gap.
#
# The results go to the repository's `target/bench/startup-F5b-125`, which a
# restart keeps, as it empties /tmp.
#
# - `sh run.sh prepare` copies both apps of their DMGs; it measures nothing.
# - `sh run.sh dry` runs it of two rounds and a season of two,
#   about a minute, to check it end to end.
# - `sh run.sh` measures, about 15 minutes once the load settles, from a
#   terminal, VS Code and every app that can be closed closed, the Mac left
#   alone until it ends.
# - ttybench's report is in its session's folder.
set -u
REPO=$(cd "$(dirname "$0")/../../.." && pwd)
OUT=$REPO/target/bench/startup-F5b-125
CFG=$OUT/configs/base
TTYBENCH=${TTYBENCH:-ttybench}
DMG162=${DMG162:-$REPO/target/bench/dl/Lokyr-1.6.2.dmg}
DMG170=${DMG170:-$REPO/target/bench/dl/Lokyr-1.7.0-rc.1.dmg}
LSREGISTER=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
ID=io.github.sephiroth74.lokyr
COPIES="v162 v170"

app() { echo $OUT/copies/$1/Lokyr.app; }
log() { echo "$(date +%T) $*" | tee -a $OUT/session.log; }
load() { echo "$(date +%T) load $(sysctl -n vm.loadavg)" >> $OUT/session.log; }
conditions() {
  {
    echo "--- $1"
    pmset -g batt | head -2
    uptime
    system_profiler SPDisplaysDataType 2> /dev/null | grep -E ":$|Resolution|Main Display|UI Looks"
    top -l 2 -n 12 -o cpu -stats pid,command,cpu | awk '/^PID/ {n++} n == 2'
  } >> $OUT/session.log
}
# Lokyr's registered copies, a path a line.
registrations() {
  $LSREGISTER -dump 2> /dev/null \
    | awk -v id="$ID" '/^path:/ {sub(/^path: +/, ""); sub(/ \(0x[0-9a-f]+\)$/, ""); p = $0} $1 == "identifier:" && $2 == id {print p}' \
    | sort -u
}
# The app of the DMG `$1` copied to `$2`.
copy() {
  mount=$(hdiutil attach -nobrowse -readonly "$1" | awk -F'\t' '/\/Volumes\// {print $NF}')
  [ -n "$mount" ] || return 1
  rm -rf $OUT/copies/$2 && mkdir -p $OUT/copies/$2
  ditto "$mount/Lokyr.app" $OUT/copies/$2/Lokyr.app
  hdiutil detach -quiet "$mount"
  xattr -dr com.apple.quarantine $OUT/copies/$2/Lokyr.app 2> /dev/null
}

prepare() {
  rm -rf $OUT/configs && mkdir -p $OUT/configs
  rm -rf $OUT/data && mkdir -p $OUT/data/v162/store $OUT/data/v170/store
  cp -R $REPO/tools/bench/sessions/configs/base $CFG
  [ -f $DMG162 ] || { log "no DMG of 1.6.2 at $DMG162"; return 1; }
  [ -f $DMG170 ] || { log "no DMG of 1.7.0 at $DMG170"; return 1; }
  copy $DMG162 v162 || return 1
  copy $DMG170 v170 || return 1
  for v in $COPIES; do
    if xcrun stapler validate -q "$(app $v)" > /dev/null 2>&1; then stapled=stapled; else stapled="not stapled"; fi
    if spctl --assess --type execute "$(app $v)" 2> /dev/null; then accepted=accepted; else accepted="refused"; fi
    log "$v: $(plutil -extract CFBundleShortVersionString raw "$(app $v)/Contents/Info.plist") ($(plutil -extract CFBundleVersion raw "$(app $v)/Contents/Info.plist")), $stapled, Gatekeeper $accepted"
  done
  # The registrations of copies that are gone, as a restart's /tmp.
  registrations | while read -r path; do
    [ -e "$path" ] || { log "unregistered $path, gone"; $LSREGISTER -u "$path" 2> /dev/null; }
  done
  log "registrations: $(registrations | wc -l | tr -d ' ')"
}

# ttybench's session of `$1` cycles, `$2` rounds a run and a season of
# `$3`, in `$OUT`.
session() {
  cat > $OUT/terminals.toml <<EOF
# The copies of startup-F5b-125, of the releases' notarized DMGs.

[terminals.v162]
app = "$(app v162)"
launch = "open"
env = { XDG_CONFIG_HOME = "$CFG", LOKYR_DATA_HOME = "$OUT/data/v162" }

[terminals.v170]
app = "$(app v170)"
launch = "open"
env = { XDG_CONFIG_HOME = "$CFG", LOKYR_DATA_HOME = "$OUT/data/v170" }
EOF
  cat > $OUT/session.toml <<EOF
# startup-F5b-125's part of ttybench: both copies beside the floor app.
terminals = ["v162", "v170"]
terminals-file = "terminals.toml"
ab = { a = "v162", b = "v170" }
pause = 2
cycles = $1
season = $3
folder = "$OUT/ttybench-{date}"

[[run]]
tool = "startup"
rounds = $2
args = ["--floor"]

[[budget]]
metric = "window_gap_ms"
at-most = 70
EOF
}

# Until the one-minute load is below 3, 15 minutes at most.
settle() {
  for i in $(seq 1 90); do
    one=$(sysctl -n vm.loadavg | awk '{print $2}')
    if awk -v l="$one" 'BEGIN {exit !(l < 3)}'; then
      log "load $one"
      return
    fi
    [ $(( i % 6 )) -eq 1 ] && log "waiting for the load to settle: $one"
    sleep 10
  done
  log "the load did not settle: $(sysctl -n vm.loadavg)"
}

ready() {
  for v in $COPIES; do
    [ -d "$(app $v)" ] || { echo "no $(app $v): sh $0 prepare first" >&2; return 1; }
  done
  command -v "$TTYBENCH" > /dev/null || { echo "no $TTYBENCH: cargo install ttybench, or name it in TTYBENCH" >&2; return 1; }
}

dry() {
  ready || return 1
  session 1 2 2
  log "dry"
  "$TTYBENCH" run $OUT/session.toml
}

measure() {
  ready || return 1
  if pgrep -f "Visual Studio Code.app/Contents/MacOS" > /dev/null; then
    echo "VS Code is open: close it, then run this again" >&2
    return 1
  fi
  echo "about 15 minutes once the load settles: leave the Mac alone until it ends; starting in 10 s"
  sleep 10
  caffeinate -d -i -w $$ &
  log "session"
  conditions "start"
  settle
  session 4 8 30
  "$TTYBENCH" run $OUT/session.toml
  load
  conditions "end"
  log "session done"
  echo "done: the Mac is free, and VS Code can open again"
}

mkdir -p $OUT
case ${1:-measure} in
  prepare) prepare ;;
  dry) dry ;;
  measure) measure ;;
  *) echo "usage: sh $0 [prepare|dry|measure]" >&2; exit 2 ;;
esac
