#!/bin/bash
# Seat h307: one line a run of the quiet return (wave 2), from its marks, its watch and the meter's ledger.
# Usage: outside-h307/quiet.sh <runs-dir> <run> ...
dir=$1; shift
OWN='capture_extraction|history_summarizer_fold|judging_run_sorting|session_review|memory_classifier|context_researcher|capture_statement_reading|capture_change_reading'
for r in "$@"; do
  m() { jq -r --arg k "$1" 'select(.mark==$k) | .at' "$dir/$r/marks.jsonl" | head -n 1; }
  stop=$(m typing-stops); back=$(m network-back); one=$(m one-message); on=$(m state-on); [ -z "$on" ] && on=$(m outage-begins)
  at() { jq -r --arg back "$back" --argjson s "$1" 'select(.label=="back-quiet") | select((((.at|sub("\\.[0-9]+Z$";"Z")|fromdateiso8601) - ($back|sub("\\.[0-9]+Z$";"Z")|fromdateiso8601)) >= $s)) | (.completed|tostring)+"/"+(.pending|tostring)' "$dir/$r/watch.jsonl" | head -n 1; }
  phases=$(jq -r --arg on "$on" --arg stop "$stop" --arg back "$back" --arg one "$one" --arg own "$OWN" 'select((.seq>0) and (.outcome!="arrived") and (.purpose|test($own))) | (if .start < $on then "home" elif .start < $stop then "typing" elif .start < $back then "quietOutage" elif .start < $one then "quietBack" else "after" end) + ":" + (if .outcome=="answered" then "answered" else "failed" end)' "$dir/$r/meter.jsonl" | sort | uniq -c | awk '{printf "%s=%s ", $2, $1}')
  ext=$(jq -r --arg back "$back" --arg one "$one" 'select((.seq>0) and (.outcome=="answered") and (.purpose=="capture_extraction") and (.start >= $back) and (.start < $one)) | ((.start|sub("\\.[0-9]+Z$";"Z")|fromdateiso8601) - ($back|sub("\\.[0-9]+Z$";"Z")|fromdateiso8601))' "$dir/$r/meter.jsonl" | awk 'NR==1 {f=$1} {l=$1} END { if (NR) printf "%d extraction calls answered in the quiet, first +%ss last +%ss", NR, f, l; else printf "0 extraction calls in the quiet" }')
  after=$(jq -r 'select(.label=="behind-one-message") | (.completed|tostring)+"/"+(.pending|tostring)' "$dir/$r/watch.jsonl" | tail -n 1)
  echo "$r | completed/pending at 0 s $(at 0), 60 s $(at 60), 300 s $(at 300), 585 s $(at 585) | $ext | 60 s behind the one message $after | calls of the product by phase: $phases"
done
