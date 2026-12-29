#!/bin/bash
# h276 rig: writes the person's own file with one retention block. usage: userfile.sh p|o 'JSON of transient_tools'
S=/data/tsw/tmp/h276.wfD0Fp
U=$1
if [ "$U" = p ]; then
cat > $S/p/c/eidnara/eidnara.jsonc <<JSON
{
  "\$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
  "retention": { "transient_tools": $2 }
}
JSON
else
cat > $S/o/c/eidnara/eidnara.jsonc <<JSON
{
  "\$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",
  "context_researcher": {
    "disable": true
  },
  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },
  "retention": { "transient_tools": $2 }
}
JSON
fi
