#!/bin/bash
# h415 rig: the cases on OpenCode's question tool, as the person r. usage: batchq.sh CASE...
S=/data/tsw/tmp/h415.82gIwn
L='"retention": { "transient_tools": ["question"] },'
PT='"pasted_text": { "enabled": false }'
for C in "$@"; do
  case "$C" in
    q1) TOP="$L"; MEM="$PT"; W=15000 ;;
    q2) TOP="$L \"source_capture\": { \"enabled\": true },"; MEM="$PT"; W=20000 ;;
    q3) TOP="$L"; MEM="$PT, \"statement_reading\": { \"enabled\": true, \"changes\": true }"; W=20000 ;;
    q4) TOP="$L \"memory_reviewer\": { \"enabled\": true },"; MEM="$PT"; W=45000 ;;
    q5) TOP="$L \"source_capture\": { \"enabled\": true }, \"memory_reviewer\": { \"enabled\": true, \"review\": \"memory\" }, \"contradiction_candidates\": { \"enabled\": true },"; MEM='"pasted_text": { "enabled": true }, "statement_reading": { "enabled": true, "changes": true }'; W=45000 ;;
    v2) TOP='"source_capture": { "enabled": true },'; MEM="$PT"; W=20000 ;;
    v3) TOP=''; MEM="$PT, \"statement_reading\": { \"enabled\": true, \"changes\": true }"; W=20000 ;;
    *) echo "unknown case $C"; continue ;;
  esac
  H415_STEPS=$S/rig/steps415/question.oc.json timeout 900 $S/rig/case2.sh r $C "$TOP" "$MEM" $W keep > $S/run/r$C.case.log 2>&1
  echo "$(date -u +%H:%M:%S) r$C done" >> $S/run/batch-r.log
done
echo "$(date -u +%H:%M:%S) batch r ended" >> $S/run/batch-r.log
