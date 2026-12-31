#!/bin/bash
# deletes.sh <label> <count>: <count> times: bring alpha to 6 memories, then one delete of alpha, with its line, status and time.
S=/data/tsw/tmp/h389.lhcnPC
label=$1; n=$2
for i in $(seq 1 $n); do
  $S/rig/seed.sh a alpha - 6 "D$label$i$(date +%S%N)" > /dev/null
  t0=$(date +%s%N); out=$($S/rig/host.sh a workspace delete-memory --workspace alpha --operator op-1 2>$S/t/d.err); rc=$?
  ms=$(( ($(date +%s%N) - t0) / 1000000 ))
  echo "$label run $i: exit $rc, ${ms} ms, stdout: $out | writer: $(cat $S/t/writer.count 2>/dev/null)"
  # the same line again, at once, as the line on standard error says
  t0=$(date +%s%N); out=$($S/rig/host.sh a workspace delete-memory --workspace alpha --operator op-1 2>$S/t/d.err); rc=$?
  ms=$(( ($(date +%s%N) - t0) / 1000000 ))
  echo "$label run $i again: exit $rc, ${ms} ms, stdout: $out"
done
