#!/bin/bash
# cold2.sh: the neighbour's first complete Find behind a start whose Kernel store is NOT in the page cache, in place.
# cold.sh copies the whole root, and the start of a copied root checks its payload for 3.8 s, during which the store's
# open runs; so there the store's own read does not show. Here the root stays where it is and only the store's file is
# made cold: with the daemon stopped, kernel.sqlite is replaced by a clone of itself (`cp -p --reflink=always`, then a
# rename), whose bytes are on the device and whose pages nothing has read (fincore: 0 pages). Three cold starts and
# three warm ones a state.
#   shared: B and A (N records) in one root (ks<run>): with A's records standing, and behind A's delete
#   each:   B alone in its root (kb<run>)
# usage: cold2.sh <run-name> <N records of A>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
RUN="$1"; N="$2"
OUT="$S/out/cold2-$RUN"; mkdir -p "$OUT"; rm -f "$OUT"/*
cd "$S" || exit 1
probe() { # <root-name> <label> <cold|warm>
  local i s e k="$S/$1/eidnara/context/kernel/kernel.sqlite" pages
  for i in 1 2 3; do
    if [ "$3" = cold ]; then cp -p --reflink=always "$k" "$k.clone" && mv "$k.clone" "$k"; fi
    pages=$(fincore -n -o PAGES "$k" | tr -d ' ')
    s=$(now_ms)
    "$H" "$1" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" > /dev/null 2>&1
    e=$(now_ms)
    bun rig/first.ts "$1" ws-b "$MB" "$2, $3-$i" | jq -c --argjson start_ms "$((e - s))" --argjson pages "$pages" --arg kernel "$(stat -c %s "$k")" '. + {start_ms:$start_ms, pages_in_core_before:$pages, kernel_bytes:($kernel|tonumber)}' >> "$OUT/cold2.jsonl"
    "$H" "$1" stop > /dev/null 2>&1
  done
}
start_root "kb$RUN" && seed_b "kb$RUN" && quiet "kb$RUN" seeded && "$H" "kb$RUN" stop > /dev/null
start_root "ks$RUN" && seed_b "ks$RUN"
bun rig/seed.ts "ks$RUN" ws-a "$MA" 0 "$N" 8 "$OUT/seed-a.txt" > "$OUT/seed.json"
quiet "ks$RUN" written
"$H" "ks$RUN" stop > /dev/null
probe "ks$RUN" "shared, A holds its records" warm
probe "ks$RUN" "shared, A holds its records" cold
"$H" "ks$RUN" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" > /dev/null 2>&1
sleep 2
delete_until_done "ks$RUN" ws-a
quiet "ks$RUN" deleted
"$H" "ks$RUN" stop > /dev/null
probe "ks$RUN" "shared, A deleted" warm
probe "ks$RUN" "shared, A deleted" cold
probe "kb$RUN" "each, B's own root" warm
probe "kb$RUN" "each, B's own root" cold
rm -rf "$S/ks$RUN" "$S/kb$RUN"
jq -c '[.label,.start_ms,.first_complete_ms,.tries,.outcomes,.pages_in_core_before,.kernel_bytes]' "$OUT/cold2.jsonl"
echo "cold2 $RUN done"
