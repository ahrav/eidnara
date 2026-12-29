#!/bin/bash
# run-open.sh LAB ROOT ACT [FROM]: a copy of the state FROM, the lab, the step o10 (sessions open through the act), the stop
S=/data/tsw/tmp/h232.s3sLaR
lab=$1; root=$2; act=$3; from=${4:-state0}
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/lab || exit 1
./mkroot.sh $root $from
CFG=${H232_CFG:-'{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'}
H232_OPEN_ACT=$act H232_TAG=open ./start-lab.sh $lab $root "$CFG" "$CFG"
./run-step.sh $lab 01 s01-start.ts 300 300 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab o10 o10-open.ts 900 400 | tr -d '\n' | cut -c1-400; echo
./run-step.sh $lab zz zz-stop.ts 500 300 | tr -d '\n' | cut -c1-200; echo
./mkstate.sh $root state-$lab
echo "RUN-OPEN-DONE $lab $(date -u +%H:%M:%S)"
