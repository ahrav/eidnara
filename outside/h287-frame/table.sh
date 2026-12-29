#!/bin/bash
# table.sh <tokens dir> <snapshot> <snapshot>...: analyze.sh for each snapshot against the one before it, one line a step.
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
tok="$1"; shift; prev=""
for s in "$@"; do
  [ -n "$prev" ] && "$TOOLS/analyze.sh" "$tok" "$prev" "$s"
  prev="$s"
done
