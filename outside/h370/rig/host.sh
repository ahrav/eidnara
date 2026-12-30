#!/bin/bash
# host.sh <root: a|b> <args...>: the operator's eidnara-host under one data root of the seat's own (seat h370).
# The home, the configuration directory and the temporary directory are the seat's own; the login's stay untouched.
S=/data/tsw/tmp/h370.YO45xI
root=$1; shift; [ -d $S/cfg-$root ] || mkdir -p $S/cfg-$root
exec env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-$root XDG_DATA_HOME=$S/$root PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 ${EH:-/data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host} "$@"
