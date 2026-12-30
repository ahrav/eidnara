#!/bin/bash
# The seat's second pass: the rows that its findings stand on, run again at the pull request's newer head.
S=$(cat /home/tsw/research/outside/scratch-path.txt)
export PATH=/opt/node/line-24/bin:$PATH
cd "$S/eidnara" || exit 9
step=/home/tsw/research/outside/step.sh
$step r01-install 'bun install --frozen-lockfile'
$step r02-fixture 'cargo build -p daemon --example direct_host_fixture --features direct-host-fixture --locked --release'
$step r03-host 'cargo build -p daemon --bin eidnara-host --locked'
$step r04-payload 'bun run payload:dev'
cd packages/e2e-tests || exit 9
W="bun $S/mine/compare-with-scripted-model.ts --harnesses harnesses/opencode.json --workflow $S/mine/workflow.json"
# the documented command with no credential
env -u AWS_PROFILE -u AWS_ACCESS_KEY_ID -u AWS_SECRET_ACCESS_KEY -u AWS_SESSION_TOKEN -u AWS_DEFAULT_PROFILE -u AWS_WEB_IDENTITY_TOKEN_FILE -u AWS_ROLE_ARN -u AWS_CONTAINER_CREDENTIALS_RELATIVE_URI -u AWS_CONTAINER_CREDENTIALS_FULL_URI AWS_SHARED_CREDENTIALS_FILE=/nonexistent/credentials AWS_CONFIG_FILE=/nonexistent/config AWS_EC2_METADATA_DISABLED=true \
  $step r05-no-provider "bun run eval:compare --harnesses harnesses/opencode.json --workflow $S/mine/workflow.json --inputs $S/mine/inputs.json --labels $S/mine/labels.json --out $S/runs/r05"
# the same a second time, the builds now fresh
env -u AWS_PROFILE -u AWS_ACCESS_KEY_ID -u AWS_SECRET_ACCESS_KEY -u AWS_SESSION_TOKEN -u AWS_DEFAULT_PROFILE -u AWS_WEB_IDENTITY_TOKEN_FILE -u AWS_ROLE_ARN -u AWS_CONTAINER_CREDENTIALS_RELATIVE_URI -u AWS_CONTAINER_CREDENTIALS_FULL_URI AWS_SHARED_CREDENTIALS_FILE=/nonexistent/credentials AWS_CONFIG_FILE=/nonexistent/config AWS_EC2_METADATA_DISABLED=true \
  $step r06-no-provider-again "bun run eval:compare --harnesses harnesses/opencode.json --workflow $S/mine/workflow.json --inputs $S/mine/inputs.json --labels $S/mine/labels.json --out $S/runs/r06"
run() { name="$1"; truth="$2"; shift 2; env H304_CHECKOUT="$S/eidnara" H304_TRUTH="$truth" $step "$name" "$*"; }
run r07-tools-guess $S/mine/truth.json "$W --inputs $S/mine/inputs-guess.json --labels $S/mine/labels.json --out $S/runs/r07"
run r08-sandbox $S/mine/truth.json "$W --inputs $S/mine/inputs.json --labels $S/mine/labels.json --kind development --out $S/runs/r08"
run r09-labels-wrong-workflow $S/mine/truth.json "$W --inputs $S/mine/inputs.json --labels $S/mine/labels-wrong-workflow.json --means none --out $S/runs/r09"
run r10-thresholds-not-lowest $S/mine/truth.json "$W --inputs $S/mine/inputs.json --labels $S/mine/labels.json --thresholds $S/mine/thresholds-not-lowest.json --means none --out $S/runs/r10"
rm -rf $S/runs/r05 $S/runs/r06 $S/runs/r07 $S/runs/r09 $S/runs/r10
# with stand-ins for the sandbox: the order of the refusals, then the harness alone, then the whole run
/home/tsw/research/outside/rec.sh r11-record-none $S/h/runs/r11
MEANS=none,keyed,eidnara,eidnara_off /home/tsw/research/outside/rec.sh r12-record-whole $S/h/runs/r12
echo recheck-done
