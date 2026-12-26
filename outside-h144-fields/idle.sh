#!/usr/bin/env bash
# Seat h144: the position a Find names, read every 30 s on a store that nobody writes. Usage:
#   ROOT=<fresh data root> BUILD=<payload dir of a build that answers as_of> MINUTES=<n> bash idle.sh
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/lib.sh"
host_start > /dev/null || exit 1
touch "$ROOT/eidnara/portable-seeding.marker"
put ws-a fact "the harbor opens at six" > /dev/null
sleep 5
for i in $(seq 0 $((${MINUTES:-10} * 2))); do
    gw_open ws-a || exit 1
    found=$(gw_find harbor)
    gw_close
    printf '%s s: as_of %s\n' "$((i * 30))" "$(printf '%s' "$found" | jq -c '.sources[0].as_of')"
    sleep 30
done
host stop > /dev/null
