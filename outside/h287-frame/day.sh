#!/bin/bash
# day.sh <root> <label> <dir> pi|oc <session> <steps file>: one scripted session of a harness in a workspace.
set -uo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; label="$2"; dir="$3"; harness="$4"; session="$5"; steps="$6"
work="$SCR/fill/$root-$label/$harness"; mkdir -p "$work"
cd "$H287_REPO"
if [ "$harness" = pi ]; then
  HOME="${H287_HOME:-$SCR/home}" XDG_DATA_HOME="$SCR/fill/$root-$label/pi-data" timeout 300 bun "${H287_PIDAY:-$TOOLS/piday-extract.ts}" "$SCR/$root/eidnara/run/connection.json" "$dir" "$work" "$session" "$steps" 2>>"$work/$session.err"
else
  HOME="${H287_HOME:-$SCR/home}" timeout 300 bun "$TOOLS/ocday.ts" "$SCR/$root/eidnara/run/connection.json" "$dir" "$work" "$session" "$steps" 2>>"$work/$session.err"
fi
