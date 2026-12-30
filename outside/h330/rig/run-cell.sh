#!/bin/sh
# run-cell.sh <scratch> <out> <rig> <tag> <args...>: one cell of the rig <rig>.ts under env -i, with HOME and TMPDIR
# inside the cell's own directory, and the directory removed behind it (H330_KEEP=1 keeps it).
S=$1; OUT=$2; RIG=$3; TAG=$4; shift 4
C="$S/$RIG-$TAG"
mkdir -p "$C/home" "$OUT"
env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:/home/tsw/.local/bin HOME="$C/home" RUSTUP_HOME=/home/tsw/.rustup CARGO_HOME=/home/tsw/.cargo TMPDIR="$C" H330_COMMIT="${H330_COMMIT:-e35d9790b}" H330_FIXTURE="${H330_FIXTURE:-}" timeout 900 bun "outside/h330/rig/$RIG.ts" "$TAG" "$OUT" "$@" > "$OUT/$RIG-$TAG.log" 2>&1
echo "exit=$?" >> "$OUT/$RIG-$TAG.log"
[ "${H330_KEEP:-0}" = 1 ] || rm -rf "$C"
