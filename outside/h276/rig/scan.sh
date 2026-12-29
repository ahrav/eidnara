#!/bin/bash
# h276 rig: where does a text stand? usage: scan.sh p|o TEXT [TEXT...]
# counts files that hold the text, by place: Eidnara's data root, the harness's own store, temporary files and logs,
# and the requests that the scripted model received, by caller.
S=/data/tsw/tmp/h276.wfD0Fp
U=$1; shift
for T in "$@"; do
  eid=$(grep -rlaF -- "$T" $S/$U/d/eidnara 2>/dev/null | sed "s|$S/$U/d/||" | sort | tr '\n' ' ')
  if [ "$U" = p ]; then own=$(grep -rlaF -- "$T" $S/p/h/.pi 2>/dev/null | sed "s|$S/p/h/||" | sed 's|sessions/.*/|sessions/…/|' | sort | tr '\n' ' ')
  else own=$(grep -rlaF -- "$T" $S/o/d/opencode $S/o/h 2>/dev/null | sed "s|$S/o/||" | sort | tr '\n' ' '); fi
  tmp=$(grep -rlaF -- "$T" $S/$U/t $S/$U/k $S/$U/c 2>/dev/null | sed "s|$S/$U/||" | sort | tr '\n' ' ')
  peer=$(grep -aF -- "$T" $S/rig/peer.jsonl 2>/dev/null | grep -o '"caller":"[a-z_]*"' | sort | uniq -c | tr '\n' ' ')
  echo "TEXT $T"
  echo "  eidnara data root : ${eid:-none}"
  echo "  harness own store : ${own:-none}"
  echo "  tmp/cache/config  : ${tmp:-none}"
  echo "  model requests    : ${peer:-none}"
done
