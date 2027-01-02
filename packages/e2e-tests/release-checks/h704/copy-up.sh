#!/bin/bash
# h704: a prototype of "a copy of its own". Under a stopped data home, each file that has a second name and that the
# product writes again, or refuses by that count, gets a private copy under the same name: a copy beside it with the
# same owner, mode and times, renamed over the name. The other name keeps the old file. The payload's copy, the
# harness closures' files and the bootstrap, which are written once, stay shared.
#
#   copy-up.sh <data home>
D=${1:?data home}
cd "$D" || exit 1
t0=$(date +%s%N); n=0; b=0
while IFS= read -r -d '' f; do
  case "$f" in
    ./eidnara/lifecycle/generations/*|./eidnara/harness-closures/*/files/*|./eidnara/host-bootstrap/*) continue ;;
  esac
  cp -p -- "$f" "$f.h704-own" && mv -f -- "$f.h704-own" "$f" || exit 1
  n=$((n + 1)); b=$((b + $(stat -c %s -- "$f")))
done < <(find ./eidnara ./.eidnara-coordination -type f -links +1 -print0)
t1=$(date +%s%N)
echo "copy-up: $n files, $b bytes, $(( (t1 - t0) / 1000000 )) ms; left shared: $(find ./eidnara ./.eidnara-coordination -type f -links +1 | wc -l) files, $(find ./eidnara ./.eidnara-coordination -type f -links +1 -printf '%s\n' | awk '{s+=$1} END {print s+0}') bytes"
