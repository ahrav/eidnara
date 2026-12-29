#!/bin/bash
# stop-all.sh: asks each lineage driver to end (SIGTERM to the pid in its own pid file; the driver ends its
# OpenCode and runs the launcher's stop), waits up to two minutes for each, then runs the launcher's stop
# for every lineage root.
K=/data/tsw/tmp/h260.FVfAD5/k
P=/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host
for N in 0 1 2 3 4 5 6 7 8; do
    [ -f "$K/L$N.pid" ] || continue
    PID=$(cat "$K/L$N.pid")
    if [ -d "/proc/$PID" ] && grep -q lineage.ts "/proc/$PID/cmdline" 2>/dev/null; then kill -TERM "$PID"; fi
done
for N in 0 1 2 3 4 5 6 7 8; do
    [ -f "$K/L$N.pid" ] || continue
    PID=$(cat "$K/L$N.pid")
    for _ in $(seq 1 240); do [ -d "/proc/$PID" ] || break; sleep 0.5; done
    B=$K/L$N
    [ -d "$B/d" ] || continue
    printf 'L%s: ' "$N"
    env -i PATH=/usr/bin:/bin XDG_DATA_HOME="$B/d" XDG_CONFIG_HOME="$B/cfg" XDG_CACHE_HOME="$B/cache" HOME="$B/home" TMPDIR="$B/t" \
        EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 "$P" stop | cut -c1-110
done
