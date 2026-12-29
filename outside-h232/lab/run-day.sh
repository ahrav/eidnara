#!/bin/bash
# run-day.sh LAB ROOT STATE: the simulated day on a fresh data root ROOT, then the readers, the stop, and the stopped
# state gathered under <S>/STATE. H232_CFG is the daemon's and the plugins' user file (default: the session review and
# the store of sources on); H232_NO_SEARCH leaves the search projection out.
S=/data/tsw/tmp/h232.s3sLaR
lab=$1; root=$2; state=$3
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/lab || exit 1
CFG=${H232_CFG:-'{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'}
mkdir -p $S/$root
H232_TAG=day ./start-lab.sh $lab $root "$CFG" "$CFG"
./run-step.sh $lab 01 s01-start.ts 300 300 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab 10 s10-pi.ts 600 200 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab 11 s11-oc.ts 600 200 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab 20 s20-fold.ts 900 200 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab 30 s30-review.ts 900 300 | tr -d '\n' | cut -c1-300; echo
./run-step.sh $lab 50 r50-readers.ts 700 200 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab zz zz-stop.ts 500 300 | tr -d '\n' | cut -c1-300; echo
./mkstate.sh $root $state
echo "RUN-DAY-DONE $lab $(date -u +%H:%M:%S)"
