#!/bin/sh
# readers.sh <name> <samples files...>: one line of what the readers at work got in those files: the answers of a
# search of the first and of the second workspace with how many were deadline and how many another refusal, the
# gated read with how many were stale, the citations with how many cited what a read refused, and how many
# searches for a text that the seed had taken out were served.
name=$1; shift
cat "$@" 2>/dev/null | awk -F'\t' -v name="$name" '
NF>=7 {
  n[$2]++
  out = ($2=="Q" && $3 ~ /^(erased|corrold|retired|rejected|disputed|gone|theirs)$/) || ($2=="Q2" && $3 ~ /^(same|keep|plain)$/)
  if (out) { t++; if ($7=="true") s++ }
  if ($2=="EC" && $6 ~ /^C yes; E no/) g++
  if (($2=="Q" || $2=="Q2") && $6 ~ /deadline/) d++
  if (($2=="Q" || $2=="Q2") && $6 ~ /lane_unavailable/) lu++
  if ($2=="K-gated" && $6 ~ /\(stale\)/) st++
}
END {
  printf "| %s | %d | %d | %d | %d | %d | %d | %d | %d | %d of %d |\n", name, n["Q"]+n["Q2"], d, lu, n["K"], n["K-gated"], st, n["EC"], g, s, t
}'
