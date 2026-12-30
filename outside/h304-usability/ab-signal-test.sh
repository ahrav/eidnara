#!/bin/bash
# ab-signal-test.sh <name>: the standing comparison of the default branch, one arm with Eidnara, is sent SIGTERM (its
# command alone) while the arm lives a session; what is left of its process group is listed.
S=$(cat /home/tsw/research/outside/scratch-path.txt)
name="$1"
export PATH=/opt/node/line-24/bin:$PATH
cd "$S/eidnara/packages/e2e-tests" || exit 9
rm -rf "$S/runs/$name"
echo "the checkout stands at $(git -C $S/eidnara rev-parse --short HEAD)"
(H304_HANDLER="$2" H304_CHECKOUT=$S/eidnara setsid env --default-signal=INT,TERM,QUIT bash -c "bun $S/mine/ab-with-scripted-model.ts --tier s --seed 21 --arms oc-on --out $S/runs/$name --pace-ms 0 --sandbox off > $S/$name.log 2>&1; echo \"status \$?\" >> $S/$name.log" & sleep 1)
for i in $(seq 1 120); do if ps -eo args | grep -v grep | grep -q "opencode.exe serve"; then break; fi; sleep 1; done
sleep 4
P=$(ps -eo pid,args | grep -v grep | grep "bun $S/mine/ab-with-scripted-model.ts" | grep "runs/$name" | grep -v 'bash -c' | awk '{print $1}' | head -1)
G=$(ps -o pgid= -p "$P" | tr -d ' ')
echo "--- before the signal, processes of the group $G:"
ps -eo pid,ppid,pgid,args | awk -v g="$G" '$3==g' | cut -c1-140
echo "--- the command's last line: $(tail -1 $S/$name.log | cut -c1-120)"
kill -TERM "$P"; echo "SIGTERM to the command alone ($P) at $(date -u +%T)"
sleep 20
echo "--- 20 s later, processes of the group:"
ps -eo pid,ppid,pgid,etimes,args | awk -v g="$G" '$3==g' | cut -c1-150
echo "--- the command's last lines:"
tail -2 "$S/$name.log" | cut -c1-200
left=$(ps -eo pid,pgid | awk -v g="$G" '$2==g {print $1}')
[ -n "$left" ] && kill -TERM -"$G" 2>/dev/null && sleep 6 && kill -KILL -"$G" 2>/dev/null
sleep 1
echo "--- after the seat's own kill of the group: $(ps -eo pid,pgid | awk -v g="$G" '$2==g' | wc -l) left"
rm -rf "$S/runs/$name"
