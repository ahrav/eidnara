#!/bin/bash
# h415 rig: writes a person's own file, whole and good.
# usage: userfile2.sh p|q|o|r 'TOP' 'MEM'
#   TOP: further top-level members as JSON, each ending in a comma (or nothing)
#   MEM: the members of "memory" (default: pasted_text off, as setup writes it)
# env: H415_AUG=1 names a model for context_researcher (the researcher that /eidnara-aug runs) in the place of
#      "disable": true, which is what setup writes behind a No.
S=/data/tsw/tmp/h441.9R0oCF
U=$1; R=$2; M=$3
[ -z "$M" ] && M='"pasted_text": { "enabled": false }'
MODEL='amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0'
F=$S/$U/c/eidnara/eidnara.jsonc
mkdir -p $S/$U/c/eidnara
if [ -n "$H415_AUG" ]; then
  CR="\"context_researcher\": { \"model\": \"$MODEL\" },"
elif [ "$U" = o ] || [ "$U" = r ] || [ "$U" = t ] || [ "$U" = v ] || [ "$U" = x ] || [ "$U" = z ]; then
  CR='"context_researcher": { "disable": true },'
else
  CR=''
fi
{
  echo '{'
  echo '  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",'
  [ -n "$CR" ] && echo "  $CR"
  [ -n "$R" ] && echo "  $R"
  echo "  \"history_summarizer\": { \"model\": \"$MODEL\" },"
  echo "  \"memory\": { $M }"
  echo '}'
} > $F
