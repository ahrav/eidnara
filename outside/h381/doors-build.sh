#!/bin/sh
# Runs the doors that hold a build of the tip, D5 and D6, and the joint lanes as the CI's profile runs them (outside seat h381).
label=$1
R=$HOME/research/outside/h381/$label
mkdir -p "$R"
cd /data/tsw/checkout || exit 1
rm -f target/tmp/portable-build-report.json
( time cargo test --locked -p daemon --test portable_build ) > "$R/D5-portable-build.txt" 2>&1
echo "exit $?" >> "$R/D5-portable-build.txt"
if [ -f target/tmp/portable-build-report.json ]; then cp target/tmp/portable-build-report.json "$R/D5-portable-build-report.json"; else echo "no report file" > "$R/D5-no-report-file.txt"; fi
( time cargo test --locked -p daemon --test portable_gateway ) > "$R/D6-portable-gateway.txt" 2>&1
echo "exit $?" >> "$R/D6-portable-gateway.txt"
( time cargo nextest run --profile ci --locked -p daemon -p portable-conformance -E '(binary(portable_build) & (test(every_case_file) | test(shared_cases) | test(every_case_of_version_2))) | binary(release) | binary(shared_cases) | (binary_id(daemon::portable_gateway) & test(/^conformance::every_case/))' ) > "$R/D7-nextest-ci.txt" 2>&1
echo "exit $?" >> "$R/D7-nextest-ci.txt"
echo done > "$R/doors.done"
