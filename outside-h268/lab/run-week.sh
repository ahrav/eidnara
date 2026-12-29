#!/bin/bash
# run-week.sh LAB ROOT STATE: the scripted week on a fresh data root ROOT, then the readers, the stop, and the stopped
# state gathered under <S>/STATE. H268_CFG is the daemon's and the plugins' user file (default: the session review and
# the store of sources on); H268_NO_SEARCH leaves the search projection out.
S=/data/tsw/tmp/h268.CwYOBU
lab=$1; root=$2; state=$3
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/h268/lab || exit 1
CFG=${H268_CFG:-'{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'}
mkdir -p $S/$root
./start-lab.sh $lab $root "$CFG" "$CFG"
step() { ./run-step.sh $lab "$1" "$2" "$3" 400 | tr -d '\n' | cut -c1-400; echo; }
step 01 s01-start.ts 300
step 10 w10-first.ts 900
step 20 w20-fold.ts 900
step 30 w30-days.ts 900
step 40 w40-review.ts 900
step 50 w50-supersede.ts 600
step 60 w60-projectb.ts 600
step 70 w70-deletes.ts 900
step 80 r50-readers.ts 1200
step zz zz-stop.ts 500
./mkstate.sh $root $state
echo "RUN-WEEK-DONE $lab $(date -u +%H:%M:%S)"
