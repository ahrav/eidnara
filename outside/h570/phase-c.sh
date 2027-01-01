#!/bin/sh
# Seat h570, phase C: two states more. The level index under a scan bound of 170 references, and the second workspace
# archived and restored by the operator (README, "To take one workspace's memory out of use and keep it, archive it").
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto/bin/eidnara-host
V=EIDNARA_PROTOTYPE_LEVEL_MARK=zqlevelmarkh570
L=--limits=10,32
host() { env -i PATH=/usr/bin:/bin HOME=$S/home XDG_CONFIG_HOME=$S/cfg XDG_DATA_HOME=$S/d1 $T "$@"; }
date -u
echo "== the level index under a scan bound of 170"
bun drive.ts bound-tip $T h570-rest 2302 plain,stated $L --gateway-args=--scan-bound,170
bun drive.ts bound-proto $P h570-rest 2302 stated $L --gateway-args=--scan-bound,170 $V
export H570_WORKSPACE=ws-h570-del
echo "== the archive"
host workspace archive --workspace ws-h570-del --operator op-h570 || echo "exit $?"
bun drive.ts archived-tip $T h570-del 2302 plain,stated,probe $L
bun drive.ts archived-proto $P h570-del 2302 stated $L $V
echo "== a hand-in under the archive"
bun say.ts $T h570-del cases/archived.lines || true
echo "== the restore"
host workspace restore --workspace ws-h570-del --operator op-h570 || echo "exit $?"
bun drive.ts unarchived-tip $T h570-del 2302 plain,stated,probe $L
bun drive.ts unarchived-proto $P h570-del 2302 stated $L $V
date -u
