#!/bin/bash
# cmp-all.sh: the tip and the prototype in turn, twice each, one at a time.
S=/data/tsw/tmp/h420-73783g
cd "$S" || exit 1
TIP=2028feec5410e542339c396890a8668475cd7563f6d0f5b0852e46f6de1a0429
PROTO=32b897e8f1105acd4a78160d189415f6e2f68d50b9679d80503a7be11c92b37c
for round in 1 2; do
  ./cmp.sh "ct$round" "$S/host.sh" "$S/payload" "$TIP"
  ./cmp.sh "cp$round" "$S/host-proto.sh" "$S/payload-proto" "$PROTO"
done
echo "cmp-all done"
