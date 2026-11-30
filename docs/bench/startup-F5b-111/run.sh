#!/bin/sh
# The startup's cuts measured: 1.6.0's tag built into a bundle, `v160`,
# against the bundle of the first cut, `b1` (the GPU and the font made once
# AppKit's application is), and of both, `b2` (the launch's end after the
# first windows show), the three signed alike and none notarized, of
# ttybench's startup beside its floor app: each copy and the floor
# launched 30 times first, then six cycles of six rounds of each, in
# turned orders, the same pause before each run. Each copy keeps its state
# and installed plugins in a folder of its own, of an empty store, which a
# copy before 1.6.1 reads not.
#
# The copies are in the repository's `target/bench/startup-F5b-111/copies`,
# the results there too.
#
# - `sh run.sh dry` runs two rounds of a season of two, about a minute.
# - `sh run.sh` measures, about 15 minutes once the load settles, the Mac
#   left alone until it ends.
set -u
REPO=$(cd "$(dirname "$0")/../../.." && pwd)
OUT=$REPO/target/bench/startup-F5b-111
CFG=$OUT/configs/base
TTYBENCH=${TTYBENCH:-ttybench}
COPIES="v160 b1 b2"

log() { echo "$(date +%T) $*" | tee -a $OUT/session.log; }

prepare() {
  rm -rf $OUT/configs && mkdir -p $OUT/configs
  cp -R $REPO/tools/bench/sessions/configs/base $CFG
  rm -rf $OUT/data
  {
    echo "# The copies of startup-F5b-111, signed alike, none notarized."
    for v in $COPIES; do
      mkdir -p $OUT/data/$v/store
      [ -d "$OUT/copies/$v/Lokyr.app" ] || { echo "no $OUT/copies/$v/Lokyr.app" >&2; return 1; }
      echo
      echo "[terminals.$v]"
      echo "app = \"$OUT/copies/$v/Lokyr.app\""
      echo "launch = \"open\""
      echo "env = { XDG_CONFIG_HOME = \"$CFG\", LOKYR_DATA_HOME = \"$OUT/data/$v\" }"
    done
  } > $OUT/terminals.toml
}

session() {
  cat > $OUT/session.toml <<TOML
# startup-F5b-111's session: the three copies beside the floor app.
terminals = ["v160", "b1", "b2"]
terminals-file = "terminals.toml"
ab = { a = "v160", b = "b2" }
pause = 2
cycles = $1
season = $3
folder = "target/bench/startup-F5b-111/ttybench-{date}"

[[run]]
tool = "startup"
rounds = $2
args = ["--floor"]

[[budget]]
metric = "window_gap_ms"
at-most = 70
TOML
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

cd $REPO && mkdir -p $OUT
prepare || exit 1
case ${1:-measure} in
  dry)
    session 1 2 2
    log "dry"
    "$TTYBENCH" run $OUT/session.toml ;;
  measure)
    log "session"
    settle
    session 6 6 30
    "$TTYBENCH" run $OUT/session.toml
    log "session done" ;;
  *) echo "usage: sh $0 [dry|measure]" >&2; exit 2 ;;
esac
