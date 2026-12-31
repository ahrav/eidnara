#!/bin/bash
# fresh.sh: a workspace deleted right behind its creation, on one build: one memory, then 300 memories, each deleted
# at once, the same command until it says done.
# usage: fresh.sh <root-name> <host-wrapper> <payload-dir> <payload-manifest-digest>
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; HOSTSH="$2"; PAYLOAD="$3"; DIGEST="$4"
OUT="$S/out-$ROOT"
export PATH=/opt/node/line-24/bin:$PATH
export EID_HOST="$HOSTSH"
mkdir -p "$OUT"; rm -f "$OUT"/*
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
"$HOSTSH" "$ROOT" start --payload-dir "$PAYLOAD" --payload-manifest-digest "$DIGEST" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; exit 1; }
touch "$S/$ROOT/eidnara/portable-seeding.marker"
sleep 8
delete() { # label, workspace
  local run=1 s e c out
  while :; do
    s=$(date +%s%3N); out=$("$HOSTSH" "$ROOT" workspace delete-memory --workspace "$2" --operator op1 2>/dev/null); c=$?; e=$(date +%s%3N)
    jq -cn --arg label "$1" --argjson run "$run" --argjson ms "$((e-s))" --argjson exit "$c" --arg out "$out" '{label:$label,run:$run,ms:$ms,exit:$exit,out:$out}' >> "$OUT/fresh.jsonl"
    [ "$c" = 0 ] && break
    run=$((run+1)); [ "$run" -gt 40 ] && break
  done
}
bun seed.ts "$ROOT" ws-one hotel 0 1 1 "$OUT/seed-one.txt" > "$OUT/seed-one.json"
delete "one memory, deleted at once" ws-one
sleep 8
bun seed.ts "$ROOT" ws-f300 india 0 300 4 "$OUT/seed-f300.txt" > "$OUT/seed-f300.json"
delete "300 memories, deleted at once" ws-f300
sleep 8
bun seed.ts "$ROOT" ws-f2000 juliet 0 2000 4 "$OUT/seed-f2000.txt" > "$OUT/seed-f2000.json"
delete "2,000 memories, deleted at once" ws-f2000
"$HOSTSH" "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "fresh $ROOT done"
