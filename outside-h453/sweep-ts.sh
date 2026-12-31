#!/usr/bin/env bash
# The outside seat h453: runs every test file of packages/e2e-tests/tests that needs no built payload alone, each with
# EIDNARA_OP_HISTORY set to a file of its own. Usage: sweep-ts.sh <directory for the records> [jobs]
set -u
export PATH="/opt/node/line-24/bin:$PATH"
here="$(cd "$(dirname "$0")" && pwd)"
out="${1:?a directory for the records}"
jobs="${2:-4}"
mkdir -p "$out"
cd "$here/../packages/e2e-tests" || exit 1
grep -L PAYLOAD_DIR_ENV tests/*.test.ts | sed 's|^tests/||' > "$out/tests.txt"
export out
run_one() {
  file="$1"
  name="${file%.test.ts}"
  started=$(date +%s)
  EIDNARA_OP_HISTORY="$out/$name.history" timeout --kill-after=15 900 bun test "tests/$file" --timeout 900000 \
    > "$out/$name.log" 2>&1 < /dev/null
  printf '%s\t%s\t%s\n' "$name" "$?" "$(( $(date +%s) - started ))" >> "$out/exits.tsv"
}
export -f run_one
xargs -a "$out/tests.txt" -P "$jobs" -I{} bash -c 'run_one "$@"' _ {}
printf 'files=%s nonzero_exits=%s\n' "$(wc -l < "$out/tests.txt")" "$(awk -F'\t' '$2 != 0' "$out/exits.tsv" | wc -l)"
