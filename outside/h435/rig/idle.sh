#!/bin/bash
# idle.sh: the CPU that a daemon uses while nothing is asked of it, by what its data root holds, in the two layouts.
# At each moment the root's files stand still first (quiet), then the daemon's clock ticks (user and system, 100 a
# second) are read for each of its threads, 30 s pass with no request, and they are read again.
#   shared: one root (is<run>): B alone; A's N records written; A archived; A restored and deleted
#   each:   B's root (ib<run>) and A's root (ia<run>): the same moments, both daemons
# usage: idle.sh <shared|each> <run-name> <N records of A>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
LAYOUT="$1"; RUN="$2"; N="$3"
OUT="$S/out/idle-$LAYOUT-$RUN"
mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl
cd "$S" || exit 1
if [ "$LAYOUT" = shared ]; then RB="is$RUN"; RA="is$RUN"; else RB="ib$RUN"; RA="ia$RUN"; fi

threads() { # <pid>: "<tid> <comm> <ticks>" a line
  local t
  for t in /proc/"$1"/task/*; do
    printf '%s %s %s\n' "${t##*/}" "$(tr ' ' '_' < "$t/comm")" "$(awk '{print $(NF-38) + $(NF-37)}' "$t/stat")"
  done
}
idle() { # <label> <root-name>
  [ -d "$S/$2" ] || return 0
  local pid; pid=$(jq -r '.pid' "$S/$2/eidnara/run/host-lifecycle.json")
  quiet "$2" "$1"
  threads "$pid" | sort > "$OUT/t1.txt"
  sleep 30
  threads "$pid" | sort > "$OUT/t2.txt"
  join "$OUT/t1.txt" "$OUT/t2.txt" | awk -v label="$1" -v root="$2" -v kernel="$(stat -c %s "$S/$2/eidnara/context/kernel/kernel.sqlite")" '
    { d = $5 - $3; total += d; if (d > 0) by[$2] += d }
    END {
      printf "{\"label\":\"%s\",\"root\":\"%s\",\"kernel_bytes\":%s,\"ticks_in_30s\":%d,\"by_thread_name\":{", label, root, kernel, total
      sep = ""; for (name in by) { printf "%s\"%s\":%d", sep, name, by[name]; sep = "," }
      print "}}"
    }' >> "$OUT/idle.jsonl"
}
both() { idle "$1" "$RB"; [ "$RA" != "$RB" ] && idle "$1" "$RA"; }

start_root "$RB" || exit 1
[ "$RA" != "$RB" ] && { start_root "$RA" || exit 1; }
seed_b "$RB"
both "B alone"
bun rig/seed.ts "$RA" ws-a "$MA" 0 "$N" 8 "$OUT/seed-a.txt" >> "$OUT/seeds.jsonl"
both "A holds its records"
"$H" "$RA" workspace archive --workspace ws-a --operator op1 > /dev/null 2>&1
both "A archived"
"$H" "$RA" workspace restore --workspace ws-a --operator op1 > /dev/null 2>&1
if [ "$LAYOUT" = shared ]; then
  delete_until_done "$RA" ws-a
else
  "$H" "$RA" stop > /dev/null; rm -rf "$S/$RA"
fi
both "A deleted"
both "A deleted, a second look"
"$H" "$RB" stop > /dev/null 2>&1
rm -rf "$S/$RB" "$S/$RA"
cat "$OUT/idle.jsonl"
echo "idle $LAYOUT $RUN done"
