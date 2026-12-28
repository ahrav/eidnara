#!/bin/sh
# Seat h213: runs the cells of a list, some at a time. Each line of the list: name harness plan [more flags].
#   sh research-outside/h213-switch/run-cells.sh <list> <runs dir> <scratch for temporaries> <how many at a time>
# Run from the repository's root with /opt/node/line-24/bin first on PATH.
list="$1"; runs="$2"; scratch="$3"; jobs="${4:-12}"
mkdir -p "$runs" "$scratch"
grep -v '^#' "$list" | grep . | xargs -P "$jobs" -L 1 sh -c '
  runs="$0"; scratch="$1"; name="$2"; harness="$3"; plan="$4"; shift 4
  TMPDIR="$scratch" timeout 1500 bun research-outside/h213-switch/cell.ts --harness "$harness" --plan "$plan" \
    --name "$name" --out "$runs/$name" "$@" > "$runs/$name.log" 2>&1
  echo "$name exit $?"
' "$runs" "$scratch"
