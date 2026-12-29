#!/bin/bash
# stalled.sh: the daemon makes no progress (SIGSTOP by this script, which started it), a caller asks, gives up at its
# own deadline (the cancel key for the plugin's tools, SIGKILL for a command), and only then the daemon goes on
# (SIGCONT). Did the work that the caller walked away from still happen?
. "$HOME/research/outside/lib.sh"
R=${ROOT:-$S/r14}; W=${WORK:-$S/stalled}; mkdir -p "$W" "$S/proj5"
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
CF="$R/eidnara/run/connection.json"; P="$S/proj5"; DP=$(cat "$R.pid")
TOOLENV=(env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R")
tool() { "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$@"; }
mod() { "${TOOLENV[@]}" bun "$OUT/module.ts" "$CF" "$P" "$@"; }
say() { printf '%s\n' "$*"; }
# warm routes for the sessions used below, so that the calls under test need no route open
tool st-1 memory warm-1 create '{"content":"The warmstall gate stays shut.","category":"PROJECT_RULES"}' > /dev/null
K=$(tool st-1 memory warm-2 create '{"content":"The markstall gate stays shut.","category":"PROJECT_RULES"}' | jq -r '.answer|fromjson|.objectId')

say "== 1. memory tool create: the daemon is stopped, the call is cancelled 400 ms in, the daemon goes on 1 s later"
kill -STOP "$DP"; tool st-1 memory stall-1 create '{"content":"The stalledcreate gate stays shut.","category":"PROJECT_RULES"}' 400 | cut -c1-300
say "rows that hold the word while the daemon is stopped: $(rows_with "$R" stalledcreate)"; sleep 1; kill -CONT "$DP"; sleep 1.5
say "rows 1.5 s behind the daemon's SIGCONT: $(rows_with "$R" stalledcreate)"

say "== 2. the mark: the daemon is stopped, the command is cancelled 400 ms in"
before=$(q "$R" "select count(*) from operation_receipts where cast(result_payload as text) like '%$K%' and cast(result_payload as text) like '%dispositions%';")
kill -STOP "$DP"; tool st-1 mark "mark_stale $K --yes" 400 | jq -r '.outcome + " / " + (.answer|split("\n")[0:3]|join(" "))' | cut -c1-300
sleep 1; kill -CONT "$DP"; sleep 1.5
say "receipts with a disposition of that memory: before $before, behind the SIGCONT $(q "$R" "select count(*) from operation_receipts where cast(result_payload as text) like '%$K%' and cast(result_payload as text) like '%dispositions%';")"

say "== 3. a note: the daemon is stopped, the call is cancelled 400 ms in"
mod st-2 note warm '{"action":"read"}' > /dev/null
kill -STOP "$DP"; mod st-2 note stall-3 '{"action":"write","content":"remember the stallednote valve"}' 400 | cut -c1-260
sleep 1; kill -CONT "$DP"; sleep 1.5
say "notes of the session that hold the word behind the SIGCONT: $(mod st-2 note rd '{"action":"read","filter":"all"}' | jq -r '.answer.content[0].text' | grep -c stallednote)"

say "== 4. seeding put: the daemon is stopped, the command is ended (SIGKILL) 400 ms in"
kill -STOP "$DP"; ( exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R" "$H" gateway --seed "$(put_stmt ws-st s1 "the stalledput rule")" ) > "$W/put.out" 2> "$W/put.err" & pid=$!
sleep 0.4; kill -KILL "$pid"; wait "$pid" 2>/dev/null; say "command status $?; stdout [$(cat "$W/put.out")] stderr [$(cat "$W/put.err")]"
sleep 1; kill -CONT "$DP"; sleep 1.5; say "rows behind the SIGCONT: $(rows_with "$R" stalledput)"

say "== 5. erase-record: the daemon is stopped, the command is ended (SIGKILL) 400 ms in"
E=$(host "$R" gateway --seed "$(put_stmt ws-st e1 "the stallederase rule")" | jq -r .object_id)
kill -STOP "$DP"; ( exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R" "$H" workspace erase-record --workspace ws-st --key "$E" --operator me ) > "$W/era.out" 2> "$W/era.err" & pid=$!
sleep 0.4; kill -KILL "$pid"; wait "$pid" 2>/dev/null; say "command status $?; stdout [$(cat "$W/era.out")] stderr [$(cat "$W/era.err")]"
sleep 1; kill -CONT "$DP"; sleep 1.5; say "rows that still hold the word behind the SIGCONT: $(rows_with "$R" stallederase)"

say "== 6. delete-memory: the daemon is stopped, the command is ended (SIGKILL) 400 ms in"
for j in 1 2 3; do host "$R" gateway --seed "$(put_stmt ws-std "d$j" "the stalleddelete rule $j")" > /dev/null; done
kill -STOP "$DP"; ( exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R" "$H" workspace delete-memory --workspace ws-std --operator me ) > "$W/del.out" 2> "$W/del.err" & pid=$!
sleep 0.4; kill -KILL "$pid"; wait "$pid" 2>/dev/null; say "command status $?; stdout [$(cat "$W/del.out")] stderr [$(cat "$W/del.err")]"
sleep 1; kill -CONT "$DP"; sleep 1.5; say "rows that still hold the word behind the SIGCONT: $(rows_with "$R" stalleddelete)"
