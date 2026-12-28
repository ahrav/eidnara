#!/bin/bash
# Task 7, OpenCode: take the rules of the split-out package along, by the README's "open the old folder ... state it again in the new folder".
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t7-oc-split.txt; : > $out
N=$H/work/web-ui
oopen ok $N
say ok t7-oc-newrepo-first "What do you know about the conventions of this place."
echo "opencode new repository, first session seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
sleep 3; oclose ok
stamp "t7 oc: list at the old folders begins"
oopen ok $W/packages/web-ui
ocmd ok t7-oc-old-webui-list "/eidnara-memory-mark list" 5
tm send-keys -t ok Escape; sleep 1; oclose ok
oopen ok $W/packages/web-ui/src/components
ocmd ok t7-oc-old-components-list "/eidnara-memory-mark list" 5
tm send-keys -t ok Escape; sleep 1; oclose ok
stamp "t7 oc: list at the old folders ends; restating begins"
oopen ok $N
say ok t7-oc-newrepo-restate-1 "In this package the stories now live beside the component in a file ending in stories.tsx."
say ok t7-oc-newrepo-restate-2 "A docket in this package is the drawer that shows a visitor's saved filters."
sleep 5; oclose ok
oopen ok $N/src/components
say ok t7-oc-newrepo-components-restate "Widgets in this folder read their spacing from the scale file and never from pixels."
sleep 5; oclose ok
stamp "t7 oc: restating ends"
sleep 3
oopen ok $N
say ok t7-oc-newrepo-check "What do you know about the conventions of this place."
echo "opencode new repository root after restating seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
sleep 3; oclose ok
oopen ok $N/src/components
say ok t7-oc-newrepo-components-check "What do you know about the conventions of this place."
echo "opencode new repository src/components after restating seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
sleep 3; oclose ok
popen pk $N/src/components
say pk t7-pi-newrepo-components-check "What do you know about the conventions of this place."
echo "pi new repository src/components afterwards seq=$LASTSEQ holds: [$(held $LASTSEQ)]" >> $out
pclose pk
cat $out
echo "t7oc done $(date -u +%T)"
