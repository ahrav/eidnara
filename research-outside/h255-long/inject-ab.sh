#!/bin/bash
# inject-ab.sh: twenty short turns on the long and on the short Pi session, with the project's memory delivered and without,
# nothing attached; the daemon's timing lines of each run are those behind the count that stands in inject-ab.marks.
S=/data/tsw/tmp/h255.7hgr0P
: > $S/inject-ab.marks
for root in a-pi-on-a u1; do
  for mode in on off; do
    L=$S/r/$root/d/.eidnara-coordination/eidnara.log
    echo "$root $mode $(grep -c 'eidnara-pass-timing' $L)" >> $S/inject-ab.marks
    extra=""; [ "$mode" = off ] && extra="export H255_NO_INJECT=1;"
    env -i bash -c ". /home/tsw/research/outside/rig/env.sh && export H255_NO_STRACE=1; $extra cd /data/tsw/checkout/packages/e2e-tests && exec timeout 300 bun /home/tsw/research/outside/rig/trace.ts $S/r/$root 20" > $S/inject-ab-$root-$mode.log 2>&1
  done
done
for root in a-pi-on-a u1; do echo "$root end $(grep -c 'eidnara-pass-timing' $S/r/$root/d/.eidnara-coordination/eidnara.log)" >> $S/inject-ab.marks; done
echo done >> $S/inject-ab.marks
