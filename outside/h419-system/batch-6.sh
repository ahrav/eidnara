#!/bin/sh
# The outside seat h419's fourth and sixth batches as one script, all runs at once: a third control of each arm at 32
# and at 64 reads (`c-`), and the sessions that outgrow the window in OpenCode with the seat's two later hooks (`v-`):
# the harness alone lived through its own compaction, and the arm with the fold off given the harness's compaction.
#   batch-6.sh <scratch>
S=$1
K=$(cd "$(dirname "$0")" && pwd)
FOLD='{"compaction":{"enabled":false}}'
"$K/one.sh" "$S" c-ctrl-a_o &
"$K/one.sh" "$S" c-ctrl-a_p --harness pi &
"$K/one.sh" "$S" c-eidn-64o --reads 64 &
"$K/one.sh" "$S" c-eidn-64p --harness pi --reads 64 &
H419_LIVE_THROUGH_COMPACTION=1 "$K/one.sh" "$S" v-none-64_ --means none --reads 64 &
H419_LIVE_THROUGH_COMPACTION=1 "$K/one.sh" "$S" v-none-64b --means none --reads 64 &
H419_LIVE_THROUGH_COMPACTION=1 "$K/one.sh" "$S" v-none-48_ --means none --reads 48 &
H419_LIVE_THROUGH_COMPACTION=1 "$K/one.sh" "$S" v-keyd-64_ --means keyed --reads 64 &
H419_LIVE_THROUGH_COMPACTION=1 "$K/one.sh" "$S" v-eidn-64_ --reads 64 &
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 H419_OVERLAY=$FOLD "$K/one.sh" "$S" v-foff-64_ --without eidnara_reduce --reads 64 &
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 H419_OVERLAY=$FOLD "$K/one.sh" "$S" v-foff-64b --without eidnara_reduce --reads 64 &
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 H419_OVERLAY=$FOLD "$K/one.sh" "$S" v-foff-64t --without eidnara_reduce --reads 64 --policy tip &
H419_LIVE_THROUGH_COMPACTION=1 H419_HARNESS_COMPACTS=1 H419_OVERLAY=$FOLD "$K/one.sh" "$S" v-foff-48_ --without eidnara_reduce --reads 48 &
H419_HARNESS_COMPACTS=1 H419_OVERLAY=$FOLD "$K/one.sh" "$S" v-foff-64n --without eidnara_reduce --reads 64 &
wait
date -u > "$S/batch-6.done"
