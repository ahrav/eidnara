#!/bin/sh
# usage: host.sh <root-name> <eidnara-host arguments...>
# Runs the release build's eidnara-host of the prototype branch, with the shard syncs grouped under a data root and a configuration directory of this seat's own.
S=/data/tsw/tmp/h420-73783g
R="$1"
shift
exec env XDG_DATA_HOME="$S/$R" XDG_CONFIG_HOME="$S/cfg" HOME="$S/home" "$S/payload-proto4/payload/bin/eidnara-host" "$@"
