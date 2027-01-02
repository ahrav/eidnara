#!/usr/bin/env bash
# Builds and tests the product on the platform that this runs on. The ARM64 job
# of `ci.yml` calls it. The jobs of `ci.yml` beside it do the same on x64, each
# with a part of the work.
#
#   scripts/ci-platform.sh            every part, in order
#   scripts/ci-platform.sh <part>...  these parts
#
# A failed part stops no other one: the script ends with 1 behind the last, and
# names each that failed. `ci-platform-tests.txt` lists the tests by name.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

PARTS=(tools daemon rust addon look)
LIST=scripts/ci-platform-tests.txt
# One set of packages and features, so that every test shares one daemon library.
WORKSPACE=(--workspace --all-features --locked)
examples="$PWD/target/debug/examples"
export EIDNARA_DIRECT_HOST_FIXTURE_BIN="$examples/direct_host_fixture"
export EIDNARA_TEST_SEEDER_BIN="$examples/test_seeder"
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$examples/direct_host_fixture"
export EIDNARA_E2E_EVAL_RUNNER_BIN="$examples/eval_runner"
export EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN="$examples/search_admission_records"
# A test that lacks its addon or its harness fails instead of skipping itself.
export EIDNARA_SHM_NATIVE_CLAIMED_TARGET=1 EIDNARA_E2E_REQUIRE_PI=1

# OpenCode from a directory of its own, which `part_tools` fills.
harnesses="$PWD/target/ci-platform/opencode"
export PATH="$harnesses/bin:$PATH"

# The names that the list holds for one kind.
listed() { awk -v kind="$1" '$1 == kind { print $2 }' "$LIST"; }

part_tools() {
  mkdir -p target/ci-platform
  bun install --frozen-lockfile
  npm install -g --prefix "$harnesses" \
    "$(jq -r '.harnesses.opencode | "\(.package)@\(.version)"' release/production-inputs.lock.json)"
  opencode --version
}

part_daemon() {
  cargo build -p daemon --bin eidnara-host --locked
  target/debug/eidnara-host release-info | jq -c .platforms
}

part_rust() {
  cargo build "${WORKSPACE[@]}" --example direct_host_fixture --example test_seeder \
    --example eval_runner --example search_admission_records
  local targets=() name
  for name in $(listed test); do targets+=(--test "$name"); done
  # A file that is compiled for another platform alone builds to a binary with no
  # test in it, and a run of that binary passes.
  cargo nextest list "${WORKSPACE[@]}" "${targets[@]}" --message-format json |
    jq -r '."rust-suites"[] | "\(.testcases | length) \(."binary-id")"' | sort -n |
    tee target/ci-platform/counts.txt
  local status=0
  if grep '^0 ' target/ci-platform/counts.txt; then
    echo "these listed test targets hold no test on this platform" >&2
    status=1
  fi
  cargo nextest run --profile ci "${WORKSPACE[@]}" "${targets[@]}" || status=1
  local crates=()
  for name in $(listed crate); do crates+=(-p "$name"); done
  cargo nextest run --profile ci --all-features --locked "${crates[@]}" || status=1
  return "$status"
}

part_addon() {
  bun run --cwd packages/shm-native build:native
  bun run --cwd packages/shm-native build:js
  cargo build -p host-runtime --example local_embeddings_host --locked
  export EIDNARA_REAL_HOST_BIN="$examples/local_embeddings_host" EIDNARA_REQUIRE_REAL_HOST=1
  local status=0 script
  for script in test test:capability:bun test:node test:capability:node; do
    bun run --cwd packages/shm-native "$script" || status=1
  done
  bun run --cwd packages/opencode-plugin test:native || status=1
  bun run --cwd packages/pi-plugin test:native || status=1
  return "$status"
}

part_end-to-end() {
  bun run --cwd packages/opencode-plugin build
  bun run --cwd packages/e2e-tests ensure:pi-dist
  local status=0 file
  for file in $(listed end-to-end); do
    (cd packages/e2e-tests && bun test --timeout 600000 "$file") || status=1
  done
  return "$status"
}

part_look() {
  scripts/ci-platform-look.sh
}

usage() {
  df -m --output=avail . | tail -1 | tr -d ' '
  awk '/MemAvailable/ { print int($2 / 1024) }' /proc/meminfo
}

if [ "${1:-}" = --one ]; then
  "part_$2"
  exit
fi

uname -srm
getconf GNU_LIBC_VERSION
nproc
free -m
df -h .

table="| part | result | minutes | disk free, MB | memory free, MB |"$'\n'"| --- | --- | --- | --- | --- |"
failed=()
[ $# -gt 0 ] || set -- "${PARTS[@]}"
for part in "$@"; do
  echo "::group::$part"
  start=$SECONDS result=passed
  # A process of its own, since bash does not end a function at its first failed
  # command where the caller asks for its status.
  "$BASH" scripts/ci-platform.sh --one "$part" || { result=failed failed+=("$part"); }
  echo "::endgroup::"
  mapfile -t free < <(usage)
  row="| $part | $result | $(((SECONDS - start + 30) / 60)) | ${free[0]} | ${free[1]} |"
  echo "$row"
  table+=$'\n'"$row"
done
printf '%s\n' "$table" | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
if [ ${#failed[@]} -gt 0 ]; then
  echo "failed: ${failed[*]}" >&2
  exit 1
fi
