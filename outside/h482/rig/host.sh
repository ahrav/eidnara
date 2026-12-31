#!/bin/bash
# host.sh <root: a|b|...> <args...>: the operator's eidnara-host under one data root of the seat's own (seat h482).
# Each root stands for one machine: a home, a configuration directory and a data root of its own; the login's stay untouched.
S=/data/tsw/tmp/h482.IDlIqV
root=$1; shift; mkdir -p $S/h-$root $S/c-$root
exec env -i HOME=$S/h-$root XDG_CONFIG_HOME=$S/c-$root XDG_DATA_HOME=$S/$root PATH=$S/install/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 ${EH:-$S/install/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host} "$@"
