#!/bin/bash
# h343 helper: runs the built eidnara-host of the checkout under a scratch data root of the seat's own.
# usage: host.sh <root> <args...>     root is a directory name under the scratch directory
S=${H343_SCRATCH:-/data/tsw/tmp/h343.BxVxQW}
R="$S/$1"; shift
BIN=${H343_BIN:-/data/tsw/checkout/target/debug/eidnara-host}
if [ ! -d "$R/data" ]; then
  mkdir -p "$R/payload/bin" "$R/home" "$R/config"
  mkdir -m 700 "$R/data"
  printf '#dev-binary-bytes' > "$R/payload/bin/tool"; chmod 700 "$R/payload/bin/tool"
  printf 'dev notices' > "$R/payload/notices.txt"
fi
exec env -i PATH=/usr/bin:/bin HOME="$R/home" XDG_CONFIG_HOME="$R/config" XDG_DATA_HOME="$R/data" \
  TMPDIR="$S" EIDNARA_HOST_TEST_PHASE_CAP_MS=30000 EIDNARA_HOST_TEST_ALLOW_SELF_EXEC=1 "$BIN" "$@"
