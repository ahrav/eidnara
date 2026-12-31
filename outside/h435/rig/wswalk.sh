#!/bin/bash
# wswalk.sh: the acts of O2.6 on A through ws.sh, beside a neighbour B that is asked and digested behind each act.
# usage: wswalk.sh <run-name> <N records of A>      (TEMPLATE=1 in the environment: each root's payload is a clone of a template's)
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
RUN="$1"; N="$2"
BASE="$S/w$RUN"; OTHER="$S/o$RUN"
OUT="$S/out/wswalk-$RUN"; mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl
cd "$S" || exit 1
W="$S/rig/ws.sh"
name_of() { printf '%s' "$1" | sha256sum | cut -c1-24; }
RB="w$RUN/live/$(name_of ws-b)"; RA="w$RUN/live/$(name_of ws-a)"; RO="o$RUN/live/$(name_of ws-a)"
digest_b() { "$W" "$BASE" digest ws-b | jq -c --arg behind "$1" '. + {behind:$behind}' >> "$OUT/digests.jsonl"; }
ask_bw() { bun rig/ask.ts "$RB" ws-b 2 pat "$MB" 50 3 "$1" | jq -c --arg state "$1" '. + {state:$state}' >> "$OUT/asks.jsonl"; }
ask_aw() { bun rig/ask.ts "$1" ws-a 1 sam "$MA" 50 1 "$2" | jq -c --arg state "$2" '. + {state:$state}' >> "$OUT/asks-a.jsonl"; }
look() { quiet "$RB" "$1"; digest_b "$1"; ask_bw "$1"; quiet "$RB" "$1 asked"; digest_b "$1 asked"; }

[ -n "$TEMPLATE" ] && act "template" "$W" "$BASE" template
act "create B" "$W" "$BASE" create ws-b || exit 1
touch "$S/$RB/eidnara/portable-seeding.marker"; seed_b "$RB"
look "B alone"
look "B alone, a second look"
act "create A" "$W" "$BASE" create ws-a
touch "$S/$RA/eidnara/portable-seeding.marker"
act "write A: $N puts by eight writers" bun rig/seed.ts "$RA" ws-a "$MA" 0 "$N" 8 "$OUT/seed-a.txt"
quiet "$RA" written
look "A written"
ask_aw "$RA" "A at its source"
act "digest A" "$W" "$BASE" digest ws-a
act "archive A" "$W" "$BASE" archive ws-a
look "A archived"
act "list" "$W" "$BASE" list
act "restore A" "$W" "$BASE" restore ws-a
look "A restored"
act "transfer A to another base" "$W" "$BASE" transfer ws-a "$OTHER"
look "A transferred"
act "start the transferred root" "$W" "$OTHER" host ws-a start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST"
sleep 2
ask_aw "$RO" "A at the other base"
act "digest A at the other base" "$W" "$OTHER" digest ws-a
act "delete A at its source" "$W" "$BASE" delete ws-a
look "A deleted at its source"
act "delete A at the other base" "$W" "$OTHER" delete ws-a
act "delete B" "$W" "$BASE" delete ws-b
rm -rf "$BASE" "$OTHER"
echo "wswalk $RUN done"
