#!/bin/sh
# Seat h384: the named files under a named route with the bindings built as a route's are, both ways; then the unit
# tests named named_files and principal both ways. No source is edited while this runs.
S=/data/tsw/tmp/h384.u1ikzx
cd /data/tsw/checkout || exit 1
export CARGO_INCREMENTAL=0
cargo test --locked -p daemon --lib outside_h384 -- --nocapture > $S/named-tip.log 2>&1; echo "named tip: $?" > $S/named2.progress
EIDNARA_H384_NAMED=1 cargo test --locked -p daemon --lib outside_h384 -- --nocapture > $S/named-own.log 2>&1; echo "named own: $?" >> $S/named2.progress
cargo test --locked -p daemon --lib named_files > $S/named-tests-tip.log 2>&1; echo "named tests tip: $?" >> $S/named2.progress
EIDNARA_H384_NAMED=1 cargo test --locked -p daemon --lib named_files > $S/named-tests-own.log 2>&1; echo "named tests own: $?" >> $S/named2.progress
EIDNARA_H384_NAMED=1 cargo test --locked -p daemon --lib principal > $S/principal-tests-own.log 2>&1; echo "principal tests own: $?" >> $S/named2.progress
cargo test --locked -p daemon --lib principal > $S/principal-tests-tip.log 2>&1; echo "principal tests tip: $?" >> $S/named2.progress
touch $S/named2.done
