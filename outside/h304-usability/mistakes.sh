#!/bin/bash
# The seat's rows of a first-time operator's mistakes in the files, each a trial with the scripted model.
S=$(cat /home/tsw/research/outside/scratch-path.txt)
export PATH=/opt/node/line-24/bin:$PATH
cd "$S/eidnara/packages/e2e-tests" || exit 9
W="bun $S/mine/compare-with-scripted-model.ts --harnesses harnesses/opencode.json --workflow $S/mine/workflow.json"
run() { name="$1"; truth="$2"; shift 2; env H304_CHECKOUT="$S/eidnara" H304_TRUTH="$truth" /home/tsw/research/outside/step.sh "$name" "$*"; }
run k01-kind-typo $S/mine/truth.json "$W --inputs $S/mine/inputs.json --labels $S/mine/labels.json --kind held-out --out $S/runs/k01"
run k02-labels-wrong-workflow $S/mine/truth.json "$W --inputs $S/mine/inputs.json --labels $S/mine/labels-wrong-workflow.json --means none --out $S/runs/k02"
run k03-thresholds-not-lowest $S/mine/truth.json "$W --inputs $S/mine/inputs.json --labels $S/mine/labels.json --thresholds $S/mine/thresholds-not-lowest.json --means none --out $S/runs/k03"
run k04-short-deadline $S/mine/truth.json "$W --inputs $S/mine/inputs-short-deadline.json --labels $S/mine/labels.json --means none --out $S/runs/k04"
run k05-stored-nothing $S/mine/truth-no-captures.json "$W --inputs $S/mine/inputs.json --labels $S/mine/labels.json --means none,eidnara --out $S/runs/k05"
run k06-claude-code $S/mine/truth.json "bun $S/mine/compare-with-scripted-model.ts --harnesses harnesses/claude-code.json --workflow $S/mine/workflow.json --inputs $S/mine/inputs.json --labels $S/mine/labels.json --means none --out $S/runs/k06"
echo all-done
