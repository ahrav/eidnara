#!/bin/bash
# h464 rig: what stands behind a case: the doctor, the daemon's status, the logs, the scan of each road's word,
# the rows and the requests of Eidnara's own models that hold one, and a copy of the store. usage: after.sh p|o NAME ROAD...
S=/data/tsw/tmp/h464.uaNOgB
export PATH=/opt/node/line-24/bin:$PATH
U=$1; N=$2; shift 2; ROADS="$*"
case "$U" in p) ENV=$S/penv.sh; K=pi;; o) ENV=$S/oenv.sh; K=opencode;; esac
W=$S/$U/w
(cd $W && $ENV eidnara doctor --harness $K > $S/run/$U$N.doctor1 2>&1)
(cd $W && $ENV eidnara daemon status > $S/run/$U$N.dstatus 2>&1)
cp $S/$U/d/.eidnara-coordination/eidnara.log $S/run/$U$N.dlog 2>/dev/null
find $S/$U/t -name 'eidnara.log' -exec cp {} $S/run/$U$N.plog \; 2>/dev/null
{
echo "== case $U$N at $(date -u +%H:%M:%S) UTC; the person's file:"
grep -v '^\s*$' $S/run/$U$N.userfile | sed 's/^/   /'
echo "== what the session said (notices, errors):"
grep -a "notify\|TOAST\|ERROR\|STDERR\|TIMEOUT\|OC-SERVE\|PI-EXIT\|OC-EXIT" $S/run/$U$N.out | grep -v "server is unsecured\|server listening\|was answered, but its text could not be shown\|code=0 signal=null\|signal=SIGTERM\|Eidnara Status" | cut -c1-900
echo "== lines of the session that hold 'transient', 'retention', 'withheld', 'not kept', 'unsupported' (first 20):"
grep -a -i -n "transient\|retention\|withheld\|not kept\|unsupported" $S/run/$U$N.out | cut -c1-500 | head -20
echo "== tool calls run: $(grep -a -c 'PI-TOOL\|OC-TOOL' $S/run/$U$N.out)"
echo "== the doctor before the start / behind the day: lines with transient|retention|WARN|FAIL|Summary"
grep -a -i "transient\|retention\|WARN\|FAIL\|Summary" $S/run/$U$N.doctor0 | cut -c1-400 | sed 's/^/   0: /'
grep -a -i "transient\|retention\|WARN\|FAIL\|Summary" $S/run/$U$N.doctor1 | cut -c1-400 | sed 's/^/   1: /'
echo "== daemon status: lines with transient|retention"
grep -a -i "transient\|retention" $S/run/$U$N.dstatus | cut -c1-300 | sed 's/^/   /'
echo "== the daemon's log: lines with transient|retention|withheld|warning (first 12)"
grep -a -i "transient\|retention\|withheld\|warning" $S/run/$U$N.dlog 2>/dev/null | cut -c1-400 | head -12 | sed 's/^/   /'
for r in $ROADS; do $S/rig/scan.sh $U "zq${U}${N}$r"; done
} > $S/run/$U$N.scan 2>&1
# the rows that hold a word, with the start of each, and what Eidnara's own models were shown around it
: > $S/run/$U$N.rows; : > $S/run/$U$N.shown
for r in $ROADS; do
  T="zq${U}${N}$r"
  if grep -rlaqF -- "$T" $S/$U/d/eidnara 2>/dev/null; then
    { echo "### $T"; (cd $S/rig && bun $S/rig/rows.ts $S/$U/d/eidnara "$T" show 2>&1); } >> $S/run/$U$N.rows
  fi
  { echo "### $T"; (cd $S/rig && bun $S/rig/reqshow.ts $S/rig/peer.jsonl "$T" 600 2>&1 | cut -c1-2400); } >> $S/run/$U$N.shown
done
du -sh $S/$U/d 2>/dev/null | cut -f1 > $S/run/$U$N.size
(cd $W && $ENV eidnara daemon stop > $S/run/$U$N.stop1 2>&1)
# a copy of the store, closed, and of the harness's own record of the session
mkdir -p $S/run/$U$N.store && cp $S/$U/d/eidnara/context/store.db* $S/run/$U$N.store/ 2>/dev/null
echo "$(date -u +%H:%M:%S) $U$N done" >> $S/run/batch.log
