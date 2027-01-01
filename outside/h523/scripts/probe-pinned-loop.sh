#!/usr/bin/env bash
# Outside seat h523: the pinned build of release 1, unpacked as the README's block unpacks it, under the suite of every
# commit of the list, newest first, on release 1's own files and on the tip's fixtures.
S=$(cat ~/research/outside/scratch-path)
export H523_PACKAGE=$S/pinned/build
export H523_RECORDS=probe-pinned
tac ~/research/outside/probe-list.tsv | while IFS=$'\t' read -r label commit; do
  [ -f ~/research/outside/probe-pinned/"$label"/meta.tsv ] && continue
  ~/research/outside/probe-build.sh "$label" "$commit" release1-fixtures="$S/dirs/release1-fixtures" tip-fixtures="$S/dirs/tip-fixtures"
done
echo done
