#!/bin/bash
# rec.sh <step name> <out dir> [more arguments of eval:compare...] : one run of record of the seat's kit, with stand-ins
# for the sandbox. H (the home), W (workflow), L (labels), T (thresholds), HARNESS, MEANS and NODEPATH can be set by the caller.
S=$(cat /home/tsw/research/outside/scratch-path.txt)
name="$1"; out="$2"; shift 2
H="${H:-$S/h}"
W="${W:-$H/mine/workflow.json}"; L="${L:-$H/mine/labels.json}"; T="${T:-$H/mine/thresholds.json}"
HARNESS="${HARNESS:-harnesses/opencode.json}"; MEANS="${MEANS:-none}"
export PATH="${NODEPATH-/opt/node/line-24/bin:}$PATH"
cd "$S/eidnara/packages/e2e-tests" || exit 9
env HOME="$H" RUSTUP_HOME=/home/tsw/.rustup CARGO_HOME=/home/tsw/.cargo H304_STAND_INS="$S/stand-ins" \
  H304_CHECKOUT="$S/eidnara" H304_TRUTH="$S/mine/truth.json" \
  /home/tsw/research/outside/step.sh "$name" "bun $S/mine/compare-with-scripted-model.ts --harnesses $HARNESS --workflow $W --inputs ${INPUTS:-$S/mine/inputs.json} --labels $L --thresholds $T --kind development --payload-manifest $S/eidnara/packages/host-linux-x64-gnu/payload-manifest.json --means $MEANS --out $out $*"
