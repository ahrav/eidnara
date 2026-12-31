#!/bin/bash
# round2.sh: the second commit of the prototype against the tip, one run at a time.
S=/data/tsw/tmp/h420-73783g
cd "$S" || exit 1
TIP=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
Q=27c98e0cc4d70053c94117f4575f04bb54159979f3398cc9782babecc7917303
./fresh.sh ft1 "$S/host.sh" "$S/payload" "$TIP"
./fresh.sh fq1 "$S/host-proto2.sh" "$S/payload-proto2" "$Q"
./cmp.sh cq2 "$S/host-proto2.sh" "$S/payload-proto2" "$Q"
HOSTSH="$S/host-proto2.sh" EID_HOST="$S/host-proto2.sh" PAYLOAD="$S/payload-proto2" PDIGEST="$Q" APAR=2 ./scenario.sh s2q 2000 8000 5 20 0 15
rm -rf "$S/s2q/eidnara/lifecycle/generations"
HOSTSH="$S/host-proto2.sh" EID_HOST="$S/host-proto2.sh" PAYLOAD="$S/payload-proto2" PDIGEST="$Q" APAR=1 ./scenario.sh s1q 2000 2000 5 20 2 12
rm -rf "$S/s1q/eidnara/lifecycle/generations"
echo "round2 done"
