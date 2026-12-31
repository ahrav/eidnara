#!/usr/bin/env bash
# phases.sh <root> <tip|staged>: on a daemon and a store of its own, a neighbour workspace of 50 records writes one
# statement and makes one Find with its Read every 100 ms, in three phases: alone for 15 s; beside the import of the
# bound's file with its keys (tip: one commit a line into an open target; staged: under the archive, at most 256
# operations a commit); and for 30 s behind it, which for the staged form begins with `workspace restore` (seat h466).
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h466.Y7dddt
root=$1; form=$2
[ "$form" = staged ] && export EH=$S/proto-pkg/payload/bin/eidnara-host
H=$S/rig/host.sh
out=$S/out/phases-$form${SUFFIX:-}; mkdir -p $out; rm -f $out/stop-*
cd $S/rig || exit 1
src=$S/out/run2/source.mem
bun nb.ts $root w-nb 50 > /dev/null
phase() { # <name>: the writer and the reader until the stop file of the phase stands
  bun nbf.ts $root w-nb 50 $1 $out/stop-$1 $out/finds-$1.json > $out/finds-$1.txt &
  bun nbw.ts $root w-nb $1 $out/stop-$1 $out/writes-$1.json > $out/writes-$1.txt
  wait
  echo "$form $1: writes $(cat $out/writes-$1.txt)"
  echo "$form $1: finds  $(cat $out/finds-$1.txt)"
}
(sleep 15; touch $out/stop-alone) & phase alone
if [ "$form" = staged ]; then
  $H $root workspace archive --workspace w-in --operator op-h466 > /dev/null 2>&1
  ( $S/rig/handover.sh $root w-in $src 256 op-h466 ${LEVELS:-} > $out/import.json; touch $out/stop-import ) & phase import
  echo "$form import: $(cat $out/import.json)"
  t0=$(date +%s%N); $H $root workspace restore --workspace w-in --operator op-h466 > /dev/null 2>&1; echo "$form restore: $(( ($(date +%s%N) - t0) / 1000000 )) ms"
else
  if [ "${PROBE:-handover}" = onroute ]; then ( $S/rig/onroute.sh $root w-in 8192 ${GROUP:-1} f001 > $out/import.json; touch $out/stop-import ) & phase import; else ( $S/rig/handover.sh $root w-in $src ${GROUP:-1} - ${LEVELS:-} > $out/import.json; touch $out/stop-import ) & phase import; fi
  echo "$form import: $(cat $out/import.json)"
fi
(sleep ${BEHIND:-30}; touch $out/stop-behind) & phase behind
echo "$form: $($H $root workspace show --workspace w-in 2>/dev/null | head -1); the neighbour: $($H $root workspace show --workspace w-nb 2>/dev/null | head -1)"
