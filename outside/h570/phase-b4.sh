#!/bin/sh
# Seat h570, phase B4: every question at limits 10 and 32 against each state of the index that one store can hold at
# once. The host states the remote's position at the questions' instant (2302) but in the two `own` runs, where it
# states the position of its own last hand-in. Three principals at a time (the daemon takes five connections).
set -eu
S=/data/tsw/tmp/h570.Nm0296
export PATH=/opt/node/line-24/bin:$PATH
cd /home/tsw/research/outside
T=$S/tip-payload/payload/bin/eidnara-host
P=$S/proto/bin/eidnara-host
V=EIDNARA_PROTOTYPE_LEVEL_MARK=zqlevelmarkh570
L=--limits=10,32
one() { # <state name> <principal> <stated> [workspace]
  ( if [ -n "${4:-}" ]; then export H570_WORKSPACE=$4; fi
    bun drive.ts $1-tip $T $2 $3 plain,stated,probe $L
    bun drive.ts $1-proto $P $2 $3 stated $L $V ) &
}
date -u
one level h570-level 2302
one day h570-day 2302
one week h570-week 2302
wait
one cut h570-cut 2302
one rest-level h570-rest 2302
one del-level h570-del 2302 ws-h570-del
wait
# The host that states the position of its own last hand-in, and the prototype's build without its variable.
( bun drive.ts day-own-proto $P h570-day 2186 stated $L $V ) &
( bun drive.ts week-own-proto $P h570-week 1389 stated $L $V ) &
( bun drive.ts level-plain $P h570-level 2302 plain,stated $L ) &
( bun drive.ts day-plain $P h570-day 2302 plain,stated $L ) &
wait
date -u
