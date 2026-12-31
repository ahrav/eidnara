#!/bin/bash
# h415 rig: writes the person's own file, whole and good.
# usage: userfile.sh p|o 'TOP' 'MEM'
#   TOP: further top-level members as JSON, each ending in a comma (or nothing)
#   MEM: the members of "memory" (default: pasted_text off, as setup writes it)
S=/data/tsw/tmp/h415.82gIwn
U=$1; R=$2; M=${3:-'"pasted_text": { "enabled": false }'}
F=$S/$U/c/eidnara/eidnara.jsonc
mkdir -p $S/$U/c/eidnara
if [ "$U" = p ]; then
cat > $F <<JSON
{
  "\$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  $R
  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
  "memory": { $M }
}
JSON
else
cat > $F <<JSON
{
  "\$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  "context_researcher": { "disable": true },
  $R
  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
  "memory": { $M }
}
JSON
fi
