#!/bin/bash
# Task 8 (and the one road the Pi warning names for task 3): memory.enabled false in the root's settings file.
# What do sessions below the root get, and what does the nested repository packages/vendor-kit get of the outer one.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t8-root-off-and-nested.txt; : > $out
cp $W/.eidnara/eidnara.jsonc $S/root-settings.keep
stamp "rig: the person adds \"memory\": { \"enabled\": false } to the root's .eidnara/eidnara.jsonc"
printf '{\n  // orchard: the root settings of Eidnara\n  "terse_text_compression": { "enabled": false },\n  "memory": { "enabled": false }\n}\n' > $W/.eidnara/eidnara.jsonc
popen pk $W/packages/ingest
say pk t8-pi-ingest-rootoff "What do you know about the conventions of this place."
echo "root off: pi packages/ingest seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
say pk t8-pi-ingest-rootoff-p17 "Loaders in this package close their files before they return."
cmd pk t8-pi-ingest-rootoff-status "/eidnara-status" 5
tm send-keys -t pk Escape; sleep 1
pclose pk
popen pk $W/packages/vendor-kit
say pk t8-pi-vendorkit-rootoff "What do you know about the conventions of this place."
echo "root off: pi packages/vendor-kit (nested repository) seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
pclose pk
oopen ok $W/packages/ingest
say ok t8-oc-ingest-rootoff "What do you know about the conventions of this place."
echo "root off: opencode packages/ingest seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
say ok t8-oc-ingest-rootoff-o17 "Sinks in this package write one file per day."
ocmd ok t8-oc-ingest-rootoff-status "/eidnara-status" 5
tm send-keys -t ok Escape; sleep 1
sleep 3; oclose ok
oopen ok $W/packages/vendor-kit
say ok t8-oc-vendorkit-rootoff "What do you know about the conventions of this place."
echo "root off: opencode packages/vendor-kit (nested repository) seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
say ok t8-oc-vendorkit-rootoff-search "Search your memory for: ledger"
sleep 4; echo "root off: opencode packages/vendor-kit search ledger:" >> $out; tail -1 $R/proxy/tool-results.jsonl | jq -r '.results[0].toolResult.content[0].text // .' | grep -v '^{' >> $out
sleep 2; oclose ok
stamp "rig: the person takes the line out of the root's file again"
cp $S/root-settings.keep $W/.eidnara/eidnara.jsonc
sleep 2
popen pk $W/packages/ingest
say pk t8-pi-ingest-rooton "What do you know about the conventions of this place."
echo "root on again: pi packages/ingest seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
pclose pk
oopen ok $W/packages/ingest
say ok t8-oc-ingest-rooton "What do you know about the conventions of this place."
echo "root on again: opencode packages/ingest seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
sleep 3; oclose ok
cat $out
echo "t8 done $(date -u +%T)"
