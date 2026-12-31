#!/bin/sh
# The outside seat h419's third batch, all runs at once: the sessions of 64 reads once more for each arm that left a
# record or ended (`x-` OpenCode, `y-` Pi), the search hint off at that length, and the scripted model of the default
# branch at that length (`z-`).
#   batch-3.sh <scratch>
S=$1
K=$(cd "$(dirname "$0")" && pwd)
HINT='{"memory":{"auto_search":{"enabled":false}}}'
FOLD='{"compaction":{"enabled":false}}'
"$K/one.sh" "$S" y-eidn-64q --harness pi --reads 64 &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" y-foff-64q --harness pi --without eidnara_reduce --reads 64 &
"$K/one.sh" "$S" y-none-64q --harness pi --means none --reads 64 &
H419_OVERLAY=$HINT "$K/one.sh" "$S" y-hoff-64p --harness pi --reads 64 &
H419_OVERLAY=$HINT "$K/one.sh" "$S" y-hoff-64q --harness pi --reads 64 &
"$K/one.sh" "$S" y-eoff-64p --harness pi --means eidnara_off --reads 64 &
"$K/one.sh" "$S" z-eidn-64p --harness pi --reads 64 --policy tip &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" z-foff-64p --harness pi --without eidnara_reduce --reads 64 --policy tip &
H419_OVERLAY=$HINT "$K/one.sh" "$S" z-hoff-64p --harness pi --reads 64 --policy tip &
"$K/one.sh" "$S" x-eidn-64b --reads 64 &
H419_OVERLAY=$HINT "$K/one.sh" "$S" x-hoff-64_ --reads 64 &
"$K/one.sh" "$S" z-eidn-64_ --reads 64 --policy tip &
H419_OVERLAY=$HINT "$K/one.sh" "$S" z-hoff-64_ --reads 64 --policy tip &
"$K/one.sh" "$S" x-none-48_ --means none --reads 48 &
"$K/one.sh" "$S" x-none-40_ --means none --reads 40 &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" x-foff-48_ --without eidnara_reduce --reads 48 &
H419_OVERLAY=$FOLD "$K/one.sh" "$S" x-foff-40_ --without eidnara_reduce --reads 40 &
wait
date -u > "$S/batch-3.done"
