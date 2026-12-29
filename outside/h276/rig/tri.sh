#!/bin/bash
# h276 rig: one harness start, three tool calls (customer_lookup, issue_token, the shell), status, then the scan.
# usage: tri.sh p|o NN   (markers zq<h><NN>c, zq<h><NN>t, zq<h><NN>b)
S=/data/tsw/tmp/h276.wfD0Fp
U=$1; N=$2
rv() { echo -n "$1" | rev; }
C=$(rv "zq${U}${N}c"); T=$(rv "zq${U}${N}t"); B=$(rv "zq${U}${N}b")
if [ "$U" = p ]; then
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning."},
  {"say": "Look up the customer.\nCALL mcp__crm__customer_lookup {\"id\": \"$C\"}"},
  {"say": "Get a token.\nCALL mcp__crm__issue_token {\"id\": \"$T\"}"},
  {"say": "Now the shell.\nCALL bash {\"command\": \"printf %s $B | rev\"}"},
  {"cmd": "/eidnara-status"},
  {"wait": 2000}
]
JSON
  cd $S/src/packages/e2e-tests && timeout 600 bun $S/rig/pi-drive.ts $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1
else
cat > $S/run/$U$N.json <<JSON
[
  {"say": "Good morning."},
  {"say": "Look up the customer.\nCALL crm_customer_lookup {\"id\": \"$C\"}"},
  {"say": "Get a token.\nCALL crm_issue_token {\"id\": \"$T\"}"},
  {"say": "Now the shell.\nCALL bash {\"command\": \"printf %s $B | rev\", \"description\": \"print\"}"},
  {"cmd": "eidnara-status"},
  {"wait": 2000}
]
JSON
  cd $S/src/packages/e2e-tests && timeout 600 bun h276/oc-drive.ts $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1
fi
echo "== $U$N said (notices, errors, and status lines that name the list):"
grep -a "notify\|TOAST\|ERROR\|STDERR\|TIMEOUT\|OC-SERVE\|PI-EXIT\|OC-EXIT" $S/run/$U$N.out | grep -v "server is unsecured\|server listening\|was answered, but its text could not be shown\|code=0 signal=null\|signal=SIGTERM\|Eidnara Status" | cut -c1-900
grep -a -i -n "transient\|retention" $S/run/$U$N.out | cut -c1-600 | head -8
grep -a -c "PI-TOOL\|OC-TOOL" $S/run/$U$N.out | sed 's/^/tool calls run: /'
for M in "zq${U}${N}c" "zq${U}${N}t" "zq${U}${N}b"; do
  eid=$(grep -rlaF -- "$M" $S/$U/d/eidnara 2>/dev/null | sed "s|$S/$U/d/eidnara/||" | sort | tr '\n' ' ')
  tmp=$(grep -rlaF -- "$M" $S/$U/t $S/$U/k $S/$U/c 2>/dev/null | sed "s|$S/$U/||" | sort | tr '\n' ' ')
  if [ "$U" = p ]; then own=$(grep -rlaF -- "$M" $S/p/h/.pi 2>/dev/null | wc -l); else own=$(grep -rlaF -- "$M" $S/o/d/opencode $S/o/h 2>/dev/null | wc -l); fi
  echo "  $M  eidnara: ${eid:-NONE}  | tmp: ${tmp:-none} | harness-store files: $own"
done
