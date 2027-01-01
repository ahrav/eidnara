#!/bin/bash
# Seat h484: every check of the seat at the branch's head, one after the other in the one build tree.
S=/data/tsw/tmp/h484.vQjcgy
bash $S/rig/final-checks.sh
bash $S/rig/variants.sh
bash $S/rig/wider-checks.sh
echo done > $S/out/every-check.done
