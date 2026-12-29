#!/bin/bash
# sweep4.sh: a note written by the agent (the eidnara_note facade over the plugin's module transport, module.ts),
# cut three ways as in sweep3.sh, then asked again under the same command id and under a new one; and a session's
# delete asked twice. One line per trial: op cut at told notes_after_cut same notes unaware notes
. "$HOME/research/outside/lib.sh"
R=${ROOT:-$S/r12}; W=${WORK:-$S/sw4}; mkdir -p "$W" "$S/proj4"
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
CF="$R/eidnara/run/connection.json"; P="$S/proj4"
MODENV=(env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R")
mod() { "${MODENV[@]}" bun "$OUT/module.ts" "$CF" "$P" "$@"; }
short() { tr '\n' ' ' < "$1" | cut -c1-200; }
# notes SESSION WORD: how many notes of the session hold the word, by the tool's own read.
notes() { mod "$1" note "read-$RANDOM" '{"action":"read","filter":"all","limit":100}' | jq -r '.answer.content[0].text' | grep -c "$2"; }
n=0
trial() { # cut at
  local cut=$1 at=$2; n=$((n+1)); local t="$W/note.$cut.$n" w="note${cut}${n}zv" sess="ns-$cut-$n" cmd="cmd-$n" args e0 e1 eu
  args='{"action":"write","content":"remember the '$w' valve"}'
  mod "$sess" note "warm-$n" '{"action":"read"}' > /dev/null
  case $cut in
    abort) mod "$sess" note "$cmd" "$args" "$at" > "$t.cut.out" 2> "$t.cut.err"; sleep 0.3;;
    kill)  ( exec "${MODENV[@]}" bun "$OUT/module.ts" "$CF" "$P" "$sess" note "$cmd" "$args" ) > "$t.cut.out" 2> "$t.cut.err" &
           local pid=$!; nap "$at"; if kill -STOP "$pid" 2>/dev/null; then sleep 1; kill -KILL "$pid" 2>/dev/null; fi; wait "$pid" 2>/dev/null;;
    daemon) ( exec "${MODENV[@]}" bun "$OUT/module.ts" "$CF" "$P" "$sess" note "$cmd" "$args" ) > "$t.cut.out" 2> "$t.cut.err" &
           local pid=$! dp i=0; dp=$(cat "$R.pid"); nap "$at"; kill -KILL "$dp" 2>/dev/null
           while kill -0 "$pid" 2>/dev/null; do i=$((i+1)); [ $i -gt 900 ] && { kill -KILL "$pid"; echo hung > "$t.hung"; break; }; sleep 0.05; done; wait "$pid" 2>/dev/null
           while kill -0 "$dp" 2>/dev/null; do sleep 0.02; done; start_daemon "$R" > /dev/null; wait_store "$R";;
  esac
  e0=$(notes "$sess" "$w")
  mod "$sess" note "$cmd" "$args" > "$t.same.out" 2> "$t.same.err"; e1=$(notes "$sess" "$w")
  mod "$sess" note "${cmd}-again" "$args" > "$t.un.out" 2> "$t.un.err"; eu=$(notes "$sess" "$w")
  printf 'note\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$cut" "$at" "$(short "$t.cut.out")$([ -f "$t.hung" ] && echo ' (hung 45 s)')" "$e0" "$(short "$t.same.out")" "$e1" "$(short "$t.un.out")" "$eu"
}
for at in ${ABORTS:-2 6 10 14 18 22 26 30}; do trial abort "$at"; done
for at in ${KILLS:-0.060 0.070 0.080 0.085 0.090 0.095 0.100 0.105 0.110 0.120 0.130}; do trial kill "$at"; done
for at in ${DKILLS:-0.075 0.080 0.085 0.090 0.095 0.100 0.105 0.110}; do trial daemon "$at"; done
echo "== a session's delete, asked twice, then a note under the deleted session"
mod del-1 note d-1 '{"action":"write","content":"remember the deletedsess valve"}' | cut -c1-200
mod del-1 delete-session | cut -c1-200; mod del-1 delete-session | cut -c1-200
mod del-1 note d-2 '{"action":"read","filter":"all"}' | cut -c1-300
mod del-1 note d-1 '{"action":"write","content":"remember the deletedsess valve"}' | cut -c1-300
mod del-1 note d-3 '{"action":"write","content":"remember the deletedsess valve"}' | cut -c1-300
