#!/usr/bin/env bash
# The outside seat h453: runs every test of one test binary of the daemon alone, each with EIDNARA_OP_HISTORY set to
# a file of its own, so that the reader tells which standing tests of the tree reach a situation.
# Usage: sweep.sh <test binary> <directory for the records> [jobs]
set -u
binary="$(realpath "${1:?a test binary}")"
out="${2:?a directory for the records}"
jobs="${3:-24}"
here="$(cd "$(dirname "$0")" && pwd)"
mkdir -p "$out"
cd "$here/../crates/daemon" || exit 1
"$binary" --list 2>/dev/null | grep ': test$' | sed 's/: test$//' > "$out/tests.txt"
export binary out
run_one() {
  name="$1"
  file="$(printf '%s' "$name" | tr -c 'A-Za-z0-9_.-' '_')"
  EIDNARA_OP_HISTORY="$out/$file.history" "$binary" --exact "$name" --test-threads=1 > "$out/$file.log" 2>&1
  printf '%s\t%s\n' "$name" "$?" >> "$out/exits.tsv"
}
export -f run_one
xargs -a "$out/tests.txt" -P "$jobs" -I{} bash -c 'run_one "$@"' _ {}
printf 'tests=%s nonzero_exits=%s\n' "$(wc -l < "$out/tests.txt")" "$(awk -F'\t' '$2 != 0' "$out/exits.tsv" | wc -l)"
