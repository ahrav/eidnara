#!/usr/bin/env bash
# Builds and tests the product on the platform that this runs on. The ARM64 jobs
# of `ci.yml` call it. On x64 the jobs beside those two hold the same work.
#
#   scripts/ci-platform.sh            every part, in order
#   scripts/ci-platform.sh <part>...  these parts
#
# A failed part stops no other one: the script ends with 1 behind the last, and
# names each that failed. `ci-platform-tests.txt` lists the tests by name.
set -euo pipefail
cd "$(dirname "${BASH_SOURCE[0]}")/.."

PARTS=(tools package installed addon end-to-end crates repeated tests)
LIST=scripts/ci-platform-tests.txt
LOCK=release/production-inputs.lock.json
# One set of packages and features, so that every test shares one daemon library.
WORKSPACE=(--workspace --all-features --locked)
tools="$PWD/target/ci-platform"
examples="$PWD/target/debug/examples"
# Ends the script on a machine that the table of platforms does not hold.
payload=$(bun scripts/platform-table.ts --host)
payload="$PWD/$payload"
target=${payload##*/host-}
mkdir -p "$tools"

export PATH="$tools/opencode/bin:$PATH"
export EIDNARA_DIRECT_HOST_FIXTURE_BIN="$examples/direct_host_fixture"
export EIDNARA_TEST_SEEDER_BIN="$examples/test_seeder"
export EIDNARA_E2E_DIRECT_HOST_FIXTURE_BIN="$examples/direct_host_fixture"
export EIDNARA_E2E_EVAL_RUNNER_BIN="$examples/eval_runner"
export EIDNARA_E2E_SEARCH_ADMISSION_RECORDS_BIN="$examples/search_admission_records"
export EIDNARA_E2E_PAYLOAD_DIR="$payload" EIDNARA_HOST_TEST_PAYLOAD_DIR="$payload"
# A test that lacks its addon or its harness fails instead of skipping itself.
export EIDNARA_SHM_NATIVE_CLAIMED_TARGET=1 EIDNARA_E2E_REQUIRE_PI=1

# The names that the list holds for one kind.
listed() { awk -v kind="$1" '$1 == kind { print $2 }' "$LIST"; }

# The tests that the list keeps to another platform, each with its reason.
elsewhere() { awk -v target="$target" '$1 == "only" && $2 != target { $1 = $2 = ""; print substr($0, 3) }' "$LIST"; }

# The npm package of a harness, in the version that the lock pins.
pinned() { jq -er ".harnesses.$1 | \"\\(.package)@\\(.version)\"" "$LOCK"; }

nextest() { cargo nextest run --profile ci "${WORKSPACE[@]}" "$@"; }

# The filter of nextest for the tests of these names.
named() {
  local filter
  printf -v filter 'test(=%s) | ' "$@"
  echo "${filter% | }"
}

part_tools() {
  bun install --frozen-lockfile
  npm install -g --prefix "$tools/opencode" "$(pinned opencode)"
  npm install -g --prefix "$tools/pi" --ignore-scripts "$(pinned pi)"
}

# The programs that the tests start, built ahead of them.
examples() {
  cargo build "${WORKSPACE[@]}" --example direct_host_fixture --example test_seeder \
    --example eval_runner --example search_admission_records --example local_embeddings_host
}

part_package() {
  bun run --cwd packages/shm-native build
  examples
  # Last, since a build of the tests leaves another daemon in its place.
  cargo build -p daemon --bin eidnara-host --locked
  bun run inputs:fetch
  bun run payload:dev
  bun run smoke:tarballs
  nextest --test payload_local_embeddings --run-ignored only --test-threads 1
}

part_installed() {
  export EIDNARA_OPENCODE_CLOSURE_RUNTIME_ROOT="$tools/opencode/lib/node_modules/opencode-ai/bin"
  export EIDNARA_PI_CLOSURE_INSTALL_ROOT="$tools/pi/lib"
  EIDNARA_PI_CLOSURE_RUNTIME_ROOT=$(dirname "$(command -v node)")
  export EIDNARA_PI_CLOSURE_RUNTIME_ROOT
  local names found
  mapfile -t names < <(listed installed)
  local choice=(--test lifecycle_cli --test harness_closure --run-ignored only -E "$(named "${names[@]}")")
  # A name that matches no test takes nothing from a run that passes.
  found=$(cargo nextest list "${WORKSPACE[@]}" "${choice[@]}" --message-format json |
    jq -r '."rust-suites"[].testcases | to_entries[] | select(.value."filter-match".status == "matches") | .key')
  diff <(printf '%s\n' "${names[@]}" | sort) <(sort <<<"$found") || {
    echo "the list and the tests that are compiled here differ, as shown" >&2
    return 1
  }
  nextest "${choice[@]}" --test-threads 1
}

part_addon() {
  bun run --cwd packages/shm-native build
  examples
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
  examples
  bun run --cwd packages/opencode-plugin build
  bun run --cwd packages/e2e-tests ensure:pi-dist
  local status=0 file log="$tools/end-to-end.log"
  for file in $(listed end-to-end); do
    (cd packages/e2e-tests && bun test --timeout 600000 "$file") 2>&1 | tee "$log" || status=1
    # A file that lacks what it needs can skip each of its tests, and passes.
    grep -Eq '^ *[1-9][0-9]* pass$' "$log" || {
      echo "no test passed in $file" >&2
      status=1
    }
  done
  return "$status"
}

part_crates() {
  local crates=() name
  for name in $(listed crate); do crates+=(-p "$name"); done
  cargo nextest run --profile ci --all-features --locked "${crates[@]}"
}

# A weakened order of memory shows in some runs alone, and best in a release build.
part_repeated() {
  local names
  mapfile -t names < <(listed repeated)
  # nextest 0.9.143 ends with the status of the last of the 200 alone, so the
  # first that fails has to be the last.
  cargo nextest run --release --profile ci -p shm-transport --all-features --locked \
    --stress-count 200 --fail-fast --status-level fail -E "$(named "${names[@]}")"
}

part_tests() {
  local targets=() name status=0 empty but
  examples
  for name in $(listed test); do targets+=(--test "$name"); done
  # A file that is compiled for another platform alone builds to a binary with no
  # test in it, and a run of that binary passes.
  empty=$(cargo nextest list "${WORKSPACE[@]}" "${targets[@]}" --message-format json |
    jq -r '."rust-suites"[] | select(.testcases == {}) | ."binary-id"')
  if [ -n "$empty" ]; then
    echo "no test on this platform: ${empty//$'\n'/, }" >&2
    status=1
  fi
  but=$(elsewhere | awk '{ printf " and not test(=%s)", $1 }')
  nextest "${targets[@]}" -E "all()$but" || status=1
  return "$status"
}

if [ "${1:-}" = --one ]; then
  "part_$2"
  exit
fi

free() { df -m --output=avail . | tail -n 1 | tr -d ' '; }
memory() { awk '/MemAvailable/ { print int($2 / 1024) }' /proc/meminfo; }

echo "$(uname -srm), $(getconf GNU_LIBC_VERSION), pages of $(getconf PAGESIZE) bytes, $(nproc) processors, $(memory) MB of memory and $(free) MB of disk free"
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
  table+=$'\n'"| $part | $result | $(((SECONDS - start + 30) / 60)) | $(free) | $(memory) |"
done
{
  printf '%s\n\n' "$table"
  elsewhere | sed "s/ /: /; s/^/- not run on $target: /"
} | tee -a "${GITHUB_STEP_SUMMARY:-/dev/null}"
if [ ${#failed[@]} -gt 0 ]; then
  echo "failed: ${failed[*]}" >&2
  exit 1
fi
