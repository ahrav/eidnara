#!/bin/bash
# Runs the daemon's unit tests and six of its integration suites twice each, one behind the other: as the default
# branch behaves, and with the prototype of the Kernel's unowned_evidence on (EIDNARA_H273_RELEASE). Outside seat h273.
cd /data/tsw/checkout/crates/daemon || exit 1
out=/data/tsw/tmp/h273.X9a2w6/suites
mkdir -p "$out"
deps=/data/tsw/checkout/target/debug/deps
for bin in daemon-27aad867b4a70b2b capture_clock-1b583be2b69828db claim_sources-269aebd83349aa8a harness_sources-abab395a6a601785 memory_reviewer_settlement-f34b0313059dadc9 search_lifecycle_owner-26522d4f4809e138 workspace_lifecycle-8dbcddffc7694509; do
    name=${bin%-*}
    timeout 1200 "$deps/$bin" > "$out/$name.tip.log" 2>&1
    echo "$name tip exit $?" >> "$out/exits.txt"
    EIDNARA_H273_RELEASE=1 timeout 1200 "$deps/$bin" > "$out/$name.release.log" 2>&1
    echo "$name release exit $?" >> "$out/exits.txt"
done
echo done > "$out/done"
