#!/bin/bash
# h415 rig: a list of cases for one harness, one after the other. usage: batch.sh p|o CASE...
S=/data/tsw/tmp/h415.82gIwn
U=$1; shift
L='"retention": { "transient_tools": ["bash"] },'
PT='"pasted_text": { "enabled": false }'
for C in "$@"; do
  case "$C" in
    u1) TOP='"source_capture": { "enabled": true },'; MEM="$PT"; W=20000 ;;
    s2) TOP="$L \"memory_reviewer\": { \"enabled\": true },"; MEM="$PT"; W=45000 ;;
    u2) TOP='"memory_reviewer": { "enabled": true },'; MEM="$PT"; W=45000 ;;
    s3) TOP="$L \"memory_reviewer\": { \"enabled\": true, \"review\": \"memory\" },"; MEM="$PT"; W=45000 ;;
    u3) TOP='"memory_reviewer": { "enabled": true, "review": "memory" },'; MEM="$PT"; W=45000 ;;
    s4) TOP="$L \"memory_reviewer\": { \"enabled\": true, \"apply\": \"propose\" },"; MEM="$PT"; W=45000 ;;
    s5) TOP="$L \"contradiction_candidates\": { \"enabled\": true },"; MEM="$PT"; W=20000 ;;
    s6) TOP="$L"; MEM="$PT, \"statement_reading\": { \"enabled\": true, \"changes\": true }"; W=20000 ;;
    s7) TOP="$L \"keep_subagents\": true,"; MEM="$PT"; W=20000 ;;
    s8) TOP="$L \"verifier\": { \"enabled\": true },"; MEM="$PT"; W=20000 ;;
    s9) TOP="$L \"terse_text_compression\": { \"enabled\": true, \"min_chars\": 100 },"; MEM="$PT"; W=20000 ;;
    sa) TOP="$L"; MEM='"pasted_text": { "enabled": true }'; W=20000 ;;
    sd) TOP="$L \"source_capture\": { \"enabled\": true }, \"memory_reviewer\": { \"enabled\": true, \"review\": \"memory\", \"apply\": \"apply\" }, \"contradiction_candidates\": { \"enabled\": true }, \"verifier\": { \"enabled\": true }, \"keep_subagents\": true, \"terse_text_compression\": { \"enabled\": true, \"min_chars\": 100 },"; MEM='"pasted_text": { "enabled": true }, "statement_reading": { "enabled": true, "changes": true }'; W=45000 ;;
    *) echo "unknown case $C"; continue ;;
  esac
  timeout 900 $S/rig/case.sh $U $C "$TOP" "$MEM" $W keep > $S/run/$U$C.case.log 2>&1
  echo "$(date -u +%H:%M:%S) $U$C done" >> $S/run/batch-$U.log
done
echo "$(date -u +%H:%M:%S) batch $U ended" >> $S/run/batch-$U.log
