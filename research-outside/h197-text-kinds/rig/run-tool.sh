#!/bin/bash
# run-tool.sh pi|oc <project>: each rule written through the agent's `eidnara_memory` tool (action create), one call a rule.
. ~/research/outside/rig/drv.sh
H=$1; P=$2; pane=${H}M-$P
open $pane $H $S/p/$P
echo "$pane tool-writes first-tool-line=$(ntool)" | tee -a $S/shots/turns.log
for k in k01-de k02-ja k03-ar k04-emoji k05-long k05b-long-ja k06-code k07a-nfc k07b-nfd k08-path k09-ws k10a-case k10b-case; do
  f=$S/t/tool-$k.txt
  jq -j -c -n --rawfile t $S/kinds/rule-$k.txt '"H197MEMORY " + ({action:"create",category:"PROJECT_RULES",content:$t}|tojson)' > $f
  turn $pane $pane-$k $f tool
done
echo "$(date -u +%T) $pane tool writes done; last-tool-line=$(ntool)" | tee -a $S/shots/turns.log
