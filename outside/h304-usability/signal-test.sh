#!/bin/bash
# signal-test.sh <name> <TERM-alone|INT-group> [handler]: a trial of none,eidnara is stopped in its first arm with Eidnara.
S=$(cat /home/tsw/research/outside/scratch-path.txt)
name="$1"; how="$2"; handler="$3"
export PATH=/opt/node/line-24/bin:$PATH
cd "$S/eidnara/packages/e2e-tests" || exit 9
rm -rf "$S/runs/$name"
(H304_HANDLER="$handler" H304_CHECKOUT=$S/eidnara H304_TRUTH=$S/mine/truth.json setsid env --default-signal=INT,TERM,QUIT bash -c "bun $S/mine/compare-with-scripted-model.ts --harnesses harnesses/opencode.json --workflow $S/mine/workflow.json --inputs $S/mine/inputs.json --labels $S/mine/labels.json --means none,eidnara --out $S/runs/$name > $S/$name.log 2>&1; echo \"status \$?\" >> $S/$name.log" & sleep 1)
for i in $(seq 1 90); do if ps -eo args | grep -v grep | grep -q "direct_host_fixture --state-root $S/runs/$name"; then break; fi; sleep 2; done
sleep 6
P=$(ps -eo pid,args | grep -v grep | grep "bun $S/mine/compare-with-scripted-model.ts" | grep "runs/$name" | grep -v 'bash -c' | awk '{print $1}' | head -1)
G=$(ps -o pgid= -p "$P" | tr -d ' ')
echo "the command is $P in the group $G; of the run stand: $(ps -eo pgid,args | grep -v grep | awk -v g="$G" '$1==g' | wc -l) processes"
if [ "$how" = TERM-alone ]; then kill -TERM "$P"; echo "SIGTERM to the command alone at $(date -u +%T)"; else kill -INT -"$G"; echo "SIGINT to the group at $(date -u +%T)"; fi
sleep 12
echo "--- 12 s later, processes of the group:"
ps -eo pid,ppid,pgid,etimes,args | grep -v grep | awk -v g="$G" '$3==g' | cut -c1-150
echo "--- the command's last lines:"
tail -2 "$S/$name.log" | cut -c1-300
left=$(ps -eo pid,pgid | awk -v g="$G" '$2==g {print $1}')
[ -n "$left" ] && kill -TERM -"$G" 2>/dev/null && sleep 6 && kill -KILL -"$G" 2>/dev/null
rm -rf "$S/runs/$name"
