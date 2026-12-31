#!/bin/bash
# e4.sh: is a neighbour's erase held by workspace A's delete? B holds 40 memories, A holds N. Once the claim consumer
# has caught up, three memories of B are erased one by one (the control), A's delete begins, and DELAY s later one more
# memory of B is erased, the same command again until it says done; behind A's delete one more is erased.
# usage: e4.sh <root-name> <N rows of A> <delay-s>
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; N="$2"; DELAY="$3"
OUT="$S/out-$ROOT"
DIGEST=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$OUT"; rm -f "$OUT"/*
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
./host.sh "$ROOT" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; exit 1; }
touch "$S/$ROOT/eidnara/portable-seeding.marker"
K="$S/$ROOT/eidnara/context/kernel/kernel.sqlite"
mark() { printf '{"mark":"%s","at":%s}\n' "$1" "$(date +%s%3N)" >> "$OUT/marks.jsonl"; }
lag() { sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) - coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>/dev/null; }
settle() { # waits until the claim consumer's checkpoint stands at the tip for two reads 2 s apart
  local zero=0
  for i in $(seq 1 400); do
    if [ "$(lag)" = 0 ]; then zero=$((zero+1)); else zero=0; fi
    [ "$zero" -ge 2 ] && return 0
    sleep 2
  done
  return 1
}
erase() { # label, line number of B's key
  local label="$1" key run=1 s e c out
  key=$(sed -n "${2}p" "$OUT/seed-b.txt" | cut -d' ' -f2- | jq -r .object_id)
  while :; do
    s=$(date +%s%3N)
    out=$(./host.sh "$ROOT" workspace erase-record --workspace ws-b --key "$key" --operator op1 2>"$OUT/erase.err"); c=$?
    e=$(date +%s%3N)
    jq -cn --arg label "$label" --argjson run "$run" --argjson start "$s" --argjson end "$e" --argjson exit "$c" --arg out "$out" --arg err "$(head -c 200 "$OUT/erase.err")" \
      '{label:$label,run:$run,start:$start,end:$end,ms:($end-$start),exit:$exit,out:$out,err:$err}' >> "$OUT/erase.jsonl"
    [ "$c" = 0 ] && break
    run=$((run+1)); [ "$run" -gt 60 ] && break
  done
}
mark "start"
bun seed.ts "$ROOT" ws-b bravo 0 40 4 "$OUT/seed-b.txt" > "$OUT/seed-b.json"
bun seed.ts "$ROOT" ws-a alpha 0 "$N" 4 "$OUT/seed-a.txt" > "$OUT/seed-a.json"
mark "seeded"
settle; mark "settled lag=$(lag)"
erase "control 1" 1
erase "control 2" 2
erase "control 3" 3
settle; mark "settled again lag=$(lag)"
mark "delete of A begins"
./delloop.sh "$ROOT" ws-a "$OUT/delete.jsonl" 80 &
DP=$!
sleep "$DELAY"
mark "erase in B during A's delete begins"
erase "during the delete of A" 4
mark "erase in B during A's delete ended"
wait "$DP"
mark "delete of A ended"
settle; mark "settled behind the delete lag=$(lag)"
erase "behind the delete of A" 5
./host.sh "$ROOT" workspace show --workspace ws-a > "$OUT/show-a.json" 2>&1
./host.sh "$ROOT" workspace show --workspace ws-b > "$OUT/show-b.json" 2>&1
./host.sh "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "e4 $ROOT done"
