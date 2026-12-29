#!/bin/bash
# run-ret.sh LAB: a copy of state0, the lab started on it, the step ret10-retained (two open sessions through two
# erases and a daemon that goes away and comes back), the stop.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; root=$lab
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
./mkroot.sh $root state0
CFG='{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'
H268_STOP_WAIT_MS=5000 ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" "${4:-400}" | tr -d '\n' | cut -c1-${4:-400}; echo; }
step 01 s01-start.ts 300
step 10 ret10-retained.ts 900 4000
step zz zz-stop.ts 500
./mkstate.sh $root state-$lab
echo "RUN-RET-DONE $lab $(date -u +%H:%M:%S)"
