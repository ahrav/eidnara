#!/bin/bash
# prof.sh: where a settled delete spends its time, by system call. A is seeded and left to settle; strace counts the
# daemon's calls (wall time, all threads) while the delete runs.
# usage: prof.sh <root-name> <N rows of A>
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
bun seed.ts "$ROOT" ws-a alpha 0 "$N" 4 "$OUT/seed-a.txt" > "$OUT/seed-a.json"
last=""; same=0
for i in $(seq 1 900); do
  now=$(sqlite3 -readonly "$K" "select (select max(commit_seq) from commit_log) || ' ' || coalesce((select checkpoint_commit_seq from outbox_consumers where consumer_id='claim-sources'),-1);" 2>/dev/null)
  if [ "$now" = "$last" ] && [ "${now% *}" = "${now#* }" ]; then same=$((same+1)); else same=0; fi
  last="$now"
  [ "$same" -ge 3 ] && break
  sleep 2
done
PID=$(jq -r .pid "$S/$ROOT/eidnara/run/host-lifecycle.json")
grep -E 'VmRSS|VmHWM|Threads' "/proc/$PID/status" > "$OUT/daemon-status-before.txt"
ls "$S/$ROOT/eidnara/context/kernel/artifacts" > "$OUT/artifacts-top.txt" 2>&1
find "$S/$ROOT/eidnara/context/kernel/artifacts" -type f | wc -l > "$OUT/artifact-files-before.txt"
strace -f -q -y -tt -e trace=fsync,fdatasync,unlinkat -o "$OUT/strace.txt" -p "$PID" &
SP=$!
sleep 1
./delloop.sh "$ROOT" ws-a "$OUT/delete.jsonl" 80
kill -INT "$SP"; wait "$SP"
find "$S/$ROOT/eidnara/context/kernel/artifacts" -type f | wc -l > "$OUT/artifact-files-after.txt"
grep -E 'VmRSS|VmHWM|Threads' "/proc/$PID/status" > "$OUT/daemon-status-after.txt"
./host.sh "$ROOT" stop > "$OUT/stop.json" 2>&1
rm -rf "$S/$ROOT/eidnara/lifecycle/generations"
echo "prof $ROOT done"
