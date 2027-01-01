#!/bin/bash
# Seat h484: the checks at the branch's head and the seat's test at three trees, one after the other.
S=/data/tsw/tmp/h484.vQjcgy
bash $S/rig/final-checks.sh
bash $S/rig/variants.sh
echo done > $S/out/all-checks.done
