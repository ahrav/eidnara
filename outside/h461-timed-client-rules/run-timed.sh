#!/bin/sh
# Runs the timed tester against the reference client's filter, the planted filter with no fault, each planted fault and
# a pass-through that is no client at all. Usage: run-timed.sh <target dir> <out dir>
set -u
target="$1"; out="$2"
tester="$target/debug/timed-tester"
reference="$target/debug/examples/client_filter"
planted="$target/debug/planted-filter"
mkdir -p "$out"
"$tester" run "$out" reference --jobs 48 -- "$reference"
"$tester" run "$out" planted-none --jobs 48 -- "$planted"
for fault in no_own_unavailable no_grace late_unavailable fixed_request_id any_id needs_line_feed no_line_bound \
    drops_lines_behind_end takes_unoffered_version dies_behind_end clock_behind_write; do
    "$tester" run "$out" "planted-$fault" --jobs 48 -- env "H461_FAULT=$fault" "$planted"
done
"$tester" run "$out" passthrough --jobs 48 -- env
