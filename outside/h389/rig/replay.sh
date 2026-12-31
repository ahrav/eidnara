#!/bin/bash
# replay.sh: the lines of the findings typed with the prototype's eidnara-host (the seat's branch) against the daemon
# of the default branch's build, which stays as it is; the records in out/replay.log.
S=/data/tsw/tmp/h389.lhcnPC; T=$S/rig/t.sh; export LOG=$S/out/replay.log; : > $LOG
export EH=$S/proto/eidnara-host
tip() { env -u EH "$@"; }   # the default branch's program: the daemon's own lifecycle, the gateways, the seeding
tip $S/rig/reset.sh a > /dev/null
for n in $(seq 1 16); do tip timeout 30 $S/rig/gw.sh up n$n a beta > /dev/null; done
ST="prototype's program; sixteen gateways of the neighbour beta are bound"
export CENSUS=no
$T K01p "$ST" 'host workspace show --workspace alpha'
$T K02p "$ST" 'host workspace archive --workspace alpha --operator op-1'
$T K04p "$ST" 'host workspace export --workspace alpha --operator op-1 --to $X/alpha-kp.mem'
$T K05p "$ST" 'host workspace erase-record --workspace alpha --key mem_0123456789abcdef0123456789abcdef --operator op-1'
$T K06p "$ST" 'host workspace delete-memory --workspace alpha --operator op-1'
$T K08p "$ST" 'host status'
for n in $(seq 1 16); do tip timeout 20 $S/rig/gw.sh down n$n > /dev/null 2>&1; done
$T K08q "prototype's program; the sixteen gateways ended" 'host status'
unset CENSUS
sleep 6; tip $S/rig/host.sh a workspace delete-memory --workspace alpha --operator op-1 > /dev/null 2>&1; tip $S/rig/reset.sh a > /dev/null
tip $S/rig/seed.sh a alpha - 6 "Ip$(date +%S%N)" > /dev/null
$S/rig/int.sh I-del-p 0.3 workspace delete-memory --workspace alpha --operator op-1
sleep 6; tip $S/rig/host.sh a workspace delete-memory --workspace alpha --operator op-1 > /dev/null 2>&1; tip $S/rig/reset.sh a > /dev/null
KEY=$(tip $S/rig/host.sh a gateway --seed '{"workspace":"alpha","existing_project":false,"write":{"put":{"name":"int-p-'$(date +%s)'","memory":{"category":"FACT","summary":"zqintp'$(date +%s)' the harbor of alpha opens at nine","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}' | jq -r .object_id)
$S/rig/int.sh I-erase-p 0.3 workspace erase-record --workspace alpha --key $KEY --operator op-1
$S/rig/int.sh I-arch-p 0.005 workspace archive --workspace alpha --operator op-1
sleep 6; tip $S/rig/reset.sh a > /dev/null
export CENSUS=no
chmod 644 $S/a/eidnara/run/connection.json
$T W04p "prototype's program; connection.json is open to group and others (644; the daemon runs)" 'host workspace show --workspace alpha'
chmod 600 $S/a/eidnara/run/connection.json
DP=$(ps -u $(id -un) -o pid,args | awk '/[e]idnara-host serve/{print $1}'); LP=$(jq -r .pid $S/a/eidnara/run/host-lifecycle.json)
[ "$DP" = "$LP" ] && kill -STOP $DP
$T Z03p "prototype's program; the daemon's process is stopped by a signal" 'host workspace delete-memory --workspace alpha --operator op-1'
kill -CONT $DP; sleep 0.5
[ "$DP" = "$LP" ] && kill -KILL $DP; sleep 0.5
$T E02p "prototype's program; the daemon was ended with no stop (SIGKILL)" 'host workspace archive --workspace alpha --operator op-1'
tip $S/rig/host.sh a start < /dev/null > /dev/null; tip $S/rig/host.sh a stop > /dev/null
$T D04p "prototype's program; the daemon was stopped with host stop" 'host workspace export --workspace alpha --operator op-1 --to $X/alpha-dp.mem'
tip $S/rig/host.sh a start < /dev/null > /dev/null
pdigest=$(head -c -1 $S/pin/build/payload-manifest.json | sha256sum | cut -d ' ' -f 1)
EH=$S/pin/build/payload/bin/eidnara-host $S/rig/host.sh c start --payload-dir $S/pin/build --payload-manifest-digest $pdigest < /dev/null > /dev/null
ROOT=c $T V03p "prototype's program; the daemon of release 1's pinned build runs under the root" 'host workspace delete-memory --workspace alpha --operator op-1'
EH=$S/pin/build/payload/bin/eidnara-host $S/rig/host.sh c stop > /dev/null
unset CENSUS
$T C01p "prototype's program; control" 'host workspace show --workspace alpha'
