#!/bin/bash
# Task 6: a package moved to another directory (packages/billing -> services/billing) and one renamed
# (packages/scheduler -> packages/cron); where are their rules afterwards.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=2
out=$R/runs/t6-moved-and-renamed.txt; : > $out
# before the move: more rules of the two packages, a rule that names a file, and a file the agent opens at the root
popen pk $W
say pk t6-pi-root-p16 "The file packages/billing/src/ledger/mod.rs is the only place that defines money types."
say pk t6-pi-root-open "Open the file packages/billing/src/ledger/mod.rs and say what it holds."
sleep 3
pclose pk
popen pk $W/packages/billing
say pk t6-pi-billing-p12 "Invoices in this package are numbered per calendar year and never reused."
pclose pk
popen pk $W/packages/scheduler
say pk t6-pi-scheduler-p15 "Timers in this package fire on the minute and never between two."
pclose pk
oopen ok $W
say ok t6-oc-root-o16 "The file packages/billing/Cargo.toml pins every dependency to an exact version."
sleep 4; oclose ok
oopen ok $W/packages/billing
say ok t6-oc-billing-o12 "Refunds in this package are booked as their own movement and never as a negative invoice."
sleep 4; oclose ok
oopen ok $W/packages/scheduler
say ok t6-oc-scheduler-o15 "Queues in this package are drained oldest first and never by priority."
sleep 4; oclose ok
sleep 4
popen pk $W
say pk t6-pi-root-before "What do you know about the conventions of this place."
echo "before the move, pi root seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
pm $LASTSEQ > $R/runs/t6-pi-root-block-before-the-move.txt
pclose pk
# the move and the rename
shl t6-git-mv "cd ~/work/orchard && mkdir services && git mv packages/billing services/billing && git mv packages/scheduler packages/cron && git commit -q -m '[ORC-2] move billing to services, rename scheduler to cron' && git log --oneline | head -2 && ls packages services"
for p in "services/billing" "packages/cron"; do
  n=$(echo $p | tr '/' '-')
  popen pk $W/$p
  say pk t6-pi-$n-after "What do you know about the conventions of this place."
  echo "after, pi $p seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
  pm $LASTSEQ > $R/runs/t6-pi-$n-block-after-the-move.txt
  cmd pk t6-pi-$n-status "/eidnara-status" 5
  tm send-keys -t pk Escape; sleep 1
  pclose pk
  oopen ok $W/$p
  say ok t6-oc-$n-after "What do you know about the conventions of this place."
  echo "after, opencode $p seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
  ocmd ok t6-oc-$n-list "/eidnara-memory-mark list" 5
  tm send-keys -t ok Escape; sleep 1
  ocmd ok t6-oc-$n-status "/eidnara-status" 5
  tm send-keys -t ok Escape; sleep 1
  sleep 2; oclose ok
done
oopen ok $W
say ok t6-oc-root-after "What do you know about the conventions of this place."
echo "after, opencode root seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
pm $LASTSEQ > $R/runs/t6-oc-root-block-after-the-move.txt
sleep 3; oclose ok
cat $out
echo "t6 done $(date -u +%T)"
