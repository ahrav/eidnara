#!/bin/bash
# checks-rust.sh: the repository's Rust checks for the seat's second prototype (seat h439): the format check, clippy as
# CI runs it over the two changed packages, their tests, and the plain debug program for the fixture's walks.
S=$(cat ~/research/outside/scratch-path.txt)
cd /data/tsw/checkout || exit 1
for step in "cargo fmt --all -- --check" "cargo clippy -p portable-gateway -p daemon --all-targets --all-features --locked -- -D warnings" "cargo nextest run -p portable-gateway -p portable-contract --all-features --locked" "cargo nextest run -p daemon --all-features --locked --test workspace_lifecycle" "cargo build -p daemon --bin eidnara-host --locked"; do
  t0=$(date +%s)
  echo "== $step: start $(date -u +%H:%M:%S)"
  if $step > "$S/t/step3.log" 2>&1; then echo "== ok $(( $(date +%s) - t0 ))s: $(grep -E 'Summary|Finished' $S/t/step3.log | tail -1)"; else echo "== FAILED rc=$? $(( $(date +%s) - t0 ))s"; tail -40 "$S/t/step3.log"; echo failed > "$S/checks-rust.done"; exit 1; fi
done
echo ok > "$S/checks-rust.done"
