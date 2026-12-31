#!/usr/bin/env bash
# timing.sh: the statements of the bound's file alone, twice on the tip's build (root b) and twice staged on the
# prototype's build (root c), one after the other on a host that runs nothing else of the seat's (seat h466).
export PATH=/opt/node/line-24/bin:$PATH
S=/data/tsw/tmp/h466.Y7dddt
cd $S/rig || exit 1
common="--file $S/out/run2/source.mem --source-served $S/out/run2/source-served.json --cuts 2 --sample 50"
for n in 1 2; do
  echo "tip $n: $(bun replay.ts --root b --workspace w-time-t$n --out $S/out/run2/time-tip-$n $common 2>&1 | cut -c1-120)"
  echo "staged $n: $(EH=$S/proto-pkg/payload/bin/eidnara-host bun replay.ts --root c --workspace w-time-s$n --out $S/out/run2/time-staged-$n --staged op-h466 $common 2>&1 | cut -c1-120)"
done
echo done > $S/timing.done
