#!/bin/sh
# Seat h428: one cell of mem-pi.ts under an environment of its own. run-cell.sh <scratch> <cell> <tag> <L|U> <idle seconds, comma list> <fixture binary> [<commit>]
# H428_RIG names another rig of this directory (mem-gateway.ts, with H428_GATEWAY the `eidnara-host` to start), H428_OUT another directory for the reports.
# The cell's HOME, TMPDIR and data root stand below <scratch>/<cell>; the cell's directory is removed behind the run, the reports stay in <scratch>/out.
S="$1"; CELL="$2"; TAG="$3"; ARM="$4"; IDLE="$5"; FIXTURE="$6"; COMMIT="${7:-}"
ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
mkdir -p "$S/$CELL/home" "$S/${H428_OUT:-out}"
cd "$ROOT" || exit 1
env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin HOME="$S/$CELL/home" TMPDIR="$S/$CELL" \
    H428_MEMSCAN="$S/memscan" H428_GATEWAY="${H428_GATEWAY:-}" H428_IDLE="$IDLE" H428_FIXTURE="$FIXTURE" H428_COMMIT="$COMMIT" H428_ACTS="${H428_ACTS:-}" H428_BENCH_STEPS="${H428_BENCH_STEPS:-60}" H428_BIG_TOKENS="${H428_BIG_TOKENS:-4000}" H428_RESULT_TOKENS="${H428_RESULT_TOKENS:-600}" H428_DAEMON_ENV="${H428_DAEMON_ENV:-}" H428_WINDOW="${H428_WINDOW:-30000}" \
    timeout 900 bun "outside/h428/rig/${H428_RIG:-mem-pi.ts}" "$TAG" "$S/${H428_OUT:-out}" "$ARM" > "$S/${H428_OUT:-out}/run-$ARM-$TAG.log" 2>&1
echo "exit $?" >> "$S/${H428_OUT:-out}/run-$ARM-$TAG.log"
rm -rf "$S/$CELL"
