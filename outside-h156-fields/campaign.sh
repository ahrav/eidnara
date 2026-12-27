#!/bin/bash
# Fill to each size through the capture interface, then measure. One project, one data root.
# Usage: campaign.sh <results.jsonl> <from> <size>...
. ${H156_ENV:-/home/tsw/research/outside/env.sh}
R=$1; from=$2; shift 2
H=/home/tsw/research/outside/h156
cd /data/tsw/checkout/packages/e2e-tests || exit 1
for size in "$@"; do
  if [ "$from" -lt "$size" ]; then
    t0=$(date +%s%N)
    bun $H/fill.ts "$from" "$size" $H/fill.jsonl || { echo "fill to $size failed" >&2; exit 1; }
    t1=$(date +%s%N)
    echo "{\"label\":\"$size\",\"what\":\"fill\",\"from\":$from,\"to\":$size,\"seconds\":$(( (t1 - t0) / 1000000000 ))}" | tee -a "$R"
    from=$size
  fi
  $H/startup.sh "$size" "$R" 10
  bun $H/measure.ts "$size" "$R" 10 > "$S/measure-$size.out" 2>&1 || { echo "measure at $size failed" >&2; tail -3 "$S/measure-$size.out" >&2; exit 1; }
done
echo "{\"what\":\"campaign_done\",\"at\":\"$(date -u +%H:%M:%S)\"}" | tee -a "$R"
