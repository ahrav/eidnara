#!/bin/bash
# A launcher of the seat's own over the pinned build of release 1 (outside seat h381): every call goes to the build
# unchanged but a gateway's answers, in which one text is another. This is the planted fault of the red runs.
host=/data/tsw/tmp/h381.y6CmMp/contract/build/payload/bin/eidnara-host
set -o pipefail
if [ "$1" = gateway ] && [ "$2" != --seed ]; then
  "$host" "$@" | sed -u 's/echo foxtrot/echo foxtrap/'
else
  exec "$host" "$@"
fi
