#!/bin/bash
# x1.sh: the order of the acts on one workspace: archive, then delete (in runs), with `show` and `search status`
# between two runs, then restore, then one new memory. Every command's output is kept word for word.
# usage: x1.sh <root-name> <N rows of A>
S=/data/tsw/tmp/h420-73783g
ROOT="$1"; N="$2"
OUT="$S/out-$ROOT"
DIGEST=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
export PATH=/opt/node/line-24/bin:$PATH
mkdir -p "$OUT"; rm -f "$OUT"/*
mkdir -m 700 "$S/$ROOT" || exit 1
cd "$S" || exit 1
./host.sh "$ROOT" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" < /dev/null > "$OUT/start.json" 2>&1 || { echo "start failed"; exit 1; }
touch "$S/$ROOT/eidnara/portable-seeding.marker"
K="$S/$ROOT/eidnara/context/kernel/kernel.sqlite"
say() { # label, command...
  local label="$1" s e c
  shift
  s=$(date +%s%3N)
  "$@" > "$OUT/last.out" 2> "$OUT/last.err"; c=$?
  e=$(date +%s%3N)
  jq -cn --arg label "$label" --argjson ms "$((e-s))" --argjson exit "$c" --arg out "$(head -c 1500 "$OUT/last.out")" --arg err "$(head -c 700 "$OUT/last.err")" \
    '{label:$label,ms:$ms,exit:$exit,out:$out,err:$err}' >> "$OUT/x1.jsonl"
  return $c
}
bun seed.ts "$ROOT" ws-a alpha 0 "$N" 4 "$OUT/seed-a.txt" > "$OUT/seed-a.json"
bun seed.ts "$ROOT" ws-b bravo 0 20 4 "$OUT/seed-b.txt" > "$OUT/seed-b.json"
last=""; same=0
for i in $(seq 1 900); do
  now=$(sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) || ' ' || coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>/dev/null)
  if [ "$now" = "$last" ] && [ "${now% *}" = "${now#* }" ]; then same=$((same+1)); else same=0; fi
  last="$now"
  [ "$same" -ge 3 ] && break
  sleep 2
done
say "show A, open" ./host.sh "$ROOT" workspace show --workspace ws-a
say "archive A" ./host.sh "$ROOT" workspace archive --workspace ws-a --operator op1
say "seed into archived A" ./host.sh "$ROOT" gateway --seed '{"workspace":"ws-a","existing_project":false,"write":{"put":{"name":"under-archive","memory":{"category":"FACT","summary":"alpha written under the archive","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
run=1
while :; do
  say "delete archived A, run $run" ./host.sh "$ROOT" workspace delete-memory --workspace ws-a --operator op1 && break
  say "show A behind run $run" ./host.sh "$ROOT" workspace show --workspace ws-a
  say "search status behind run $run" ./host.sh "$ROOT" search status
  say "show B behind run $run" ./host.sh "$ROOT" workspace show --workspace ws-b
  run=$((run+1)); [ "$run" -gt 30 ] && break
done
say "show A, deleted under the archive" ./host.sh "$ROOT" workspace show --workspace ws-a
say "export deleted archived A" ./host.sh "$ROOT" workspace export --workspace ws-a --operator op1 --to "$OUT/export-deleted.json"
say "restore A" ./host.sh "$ROOT" workspace restore --workspace ws-a --operator op1
say "seed into restored A, the first name again" ./host.sh "$ROOT" gateway --seed '{"workspace":"ws-a","existing_project":false,"write":{"put":{"name":"alpha-0000000","memory":{"category":"FACT","summary":"alpha written again under its first name","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
say "seed into restored A, a new name" ./host.sh "$ROOT" gateway --seed '{"workspace":"ws-a","existing_project":false,"write":{"put":{"name":"alpha-anew","memory":{"category":"FACT","summary":"alpha written anew","rationale":"","source_kind":"assistant","lineage":"eidnara_memory"}}}}'
say "show A, anew" ./host.sh "$ROOT" workspace show --workspace ws-a
say "delete A again" ./host.sh "$ROOT" workspace delete-memory --workspace ws-a --operator op1
say "delete A a third time" ./host.sh "$ROOT" workspace delete-memory --workspace ws-a --operator op1
say "show B at the end" ./host.sh "$ROOT" workspace show --workspace ws-b
PID=$(jq -r .pid "$S/$ROOT/eidnara/run/host-lifecycle.json")
grep -E 'VmRSS|VmHWM|Threads' "/proc/$PID/status" > "$OUT/daemon-status.txt"
say "stop" ./host.sh "$ROOT" stop
s=$(date +%s%N); rm -rf "$S/$ROOT/eidnara/context"; e=$(date +%s%N)
echo "rm -rf of the stopped root's context directory: $(( (e-s)/1000000 )) ms" > "$OUT/unlink.txt"
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "x1 $ROOT done"
