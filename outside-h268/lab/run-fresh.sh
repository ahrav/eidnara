#!/bin/bash
# run-fresh.sh LAB ROOT STATE: a root that was never rebuilt and never restarted: the daemon started on an empty
# root, day 1 of the week alone (two sessions, no erase, no operator's rebuild), the stop, and the stopped state
# gathered under <S>/STATE.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; root=$2; state=$3
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
CFG='{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'
mkdir -p $S/$root
H268_STOP_WAIT_MS=60000 ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" 400 | tr -d '\n' | cut -c1-400; echo; }
step 01 s01-start.ts 300
step 10 w10-first.ts 900
step zz zz-stop.ts 500
./mkstate.sh $root $state
echo "RUN-FRESH-DONE $lab $(date -u +%H:%M:%S)"
