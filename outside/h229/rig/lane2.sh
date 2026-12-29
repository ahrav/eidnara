#!/bin/bash
# One lane of seat h229's walk: bash lane.sh <lane> <port> <spec>... ; a spec is "harness variant phases [suffix [root [BAD]]]", words joined by ":".
S=/data/tsw/tmp/h229.nEBdg8
lane=$1; port=$2; shift 2
cd $S/rig || exit 9
for spec in "$@"; do
  IFS=: read -r harness variant phases suffix root bad <<< "$spec"
  echo "$(date -u +%T) lane $lane starts: $spec"
  if [ -n "$root" ]; then export CELL_ROOT=$root; else unset CELL_ROOT; fi
  if [ -n "$bad" ]; then export BAD_SUMMARY=1; else unset BAD_SUMMARY; fi
  case "$root" in *negcolon) export NEG=colon;; *neglist) export NEG=list;; *) unset NEG;; esac
  timeout 900 /usr/bin/bun cell.ts "$lane" "$port" "$harness" "$variant" "$phases" $suffix
  echo "$(date -u +%T) lane $lane ended: $spec (exit $?)"
done
echo "LANE-DONE $(date -u +%T)"
