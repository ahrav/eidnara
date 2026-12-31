#!/usr/bin/env bash
# onroute-staged.sh: on one daemon of the prototype's build and a store of its own (root f), the bound's 8,192 lines
# over one held route into an open workspace and staged into an archived one, in turn: 256 lines a commit twice, then
# one line a commit. No staged workspace is restored before the last run has ended (seat h466).
S=/data/tsw/tmp/h466.Y7dddt
O=$S/rig/onroute.sh
export EH=$S/proto-pkg/payload/bin/eidnara-host
n=0
for group in 256 256 1; do
  n=$((n+1))
  echo "open   $n: $($O f w-fo-$n 8192 $group c$n$(printf '%03x' $group))"
  $S/rig/host.sh f workspace archive --workspace w-fs-$n --operator op-h466 > /dev/null 2>&1
  echo "staged $n: $($O f w-fs-$n 8192 $group d$n$(printf '%03x' $group) op-h466)"
done
for n in 1 2 3; do
  t0=$(date +%s%N); $S/rig/host.sh f workspace restore --workspace w-fs-$n --operator op-h466 > /dev/null 2>&1
  echo "restore $n: $(( ($(date +%s%N) - t0) / 1000000 )) ms; $($S/rig/host.sh f workspace show --workspace w-fs-$n 2>/dev/null | head -1)"
done
echo done > $S/onroute-staged.done
