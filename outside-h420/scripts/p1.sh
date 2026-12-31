#!/bin/bash
# p1.sh: the phases of one settled delete. A is seeded and left until the claim consumer stands at the tip; then the
# delete runs while a reader of the store's file notes, every 0.25 s, the tip of the commit log, the claim consumer's
# checkpoint and the count of the delete's batch commits.
# usage: p1.sh <root-name> <N rows of A>
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; N="$2"; M="${3:-0}"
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
lag() { sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) - coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>/dev/null; }
mark "start"
[ "$M" != 0 ] && bun seed.ts "$ROOT" ws-b bravo 0 "$M" 4 "$OUT/seed-b.txt" > "$OUT/seed-b.json"
bun seed.ts "$ROOT" ws-a alpha 0 "$N" 4 "$OUT/seed-a.txt" > "$OUT/seed-a.json"
mark "seeded"
last=""; same=0
for i in $(seq 1 900); do
  now=$(sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) || ' ' || coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>/dev/null)
  if [ "$now" = "$last" ] && [ "${now% *}" = "${now#* }" ]; then same=$((same+1)); else same=0; fi
  last="$now"
  [ "$same" -ge 3 ] && break
  sleep 2
done
mark "settled lag=$(lag)"
( while [ ! -e "$OUT/stop" ]; do
    printf '%s %s\n' "$(date +%s%3N)" "$(sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) || ' ' || coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1) || ' ' || (select count(*) from commit_log where operation_key like '%erase_batch%');" 2>&1 | head -c 80)" >> "$OUT/probe.txt"
    sleep 0.25
  done ) &
PP=$!
sleep 1
mark "delete begins"
./delloop.sh "$ROOT" ws-a "$OUT/delete.jsonl" 80
mark "delete ended"
sleep 1
touch "$OUT/stop"; wait "$PP"
"${HOSTSH:-./host.sh}" "$ROOT" workspace show --workspace ws-a > "$OUT/show-a.json" 2>&1
"${HOSTSH:-./host.sh}" "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "p1 $ROOT done"
