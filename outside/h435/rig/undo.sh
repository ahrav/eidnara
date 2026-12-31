#!/bin/bash
# undo.sh: a delete of A taken back by the one way the README names ("No command brings it back; an older copy of the
# store does, if you put it back"), in the two layouts, and what the neighbour B holds afterwards.
#   shared: one root (us<run>) holds A and B; the older copy is a copy of that root.
#   each:   A's root (ua<run>) and B's root (ub<run>); the older copy is a copy of A's root alone.
# Steps: B 201 records, A 300; stop, copy, start; B writes 10 more; A is deleted; stop; the copy is put back; start;
# `workspace show` of A and of B; B's Find for one of its 10 newer records.
# usage: undo.sh <shared|each> <run-name>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
LAYOUT="$1"; RUN="$2"
OUT="$S/out/undo-$LAYOUT-$RUN"
mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl
cd "$S" || exit 1
if [ "$LAYOUT" = shared ]; then RA="us$RUN"; RB="us$RUN"; else RA="ua$RUN"; RB="ub$RUN"; fi
START=(start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST")
show() { act "show $2 ($3)" "$H" "$1" workspace show --workspace "$2"; }
newer() { # B's Find for the term of its newer record 3, under version 1
  bun rig/ask.ts "$RB" ws-b 1 sam "${MB}new" 2 1 "$1" | jq -c --arg state "$1" '{state:$state, outcomes, results}' >> "$OUT/newer.jsonl"
}

act "start B's root" start_root "$RB" || exit 1
[ "$RA" != "$RB" ] && { act "start A's root" start_root "$RA" || exit 1; }
seed_b "$RB"
bun rig/seed.ts "$RA" ws-a "$MA" 0 300 8 "$OUT/seed-a.txt" >> "$OUT/seeds.jsonl"
quiet "$RA" seeded; quiet "$RB" seeded
show "$RA" ws-a "before the copy"; show "$RB" ws-b "before the copy"

act "stop A's root for the copy" "$H" "$RA" stop
act "copy A's root (the older copy)" cp -a "$S/$RA" "$S/$RA.bak"
act "start A's root again" "$H" "$RA" "${START[@]}"
sleep 2

bun rig/seed.ts "$RB" ws-b "${MB}new" 0 10 2 "$OUT/seed-b-new.txt" >> "$OUT/seeds.jsonl"
quiet "$RB" "B wrote ten more"
show "$RB" ws-b "ten more written"
newer "before the delete"
delete_until_done "$RA" ws-a
show "$RA" ws-a "deleted"

act "stop A's root to put the copy back" "$H" "$RA" stop
act "move the deleted root aside" mv "$S/$RA" "$S/$RA.gone"
act "put the older copy back" mv "$S/$RA.bak" "$S/$RA"
act "start the root that was put back" "$H" "$RA" "${START[@]}"
sleep 3
show "$RA" ws-a "the copy put back"
show "$RB" ws-b "the copy put back"
newer "the copy put back"
act "stop A's root at the end" "$H" "$RA" stop
[ "$RA" != "$RB" ] && act "stop B's root at the end" "$H" "$RB" stop
cp "$S/$RA/.eidnara-coordination/eidnara.log" "$OUT/eidnara-log-of-the-root-put-back.txt"
rm -rf "$S/$RA" "$S/$RA.gone" "$S/$RB"
echo "undo $LAYOUT $RUN done"
