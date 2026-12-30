#!/bin/sh
# Seat h301: runs the cells of a list, some at a time. Each line of the list: harness arm window [more flags].
#   sh outside/h301/rig/run-cells.sh <list> <runs dir> <scratch for temporaries> <how many at a time> [turns]
# Run from the repository's root with /opt/node/line-24/bin first on PATH.
list="$1"; runs="$2"; scratch="$3"; jobs="${4:-16}"; turns="${5:-100}"
mkdir -p "$runs" "$scratch"
grep -v '^#' "$list" | grep . | xargs -P "$jobs" -L 1 sh -c '
  runs="$0"; scratch="$1"; turns="$2"; harness="$3"; arm="$4"; window="$5"; shift 5
  name="$harness-$arm-w$window"
  TMPDIR="$scratch" timeout 1800 bun outside/h301/rig/cell.ts --harness "$harness" --arm "$arm" \
    --window "$window" --turns "$turns" --out "$runs/$name" "$@" > "$runs/$name.log" 2>&1
  echo "$name exit $?"
' "$runs" "$scratch" "$turns"
