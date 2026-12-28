#!/bin/bash
# Task 6, OpenCode: find the moved package's rules again by the README's "Moved and copied checkouts":
# "open the old folder in a session, find it with /eidnara-memory-mark list ... and state it again in the new folder".
# The old folder is gone (git mv), so the person makes it again.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t6-oc-find-again.txt; : > $out
stamp "t6b begins"
shl t6-oc-mkdir-old "mkdir -p ~/work/orchard/packages/billing && ls ~/work/orchard/packages"
oopen ok $W/packages/billing
ocmd ok t6-oc-oldpath-list "/eidnara-memory-mark list" 5
tm send-keys -t ok Escape; sleep 1
oclose ok
oopen ok $W/services/billing
say ok t6-oc-newpath-restate-o6 "A docket in this package is the queue of invoices that wait for a tax check."
say ok t6-oc-newpath-restate-o12 "Refunds in this package are booked as their own movement and never as a negative invoice."
sleep 5
oclose ok
shl t6-oc-rmdir-old "rmdir ~/work/orchard/packages/billing && ls ~/work/orchard/packages"
sleep 3
oopen ok $W/services/billing
say ok t6-oc-newpath-check "What do you know about the conventions of this place."
echo "opencode services/billing after restating seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
sleep 3; oclose ok
stamp "t6b ends"
cat $out
echo "t6b done $(date -u +%T)"
