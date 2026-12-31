#!/bin/bash
# scenario.sh: one data root, a neighbour B under steady traffic, and workspace A walked through its lifecycle.
# usage: scenario.sh <root-name> <M rows of B> <N rows of A> <find/s> <read/s> <put/s> <idle-window-s>
# Writes under $S/out-<root-name>: acts.jsonl (each act's window), sizes.jsonl, find.log, read.log, put.log.
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; M="$2"; N="$3"; FR="$4"; RR="$5"; PR="$6"; W="${7:-12}"
OUT="$S/out-$ROOT"
DIGEST=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl "$OUT"/*.log "$OUT/stop"
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
"${HOSTSH:-./host.sh}" "$ROOT" start --payload-dir "${PAYLOAD:-$S/payload}" --payload-manifest-digest "${PDIGEST:-$DIGEST}" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; exit 1; }
touch "$S/$ROOT/eidnara/portable-seeding.marker"
K="$S/$ROOT/eidnara/context"

sizes() { # label
  printf '{"label":"%s","at":%s,"kernel":%s,"kernel_wal":%s,"store":%s,"store_wal":%s}\n' "$1" "$(date +%s%3N)" \
    "$(stat -c %s "$K/kernel/kernel.sqlite")" "$(stat -c %s "$K/kernel/kernel.sqlite-wal" 2>/dev/null || echo 0)" \
    "$(stat -c %s "$K/store.db")" "$(stat -c %s "$K/store.db-wal" 2>/dev/null || echo 0)" >> "$OUT/sizes.jsonl"
}
act() { # name, command...
  local name="$1"; shift
  local s e c out
  s=$(date +%s%3N)
  out=$("$@" 2>"$OUT/last.err"); c=$?
  e=$(date +%s%3N)
  jq -cn --arg act "$name" --argjson start "$s" --argjson end "$e" --argjson exit "$c" --arg out "$out" --arg err "$(head -c 400 "$OUT/last.err")" \
    '{act:$act,start:$start,end:$end,ms:($end-$start),exit:$exit,out:$out,err:$err}' >> "$OUT/acts.jsonl"
  sizes "after $name"
  return $c
}
idle() { act "$1" sleep "$W"; }

sizes "empty root"
bun seed.ts "$ROOT" ws-b bravo 0 "$M" 4 "$OUT/seed-b.txt" > "$OUT/seed-b.json" || exit 1
sizes "B seeded"
[ "$FR" != 0 ] && { bun load.ts "$ROOT" ws-b find "$FR" "$OUT/find.log" "$OUT/stop" ubravo0000007 & }
[ "$RR" != 0 ] && { bun load.ts "$ROOT" ws-b read "$RR" "$OUT/read.log" "$OUT/stop" "$OUT/seed-b.txt" & }
[ "$PR" != 0 ] && { bun load.ts "$ROOT" ws-b put "$PR" "$OUT/put.log" "$OUT/stop" bravoload 0 & }
sleep 2
idle "idle B alone 1"
idle "idle B alone 2"
if [ "$N" != 0 ]; then
  act "seed A" bun seed.ts "$ROOT" ws-a alpha 0 "$N" "${APAR:-1}" "$OUT/seed-a.txt"
  idle "idle A live"
  act "show A" "${HOSTSH:-./host.sh}" "$ROOT" workspace show --workspace ws-a
  act "archive A" "${HOSTSH:-./host.sh}" "$ROOT" workspace archive --workspace ws-a --operator op1
  idle "idle A archived"
  act "export A" "${HOSTSH:-./host.sh}" "$ROOT" workspace export --workspace ws-a --operator op1 --to "$OUT/export-a.json"
  act "restore A" "${HOSTSH:-./host.sh}" "$ROOT" workspace restore --workspace ws-a --operator op1
  run=1
  until act "delete A run $run" "${HOSTSH:-./host.sh}" "$ROOT" workspace delete-memory --workspace ws-a --operator op1; do
    run=$((run+1)); [ "$run" -gt 60 ] && break
  done
  idle "idle A deleted 1"
  idle "idle A deleted 2"
  act "show A deleted" "${HOSTSH:-./host.sh}" "$ROOT" workspace show --workspace ws-a
fi
act "show B" "${HOSTSH:-./host.sh}" "$ROOT" workspace show --workspace ws-b
touch "$OUT/stop"
wait
"${HOSTSH:-./host.sh}" "$ROOT" stop > "$OUT/stop.json" 2>&1
sizes "stopped"
echo "scenario $ROOT done"
