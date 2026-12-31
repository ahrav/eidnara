#!/bin/bash
# st.sh <root> <statement JSON>: one seeding statement, as given (seat h482).
S=/data/tsw/tmp/h482.IDlIqV
root=$1; shift
touch $S/$root/eidnara/portable-seeding.marker
exec $S/rig/host.sh $root gateway --seed "$1"
