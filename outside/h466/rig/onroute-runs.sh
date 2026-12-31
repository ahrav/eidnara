#!/usr/bin/env bash
# onroute-runs.sh: the bound's 8,192 lines over one held route of the tip's daemon (root e, a store of its own), one,
# 16 and 256 lines a commit, two rounds in turn; then the same staged on the prototype's daemon (root d) (seat h466).
S=/data/tsw/tmp/h466.Y7dddt
O=$S/rig/onroute.sh
for round in 1 2; do
  for group in 1 16 256; do
    echo "tip round $round: $($O e w-or-$group-$round 8192 $group a$round$(printf '%03x' $group))"
  done
done
export EH=$S/proto-pkg/payload/bin/eidnara-host
for group in 1 256; do
  $S/rig/host.sh d workspace archive --workspace w-ors-$group --operator op-h466 > /dev/null 2>&1
  echo "staged: $($O d w-ors-$group 8192 $group b$(printf '%03x' $group) op-h466)"
  echo "  show under the archive: $($S/rig/host.sh d workspace show --workspace w-ors-$group 2>/dev/null | head -1)"
  t0=$(date +%s%N); $S/rig/host.sh d workspace restore --workspace w-ors-$group --operator op-h466 > /dev/null 2>&1; echo "  restore: $(( ($(date +%s%N) - t0) / 1000000 )) ms; show: $($S/rig/host.sh d workspace show --workspace w-ors-$group 2>/dev/null | head -1)"
done
echo done > $S/onroute.done
