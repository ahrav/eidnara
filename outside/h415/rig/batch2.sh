#!/bin/bash
# h415 rig: the second list of cases (the switches that turn a part off, and pairs), for any person. usage: batch2.sh p|q|o|r CASE...
S=/data/tsw/tmp/h415.82gIwn
U=$1; shift
L='"retention": { "transient_tools": ["bash"] },'
PT='"pasted_text": { "enabled": false }'
for C in "$@"; do
  MEM="$PT"; W=20000
  case "$C" in
    sj) TOP="$L \"compaction\": { \"enabled\": false }," ;;
    uj) TOP='"compaction": { "enabled": false },' ;;
    so) TOP="$L \"compaction\": { \"enabled\": false }, \"source_capture\": { \"enabled\": true }," ;;
    uo) TOP='"compaction": { "enabled": false }, "source_capture": { "enabled": true },' ;;
    sk) TOP="$L \"history_summarizer\": { \"disable\": true }," ;;
    sl) TOP="$L"; MEM="$PT, \"enabled\": false" ;;
    sm) TOP="$L"; MEM="$PT, \"auto_capture\": false" ;;
    sp) TOP="$L \"source_capture\": { \"enabled\": true },"; MEM="$PT, \"auto_capture\": false" ;;
    se) TOP="$L \"shadow_embedding\": { \"enabled\": true }," ;;
    sc) TOP="$L \"compaction\": { \"enabled\": false, \"edits\": true }," ;;
    *) echo "unknown case $C"; continue ;;
  esac
  timeout 900 $S/rig/case2.sh $U $C "$TOP" "$MEM" $W keep > $S/run/$U$C.case.log 2>&1
  echo "$(date -u +%H:%M:%S) $U$C done" >> $S/run/batch-$U.log
done
echo "$(date -u +%H:%M:%S) batch $U ended" >> $S/run/batch-$U.log
