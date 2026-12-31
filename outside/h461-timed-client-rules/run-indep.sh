#!/bin/sh
# Runs the timed tester against three clients that earlier outside seats wrote from the published documents alone,
# each a program under Bun that speaks the contract on both sides. Usage: run-indep.sh <target dir> <out dir> <dir>
# where <dir> holds the three seats' files as `git archive` of their branches gives them:
#   outside/h133-usability/client/   of eid-outside/eid-1/outside-h133-usability (1e3d509d6e)
#   outside-h325/src/                of eid-outside/eid-1/outside-h325-usability (e9238e822f)
#   outside/h414/second/filter.ts    of eid-outside/eid-1/outside-h414-usability (c21f778683)
set -u
target="$1"; out="$2"; clients="$3"
tester="$target/debug/timed-tester"
PATH="/opt/node/line-24/bin:$PATH"; export PATH
mkdir -p "$out"
"$tester" run "$out" indep-h133 --jobs 48 -- bun run "$clients/outside/h133-usability/client/filter.ts"
"$tester" run "$out" indep-h325 --jobs 48 -- bun run "$clients/outside-h325/src/filter.ts"
"$tester" run "$out" indep-h414 --jobs 48 -- bun run "$clients/outside/h414/second/filter.ts"
"$tester" run "$out" indep-h414-ends-with-gateway --jobs 48 -- env H414_END_WITH_GATEWAY=1 bun run "$clients/outside/h414/second/filter.ts"
