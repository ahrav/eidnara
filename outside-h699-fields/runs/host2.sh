#!/bin/bash
# host2.sh: the tip's eidnara-host under a second data root of this seat, with a configuration directory of its own.
S=/data/tsw/tmp/h699.wuYfzp
exec env -i PATH=/usr/bin:/bin HOME="$S/home2" XDG_CONFIG_HOME="$S/cfg2" XDG_DATA_HOME="$S/d2" /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
