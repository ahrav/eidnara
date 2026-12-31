#!/bin/sh
# Runs the published release set through the reference client's filter, the planted filter with no fault, each planted
# fault and a pass-through. Usage: run-suite.sh <target dir> <out dir> [mode...], with the modes of suite-run; with
# none, the suite's scripted provider as sent and varied. The mode release-place needs H461_PINNED_HOST,
# H461_PINNED_PAYLOAD and H461_PINNED_DIGEST, as suite-run says.
set -u
target="$1"; out="$2"; shift 2
modes="${*:-scripted-plain scripted-varied}"
suite="$target/debug/suite-run"
reference="$target/debug/examples/client_filter"
planted="$target/debug/planted-filter"
mkdir -p "$out"
for mode in $modes; do
    "$suite" "$out" reference "$mode" -- "$reference"
    "$suite" "$out" planted-none "$mode" -- "$planted"
    for fault in no_own_unavailable no_grace late_unavailable fixed_request_id any_id needs_line_feed no_line_bound \
        drops_lines_behind_end takes_unoffered_version dies_behind_end clock_behind_write; do
        "$suite" "$out" "planted-$fault" "$mode" --env "H461_FAULT=$fault" -- "$planted"
    done
    "$suite" "$out" passthrough "$mode" -- env
done
