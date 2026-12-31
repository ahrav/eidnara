#!/bin/bash
# The local checks of seat h447 at its head, timed, each with its exit status.
export PATH=/opt/node/line-24/bin:$PATH
export TMPDIR=/data/tsw/tmp/h447.HNCTOo
cd /data/tsw/checkout || exit 1
git rev-parse HEAD
run() { local s=$(date +%s); "$@" > "$TMPDIR/check-step.log" 2>&1; local e=$?; echo "exit=$e seconds=$(( $(date +%s) - s )) :: $*"; grep -E '^test result|passed|failed' "$TMPDIR/check-step.log" | tail -4; if [ $e -ne 0 ]; then tail -30 "$TMPDIR/check-step.log"; fi; }
run cargo fmt --check
run scripts/forbid-comment-markers.sh
run cargo clippy -p portable-gateway -p portable-conformance -p daemon --all-targets --all-features --locked -- -D warnings
run cargo test -p portable-gateway --locked
run cargo test -p portable-conformance --locked
run cargo test -p daemon --test portable_gateway --locked
run cargo test -p daemon --test portable_build --locked
run cargo test -p daemon --lib --locked kernel_routes::read
run cargo test -p daemon --lib --locked kernel_routes::chain
run bun scripts/check-doc-anchors.ts
echo done
