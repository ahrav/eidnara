#!/usr/bin/env bash
# Seat h144: one query through `eidnara-host gateway` over the states a store can be in.
# For each state it keeps the Find's answer, the Read of the pair the caller holds, `host status`, the raw
# `host.status` kernel block and `search status` under OUT/<state>.*.json. Usage:
#   ROOT=<data root> BUILD=<payload dir> PROBE=<host_status_probe> OUT=<dir> bash states.sh
set -u
: "${OUT:?set OUT}" "${PROBE:?set PROBE}"
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/lib.sh"
mkdir -p "$OUT"
GWLOG="$OUT/gateway.log"
QUERY=harbor
now_ms() { date +%s%3N; }

# The kernel block of the raw host.status, from a sample taken after `since` (ms); the host samples every 30 s
# and polls its health every 30 s, so the wait is up to about a minute. WAIT_SAMPLE=0 takes the block as it stands.
kernel_block() {
    local since=$1 out tries=0
    while :; do
        out=$(env XDG_DATA_HOME="$ROOT" XDG_CONFIG_HOME="$CFG" HOME="$HOMEDIR" "$PROBE" "$ROOT/eidnara/run/connection.json" 2>/dev/null |
            jq -c '{health, kernel: .metrics.components.context.metrics.kernel}')
        if [ "${WAIT_SAMPLE:-1}" = 0 ] || [ "$(printf '%s' "$out" | jq -r "(.kernel.sampled_at_ms // 0) > $since")" = true ]; then
            printf '%s\n' "$out"
            return 0
        fi
        tries=$((tries + 1))
        [ "$tries" -lt 40 ] || { printf '%s\n' "$out"; return 0; }
        sleep 3
    done
}

# observe <state>: the caller's view (a Find, and a Read of the pair it holds) and the operator's view.
observe() {
    local state=$1 since
    since=$(now_ms)
    gw_open ws-a || return 1
    gw_find "$QUERY" > "$OUT/$state.find.json"
    if [ -n "${HELD_KEY:-}" ]; then
        gw_read "$HELD_KEY" "$HELD_REV" > "$OUT/$state.read.json"
    fi
    gw_close
    host status > "$OUT/$state.status.json" 2> "$OUT/$state.status.err"
    host search status > "$OUT/$state.search.json" 2>&1
    kernel_block "$since" > "$OUT/$state.kernel.json"
    printf '%s %s\n' "$state" "$(cat "$OUT/$state.find.json")"
}

hold() { # the caller keeps the first result's pair, and the content a Read answers for it
    HELD_KEY=$(jq -r '.results[0].key' "$OUT/$1.find.json")
    HELD_REV=$(jq -r '.results[0].revision' "$OUT/$1.find.json")
    gw_open ws-a && gw_read "$HELD_KEY" "$HELD_REV" > "$OUT/$1.held.json" && gw_close
    printf 'held after %s: %s %s %s\n' "$1" "$HELD_KEY" "$HELD_REV" "$(jq -c '.content.summary' "$OUT/$1.held.json")"
}

many() { # many <workspace> <prefix> <count>
    local i
    for i in $(seq 1 "$3"); do put "$1" "$2-$i" "note $2 number $i about the ferry" > /dev/null || return 1; done
}

host_start > "$OUT/start.json" || { cat "$OUT/start.json"; exit 1; }
touch "$ROOT/eidnara/portable-seeding.marker"
FACT=$(put ws-a fact "the harbor opens at six")
FACT_ID=$(printf '%s' "$FACT" | jq -r .object_id) FACT_REV=$(printf '%s' "$FACT" | jq -r .revision)
many ws-a base 3
many ws-b base 3

observe level
hold level
observe level-again

put ws-a one "the ferry leaves at noon" > /dev/null
observe one-write

many ws-a hundred 100
observe hundred-writes

many ws-b foreign 100
observe hundred-foreign-writes

# A copy of the data root, taken with the daemon stopped: the backup the last states restore.
host stop > "$OUT/stop-1.json"
rm -rf "$ROOT.copy" && cp -a "$ROOT" "$ROOT.copy"
host_start > "$OUT/start-2.json"
observe restarted

correct ws-a "$FACT_ID" "$FACT_REV" "the harbor opens at seven" > "$OUT/correct-1.out"
observe corrected
hold corrected

host search rebuild > "$OUT/search-rebuild.out" 2>&1
observe rebuild-asked

host search disable > "$OUT/search-disable.out" 2>&1
observe disabled
many ws-a late 5
observe disabled-five-writes

# The restore: the daemon stopped, the data root replaced by the copy, the daemon started.
host stop > "$OUT/stop-2.json"
rm -rf "$ROOT.lost" && mv "$ROOT" "$ROOT.lost" && cp -a "$ROOT.copy" "$ROOT"
host_start > "$OUT/start-3.json"
observe restored

# The restored store is written on: the same fact corrected to other words.
correct ws-a "$FACT_ID" "$FACT_REV" "the harbor opens at nine" > "$OUT/correct-2.out"
many ws-a after 120
observe restored-written

host stop > "$OUT/stop-3.json"
echo done > "$OUT/done"
