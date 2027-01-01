#!/usr/bin/env bash
# seat h515: the rows K: the operator's rename with the daemon ended (SIGKILL, by the pid of its own lifecycle record) a given number of
# milliseconds behind the act's start; the daemon started again; the same command sent until it answers; then a mapped Bind at the new folder.
# The daemon is one that this script started, on a data root of its own (kkill); the prototype's debug build of c1314c0698.
export ROOT=kkill BUILD=proto
. /data/tsw/tmp/h515.PBlvGe/env.sh
mkdir -p "$S/pk/a0/.git"
note "K the data root kkill, the prototype's debug build (sha256 $(sha256sum < $prog | cut -c1-16)...): a project of ten seeded memories at \$S/pk/a0; then 24 renames a(i-1) -> a(i), the daemon killed d ms behind each act's start"
fresh
M=$(map ws-alpha "$S/pk/a0"); : > "$S/keys-kill.txt"
for i in 1 2 3 4 5 6 7 8 9 10; do sput "$M" "a$i" "alpha rule $i: berth $i takes ships of forty metres" | jq -r '[.object_id,.revision]|join(" ")' >> "$S/keys-kill.txt"; done
answers kill-t0 "$(bm ws-alpha "$S/pk/a0")" "$S/keys-kill.txt"
i=0; same=0; first_named=0; first_failed=0
for d in 0 2 4 6 8 10 12 14 16 18 20 22 24 26 28 30 35 40 45 50 60 80 100 150; do
  i=$((i+1)); old="$S/pk/a$((i-1))"; new="$S/pk/a$i"; mv "$old" "$new"
  pid=$(jq -r .pid "$XDG_DATA_HOME/eidnara/run/host-lifecycle.json")
  ( host workspace rename --workspace ws-alpha --from "$old" --to "$new" --operator op1 > "$S/kill.out" 2>&1; echo $? > "$S/kill.rc" ) &
  act=$!
  sleep "$(printf '0.%03d' "$d")"; kill -9 "$pid" 2>/dev/null; wait "$act"
  rc1=$(cat "$S/kill.rc"); l1=$(tail -1 "$S/kill.out" | sed "s|$S|\$S|g; s|; data root.*||" | cut -c1-150)
  [ "$rc1" = 0 ] && first_named=$((first_named+1)) || first_failed=$((first_failed+1))
  st=$(host start --payload-dir "$S/$BUILD/build" < /dev/null 2>&1 | jq -c '[.ok,.state,.reason]' 2>/dev/null)
  tries=0; rc=1
  while [ "$rc" != 0 ] && [ "$tries" -lt 4 ]; do tries=$((tries+1)); host workspace rename --workspace ws-alpha --from "$old" --to "$new" --operator op1 > "$S/kill.out2" 2>&1; rc=$?; [ "$rc" != 0 ] && sleep 0.5; done
  l2=$(head -1 "$S/kill.out2" | sed "s|$S|\$S|g" | cut -c1-120)
  answers kill-$i "$(bm ws-alpha "$new")" "$S/keys-kill.txt" > /dev/null
  if cmp -s <(sed -n '2,$p' "$S/ans-kill-t0.txt") <(sed -n '2,$p' "$S/ans-kill-$i.txt"); then eq=equal; same=$((same+1)); else eq=DIFFER; fi
  names=$(sqlite3 -readonly "$(KDB)" "select count(*) from commit_log where producer='eidnara-daemon/kernel-names'")
  echo "  K$i d=${d}ms: the act behind the kill: exit $rc1, '$l1'; start $st; the same command again: exit $rc after $tries, $l2; the Bind at a$i: $eq; name commits in the log: $names" | tee -a $W
done
echo "  K: 24 renames; the first send answered named $first_named times and failed $first_failed times; behind the repeat the Bind at the new folder was equal to T0 in $same of 24; name commits: $names" | tee -a $W
down
