#!/bin/bash
# round4.sh: the prototype with the shard syncs grouped, one run at a time: the comparison twice, two deletes at once,
# the heavier neighbour, the delete of 8,000 beside a reading neighbour, and the delete right behind a creation.
S=/data/tsw/tmp/h420-73783g
cd "$S" || exit 1
Q=6089ecd4ad54d411166b27037e70125f87febe156749746e7af336a87d692934
H="$S/host-proto4.sh"; P="$S/payload-proto4"
./cmp.sh cs1 "$H" "$P" "$Q"
./cmp.sh cs2 "$H" "$P" "$Q"
HOSTSH="$H" EID_HOST="$H" PAYLOAD="$P" PDIGEST="$Q" ./c1.sh c1s 1500
HOSTSH="$H" EID_HOST="$H" PAYLOAD="$P" PDIGEST="$Q" APAR=1 ./scenario.sh s3s 2000 2000 50 200 8 10
rm -rf "$S/s3s/eidnara/lifecycle/generations"
HOSTSH="$H" EID_HOST="$H" PAYLOAD="$P" PDIGEST="$Q" APAR=2 ./scenario.sh s2s 2000 8000 5 20 0 15
rm -rf "$S/s2s/eidnara/lifecycle/generations"
./fresh.sh fs1 "$H" "$P" "$Q"
echo "round4 done"
