#!/bin/bash
# askall.sh <snapshot>...: the fifty questions of B (zeta) for each snapshot, one asking after another; the first
# snapshot is asked three times (runs i1, i2, i3: the idle spread), every other once (run t1).
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
first="$1"; shift
for run in i1 i2 i3; do "$TOOLS/asksnap.sh" "$first" zeta "$SCR/w/zeta/app" tenant-zeta "$run"; done
for s in "$@"; do "$TOOLS/asksnap.sh" "$s" zeta "$SCR/w/zeta/app" tenant-zeta t1; done
echo "asks-done $(date -u +%T)"
