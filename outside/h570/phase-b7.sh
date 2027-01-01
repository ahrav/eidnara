#!/bin/sh
# Seat h570, phase B7: the operator deletes the memory of the second workspace (README, "Deleting one project's
# memory"), which takes the references that the host handed in for it. The host's own list (ledgers/del.json) still
# says that the index of h570-del is level at position 2302.
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto/bin/eidnara-host
V=EIDNARA_PROTOTYPE_LEVEL_MARK=zqlevelmarkh570
L=--limits=10,32
host() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME=$S/d1 $T "$@"; }
export H570_WORKSPACE=ws-h570-del
date -u
echo "== the workspace before the delete"
host workspace show --workspace ws-h570-del || true
echo "== the delete"
host workspace delete-memory --workspace ws-h570-del --operator op-h570 || echo "exit $?"
host workspace delete-memory --workspace ws-h570-del --operator op-h570 || echo "exit $?"
host workspace show --workspace ws-h570-del || true
bun drive.ts deleted-tip $T h570-del 2302 plain,stated,probe $L
bun drive.ts deleted-proto $P h570-del 2302 stated $L $V
echo "== the contract's road behind the delete: the host's own list says level, so the batch is empty"
cp ledgers/del.json ledgers/del-before-heal.json
bun handin.ts $T h570-del 2027-01-01T00:00:00Z ledgers/del.json --from-ledger --no-mark
bun drive.ts deleted-list-proto $P h570-del 2302 stated $L $V
echo "== the mark's road behind the delete: the store holds no mark, so the whole index is handed in again"
bun handin.ts $T h570-del 2027-01-01T00:00:00Z ledgers/del.json --from-mark
bun drive.ts deleted-healed-proto $P h570-del 2302 stated $L $V
date -u
