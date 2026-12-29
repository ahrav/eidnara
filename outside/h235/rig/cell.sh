#!/bin/bash
# Seat h235: one cell with a user file of a variant. bash cell.sh <lane> <cell> <pi|opencode> <variant> <phases>
# variant: list | rv (the list and memory_reviewer.enabled) | bad (a list that is no array) | nolist
S=/data/tsw/tmp/h235.Wg71PQ
lane=$1; cell=$2; harness=$3; variant=$4; phases=$5
[ -d $S/c/$cell ] || cp -r $S/h/.config $S/c/$cell
case "$variant" in
  list) retention='"retention": { "transient_tools": ["canary_*", "read"] }';;
  rv) retention='"retention": { "transient_tools": ["canary_*", "read"] }, "memory_reviewer": { "enabled": true }';;
  bad) retention='"retention": { "transient_tools": "read" }';;
  nolist) retention='"todowrite": { "enabled": true }';;
esac
summarizer='"history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },'
capture='"source_capture": { "enabled": true },'
# def: the list and the summarizer model alone, source capture as shipped (off).
if [ "$variant" = def ]; then retention='"retention": { "transient_tools": ["canary_*", "read"] }'; capture=''; fi
# bashlist: the tool bash listed by its whole name.
if [ "$variant" = bashlist ]; then retention='"retention": { "transient_tools": ["bash"] }'; fi
# nosum: the list, and no summarizer model, as setup leaves a file at Enter alone; OpenCode then compacts by itself.
if [ "$variant" = nosum ]; then retention='"retention": { "transient_tools": ["canary_*", "read"] }'; summarizer=''; sed -i 's/"compaction": { "auto": false, "prune": false }/"compaction": { "auto": true }/' $S/c/$cell/opencode/opencode.jsonc; fi
cat > $S/c/$cell/eidnara/eidnara.jsonc <<JSON
{
  "\$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  $summarizer
  "context_researcher": { "disable": true },
  $capture
  $retention
}
JSON
cd $S/rig && LANE=$lane timeout 1500 /usr/bin/bun walk.ts $harness $cell $phases >> $S/out/$cell.log 2>&1
echo "exit=$? $(date -u +%T) $cell $variant $phases" >> $S/out/$cell.log
