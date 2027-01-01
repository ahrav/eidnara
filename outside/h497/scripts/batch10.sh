#!/bin/bash
# matching pages beside hand-ins over earlier references at 131,072 references, the scan bound of a Find
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto8"
"$R" "$B" landed h497_pages_meanwhile q-pages-landed-131k-run1 H497_N=131072 H497_OVER=200
"$R" "$B" debt h497_pages_meanwhile q-pages-debt100-131k-run1 H497_N=131072 H497_OVER=200 H497_PERIOD_MS=100
echo done > "$S/batch10.done"
