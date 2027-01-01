#!/bin/bash
# matching pages of kernel.read beside hand-ins over earlier references, at 20,000 references
S=/data/tsw/tmp/h497.eRKXCT
R="$S/run.sh"; B="$S/wl-proto8"
"$R" "$B" landed h497_pages_meanwhile q-pages-landed-20k-run1 H497_N=20000 H497_OVER=300
"$R" "$B" debt h497_pages_meanwhile q-pages-debt100-20k-run1 H497_N=20000 H497_OVER=300 H497_PERIOD_MS=100
"$R" "$B" none h497_pages_meanwhile q-pages-none-20k-run1 H497_N=20000 H497_OVER=300
"$R" "$B" landed h497_pages_meanwhile q-pages-landed-20k-run2 H497_N=20000 H497_OVER=300
"$R" "$B" debt h497_pages_meanwhile q-pages-debt100-20k-run2 H497_N=20000 H497_OVER=300 H497_PERIOD_MS=100
echo done > "$S/batch9.done"
