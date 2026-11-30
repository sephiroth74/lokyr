#!/bin/sh
# Where the startup's gap to ttybench's floor app goes: Instruments' App
# Launch traces of 1.6.0's release app, notarized and stapled, and of
# ttybench's floor app, the least AppKit app that shows a window, five of
# each in turns, each launched by its executable, of the releases' config.
# Each trace's launch periods, dyld's activity, the time profile, the
# system calls and the threads' states are exported, and the trace deleted, as Instruments' recordings are large.
#
# The results go to the repository's `target/bench/startup-F5b-110`, which
# a restart keeps.
#
# - `sh run.sh prepare` copies 1.6.0's app of its DMG; it measures nothing.
# - `sh run.sh` traces, about 4 minutes once the load settles, the Mac
#   left alone until it ends.
# - `python3 analyze.py` sums the periods and the time profile up.
set -u
REPO=$(cd "$(dirname "$0")/../../.." && pwd)
OUT=$REPO/target/bench/startup-F5b-110
CFG=$OUT/configs/base
DMG160=${DMG160:-/tmp/lokyr/v160-check-2/Lokyr-1.6.0.dmg}
FLOOR=${FLOOR:-$HOME/Library/Caches/ttybench/ttybench-floor.app}

log() { echo "$(date +%T) $*" | tee -a $OUT/session.log; }
executable() {
  case $1 in
    v160) echo $OUT/copies/v160/Lokyr.app/Contents/MacOS/lokyr ;;
    floor) echo $FLOOR/Contents/MacOS/ttybench-floor ;;
  esac
}
order() {
  case $(( ($1 - 1) % 2 )) in
    0) echo "v160 floor" ;;
    *) echo "floor v160" ;;
  esac
}

prepare() {
  rm -rf $OUT/configs && mkdir -p $OUT/configs
  cp -R $REPO/tools/bench/sessions/configs/base $CFG
  [ -f $DMG160 ] || { log "no DMG of 1.6.0 at $DMG160"; return 1; }
  mount=$(hdiutil attach -nobrowse -readonly "$DMG160" | awk -F'\t' '/\/Volumes\// {print $NF}')
  [ -n "$mount" ] || return 1
  rm -rf $OUT/copies/v160 && mkdir -p $OUT/copies/v160
  ditto "$mount/Lokyr.app" $OUT/copies/v160/Lokyr.app
  hdiutil detach -quiet "$mount"
  xattr -dr com.apple.quarantine $OUT/copies/v160/Lokyr.app 2> /dev/null
  log "v160: $(plutil -extract CFBundleShortVersionString raw $OUT/copies/v160/Lokyr.app/Contents/Info.plist) ($(plutil -extract CFBundleVersion raw $OUT/copies/v160/Lokyr.app/Contents/Info.plist))"
  [ -x "$(executable floor)" ] || { log "no floor app at $FLOOR: run a ttybench startup of --floor once"; return 1; }
  # Each copy started 20 times first, as a new copy starts slower a while.
  for i in $(seq 1 20); do
    for v in v160 floor; do
      if [ $v = floor ]; then open -W -n "$FLOOR" & pid=$!; sleep 1.5; pkill -f "$(executable floor)"; wait $pid 2> /dev/null
      else XDG_CONFIG_HOME=$CFG "$(executable v160)" > /dev/null 2>&1 & pid=$!; sleep 1.5; kill $pid 2> /dev/null; wait $pid 2> /dev/null
      fi
    done
  done
  log "seasoned"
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

traces() {
  for i in 1 2 3 4 5; do
    for v in $(order $i); do
      sleep 2
      trace=$OUT/trace-$v-$i.trace
      log "trace $v $i"
      xcrun xctrace record --template 'App Launch' --time-limit 5s --output "$trace" \
        --env XDG_CONFIG_HOME=$CFG --launch -- "$(executable $v)" \
        > $OUT/trace-$v-$i.log 2>&1
      for schema in life-cycle-period dyld-activity-interval time-profile syscall thread-state; do
        xcrun xctrace export --input "$trace" \
          --xpath "/trace-toc/run[@number=\"1\"]/data/table[@schema=\"$schema\"]" \
          > $OUT/trace-$v-$i-$schema.xml 2> /dev/null
      done
      rm -rf "$trace"
      pkill -f "$(executable $v)" 2> /dev/null
    done
  done
}

mkdir -p $OUT
case ${1:-measure} in
  prepare) prepare ;;
  measure)
    [ -x "$(executable v160)" ] || { echo "no copy: sh $0 prepare first" >&2; exit 1; }
    log "session"
    settle
    traces
    log "session done" ;;
  *) echo "usage: sh $0 [prepare|measure]" >&2; exit 2 ;;
esac
