#!/bin/bash
# cost-all.sh: the cost runs one after the other, on cores of their own.
# usage: cost-all.sh [<suffix of a second round>]
S=/data/tsw/tmp/h435-fFtx8a
cd "$S" || exit 1
for w in 1 4 16 64; do
  taskset -c 48-95 ./rig/cost.sh shared "$w" $1
  taskset -c 48-95 ./rig/cost.sh each "$w" $1
done
echo "cost-all done"
