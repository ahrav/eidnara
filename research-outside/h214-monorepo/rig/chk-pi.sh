#!/bin/bash
# Task 1, second half, in Pi: a new session at each place; which of the stated rules does its first request hold.
. /home/tsw/research/outside/rig/drv.sh
SAYWAIT=1
out=$R/runs/t1-pi-held-by-place.txt; : > $out
while read -r name dir; do
  popen pk $W/$dir
  say pk t1-pi-chk-$name "What do you know about the conventions of this place."
  echo "pi $name (${dir:-.}) seq=$LASTSEQ holds: $(held $LASTSEQ)" >> $out
  echo "   project-docs: $(docs $LASTSEQ | grep -o '<file name="[^"]*">' | tr '\n' ' ') $(docs $LASTSEQ | grep -m1 '^# ')" >> $out
  pclose pk
done <<'P'
root 
webui packages/web-ui
apiclient packages/api-client
components packages/web-ui/src/components
ingest packages/ingest
billing packages/billing
vendorkit packages/vendor-kit
reports packages/reports
monthly packages/reports/templates/monthly
P
cat $out
echo "chk-pi done $(date -u +%T)"
