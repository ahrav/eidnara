#!/bin/bash
# fill.sh <root> <label> <dir> <unmapped id> seed|days: the life of one workspace before the walk, the same for A and
# B: "seed" is the gateway's seeding road (seed.sh), "days" the scripted sessions of both harnesses. The sessions
# standup, gone and late and the OpenCode title day-1-oc have the same id in every workspace; late ends before a model
# has read its typed rule, so its messages wait.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; label="$2"; dir="$3"; unmapped="$4"; part="$5"
export H287_PIDAY="$TOOLS/piday-extract.ts"
if [ "$part" = seed ]; then
  "$TOOLS/seed.sh" "$root" "$label" "$dir" "$unmapped"
else
  "$TOOLS/day.sh" "$root" "$label" "$dir" pi "$label-day-1" "$SCR/fx/pi-day-1w.json"
  "$TOOLS/day.sh" "$root" "$label" "$dir" oc day-1-oc "$SCR/fx/oc-day-1.json"
  "$TOOLS/day.sh" "$root" "$label" "$dir" pi "$label-day-2" "$SCR/fx/pi-day-2w.json"
  "$TOOLS/day.sh" "$root" "$label" "$dir" pi standup "$SCR/fx/pi-standup.json"
  "$TOOLS/day.sh" "$root" "$label" "$dir" pi gone "$SCR/fx/pi-gone.json"
  "$TOOLS/day.sh" "$root" "$label" "$dir" pi late "$SCR/fx/pi-late.json"
fi
