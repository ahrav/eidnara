#!/bin/bash
# cost.sh: what W workspaces cost at rest and idle, in the two layouts.
#   each:   W data roots (e<W>-<i>), each with a daemon of its own and one workspace of 150 records
#   shared: one data root (m<W>) with one daemon and W workspaces of 150 records each
# Workspace 0 holds one more record that the principal pat alone reads, and its fifty questions are asked at the end.
# usage: cost.sh <each|shared> <W>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
LAYOUT="$1"; W="$2"
OUT="$S/out/cost-$LAYOUT-$W${3:+-$3}"
mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl
cd "$S" || exit 1

proc() { # <root-name>: one JSON line of the root's daemon process
  local pid; pid=$(jq -r '.pid' "$S/$1/eidnara/run/host-lifecycle.json")
  local rss pss anon threads fds ticks
  rss=$(awk '/^Rss:/ {print $2}' "/proc/$pid/smaps_rollup")
  pss=$(awk '/^Pss:/ {print $2}' "/proc/$pid/smaps_rollup")
  anon=$(awk '/^Pss_Anon:/ {print $2}' "/proc/$pid/smaps_rollup")
  threads=$(awk '/^Threads:/ {print $2}' "/proc/$pid/status")
  fds=$(ls "/proc/$pid/fd" | wc -l)
  ticks=$(awk '{print $14 + $15}' "/proc/$pid/stat")
  printf '{"root":"%s","pid":%s,"rss_kb":%s,"pss_kb":%s,"pss_anon_kb":%s,"threads":%s,"fds":%s,"cpu_ticks":%s,"children":%s}\n' \
    "$1" "$pid" "$rss" "$pss" "$anon" "$threads" "$fds" "$ticks" "$(ps -o pid= --ppid "$pid" | wc -l)"
}
disk() { # <label> <root-name...>: bytes of the named roots, with and without the payload's copy
  local label="$1"; shift
  local all=0 own=0 r
  for r in "$@"; do
    all=$((all + $(du -sb "$S/$r" | cut -f1)))
    own=$((own + $(du -sb --exclude=generations "$S/$r" | cut -f1)))
  done
  printf '{"label":"%s","roots":%s,"bytes_all":%s,"bytes_without_payload":%s}\n' "$label" "$#" "$all" "$own" >> "$OUT/disk.jsonl"
}

# quiet_all: every root of ROOTS stands unchanged across two looks 3 s apart, twice in a row.
quiet_all() {
  local a b same=0 i r
  a=$(for r in "${ROOTS[@]}"; do fingerprint "$r"; done | sha256sum)
  for i in $(seq 1 100); do
    sleep 3
    b=$(for r in "${ROOTS[@]}"; do fingerprint "$r"; done | sha256sum)
    if [ "$a" = "$b" ]; then same=$((same + 1)); else same=0; fi
    a="$b"
    [ "$same" -ge 2 ] && break
  done
}

ROOTS=()
if [ "$LAYOUT" = each ]; then
  for i in $(seq 0 $((W - 1))); do
    r="e$W-$i"; ROOTS+=("$r")
    act "first start of root $i" start_root "$r" || exit 1
  done
  disk "started, nothing stored" "${ROOTS[@]}"
  for i in $(seq 0 $((W - 1))); do
    bun rig/seed.ts "e$W-$i" "ws-$i" "w${i}qz" 0 150 4 "$OUT/seed-$i.txt" >> "$OUT/seeds.jsonl"
  done
  bun rig/seed.ts "e$W-0" ws-0 w0qzpat 0 1 1 "$OUT/seed-0-pat.txt" pat true >> "$OUT/seeds.jsonl"
  ASKROOT="e$W-0"
else
  r="m$W"; ROOTS+=("$r")
  act "first start of the shared root" start_root "$r" || exit 1
  disk "started, nothing stored" "${ROOTS[@]}"
  for i in $(seq 0 $((W - 1))); do
    bun rig/seed.ts "$r" "ws-$i" "w${i}qz" 0 150 4 "$OUT/seed-$i.txt" >> "$OUT/seeds.jsonl"
  done
  bun rig/seed.ts "$r" ws-0 w0qzpat 0 1 1 "$OUT/seed-0-pat.txt" pat true >> "$OUT/seeds.jsonl"
  ASKROOT="$r"
fi
quiet_all
disk "150 records a workspace, settled" "${ROOTS[@]}"
for r in "${ROOTS[@]}"; do proc "$r"; done > "$OUT/proc-1.jsonl"
sleep 30
for r in "${ROOTS[@]}"; do proc "$r"; done > "$OUT/proc-2.jsonl"
for v in 1 2 3; do
  bun rig/ask.ts "$ASKROOT" ws-0 1 sam w0qz 50 3 "ask-$v" >> "$OUT/asks.jsonl"
  bun rig/ask.ts "$ASKROOT" ws-0 2 pat w0qz 50 3 "ask-$v" >> "$OUT/asks.jsonl"
done
# A later start: stop each daemon and start it again.
for r in "${ROOTS[@]}"; do
  act "stop $r" "$H" "$r" stop
  act "later start of $r" "$H" "$r" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST"
done
for r in "${ROOTS[@]}"; do act "last stop $r" "$H" "$r" stop; done
for r in "${ROOTS[@]}"; do rm -rf "$S/$r"; done
jq -s -c --arg layout "$LAYOUT" --argjson w "$W" '{layout:$layout, workspaces:$w, daemons:length, rss_kb:(map(.rss_kb)|add), pss_kb:(map(.pss_kb)|add), pss_anon_kb:(map(.pss_anon_kb)|add), threads:(map(.threads)|add), fds:(map(.fds)|add), children:(map(.children)|add)}' "$OUT/proc-1.jsonl" > "$OUT/summary.jsonl"
jq -s -c '{idle_cpu_ticks_in_30s:((.[1]|map(.cpu_ticks)|add) - (.[0]|map(.cpu_ticks)|add))}' <(jq -s -c . "$OUT/proc-1.jsonl") <(jq -s -c . "$OUT/proc-2.jsonl") >> "$OUT/summary.jsonl"
echo "cost $LAYOUT $W done"
