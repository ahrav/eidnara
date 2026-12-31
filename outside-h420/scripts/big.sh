#!/bin/bash
# big.sh: does one very long memory of a neighbour hold another workspace's erase? A holds 20 short memories. One
# memory of BYTES bytes is written into B; then one memory of A is erased, the same command again every 3 s, six times
# at most. For each size in turn.
# usage: big.sh <root-name>
S=/data/tsw/tmp/h420-73783g
ROOT="$1"
OUT="$S/out-$ROOT"
DIGEST=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$OUT"; rm -f "$OUT"/*
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
./host.sh "$ROOT" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; exit 1; }
touch "$S/$ROOT/eidnara/portable-seeding.marker"
bun seed.ts "$ROOT" ws-a alpha 0 20 4 "$OUT/seed-a.txt" > "$OUT/seed-a.json"
sleep 15
erase() { # label, line number of A's key
  local key run=1 s e c out
  key=$(sed -n "${2}p" "$OUT/seed-a.txt" | cut -d' ' -f2- | jq -r .object_id)
  while :; do
    s=$(date +%s%3N); out=$(./host.sh "$ROOT" workspace erase-record --workspace ws-a --key "$key" --operator op1 2>"$OUT/erase.err"); c=$?; e=$(date +%s%3N)
    jq -cn --arg label "$1" --argjson run "$run" --argjson ms "$((e-s))" --argjson exit "$c" --arg out "$out" --arg err "$(head -c 240 "$OUT/erase.err")" '{label:$label,run:$run,ms:$ms,exit:$exit,out:$out,err:$err}' >> "$OUT/big.jsonl"
    [ "$c" = 0 ] && break
    run=$((run+1)); [ "$run" -gt 6 ] && break
    sleep 3
  done
}
erase "control, no long memory" 1
n=2
for bytes in 20000 200000 700000 1000000; do
  bun bigseed.ts "$ROOT" ws-b "long-$bytes" "$bytes" >> "$OUT/big.jsonl"
  sleep 1
  erase "erase in A behind a memory of $bytes bytes in B" "$n"
  ./host.sh "$ROOT" search status >> "$OUT/status.jsonl" 2>&1
  n=$((n+1))
done
./host.sh "$ROOT" workspace show --workspace ws-b > "$OUT/show-b.json" 2>&1
./host.sh "$ROOT" workspace show --workspace ws-a > "$OUT/show-a.json" 2>&1
cp "$S/$ROOT/.eidnara-coordination/eidnara.log" "$OUT/eidnara.log"
./host.sh "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "big $ROOT done"
