#!/bin/bash
# usage: build-ill.sh <name> <eidnara-host program> <directory that holds data/ and cfg/> <start arguments...>
# Outside seat h444: ill-walk.ts over a real build under a data root and a configuration directory of the seat's own:
# start, one gateway of ill-formed lines, a search while the daemon runs, stop, status, a search again.
export PATH=/opt/node/line-24/bin:$PATH
here=/data/tsw/checkout/research/outside-h444
name=$1; bin=$2; at=$3; shift 3
mkdir -p "$at/logs"
dev=(); [ "$WALK_DEV" = 1 ] && dev=(EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1)
host() { env XDG_DATA_HOME="$at/data" XDG_CONFIG_HOME="$at/cfg" "${dev[@]}" "$bin" "$@"; }
host start "$@" < /dev/null > "$at/logs/start.out" 2> "$at/logs/start.err"; echo "start exit $?"
env XDG_DATA_HOME="$at/data" XDG_CONFIG_HOME="$at/cfg" bun $here/ill-walk.ts "$at/data" "$at/logs" "$bin" gateway > $here/runs/build-ill-$name-running.tsv 2> "$at/logs/ill-walk.err"; echo "walk exit $?"
host stop > "$at/logs/stop.out" 2>&1; echo "stop exit $?"
host status > "$at/logs/status-stopped.out" 2>&1; echo "status: $(jq -r .state "$at/logs/status-stopped.out" 2>/dev/null)"
bun $here/ill-walk.ts "$at/data" "$at/logs" --scan > $here/runs/build-ill-$name-stopped.tsv 2>&1; echo "search behind the stop exit $?"
cp "$at/logs/gateway-ill.err" $here/runs/build-ill-$name-gateway.err
