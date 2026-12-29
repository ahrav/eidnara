#!/bin/bash
# startprobe.sh <snapshot> <run>: how long B (zeta) waits behind a start of the daemon. A copy of the snapshot's root
# is started; then one Find of B is asked through a new gateway every quarter second until its memory source answers
# complete. Prints: snapshot, run, seconds the start command took, seconds from the start's return to B's first
# complete Find, the count of Finds answered unavailable before it, and the Kernel store's bytes.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
name="$1"; run="$2"; q="p-$name-$run"; dir="$SCR/w/zeta/app"
rm -rf "$SCR/$q"; cp -a "$SCR/snap/$name/root" "$SCR/$q"
echo '["linter commit"]' > "$SCR/fx/one-query.json"
bind="$(jq -cn --arg d "$dir" '{versions:[1,2],workspace:"zeta",principal:"pat",host_session:"probe",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')"
t0="$(date +%s.%N)"
host "$q" start < /dev/null > /dev/null 2>&1
t1="$(date +%s.%N)"; refused=0; outcome=""
for i in $(seq 1 480); do
  outcome="$(H287_PASSES=1 HOME="${H287_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H287_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/$q" bun "$TOOLS/ask.ts" "$EHOST" "$bind" "$SCR/fx/one-query.json" /dev/null 2>/dev/null | sed -n 2p | jq -r '.sources[0].outcome // "none"' 2>/dev/null)"
  [ "$outcome" = complete ] && break
  refused=$((refused + 1)); sleep 0.25
done
t2="$(date +%s.%N)"
printf '%s\t%s\tstart %.2f s\tfirst complete Find %.2f s behind it\t%s Finds not complete before (last outcome %s)\tkernel.sqlite %s bytes\n' "$name" "$run" "$(echo "$t1 - $t0" | bc)" "$(echo "$t2 - $t1" | bc)" "$refused" "$outcome" "$(stat -c %s "$SCR/$q/eidnara/context/kernel/kernel.sqlite")"
host "$q" stop > /dev/null 2>&1
rm -rf "$SCR/$q"
