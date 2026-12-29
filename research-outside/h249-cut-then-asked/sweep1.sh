#!/bin/bash
# sweep1.sh: the caller is cut (SIGSTOP at a delay, one second for the daemon, SIGKILL), then asks again.
# One line per trial on standard output, tab separated:
# op delay status told(first stdout) effect_after_cut second second_exit effect_after_second third unaware unaware_exit effect_after_unaware
. "$HOME/research/outside/lib.sh"
R=${ROOT:-$S/r4}; W=${WORK:-$S/sw1b}; mkdir -p "$W"
[ -f "$R.pid" ] && kill -0 "$(cat "$R.pid")" 2>/dev/null || start_daemon "$R" > /dev/null; wait_store "$R"
DELAYS=${DELAYS:-"0.000 0.004 0.008 0.012 0.016 0.020 0.025 0.030 0.035 0.040 0.050 0.060 0.080"}
one() { tr '\n' ' ' < "$1" | cut -c1-200; }
i=0
for d in $DELAYS; do
  i=$((i+1))
  # --- seed put
  w="putw${i}zq"; t="$W/put.$i"; st=$(put_stmt ws-p "p$i" "the $w rule")
  cut_caller3 "$R" "$d" "$t.cut" "$H" gateway --seed "$st"
  e0=$(rows_with "$R" "$w")
  host "$R" gateway --seed "$st" > "$t.a1.out" 2> "$t.a1.err"; x1=$?; e1=$(rows_with "$R" "$w")
  host "$R" gateway --seed "$st" > "$t.a2.out" 2> "$t.a2.err"
  host "$R" gateway --seed "$(put_stmt ws-p "p${i}again" "the $w rule")" > "$t.u.out" 2> "$t.u.err"; xu=$?; eu=$(rows_with "$R" "$w")
  printf 'put\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$d" "$(cat "$t.cut.st")" "$(one "$t.cut.out")" "$e0" "$(one "$t.a1.out")$(one "$t.a1.err")" "$x1" "$e1" "$(one "$t.a2.out")$(one "$t.a2.err")" "$(one "$t.u.out")$(one "$t.u.err")" "$xu" "$eu"
  # --- seed correct
  w="corw${i}zq"; t="$W/cor.$i"
  k=$(host "$R" gateway --seed "$(put_stmt ws-c "c$i" "the base$i rule")" | jq -r .object_id)
  st=$(correct_stmt ws-c "$k" 1 "the $w rule")
  cut_caller3 "$R" "$d" "$t.cut" "$H" gateway --seed "$st"
  e0=$(rows_with "$R" "$w")
  host "$R" gateway --seed "$st" > "$t.a1.out" 2> "$t.a1.err"; x1=$?; e1=$(rows_with "$R" "$w")
  host "$R" gateway --seed "$st" > "$t.a2.out" 2> "$t.a2.err"
  host "$R" gateway --seed "$(correct_stmt ws-c "$k" 1 "the $w rule, said otherwise")" > "$t.u.out" 2> "$t.u.err"; xu=$?; eu=$(rows_with "$R" "$w")
  printf 'correct\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$d" "$(cat "$t.cut.st")" "$(one "$t.cut.out")" "$e0" "$(one "$t.a1.out")$(one "$t.a1.err")" "$x1" "$e1" "$(one "$t.a2.out")$(one "$t.a2.err")" "$(one "$t.u.out")$(one "$t.u.err")" "$xu" "$eu"
  # --- seed retire
  w="retw${i}zq"; t="$W/ret.$i"
  k=$(host "$R" gateway --seed "$(put_stmt ws-r "r$i" "the $w rule")" | jq -r .object_id)
  st=$(retire_stmt ws-r "$k" 1)
  cut_caller3 "$R" "$d" "$t.cut" "$H" gateway --seed "$st"
  e0=$(rows_with "$R" "$w")
  host "$R" gateway --seed "$st" > "$t.a1.out" 2> "$t.a1.err"; x1=$?; e1=$(rows_with "$R" "$w")
  host "$R" gateway --seed "$st" > "$t.a2.out" 2> "$t.a2.err"
  printf 'retire\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$d" "$(cat "$t.cut.st")" "$(one "$t.cut.out")" "$e0" "$(one "$t.a1.out")$(one "$t.a1.err")" "$x1" "$e1" "$(one "$t.a2.out")$(one "$t.a2.err")" "-" "-" "-"
  # --- erase-record
  w="eraw${i}zq"; t="$W/era.$i"
  k=$(host "$R" gateway --seed "$(put_stmt ws-e "e$i" "the $w rule")" | jq -r .object_id)
  cut_caller3 "$R" "$d" "$t.cut" "$H" workspace erase-record --workspace ws-e --key "$k" --operator me
  e0=$(rows_with "$R" "$w")
  host "$R" workspace erase-record --workspace ws-e --key "$k" --operator me > "$t.a1.out" 2> "$t.a1.err"; x1=$?; e1=$(rows_with "$R" "$w")
  host "$R" workspace erase-record --workspace ws-e --key "$k" --operator me > "$t.a2.out" 2> "$t.a2.err"
  host "$R" workspace erase-record --workspace ws-e --key "$k" --operator someone-else > "$t.u.out" 2> "$t.u.err"; xu=$?; eu=$(rows_with "$R" "$w")
  printf 'erase\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$d" "$(cat "$t.cut.st")" "$(one "$t.cut.out")" "$e0" "$(one "$t.a1.out")" "$x1" "$e1" "$(one "$t.a2.out")" "$(one "$t.u.out")" "$xu" "$eu"
  # --- delete-memory (a workspace of its own with three memories)
  w="delw${i}zq"; t="$W/del.$i"
  for j in 1 2 3; do host "$R" gateway --seed "$(put_stmt "ws-d$i" "d$j" "the $w rule $j")" > /dev/null; done
  cut_caller3 "$R" "$d" "$t.cut" "$H" workspace delete-memory --workspace "ws-d$i" --operator me
  e0=$(rows_with "$R" "$w")
  host "$R" workspace delete-memory --workspace "ws-d$i" --operator me > "$t.a1.out" 2> "$t.a1.err"; x1=$?; e1=$(rows_with "$R" "$w")
  host "$R" workspace delete-memory --workspace "ws-d$i" --operator me > "$t.a2.out" 2> "$t.a2.err"
  printf 'delete\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$d" "$(cat "$t.cut.st")" "$(one "$t.cut.out")" "$e0" "$(one "$t.a1.out")" "$x1" "$e1" "$(one "$t.a2.out")" "-" "-" "-"
done
