#!/bin/sh
# The outside seat h419's first batch, all runs at once: the four means under the scripted model of the default branch
# and under the one that searches, two controls of the arm `eidnara`, one arm with one capability off each, and four
# probes of a session that outgrows the window.
#   batch-1.sh <scratch>
S=$1
K=$(cd "$(dirname "$0")" && pwd)
ALL="none,keyed,eidnara,eidnara_off"
"$K/one.sh" "$S" s-tip-4m_o --means "$ALL" --policy tip &
"$K/one.sh" "$S" s-earn4m_o --means "$ALL" --policy earn &
"$K/one.sh" "$S" a-ctrl-a_o &
"$K/one.sh" "$S" a-ctrl-b_o &
H419_OVERLAY='{"memory":{"auto_capture":false}}' H419_NO_CAPTURE_WAIT=1 "$K/one.sh" "$S" a-capt-off &
H419_OVERLAY='{"memory":{"auto_inject":{"enabled":false}}}' "$K/one.sh" "$S" a-blk-off_ &
H419_OVERLAY='{"memory":{"auto_search":{"enabled":false}}}' "$K/one.sh" "$S" a-hint-off &
H419_OVERLAY='{"compaction":{"enabled":false}}' "$K/one.sh" "$S" a-fold-off --without eidnara_reduce &
"$K/one.sh" "$S" a-srch-off --project-file 'opencode.jsonc={"tools":{"eidnara_search":false}}' --without eidnara_search &
"$K/one.sh" "$S" a-wrt-off_ --no-write &
"$K/one.sh" "$S" a-mtl-off_ --project-file 'opencode.jsonc={"tools":{"eidnara_memory":false}}' --without eidnara_memory &
"$K/one.sh" "$S" x-none-64_ --means none --reads 64 &
"$K/one.sh" "$S" x-keyed-64 --means keyed --reads 64 &
"$K/one.sh" "$S" x-eidn-64_ --reads 64 &
H419_OVERLAY='{"compaction":{"enabled":false}}' "$K/one.sh" "$S" x-foff-64_ --without eidnara_reduce --reads 64 &
"$K/one.sh" "$S" p-earn4m_p --harness pi --means "$ALL" --policy earn &
wait
date -u > "$S/batch-1.done"
