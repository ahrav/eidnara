#!/usr/bin/env bash
# The outside seat h453: runs each line of ts-rows.tsv with EIDNARA_OP_HISTORY set to a file of its own, and keeps the
# test's output beside it. Usage: run-ts-rows.sh <directory for the records> [names of runs]
set -u
export PATH="/opt/node/line-24/bin:$PATH"
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
out="${1:?a directory for the records}"
shift
only="$*"
mkdir -p "$out"
grep -v '^#' "$here/ts-rows.tsv" | while IFS=$'\t' read -r name cases file title; do
  case " $only " in "  ") ;; *" $name "*) ;; *) continue ;; esac
  history="$out/$name.history"
  rm -f "$history"
  filter=()
  if [ "$title" != "-" ]; then filter=(-t "$title"); fi
  started=$(date +%s)
  (cd "$root/packages/e2e-tests" && env "EIDNARA_OP_HISTORY=$history" EIDNARA_E2E_REQUIRE_PI=1 \
    bun test "tests/$file" "${filter[@]}" --timeout 900000) > "$out/$name.log" 2>&1 < /dev/null
  status=$?
  lines=0
  if [ -f "$history" ]; then lines=$(wc -l < "$history"); fi
  passed=$(grep -c '^(pass)' "$out/$name.log")
  failed=$(grep -c '^(fail)' "$out/$name.log")
  printf '%s\t%s\texit=%s\tpass=%s\tfail=%s\thistory_lines=%s\tseconds=%s\n' "$name" "$cases" "$status" "$passed" \
    "$failed" "$lines" "$(( $(date +%s) - started ))" | tee -a "$out/runs.tsv"
done
