#!/bin/bash
# Runs the history's steps in a row, or `dry` alone, into one folder of
# /tmp/lokyr/ttybench/sessions, the display kept on and no activity
# declared, the tools' temporary files where the antivirus scans them not.
# Run from Lokyr's checkout after `prepare.sh`; leave the Mac alone.
set -uo pipefail
here=tools/bench/sessions/history
steps=${*:-1-start 2-idle 3-latency 4-output 5-scroll 6-motion}
root=/tmp/lokyr/ttybench/sessions/history-$(date +%Y-%m-%d-%H%M)
python3 tools/bench/sessions/ttybench_version.py "${TTYBENCH:-ttybench}" || exit 1
# The machine's agents that react to every trace, tolerated during the
# runs that record one, as `just` reads them of private/lokyr.env.
agents=$(grep -s '^TTYBENCH_TOLERATE_DURING_TRACES=' private/lokyr.env | tail -1)
[ -n "$agents" ] && export "$agents"
mkdir -p "$root" /tmp/lokyr/ttybench-tmp
export TMPDIR=/tmp/lokyr/ttybench-tmp/
caffeinate -d -w $$ &
# The release's defaults, the installed Lokyr's, which the notarized copies
# write into as they share its identifier, given back as the steps end,
# however they end, and the copies taken out of Launch Services'
# registrations then.
python3 tools/bench/sessions/apart.py save || exit 1
trap 'python3 tools/bench/sessions/apart.py restore' EXIT
for step in $steps; do
  start=$(date +%s)
  echo "$(date +%H:%M:%S) $step: start, load $(sysctl -n vm.loadavg)" | tee -a "$root/times.txt"
  ${TTYBENCH:-ttybench} run "$here/$step.toml" --folder "$root/$step"
  status=$?
  echo "$(date +%H:%M:%S) $step: exit $status, $(( ($(date +%s) - start) / 60 )) min" | tee -a "$root/times.txt"
done
echo "$root"
