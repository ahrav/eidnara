#!/usr/bin/env bash
# Under the masked keys: the values that every control run holds (so they are no clock and no random id), and which of
# them the other run lacks. A value that follows the content would be one of these.
# usage: stable.sh MASK.keys OTHER.set CONTROL1.set CONTROL2.set ...
set -euo pipefail
export LC_ALL=C
mask=$1; other=$2; shift 2
tmp=$(mktemp -d "${TMPDIR:-/tmp}/h362-stable.XXXXXX")
masked() { join -t $'\t' "$1" "$mask" | sort; }
masked "$1" > "$tmp/stable"; shift
for control in "$@"; do masked "$control" > "$tmp/next"; comm -12 "$tmp/stable" "$tmp/next" > "$tmp/both"; mv "$tmp/both" "$tmp/stable"; done
masked "$other" > "$tmp/other"
echo "stable values under masked keys: $(wc -l < "$tmp/stable"); of them missing in the other run: $(comm -23 "$tmp/stable" "$tmp/other" | wc -l)"
comm -23 "$tmp/stable" "$tmp/other" | cut -c1-200 | head -5
rm -rf "$tmp"
