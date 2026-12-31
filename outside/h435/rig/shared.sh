#!/bin/bash
# shared.sh: the layout of today. One data root and one daemon hold the neighbour B (ws-b) and the acted workspace A
# (ws-a); A is walked through the acts of O2.6 with the product's commands, and behind each act B's fifty questions are
# asked and every file of the root is hashed.
# usage: shared.sh <run-name> <N records of A>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
RUN="$1"; N="$2"
R="s$RUN"
OUT="$S/out/shared-$RUN"
mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl
cd "$S" || exit 1
PREV=""
state() { quiet "$R" "$1"; snap_b "$R" "$1.pre" "$PREV"; ask_b "$R" "$1"; quiet "$R" "$1 asked"; snap_b "$R" "$1.post" "$1.pre"; PREV="$1.post"; }

act "start the shared root" start_root "$R" || { echo "start failed"; exit 1; }
seed_b "$R" || { echo "seed B failed"; exit 1; }
state b-alone-1
state b-alone-2
state b-alone-3

act "create A: the first put" bun rig/seed.ts "$R" ws-a "$MA" 0 1 1 "$OUT/seed-a-first.txt"
state a-created
act "write A: $((N - 1)) more puts by eight writers" bun rig/seed.ts "$R" ws-a "$MA" 1 "$((N - 1))" 8 "$OUT/seed-a.txt"
state a-written
act "show A" "$H" "$R" workspace show --workspace ws-a
act "archive A" "$H" "$R" workspace archive --workspace ws-a --operator op1
state a-archived
act "export A" "$H" "$R" workspace export --workspace ws-a --operator op1 --to "$OUT/export-a.mem"
state a-exported
act "restore A" "$H" "$R" workspace restore --workspace ws-a --operator op1
state a-restored
marks a-restored "$R"
delete_until_done "$R" ws-a
state a-deleted
act "show A behind the delete" "$H" "$R" workspace show --workspace ws-a
act "show B behind the delete" "$H" "$R" workspace show --workspace ws-b
state a-deleted-2
marks a-deleted "$R"
act "stop the shared root" "$H" "$R" stop
"$S/rig/snap.sh" "$R" stopped "$OUT/snaps" | jq -c '. + {state:"stopped"}' >> "$OUT/snaps.jsonl"
marks stopped "$R"
K="$S/$R/eidnara/context/kernel/kernel.sqlite"
printf '{"state":"stopped","kernel_page_count":%s,"kernel_freelist_count":%s,"kernel_page_size":%s}\n' \
  "$(sqlite3 "file:$K?mode=ro&immutable=1" 'pragma page_count')" "$(sqlite3 "file:$K?mode=ro&immutable=1" 'pragma freelist_count')" \
  "$(sqlite3 "file:$K?mode=ro&immutable=1" 'pragma page_size')" >> "$OUT/pages.jsonl"
act "start the shared root again" "$H" "$R" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST"
sleep 2
ask_b "$R" restarted
act "stop the shared root at the end" "$H" "$R" stop
echo "shared $RUN done"
