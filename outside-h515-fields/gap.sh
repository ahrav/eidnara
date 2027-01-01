#!/usr/bin/env bash
# seat h515: the rows G: how wide is the gap between the act's look for bound routes and its commit. A chain of renames of one project
# (data root kkill, the prototype's debug build of c1314c0698); behind each act's start, after a random delay of 0 to 44 ms, a gateway
# binds at the new folder and stays; behind the act's end it sends one Find. Three ends: the act refused (the binding stood at its look),
# the binding served the project (it was bound behind the name), or the act done and the binding served nothing (it slipped into the gap).
export ROOT=kkill BUILD=proto
. /data/tsw/tmp/h515.PBlvGe/env.sh
n=${1:-120}; start=${2:-24}
up > /dev/null
refused=0; served=0; slipped=0; other=0; i=$start
note "G $n renames a(i-1) -> a(i) from a$start on, a gateway binding at the new folder 0 to 44 ms behind each act's start"
for t in $(seq 1 "$n"); do
  i=$((i+1)); old="$S/pk/a$((i-1))"; new="$S/pk/a$i"; mv "$old" "$new"
  d=$((RANDOM % 45))
  ( host workspace rename --workspace ws-alpha --from "$old" --to "$new" --operator op1 > "$S/gap.out" 2>&1; echo $? > "$S/gap.rc" ) &
  act=$!
  sleep "$(printf '0.%03d' "$d")"
  coproc GW { "$prog" gateway 2>/dev/null; }
  printf '%s\n' "$(jq -c -n --argjson b "$(bm ws-alpha "$new")" '{bind: ({request_id:"b-1"} + $b)}')" >&"${GW[1]}"
  IFS= read -r -t 30 bound <&"${GW[0]}"; h=$(jq -r '.handle // empty' <<<"$bound")
  wait "$act"; rc=$(cat "$S/gap.rc")
  printf '%s\n' "$(jq -c -n --arg h "$h" '{find:{request_id:"f-1",handle:$h,query:"rule",sources:["memory"],limit:32,deadline_ms:5000}}')" >&"${GW[1]}"
  IFS= read -r -t 30 found <&"${GW[0]}"; results=$(jq -r '.results | length' <<<"$found" 2>/dev/null)
  exec {GW[1]}>&-; wait "$GW_PID" 2>/dev/null
  line=$(tail -1 "$S/gap.out" | sed "s|$S|\$S|g; s|; data root.*||" | cut -c1-110)
  if [ "$rc" != 0 ] && grep -q 'sessions or gateways are open' "$S/gap.out"; then end=refused; refused=$((refused+1))
  elif [ "$rc" = 0 ] && [ "$results" = 10 ]; then end=served; served=$((served+1))
  elif [ "$rc" = 0 ] && [ "$results" = 0 ]; then end=SLIPPED; slipped=$((slipped+1))
  else end="other (exit $rc, results $results: $line)"; other=$((other+1)); fi
  echo "  G$t d=${d}ms: $end" >> $W
  if [ "$rc" != 0 ]; then host workspace rename --workspace ws-alpha --from "$old" --to "$new" --operator op1 > "$S/gap.out2" 2>&1 || { echo "  G$t: the act behind the binding's end failed too: $(tail -1 "$S/gap.out2" | cut -c1-160)" | tee -a $W; break; }; fi
done
echo "  G: $t tries: the act refused $refused, the binding served the project $served, the binding slipped into the gap $slipped, other $other" | tee -a $W
answers gap-end "$(bm ws-alpha "$new")" "$S/keys-kill.txt"; cmpa kill-t0 gap-end
down > /dev/null
