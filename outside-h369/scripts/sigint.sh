#!/bin/bash
# The walk stopped by SIGINT in the middle of its second cell: what it prints, its status, what it leaves.
S=$1; N=sigint
export PATH=/opt/node/line-24/bin:$PATH
export XDG_CACHE_HOME=$S/cache
mkdir -p "$S/runs/$N"; cd /data/tsw/checkout/packages/e2e-tests
TMPDIR=$S/w bun scripts/typed-walk.ts > "$S/runs/$N/stdout.log" 2> "$S/runs/$N/stderr.log" &
pid=$!
for i in $(seq 1 600); do
  if [ "$(grep -c 'at a checkout' "$S/runs/$N/stdout.log")" -ge 1 ]; then break; fi
  sleep 0.5
done
sleep 6
date -u +%T > "$S/runs/$N/signal-sent"
kill -INT $pid
t0=$(date +%s.%N)
wait $pid
echo $? > "$S/runs/$N/status"
t1=$(date +%s.%N)
echo "$(echo "$t1 - $t0" | bc)" > "$S/runs/$N/seconds-to-end"
sleep 2
ps -u "$(id -un)" -o pid,etimes,args | grep -E 'direct_host_fixture|opencode|eidnara-host|resumed_task|pi-coding-agent' | grep -v grep | cut -c1-200 > "$S/runs/$N/left-processes.txt"
ls -la "$S/w" > "$S/runs/$N/left-in-tmpdir.txt"
