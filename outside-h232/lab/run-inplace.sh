#!/bin/bash
# run-inplace.sh LAB ROOT [FROM]: copies the state FROM (default state0) to ROOT, starts the lab, runs the start, the in-place expiry and the stop
S=/data/tsw/tmp/h232.s3sLaR
lab=$1; root=$2; from=${3:-state0}
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/lab || exit 1
./mkroot.sh $root $from
CFG='{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'
H232_ACT=inplace H232_TAG=inplace ./start-lab.sh $lab $root "$CFG" "$CFG"
./run-step.sh $lab 01 s01-start.ts 300 300 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab 20 a20-expire-inplace.ts 900 6000
H232_SEARCH_WAIT_MS=3000 ./run-step.sh $lab zz zz-stop.ts 500 300 | tr -d '\n' | cut -c1-300; echo
echo "RUN-INPLACE-DONE $lab $(date -u +%H:%M:%S)"
