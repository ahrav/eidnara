#!/bin/bash
# reach.sh: a version 2 binding of B that reaches A's memory under a second source name, in the two layouts.
# usage: reach.sh <run-name>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
RUN="$1"; OUT="$S/out/reach-$RUN"; mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl; cd "$S" || exit 1
start_root "qs$RUN" && seed_b "qs$RUN" && bun rig/seed.ts "qs$RUN" ws-a "$MA" 0 50 4 "$OUT/seed-a-shared.txt" >> "$OUT/seeds.jsonl"
start_root "qb$RUN" && seed_b "qb$RUN"
start_root "qa$RUN" && bun rig/seed.ts "qa$RUN" ws-a "$MA" 0 50 4 "$OUT/seed-a-each.txt" >> "$OUT/seeds.jsonl"
bun rig/reach.ts "qs$RUN" ws-b ws-a "u${MB}0000007" "u${MA}0000007" shared >> "$OUT/reach.jsonl"
bun rig/reach.ts "qb$RUN" ws-b ws-a "u${MB}0000007" "u${MA}0000007" each >> "$OUT/reach.jsonl"
for r in "qs$RUN" "qb$RUN" "qa$RUN"; do "$H" "$r" stop > /dev/null; rm -rf "$S/$r"; done
cat "$OUT/reach.jsonl"
