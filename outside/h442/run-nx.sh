#!/bin/bash
# Outside seat h442: one planted defect against the daemon's tests, run as the CI job runs them
# (cargo nextest, profile ci, each test a process of its own), for the package `daemon` alone.
# usage: run-nx.sh <defect-name|baseline> [full]
# Without "full" the run leaves out the binaries that run alone for minutes and tell nothing of
# the transform or of capture's provenance (the filter below); "full" runs the whole package.
S=$(cat ~/research/outside/h442-scratch-path.txt)
D="$1"; MODE="${2:-short}"
R=/data/tsw/checkout
L="$S/logs/$D"
mkdir -p "$L"
cd "$R" || exit 2
FILTER='not (binary(search_projection_soak) | binary(portable_build) | binary(lifecycle_status_query) | binary(lifecycle_cli) | binary(portable_gateway_full_volume_log) | binary(finish_behind_a_refused_log_write) | binary(host_power_cut_states) | (binary_id(daemon::portable_gateway) & test(/^at_the_daemons_bound_/)))'
if [ "$D" != baseline ]; then
    git apply --check "$S/work/defects/$D.patch" || { echo "patch does not apply" >&2; exit 2; }
    git apply "$S/work/defects/$D.patch"
fi
t0=$(date +%s.%N)
nice -n 10 cargo test --locked -p daemon --no-run -j 64 > "$L/build-$MODE.log" 2>&1
bcode=$?
t1=$(date +%s.%N)
printf '%s\t%s\t%s\t%.1f\t%s\n' "$D" "cargo-build-tests" "$bcode" "$(echo "$t1 - $t0" | bc)" "0" >> "$S/work/results.tsv"
if [ "$bcode" = 0 ]; then
    if [ "$MODE" = full ]; then
        nice -n 10 cargo nextest run --profile ci --locked -p daemon --cargo-quiet > "$L/nextest-$MODE.log" 2>&1
    else
        nice -n 10 cargo nextest run --profile ci --locked -p daemon --cargo-quiet -E "$FILTER" > "$L/nextest-$MODE.log" 2>&1
    fi
    code=$?
    t2=$(date +%s.%N)
    fails=$(grep -cE '^\s+(FAIL|TIMEOUT|SIGABRT|SIGSEGV) ' "$L/nextest-$MODE.log")
    printf '%s\t%s\t%s\t%.1f\t%s\n' "$D" "nextest-daemon-$MODE" "$code" "$(echo "$t2 - $t1" | bc)" "$fails" >> "$S/work/results.tsv"
fi
if [ "$D" != baseline ]; then git apply -R "$S/work/defects/$D.patch"; fi
echo "done $D $MODE" > "$L/done-$MODE"
