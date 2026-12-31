#!/bin/bash
# host.sh <root> <args...>: the installed build's eidnara-host under one data root of the seat's own (seat h439).
S=$(cat ~/research/outside/scratch-path.txt)
root=$1; shift
exec env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-$root XDG_DATA_HOME=$S/$root PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 $S/i/node_modules/@eidnara/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
