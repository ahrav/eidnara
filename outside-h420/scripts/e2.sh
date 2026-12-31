#!/bin/bash
# e2.sh: does a neighbour's bulk creation hold workspace A's delete? A small A is seeded and left to settle,
# then workspace B is created by M seeding statements, PAR at a time, and A's delete is run until it says done.
# usage: e2.sh <root-name> <N rows of A> <M rows of B> <B writers> <settle-s> <delay-before-delete-s> [probe]
# With M=0 it is the control: the same A, no neighbour. With `probe` no delete runs; the claim consumer's lag is read every 2 s.
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; N="$2"; M="$3"; PAR="$4"; SETTLE="$5"; DELAY="$6"; PROBE="$7"
OUT="$S/out-$ROOT"
DIGEST=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$OUT"; rm -f "$OUT"/*
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
"${HOSTSH:-./host.sh}" "$ROOT" start --payload-dir "${PAYLOAD:-$S/payload}" --payload-manifest-digest "${PDIGEST:-$DIGEST}" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; exit 1; }
touch "$S/$ROOT/eidnara/portable-seeding.marker"
K="$S/$ROOT/eidnara/context/kernel/kernel.sqlite"
mark() { printf '{"mark":"%s","at":%s}\n' "$1" "$(date +%s%3N)" >> "$OUT/marks.jsonl"; }
mark "start"
bun seed.ts "$ROOT" ws-a alpha 0 "$N" 4 "$OUT/seed-a.txt" > "$OUT/seed-a.json"
mark "A seeded"
sleep "$SETTLE"
mark "settled"
if [ "$M" != 0 ]; then
  ( bun seed.ts "$ROOT" ws-b bravo 0 "$M" "$PAR" "$OUT/seed-b.txt" > "$OUT/seed-b.json"; mark "B seeded" ) &
  BP=$!
fi
sleep "$DELAY"
if [ "$PROBE" = probe ]; then
  for i in $(seq 1 240); do
    printf '{"at":%s,"probe":"%s"}\n' "$(date +%s%3N)" "$(sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) || ' ' || coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>&1 | head -c 80)" >> "$OUT/probe.jsonl"
    sleep 2
    lag=$(tail -1 "$OUT/probe.jsonl" | jq -r '.probe' | awk '{print $1-$2}')
    [ -n "$BP" ] && ! kill -0 "$BP" 2>/dev/null && [ "$lag" = 0 ] && break
  done
else
  mark "delete begins"
  ./delloop.sh "$ROOT" ws-a "$OUT/delete.jsonl" 80
  mark "delete ended"
fi
[ -n "$BP" ] && wait "$BP"
"${HOSTSH:-./host.sh}" "$ROOT" workspace show --workspace ws-a > "$OUT/show-a.json" 2>&1
"${HOSTSH:-./host.sh}" "$ROOT" workspace show --workspace ws-b > "$OUT/show-b.json" 2>&1
"${HOSTSH:-./host.sh}" "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "e2 $ROOT done"
