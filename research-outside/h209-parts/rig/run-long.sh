#!/bin/bash
# Seat h209: one long cell (stated tokens by the request's bytes). usage: run-long.sh <n> <harness> <kind> <arm> <label> [more cell.ts arguments]
set -u
SCR=${H209_SCRATCH:?a scratch directory of your own}
n=$1; harness=$2; kind=$3; arm=$4; label=$5; shift 5
tmp=$SCR/c/$n
out=$SCR/$label/$harness-$kind-$arm
rm -rf "$out" "$tmp"; mkdir -p "$tmp" "$out" "$SCR/home"
cd "$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
exec env -i PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin:${H209_OPENCODE_BIN:-$HOME/.local/bin} HOME=$SCR/home XDG_CACHE_HOME=${XDG_CACHE_HOME:-$HOME/.cache} TMPDIR=$tmp LANG=C.UTF-8 \
  bun research-outside/h209-parts/rig/cell.ts --harness "$harness" --kind "$kind" --arm "$arm" --out "$out" --port $((23000 + n * 10)) --content $SCR/content "$@" > "$out/stdout.log" 2>&1
