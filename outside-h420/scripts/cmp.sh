#!/bin/bash
# cmp.sh: the same erases and deletes on one build, for the comparison of the tip with the prototype.
# Five erases of one memory each, back to back; a delete of 300 memories; a delete of 2,000 memories. Each begins
# once the commit log has stood still for 6 s with the claim consumer at its tip.
# usage: cmp.sh <root-name> <host-wrapper> <payload-dir> <payload-manifest-digest>
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; HOSTSH="$2"; PAYLOAD="$3"; DIGEST="$4"
OUT="$S/out-$ROOT"
export PATH=/opt/node/line-24/bin:$PATH
export EID_HOST="$HOSTSH"
mkdir -p "$OUT"; rm -f "$OUT"/*
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
"$HOSTSH" "$ROOT" start --payload-dir "$PAYLOAD" --payload-manifest-digest "$DIGEST" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; cat "$OUT/start.json"; exit 1; }
"$HOSTSH" "$ROOT" --version > "$OUT/version.txt" 2>&1
touch "$S/$ROOT/eidnara/portable-seeding.marker"
K="$S/$ROOT/eidnara/context/kernel/kernel.sqlite"
probe() { sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) || ' ' || coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>/dev/null; }
settle() { # the tip unchanged and the consumer at it for three reads 2 s apart
  local last="" same=0 now
  for i in $(seq 1 600); do
    now=$(probe)
    if [ "$now" = "$last" ] && [ "${now% *}" = "${now#* }" ]; then same=$((same+1)); else same=0; fi
    last="$now"
    [ "$same" -ge 3 ] && return 0
    sleep 2
  done
  return 1
}
line() { # kind, label, run, start, end, exit, out
  jq -cn --arg kind "$1" --arg label "$2" --argjson run "$3" --argjson start "$4" --argjson end "$5" --argjson exit "$6" --arg out "$7" \
    '{kind:$kind,label:$label,run:$run,ms:($end-$start),exit:$exit,out:$out}' >> "$OUT/cmp.jsonl"
}
erase() { # label, line number of the key
  local key run=1 s e c out
  key=$(sed -n "${2}p" "$OUT/seed-e.txt" | cut -d' ' -f2- | jq -r .object_id)
  while :; do
    s=$(date +%s%3N); out=$("$HOSTSH" "$ROOT" workspace erase-record --workspace ws-e --key "$key" --operator op1 2>/dev/null); c=$?; e=$(date +%s%3N)
    line erase "$1" "$run" "$s" "$e" "$c" "$out"
    [ "$c" = 0 ] && break
    run=$((run+1)); [ "$run" -gt 20 ] && break
  done
}
delete() { # label, workspace
  local run=1 s e c out
  while :; do
    s=$(date +%s%3N); out=$("$HOSTSH" "$ROOT" workspace delete-memory --workspace "$2" --operator op1 2>/dev/null); c=$?; e=$(date +%s%3N)
    line delete "$1" "$run" "$s" "$e" "$c" "$out"
    [ "$c" = 0 ] && break
    run=$((run+1)); [ "$run" -gt 40 ] && break
  done
}
bun seed.ts "$ROOT" ws-e echo 0 12 4 "$OUT/seed-e.txt" > "$OUT/seed-e.json"
bun seed.ts "$ROOT" ws-a300 alpha 0 300 4 "$OUT/seed-a300.txt" > "$OUT/seed-a300.json"
bun seed.ts "$ROOT" ws-a2000 golf 0 2000 4 "$OUT/seed-a2000.txt" > "$OUT/seed-a2000.json"
settle
for i in 1 2 3 4 5; do erase "erase $i of 5, back to back" "$i"; done
settle
erase "erase behind a settled store" 6
settle
delete "delete 300" ws-a300
settle
delete "delete 2000" ws-a2000
"$HOSTSH" "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "cmp $ROOT done"
