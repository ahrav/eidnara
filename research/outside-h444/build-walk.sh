#!/bin/bash
# usage: build-walk.sh <name> <eidnara-host program> <directory that holds data/, cfg/ and logs/> <start arguments...>
# Outside seat h444: the retention walk, in its mode for a build that serves no pointer source, over a real build under a
# data root and a configuration directory of the seat's own. It starts the daemon, walks one gateway, searches the data
# root and the logs while the daemon runs, stops the daemon, sees `status` read stopped, and searches again.
export PATH=/opt/node/line-24/bin:$PATH
here=/data/tsw/checkout/research/outside-h444
name=$1; bin=$2; at=$3; shift 3
mkdir -p "$at/logs"
# WALK_DEV=1 adds the two settings with which the daemon crate's own tests start a build over a development payload.
dev=(); [ "$WALK_DEV" = 1 ] && dev=(EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1)
host() { env XDG_DATA_HOME="$at/data" XDG_CONFIG_HOME="$at/cfg" "${dev[@]}" "$bin" "$@"; }
host start "$@" < /dev/null > "$at/logs/start.out" 2> "$at/logs/start.err"; echo "start exit $?"
host status > "$at/logs/status-running.out" 2>&1; echo "status: $(jq -r .state "$at/logs/status-running.out" 2>/dev/null)"
env XDG_DATA_HOME="$at/data" XDG_CONFIG_HOME="$at/cfg" bun $here/retention-walk.ts --unserved "$at/data" "$bin" gateway > $here/runs/build-walk-$name-running.tsv 2> "$at/logs/gateway.err"; echo "walk exit $?"
bun $here/retention-walk.ts --unserved "$at/logs" --scan > $here/runs/build-walk-$name-logs.tsv 2>&1; echo "scan of the logs exit $?"
host stop > "$at/logs/stop.out" 2>&1; echo "stop exit $?"
host status > "$at/logs/status-stopped.out" 2>&1; echo "status: $(jq -r .state "$at/logs/status-stopped.out" 2>/dev/null)"
bun $here/retention-walk.ts --unserved "$at/data" --scan > $here/runs/build-walk-$name-stopped.tsv 2>&1; echo "scan of the data root behind the stop exit $?"
(cd "$at" && find data logs -type f -printf '%s\t%p\n' | sort -k2) > $here/runs/build-walk-$name-files.tsv
