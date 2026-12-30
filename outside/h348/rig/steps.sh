#!/bin/bash
# h348 rig: runs a list of steps as the second Pi user (q) or the second OpenCode user (r), then counts marker words.
# usage: steps.sh q|r NAME STEPSFILE MARKER...     env: H348_EXTRA for the harness's environment
# Words in STEPSFILE: @B:<marker>@ becomes a shell call that prints the marker, @R:<marker>@ a read of a file that holds it.
S=/data/tsw/tmp/h348.aQ8yDF
export PATH=/opt/node/line-24/bin:$PATH
U=$1; N=$2; STEPS=$3; shift 3
mkdir -p $S/$U/w/pf
cp $STEPS $S/run/$U$N.json
for M in "$@"; do
  echo "note: $M end" > $S/$U/w/pf/$(echo -n "$M" | rev).txt
  RB=$(echo -n "$M" | rev)
  if [ "$U" = q ]; then
    sed -i -e "s|@B:$M@|CALL bash {\\\\\"command\\\\\": \\\\\"printf %s $RB \| rev\\\\\"}|" -e "s|@R:$M@|CALL read {\\\\\"path\\\\\": \\\\\"pf/$RB.txt\\\\\"}|" $S/run/$U$N.json
  else
    sed -i -e "s|@B:$M@|CALL bash {\\\\\"command\\\\\": \\\\\"printf %s $RB \| rev\\\\\", \\\\\"description\\\\\": \\\\\"print\\\\\"}|" -e "s|@R:$M@|CALL read {\\\\\"filePath\\\\\": \\\\\"$S/r/w/pf/$RB.txt\\\\\"}|" $S/run/$U$N.json
  fi
done
if [ "$U" = q ]; then
  cd $S/src/packages/e2e-tests && timeout 900 bun $S/rig/pi-drive-q.ts $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1
else
  cd $S/src/packages/e2e-tests && timeout 900 bun h348/oc-drive-r.ts $S/run/$U$N.json $S/run/$U$N > $S/run/$U$N.out 2>&1
fi
{
echo "== $U$N: lines that name the list, in order (status lines among them):"
if [ "$U" = q ]; then grep -a -i "transient\|YOU:\|SHELL:\|PI-OPEN\|PI-NEW" $S/run/$U$N.out | sed 's/\\n/ ¶ /g' | sed 's/## Eidnara Status.*\(eidnara.jsonc: [^"]*\)"$/STATUS … \1/; s/## Eidnara Status.*/STATUS (no line on the list)/' | cut -c1-520
else grep -a -i "transient\|YOU:\|SHELL:\|OC-OPEN\|OC-NEW\|User config" $S/run/$U$N.out | cut -c1-520; fi
echo "tool calls run: $(grep -a -c 'PI-TOOL\|OC-TOOL' $S/run/$U$N.out)"
for M in "$@"; do
  eid=$(grep -rlaF -- "$M" $S/$U/d/eidnara $S/$U/d/.eidnara-coordination 2>/dev/null | sed "s|$S/$U/d/||" | sort | tr '\n' ' ')
  echo "  $M  under the data root: ${eid:-NONE}"
done
} > $S/run/$U$N.tri 2>&1
cat $S/run/$U$N.tri
