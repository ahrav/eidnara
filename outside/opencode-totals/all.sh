#!/bin/sh
# One repetition of every row on one release: all.sh <dir with the opencode binary> <release> <rep>
# Run from the repository root with the plugin bundle, the native addon and the daemon's
# direct-host fixture built; EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN names the fixture.
set -eu
here=$(dirname "$0")
bun "$here/run.ts" --opencode "$1" --label "$2" --rep "$3" --rows plain --out "$here/records"
bun "$here/run.ts" --opencode "$1" --label "$2" --rep "$3" \
    --rows eidnara,served,sensitivity,frozen,carriers,covered --out "$here/records"
