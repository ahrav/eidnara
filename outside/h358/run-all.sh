#!/bin/sh
# Outside seat h358 (explore, system; O4.4): every run of the table, from the root of a checkout of the seat's branch.
# It needs the two test binaries and the test seeder built first:
#   cargo test --locked -p portable-conformance --test outside_h358 --no-run
#   cargo test --workspace --all-features --locked --test portable_build --no-run
#   cargo build --locked --workspace --all-features --example test_seeder
# Usage: run-all.sh <out dir> <scratch dir>   (the scratch directory: short, the caller's own, on a disk)
set -eu
here=$(cd "$(dirname "$0")" && pwd)
out=$1
scratch=$2
suite=$(ls -t target/debug/deps/outside_h358-* | grep -v '\.d$' | head -1)
build=$(pwd)/$(ls -t target/debug/deps/portable_build-* | grep -v '\.d$' | head -1)
seeder=$(pwd)/target/debug/examples/test_seeder
mkdir -p "$out" "$scratch/t" "$scratch/p"
line() { grep -e '^h358 ' -e 'panicked' -e 'FAILED' | sed "s|$out/||"; }

# 1. The release's directory under each offer, on the scripted providers, the real build and the pinned build.
"$here/run-scripted.sh" "$suite" "$out" | line
"$here/run-real.sh" "$build" "$seeder" "$out" "$scratch/t" | line
"$here/run-pinned.sh" "$suite" "$out" "$scratch/p" | line
# 2. The same behind a first Bind of version 1, which classes a case that needs a source of version 1 alone.
H358_FIRST=1 "$here/run-scripted.sh" "$suite" "$out" .first | line
H358_FIRST=1 "$here/run-real.sh" "$build" "$seeder" "$out" "$scratch/t" .first | line
# 3. Every mixed assignment of versions 1 and 2 to the gateways of each case of the release's directory.
for provider in scripted-both scripted-memory-both; do
  H358_PROVIDER=$provider H358_MIX=1 H358_OUT="$out/$provider.mixes" "$suite" h358_run --exact --nocapture 2>&1 | line
done
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_MIX=1 H358_OUT="$out/real.mixes" \
  "$build" outside_h358::h358_run_on_a_real_build --exact --nocapture 2>&1 | line
# 4. Version 2's directory as it stands, and restated under version 1.
for provider in scripted-both scripted-write scripted-memory-both; do
  H358_PROVIDER=$provider H358_CASES=v2 H358_OUT="$out/$provider.v2dir" "$suite" h358_run --exact --nocapture 2>&1 | line
  H358_PROVIDER=$provider H358_CASES=v2 H358_OF=2 H358_OFFER=1 H358_BOUND=1 H358_OUT="$out/$provider.v2dir-as-1" \
    "$suite" h358_run --exact --nocapture 2>&1 | line
done
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES=v2 H358_OUT="$out/real.v2dir" \
  "$build" outside_h358::h358_run_on_a_real_build --exact --nocapture 2>&1 | line
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES=v2 H358_OF=2 H358_OFFER=1 H358_BOUND=1 \
  H358_OUT="$out/real.v2dir-as-1" "$build" outside_h358::h358_run_on_a_real_build --exact --nocapture 2>&1 | line
# 5. The real build told a caution and a hide through the product's commit route (the device of the seat h335), as the
#    files stand and under version 2 behind a first Bind of version 1.
told() { # offer bound first label
  TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_OFFER=$1 H358_BOUND=$2 H358_FIRST=$3 H358_OUT="$out/real-told.$4" \
    "$build" outside_h358::h358_run_on_a_real_build_that_is_told_a_caution_and_a_hide --exact --nocapture 2>&1 | line
}
told 1 '' '' offer-1
told 1 '' 1 offer-1.first
told 2 2 1 offer-2.first
told 1,2 2 1 offer-1-2.first
# 6. The four files of a hide and a caution as case files of their own, restated under version 2 behind a first Bind of
#    version 1 (outside/h358/cases, written by the test h358_write_cases), and the delayed search of shared case 2 with
#    memory itself behind (outside/h358/cases-stale).
for provider in scripted-both scripted-1; do
  H358_PROVIDER=$provider H358_CASES="$here/cases" H358_OUT="$out/$provider.cases-under-2" "$suite" h358_run --exact --nocapture 2>&1 | line
done
for provider in scripted-lagging scripted-both; do
  H358_PROVIDER=$provider H358_CASES="$here/cases-stale" H358_OUT="$out/$provider.cases-stale" "$suite" h358_run --exact --nocapture 2>&1 | line
done
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES="$here/cases" H358_OUT="$out/real.cases-under-2" \
  "$build" outside_h358::h358_run_on_a_real_build --exact --nocapture 2>&1 | line
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES="$here/cases" H358_OUT="$out/real-told.cases-under-2" \
  "$build" outside_h358::h358_run_on_a_real_build_that_is_told_a_caution_and_a_hide --exact --nocapture 2>&1 | line
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES="$here/cases-stale" H358_OUT="$out/real.cases-stale" \
  "$build" outside_h358::h358_run_on_a_real_build --exact --nocapture 2>&1 | line
# 7. The told real build once more: the four restated files under each of the product's two other hiding events (the
#    device files `contradict` where `SHARED_CASE_MATRIX_HIDE` names none), and every mixed assignment.
for event in explicit_reject quarantine; do
  SHARED_CASE_MATRIX_HIDE=$event TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES="$here/cases" \
    H358_OUT="$out/real-told.cases-under-2.hide-by-$event" \
    "$build" outside_h358::h358_run_on_a_real_build_that_is_told_a_caution_and_a_hide --exact --nocapture 2>&1 | line
done
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_MIX=1 H358_OUT="$out/real-told.mixes" \
  "$build" outside_h358::h358_run_on_a_real_build_that_is_told_a_caution_and_a_hide --exact --nocapture 2>&1 | line
# 8. A probe of the seat's own (outside/h358/cases-own): a principal's own note under a caution and behind a hide, under
#    version 2 behind a first Bind of version 1. The told real build files the disposition on a route of the owner's name.
for provider in scripted-both; do
  H358_PROVIDER=$provider H358_CASES="$here/cases-own" H358_OUT="$out/$provider.cases-own" "$suite" h358_run --exact --nocapture 2>&1 | line
done
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES="$here/cases-own" H358_OUT="$out/real.cases-own" \
  "$build" outside_h358::h358_run_on_a_real_build --exact --nocapture 2>&1 | line
TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES="$here/cases-own" H358_OUT="$out/real-told.cases-own" \
  "$build" outside_h358::h358_run_on_a_real_build_that_is_told_a_caution_and_a_hide --exact --nocapture 2>&1 | line
for event in explicit_reject quarantine; do
  SHARED_CASE_MATRIX_HIDE=$event TMPDIR=$scratch/t EIDNARA_TEST_SEEDER_BIN=$seeder H358_CASES="$here/cases-own" \
    H358_OUT="$out/real-told.cases-own.hide-by-$event" \
    "$build" outside_h358::h358_run_on_a_real_build_that_is_told_a_caution_and_a_hide --exact --nocapture 2>&1 | line
done
