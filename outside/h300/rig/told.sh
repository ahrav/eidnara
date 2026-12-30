#!/bin/bash
# Prints what Pi told the person in the newest session record of a cell: told.sh <cell>
S=/data/tsw/tmp/h300.w8J3W5
f=$(ls -t $S/w/$1/*.jsonl | head -1)
jq -r 'if (.event.type=="extension_ui_request" and (.event.method=="notify" or .event.method=="confirm" or .event.method=="select" or .event.method=="input")) then "[" + .event.method + (if .event.notifyType then " " + .event.notifyType else "" end) + "] " + ((.event.title // "") + " " + (.event.message // "")) elif (.event.type=="entry_appended" and .event.entry.type=="custom") then "[answer " + (.event.entry.data.title // "") + "] " + (.event.entry.data.text // "") else empty end' "$f"
