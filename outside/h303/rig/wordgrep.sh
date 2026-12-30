#!/bin/bash
# Seat h303: grep -a -c -o of words over one person's data home, harness directories and temporary directory. bash wordgrep.sh <person> <word>...
S=/data/tsw/tmp/h303.0aRkP9
p=$1; shift
for w in "$@"; do
  echo "## $w"
  grep -r -a -o -c "$w" $S/$p/.local/share $S/$p/.pi $S/$p/.config $S/t/$p $S/$p/work 2>/dev/null | grep -v ':0$' | sed "s|$S/$p/||" | sed 's|kernel/artifacts/objects/.*:|kernel/artifacts/objects/*:|' | sort | uniq -c | cut -c1-170
done
