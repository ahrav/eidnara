#!/bin/bash
# h415 rig: one case. A clean data root, the person's file, the doctor, one scripted day, the status, the scan.
# usage: case.sh p|o NAME 'TOP' 'MEM' [WAITMS] [keep]
#   markers: zq<U><NAME>b the shell's output, zq<U><NAME>f a failing shell command's output, zq<U><NAME>r a file read
# env: H415_STEPS=<file> another steps template; H415_FILLER=<n> lines before the wrapup (default 24)
S=/data/tsw/tmp/h441.9R0oCF
export PATH=/opt/node/line-24/bin:$PATH
U=$1; N=$2; TOP=$3; MEM=$4; WAIT=${5:-20000}; KEEP=$6
case "$U" in p) ENV=$S/penv.sh; K=pi; DRV="bun $S/rig/pi-drive.ts";; q) ENV=$S/qenv.sh; K=pi; DRV="bun $S/rig/pi-drive-q.ts";; o) ENV=$S/oenv.sh; K=opencode; DRV="bun h415/oc-drive.ts";; r) ENV=$S/renv.sh; K=opencode; DRV="bun h415/oc-drive-r.ts";; s) ENV=$S/senv.sh; K=pi; DRV="bun $S/rig/pi-drive-s.ts";; u) ENV=$S/uenv.sh; K=pi; DRV="bun $S/rig/pi-drive-u.ts";; w) ENV=$S/wenv.sh; K=pi; DRV="bun $S/rig/pi-drive-w.ts";; y) ENV=$S/yenv.sh; K=pi; DRV="bun $S/rig/pi-drive-y.ts"; PEERLOG=$S/rig2/peer.jsonl;; t) ENV=$S/tenv.sh; K=opencode; DRV="bun h415/oc-drive-t.ts";; v) ENV=$S/venv.sh; K=opencode; DRV="bun h415/oc-drive-v.ts";; x) ENV=$S/xenv.sh; K=opencode; DRV="bun h415/oc-drive-x.ts"; PEERLOG=$S/rig2/peer.jsonl;; z) ENV=$S/zenv.sh; K=opencode; DRV="bun h415/oc-drive-z.ts"; PEERLOG=$S/rig2/peer.jsonl;; esac; HARNESS=$K; export PEERLOG
B="zq${U}${N}b"; F="zq${U}${N}f"; R="zq${U}${N}r"
RB=$(echo -n "$B" | rev); RF=$(echo -n "$F" | rev)
# 1. a clean data root
(cd $S/$U/w && $ENV eidnara daemon stop > $S/run/$U$N.stop0 2>&1)
rm -rf $S/$U/d $S/$U/t $S/$U/k; mkdir -p $S/$U/d $S/$U/t $S/$U/k $S/$U/w/pf
[ "$K" = pi ] && rm -rf $S/$U/h/.pi/agent/sessions
echo "note: $R ${H415_NOTE:-end}" > $S/$U/w/pf/$N.txt
# 2. the person's file
$S/rig/userfile2.sh $U "$TOP" "$MEM"
cp $S/$U/c/eidnara/eidnara.jsonc $S/run/$U$N.userfile
# 3. the doctor, before the first start
(cd $S/$U/w && $ENV eidnara doctor --harness $HARNESS > $S/run/$U$N.doctor0 2>&1)
# 4. the day
FILL=""
for i in $(seq 1 ${H415_FILLER:-24}); do FILL="$FILL  {\"say\": \"Line $i of the day, about nothing in particular.\"},
"; done
if [ -n "$H415_STEPS" ]; then
  sed -e "s|@RB@|$RB|g; s|@RF@|$RF|g; s|@RR@|$(echo -n "$R" | rev)|g; s|@B@|$B|g; s|@F@|$F|g; s|@R@|$R|g; s|@N@|$N|g; s|@S@|$S|g; s|@U@|$U|g; s|@WAIT@|$WAIT|g" $H415_STEPS | awk -v fill="$FILL" '{ if ($0 ~ /@FILL@/) printf "%s", fill; else print }' > $S/run/$U$N.json
elif [ "$K" = pi ]; then
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning. The build listens on port 4242."},
  {"wait": 8000},
  {"say": "Now the shell. ECHO-RESULT\nCALL bash {\"command\": \"printf %s $RB | rev\"}"},
  {"say": "Now a command that fails.\nCALL bash {\"command\": \"printf %s $RF | rev; exit 3\"}"},
  {"say": "Now the file.\nCALL read {\"path\": \"pf/$N.txt\"}"},
