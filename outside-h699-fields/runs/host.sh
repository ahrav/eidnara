#!/bin/bash
# host.sh: runs the tip's eidnara-host under this seat's own data root, home and configuration directory.
S=/data/tsw/tmp/h699.wuYfzp
exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/cfg" XDG_DATA_HOME="${EID_DATA:-$S/d1}" /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
