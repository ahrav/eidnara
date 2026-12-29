#!/bin/bash
# run-act.sh LAB ROOT ACT [FROM]: copies the state FROM (default state0, the day's end) to the root ROOT, starts the lab
# LAB on it, runs the start, the act, the readers and the stop, gathers the stopped state under <S>/state-LAB and scans it.
# H232_AGE_DAYS sets the copy's stamps back first; H232_RM_INDEX removes the search files of the copy first.
S=/data/tsw/tmp/h232.s3sLaR
lab=$1; root=$2; act=$3; from=${4:-state0}
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside/lab || exit 1
./mkroot.sh $root $from
if [ -n "$H232_AGE_DAYS" ]; then bun /home/tsw/research/outside/tools/age.ts $S/$root/d $H232_AGE_DAYS; fi
if [ "$H232_RM_INDEX" = 1 ]; then rm -rf $S/$root/d/search-families $S/$root/d/search-lifecycle; echo "removed search-families and search-lifecycle of $root"; fi
if [ "$H232_RM_INDEX" = families ]; then rm -rf $S/$root/d/search-families; echo "removed search-families of $root"; fi
if [ "$H232_RM_INDEX" = eidnara-alone ]; then rm -rf $S/$root/d/search-families $S/$root/d/search-lifecycle $S/$root/d/search-admission $S/$root/d/.eidnara-coordination; echo "kept eidnara (and OpenCode's own directory) alone of $root"; fi
if [ "$H232_RM_INDEX" = all ]; then rm -rf $S/$root/d/search-families $S/$root/d/search-lifecycle $S/$root/d/eidnara/lifecycle/generations $S/$root/d/eidnara/lifecycle/search-profile.json; echo "removed search-families, search-lifecycle, the seed and search-profile.json of $root"; fi
CFG=${H232_CFG:-'{"memory_reviewer":{"enabled":true,"model":"amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0"},"source_capture":{"enabled":true}}'}
H232_ACT=$act H232_TAG=$act ./start-lab.sh $lab $root "$CFG" "$CFG"
./run-step.sh $lab 01 s01-start.ts 300 400 | tr -d '\n' | cut -c1-300; echo
./run-step.sh $lab 10 a10-act.ts 1200 300 | tr -d '\n' | cut -c1-300; echo
./run-step.sh $lab 50 r50-readers.ts 700 200 | tr -d '\n' | cut -c1-200; echo
./run-step.sh $lab zz zz-stop.ts 500 300 | tr -d '\n' | cut -c1-300; echo
./mkstate.sh $root state-$lab
bun /home/tsw/research/outside/tools/scan.ts $S/state-$lab $lab
echo "RUN-ACT-DONE $lab $(date -u +%H:%M:%S)"
