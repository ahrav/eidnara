#!/usr/bin/env bash
# Build the product at the checkout's HEAD by the README's Install block (seat h339).
# One build tree: the checkout's own target/. Tarballs go to the scratch directory.
set -u
export PATH="/opt/node/line-24/bin:$PATH"
S=/data/tsw/tmp/h417.vJHEAt
cd /data/tsw/checkout || exit 1
step() {
  local name="$1"; shift
  local t0=$(date +%s)
  echo "== $name: start $(date -u +%H:%M:%S)"
  if "$@" > "$S/logs/build-$name.log" 2>&1; then
    echo "== $name: ok $(( $(date +%s) - t0 ))s"
  else
    echo "== $name: FAILED rc=$? $(( $(date +%s) - t0 ))s"
    echo "$name" > "$S/logs/build.failed"
    return 1
  fi
}
step bun-install bun install --frozen-lockfile || exit 1
step cargo-release cargo build --release -p daemon --bin eidnara-host --locked || exit 1
step shm-native bun run --cwd packages/shm-native build:native || exit 1
step ts-build bun run build || exit 1
step inputs-fetch bun run inputs:fetch || exit 1
step payload-release bun run payload:release || exit 1
pack() {
  for package in shm-native opencode-plugin pi-plugin cli host-linux-x64-gnu; do
    (cd "packages/$package" && npm pack --pack-destination "$S/tarballs") || return 1
  done
}
step npm-pack pack || exit 1
echo "== all done $(date -u +%H:%M:%S)"
touch "$S/logs/build.done"
