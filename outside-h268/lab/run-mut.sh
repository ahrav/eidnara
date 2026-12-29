#!/bin/bash
# run-mut.sh LAB [FROM]: an equal copy of the stopped state FROM (default state0, the week's end) under the root LAB,
# the mutation muts/LAB.sh applied to the copy with no daemon on it (no file of that name: the control), then the lab
# LAB started on it, the readers, the stop, the stopped state gathered under <S>/state-LAB.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; from=${2:-state0}; root=${H268_ROOT_NAME:-$lab}
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
./mkroot.sh $root $from
if [ -f muts/$lab.sh ]; then
  echo "mutation muts/$lab.sh:"; bash muts/$lab.sh $S/$root 2>&1 | sed 's/^/  /'
else
  echo "no mutation (a control)"
fi
( cd $S/$root/d && find . -path ./opencode -prune -o -path ./harness-closures -prune -o -type f -printf '%s %p\n' | sort -k2 ) > $S/files-before-$lab.txt
CFG=${H268_CFG:-'{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'}
H268_SEARCH_WAIT_MS=${H268_SEARCH_WAIT_MS:-120000} H268_STOP_WAIT_MS=${H268_STOP_WAIT_MS:-20000} ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" 400 | tr -d '\n' | cut -c1-400; echo; }
step 01 s01-start.ts 300
step 80 r50-readers.ts 1500
step zz zz-stop.ts 500
./mkstate.sh $root state-$lab
( cd $S/state-$lab/d && find . -path ./opencode -prune -o -path ./harness-closures -prune -o -type f -printf '%s %p\n' | sort -k2 ) > $S/files-after-$lab.txt
echo "RUN-MUT-DONE $lab $(date -u +%H:%M:%S)"
