#!/usr/bin/env bash
# seat h515: curve.sh <rounds>: the time of a bound mapped Bind (version 2; the gateway's own duration_us) on the tip's release build against the
# project's size, on the data root kcurve (projects of 10, 100, 1,000 and 10,000 memories), three sets of 30 a project and a round, the daemon
# restarted between the rounds; and the operator's `workspace show` at each size.
export ROOT=kcurve BUILD=rel
. /data/tsw/tmp/h515.PBlvGe/env.sh
for round in $(seq 1 "$1"); do
  host stop > /dev/null 2>&1; upr > /dev/null; sleep 3
  for i in $(seq 1 120); do read -r tip cp < <(sqlite3 -readonly "$(KDB)" "select (select max(commit_seq) from commit_log), (select min(checkpoint_commit_seq) from outbox_consumers);" | tr '|' ' '); [ "$tip" = "$cp" ] && break; sleep 0.5; done
  echo "-- round $round (the log's tip $tip, the daemon's own consumer at $cp)"
  for n in 10 100 1000 10000; do
    B=$(jq -c -n --argjson b "$(bm ws-c$n "$S/pc/c$n")" '{bind: ({request_id:"b-1"} + $b)}')
    for set in 1 2 3; do printf '  bind N=%-6s ' "$n"; "$S/bindtime.sh" 30 "$B"; done
  done
  for n in 10 100 1000 10000; do
    for i in $(seq 1 20); do t0=$(date +%s%N); host workspace show --workspace ws-c$n --directory "$S/pc/c$n" > /dev/null 2>&1; t1=$(date +%s%N); echo $(( (t1 - t0) / 1000 )); done | sort -n | awk -v n="$n" '{a[NR]=$1} END{printf "  show N=%-6s n=%d min=%.1f median=%.1f max=%.1f ms\n", n, NR, a[1]/1000, a[int((NR+1)/2)]/1000, a[NR]/1000}'
  done
done
