#!/bin/sh
# windows.sh <reader> <pattern> <samples files...>: the stretches of the role's time in which the reader's answers
# matched the pattern (as `stale` or `abstained`), each with its first and last millisecond and how many answers.
reader=$1; pattern=$2; shift 2
cat "$@" | awk -F'\t' -v reader="$reader" '$2==reader {print $4 "\t" $6}' | sort -n | awk -F'\t' -v pattern="$pattern" '
{ hit = ($2 ~ pattern)
  if (hit && !open) { open=1; first=$1; n=0 }
  if (hit) { last=$1; n++ }
  if (!hit && open) { printf "%d to %d ms (%d ms, %d answers)\n", first, last, last-first, n; open=0 }
}
END { if (open) printf "%d to %d ms (%d ms, %d answers, to the end)\n", first, last, last-first, n }'
