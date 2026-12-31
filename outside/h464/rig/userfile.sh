#!/bin/bash
# h464 rig (after h415's): writes a person's own file, whole and good. usage: userfile.sh p|o 'TOP'
#   TOP: further top-level members as JSON, each ending in a comma (or nothing)
S=/data/tsw/tmp/h464.uaNOgB
U=$1; R=$2
MODEL='amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0'
F=$S/$U/c/eidnara/eidnara.jsonc
mkdir -p $S/$U/c/eidnara
{
  echo '{'
  echo '  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",'
  echo '  "context_researcher": { "disable": true },'
  [ -n "$R" ] && echo "  $R"
  echo "  \"history_summarizer\": { \"model\": \"$MODEL\" },"
  echo '  "memory": { "pasted_text": { "enabled": false } }'
  echo '}'
} > $F
