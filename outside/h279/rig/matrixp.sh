#!/bin/bash
# Seat h279: the four combinations that fold, with a summarizer that quotes nothing: bash matrixp.sh <tag> <flags> [variant]
# A cell is <pi|oc>-<combo>-<tag>; variant 2 runs the prototype's install (H279_VARIANT=2).
S=/data/tsw/tmp/h279.j0sEYb
tag=$1; flags=$2; variant=$3
cd $S/rig || exit 9
n=0
base=$((19000 + $(echo "$tag" | cksum | cut -d' ' -f1) % 500 * 20))
for combo in 1111 1011 0111 0011; do
  for harness in pi opencode; do
    n=$((n + 1))
    short=pi; [ "$harness" = opencode ] && short=oc
    cell=$short-$combo-$tag
    H279_VARIANT=$variant nohup ./lane16.sh "$tag-$n" "$((base + n))" "$harness" "$combo" "$cell" "$flags" > "$S/lanes/$cell.log" 2>&1 &
    echo $! > "$S/lanes/$cell.pid"
    sleep 1.5
  done
done
echo "MATRIXP-LAUNCHED $tag $(date -u +%T)"
