#!/bin/sh
# A release candidate's startup at rest, of its notarized DMG against the
# last release's DMG, both notarized and stapled, as a copy that is not
# notarized starts later than the same code notarized. Every release
# measures it, its tier whatever, from a terminal of the Mac at rest.
#
# ttybench: each copy and the floor app launched 30 times first, then
# four cycles of eight rounds of each copy, AB BA BA AB, the floor app
# launched beside each round: the launch to the window, and the window
# after the floor app's, the releases' startup gap. Every cycle runs,
# whatever its budget tells, as the window's change has no budget and
# the releases' table takes it.
#
# The results go to the repository's `target/bench/candidate`, which a
# restart keeps, as it empties /tmp; OUT names another folder.
#
# - `sh run.sh prepare <before.dmg> <candidate.dmg>` copies both apps of
#   their DMGs, as `Lokyr-1.7.0.dmg` and `Lokyr-1.7.1-rc.1.dmg` of the
#   releases' assets; it measures nothing.
# - `sh run.sh dry` runs it of two rounds and a season of two, about a
#   minute, to check it end to end.
# - `sh run.sh` measures, about 10 minutes once the Mac is quiet, from a
#   terminal, VS Code and every app that can be closed closed, the Mac
#   left alone until it ends. It first waits for the Mac to be quiet, as
#   `quiet.py` tells, twice in a row, saying every minute what to close or
#   wait for, and measures nothing if the Mac is still busy after 15
#   minutes.
# - ttybench's report is in its session's folder, `ttybench-<date>`, which
#   the release's report in docs/bench keeps, of no `runs/` folder.
set -u
REPO=$(cd "$(dirname "$0")/../../../.." && pwd)
OUT=${OUT:-$REPO/target/bench/candidate}
CFG=$OUT/configs/base
TTYBENCH=${TTYBENCH:-ttybench}
LSREGISTER=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
ID=io.github.sephiroth74.lokyr
COPIES="a b"

app() { echo $OUT/copies/$1/Lokyr.app; }
version() { plutil -extract CFBundleShortVersionString raw "$(app $1)/Contents/Info.plist"; }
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
  [ $# -eq 2 ] || { echo "usage: sh $0 prepare <before.dmg> <candidate.dmg>" >&2; return 2; }
  [ -f "$1" ] || { log "no DMG at $1"; return 1; }
  [ -f "$2" ] || { log "no DMG at $2"; return 1; }
  rm -rf $OUT/configs && mkdir -p $OUT/configs
  rm -rf $OUT/data && mkdir -p $OUT/data/a/store $OUT/data/b/store
  rm -rf $OUT/home && mkdir -p $OUT/home/a $OUT/home/b
  cp -R $REPO/tools/bench/sessions/configs/base $CFG
  copy "$1" a || return 1
  copy "$2" b || return 1
  for v in $COPIES; do
    if xcrun stapler validate -q "$(app $v)" > /dev/null 2>&1; then stapled=stapled; else stapled="not stapled"; fi
    if spctl --assess --type execute "$(app $v)" 2> /dev/null; then accepted=accepted; else accepted="refused"; fi
    log "$v: $(version $v) ($(plutil -extract CFBundleVersion raw "$(app $v)/Contents/Info.plist")), $stapled, Gatekeeper $accepted"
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
# The copies of a candidate's startup, of their notarized DMGs: a, the
# last release, $(version a); b, the candidate, $(version b).

[terminals.a]
app = "$(app a)"
launch = "open"
env = { XDG_CONFIG_HOME = "$CFG", HOME = "$OUT/home/a", LOKYR_DATA_HOME = "$OUT/data/a" }

[terminals.b]
app = "$(app b)"
launch = "open"
env = { XDG_CONFIG_HOME = "$CFG", HOME = "$OUT/home/b", LOKYR_DATA_HOME = "$OUT/data/b" }
EOF
  cat > $OUT/session.toml <<EOF
# A candidate's startup, $(version b) against $(version a): both copies
# beside the floor app.
terminals = ["a", "b"]
terminals-file = "terminals.toml"
ab = { a = "a", b = "b" }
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

# Until `quiet.py` finds the Mac quiet twice in a row, 15 minutes at
# most, telling what keeps it busy every minute; fails past that.
settle() {
  quiet=0
  for i in $(seq 1 60); do
    if look=$(python3 $REPO/tools/bench/sessions/quiet.py 5); then
      quiet=$((quiet + 1))
      if [ $quiet -eq 2 ]; then
        log "$look"
        return 0
      fi
    else
      quiet=0
      if [ $(( i % 4 )) -eq 1 ]; then
        log "waiting for the Mac to be quiet, $(( (60 - i) / 4 )) minutes at most"
        echo "$look" | tee -a $OUT/session.log
      fi
    fi
    sleep 10
  done
  log "the Mac was not quiet in 15 minutes: nothing measured"
  echo "$look" | tee -a $OUT/session.log
  return 1
}

# The release's defaults, the installed Lokyr's, which both copies write
# into as they share its identifier, given back as the session ends,
# however it ends, and the copies taken out of Launch Services'
# registrations then.
apart() {
  python3 $REPO/tools/bench/sessions/apart.py save || return 1
  trap 'python3 $REPO/tools/bench/sessions/apart.py restore; for v in $COPIES; do $LSREGISTER -u "$(app $v)" 2> /dev/null; done' EXIT
}

ready() {
  for v in $COPIES; do
    [ -d "$(app $v)" ] || { echo "no $(app $v): sh $0 prepare <before.dmg> <candidate.dmg> first" >&2; return 1; }
  done
  command -v "$TTYBENCH" > /dev/null || { echo "no $TTYBENCH: cargo install ttybench, or name it in TTYBENCH" >&2; return 1; }
}

dry() {
  ready || return 1
  apart || return 1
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
  if ! python3 $REPO/tools/bench/sessions/quiet.py 5; then
    echo "the session waits for these, 15 minutes at most"
  fi
  echo "about 10 minutes once the Mac is quiet: leave the Mac alone until it ends; starting in 10 s"
  sleep 10
  apart || return 1
  caffeinate -d -i -w $$ &
  log "session: $(version b) against $(version a)"
  conditions "start"
  settle || return 1
  session 4 8 30
  "$TTYBENCH" run $OUT/session.toml --all-cycles
  load
  conditions "end"
  log "session done"
  echo "done: the Mac is free, and VS Code can open again"
}

mkdir -p $OUT
case ${1:-measure} in
  prepare) shift; prepare "$@" ;;
  dry) dry ;;
  measure) measure ;;
  *) echo "usage: sh $0 [prepare <before.dmg> <candidate.dmg>|dry|measure]" >&2; exit 2 ;;
esac
