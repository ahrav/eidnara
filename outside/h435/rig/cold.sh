#!/bin/bash
# cold.sh: the neighbour's first complete Find behind a start from files that are NOT in the page cache, in the two
# layouts. The data roots stand on xfs with reflink: `cp -a --reflink=always` gives a copy whose bytes are on the
# device and whose pages no process has read (seat h287's way to a cold file). Three copies a root; each is started,
# asked by first.ts and removed. The start of a copied root checks its whole payload generation first, in both layouts.
#   shared: B and A (N records, deleted until `done`) in one root (cs<run>)
#   each:   B alone in its root (cb<run>)
# usage: cold.sh <run-name> <N records of A>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
RUN="$1"; N="$2"
OUT="$S/out/cold-$RUN"; mkdir -p "$OUT"; rm -f "$OUT"/*
cd "$S" || exit 1
probe() { # <root-name> <label>
  local i s e
  for i in 1 2 3; do
    cp -a --reflink=always "$S/$1" "$S/$1-c$i"
    s=$(now_ms)
    "$H" "$1-c$i" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" > /dev/null 2>&1
    e=$(now_ms)
    bun rig/first.ts "$1-c$i" ws-b "$MB" "$2-$i" | jq -c --argjson start_ms "$((e - s))" --arg kernel "$(stat -c %s "$S/$1-c$i/eidnara/context/kernel/kernel.sqlite")" '. + {start_ms:$start_ms, kernel_bytes:($kernel|tonumber)}' >> "$OUT/cold.jsonl"
    "$H" "$1-c$i" stop > /dev/null 2>&1
    rm -rf "$S/$1-c$i"
  done
}
start_root "cb$RUN" && seed_b "cb$RUN" && quiet "cb$RUN" seeded && "$H" "cb$RUN" stop > /dev/null
start_root "cs$RUN" && seed_b "cs$RUN"
bun rig/seed.ts "cs$RUN" ws-a "$MA" 0 "$N" 8 "$OUT/seed-a.txt" > "$OUT/seed.json"
quiet "cs$RUN" written
"$H" "cs$RUN" stop > /dev/null
probe "cs$RUN" "shared, A holds its records, cold"
"$H" "cs$RUN" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" > /dev/null 2>&1
sleep 2
delete_until_done "cs$RUN" ws-a
quiet "cs$RUN" deleted
"$H" "cs$RUN" stop > /dev/null
probe "cs$RUN" "shared, A deleted, cold"
probe "cb$RUN" "each, B's own root, cold"
rm -rf "$S/cs$RUN" "$S/cb$RUN"
jq -c '[.label,.start_ms,.first_complete_ms,.tries,.outcomes,.kernel_bytes]' "$OUT/cold.jsonl"
echo "cold $RUN done"
