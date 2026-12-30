#!/bin/sh
# host.sh <data-root-name> <args...>: a staged release build (H366_BUILD, by default "tip") under a data root of the
# seat's own, with its own HOME and configuration directory and nothing else in its environment. With H366_OWN_FIRST set,
# the process is told to read a person's own records ahead of the workspace's (the fourth step of the prototype).
SCR=/data/tsw/tmp/h366.qA7b4O
build="${H366_BUILD:-tip}"
root="$SCR/$1"; shift
if [ -n "$H366_OWN_FIRST" ]; then
  exec env -i PATH=/usr/bin:/bin HOME="$SCR/home" XDG_CONFIG_HOME="$SCR/cfg" XDG_DATA_HOME="$root" EIDNARA_OUTSIDE_H366_OWN_FIRST=1 "$SCR/$build/payload/bin/eidnara-host" "$@"
fi
exec env -i PATH=/usr/bin:/bin HOME="$SCR/home" XDG_CONFIG_HOME="$SCR/cfg" XDG_DATA_HOME="$root" "$SCR/$build/payload/bin/eidnara-host" "$@"
