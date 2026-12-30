#!/bin/sh
# host.sh <data-root-name> <args...>: a staged release build (H366_BUILD, by default "tip") under a data root of the
# seat's own, with its own HOME and configuration directory and nothing else in its environment, but for the two
# switches of the prototype where the caller sets them: H366_OWN_FIRST (a person's own records ahead of the
# workspace's) and H366_TURNS (the records of the places take turns).
SCR=/data/tsw/tmp/h366.qA7b4O
build="${H366_BUILD:-tip}"
root="$SCR/$1"; shift
set -- "$SCR/$build/payload/bin/eidnara-host" "$@"
if [ -n "$H366_TURNS" ]; then set -- EIDNARA_OUTSIDE_H366_TURNS=1 "$@"; fi
if [ -n "$H366_OWN_FIRST" ]; then set -- EIDNARA_OUTSIDE_H366_OWN_FIRST=1 "$@"; fi
exec env -i PATH=/usr/bin:/bin HOME="$SCR/home" XDG_CONFIG_HOME="$SCR/cfg" XDG_DATA_HOME="$root" "$@"
