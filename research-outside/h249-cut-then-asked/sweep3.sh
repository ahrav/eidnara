#!/bin/bash
# sweep3.sh: the plugin's own memory tool and mark command (tool.ts), cut three ways, then asked again.
#   abort:  the harness's cancel key reaches the tool as its abort signal, N ms after the call began
#   kill:   the process that holds the plugin is stopped at a delay, the daemon gets one second, the process is ended
#   daemon: the daemon is ended at a delay, the process ends by itself, the daemon is started again
# One line per trial, tab separated:
# op cut at told effect_after_cut same same_effect unaware unaware_effect
. "$HOME/research/outside/lib.sh"
R=${ROOT:-$S/r10}; W=${WORK:-$S/sw3}; mkdir -p "$W" "$S/proj3"
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
CF="$R/eidnara/run/connection.json"; P="$S/proj3"
TOOLENV=(env -i PATH=/opt/node/line-24/bin:/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R")
tool() { "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$@"; }
short() { tr '\n' ' ' < "$1" | sed -E 's/\\"note\\":\\"[^"]*\\",?//; s/\\"served\\":\\"[a-z_]*\\",?//' | cut -c1-260; }
events() { q "$R" "select count(*) from decision_events where decision_id=(select decision_id from decisions where object_id='$1');"; }
oid() { jq -r '.answer | fromjson | .objectId' 2>/dev/null; }
n=0
trial() { # op cut at
  local op=$1 cut=$2 at=$3; n=$((n+1)); local t="$W/$op.$cut.$n" w="${op}${cut}${n}zv" sess="s-$op-$cut-$n" call="c-$n" a b args kind=memory eff
  case $op in
    create)  args='{"content":"The '$w' gate stays shut.","category":"PROJECT_RULES"}'; eff() { rows_with "$R" "$w"; };;
    revise)  a=$(tool "$sess" memory "seed-$n" create '{"content":"The base'$n'r gate stays shut.","category":"PROJECT_RULES"}' | oid)
             args='{"objectId":"'$a'","content":"The '$w' gate stays open.","reason":"changed"}'; eff() { rows_with "$R" "$w"; };;
    archive) a=$(tool "$sess" memory "seed-$n" create '{"content":"The '$w' gate stays shut.","category":"PROJECT_RULES"}' | oid)
             args='{"objectId":"'$a'","reason":"no longer true"}'; eff() { rows_with "$R" "$w"; };;
    merge)   a=$(tool "$sess" memory "seed-$n-a" create '{"content":"The base'$n'ma gate stays shut.","category":"PROJECT_RULES"}' | oid)
             b=$(tool "$sess" memory "seed-$n-b" create '{"content":"The base'$n'mb gate stays shut.","category":"PROJECT_RULES"}' | oid)
             args='{"objectIds":["'$a'","'$b'"],"content":"The '$w' gates stay shut.","reason":"one rule"}'; eff() { rows_with "$R" "$w"; };;
    mark)    a=$(tool "$sess" memory "seed-$n" create '{"content":"The '$w' gate stays shut.","category":"PROJECT_RULES"}' | oid)
             kind=mark; eff() { events "$a"; };;
  esac
  run() { if [ $kind = memory ]; then tool "$1" memory "$2" "$op" "$args" ${3:+"$3"}; else tool "$1" mark "mark_stale $a --yes" ${3:+"$3"}; fi; }
  case $cut in
    abort) run "$sess" "$call" "$at" > "$t.cut.out" 2> "$t.cut.err"; sleep 0.3;;
    kill)  ( if [ $kind = memory ]; then exec "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$sess" memory "$call" "$op" "$args"; else exec "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$sess" mark "mark_stale $a --yes"; fi ) > "$t.cut.out" 2> "$t.cut.err" &
           local pid=$!; nap "$at"; if kill -STOP "$pid" 2>/dev/null; then sleep 1; kill -KILL "$pid" 2>/dev/null; fi; wait "$pid" 2>/dev/null;;
    daemon) ( if [ $kind = memory ]; then exec "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$sess" memory "$call" "$op" "$args"; else exec "${TOOLENV[@]}" bun "$OUT/tool.ts" "$CF" "$P" "$sess" mark "mark_stale $a --yes"; fi ) > "$t.cut.out" 2> "$t.cut.err" &
           local pid=$! dp i=0; dp=$(cat "$R.pid"); nap "$at"; kill -KILL "$dp" 2>/dev/null
           while kill -0 "$pid" 2>/dev/null; do i=$((i+1)); [ $i -gt 900 ] && { kill -KILL "$pid"; echo hung > "$t.hung"; break; }; sleep 0.05; done; wait "$pid" 2>/dev/null
           while kill -0 "$dp" 2>/dev/null; do sleep 0.02; done; start_daemon "$R" > /dev/null; wait_store "$R";;
  esac
  local e0 e1 eu; e0=$(eff)
  run "$sess" "$call" > "$t.same.out" 2> "$t.same.err"; e1=$(eff)
  if [ $kind = memory ]; then run "$sess" "${call}-again" > "$t.un.out" 2> "$t.un.err"; else run "${sess}-other" x > "$t.un.out" 2> "$t.un.err"; fi; eu=$(eff)
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$op" "$cut" "$at" "$(short "$t.cut.out")$([ -f "$t.hung" ] && echo ' (hung 45 s)')" "$e0" "$(short "$t.same.out")" "$e1" "$(short "$t.un.out")" "$eu"
}
for op in ${OPS:-create revise archive merge mark}; do
  for at in ${ABORTS:-4 8 12 16 20 24 28 32 40}; do trial "$op" abort "$at"; done
  for at in ${KILLS:-0.100 0.110 0.120 0.130 0.140 0.150 0.160 0.170 0.180}; do trial "$op" kill "$at"; done
  for at in ${DKILLS:-0.110 0.120 0.130 0.140 0.150 0.160 0.170}; do trial "$op" daemon "$at"; done
done
