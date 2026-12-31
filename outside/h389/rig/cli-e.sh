#!/bin/bash
# cli-e.sh <args...>: the installed product's `eidnara` command (the README's Install block, from this build's tarballs,
# in $S/i) under the data root e of the seat, with the seat's home and configuration directory and the Node of line 24.
S=/data/tsw/tmp/h389.lhcnPC
cd $S/i && exec env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-e XDG_DATA_HOME=$S/e PATH=/opt/node/line-24/bin:/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 $S/i/node_modules/.bin/eidnara "$@"
