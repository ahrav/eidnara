#!/bin/bash
# h464 rig: the cases of one person, one after the other. usage: batch.sh p|o CASE...   (f* the full list, n* no list)
S=/data/tsw/tmp/h464.uaNOgB
U=$1; shift
LP='"retention": { "transient_tools": ["read", "bash", "grep", "find", "ls", "edit", "write"] },'
LO='"retention": { "transient_tools": ["read", "bash", "grep", "glob", "list", "edit", "write", "task"] },'
for C in "$@"; do
  case "$C" in f*) [ "$U" = p ] && TOP="$LP" || TOP="$LO";; n*) TOP="";; esac
  $S/rig/case.sh $U $C "$TOP" > $S/run/$U$C.case.log 2>&1
done
echo "$(date -u +%H:%M:%S) batch $U ended" >> $S/run/batch.log
