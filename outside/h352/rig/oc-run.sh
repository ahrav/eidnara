#!/bin/bash
# One headless run of OpenCode 1.19.6 as a host of a tool server, with no plugin of Eidnara's (seat h352):
#   bash oc-run.sh <cell> <dir> <prompt>
# Its model is the scripted one, by the provider's address in the directory's opencode.json. OC_EXTRA holds further
# arguments, as --continue.
source /data/tsw/tmp/h352.c4lbc3/rig/env.sh
export XDG_DATA_HOME=$S/ocdata
export PATH=$S/oc/node_modules/.bin:$PATH
cell=$1; dir=$2; prompt=$3
echo "$cell" > $S/peer/cell
cd "$dir" || exit 9
mkdir -p $S/out/oc
echo "== $(date -u +%T) [$cell] in $dir: opencode run \"$prompt\""
timeout ${OC_TIMEOUT:-120} opencode run ${OC_EXTRA:-} "$prompt" < /dev/null > $S/out/oc/$cell.out 2> $S/out/oc/$cell.err
rc=$?
sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/oc/$cell.out | grep -v '^\s*$' | cut -c1-300 | head -8
[ -s $S/out/oc/$cell.err ] && { echo "-- stderr:"; sed 's/\x1b\[[0-9;?]*[A-Za-z]//g' $S/out/oc/$cell.err | grep -v '^\s*$' | cut -c1-300 | head -8; }
echo "== $(date -u +%T) [$cell] exit $rc"
