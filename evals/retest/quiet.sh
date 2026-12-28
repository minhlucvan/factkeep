#!/bin/sh
# Everything about speed, one after another, for a time in which nobody else builds.
#   quiet.sh PATH_TO_FACTKEEP FOLDER_FOR_THE_RESULTS [OLDER_PROGRAM ITS_COMMIT]
set -u
program=$1
out=$2
here=$(cd "$(dirname "$0")/.." && pwd)
mkdir -p "$out"
state() { date '+%H:%M:%S'; sysctl -n vm.loadavg vm.swapusage; df -g / | tail -1; ps -axo pcpu,comm | grep -cE 'cargo|rustc'; }
state > "$out/start.txt"
for run in 1 2 3; do
    FACTKEEP_BIN=$program python3 "$here/swarm/bench.py" > "$out/size-$run.txt" 2>&1
    state >> "$out/between.txt"
done
python3 "$here/enterprise/bench.py" "$program" > "$out/enterprise.txt" 2>&1
python3 "$here/speed/speed.py" run --bin "$program" > "$out/speed.txt" 2>&1
python3 "$here/retest/first_round.py" "$program" > "$out/first-round.txt" 2>&1
state >> "$out/between.txt"
# Both programs in turns, on the same day: the only comparison that says slower or faster.
[ $# -lt 4 ] || python3 "$here/speed/speed.py" compare --old "$3" --old-commit "$4" --new "$program" > "$out/compare.txt" 2>&1
state > "$out/end.txt"
