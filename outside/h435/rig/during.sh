#!/bin/bash
# during.sh: what the neighbour B is answered WHILE A acts, in the two layouts. Two open loops ask B's questions the
# whole time (version 1 as sam and version 2 as pat, 20 Finds a second each); A is written by eight writers, archived,
# restored and deleted; each window's start and end go to windows.jsonl, and during-analyze.ts lays the loops' times
# into the windows.
#   shared: one root (ds<run>), delete = `workspace delete-memory` until done
#   each:   B's root db<run>, A's root da<run>, delete = stop and removal of A's root
# usage: during.sh <shared|each> <run-name> <N records of A>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
LAYOUT="$1"; RUN="$2"; N="$3"
OUT="$S/out/during-$LAYOUT-$RUN"
mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl "$OUT"/*.log "$OUT/stop"
cd "$S" || exit 1
if [ "$LAYOUT" = shared ]; then RB="ds$RUN"; RA="ds$RUN"; else RB="db$RUN"; RA="da$RUN"; fi
window() { # <name> <command...>: the command's start and end in epoch ms
  local name="$1"; shift
  local s e
  s=$(now_ms); "$@" > "$OUT/last.out" 2>&1; e=$(now_ms)
  printf '{"window":"%s","start":%s,"end":%s}\n' "$name" "$s" "$e" >> "$OUT/windows.jsonl"
}
start_root "$RB" || exit 1
[ "$RA" != "$RB" ] && { start_root "$RA" || exit 1; }
seed_b "$RB"
quiet "$RB" seeded
bun rig/askloop.ts "$RB" ws-b 1 sam "$MB" 20 "$OUT/loop-v1.log" "$OUT/stop" &
bun rig/askloop.ts "$RB" ws-b 2 pat "$MB" 20 "$OUT/loop-v2.log" "$OUT/stop" &
sleep 2
window "idle, B alone" sleep 20
window "A written by eight writers" bun rig/seed.ts "$RA" ws-a "$MA" 0 "$N" 8 "$OUT/seed-a.txt"
window "idle, A holds its records" sleep 20
window "A archived" "$H" "$RA" workspace archive --workspace ws-a --operator op1
window "idle, A archived" sleep 20
window "A restored" "$H" "$RA" workspace restore --workspace ws-a --operator op1
if [ "$LAYOUT" = shared ]; then
  window "A deleted" delete_until_done "$RA" ws-a
else
  window "A deleted" sh -c "'$H' '$RA' stop > /dev/null; rm -rf '$S/$RA'"
fi
window "idle, A deleted" sleep 20
touch "$OUT/stop"
wait
"$H" "$RB" stop > /dev/null 2>&1
rm -rf "$S/$RB" "$S/$RA"
bun rig/during-analyze.ts "$OUT" > "$OUT/table.txt"
cat "$OUT/table.txt"
echo "during $LAYOUT $RUN done"
