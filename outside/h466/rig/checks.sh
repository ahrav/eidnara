#!/usr/bin/env bash
# checks.sh: the test targets that the prototype's change can reach, one cargo command at a time (seat h466).
cd /data/tsw/checkout || exit 1
S=/data/tsw/tmp/h466.Y7dddt
export TMPDIR=$S/t
for step in "cargo nextest run --profile ci -p portable-gateway --all-features --locked" "cargo nextest run --profile ci -p daemon --all-features --locked --test workspace_lifecycle" "cargo nextest run --profile ci -p daemon --all-features --locked --test portable_gateway"; do
  echo "== $step: start $(date -u +%H:%M:%S)"
  $step > "$S/out/check-step.log" 2>&1; rc=$?
  grep -E "Summary|FAIL \[|error\[|error:" "$S/out/check-step.log" | head -20
  echo "== rc=$rc end $(date -u +%H:%M:%S)"
done
echo done > "$S/checks.done"
