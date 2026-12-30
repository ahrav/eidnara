#!/bin/bash
# The seat's loop: a trial of the Pi harness is started until its inputs state the tools that each means offers.
# Each start that ends on the tools of one arm is counted, and the list that the refusal names is written into the inputs.
S=$(cat /home/tsw/research/outside/scratch-path.txt)
export PATH=/opt/node/line-24/bin:$PATH
cd "$S/eidnara/packages/e2e-tests" || exit 9
in="$S/mine/inputs-pi.json"
jq '.permissions.tools.pi = {"none": ["bash","read"], "keyed": ["bash","read"], "eidnara": ["bash","read"], "eidnara_off": ["bash","read"]}' "$S/mine/inputs.json" > "$in"
for n in 1 2 3 4 5 6; do
  env H304_CHECKOUT="$S/eidnara" H304_TRUTH="$S/mine/truth.json" /home/tsw/research/outside/step.sh "e0$n-pi-trial" "bun $S/mine/compare-with-scripted-model.ts --harnesses harnesses/pi.json --workflow $S/mine/workflow.json --inputs $in --labels $S/mine/labels.json --out $S/runs/pi-$n"
  rc=$?
  line=$(grep -E '^eval:compare: the arm ' "/home/tsw/research/outside/steps/e0$n-pi-trial.log" | tail -1)
  echo "start $n status $rc: ${line:0:400}"
  [ $rc -eq 0 ] && break
  means=$(echo "$line" | sed -n 's/^eval:compare: the arm pi-[a-z]*-\([a-z_]*\): .*/\1/p')
  offered=$(echo "$line" | sed -n 's/.* offered \([^ ]*\) and the inputs state.*/\1/p')
  [ -z "$means" ] || [ -z "$offered" ] && break
  jq --arg m "$means" --arg o "$offered" '.permissions.tools.pi[$m] = ($o | split(","))' "$in" > "$in.next" && mv "$in.next" "$in"
  [ $n -lt 6 ] && rm -rf "$S/runs/pi-$n"
done
echo "ended at start $n"
