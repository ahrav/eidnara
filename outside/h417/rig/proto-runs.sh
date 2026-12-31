#!/bin/bash
# Seat h339: the prototype's runs of the isolation target: on a real build's daemon with a user tier (three times), on
# a real build's daemon without one, and on the fixture daemon.
S=/data/tsw/tmp/h417.vJHEAt
cd /data/tsw/checkout || exit 9
run() { name=$1; shift; mkdir -p $S/t; ( env TMPDIR=$S/t "$@" cargo +1.98 nextest run --profile ci -p daemon --all-features --locked --test portable_isolation --success-output final > $S/logs/proto-$name.log 2>&1; echo "rc=$?" >> $S/logs/proto-$name.log ); }
run tier-1 PORTABLE_ISOLATION_DAEMON=build PORTABLE_ISOLATION_USER_TIER=1
run tier-2 PORTABLE_ISOLATION_DAEMON=build PORTABLE_ISOLATION_USER_TIER=1
run tier-3 PORTABLE_ISOLATION_DAEMON=build PORTABLE_ISOLATION_USER_TIER=1
run build PORTABLE_ISOLATION_DAEMON=build
run fixture PORTABLE_ISOLATION_NONE=1
touch $S/logs/proto-runs.done
