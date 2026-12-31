#!/bin/bash
# probe.sh <seconds> <label>: while something else runs, every 0.25 s: the time of `show` of alpha and of a Find on the
# neighbour beta's bound gateway b1. One line a look into $S/out/probe-<label>.log.
S=/data/tsw/tmp/h389.lhcnPC
end=$(( $(date +%s) + $1 )); log=$S/out/probe-$2.log; : > $log
while [ $(date +%s) -lt $end ]; do
  t0=$(date +%s%N); out=$($S/rig/host.sh a workspace show --workspace alpha 2>&1 | head -c 120 | tr '\n' ' '); ms=$(( ($(date +%s%N) - t0) / 1000000 ))
  f=$(timeout 20 $S/rig/gw.sh find b1 ferry)
  echo "$(date -u +%H:%M:%S.%3N) show alpha ${ms} ms: $out | beta's Find: $f" >> $log
  sleep 0.25
done
