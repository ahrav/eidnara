#!/bin/bash
# run-emb.sh LAB: a copy of state0 started, stopped, started again where it lies (no mutation), and the family's
# vectors watched from that second start on, with no session running.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; root=$lab
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
./mkroot.sh $root state0
CFG='{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'
H268_INPLACE_SETTLE_MS=0 H268_STOP_WAIT_MS=5000 ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" "${4:-400}" | tr -d '\n' | cut -c1-${4:-400}; echo; }
step 01 s01-start.ts 300
step 10 ip10-restart.ts 400 300
step 20 emb20-watch.ts 400 3000
step zz zz-stop.ts 500
echo "RUN-EMB-DONE $lab $(date -u +%H:%M:%S)"
