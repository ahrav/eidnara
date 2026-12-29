#!/bin/bash
# stalled2.sh: as stalled.sh for the memory tool and the mark, with the plugin's process long-lived: its connection and
# route stand (a first read), then the daemon is stopped, then the call goes out and is cancelled 400 ms later, and the
# daemon goes on one second behind the cancel.
. "$HOME/research/outside/lib.sh"
R=${ROOT:-$S/r14}; mkdir -p "$S/proj5"
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
CF="$R/eidnara/run/connection.json"; P="$S/proj5"; DP=$(cat "$R.pid")
TOOLENV=(env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R")
tool() { "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$@"; }
say() { printf '%s\n' "$*"; }
one() { # label word driver-args...
  local label=$1 word=$2; shift 2
  say "== $label"
  ( exec env -i H249_PAUSE_MS=700 PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R" bun "$OUT/tool.ts" "$CF" "$P" "$@" ) > "$S/stalled2.out" 2> "$S/stalled2.err" &
  local pid=$!
  sleep 0.45; say "the driver said on standard error: [$(tr '\n' ' ' < "$S/stalled2.err")]"; kill -STOP "$DP"
  wait "$pid"; say "the tool answered: $(cut -c1-330 "$S/stalled2.out")"
  say "while the daemon is stopped: $($word)"; sleep 1; kill -CONT "$DP"; sleep 1.5; say "1.5 s behind the daemon's SIGCONT: $($word)"
}
c1() { echo "rows that hold the word $(rows_with "$R" stalledcreate2)"; }
one "memory tool create, cancelled 400 ms after it was sent to a stopped daemon" c1 st-3 memory stall-c create '{"content":"The stalledcreate2 gate stays shut.","category":"PROJECT_RULES"}' 400
say "-- asked again under the same call id: $(tool st-3 memory stall-c create '{"content":"The stalledcreate2 gate stays shut.","category":"PROJECT_RULES"}' | cut -c1-200)"
K=$(tool st-3 memory seed-m create '{"content":"The markstall2 gate stays shut.","category":"PROJECT_RULES"}' | jq -r '.answer|fromjson|.objectId')
c2() { echo "receipts with a disposition of the memory $(q "$R" "select count(*) from operation_receipts where cast(result_payload as text) like '%$K%' and cast(result_payload as text) like '%dispositions%';")"; }
one "mark_stale --yes, cancelled 400 ms after it was sent to a stopped daemon" c2 st-3 mark "mark_stale $K --yes" 400
A=$(tool st-3 memory seed-a create '{"content":"The archstall2 gate stays shut.","category":"PROJECT_RULES"}' | jq -r '.answer|fromjson|.objectId')
c3() { echo "rows that hold the word (all|live) $(rows_with "$R" archstall2)"; }
one "memory tool archive, cancelled 400 ms after it was sent to a stopped daemon" c3 st-3 memory stall-a archive '{"objectId":"'$A'","reason":"gone"}' 400