$FILL  {"answers": ["yes"]},
  {"cmd": "/eidnara-wrapup", "settle": 15000},
  {"say": "A line behind the wrapup."},
  {"cmd": "/eidnara-status"},
  {"newsession": true},
  {"say": "Good afternoon, a second session."},
  {"cmd": "/eidnara-status"},
  {"wait": $WAIT}
]
JSON
else
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning. The build listens on port 4242."},
  {"wait": 8000},
  {"say": "Now the shell. ECHO-RESULT\nCALL bash {\"command\": \"printf %s $RB | rev\", \"description\": \"print\"}"},
  {"say": "Now a command that fails.\nCALL bash {\"command\": \"printf %s $RF | rev; exit 3\", \"description\": \"fail\"}"},
  {"say": "Now the file.\nCALL read {\"filePath\": \"$S/$U/w/pf/$N.txt\"}"},
$FILL  {"cmd": "eidnara-wrapup", "settle": 15000},
  {"say": "A line behind the wrapup."},
  {"cmd": "eidnara-status"},
  {"newsession": true},
  {"say": "Good afternoon, a second session."},
  {"cmd": "eidnara-status"},
  {"wait": $WAIT}
]
JSON
fi
(cd $S/src/packages/e2e-tests && timeout 900 $DRV $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1)
# 5. what the surfaces say afterwards
(cd $S/$U/w && $ENV eidnara doctor --harness $HARNESS > $S/run/$U$N.doctor1 2>&1)
(cd $S/$U/w && $ENV eidnara daemon status > $S/run/$U$N.dstatus 2>&1)
cp $S/$U/d/.eidnara-coordination/eidnara.log $S/run/$U$N.dlog 2>/dev/null
find $S/$U/t -name 'eidnara.log' -exec cp {} $S/run/$U$N.plog \; 2>/dev/null
# 6. the scan
{
echo "== case $U$N at $(date -u +%H:%M:%S) UTC; the person's file:"
grep -v '^\s*$' $S/run/$U$N.userfile | sed 's/^/   /'
echo "== what the session said (notices, errors):"
grep -a "notify\|TOAST\|ERROR\|STDERR\|TIMEOUT\|OC-SERVE\|PI-EXIT\|OC-EXIT" $S/run/$U$N.out | grep -v "server is unsecured\|server listening\|was answered, but its text could not be shown\|code=0 signal=null\|signal=SIGTERM\|Eidnara Status" | cut -c1-900
echo "== lines of the session that hold 'transient', 'retention', 'source', 'review' (first 12):"
grep -a -i -n "transient\|retention\|source.capture\|source_capture\|reviewer" $S/run/$U$N.out | cut -c1-500 | head -12
echo "== tool calls run: $(grep -a -c 'PI-TOOL\|OC-TOOL' $S/run/$U$N.out)"
echo "== the doctor before the start / behind the day: lines with transient|retention|source_capture|reviewer|WARN|FAIL|Summary"
grep -a -i "transient\|retention\|source_capture\|source capture\|reviewer\|WARN\|FAIL\|Summary" $S/run/$U$N.doctor0 | cut -c1-400 | sed 's/^/   0: /'
grep -a -i "transient\|retention\|source_capture\|source capture\|reviewer\|WARN\|FAIL\|Summary" $S/run/$U$N.doctor1 | cut -c1-400 | sed 's/^/   1: /'
echo "== daemon status: lines with transient|source|review|retention"
grep -a -i "transient\|source\|review\|retention" $S/run/$U$N.dstatus | cut -c1-300 | sed 's/^/   /'
echo "== the daemon's log: lines with transient|retention|source_capture|reviewer|warning (first 12)"
grep -a -i "transient\|retention\|source_capture\|source capture\|memory_reviewer\|warning" $S/run/$U$N.dlog 2>/dev/null | cut -c1-400 | head -12 | sed 's/^/   /'
$S/rig/scan2.sh $U "$B" "$F" "$R"
} > $S/run/$U$N.scan 2>&1
du -sh $S/$U/d 2>/dev/null | cut -f1 > $S/run/$U$N.size
# 7. stop, and clear unless kept
if [ "$KEEP" != keep ]; then
  (cd $S/$U/w && $ENV eidnara daemon stop > $S/run/$U$N.stop1 2>&1)
fi
cat $S/run/$U$N.scan
