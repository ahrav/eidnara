#!/bin/sh
# The outside seat h419's fifth batch, all runs at once: two pairs of the repository's own generator of worlds (seeds 7
# and 11, tier xs) in OpenCode and in Pi under the scripted model that searches, the first pair in OpenCode under the
# model of the default branch too, each as a control and with one switch off; and the four means on the first pair.
#   batch-5.sh <scratch>
S=$1
K=$(cd "$(dirname "$0")" && pwd)
CAPT='{"memory":{"auto_capture":false}}'
BLK='{"memory":{"auto_inject":{"enabled":false}}}'
HINT='{"memory":{"auto_search":{"enabled":false}}}'
FOLD='{"compaction":{"enabled":false}}'
rows() {
    NAME=$1; shift
    "$K/one.sh" "$S" "$NAME-ctrl" "$@" &
    H419_OVERLAY=$CAPT H419_NO_CAPTURE_WAIT=1 "$K/one.sh" "$S" "$NAME-capt" "$@" &
    H419_OVERLAY=$BLK "$K/one.sh" "$S" "$NAME-blk_" "$@" &
    H419_OVERLAY=$FOLD "$K/one.sh" "$S" "$NAME-fold" "$@" --without eidnara_reduce &
    H419_OVERLAY=$HINT "$K/one.sh" "$S" "$NAME-hint" "$@" &
}
rows w07oe --world 7
rows w11oe --world 11
rows w07pe --world 7 --harness pi
rows w11pe --world 11 --harness pi
rows w07ot --world 7 --policy tip
"$K/one.sh" "$S" w07o-4mns_ --world 7 --means none,keyed,eidnara,eidnara_off &
wait
date -u > "$S/batch-5.done"
