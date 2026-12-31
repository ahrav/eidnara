#!/bin/bash
# The local checks of seat h399 over what its branch touches, timed.
cd /data/tsw/checkout || exit 1
export TMPDIR=/data/tsw/tmp/h399.KoT2bN
export PATH=/opt/node/line-24/bin:$PATH
run() { local s=$(date +%s); "$@" > "$TMPDIR/check.out" 2>&1; local e=$?; echo "exit=$e seconds=$(( $(date +%s) - s )) :: $*"; grep -E "^test result|passed|failed|error" "$TMPDIR/check.out" | tail -4; }
run cargo fmt --check
run scripts/forbid-comment-markers.sh
run cargo clippy --locked -p portable-conformance --all-targets -- -D warnings
run cargo clippy --locked -p daemon --test portable_build --test portable_gateway -- -D warnings
run cargo test --locked -p portable-conformance
run cargo test --locked -p daemon --test portable_build
run cargo test --locked -p daemon --test portable_gateway resumed
run bun run --cwd packages/e2e-tests typecheck
run bun run --cwd packages/e2e-tests lint
run bun test packages/e2e-tests/scripts/typed-walk.test.ts
run bun scripts/check-doc-anchors.ts origin/main
echo checks-done
