#!/bin/bash
# second.sh: the lines of the seat's findings once more, on a fresh data root under the same path ($S/a), with the
# records in out/states-2.log. The first root stands beside it as $S/a-first until the seat's end.
S=/data/tsw/tmp/h389.lhcnPC; T=$S/rig/t.sh; export LOG=$S/out/states-2.log; : > $LOG
seedline() { echo "host gateway --seed '{\"workspace\":\"alpha\",\"existing_project\":false,\"write\":{\"put\":{\"name\":\"$1\",\"memory\":{\"category\":\"FACT\",\"summary\":\"zq$1 the harbor of alpha opens at seven\",\"rationale\":\"\",\"source_kind\":\"assistant\",\"lineage\":\"eidnara_memory\"}}}}'"; }
settle() { sleep 8; $S/rig/host.sh a workspace delete-memory --workspace alpha --operator op-1 > /dev/null 2>&1; $S/rig/reset.sh a > /dev/null; }
# control
$T C01 "control: the daemon runs, nothing else on it" 'host workspace show --workspace alpha'
$T C02 "control" 'host workspace archive --workspace alpha --operator op-1'
$T C03 "control" 'host workspace export --workspace alpha --operator op-1 --to $X/alpha-c2.mem'
$T C04 "control" 'host workspace restore --workspace alpha --operator op-1'
sleep 12
$T C06 "control (the last write 12 s ago)" 'host workspace delete-memory --workspace alpha --operator op-1'
$S/rig/reset.sh a > /dev/null
# sixteen gateways of the neighbour
for n in $(seq 1 16); do timeout 30 $S/rig/gw.sh up n$n a beta > /dev/null; done
ST="sixteen gateways of the neighbour beta are bound (the daemon's sixteen connections); none of alpha"
export CENSUS=no
echo "a seventeenth gateway's Bind: $(timeout 30 $S/rig/gw.sh up n17 a beta | head -1)" | tee -a $LOG; timeout 20 $S/rig/gw.sh down n17 > /dev/null 2>&1
$T K01 "$ST" 'host workspace show --workspace alpha'
$T K02 "$ST" 'host workspace archive --workspace alpha --operator op-1'
$T K03 "$ST" 'host workspace restore --workspace alpha --operator op-1'
$T K04 "$ST" 'host workspace export --workspace alpha --operator op-1 --to $X/alpha-k2.mem'
$T K05 "$ST" 'host workspace erase-record --workspace alpha --key mem_0123456789abcdef0123456789abcdef --operator op-1'
$T K06 "$ST" 'host workspace delete-memory --workspace alpha --operator op-1'
$T K07 "$ST" "$(seedline k07)"
$T K08 "$ST" 'host status'
$T K09 "$ST" 'host search status'
$T K14 "$ST" 'host stop'
echo "the sixteen bound gateways find, behind these lines: $(for n in $(seq 1 16); do timeout 20 $S/rig/gw.sh find n$n harbor | cut -c1-32; done | sort | uniq -c | tr '\n' ' ')" | tee -a $LOG; echo >> $LOG
unset CENSUS
timeout 20 $S/rig/gw.sh down n16 > /dev/null 2>&1
ST="fifteen gateways of the neighbour beta are bound; one connection is free"
$T L01 "$ST" 'host workspace show --workspace alpha'
$T L02 "$ST" 'host workspace archive --workspace alpha --operator op-1'
$T L03 "$ST" 'host workspace restore --workspace alpha --operator op-1'
$S/rig/m01.sh M01 > /dev/null
for n in $(seq 1 15); do timeout 20 $S/rig/gw.sh down n$n > /dev/null 2>&1; done
settle
# the operator's Ctrl-C
for d in 1 0.3 0.05 0.01; do
  $S/rig/seed.sh a alpha - 6 "I$(date +%S%N)" > /dev/null
  $T I-del-$d "the operator's Ctrl-C $d s behind the line's start; alpha's memories were written a moment before, so the line waits" "hostint $d workspace delete-memory --workspace alpha --operator op-1"
done
$T I-again "the same line again, behind the four that were ended" 'host workspace delete-memory --workspace alpha --operator op-1'
settle
KEY=$($S/rig/host.sh a gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"int-2","memory":{"category":"FACT","summary":"zqint2 the harbor of alpha opens at two","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' | jq -r .object_id)
$T I-erase-0.3 "the operator's Ctrl-C 0.3 s behind the line's start; the memory was written a moment before" "hostint 0.3 workspace erase-record --workspace alpha --key $KEY --operator op-1"
$T I-erase-again "the same line again" "host workspace erase-record --workspace alpha --key $KEY --operator op-1"
settle
# the daemon cut the line short: its words
$S/rig/seed.sh a alpha - 6 "R$(date +%S%N)" > /dev/null
DP=$(ps -u $(id -un) -o pid,args | awk '/[e]idnara-host serve/{print $1}'); LP=$(jq -r .pid $S/a/eidnara/run/host-lifecycle.json)
( sleep 0.3; [ "$DP" = "$LP" ] && kill -KILL $DP ) &
CENSUS=no $T R03 "the daemon ends (SIGKILL) 0.3 s behind the line's start" 'host workspace delete-memory --workspace alpha --operator op-1'
wait
export CENSUS=no
ST="the daemon was ended with no stop (SIGKILL); its records stand under the data root"
$T E01 "$ST" 'host workspace show --workspace alpha'
$T E06 "$ST" 'host workspace delete-memory --workspace alpha --operator op-1'
$T E07 "$ST" "$(seedline e07)"
unset CENSUS
$S/rig/host.sh a start < /dev/null > /dev/null
$T R04 "behind the start that followed: the same line again" 'host workspace delete-memory --workspace alpha --operator op-1'
