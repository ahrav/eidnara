#!/bin/sh
# Outside seat h392: the run of record. Every round of both case directories on each provider, the rounds on the
# tree's twelve planted defects and on the seat's ten, and the two lanes on a real build, one part behind the other.
# usage: run-all.sh <name of the records' directory>
# The records go to /data/tsw/tmp/h392.HC42rX/<name>. The test programs are those that these commands name, built
# from the checkout's commit before the run:
#   cargo test --locked -p portable-conformance --test outside_h392 --test outside_h392_faults --no-run
#   cargo test --locked -p daemon --test portable_build --test portable_gateway --no-run
# Each daemon runs under a data root of its run's own in the temporary directory, with a configuration directory of
# its own (the checkout's build) or with none and no HOME (the pinned build).
name="$1"
out="/data/tsw/tmp/h392.HC42rX/$name"
here=/home/tsw/research/outside
conformance=/data/tsw/checkout/target/debug/deps/outside_h392-91832445fef2da81
mkdir -p "$out/logs"
stamp() { echo "$(date -u +%H:%M:%S) $1" >> "$out/logs/parts.txt"; }

stamp "in memory: the scripted providers and the client"
for pair in scripted:release scripted-both:release client:release scripted-write:version-2; do
  H392_OUT="$out" H392_PROVIDER="${pair%%:*}" H392_DIR="${pair##*:}" \
    PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin \
    "$conformance" --exact h392_rounds_on_a_provider_of_this_crate --nocapture \
    > "$out/logs/${pair%%:*}.${pair##*:}.log" 2>&1 &
done
wait
stamp "in memory: the planted defects of the tree and of the seat"
"$here/run-planted.sh" "$name"
"$here/run-faults.sh" "$name"
stamp "the checkout's build, the release's directory"
"$here/run-tip.sh" release 24 "$name"
stamp "the checkout's build, version 2's directory"
"$here/run-tip.sh" version-2 24 "$name"
stamp "the checkout's build behind the contract crate's client, the release's directory"
H392_THROUGH=client "$here/run-tip.sh" release 24 "$name"
stamp "the pinned build of release 1, the release's directory"
"$here/run-pinned.sh" 24 "$name"
stamp "the lane on the checkout's build, one place"
H392_LANE=one-place EIDNARA_TEST_SEEDER_BIN=/data/tsw/checkout/target/debug/examples/test_seeder \
  PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin \
  /data/tsw/checkout/target/debug/deps/portable_build-cd4305a6326b726b \
  --exact outside_h392::h392_each_shared_case_keeps_its_result_under_every_change_on_a_real_build --nocapture \
  > "$out/logs/lane.one-place.log" 2>&1
stamp "the lane on the checkout's build, every place"
H392_LANE=every-place EIDNARA_TEST_SEEDER_BIN=/data/tsw/checkout/target/debug/examples/test_seeder \
  PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin \
  /data/tsw/checkout/target/debug/deps/portable_build-cd4305a6326b726b \
  --exact outside_h392::h392_each_shared_case_keeps_its_result_under_every_change_on_a_real_build --nocapture \
  > "$out/logs/lane.every-place.log" 2>&1
stamp "done"
