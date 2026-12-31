#!/bin/bash
# lib.sh: what the two walks share. Sourced by shared.sh and each.sh.
S=/data/tsw/tmp/h435-fFtx8a
DIGEST=b911c35f9feb75c7746cffacf77b53d6423f0a6ff32ea00ae50e3fa4a54f758d
export PATH=/opt/node/line-24/bin:$PATH
H="$S/rig/host.sh"
MA=alfaqz      # the marker of the acted workspace A
MB=bravoqz     # the marker of the neighbour B

now_ms() { date +%s%3N; }

# act <name> <command...>: runs the command, records its time, exit status, output and the first of its error text.
act() {
  local name="$1"; shift
  local s e c out
  s=$(now_ms)
  out=$("$@" 2>"$OUT/last.err"); c=$?
  e=$(now_ms)
  jq -cn --arg act "$name" --argjson ms "$((e - s))" --argjson exit "$c" --arg out "$(printf '%s' "$out" | head -c 1500)" --arg err "$(head -c 600 "$OUT/last.err")" \
    '{act:$act,ms:$ms,exit:$exit,out:$out,err:$err}' >> "$OUT/acts.jsonl"
  return $c
}

# start_root <root-name>: a fresh data root with a daemon of its own, and the seeding marker.
start_root() {
  mkdir -m 700 "$S/$1" || return 1
  "$H" "$1" start --payload-dir "$S/payload" --payload-manifest-digest "$DIGEST" < /dev/null > "$OUT/start-$1.json" 2>&1 || return 1
  touch "$S/$1/eidnara/portable-seeding.marker"
}

# seed_b <root-name>: the neighbour's memory: 200 records of the workspace and one that the principal pat alone reads.
seed_b() {
  bun "$S/rig/seed.ts" "$1" ws-b "$MB" 0 200 8 "$OUT/seed-b.txt" >> "$OUT/seeds.jsonl" || return 1
  bun "$S/rig/seed.ts" "$1" ws-b "${MB}pat" 0 1 1 "$OUT/seed-b-pat.txt" pat true >> "$OUT/seeds.jsonl"
}

# ask_b <root-name> <state>: the neighbour's fifty questions under version 1 as sam and under version 2 as pat.
ask_b() {
  bun "$S/rig/ask.ts" "$1" ws-b 1 sam "$MB" 50 3 "$2" | jq -c --arg state "$2" '. + {state:$state}' >> "$OUT/asks.jsonl"
  bun "$S/rig/ask.ts" "$1" ws-b 2 pat "$MB" 50 3 "$2" | jq -c --arg state "$2" '. + {state:$state}' >> "$OUT/asks.jsonl"
}

# snap_b <root-name> <state> <previous-state>: the root's bytes in this state, and what differs from the state before.
snap_b() {
  "$S/rig/snap.sh" "$1" "$2" "$OUT/snaps" | jq -c --arg state "$2" '. + {state:$state}' >> "$OUT/snaps.jsonl"
  if [ -n "$3" ]; then
    "$S/rig/snapdiff.sh" "$OUT/snaps/$3.sha" "$OUT/snaps/$2.sha" "$OUT/snaps/$3--$2.diff" \
      | jq -c --arg from "$3" --arg to "$2" --arg root "$1" '. + {root:$root,from:$from,to:$to}' >> "$OUT/diffs.jsonl"
  fi
}

# marks <state> <root-name...>: A's marker and B's marker in each named root.
marks() {
  local state="$1"; shift
  local r
  for r in "$@"; do
    "$S/rig/marker.sh" "$r" "$MA" | jq -c --arg state "$state" '. + {state:$state}' >> "$OUT/marks.jsonl"
    "$S/rig/marker.sh" "$r" "$MB" | jq -c --arg state "$state" '. + {state:$state}' >> "$OUT/marks.jsonl"
  done
}

# delete_until_done <root-name> <workspace>: `workspace delete-memory` until it exits 0, at most 60 runs.
delete_until_done() {
  local run=1
  until act "delete-memory A run $run" "$H" "$1" workspace delete-memory --workspace "$2" --operator op1; do
    run=$((run + 1)); [ "$run" -gt 60 ] && return 1
  done
}

# quiet <root-name>: waits until the root's files (path, size, modification time; the payload's copy left out) stand
# unchanged across two looks 4 s apart, twice in a row: the daemon writes artifact files and store pages some seconds
# behind a write, and a snapshot before that would count the daemon's own late work as the next act's.
fingerprint() { (cd "$S/$1" && find . -type f -not -path './eidnara/lifecycle/generations/*' -printf '%p %s %T@\n' 2>/dev/null | sort | sha256sum); }
quiet() {
  local s a b same=0 i
  s=$(now_ms)
  a=$(fingerprint "$1")
  for i in $(seq 1 150); do
    sleep 3
    b=$(fingerprint "$1")
    if [ "$a" = "$b" ]; then same=$((same + 1)); else same=0; fi
    a="$b"
    [ "$same" -ge 2 ] && break
  done
  printf '{"quiet":"%s","behind":"%s","ms":%s,"settled":%s}\n' "$1" "$2" "$(( $(now_ms) - s ))" "$([ "$same" -ge 2 ] && echo true || echo false)" >> "$OUT/quiet.jsonl"
}
