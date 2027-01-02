#!/bin/bash
# usage: host.sh <a|b> <eidnara-host args...>   (a data root, a configuration directory and a home of its own for each)
R=${H675_ROOM:-/data/tsw/tmp/h675.WQO2Vu}
n="$1"; shift
exec env -i PATH=/usr/bin:/bin HOME="$R/$n/home" XDG_DATA_HOME="$R/$n/data" XDG_CONFIG_HOME="$R/$n/config" TMPDIR="$R/$n/tmp" "$R/build/payload/bin/eidnara-host" "$@"
