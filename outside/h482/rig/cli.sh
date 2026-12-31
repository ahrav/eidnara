#!/bin/bash
# cli.sh <root> <args...>: the installed product's `eidnara` under one data root of the seat's own (seat h482).
S=/data/tsw/tmp/h482.IDlIqV
root=$1; shift; mkdir -p $S/h-$root $S/c-$root
cd $S/install && exec env -i HOME=$S/h-$root XDG_CONFIG_HOME=$S/c-$root XDG_DATA_HOME=$S/$root PATH=$S/install/node_modules/.bin:/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 eidnara "$@"
