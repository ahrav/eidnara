#!/bin/bash
# walk.sh <root> <order> <step>...: walks workspace A (acme) through the named steps on the data root <root>, one
# operation at a time. Behind each operation the daemon is stopped and the root is copied and counted (snap.sh) as
# <order>-<nn>-<step>; then the daemon runs idle for 20 s, is stopped and copied again as <order>-<nn>-<step>.r, which
# is the same state behind one restart. Nothing here names B (zeta): every command is A's, or the daemon's.
# The commands and their outputs go to $SCR/walk/<order>.log.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; order="$2"; shift 2
A_DIR="$SCR/w/acme/app"; A_ID=tenant-acme; OP=op-h287
log="$SCR/walk/$order.log"; mkdir -p "$SCR/walk"
say() { printf '%s\n' "$*" >> "$log"; }
run() { say "\$ $(date -u +%T) eidnara-host $*"; host "$root" "$@" >> "$log" 2>&1; local code=$?; say "exit=$code"; return $code; }
seedput() { # <target json> <name> <category> <summary> [author]
  local statement
  statement="$(jq -cn --argjson target "$1" --arg name "$2" --arg category "$3" --arg summary "$4" --arg author "${5:-}" \
    '$target + {write:{put:{name:$name,memory:{category:$category,summary:$summary,rationale:"written in the walk",source_kind:"assistant",lineage:"eidnara_memory"}}}} + (if $author != "" then {author:$author, own:true} else {} end)')"
  host "$root" gateway --seed "$statement" 2>>"$log"
}
A_MAPPED="$(jq -cn --arg d "$A_DIR" '{workspace:"acme",directory:$d,existing_project:true}')"
until_done() { # an erase or a delete that answers pending is sent again, as its own words ask, at most 12 times
  local i; for i in $(seq 1 12); do if run "$@"; then return 0; fi; sleep 5; done; return 1
}
op_create() { "$TOOLS/fill.sh" "$root" acme "$A_DIR" "$A_ID" seed >> "$log" 2>&1; }
op_write() { "$TOOLS/fill.sh" "$root" acme "$A_DIR" "$A_ID" days >> "$log" 2>&1; }
op_bulk() { # 300 further records of A, each of its own text
  touch "$SCR/$root/eidnara/portable-seeding.marker"
  local i; for i in $(seq 1 300); do seedput "$A_MAPPED" "bulk-$i" FINDING "Bulk finding $i of the order service: shipment batch $((i * 37 % 1000)) left dock $((i % 12)) on a Tuesday." > /dev/null; done
  say "bulk: 300 puts sent"
}
op_bulkbig() { # H287_BIG further records of A (10,000 by default), written by eight writers side by side
  touch "$SCR/$root/eidnara/portable-seeding.marker"
  local w; for w in 1 2 3 4 5 6 7 8; do ( local i; for i in $(seq 1 $(( ${H287_BIG:-10000} / 8 ))); do seedput "$A_MAPPED" "big-$w-$i" FINDING "Big finding $w-$i of the order service: shipment batch $((i * 37 % 1000)) left dock $((i % 12)) for depot $w on a Tuesday." > /dev/null; done ) & done; wait
  say "bulkbig: ${H287_BIG:-10000} puts sent"
}
op_create2() { # a second life under new names: the first life's statements are answered from their receipts
  touch "$SCR/$root/eidnara/portable-seeding.marker"
  local target; for target in "$A_MAPPED" "$(jq -cn --arg w "$A_ID" '{workspace:$w,existing_project:false}')"; do
    seedput "$target" t-rule-01 PROJECT_RULES "Commit messages start with the ticket number." > /dev/null
    seedput "$target" t-rule-04 ARCHITECTURE "The harbor opens at six and the tide table is the source of truth." > /dev/null
    seedput "$target" t-evidence FINDING "$(cat "$SCR/fx/EVIDENCE.md")" > /dev/null
    seedput "$target" t-own-01 PROJECT_RULES "pat prefers tabs in Makefiles." pat > /dev/null
  done; say "create2: 8 puts sent"
}
op_show() { run workspace show --workspace any --directory "$A_DIR"; run workspace show --workspace "$A_ID"; }
op_archive() { run workspace archive --workspace any --directory "$A_DIR" --operator "$OP"; run workspace archive --workspace "$A_ID" --operator "$OP"; }
op_restore() { run workspace restore --workspace any --directory "$A_DIR" --operator "$OP"; run workspace restore --workspace "$A_ID" --operator "$OP"; }
op_reach() { # a transfer as the contract words it, "the host's change of who reaches the id": a new principal binds A and writes there
  touch "$SCR/$root/eidnara/portable-seeding.marker"
  say "reach: quinn writes into A: $(seedput "$A_MAPPED" reach-01 PROJECT_RULES "quinn keeps the release checklist in the wiki." quinn)"
  local bind; bind="$(jq -cn --arg d "$A_DIR" '{versions:[1,2],workspace:"acme",principal:"quinn",host_session:"walk",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')"
  H287_PASSES=1 HOME="${H287_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H287_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/$root" bun "$TOOLS/ask.ts" "$EHOST" "$bind" "$SCR/fx/queries.json" "$SCR/walk/$order.reach.times.tsv" > "$SCR/walk/$order.reach.jsonl" 2>>"$log"
  say "reach: quinn was answered $(wc -l < "$SCR/walk/$order.reach.jsonl") lines"
}
op_copy() { # a transfer by the copy road: what A's binding finds and reads is written into a third workspace
  touch "$SCR/$root/eidnara/portable-seeding.marker"
  local bind target n=0; bind="$(jq -cn --arg d "$A_DIR" '{versions:[1,2],workspace:"acme",principal:"pat",host_session:"walk",sources:["memory"],operations:["find","read"],directory:$d,existing_project:true}')"
  target="$(jq -cn '{workspace:"tenant-acme-next",existing_project:false}')"
  H287_PASSES=1 HOME="${H287_HOME:-$SCR/home}" XDG_CONFIG_HOME="${H287_HOME:-$SCR/home}/.config" XDG_DATA_HOME="$SCR/$root" bun "$TOOLS/ask.ts" "$EHOST" "$bind" "$SCR/fx/queries50.json" "$SCR/walk/$order.copy.times.tsv" > "$SCR/walk/$order.copy.jsonl" 2>>"$log"
  while IFS= read -r record; do
    n=$((n + 1))
    seedput "$target" "moved-$n" "$(jq -r .category <<< "$record")" "$(jq -r .summary <<< "$record")" > /dev/null
  done < <(jq -c 'select(.outcome == "content") | .content | {category, summary}' "$SCR/walk/$order.copy.jsonl" | LC_ALL=C sort -u | head -80)
  say "copy: $n records of A written into tenant-acme-next"
}
op_erase() { # one record of A whose text B holds too: the first seeded rule of the mapped workspace
  local key; key="$(grep -m1 '^put s-rule-01:' "$SCR/fill/r1-acme/seed.log" | sed 's/^put s-rule-01: //' | jq -r .object_id)"
  until_done workspace erase-record --workspace any --directory "$A_DIR" --key "$key" --operator "$OP"
}
op_sessiondelete() { say "\$ $(date -u +%T) session.delete of A's session standup: $( (cd "$H287_REPO" && HOME="${H287_HOME:-$SCR/home}" bun "$TOOLS/wire.ts" "$SCR/$root/eidnara/run/connection.json" "$A_DIR" pi standup '{"method":"session.delete"}') 2>&1 | cut -c1-300)"; }
op_delete() { until_done workspace delete-memory --workspace any --directory "$A_DIR" --operator "$OP"; until_done workspace delete-memory --workspace "$A_ID" --operator "$OP"; }
op_rebuild() { ( cd "$A_DIR" && run search rebuild; sleep 5; run search status ); }
op_idle() { sleep 1; }
n=0
for step in "$@"; do
  n=$((n + 1)); name="$order-$(printf '%02d' "$n")-$step"
  say "== $name $(date -u +%T)"
  "op_$step"
  sleep 2
  host "$root" stop >> "$log" 2>&1; "$TOOLS/snap.sh" "$root" "$name" >> "$log" 2>&1
  host "$root" start < /dev/null >> "$log" 2>&1; sleep 20
  host "$root" stop >> "$log" 2>&1; "$TOOLS/snap.sh" "$root" "$name.r" >> "$log" 2>&1
  host "$root" start < /dev/null >> "$log" 2>&1
  echo "$name $(date -u +%T)"
done
