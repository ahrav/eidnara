#!/bin/sh
# Seat h484: runs one command of a build of eidnara-host under the seat's own data root and home.
# usage: host.sh <binary-name-under-bin> <data-root-name> <args...>
S=/data/tsw/tmp/h484.vQjcgy
bin="$1"; root="$2"; shift 2
exec env -i PATH=/usr/bin:/bin HOME="$S/home" XDG_CONFIG_HOME="$S/home/.config" XDG_DATA_HOME="$S/$root" \
  EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$S/bin/$bin" "$@"
