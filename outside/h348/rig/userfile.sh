#!/bin/bash
# h348 rig: writes the person's own file, whole and good. usage: userfile.sh p|o ['"retention": {...},' or nothing]
S=/data/tsw/tmp/h348.aQ8yDF
U=$1; R=$2
F=$S/$U/c/eidnara/eidnara.jsonc
mkdir -p $S/$U/c/eidnara
if [ "$U" = p ]; then
cat > $F <<JSON
{
  "\$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  $R
  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" }
}
JSON
else
cat > $F <<JSON
{
  "\$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  "context_researcher": {
    "disable": true
  },
  $R
  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" }
}
JSON
fi
