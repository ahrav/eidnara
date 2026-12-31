#!/bin/sh
# usage: host.sh <root-name> <eidnara-host arguments...>
# Runs the release build's eidnara-host (default branch at 9946d526c0) under a data root of this seat's own
# ($S/<root-name>), a configuration directory of its own and a home of its own. Nothing of the login is read.
S=/data/tsw/tmp/h435-fFtx8a
R="$1"
shift
exec env XDG_DATA_HOME="$S/$R" XDG_CONFIG_HOME="$S/cfg" HOME="$S/home" "$S/payload/payload/bin/eidnara-host" "$@"
