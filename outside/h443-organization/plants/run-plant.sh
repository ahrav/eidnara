#!/bin/bash
# run-plant.sh NAME SED-SCRIPT : plants a defect in identity.rs, runs the prototype's tests, restores the file.
set -u
name="$1"; script="$2"
cd /data/tsw/checkout || exit 9
S=/data/tsw/tmp/h443.hxwF8f
export PATH=/opt/node/line-24/bin:$PATH
sed -i -E "$script" crates/portable-gateway/src/identity.rs
git diff --stat -- crates/portable-gateway/src/identity.rs > "$S/plants/$name.diffstat" 2>&1
git diff -- crates/portable-gateway/src/identity.rs > "$S/plants/$name.diff" 2>&1
cargo +1.98 nextest run --profile ci -p portable-gateway --all-features --locked -E 'test(organization)' > "$S/plants/$name.unit.log" 2>&1
echo "unit-exit=$?" >> "$S/plants/$name.unit.log"
if [ "${PLANT_UNIT_ONLY:-0}" = 1 ]; then echo skipped > "$S/plants/$name.org.log"; else cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation -E "test(organization::)" --no-fail-fast > "$S/plants/$name.org.log" 2>&1; fi
echo "org-exit=$?" >> "$S/plants/$name.org.log"
git checkout -- crates/portable-gateway/src/identity.rs
git status --short > "$S/plants/$name.status-after" 2>&1
