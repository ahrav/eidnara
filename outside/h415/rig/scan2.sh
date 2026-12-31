#!/bin/bash
# h415 rig: where does a text stand? usage: scan.sh p|o TEXT [TEXT...]
S=/data/tsw/tmp/h415.82gIwn
export PATH=/opt/node/line-24/bin:$PATH
U=$1; shift
for T in "$@"; do
  eid=$(grep -rlaF -- "$T" $S/$U/d/eidnara $S/$U/d/.eidnara-coordination 2>/dev/null | sed "s|$S/$U/d/||" | sort | tr '\n' ' ')
  other=$(grep -rlaF -- "$T" $S/$U/d 2>/dev/null | grep -v "^$S/$U/d/eidnara/\|^$S/$U/d/.eidnara-coordination/\|^$S/$U/d/opencode/" | sed "s|$S/$U/d/||" | sort | tr '\n' ' ')
  if [ "$U" = p ] || [ "$U" = q ] || [ "$U" = s ] || [ "$U" = u ] || [ "$U" = w ] || [ "$U" = y ]; then own=$(grep -rlaF -- "$T" $S/$U/h/.pi 2>/dev/null | wc -l)
  else own=$(grep -rlaF -- "$T" $S/$U/d/opencode $S/$U/h 2>/dev/null | wc -l); fi
  tmp=$(grep -rlaF -- "$T" $S/$U/t $S/$U/k $S/$U/c 2>/dev/null | sed "s|$S/$U/||" | sort | tr '\n' ' ')
  echo "TEXT $T"
  echo "  files under the data root (Eidnara's): ${eid:-NONE}"
  echo "  other files under the data home      : ${other:-none}"
  echo "  tmp/cache/config                     : ${tmp:-none}"
  echo "  the harness's own store, files       : $own"
  echo "  rows:"
  (cd $S/src/packages/e2e-tests && bun $S/rig/rows.ts $S/$U/d/eidnara "$T" 2>&1 | sed 's/^/    /')
  echo "  model requests:"
  (cd $S/src/packages/e2e-tests && bun $S/rig/peerscan.ts ${PEERLOG:-$S/rig/peer.jsonl} "$T")
done
