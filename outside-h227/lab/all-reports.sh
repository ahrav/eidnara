#!/bin/bash
# all-reports.sh: the report of every copy under <S>/obs, into ~/research/outside/evidence/reports/<copy>.txt
S=/data/tsw/tmp/h227.VVhLF8; R=/home/tsw/research/outside/evidence/reports
mkdir -p "$R"
for d in "$S"/obs/*/; do
  name=$(basename "$d")
  bun "$S/lab/report.ts" "$name" 2>&1 | sed -e 's|search-families/[0-9a-f]\{56\}\([0-9a-f]\{8\}\)/search/|family-\1:|g' -e 's|lifecycle/generations/[0-9a-f]\{56\}\([0-9a-f]\{8\}\)/|seed-\1:|g' > "$R/$name.txt"
done
echo done > "$S/all-reports.done"
