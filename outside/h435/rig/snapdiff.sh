#!/bin/bash
# snapdiff.sh: what differs between two snapshots of snap.sh.
# usage: snapdiff.sh <before.sha> <after.sha> [<list-file>]
# Prints one JSON line: files whose bytes changed, files added, files removed, files equal. With <list-file>, writes
# the changed, added and removed paths there, one a line, each behind its word.
a="$1"; b="$2"; list="${3:-/dev/null}"
join -j 2 -o 0,1.1,2.1 -a 1 -a 2 -e - <(sort -k2 "$a") <(sort -k2 "$b") | awk -v list="$list" '
  $2 == "-" { added++; print "added " $1 > list; next }
  $3 == "-" { removed++; print "removed " $1 > list; next }
  $2 != $3 { changed++; print "changed " $1 > list; next }
  { same++ }
  END { printf "{\"changed\":%d,\"added\":%d,\"removed\":%d,\"equal\":%d}\n", changed, added, removed, same }'
