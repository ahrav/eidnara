#!/bin/bash
# h228: run the release eidnara-host under organization $1's data root, in an environment of its own.
# a and b: the build of the default branch's tip; c: the prototype's build (the branch's head).
# usage: host.sh <org> <args...>
S=/data/tsw/tmp/h228.Oz1fgm
org=$1; shift
bld=bld; [ "$org" = c ] && bld=bld3
exec env -i PATH=/usr/bin:/bin HOME=$S/$org/home XDG_CONFIG_HOME=$S/$org/config XDG_DATA_HOME=$S/$org/data \
  $S/$bld/build/payload/bin/eidnara-host "$@"
