#!/bin/sh
# Seat h384: the last runs, on the tree of commit 977545a06a. No source is edited while this runs.
S=/data/tsw/tmp/h384.u1ikzx
cd /data/tsw/checkout || exit 1
SET="--test principal_records --test evidence_holder --test claim_sources --test kernel_routes --test workspace_lifecycle --test portable_isolation --test attestation_verifier_attest --test portable_gateway"
git rev-parse HEAD > $S/final.progress; git status --short >> $S/final.progress
cargo nextest run --locked -p daemon $SET --no-fail-fast > $S/tests-tip2.log 2>&1; echo "tests tip: $?" >> $S/final.progress
EIDNARA_H384_FLOOR=born cargo nextest run --locked -p daemon $SET --no-fail-fast > $S/tests-born.log 2>&1; echo "tests born: $?" >> $S/final.progress
EIDNARA_H384_FLOOR=cite cargo nextest run --locked -p daemon $SET --no-fail-fast > $S/tests-cite.log 2>&1; echo "tests cite: $?" >> $S/final.progress
EIDNARA_H384_FLOOR=all cargo nextest run --locked -p daemon $SET --no-fail-fast > $S/tests-all.log 2>&1; echo "tests all: $?" >> $S/final.progress
EIDNARA_H384_NAMED=1 cargo nextest run --locked -p daemon $SET --no-fail-fast > $S/tests-named.log 2>&1; echo "tests named: $?" >> $S/final.progress
: > $S/timing.log
TIME="cargo test --locked -p daemon --test principal_records outside_h384_the_time -- --ignored --nocapture"
for round in 1 2 3 4 5; do
  $TIME 2>&1 | grep '^H384T' >> $S/timing.log
  $TIME 2>&1 | grep '^H384T' | sed 's/floor=unset/floor=unset(again)/' >> $S/timing.log
  EIDNARA_H384_FLOOR=cite $TIME 2>&1 | grep '^H384T' >> $S/timing.log
  EIDNARA_H384_FLOOR=all $TIME 2>&1 | grep '^H384T' >> $S/timing.log
  EIDNARA_H384_FLOOR=born $TIME 2>&1 | grep '^H384T' >> $S/timing.log
done
echo "timing: done" >> $S/final.progress
cargo nextest run --locked -p daemon --lib --no-fail-fast > $S/lib-tip.log 2>&1; echo "lib tip: $?" >> $S/final.progress
EIDNARA_H384_FLOOR=born cargo nextest run --locked -p daemon --lib --no-fail-fast > $S/lib-born.log 2>&1; echo "lib born: $?" >> $S/final.progress
EIDNARA_H384_NAMED=1 cargo nextest run --locked -p daemon --lib --no-fail-fast > $S/lib-named.log 2>&1; echo "lib named: $?" >> $S/final.progress
cargo nextest run --locked -p kernel --no-fail-fast > $S/kernel-tests.log 2>&1; echo "kernel tests: $?" >> $S/final.progress
touch $S/final.done
