#!/usr/bin/env bash
# The outside seat h453: runs each line of rust-rows.tsv with EIDNARA_OP_HISTORY set to a file of its own, and keeps
# the test's output beside it. Usage: run-rust-rows.sh <directory for the records> [name of one run]
set -u
here="$(cd "$(dirname "$0")" && pwd)"
root="$(cd "$here/.." && pwd)"
out="${1:?a directory for the records}"
shift
only="$*"
mkdir -p "$out"
packages=(-p daemon -p portable-contract -p portable-conformance)
grep -v '^#' "$here/rust-rows.tsv" | while IFS=$'\t' read -r name cases target filter variables; do
  case " $only " in "  ") ;; *" $name "*) ;; *) continue ;; esac
  history="$out/$name.history"
  rm -f "$history"
  assignments=("EIDNARA_OP_HISTORY=$history")
  if [ "$variables" != "-" ]; then assignments+=("$variables"); fi
  ignored=()
  case "$target" in *--ignored*) ignored=(--ignored); target="${target/ --ignored/}";; esac
  started=$(date +%s)
  # shellcheck disable=SC2086
  (cd "$root" && env "${assignments[@]}" cargo test --offline --all-features "${packages[@]}" $target -- \
    "$filter" "${ignored[@]}" --nocapture --test-threads=1) > "$out/$name.log" 2>&1
  status=$?
  lines=0
  if [ -f "$history" ]; then lines=$(wc -l < "$history"); fi
  passed=$(grep -o 'test result: ok. [0-9]* passed' "$out/$name.log" | awk '{sum += $4} END {print sum + 0}')
  printf '%s\t%s\texit=%s\ttests_ok=%s\thistory_lines=%s\tseconds=%s\n' "$name" "$cases" "$status" "$passed" "$lines" \
    "$(( $(date +%s) - started ))" | tee -a "$out/runs.tsv"
done
