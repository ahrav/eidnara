#!/usr/bin/env bash
# The checks of the prototype commit (seat h370): the export's tests, clippy for the two crates, the README's tests.
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h370.YO45xI
cd /data/tsw/checkout || exit 1
run() { local name=$1; shift; local t0=$(date +%s); echo "== $name: start $(date -u +%H:%M:%S)"; if "$@" > "$S/logs/check-$name.log" 2>&1; then echo "== $name: ok $(( $(date +%s) - t0 ))s: $(grep -E '^test result|pass$| pass| fail' "$S/logs/check-$name.log" | tail -3 | tr '\n' ' ')"; else echo "== $name: FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -25 "$S/logs/check-$name.log"; fi; }
run lifecycle cargo test --locked -p daemon --test workspace_lifecycle
run gateway-unit cargo test --locked -p portable-gateway
run clippy cargo clippy --locked -p portable-gateway -p daemon --all-targets -- -D warnings
run scripts bun test ./scripts
run markers scripts/forbid-comment-markers.sh
echo done > $S/t/checks.done
