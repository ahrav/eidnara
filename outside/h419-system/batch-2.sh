#!/bin/sh
# The outside seat h419's second batch, all runs at once: the arm `eidnara` in OpenCode under the scripted model of the
# default branch (`t-`), which calls no tool of Eidnara's; the same arm in Pi under the model that searches (`q-`); a
# second pass of the OpenCode rows of the first batch (`b-`); and the sessions that outgrow the window once more, in
# OpenCode (`x-`) and in Pi (`y-`).
#   batch-2.sh <scratch>
S=$1
K=$(cd "$(dirname "$0")" && pwd)
CAPT='{"memory":{"auto_capture":false}}'
BLK='{"memory":{"auto_inject":{"enabled":false}}}'
HINT='{"memory":{"auto_search":{"enabled":false}}}'
FOLD='{"compaction":{"enabled":false}}'
"$K/one.sh" "$S" t-ctrl-a_o --policy tip &
H419_OVERLAY=$CAPT H419_NO_CAPTURE_WAIT=1 "$K/one.sh" "$S" t-capt-off --policy tip &
H419_OVERLAY=$BLK "$K/one.sh" "$S" t-blk-off_ --policy tip &
H419_OVERLAY=$HINT "$K/one.sh" "$S" t-hint-off --policy tip &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" t-fold-off --policy tip --without eidnara_reduce &
"$K/one.sh" "$S" t-wrt-off_ --policy tip --no-write &
"$K/one.sh" "$S" q-ctrl-a_p --harness pi &
"$K/one.sh" "$S" q-ctrl-b_p --harness pi &
H419_OVERLAY=$CAPT H419_NO_CAPTURE_WAIT=1 "$K/one.sh" "$S" q-capt-off --harness pi &
H419_OVERLAY=$BLK "$K/one.sh" "$S" q-blk-off_ --harness pi &
H419_OVERLAY=$HINT "$K/one.sh" "$S" q-hint-off --harness pi &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" q-fold-off --harness pi --without eidnara_reduce &
"$K/one.sh" "$S" q-wrt-off_ --harness pi --no-write &
H419_OVERLAY=$CAPT H419_NO_CAPTURE_WAIT=1 "$K/one.sh" "$S" b-capt-off &
H419_OVERLAY=$BLK "$K/one.sh" "$S" b-blk-off_ &
H419_OVERLAY=$HINT "$K/one.sh" "$S" b-hint-off &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" b-fold-off --without eidnara_reduce &
"$K/one.sh" "$S" b-srch-off --project-file 'opencode.jsonc={"tools":{"eidnara_search":false}}' --without eidnara_search &
"$K/one.sh" "$S" b-wrt-off_ --no-write &
"$K/one.sh" "$S" x-none-64b --means none --reads 64 &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" x-foff-64b --without eidnara_reduce --reads 64 &
"$K/one.sh" "$S" x-eoff-64_ --means eidnara_off --reads 64 &
"$K/one.sh" "$S" y-none-64p --harness pi --means none --reads 64 &
"$K/one.sh" "$S" y-keyd-64p --harness pi --means keyed --reads 64 &
"$K/one.sh" "$S" y-eidn-64p --harness pi --reads 64 &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" y-foff-64p --harness pi --without eidnara_reduce --reads 64 &
wait
date -u > "$S/batch-2.done"
