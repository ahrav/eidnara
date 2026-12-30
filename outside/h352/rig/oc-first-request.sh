#!/bin/bash
# What the first conversation request of an OpenCode cell holds of Eidnara's (seat h352): bash oc-first-request.sh <cell>
# OpenCode 1.19.6 puts a server's instructions into its system text, in <mcp_instructions><server name="…">, each line
# behind four spaces.
S=/data/tsw/tmp/h352.c4lbc3
f=$S/peer/logs/$1.jsonl
jq -r 'select(.model=="claude-sonnet-4-6") | .body | tojson' $f | head -1 > $S/t/oc.json
sys=$(jq -r '.system | if type=="string" then . else (map(.text) | join("\n")) end' $S/t/oc.json)
sect=$(printf '%s\n' "$sys" | awk '/<server name="eidnara">/{p=1;next} /^  <\/server>/{p=0} p')
echo "cell=$1 requests=$(jq -c 'select(.model=="claude-sonnet-4-6")' $f | wc -l) first_request_bytes=$(jq -r 'select(.model=="claude-sonnet-4-6") | .bytes' $f | head -1) tools_in_first=$(jq -r '.tools|length' $S/t/oc.json) server_section_chars=$(printf '%s' "$sect" | wc -m) rules_in_first=$(printf '%s\n' "$sect" | grep -c '^ *mem_[0-9a-f]*@[0-9]*') guidance=$(printf '%s\n' "$sect" | grep -c 'This server reads the memory') note=$(printf '%s\n' "$sect" | grep -c 'Each line below') cut_sentence=$(printf '%s\n' "$sect" | grep -c 'More rules stand')"
