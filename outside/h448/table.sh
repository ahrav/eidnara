#!/usr/bin/env bash
# The outside seat h448: the table of mistakes as text, from the records of mistakes.sh and taken.sh.
# usage: table.sh <records of mistakes.sh> <first id> <last id>
set -u
REC=$1; FROM=$2; TO=$3
awk -F'\t' -v from="$FROM" -v to="$TO" -v taken="$REC/taken.tsv" '
  function plain(r) { gsub(/[{}"]/, "", r); gsub(/result:/, "", r); gsub(/,/, ", ", r); return r }
  BEGIN { while ((getline line < taken) > 0) { split(line, t, "\t"); scripted[t[1]] = plain(t[2]); real[t[1]] = plain(t[3]) } }
  NR == 1 { next }
  { n = substr($1, 1, 2) + 0; if (n < from || n > to) next
    words = $10; verdict = $3
    sub(/^[^ ]*shared-case-2-corrected-twice\.json: /, "", words)
    gsub(/[0-9][0-9]-[a-z0-9-]*\//, "", words)
    flags = $4 $5 $6 $7 $8
    if ($3 ~ /^taken/) { verdict = "taken"; words = "scripted provider: " scripted[$1] "; real build: " real[$1]; flags = "-----" }
    printf "%s | %s | %s | %s | %s\n", substr($1, 1, 2), $2, verdict, flags, words }' "$REC/table.tsv"
