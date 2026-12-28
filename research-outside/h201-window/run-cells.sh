#!/bin/sh
# Seat h201: runs the cells of a list, some at a time. Each line of the list: harness arm window rules turns [more flags].
#   sh research-outside/h201-window/run-cells.sh <list> <runs dir> <scratch for temporaries> <how many at a time>
# Run from the repository's root with /opt/node/line-24/bin first on PATH.
list="$1"; runs="$2"; scratch="$3"; jobs="${4:-12}"
mkdir -p "$runs" "$scratch"
grep -v '^#' "$list" | grep . | xargs -P "$jobs" -L 1 sh -c '
  runs="$0"; scratch="$1"; harness="$2"; arm="$3"; window="$4"; rules="$5"; turns="$6"; shift 6
  name="$harness-$arm-w$window-r$rules$(echo "$*" | tr -c "a-zA-Z0-9\n" "-" | sed "s/-*$//")"
  TMPDIR="$scratch" timeout 1500 bun research-outside/h201-window/cell.ts --harness "$harness" --arm "$arm" \
    --window "$window" --rules "$rules" --turns "$turns" --out "$runs/$name" "$@" > "$runs/$name.log" 2>&1
  echo "$name exit $?"
' "$runs" "$scratch"
