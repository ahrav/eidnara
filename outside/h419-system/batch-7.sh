#!/bin/sh
# The outside seat h419's seventh batch, all runs at once: one pair of the repository's own generator at the tier `s`
# (seed 7; three work sessions of some 110 turns, 42 tasks), whose sessions fold, in OpenCode under both scripted
# models and in Pi under the one that searches, each as a control and with one switch off. A run with the fold off
# in OpenCode is given the harness's own compaction and lived through it (`H419_HARNESS_COMPACTS`,
# `H419_LIVE_THROUGH_COMPACTION`); a first try with the first alone ended in "history turn 0:43 left its script".
#   batch-7.sh <scratch>
S=$1
K=$(cd "$(dirname "$0")" && pwd)
CAPT='{"memory":{"auto_capture":false}}'
BLK='{"memory":{"auto_inject":{"enabled":false}}}'
HINT='{"memory":{"auto_search":{"enabled":false}}}'
FOLD='{"compaction":{"enabled":false}}'
export H419_TIMEOUT=3300
rows() {
    NAME=$1; shift
    "$K/one.sh" "$S" "$NAME-ctrl" "$@" &
    H419_OVERLAY=$CAPT H419_NO_CAPTURE_WAIT=1 "$K/one.sh" "$S" "$NAME-capt" "$@" &
    H419_OVERLAY=$BLK "$K/one.sh" "$S" "$NAME-blk_" "$@" &
    H419_OVERLAY=$FOLD H419_HARNESS_COMPACTS=1 H419_LIVE_THROUGH_COMPACTION=1 "$K/one.sh" "$S" "$NAME-fold" "$@" --without eidnara_reduce &
    H419_OVERLAY=$HINT "$K/one.sh" "$S" "$NAME-hint" "$@" &
}
rows u07oe --world 7 --tier s
rows u07pe --world 7 --tier s --harness pi
rows u07ot --world 7 --tier s --policy tip
wait
date -u > "$S/batch-7.done"
