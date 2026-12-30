#!/bin/bash
# h348 rig: writes a person's own file into a configuration directory.
# usage: cfg.sh pi|oc CONFIGDIR good-nolist | good-list '<JSON list>' | noarray | noparse
KIND=$1; C=$2; WHAT=$3; LIST=$4
mkdir -p $C/eidnara
F=$C/eidnara/eidnara.jsonc
good() {
  if [ "$KIND" = pi ]; then
    printf '{\n  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",\n  %s\n  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" }\n}\n' "$1"
  else
    printf '{\n  "$schema": "https://raw.githubusercontent.com/ahrav/eidnara/main/assets/eidnara.schema.json",\n  "context_researcher": { "disable": true },\n  %s\n  "history_summarizer": { "model": "amazon-bedrock/us.anthropic.claude-haiku-4-5-20251001-v1:0" },\n  "memory": { "pasted_text": { "enabled": false } }\n}\n' "$1"
  fi
}
case "$WHAT" in
good-nolist) good "" > $F ;;
good-list) good "\"retention\": { \"transient_tools\": $LIST }," > $F ;;
noarray) good '"retention": { "transient_tools": "bash" },' > $F ;;
noparse) good '"retention": { "transient_tools": ["bash"] }' > $F ;;
*) echo "unknown $WHAT"; exit 2 ;;
esac
