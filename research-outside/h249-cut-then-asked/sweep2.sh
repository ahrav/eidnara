#!/bin/bash
# sweep2.sh: the daemon is ended (SIGKILL) DELAY after the caller started, the caller is left to end by itself,
# the daemon is started again on the same data root, and the caller asks again.
# One line per trial, tab separated:
# op delay caller_status told_stdout told_stderr asked_while_down effect_after_restart second second_exit effect_after_second third unaware unaware_exit effect_after_unaware
. "$HOME/research/outside/lib.sh"
R=${ROOT:-$S/r6}; W=${WORK:-$S/sw2}; mkdir -p "$W"
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
DELAYS=${DELAYS:-"0.004 0.006 0.008 0.010 0.012 0.014 0.016 0.018 0.020 0.022 0.024 0.027 0.030 0.035"}
one() { tr '\n' ' ' < "$1" | cut -c1-230; }
# cut_daemon DELAY TAG cmd...: runs the command, ends the daemon DELAY later, waits up to 40 s for the command.
cut_daemon() {
  local delay=$1 tag=$2; shift 2
  ( exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="$R" "$@" ) > "$tag.out" 2> "$tag.err" &
  local pid=$! dp; dp=$(cat "$R.pid")
  nap "$delay"
  kill -KILL "$dp" 2>/dev/null
  local i=0
  while kill -0 "$pid" 2>/dev/null; do i=$((i+1)); [ $i -gt 800 ] && { kill -KILL "$pid"; echo "hung" > "$tag.hung"; break; }; sleep 0.05; done
  wait "$pid" 2>/dev/null; echo "exit:$?$( [ -f "$tag.hung" ] && echo ':hung-40s')" > "$tag.st"
  while kill -0 "$dp" 2>/dev/null; do sleep 0.02; done
}
revive() { start_daemon "$R" > /dev/null; wait_store "$R"; }
i=0
for d in $DELAYS; do
  i=$((i+1))
  for op in put correct retire erase delete; do
    t="$W/$op.$i"; w="${op}w${i}zk"
    case $op in
      put)     cmd=(gateway --seed "$(put_stmt ws-p "p$i" "the $w rule")"); un=(gateway --seed "$(put_stmt ws-p "p${i}again" "the $w rule")");;
      correct) k=$(host "$R" gateway --seed "$(put_stmt ws-c "c$i" "the base$i rule")" | jq -r .object_id)
               cmd=(gateway --seed "$(correct_stmt ws-c "$k" 1 "the $w rule")"); un=(gateway --seed "$(correct_stmt ws-c "$k" 1 "the $w rule, said otherwise")");;
      retire)  k=$(host "$R" gateway --seed "$(put_stmt ws-r "r$i" "the $w rule")" | jq -r .object_id)
               cmd=(gateway --seed "$(retire_stmt ws-r "$k" 1)"); un=();;
      erase)   k=$(host "$R" gateway --seed "$(put_stmt ws-e "e$i" "the $w rule")" | jq -r .object_id)
               cmd=(workspace erase-record --workspace ws-e --key "$k" --operator me); un=(workspace erase-record --workspace ws-e --key "$k" --operator someone-else);;
      delete)  for j in 1 2 3; do host "$R" gateway --seed "$(put_stmt "ws-d$i" "d$j" "the $w rule $j")" > /dev/null; done
               cmd=(workspace delete-memory --workspace "ws-d$i" --operator me); un=();;
    esac
    cut_daemon "$d" "$t.cut" "$H" "${cmd[@]}"
    host "$R" "${cmd[@]}" > "$t.down.out" 2> "$t.down.err"; xd=$?
    revive
    e0=$(rows_with "$R" "$w")
    host "$R" "${cmd[@]}" > "$t.a1.out" 2> "$t.a1.err"; x1=$?; e1=$(rows_with "$R" "$w")
    host "$R" "${cmd[@]}" > "$t.a2.out" 2> "$t.a2.err"
    if [ ${#un[@]} -gt 0 ]; then host "$R" "${un[@]}" > "$t.u.out" 2> "$t.u.err"; xu=$?; eu=$(rows_with "$R" "$w"); u="$(one "$t.u.out")$(one "$t.u.err")"; else xu=-; eu=-; u=-; fi
    printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$op" "$d" "$(cat "$t.cut.st")" "$(one "$t.cut.out")" "$(one "$t.cut.err")" "x=$xd $(one "$t.down.out")$(one "$t.down.err")" "$e0" "$(one "$t.a1.out")$(one "$t.a1.err")" "$x1" "$e1" "$(one "$t.a2.out")$(one "$t.a2.err")" "$u" "$xu" "$eu"
  done
done
