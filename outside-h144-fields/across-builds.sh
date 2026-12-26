#!/usr/bin/env bash
# Seat h144: a pair that a caller holds from one build, read on another build over the same data root. Usage:
#   ROOT=<fresh data root> OLD=<payload dir> NEW=<payload dir> bash across-builds.sh
set -u
: "${OLD:?set OLD}" "${NEW:?set NEW}"
HERE=$(cd "$(dirname "$0")" && pwd)
BUILD=$OLD
. "$HERE/lib.sh"
use() { BUILD=$1 BIN="$1/payload/bin/eidnara-host"; }

host_start > /dev/null || exit 1
touch "$ROOT/eidnara/portable-seeding.marker"
put ws-a fact "the harbor opens at six" > /dev/null
put ws-a other "the ferry leaves at noon" > /dev/null
gw_open ws-a || exit 1
found=$(gw_find harbor)
KEY=$(printf '%s' "$found" | jq -r '.results[0].key') REV=$(printf '%s' "$found" | jq -r '.results[0].revision')
held=$(gw_read "$KEY" "$REV")
gw_close
host stop > /dev/null
printf 'the first build, Find: %s\nthe first build, Read at %s: %s\n' "$found" "$REV" "$held"

use "$NEW"
host_start > /dev/null || { echo "the second build did not start on the first build's data root"; exit 1; }
gw_open ws-a || exit 1
again=$(gw_read "$KEY" "$REV")
printf 'the second build, Read of the held pair at %s: %s\n' "$REV" "$again"
NAMED=$(printf '%s' "$again" | jq -r '.revision // empty')
if [ "$(printf '%s' "$again" | jq -r .outcome)" = changed ]; then
    followed=$(gw_read "$(printf '%s' "$again" | jq -r .key)" "$NAMED")
    printf 'the second build, Read at the revision it names: %s\n' "$followed"
fi
printf 'the second build, Find: %s\n' "$(gw_find harbor)"
gw_close
host stop > /dev/null
