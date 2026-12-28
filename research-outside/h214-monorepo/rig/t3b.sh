#!/bin/bash
# Task 3, three more cells: (a) Pi with a user file of its own for the package that turns memory off
# (XDG_CONFIG_HOME); (b) OpenCode in the package whose own file says memory.enabled false: can the agent still write
# a memory with eidnara_memory; (c) `opencode packages/web-ui` typed at the root: which directory is the session's.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t3-more-cells.txt; : > $out
mkdir -p $H/.config-reports/eidnara
jq '. + {memory: (.memory + {enabled: false})}' $H/.config/eidnara/eidnara.jsonc > $H/.config-reports/eidnara/eidnara.jsonc
stamp "rig: a user file of its own for the package reports, ~/.config-reports/eidnara/eidnara.jsonc, the person's own plus memory.enabled false; the package's .eidnara file still says memory.enabled false"
tm new-session -d -s pk -x 160 -y 50 -c $W/packages/reports; sleep 0.3
stamp "pk opened: (in work/orchard/packages/reports) XDG_CONFIG_HOME=~/.config-reports pi --model $MODEL"
tm send-keys -t pk "XDG_CONFIG_HOME=$H/.config-reports pi --model $MODEL" Enter; sleep 8
say pk t3-pi-reports-ownfile-chk "What do you know about the conventions of this place."
echo "(a) pi packages/reports under a user file with memory.enabled false, seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
say pk t3-pi-reports-ownfile-p21 "Exports in this package are written as CSV with a header row."
cmd pk t3-pi-reports-ownfile-status "/eidnara-status" 5
tm send-keys -t pk Escape; sleep 1
pclose pk
sleep 5
popen pk $W/packages/api-client
say pk t3-pi-apiclient-after-ownfile "What do you know about the conventions of this place."
echo "(a) afterwards pi packages/api-client (the person's own file) seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
pclose pk
oopen ok $W/packages/reports
say ok t3-oc-reports-off-remember "Remember that the reports package keeps its fonts in assets/fonts."
sleep 4; echo "(b) opencode packages/reports (package file: memory.enabled false), the agent's eidnara_memory create answered:" >> $out
tail -1 $R/proxy/tool-results.jsonl | jq -r '.results[0].toolResult.content[0].text // .' >> $out
sleep 2; oclose ok
oopen ok $W/packages/ingest
say ok t3-oc-ingest-search-fonts "Search your memory for: fonts"
sleep 4; echo "(b) afterwards, opencode packages/ingest, search fonts:" >> $out
tail -1 $R/proxy/tool-results.jsonl | jq -r '.results[0].toolResult.content[0].text // .' | grep -v '^{' | tail -4 >> $out
sleep 2; oclose ok
tm new-session -d -s ok -x 160 -y 50 -c $W; sleep 0.3
stamp "ok opened: (in work/orchard) opencode packages/web-ui"
tm send-keys -t ok "opencode packages/web-ui" Enter; sleep 10
say ok t2-oc-root-with-path-arg "What do you know about the conventions of this place."
echo "(c) opencode packages/web-ui typed at the root, seq=$LASTSEQ holds: [$(held $LASTSEQ)]; sidebar:" >> $out
shot ok | grep -A2 'Memories ' | cut -c100-170 >> $out
sleep 2; oclose ok
cat $out
echo "t3b done $(date -u +%T)"
