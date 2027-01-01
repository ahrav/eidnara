#!/bin/sh
# Outside seat h485: every published case file of the conformance crate, and the seat's own three, against the scripted
# provider under each way of keeping a copy of the host's records (H485_INDEX, read in src/scripted.rs). Run from the
# root of the checkout; writes one file a trial into outside/h485/records/ and prints the table's lines.
set -eu
cargo build --locked -p portable-conformance --example h485_table
out=outside/h485/records
mkdir -p "$out"
for trial in published \
  ref-disposable ref-disposable-orders-kept \
  ref-deleted-returns ref-retired-order-forgotten \
  ref-changed-old-fields ref-changed-union-fields ref-changed-old-revision \
  ref-principal-forgotten ref-project-lost ref-found-on-a-lost-binding ref-current \
  rec-kept rec-kept-until-restart rec-old-fields-kept rec-old-fields-behind-restart \
  rec-stale-behind-restart rec-stale-when-behind
do
  value=$trial
  [ "$trial" = published ] && value=
  H485_INDEX=$value H485_CASES=$PWD/outside/h485/cases ./target/debug/examples/h485_table > "$out/$trial.tsv"
  grep "	SUM	" "$out/$trial.tsv"
done
for probe in cases-behind-references cases-behind-records cases-stale-records-behind-a-restart
do
  H485_INDEX= H485_CASES=$PWD/outside/h485/$probe ./target/debug/examples/h485_table > "$out/$probe.txt" 2>&1 || true
  grep -v "	fixtures" "$out/$probe.txt"
done
# What a host is answered behind a restart, on the provider that kept its references and on the one that dropped them.
for trial in published ref-disposable
do
  value=$trial
  [ "$trial" = published ] && value=
  H485_INDEX=$value H485_CASES=$PWD/outside/h485/cases-lost-copy ./target/debug/examples/h485_table \
    | grep "	h485-cases	" > "$out/cases-lost-copy.$trial.tsv"
  cat "$out/cases-lost-copy.$trial.tsv"
done
