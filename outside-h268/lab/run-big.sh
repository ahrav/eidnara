#!/bin/bash
# run-big.sh LAB ROOT STATE N: a copy of state0, the lab started on it, N memories seeded through the gateway's
# seeding mode, the wait for the search projection, the stop, and the stopped state gathered under <S>/STATE.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; root=$2; state=$3; n=$4
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
./mkroot.sh $root state0
CFG='{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'
H268_SEED_PROJECT=$H268_SEED_PROJECT H268_SEED_N=$n H268_STOP_WAIT_MS=120000 ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" "${4:-400}" | tr -d '\n' | cut -c1-${4:-400}; echo; }
step 01 s01-start.ts 300
step 30 seed30-many.ts 1500 1500
step zz zz-stop.ts 500
./mkstate.sh $root $state
echo "RUN-BIG-DONE $lab $(date -u +%H:%M:%S)"
