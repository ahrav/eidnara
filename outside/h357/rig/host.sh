#!/bin/bash
# host.sh <root: a|b> <args...>: the operator's eidnara-host under one data root of the seat's own (seat h357).
# The home, the configuration directory and the temporary directory are the seat's own; the login's stay untouched.
S=/data/tsw/tmp/h357.yZYnu0
root=$1; shift
case $root in c) D=$S/home/.local/share;; *) D=$S/$root;; esac
exec env -i HOME=$S/home XDG_CONFIG_HOME=$S/cfg-$root XDG_DATA_HOME=$D PATH=/usr/local/bin:/usr/bin:/bin TMPDIR=$S/t LANG=C.UTF-8 /data/tsw/checkout/packages/host-linux-x64-gnu/payload/bin/eidnara-host "$@"
