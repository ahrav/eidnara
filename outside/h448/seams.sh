#!/usr/bin/env bash
# The outside seat h448, part 3: the tree's lanes over the case directories as they stand in the checkout, with the
# arrangement of the caller in place. usage: seams.sh <id> <target dir>; run from anywhere inside the checkout.
# Lanes: L1 the conformance crate's tests, every target; L2 the daemon crate's portable_build; L3 its portable_gateway;
# L4 the holder of the fault registry. L1 to L3 run side by side, as the baseline did once to show that it stays green so.
set -u
ID=$1; TARGET=$2
HERE=$(cd "$(dirname "$0")" && pwd); ROOT=$(cd "$HERE/../.." && pwd)
OUT="$HERE/records/seams/$ID"; mkdir -p "$OUT"
cd "$ROOT"
git status --short -- crates/portable-conformance crates/daemon/tests release crates/eval-core > "$OUT/arrangement.txt"
(CARGO_TARGET_DIR="$TARGET" cargo test --locked -p portable-conformance --no-fail-fast > "$OUT/L1.log" 2>&1; echo "exit=$?" >> "$OUT/L1.log") &
(CARGO_TARGET_DIR="$TARGET" cargo test --locked -p daemon --test portable_build > "$OUT/L2.log" 2>&1; echo "exit=$?" >> "$OUT/L2.log") &
(CARGO_TARGET_DIR="$TARGET" cargo test --locked -p daemon --test portable_gateway > "$OUT/L3.log" 2>&1; echo "exit=$?" >> "$OUT/L3.log") &
(PATH=/opt/node/line-24/bin:$PATH bun test scripts/fault-cases.test.ts > "$OUT/L4.log" 2>&1; echo "exit=$?" >> "$OUT/L4.log") &
wait
{
  for lane in L1 L2 L3; do
    passed=$(grep -E '^test result' "$OUT/$lane.log" | sed -E 's/.* ([0-9]+) passed.*/\1/' | paste -sd+ | bc)
    failed=$(grep -E '^test result' "$OUT/$lane.log" | sed -E 's/.* ([0-9]+) failed.*/\1/' | paste -sd+ | bc)
    targets=$(grep -c -E '^test result: FAILED' "$OUT/$lane.log")
    printf '%s\tpassed=%s\tfailed=%s\tfailing targets=%s\t%s\n' "$lane" "$passed" "$failed" "$targets" "$(grep '^exit=' "$OUT/$lane.log")"
  done
  printf 'L4\t%s\t%s\n' "$(grep -E '^ *[0-9]+ (pass|fail)' "$OUT/L4.log" | tr -s ' \n' ' ')" "$(grep '^exit=' "$OUT/L4.log")"
} > "$OUT/summary.txt"
# the failed tests of each lane, each with the first line of its panic
for lane in L1 L2 L3; do
  grep -E '^test .* FAILED$' "$OUT/$lane.log" | sed -E 's/^test (.*) \.\.\. FAILED$/\1/' | sort > "$OUT/$lane.failed.txt"
done
cat "$OUT/summary.txt"
