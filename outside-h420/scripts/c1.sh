#!/bin/bash
# c1.sh: two workspaces deleted at the same time on one data root, and a third deleted alone behind them (the control).
# usage: c1.sh <root-name> <N rows each>
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; N="$2"
OUT="$S/out-$ROOT"
DIGEST=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$OUT"; rm -f "$OUT"/*
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
"${HOSTSH:-./host.sh}" "$ROOT" start --payload-dir "${PAYLOAD:-$S/payload}" --payload-manifest-digest "${PDIGEST:-$DIGEST}" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; exit 1; }
touch "$S/$ROOT/eidnara/portable-seeding.marker"
K="$S/$ROOT/eidnara/context/kernel/kernel.sqlite"
settle() {
  local last="" same=0 now
  for i in $(seq 1 900); do
    now=$(sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) || ' ' || coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>/dev/null)
    if [ "$now" = "$last" ] && [ "${now% *}" = "${now#* }" ]; then same=$((same+1)); else same=0; fi
    last="$now"
    [ "$same" -ge 3 ] && return 0
    sleep 2
  done
  return 1
}
bun seed.ts "$ROOT" ws-a alpha 0 "$N" 4 "$OUT/seed-a.txt" > "$OUT/seed-a.json"
bun seed.ts "$ROOT" ws-b bravo 0 "$N" 4 "$OUT/seed-b.txt" > "$OUT/seed-b.json"
bun seed.ts "$ROOT" ws-c charlie 0 "$N" 4 "$OUT/seed-c.txt" > "$OUT/seed-c.json"
settle
./delloop.sh "$ROOT" ws-a "$OUT/delete-a.jsonl" 40 &
PA=$!
./delloop.sh "$ROOT" ws-b "$OUT/delete-b.jsonl" 40 &
PB=$!
wait "$PA" "$PB"
settle
./delloop.sh "$ROOT" ws-c "$OUT/delete-c-alone.jsonl" 40
for w in ws-a ws-b ws-c; do "${HOSTSH:-./host.sh}" "$ROOT" workspace show --workspace "$w" >> "$OUT/show.jsonl" 2>/dev/null; done
"${HOSTSH:-./host.sh}" "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "c1 $ROOT done"
