#!/bin/sh
# The outside seat h419's ninth batch, all runs at once: a second pair of the longer generated day (seed 11, tier `s`)
# in OpenCode under both scripted models and in Pi under the one that searches, each as a control and with one
# switch off. A run with the fold off in OpenCode is given the harness's own compaction and is lived through it.
#   batch-9.sh <scratch>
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
rows u11oe --world 11 --tier s
rows u11pe --world 11 --tier s --harness pi
rows u11ot --world 11 --tier s --policy tip
wait
date -u > "$S/batch-9.done"
