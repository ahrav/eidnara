#!/usr/bin/env bash
# Seat h144: a store restored from a copy and written on. Does a Read of the key and revision that a caller holds
# from before the restore answer `content` with other content? Usage:
#   ROOT=<fresh data root> BUILD=<payload dir> bash restored-pair.sh
set -u
HERE=$(cd "$(dirname "$0")" && pwd)
. "$HERE/lib.sh"
W=$(mktemp -d "${TMPDIR:-/tmp}/h144-pair.XXXXXX")

host_start > /dev/null || exit 1
touch "$ROOT/eidnara/portable-seeding.marker"
PUT=$(put ws-a fact "the harbor opens at six")
ID=$(printf '%s' "$PUT" | jq -r .object_id) REVISION=$(printf '%s' "$PUT" | jq -r .revision) # the pair the seeding printed

host stop > /dev/null
rm -rf "$ROOT.copy" && cp -a "$ROOT" "$ROOT.copy" # the backup
host_start > /dev/null

correct ws-a "$ID" "$REVISION" "the harbor opens at seven" > /dev/null
gw_open ws-a || exit 1
gw_find harbor > "$W/before.find"
KEY=$(jq -r '.results[0].key' "$W/before.find") REV=$(jq -r '.results[0].revision' "$W/before.find")
gw_read "$KEY" "$REV" > "$W/before.read" # what the caller holds from here on
gw_close
printf 'before the restore, Find: %s\nbefore the restore, Read of %s at %s: %s\n' "$(cat "$W/before.find")" "$KEY" "$REV" "$(cat "$W/before.read")"

host stop > /dev/null
rm -rf "$ROOT.lost" && mv "$ROOT" "$ROOT.lost" && cp -a "$ROOT.copy" "$ROOT" # the restore
host_start > /dev/null

correct ws-a "$ID" "$REVISION" "the harbor opens at nine" > /dev/null
gw_open ws-a || exit 1
gw_find harbor > "$W/after.find"
gw_read "$KEY" "$REV" > "$W/after.read" # the pair the caller holds, read again
gw_close
host stop > /dev/null
printf 'behind the restore, Find: %s\nbehind the restore, Read of %s at %s: %s\n' "$(cat "$W/after.find")" "$KEY" "$REV" "$(cat "$W/after.read")"

if [ "$(jq -r .outcome "$W/after.read")" = content ] && ! cmp -s "$W/before.read" "$W/after.read"; then
    echo "FOUND: the Read of the key and revision the caller holds answers content, and other content than it held"
    rm -rf "$W"
    exit 1
fi
echo "not found: the Read of the pair the caller holds answers $(jq -r .outcome "$W/after.read")"
rm -rf "$W"
