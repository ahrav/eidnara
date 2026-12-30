#!/usr/bin/env bash
# The TypeScript test files that read the README, and a release build of the prototype to type against (seat h370).
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h370.YO45xI
cd /data/tsw/checkout || exit 1
for pair in "cli src/lib/issue-projects.test.ts" "e2e-tests src/ab-eval/compare.test.ts src/ab-eval/pair.test.ts src/ab-eval/workflow.test.ts src/ab-eval/world.test.ts src/corpus-sessions/census.test.ts src/source-corpus/corpus.test.ts" "opencode-plugin src/config/removed-config-keys.test.ts src/config/configuration-home.test.ts src/shared/host-lifecycle/start-notice.test.ts src/shared/credential-notice.test.ts src/shared/memory-mark-command.test.ts src/shared/opencode-config-dir.test.ts" "pi-plugin src/transform/pi-pass-inputs.test.ts"; do
  set -- $pair; pkg=$1; shift
  echo "== readme tests of $pkg: $( (cd packages/$pkg && bun test "$@" 2>&1) | grep -E '^ *[0-9]+ (pass|fail)' | tr '\n' ' ')"
done
t0=$(date +%s); cargo build --release -p daemon --bin eidnara-host --locked > $S/logs/proto-build.log 2>&1 && echo "== prototype release build ok $(( $(date +%s) - t0 ))s: $(sha256sum target/release/eidnara-host | cut -c1-64)" || echo "== prototype release build FAILED"
mkdir -p $S/proto && cp target/release/eidnara-host $S/proto/eidnara-host
echo done > $S/t/checks2.done
