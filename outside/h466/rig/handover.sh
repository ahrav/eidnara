#!/bin/bash
# handover.sh <root> <args...>: the second probe under one data root of the seat's own (seat h466).
S=/data/tsw/tmp/h466.Y7dddt
root=$1; shift
exec env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-$root XDG_DATA_HOME=$S/$root PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 $S/probe/handover "$@"
