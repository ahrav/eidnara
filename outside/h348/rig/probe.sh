#!/bin/bash
# h348 rig: one harness start, two tool calls (the shell, a file read), the status, then the scan.
# usage: probe.sh p|o NAME   (markers zq<u><NAME>b for the shell, zq<u><NAME>r for the read)
# env: H348_EXTRA="VAR=VALUE ..." is put into the harness's environment; H348_SESSION goes on with a session.
S=/data/tsw/tmp/h348.aQ8yDF
export PATH=/opt/node/line-24/bin:$PATH
U=$1; N=$2
B="zq${U}${N}b"; R="zq${U}${N}r"
RB=$(echo -n "$B" | rev)
mkdir -p $S/$U/w/pf; echo "note: $R end" > $S/$U/w/pf/$N.txt
if [ "$U" = p ]; then
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning."},
  {"say": "Now the shell.\nCALL bash {\"command\": \"printf %s $RB | rev\"}"},
  {"say": "Now the file.\nCALL read {\"path\": \"pf/$N.txt\"}"},
  {"cmd": "/eidnara-status"},
  {"wait": 2000}
]
JSON
  cd $S/src/packages/e2e-tests && timeout 600 bun $S/rig/pi-drive.ts $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1
else
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning."},
  {"say": "Now the shell.\nCALL bash {\"command\": \"printf %s $RB | rev\", \"description\": \"print\"}"},
  {"say": "Now the file.\nCALL read {\"filePath\": \"$S/o/w/pf/$N.txt\"}"},
  {"cmd": "eidnara-status"},
  {"wait": 2000}
]
JSON
  cd $S/src/packages/e2e-tests && timeout 600 bun h348/oc-drive.ts $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1
fi
{
echo "== $U$N said (notices, errors, and lines that name the list):"
grep -a "notify\|TOAST\|ERROR\|STDERR\|TIMEOUT\|OC-SERVE\|PI-EXIT\|OC-EXIT" $S/run/$U$N.out | grep -v "server is unsecured\|server listening\|was answered, but its text could not be shown\|code=0 signal=null\|signal=SIGTERM\|Eidnara Status" | cut -c1-1100
grep -a -i -n "transient\|retention" $S/run/$U$N.out | cut -c1-700 | head -8
grep -a -c "PI-TOOL\|OC-TOOL" $S/run/$U$N.out | sed 's/^/tool calls run: /'
for M in "$B" "$R"; do
  eid=$(grep -rlaF -- "$M" $S/$U/d/eidnara $S/$U/d/.eidnara-coordination 2>/dev/null | sed "s|$S/$U/d/||" | sort | tr '\n' ' ')
  tmp=$(grep -rlaF -- "$M" $S/$U/t $S/$U/k $S/$U/c 2>/dev/null | sed "s|$S/$U/||" | sort | tr '\n' ' ')
  if [ "$U" = p ]; then own=$(grep -rlaF -- "$M" $S/p/h/.pi 2>/dev/null | wc -l); else own=$(grep -rlaF -- "$M" $S/o/d/opencode $S/o/h 2>/dev/null | wc -l); fi
  echo "  $M  eidnara: ${eid:-NONE}  | tmp: ${tmp:-none} | harness-store files: $own"
done
} > $S/run/$U$N.tri 2>&1
cat $S/run/$U$N.tri
if [ "$U" = p ]; then grep -a "## Eidnara Status" $S/run/$U$N.out | sed 's/\\n/\n/g' > $S/run/$U$N.status
else awk '/OC-CMD-ANSWER Eidnara Status/{on=1} on&&/^\[[0-9.]+s\] /&&!/OC-CMD-ANSWER/{on=0} on' $S/run/$U$N.out > $S/run/$U$N.status; fi
