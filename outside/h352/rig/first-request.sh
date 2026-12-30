#!/bin/bash
# What the first model request of a cell holds of Eidnara's (seat h352): bash first-request.sh <cell>
# Prints the request's bytes, each line that names the server, the characters of the server's section of
# "# MCP Server Instructions", the rules (lines of the form key@revision: text) and whether the client cut it.
S=/data/tsw/tmp/h352.c4lbc3
f=$S/peer/logs/$1.jsonl
jq -r 'select(.caller=="messages") | .body | tojson' $f | head -1 > $S/t/first.json
all=$(jq -r '[(.system // [] | if type=="string" then . else (map(.text // "") | join("\n")) end), (.messages[] | .content | if type=="string" then . else (map(.text // "") | join("\n")) end)] | join("\n")' $S/t/first.json)
echo "cell=$1 requests=$(grep -c '"caller":"messages"' $f) first_request_bytes=$(jq -r 'select(.caller=="messages") | .bytes' $f | head -1) tools_in_first=$(jq -r '.tools | length' $S/t/first.json)"
echo "lines that name the server: $(printf '%s\n' "$all" | grep -c 'eidnara')"
printf '%s\n' "$all" | grep -n 'eidnara' | cut -c1-160 | head -6
section=$(printf '%s\n' "$all" | awk '/^## eidnara$/{p=1;next} /^The following skills are available/{p=0} /^## /{if(p)p=0} p')
echo "instructions_section_chars=$(printf '%s' "$section" | wc -m) rules_in_first=$(printf '%s\n' "$section" | grep -c '^mem_[0-9a-f]*@[0-9]*') client_cut=$(printf '%s\n' "$section" | grep -c 'truncated\]') closes_block=$(printf '%s\n' "$section" | grep -c '^</project-memory>') note=$(printf '%s\n' "$section" | grep -c '^Each line below')"
