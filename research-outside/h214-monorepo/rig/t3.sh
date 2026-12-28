#!/bin/bash
# Task 3: memory off for the package `reports` alone, by the package's own settings file, as the README's Configuration reads.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t3-memory-off-in-reports.txt; : > $out
stamp "rig: the person edits packages/reports/.eidnara/eidnara.jsonc to { \"memory\": { \"enabled\": false } }"
printf '{\n  // reports: memory is off in this package\n  "memory": { "enabled": false }\n}\n' > $W/packages/reports/.eidnara/eidnara.jsonc
shl t3-doctor-reports-pi "cd ~/work/orchard/packages/reports && eidnara doctor --harness pi"
shl t3-doctor-reports-oc "cd ~/work/orchard/packages/reports && eidnara doctor --harness opencode"
popen pp $W/packages/reports
say pp t3-pi-reports-off-chk "What do you know about the conventions of this place."
echo "pi reports seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
say pp t3-pi-reports-off-p13 "Tables in this package carry their units in the header row."
cmd pp t3-pi-reports-off-status "/eidnara-status" 5
tm send-keys -t pp Escape; sleep 1
pclose pp
popen pm $W/packages/reports/templates/monthly
say pm t3-pi-monthly-off-p14 "Footers in this folder name the month in words."
echo "pi monthly seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
pclose pm
oopen op $W/packages/reports
say op t3-oc-reports-off-chk "What do you know about the conventions of this place."
echo "opencode reports seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
say op t3-oc-reports-off-o13 "Legends in this package stand below the chart and never beside it."
say op t3-oc-reports-off-search "Search your memory for: ledger"
sleep 4; echo "opencode reports search ledger:" >> $out; tail -1 $R/proxy/tool-results.jsonl | jq -r '.results[0].toolResult.content[0].text // .' | grep -v '^{' >> $out
ocmd op t3-oc-reports-off-status "/eidnara-status" 5
tm send-keys -t op Escape; sleep 1
ocmd op t3-oc-reports-off-list "/eidnara-memory-mark list" 5
tm send-keys -t op Escape; sleep 1
sleep 4
oclose op
oopen om $W/packages/reports/templates/monthly
say om t3-oc-monthly-off-o14 "Headers in this folder name the quarter in digits."
echo "opencode monthly seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
sleep 5
oclose om
sleep 5
# what a later session is given
popen pk $W/packages/api-client
say pk t3-pi-apiclient-after "What do you know about the conventions of this place."
echo "pi api-client afterwards seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
pclose pk
oopen ok $W/packages/reports
say ok t3-oc-reports-after "What do you know about the conventions of this place."
echo "opencode reports afterwards seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
sleep 3; oclose ok
oopen ok $W/packages/reports/templates/monthly
say ok t3-oc-monthly-after "What do you know about the conventions of this place."
echo "opencode monthly afterwards seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
sleep 3; oclose ok
cat $out
echo "t3 done $(date -u +%T)"
