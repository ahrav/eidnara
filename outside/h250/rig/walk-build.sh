#!/bin/bash
# Seat h250: the README's Install block, step by step, as written. usage: walk-build.sh <cond-dir> [first-step]
# Each step's words go to log/<nn>-<name>.log; log/steps.tsv holds step, exit status, seconds, UTC start.
C=$1; FROM=${2:-1}
source "$C/env.sh"
cd "$C/src" || exit 9
n=0
step() {
  n=$((n+1)); local name=$1; shift
  [ "$n" -lt "$FROM" ] && return 0
  local log; log=$(printf '%s/log/%02d-%s.log' "$C" "$n" "$name")
  local t0; t0=$(date +%s); local at; at=$(date -u +%H:%M:%S)
  printf '$ %s\n' "$*" > "$log"
  bash -c "$*" >> "$log" 2>&1 </dev/null; local rc=$?
  printf '%s\t%s\t%s\t%s\n' "$n-$name" "$rc" "$(( $(date +%s) - t0 ))" "$at" >> "$C/log/steps.tsv"
  if [ "$rc" -ne 0 ]; then echo "STOP at $n-$name exit $rc"; tail -5 "$log"; exit "$rc"; fi
}
step bun-install 'bun install --frozen-lockfile'
step cargo-build 'cargo build --release -p daemon --bin eidnara-host --locked'
step build-native 'bun run --cwd packages/shm-native build:native'
step bun-run-build 'bun run build'
step inputs-fetch 'bun run inputs:fetch'
step payload-release 'bun run payload:release'
step npm-pack 'mkdir -p dist-tarballs
for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
  (cd "packages/$package" && npm pack --pack-destination ../../dist-tarballs)
done'
echo "BUILD DONE"
