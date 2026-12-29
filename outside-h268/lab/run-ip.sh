#!/bin/bash
# run-ip.sh LAB [MUT]: an equal copy of state0 under the root LAB, the lab started on it (which rebuilds the copy's
# search projection once), then the daemon stopped, the mutation muts/MUT.sh applied where the root lies (none: the
# control of a restart in place), the daemon started again on the same root, the readers, the stop.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; mut=$2; root=$lab
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
./mkroot.sh $root ${H268_FROM:-state0}
CFG=${H268_CFG:-'{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'}
[ -n "$mut" ] && export H268_INPLACE_MUT=/home/tsw/research/outside/h268/lab/muts/$mut.sh
H268_SEARCH_WAIT_MS=${H268_SEARCH_WAIT_MS:-120000} H268_STOP_WAIT_MS=${H268_STOP_WAIT_MS:-20000} ./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" "${4:-400}" | tr -d '\n' | cut -c1-${4:-400}; echo; }
step 01 s01-start.ts 300
step 10 ip10-restart.ts 400 3000
step 80 r50-readers.ts 1500
step zz zz-stop.ts 500
./mkstate.sh $root state-$lab
echo "RUN-IP-DONE $lab $(date -u +%H:%M:%S)"
