#!/bin/bash
# looks.sh <looks log>: the looks of one log, the neighbours' line only where it differs from the look before (seat h482).
awk '
/^[0-9][0-9]:/ { head = $0; next }
/^   neighbours/ { line = $0; sub(/^   neighbours rows\(sha\/count\) answers\(sha\): /, "", line)
  if (line == prev) print head "\n   = neighbours: rows and answers as in the look before"
  else print head "\n   neighbours, rows(sha/count) answers(sha): " line
  prev = line }
' "$1"
