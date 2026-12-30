#!/bin/sh
# host.sh <data-root-name> <args...>: a staged release build (H338_BUILD, by default the tip's) under a data root of the seat's own,
# with its own HOME and configuration directory and nothing else in its environment.
SCR=/data/tsw/tmp/h338.uGLxpp
build="${H338_BUILD:-build}"
root="$SCR/$1"; shift
exec env -i PATH=/usr/bin:/bin HOME="$SCR/home" XDG_CONFIG_HOME="$SCR/cfg" XDG_DATA_HOME="$root" "$SCR/$build/payload/bin/eidnara-host" "$@"
