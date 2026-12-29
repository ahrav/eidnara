#!/bin/bash
# The second provider in a gateway's place: `second-gateway.sh gateway` serves the store that SECOND_STORE names.
[ "$1" = gateway ] || { echo "second-gateway: only gateway" >&2; exit 2; }
shift
exec /usr/bin/bun /data/tsw/tmp/h269.1DqF2P/second/provider.ts gateway "$SECOND_STORE" "$@"
