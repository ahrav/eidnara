#!/bin/bash
# Ends a cell: stops its daemon by the product's command and removes its data root (the records under out/ stay).
S=/data/tsw/tmp/h300.w8J3W5
for cell in "$@"; do
  (cd $S/w/$cell/repo 2>/dev/null || cd $S; $S/rig/pe.sh $cell eidnara daemon stop 2>&1 | head -1)
  rm -rf "$S/d/$cell"
done
