#!/bin/bash
# Seat h375: the repository's own typed walk (packages/e2e-tests/scripts/typed-walk.ts) at given commits of the default
# branch, one after the other, in the seat's one build tree; then the checkout is put back at the tip and built again.
# walk-at.sh <commit>...
S=/data/tsw/tmp/h375.Hpt5ex
export PATH=/opt/node/line-24/bin:$PATH
TIP=225fe36e0c234eeeabdb048f38d3bf2aa530dd73
cd /data/tsw/checkout || exit 1
build() {
  cargo +1.98 build -p daemon --bin eidnara-host --locked &&
  cargo +1.98 build --locked -p portable-conformance --example resumed_task --example reference_client &&
  bun install --frozen-lockfile &&
  bun run --cwd packages/shm-native build &&
  bun run --cwd packages/opencode-plugin build &&
  bun run --cwd packages/e2e-tests ensure:pi-dist
}
for commit in "$@"; do
  log=$S/logs/walk-at-$commit.log
  { date -u +%T; git checkout -q --detach "$commit" && git rev-parse HEAD; } > "$log" 2>&1
  build > "$S/logs/walk-at-$commit.build.log" 2>&1; echo "build exit=$?" >> "$log"
  ( cd packages/e2e-tests && TMPDIR="$S/tw" bun scripts/typed-walk.ts ) >> "$log" 2>&1; echo "typed-walk exit=$?" >> "$log"
  date -u +%T >> "$log"
done
git checkout -q --detach "$TIP"
build > "$S/logs/walk-at-tip-again.build.log" 2>&1; echo "tip build exit=$?" > "$S/logs/walk-at-done.log"
date -u +%T >> "$S/logs/walk-at-done.log"
