#!/usr/bin/env bash
# Seat h144: a store restored from a copy and written on serves a key and revision that a caller holds with
# other content, and no member of an answer differs. Usage:
#   ROOT=<fresh data root> BUILD=<payload dir> bash restored-pair.sh
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/lib.sh"
W=$(mktemp -d "${TMPDIR:-/tmp}/h144-pair.XXXXXX")

ask() { # ask <name>: one gateway, one Find for "harbor", one Read of its first result
    gw_open ws-a || exit 1
    gw_find harbor > "$W/$1.find"
    gw_read "$(jq -r '.results[0].key' "$W/$1.find")" "$(jq -r '.results[0].revision' "$W/$1.find")" > "$W/$1.read"
    gw_close
    printf '%s Find: %s\n%s Read: %s\n' "$1" "$(cat "$W/$1.find")" "$1" "$(cat "$W/$1.read")"
}

host_start > /dev/null || exit 1
touch "$ROOT/eidnara/portable-seeding.marker"
ID=$(put ws-a fact "the harbor opens at six" | jq -r .object_id)

host stop > /dev/null
rm -rf "$ROOT.copy" && cp -a "$ROOT" "$ROOT.copy" # the backup
host_start > /dev/null

correct ws-a "$ID" 1 "the harbor opens at seven" > /dev/null
ask before # what the caller holds: the key at revision 2 is "the harbor opens at seven"

host stop > /dev/null
rm -rf "$ROOT.lost" && mv "$ROOT" "$ROOT.lost" && cp -a "$ROOT.copy" "$ROOT" # the restore
host_start > /dev/null

correct ws-a "$ID" 1 "the harbor opens at nine" > /dev/null
ask after
host stop > /dev/null

if cmp -s "$W/before.find" "$W/after.find" && ! cmp -s "$W/before.read" "$W/after.read"; then
    echo "FOUND: the two Finds answer the same bytes, and the Read of the same key and revision answers other content"
    rm -rf "$W"
    exit 1
fi
echo "not found: the answers tell the two stores apart"
rm -rf "$W"
