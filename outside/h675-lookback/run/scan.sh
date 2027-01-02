#!/bin/bash
# usage: scan.sh <label>   Counts the made-up words in every file of every place; the file that holds the daemon's key is left unread.
# Forms: quexalimb (the typed sentence), QUEXALIMB (the scripted model's summary of it), Quexalimb (the agent's restatement),
#        vandrospel / VANDROSPEL (the correction and the model's summary of it).
R=${H675_ROOM:-/data/tsw/tmp/h675.WQO2Vu}
label="$1"
out="$R/scans/$label.tsv"
mkdir -p "$R/scans"
: > "$out"
for place in a b export host records/give.jsonl records/correct.jsonl; do
  [ -e "$R/$place" ] || continue
  find "$R/$place" -type f ! -path '*/eidnara/run/connection.json' ! -path '*/lifecycle/generations/*' -print0 | while IFS= read -r -d '' f; do
    typed=$(grep -ao 'quexalimb' "$f" | wc -l)
    model=$(grep -ao 'QUEXALIMB' "$f" | wc -l)
    agent=$(grep -ao 'Quexalimb' "$f" | wc -l)
    whole=$(grep -aoF 'Deploys to the harbor cluster always go through the quexalimb gate before noon.' "$f" | wc -l)
    fixed=$(grep -aoi 'vandrospel' "$f" | wc -l)
    if [ $((typed+model+agent+fixed)) -gt 0 ]; then
      printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$label" "${f#$R/}" "$typed" "$whole" "$model" "$agent" "$fixed" >> "$out"
    fi
  done
done
printf 'label\tfile\ttyped(quexalimb)\twhole sentence\tmodel(QUEXALIMB)\tagent(Quexalimb)\tcorrection(vandrospel)\n'
cat "$out"
