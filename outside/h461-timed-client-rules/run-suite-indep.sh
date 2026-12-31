#!/bin/sh
# Runs the published release set through the three seats' clients on the suite's five roads, as run-suite.sh does for
# the reference and the planted programs. Usage: run-suite-indep.sh <target dir> <out dir> <dir of the clients> [mode...]
# The mode release-place needs H461_PINNED_HOST, H461_PINNED_PAYLOAD and H461_PINNED_DIGEST, as suite-run says.
set -u
target="$1"; out="$2"; clients="$3"; shift 3
modes="${*:-scripted-plain scripted-varied release release-varied release-place}"
suite="$target/debug/suite-run"
PATH="/opt/node/line-24/bin:$PATH"; export PATH
mkdir -p "$out"
for mode in $modes; do
    "$suite" "$out" indep-h133 "$mode" -- bun run "$clients/outside/h133-usability/client/filter.ts"
    "$suite" "$out" indep-h325 "$mode" -- bun run "$clients/outside-h325/src/filter.ts"
    "$suite" "$out" indep-h414 "$mode" -- bun run "$clients/outside/h414/second/filter.ts"
    "$suite" "$out" indep-h414-ends-with-gateway "$mode" --env H414_END_WITH_GATEWAY=1 -- bun run "$clients/outside/h414/second/filter.ts"
done
