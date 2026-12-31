#!/bin/bash
# round3.sh: the branch's last commit against the tip, one run at a time: the comparison, the delete right behind a
# creation, a heavier neighbour (50 Finds, 200 Reads, 8 puts a second) on both builds, and two deletes at once.
S=/data/tsw/tmp/h420-73783g
cd "$S" || exit 1
TIP=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
R=835c2115ae54e80e7ed9ce713cb88a87439131a039e3949b2f9fc41c40fc0fe4
./cmp.sh cr1 "$S/host-proto3.sh" "$S/payload-proto3" "$R"
./fresh.sh fr1 "$S/host-proto3.sh" "$S/payload-proto3" "$R"
APAR=1 ./scenario.sh s3 2000 2000 50 200 8 10
rm -rf "$S/s3/eidnara/lifecycle/generations"
HOSTSH="$S/host-proto3.sh" EID_HOST="$S/host-proto3.sh" PAYLOAD="$S/payload-proto3" PDIGEST="$R" APAR=1 ./scenario.sh s3r 2000 2000 50 200 8 10
rm -rf "$S/s3r/eidnara/lifecycle/generations"
./c1.sh c1 1500
./cmp.sh cr2 "$S/host-proto3.sh" "$S/payload-proto3" "$R"
echo "round3 done"
