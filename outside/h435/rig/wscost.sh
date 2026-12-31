#!/bin/bash
# wscost.sh: what W workspaces cost on the device when each root's payload is a clone of a template's.
# `ws.sh <base> template` makes one root that is started once and stopped; `ws.sh <base> create` then clones the
# template's eidnara/lifecycle into each new root before its first start (xfs with reflink here). The device's used
# bytes are read with `df --output=used` behind a `sync` at each step. 150 records a workspace, as in cost.sh.
# usage: wscost.sh <W>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
W="$1"
BASE="$S/t$W"
OUT="$S/out/wscost-$W"; mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl
cd "$S" || exit 1
WS="$S/rig/ws.sh"
name_of() { printf '%s' "$1" | sha256sum | cut -c1-24; }
used() { sync; df --output=used -B1 /data/tsw | tail -1; }
step() { printf '{"step":"%s","device_used_bytes":%s}\n' "$1" "$(used)" >> "$OUT/device.jsonl"; }

step "before"
act "template" "$WS" "$BASE" template || exit 1
step "the template made"
ROOTS=()
for i in $(seq 0 $((W - 1))); do
  act "create ws-$i" "$WS" "$BASE" create "ws-$i" || exit 1
  r="t$W/live/$(name_of "ws-$i")"; ROOTS+=("$r")
  touch "$S/$r/eidnara/portable-seeding.marker"
done
step "$W roots created and started"
for i in $(seq 0 $((W - 1))); do
  bun rig/seed.ts "${ROOTS[$i]}" "ws-$i" "w${i}qz" 0 150 4 "$OUT/seed-$i.txt" >> "$OUT/seeds.jsonl"
done
bun rig/seed.ts "${ROOTS[0]}" ws-0 w0qzpat 0 1 1 "$OUT/seed-0-pat.txt" pat true >> "$OUT/seeds.jsonl"
a=""; same=0
for n in $(seq 1 100); do
  b=$(for r in "${ROOTS[@]}"; do fingerprint "$r"; done | sha256sum)
  if [ "$a" = "$b" ]; then same=$((same + 1)); else same=0; fi
  a="$b"; [ "$same" -ge 2 ] && break
  sleep 3
done
step "150 records a workspace, settled"
for r in "${ROOTS[@]}"; do
  pid=$(jq -r '.pid' "$S/$r/eidnara/run/host-lifecycle.json")
  printf '{"root":"%s","rss_kb":%s,"pss_anon_kb":%s,"threads":%s}\n' "$r" "$(awk '/^Rss:/ {print $2}' "/proc/$pid/smaps_rollup")" \
    "$(awk '/^Pss_Anon:/ {print $2}' "/proc/$pid/smaps_rollup")" "$(awk '/^Threads:/ {print $2}' "/proc/$pid/status")"
done > "$OUT/proc.jsonl"
for v in 1 2 3; do
  bun rig/ask.ts "${ROOTS[0]}" ws-0 1 sam w0qz 50 3 "ask-$v" >> "$OUT/asks.jsonl"
  bun rig/ask.ts "${ROOTS[0]}" ws-0 2 pat w0qz 50 3 "ask-$v" >> "$OUT/asks.jsonl"
done
for i in $(seq 0 $((W - 1))); do act "delete ws-$i" "$WS" "$BASE" delete "ws-$i"; done
step "$W roots deleted"
rm -rf "$BASE"
step "the template removed"
jq -s -c --argjson w "$W" '{workspaces:$w, rss_kb:(map(.rss_kb)|add), pss_anon_kb:(map(.pss_anon_kb)|add), threads:(map(.threads)|add)}' "$OUT/proc.jsonl" > "$OUT/summary.jsonl"
cat "$OUT/device.jsonl" "$OUT/summary.jsonl"
echo "wscost $W done"
