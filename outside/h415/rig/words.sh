#!/bin/bash
# h415 rig: for each case, how often each surface holds the word "transient" or "retention", and the daemon log's lines that name the list.
# usage: words.sh CASE...
S=/data/tsw/tmp/h415.82gIwn
for C in "$@"; do
  o=$S/run/$C.out
  [ -f "$o" ] || { echo "$C: no record"; continue; }
  sess=$(grep -a -v 'YOU:\|SHELL:\|  | \|CALL ' "$o" | grep -a -c -i 'transient\|retention')
  d0=$(sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' $S/run/$C.doctor0 2>/dev/null | grep -a -c -i 'transient\|retention')
  d1=$(sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' $S/run/$C.doctor1 2>/dev/null | grep -a -c -i 'transient\|retention')
  ds=$(grep -a -c -i 'transient\|retention' $S/run/$C.dstatus 2>/dev/null)
  dl=$(grep -a -i 'transient\|retention' $S/run/$C.dlog 2>/dev/null | sed 's/^[0-9TZ:-]* //' | sort | uniq -c | sed 's/^ *//' | tr '\n' ';')
  pl=$(grep -a -c -i 'transient\|retention' $S/run/$C.plog 2>/dev/null)
  dsum=$(sed 's/\x1b\[[0-9;?]*[a-zA-Z]//g' $S/run/$C.doctor0 2>/dev/null | grep -a 'Summary' | sed 's/.*Summary: //')
  echo "$C | session:$sess doctor-before:$d0 doctor-after:$d1 daemon-status:$ds plugin-log:${pl:-0} | doctor: $dsum | daemon log: ${dl:-none}"
done
