#!/usr/bin/env bash
# Seat h144: the gateway's own time of a Find and of a Read, as its log line states it (`duration_us`), for two
# builds' gateways beside one daemon: sessions of N requests each, the builds in turn. Usage:
#   ROOT=<fresh data root> BUILD=<payload dir of the daemon> A=<payload dir> B=<payload dir> OUT=<dir> bash timing.sh
set -u
: "${OUT:?set OUT}" "${A:?set A}" "${B:?set B}"
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/lib.sh"
N=${N:-200} SESSIONS=${SESSIONS:-3} NOTES=${NOTES:-300} # LIMIT is the Find's limit, 8 unless set
mkdir -p "$OUT"

host_start > /dev/null || exit 1
touch "$ROOT/eidnara/portable-seeding.marker"
for i in $(seq 1 "$NOTES"); do put ws-a "note-$i" "note number $i about the ferry and the harbor" > /dev/null; done

session() { # session <name> <payload dir>: N Finds and N Reads through one gateway of that build
    local name=$1 key rev found i
    GWBIN="$2/payload/bin/eidnara-host" GWLOG="$OUT/$name.log"
    : > "$GWLOG"
    gw_open ws-a || exit 1
    found=$(gw_find ferry)
    key=$(printf '%s' "$found" | jq -r '.results[0].key') rev=$(printf '%s' "$found" | jq -r '.results[0].revision')
    for i in $(seq 1 "$N"); do
        gw_ask "{\"find\":{\"request_id\":\"f-$i\",\"handle\":\"$HANDLE\",\"query\":\"ferry\",\"sources\":[\"memory\"],\"limit\":${LIMIT:-8},\"deadline_ms\":5000}}" > /dev/null
        gw_ask "{\"read\":{\"request_id\":\"r-$i\",\"handle\":\"$HANDLE\",\"source\":\"memory\",\"key\":\"$key\",\"revision\":$rev,\"deadline_ms\":5000}}" > /dev/null
    done
    gw_close
    sleep 0.3 # the gateway's last log lines
    for kind in f r; do
        jq -r --arg kind "$kind" 'select(.event == "answered" and (.request_id | startswith($kind + "-"))) | .duration_us' "$GWLOG" |
            sort -n | awk -v name="$name" -v kind="$kind" '{ v[NR] = $1 } END { printf "%s %s n=%d median_us=%d p90_us=%d\n", name, (kind == "f" ? "find" : "read"), NR, v[int((NR + 1) / 2)], v[int(NR * 0.9)] }'
    done
}

for round in $(seq 1 "$SESSIONS"); do
    session "a-$round" "$A"
    session "b-$round" "$B"
done | tee "$OUT/sessions.txt"
host stop > /dev/null
