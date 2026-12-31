#!/bin/bash
# checks2.sh: behind the last change of the prototype's commit (two lines of one test, for clippy): the checks that the
# change can move, each once, and the TypeScript tests that read the README, each from its own package (seat h407).
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h407.idhBxC
run() { # name, command...
  local name=$1; shift; local t0=$(date +%s)
  if "$@" > "$S/t/check.out" 2>&1; then echo "ok   $name ($(( $(date +%s) - t0 )) s): $(grep -E 'Summary|[0-9]+ pass|[0-9]+ fail|test result' $S/t/check.out | tail -2 | tr '\n' ' ' | cut -c1-200)"; else echo "FAIL $name rc=$? ($(( $(date +%s) - t0 )) s)"; tail -25 "$S/t/check.out"; fi
}
run "cargo fmt --check (kernel, daemon, portable-gateway)" cargo fmt -p kernel -p daemon -p portable-gateway --check
run "clippy -D warnings (kernel, daemon, portable-gateway; all targets, all features)" cargo clippy -p kernel -p daemon -p portable-gateway --all-targets --all-features --locked -- -D warnings
run "nextest daemon: workspace_lifecycle" cargo nextest run --workspace --all-features --locked -p daemon --test workspace_lifecycle --no-fail-fast
run "comment markers" scripts/forbid-comment-markers.sh
run "doc anchors against abd710e55c" bun scripts/check-doc-anchors.ts abd710e55c
run "README tests of packages/cli" bun test --cwd packages/cli src/lib/issue-projects.test.ts
run "README tests of packages/opencode-plugin" bun test --cwd packages/opencode-plugin src/config/removed-config-keys.test.ts src/config/configuration-home.test.ts src/shared/host-lifecycle/start-notice.test.ts src/shared/credential-notice.test.ts src/shared/memory-mark-command.test.ts src/shared/opencode-config-dir.test.ts
run "README tests of packages/pi-plugin" bun test --cwd packages/pi-plugin src/transform/pi-pass-inputs.test.ts
run "README tests of packages/e2e-tests (ab-eval)" bun test --cwd packages/e2e-tests src/ab-eval/compare.test.ts src/ab-eval/pair.test.ts src/ab-eval/workflow.test.ts src/ab-eval/world.test.ts
echo "done $(date -u +%H:%M:%S)"
df -h /data/tsw | tail -1
