#!/bin/bash
# run-refold.sh LAB [MUT]: a copy of state0 with the mutation muts/MUT.sh applied (none: the control), the lab
# started on it, the two folded sessions gone on with until they fold again (f60-refold), the stop.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; mut=$2; root=$lab
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
./mkroot.sh $root state0
[ -n "$mut" ] && { echo "mutation muts/$mut.sh:"; bash muts/$mut.sh $S/$root 2>&1 | sed 's/^/  /'; }
CFG='{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'
H268_STOP_WAIT_MS=5000 ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" "${4:-400}" | tr -d '\n' | cut -c1-${4:-400}; echo; }
step 01 s01-start.ts 300
step 60 f60-refold.ts 900 2500
step zz zz-stop.ts 500
./mkstate.sh $root state-$lab
echo "RUN-REFOLD-DONE $lab $(date -u +%H:%M:%S)"
