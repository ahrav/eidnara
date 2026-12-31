#!/bin/bash
# checks.sh: the checks of the prototype's commit, each once (seat h407). Each cargo line names its packages or its test
# targets: a line with --workspace and no --test builds every test program of the workspace, about 190 GB in debug.
export PATH=/opt/node/line-24/bin:$PATH
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h407.idhBxC
run() { # name, command...
  local name=$1; shift; local t0=$(date +%s)
  if "$@" > "$S/t/check.out" 2>&1; then echo "ok   $name ($(( $(date +%s) - t0 )) s): $(grep -E 'Summary|[0-9]+ pass|[0-9]+ fail|test result' $S/t/check.out | tail -2 | tr '\n' ' ' | cut -c1-200)"; else echo "FAIL $name rc=$? ($(( $(date +%s) - t0 )) s)"; tail -25 "$S/t/check.out"; fi
}
run "cargo fmt --check (kernel, daemon, portable-gateway)" cargo fmt -p kernel -p daemon -p portable-gateway --check
run "fixture daemon" cargo build --workspace --all-features --locked --example direct_host_fixture
run "nextest daemon: workspace_lifecycle" cargo nextest run --workspace --all-features --locked -p daemon --test workspace_lifecycle --no-fail-fast
run "nextest daemon: kernel_routes, kernel_read_lifetime, lifecycle_cli, portable_isolation, portable_build" cargo nextest run --workspace --all-features --locked -p daemon --test kernel_routes --test kernel_read_lifetime --test lifecycle_cli --test portable_isolation --test portable_build --no-fail-fast
run "nextest kernel, portable-gateway (their own packages' tests)" cargo nextest run --all-features --locked -p kernel -p portable-gateway --no-fail-fast
run "clippy -D warnings (kernel, daemon, portable-gateway; all targets, all features)" cargo clippy -p kernel -p daemon -p portable-gateway --all-targets --all-features --locked -- -D warnings
run "comment markers" scripts/forbid-comment-markers.sh
run "bun test ./scripts" bun test ./scripts
run "doc anchors against abd710e55c" bun scripts/check-doc-anchors.ts abd710e55c
run "TypeScript tests that read the README" bun test packages/cli/src/lib/issue-projects.test.ts packages/opencode-plugin/src/config/removed-config-keys.test.ts packages/opencode-plugin/src/config/configuration-home.test.ts packages/opencode-plugin/src/shared/host-lifecycle/start-notice.test.ts packages/opencode-plugin/src/shared/credential-notice.test.ts packages/opencode-plugin/src/shared/memory-mark-command.test.ts packages/opencode-plugin/src/shared/opencode-config-dir.test.ts packages/pi-plugin/src/transform/pi-pass-inputs.test.ts
echo "done $(date -u +%H:%M:%S)"
df -h /data/tsw | tail -1
