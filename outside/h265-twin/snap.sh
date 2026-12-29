#!/bin/bash
# snap.sh <root> <name>: with the daemon stopped, a whole copy of the data root, and its census.
set -euo pipefail
. "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/env.sh"
root="$1"; name="$2"; snap="$SCR/snap/$name"
state="$(host "$root" status 2>/dev/null | jq -r .state || true)"
[ "$state" = stopped ] || { echo "snap: the daemon under $root is $state, not stopped" >&2; exit 1; }
rm -rf "$snap"; mkdir -p "$snap"
cp -a "$SCR/$root" "$snap/root"
"$TOOLS/census.sh" "$snap"
