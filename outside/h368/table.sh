#!/bin/sh
# One line a cell of runs 2 and 2b: the label, the counts, whether the verdicts and the answers equal the base run's.
# Usage: table.sh <tsv of lines>...
cat "$@" | awk -F'\t' '
function field(line, name,   m) { if (match(line, name "=[^ ]+")) return substr(line, RSTART + length(name) + 1, RLENGTH - length(name) - 1); return "" }
{
  label = $1; line = $3
  n = split(label, part, "-"); provider = part[n]; cell = substr(label, 1, length(label) - length(provider) - 1)
  v = field(line, "verdicts_sha256"); a = field(line, "answers_sha256")
  if (cell == "base") { basev[provider] = v; basea[provider] = a }
  if (v == "") { out = "no report: " substr(line, 1, 150) }
  else {
    out = sprintf("pass=%s fail=%s not_served=%s calls=%s wall_ms=%s verdicts:%s answers:%s", field(line, "pass"), field(line, "fail"), field(line, "not_served"), field(line, "calls"), field(line, "wall_ms"), (v == basev[provider] ? "equal" : "CHANGED"), (a == basea[provider] ? "equal" : "CHANGED"))
  }
  printf "%-34s %-7s %s\n", cell, provider, out
}'
