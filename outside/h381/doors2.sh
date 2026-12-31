#!/bin/sh
# Runs the tree's doors D1, D4, D5, D6 and the joint lanes under the CI's nextest profile on the prototype, and keeps
# what each printed and what each left under target/tmp (outside seat h381).
# usage: doors2.sh <label> [skip-d4]
label=$1
R=$HOME/research/outside/h381/$label
mkdir -p "$R/kept"
cd /data/tsw/checkout || exit 1
rm -f target/tmp/*.json
( time cargo test --locked -p portable-conformance --test release ) > "$R/D1-release.txt" 2>&1
echo "exit $?" >> "$R/D1-release.txt"
if [ "$2" != skip-d4 ]; then
  ( time cargo test --locked -p portable-conformance --no-fail-fast ) > "$R/D4-portable-conformance.txt" 2>&1
  echo "exit $?" >> "$R/D4-portable-conformance.txt"
fi
( time cargo test --locked -p daemon --test portable_build ) > "$R/D5-portable-build.txt" 2>&1
echo "exit $?" >> "$R/D5-portable-build.txt"
( time cargo test --locked -p daemon --test portable_gateway ) > "$R/D6-portable-gateway.txt" 2>&1
echo "exit $?" >> "$R/D6-portable-gateway.txt"
cp target/tmp/*.json "$R/kept/" 2>/dev/null
ls -l target/tmp/*.json > "$R/kept/listing.txt" 2>&1
rm -f target/tmp/*.json
( time cargo nextest run --profile ci --locked -p daemon -p portable-conformance --test portable_build --test portable_gateway --test release --test shared_cases -E '(binary(portable_build) & (test(every_case_file) | test(shared_cases) | test(every_case_of_version_2))) | binary(release) | binary(shared_cases) | (binary_id(daemon::portable_gateway) & test(/^conformance::every_case/))' ) > "$R/D7-nextest-ci.txt" 2>&1
echo "exit $?" >> "$R/D7-nextest-ci.txt"
ls -l target/tmp/*.json > "$R/kept/listing-after-nextest.txt" 2>&1
echo done > "$R/doors.done"
