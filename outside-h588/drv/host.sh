#!/bin/bash
# eidnara-host of the tip's release payload, under the data root named by H588_ROOT, with a configuration home of the seat's own.
: "${H588_ROOT:?}"
exec env -i HOME=/data/tsw/tmp/h588.M4aabc/home XDG_DATA_HOME="$H588_ROOT" XDG_CONFIG_HOME=/data/tsw/tmp/h588.M4aabc/cfg PATH=/usr/bin:/bin /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
