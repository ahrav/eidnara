#!/bin/sh
# Runs the tree's doors D1, D4, D5, D6 as an engineer types them and keeps what each printed (outside seat h381).
# usage: doors.sh <label>
label=$1
R=$HOME/research/outside/h381/$label
mkdir -p "$R"
cd /data/tsw/checkout || exit 1
rm -f target/tmp/portable-build-report.json
( time cargo test --locked -p portable-conformance --test release ) > "$R/D1-release.txt" 2>&1
echo "exit $?" >> "$R/D1-release.txt"
( time cargo test --locked -p portable-conformance --no-fail-fast ) > "$R/D4-portable-conformance.txt" 2>&1
echo "exit $?" >> "$R/D4-portable-conformance.txt"
( time cargo test --locked -p daemon --test portable_build ) > "$R/D5-portable-build.txt" 2>&1
echo "exit $?" >> "$R/D5-portable-build.txt"
if [ -f target/tmp/portable-build-report.json ]; then cp target/tmp/portable-build-report.json "$R/D5-portable-build-report.json"; else echo "no report file" > "$R/D5-no-report-file.txt"; fi
( time cargo test --locked -p daemon --test portable_gateway ) > "$R/D6-portable-gateway.txt" 2>&1
echo "exit $?" >> "$R/D6-portable-gateway.txt"
echo done > "$R/doors.done"
