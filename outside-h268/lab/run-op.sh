#!/bin/bash
# run-op.sh LAB MUT: as run-ip.sh (a copy, a start, a stop, the mutation in place, a start), then the documented
# commands on the root as it stands (op20-commands), and the stop.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; mut=$2; root=$lab
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
./mkroot.sh $root state0
CFG=${H268_CFG:-'{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'}
[ -n "$mut" ] && export H268_INPLACE_MUT=/home/tsw/research/outside/h268/lab/muts/$mut.sh
H268_STOP_WAIT_MS=${H268_STOP_WAIT_MS:-5000} ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" "${4:-400}" | tr -d '\n' | cut -c1-${4:-400}; echo; }
step 01 s01-start.ts 300
step 10 ip10-restart.ts 400 600
step 20 op20-commands.ts 400 200
step zz zz-stop.ts 500
./mkstate.sh $root state-$lab
echo "RUN-OP-DONE $lab $(date -u +%H:%M:%S)"
