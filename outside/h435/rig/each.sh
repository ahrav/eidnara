#!/bin/bash
# each.sh: the prototype's layout. The neighbour B (ws-b) has a data root and a daemon of its own (b<run>) and the
# acted workspace A (ws-a) another (a<run>), chosen by XDG_DATA_HOME at each start of eidnara-host. A is walked
# through the acts of O2.6, once with the product's commands inside its own root and once as acts on the root itself
# (a copy for the transfer, a move for the archive, a removal for the delete). Behind each act B's fifty questions are
# asked of B's daemon and every file of B's root is hashed.
# usage: each.sh <run-name> <N records of A>
. /data/tsw/tmp/h435-fFtx8a/rig/lib.sh
RUN="$1"; N="$2"
RB="b$RUN"; RA="a$RUN"; RC="c$RUN"
OUT="$S/out/each-$RUN"
mkdir -p "$OUT"; rm -f "$OUT"/*.jsonl
cd "$S" || exit 1
PREV=""
state() { [ -d "$S/$RA" ] && quiet "$RA" "$1"; quiet "$RB" "$1"; snap_b "$RB" "$1.pre" "$PREV"; ask_b "$RB" "$1"; quiet "$RB" "$1 asked"; snap_b "$RB" "$1.post" "$1.pre"; PREV="$1.post"; }
ask_a() { bun rig/ask.ts "$1" ws-a 1 sam "$MA" 50 1 "$2" | jq -c --arg state "$2" '. + {state:$state}' >> "$OUT/asks-a.jsonl"; }
du_root() { printf '{"state":"%s","root":"%s","bytes_all":%s,"bytes_without_payload":%s}\n' "$1" "$2" \
  "$(du -sb "$S/$2" | cut -f1)" "$(du -sb --exclude=generations "$S/$2" | cut -f1)" >> "$OUT/roots.jsonl"; }

act "start B's root" start_root "$RB" || { echo "start failed"; exit 1; }
seed_b "$RB" || { echo "seed B failed"; exit 1; }
state b-alone-1
state b-alone-2
state b-alone-3

act "create A: a root and a daemon of its own" start_root "$RA"
act "create A: the first put" bun rig/seed.ts "$RA" ws-a "$MA" 0 1 1 "$OUT/seed-a-first.txt"
du_root a-created "$RA"
state a-created
act "write A: $((N - 1)) more puts by eight writers" bun rig/seed.ts "$RA" ws-a "$MA" 1 "$((N - 1))" 8 "$OUT/seed-a.txt"
du_root a-written "$RA"
state a-written
act "show A" "$H" "$RA" workspace show --workspace ws-a
act "archive A" "$H" "$RA" workspace archive --workspace ws-a --operator op1
state a-archived
act "export A" "$H" "$RA" workspace export --workspace ws-a --operator op1 --to "$OUT/export-a.mem"
state a-exported
act "restore A" "$H" "$RA" workspace restore --workspace ws-a --operator op1
state a-restored
marks a-restored "$RA" "$RB"

# The transfer as a copy of the root: stop, copy, start the copy under another path, ask A's questions of both.
ask_a "$RA" a-source
act "stop A's daemon" "$H" "$RA" stop
act "copy A's root" cp -a "$S/$RA" "$S/$RC"
act "start the copy of A's root" "$H" "$RC" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST"
sleep 2
ask_a "$RC" a-copy
du_root a-copied "$RC"
state a-copied
act "stop the copy" "$H" "$RC" stop

# The archive as a move of the stopped root, and its return.
mkdir -p "$S/arch$RUN"
act "move A's root aside" mv "$S/$RA" "$S/arch$RUN/$RA"
state a-moved-aside
act "move A's root back" mv "$S/arch$RUN/$RA" "$S/$RA"
act "start A's root again" "$H" "$RA" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST"
sleep 2
ask_a "$RA" a-back
state a-moved-back

# The delete as the removal of the root.
act "stop A's daemon for the removal" "$H" "$RA" stop
act "remove A's root" rm -rf "$S/$RA"
act "remove the copy of A's root" rm -rf "$S/$RC"
rmdir "$S/arch$RUN"
state a-removed
state a-removed-2
marks a-removed "$RA" "$RB"
act "stop B's root" "$H" "$RB" stop
"$S/rig/snap.sh" "$RB" stopped "$OUT/snaps" | jq -c '. + {state:"stopped"}' >> "$OUT/snaps.jsonl"
act "start B's root again" "$H" "$RB" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST"
sleep 2
ask_b "$RB" restarted
act "stop B's root at the end" "$H" "$RB" stop
echo "each $RUN done"
